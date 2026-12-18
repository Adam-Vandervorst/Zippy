package morkl

import java.io.File
import scala.collection.mutable
import FstBackend.{Labels, Lang, Toolchain, Transpiled, Unsupported}
import Plan.{Slice, Uses, externalRefs}

/** ==THE PATHMAP BACK-END: ZIPPY COMPILED TO RUST OVER BYTE TRIES==
 *
 *  Programs of every dialect whose items fit in a byte — Zippy_bytes, Zippy_bits, and Zippy_symbols
 *  with at most 256 symbols — compiled to Rust against rust/src/lib.rs, where a space is a
 *  `PathMap<()>` (github.com/Adam-Vandervorst/PathMap, at #163) and a path item is a byte.  The input
 *  is the program's [[Plan]], the artifact `execT` interprets: the same graphs, the same lowering, the
 *  same delta Fixpoints and stationary self-calls.  Each graph becomes Rust ([[Compiler]]) node for node
 *  as `execT` runs it:
 *
 *    - every space node is an owned `Space` (a `let`), read by reference: PathMap's values are
 *      persistent and structurally shared, so a clone is a reference count and an operation copies only
 *      the trie nodes it changes.  The operators are PathMap's own, as PathMap#171's Lean model of
 *      Zippy defines them;
 *    - an Iteration or Fold is a read zipper moving over its source: a `for` over the focus's
 *      `child_mask`, descending to each group and ascending again.  The loop is ADIABATIC — it leaves the
 *      zipper where it found it — so a loop over a group's rest, over an `Unwrap` of it, or over a
 *      routine's zipper parameter moves the zipper that is already there ([[Cursor]]): its groups are
 *      the zipper's children, its heads the zipper's path, and nothing is copied out of the trie unless
 *      it is read as a value of its own (`make_map`);
 *    - a loop's value is written through a write zipper: each group's result joined in at the focus,
 *      or below the head byte, and a union, a `Wrap`, a singleton, a nested loop or a group's rest that
 *      is part of it written in place by that same zipper (`sink`), not built and joined;
 *    - a Fixpoint is a `loop` that `join_into`s each round until PathMap reports no change, and a
 *      `DeltaFixpoint` one that feeds each round after the first only the last round's new paths;
 *    - routines are Rust functions, and a stationary self-call (`r#s`) is ∅ when its arguments equal
 *      the function's parameters.  A space parameter the routine iterates over is a read zipper lent
 *      by the caller (`&mut Rz`), at its own focus where it has one: a decoder that recurses once per
 *      byte moves one zipper down the trie;
 *    - what the compiler knows stays in the code: constants are byte-string literals, literal spaces
 *      statics built once, `Range`'s bounds normalized, an n-ary union a run of in-place joins.
 *
 *  Labels are the C++ back-end's ([[FstBackend.Labels]]: a byte, a bit or a symbol's rank, plus one),
 *  so batches share its data files, runner protocol and harness (FstRun.scala, `--backend pm`); the
 *  runtime takes one off to get the byte.  Grounded functions have no Rust counterpart and are
 *  refused ([[Unsupported]]). */
object PathMapBackend:

  /** compile `p` in the dialect of `labels` (at most 256 of them); main's free refs and mentions that
   *  `env` does not bind stay unbound, an error if evaluation reaches them */
  def transpile[W](p: WProgram[W], env: WEnv[W], labels: Labels[W]): Transpiled[W] =
    if labels.size > 256 then throw Unsupported(s"${labels.size} ${labels.dialect}: a PathMap path item is one byte")
    val (sp, se, label) = FstBackend.asSymbols(p, env, labels)
    val plan = FstBackend.plan(sp)
    // a routine's path parameter that is its zipper parameter's path is passed as a depth into it; a
    // call that does not keep that law withdraws it, and the program is emitted again without it
    var depths: Option[Map[String, Map[Int, Int]]] = None
    var out: Option[Transpiled[PathValue]] = None
    var round = 0
    while out.isEmpty do
      val c = Compiler(label, plan, depths)
      val t = c.program(se)
      if c.violated.isEmpty then out = Some(t)
      else
        round += 1
        depths = Some(if round >= 4 then Map.empty
                      else c.depths.map((f, m) => f -> m.filterNot((i, k) => c.violated((f, i, k)))))
    out.get.asInstanceOf[Transpiled[W]]

  // ---- batches ------------------------------------------------------------------------------------

  /** Rust against rust/src/lib.rs: one crate, each program a module of its own */
  object Rust extends Lang:
    def ext = "rs"
    def source(programs: Seq[Transpiled[?]]): String =
      val sb = new StringBuilder("use zippy_pm as zp;\n\n")
      for (t, i) <- programs.zipWithIndex do sb ++= s"mod p$i {\nuse zippy_pm as zp;\nuse zippy_pm::prelude::*;\n\n${t.code}}\n\n"
      sb ++= "static PROGRAMS: &[zp::Program] = &[\n"
      for (t, i) <- programs.zipWithIndex do
        sb ++= s"  zp::Program { key: \"${t.key}\", init: p$i::init, run: p$i::run, refs: ${t.refs.length}, mens: ${t.mentions.length} },\n"
      sb ++= "];\n\nfn main() {\n  std::process::exit(zp::run_main(PROGRAMS));\n}\n"
      sb.toString

  /** where the runtime lives: `$ZIPPY_PM` is rust/'s `target/release` (holding libzippy_pm.rlib and its
   *  dependencies in `deps/`), and the compiler is the `rustc` tool — the one that built it */
  final case class Runtime(lib: File, rustc: String) extends Toolchain:
    def lang: Lang = Rust
    /** `-On` is opt-level n; one codegen unit, since batches are compiled in parallel already */
    def compile(src: File, bin: File, opt: String, minutes: Long): Option[String] =
      val level = opt.stripPrefix("-O") match
        case "" => "2"
        case l => l
      FstBackend.build(Seq(rustc, "--edition", "2024", "--crate-type", "bin", "-C", s"opt-level=$level",
                           "-C", "codegen-units=1", "-C", "target-cpu=native", "-C", "panic=unwind", "--cap-lints", "allow",
                           "--extern", s"zippy_pm=${new File(lib, "libzippy_pm.rlib").getPath}",
                           "-L", s"dependency=${new File(lib, "deps").getPath}", src.getPath, "-o", bin.getPath),
                       new File(bin.getPath + ".compile.txt"), minutes)
  object Runtime:
    def locate(): Either[String, Runtime] =
      val lib = sys.env.get("ZIPPY_PM").map(_.trim).filter(_.nonEmpty).map(new File(_))
      val rustc = Tools.tool("rustc")
      for
        l <- lib.filter(d => new File(d, "libzippy_pm.rlib").exists)
               .toRight("PathMap back-end not built: run `cargo build --release --manifest-path rust/Cargo.toml` and set $ZIPPY_PM to rust/target/release")
        r <- rustc.path.toRight(rustc.missing)
      yield Runtime(l, r)

  /** evaluate one program on the PathMap back-end — transpile, compile, run — in its dialect's labels */
  def evaluate[W](p: WProgram[W], env: WEnv[W] = WEnv.empty[W], options: Seq[String] = Nil)(using A: Alphabet[W]): Either[String, Set[W]] =
    import FstBackend.{Job, Outcome, decode, runJobs}
    val labels = Labels.fixed[W].getOrElse(
      Labels.symbolsFor(p.asInstanceOf[WProgram[PathValue]], env.asInstanceOf[WEnv[PathValue]]).asInstanceOf[Labels[W]])
    for
      rt <- Runtime.locate()
      t <- try Right(transpile(p, env, labels)) catch case u: Unsupported => Left(u.getMessage)
      dir = java.nio.file.Files.createTempDirectory("zippy-pm").toFile
      got <- runJobs(dir, "one", Seq(Job(1, t, env, labels)), rt, options)
      v <- decode(got.getOrElse(1L, Outcome.Failed("missing", "no outcome")), labels)
    yield v

  /** how many lines a Rust function may have before its next loop is a function of its own */
  @volatile var outlineLines: Int = sys.props.get("zippy.pm.outlineLines").flatMap(_.toIntOption).getOrElse(2500)

  // ---- the compiler -------------------------------------------------------------------------------

  private final class Compiler(label: String => Int, plan: Plan, depths0: Option[Map[String, Map[Int, Int]]]):
    private var fresh = 0
    private def v(stem: String): String = { fresh += 1; s"$stem$fresh" }

    private def str(s: String): String =
      "\"" + s.flatMap {
        case '"' => "\\\""
        case '\\' => "\\\\"
        case c if c < ' ' || c > '~' => "?"             // names only reach error messages
        case c => c.toString
      } + "\""

    /** a path as a Rust byte-string literal */
    private def bytes(pv: PathValue): String =
      pv.items.map { item =>
        val l = label(item)
        if l < 1 || l > 256 then throw Unsupported(s"${pv.show} has an item beyond a byte")
        f"\\x${l - 1}%02x"
      }.mkString("b\"", "", "\"")

    // ---- literal spaces: statics, each built once ---------------------------------------------------

    private val statics = mutable.LinkedHashMap.empty[SpaceValue, String]
    private def literal(sv: SpaceValue): String = statics.getOrElseUpdate(sv, s"L${statics.size}")

    // ---- routines: one Rust function per routine the plan keeps ---------------------------------------

    private val fnNames = mutable.LinkedHashMap.empty[String, String]
    private val pending = mutable.Queue.empty[String]
    private val fnDefs = new StringBuilder
    /** a routine's function name; `None` if the plan has no such routine */
    private def fn(name: String): Option[String] =
      plan.routines.get(name).map(_ => fnNames.getOrElseUpdate(name, { pending += name; s"r${fnNames.size}" }))

    // ---- values ---------------------------------------------------------------------------------------

    /** a byte of a path as the compiler knows it: a constant, or the head of the loop scope `id` — or
     *  (`Z`) the stretch of zipper parameter `k`'s path before where it was lent, which a depth parameter
     *  of the routine reads (see `depths`) */
    private enum Item:
      case K(b: Int)
      case H(id: Int)
      case Z(k: Int)

    /** what a graph node is in the generated code: a path (an expression of type `&[u8]`) or a space
     *  (of type `&Space`); `stable` values are the program's own constants.  A path's `items` are what
     *  the compiler knows of it byte by byte, when it knows its length */
    private enum Val:
      case P(rs: String, stable: Boolean = false, items: Option[Vector[Item]] = None)
      case S(rs: String, stable: Boolean = false)

    private def sp(x: Val): String = x match
      case Val.S(r, _) => r
      case Val.P(r, _, _) => throw IllegalStateException(s"a path where a space belongs: $r")
    private def pathVal(x: Val): Val.P = x match
      case p: Val.P => p
      case other => throw IllegalStateException(s"a space where a path belongs: $other")
    private def path(x: Val): String = pathVal(x).rs
    /** what a descent by `ds` adds to a cursor's trail, byte by byte: unknown where a path is, or holds a
     *  `Z` stretch (which only starts its own cursor's trail) */
    private def stepsOf(ds: Vector[Val.P]): Option[Vector[Item]] =
      ds.foldLeft(Option(Vector.empty[Item]))((a, d) => for x <- a; y <- d.items if !y.exists(_.isInstanceOf[Item.Z]) yield x ++ y)

    /** a path's length, as code: known when every item is a byte (a `Z` stretch is not) */
    private def len(p: Val.P): String =
      p.items.filterNot(_.exists(_.isInstanceOf[Item.Z])).fold(s"(${p.rs}).len()")(_.length.toString)
    /** a constant path, from its bytes */
    private def constant(bs: Vector[Int]): Val.P =
      Val.P(bs.map(b => f"\\x$b%02x").mkString("b\"", "", "\""), stable = true, Some(bs.map(Item.K(_))))
    private def constant(pv: PathValue): Val.P = constant(pv.items.toVector.map { item =>
      val l = label(item)
      if l < 1 || l > 256 then throw Unsupported(s"${pv.show} has an item beyond a byte")
      l - 1
    })
    /** a space expression's value, owned: a clone, which is a reference count */
    private def owned(rs: String): String = s"${recv(rs)}.clone()"
    /** a space expression as a method's receiver (which borrows it by itself) */
    private def recv(rs: String): String = rs.stripPrefix("&")
    /** the same, at the end of `scope`'s block: a value of its own is moved out (which keeps its trie
     *  uniquely owned, so the loop that receives it grows it in place) */
    private def ownedFrom(scope: Scope, rs: String): String =
      if rs.startsWith("&") && scope.locals(rs.drop(1)) then rs.drop(1) else owned(rs)
    private val none: Val.S = Val.S("&zp::EMPTY", stable = true)

    /** a read zipper the generated code moves: one a loop opens (`rzN`), or a routine's zipper
     *  parameter (`bN`, a `&mut`).  Every loop leaves it where it found it — it descends to each group
     *  and ascends again — so code reads it at the focus of the innermost loop around that code that
     *  moves it, and anywhere else at the focus it was opened or lent at.  `base` is that first focus's
     *  depth in the zipper's path (a parameter's is read once, if a slice of its path is taken). */
    private final class Cursor(val z: String, val param: Boolean):
      var base: () => String = () => "0"
      /** what the compiler knows of the path before `base`: a zipper parameter whose path from a depth
       *  is a path parameter's value starts with `Z(k)`, from the depth `from` */
      var origin: Option[Vector[Item]] = Some(Vector.empty)
      var from: String = ""
      private def stretch = origin.exists(_.headOption.exists(_.isInstanceOf[Item.Z]))
      /** the code for position `i` of a trail of this cursor */
      def pos(i: Int): String =
        if stretch && i == 0 then from
        else
          val o = if stretch then i - 1 else i
          val b = base()
          if b == "0" then o.toString else if o == 0 then b else s"$b + $o"
      /** borrowed, for a `join_into` */
      def ref: String = if param then s"&*$z" else s"&$z"
      /** lent to a call */
      def lend: String = if param then s"&mut *$z" else s"&mut $z"

    /** the space parameters each routine takes as a cursor: those a loop of its iterates over (through
     *  a head filter and `Unwrap`s), and those it passes on to a routine's cursor parameter — the least
     *  such assignment.  A routine with a stationary self-call, which compares its arguments with its
     *  parameters, takes spaces. */
    private lazy val zipped: Map[String, Set[Int]] =
      def stationary(g: RecursiveOpGraph): Boolean = g.nodes.exists {
        case Left(n) => n.operation == "Call" && n.constant.endsWith(Plan.Stationary)
        case Right(s) => stationary(s)
      }
      // per routine: the parameters its loops iterate over, and (callee, argument, parameter) for each
      // parameter it passes on as a space argument
      val scans = plan.routines.map { (k, f) =>
        val slots = (0 until f.mentions).flatMap(m => Plan.binder(f.graph, f.closed.refs.length + m).map(_ -> m)).toMap
        val sourced = mutable.Set.empty[Int]
        val passes = Vector.newBuilder[(String, Int, Int)]
        def param(chain: Vector[RecursiveOpGraph], c0: (Int, Int), filters: Boolean): Option[Int] =
          val node = (c: (Int, Int)) => chain(c._1).nodes(c._2)
          var c = if filters then Plan.filteredSource(c0, node).fold(c0)(_._1) else c0
          var more = true
          while more do node(c) match
            case Left(Node("Unwrap", _, _, Vector(x, _))) => c = x
            case _ => more = false
          if c._1 == 0 then slots.get(c._2) else None
        def go(chain: Vector[RecursiveOpGraph]): Unit = chain.last.nodes.foreach {
          case Left(n) if n.operation == "Call" && !n.constant.endsWith(Plan.Stationary) =>
            val spaces = n.inputs.filter(c => chain(c._1).nodes(c._2).fold(_.kind, _ => "space") != "path")
            for (c, i) <- spaces.zipWithIndex; m <- param(chain, c, filters = false) do passes += ((n.constant, i, m))
          case Right(sg) =>
            if sg.root.operation == "Iteration" || sg.root.operation == "Fold" then
              param(chain, sg.root.inputs(0), filters = true).foreach(sourced += _)
            go(chain :+ sg)
          case _ => ()
        }
        go(Vector(f.graph))
        k -> (stationary(f.graph), sourced.toSet, passes.result())
      }
      var z = scans.map((k, s) => k -> (if s._1 then Set.empty[Int] else s._2))
      var changed = true
      while changed do
        changed = false
        for (k, (st, _, ps)) <- scans if !st; (callee, i, m) <- ps if z.get(callee).exists(_(i)) && !z(k)(m) do
          z = z.updated(k, z(k) + m)
          changed = true
      z

    /** per routine, its path parameters passed as a depth: parameter `i` is zipper parameter `k`'s path
     *  from that depth to where the zipper was lent (`i -> k`), as in a decoder that recurses with its
     *  head so far and the rest below it, `r(h · b, t)`: the head is then the zipper's own path.  The
     *  candidates are the calls that pass a path ending in a loop's head with that loop's rest; a call
     *  that does not keep the law is recorded (`violated`) and the program emitted again without it. */
    lazy val depths: Map[String, Map[Int, Int]] = depths0.getOrElse {
      val found = mutable.Map.empty[String, mutable.Map[Int, Int]]
      def go(chain: Vector[RecursiveOpGraph]): Unit = chain.last.nodes.foreach {
        case Left(n) if n.operation == "Call" && plan.routines.contains(n.constant.stripSuffix(Plan.Stationary)) =>
          val name = n.constant.stripSuffix(Plan.Stationary)
          val node = (c: (Int, Int)) => chain(c._1).nodes(c._2)
          val kind = (c: (Int, Int)) => node(c).fold(_.kind, _ => "space")
          val pcs = n.inputs.filter(kind(_) == "path"); val scs = n.inputs.filter(kind(_) != "path")
          val zs = zipped.getOrElse(name, Set.empty)
          // a path that ends in a loop's head (or the constant its filter fixes), beside that loop's rest
          val rests = (1 until chain.length).flatMap(l => Plan.binder(chain(l), 1).map((l, _))).toSet
          for (c, i) <- pcs.zipWithIndex if node(c).left.exists(_.operation == "Concat") do
            for (a, k) <- scs.zipWithIndex if zs(k) && rests(a) do
              found.getOrElseUpdate(name, mutable.Map.empty).getOrElseUpdate(i, k)
        case Right(sg) => go(chain :+ sg)
        case _ => ()
      }
      plan.graphs.foreach(g => go(Vector(g)))
      // one path parameter per zipper parameter
      found.map((f, m) => f -> m.toVector.sortBy(_._1).distinctBy(_._2).toMap).toMap
    }
    val violated = mutable.Set.empty[(String, Int, Int)]

    private var scopes = 0
    /** the head byte's variable of each loop scope, by id */
    private val headVars = mutable.Map.empty[Int, String]

    /** how many lines a Rust function has so far */
    private final class Size:
      var lines = 0
    /** the function being written */
    private var fnSize = Size()

    /** lines of code, and nested blocks held by reference — written out once, by `render` — so a deep
     *  nest of loops costs its own size, not its size times its depth; indentation stops growing at 24
     *  levels for the same reason.  Its lines count towards the function it is part of. */
    private final class Block(indent0: String, size: Size = fnSize):
      val indent: String = indent0.take(48)
      private val parts = mutable.ArrayBuffer.empty[AnyRef]
      def line(s: String): Unit = { parts += (indent + s); size.lines += 1 }
      def lines(other: Block): Unit = parts += other
      def render(sb: StringBuilder): Unit = parts.foreach {
        case s: String => sb ++= s += '\n'
        case b: Block => b.render(sb)
      }

    /** one graph scope being emitted, node for node as `execT` runs it.  A node's code is written when
     *  the node is first needed — into its own scope's block, which precedes any loop that needs it,
     *  since a loop's text is appended only once its body is complete — so a node nothing reads costs
     *  nothing.  `nest` counts the loops around this scope in its Rust function; a `proxy` stands for a
     *  scope of another function and knows only the values passed in (see `outline`).  `params` are the
     *  function's own parameters, which a stationary self-call compares its arguments with. */
    private final class Scope(val g: RecursiveOpGraph, outer: Vector[Scope], b0: Block, binds: Int => Val,
                              uses: Uses, nest: Int, params: Vector[Val], proxy: Boolean = false):
      val chain: Vector[Scope] = outer :+ this
      /** the block the node being computed goes to: this scope's own, or — for a node only a test reads —
       *  the test's (`home`) */
      private var b: Block = b0
      private val home = mutable.Map.empty[Int, Block]
      /** nodes only one node of this scope reads, through the nodes in this set (see `onlyFor`) */
      private val exclusive = mutable.Map.empty[Int, Int]
      val id: Int = { scopes += 1; scopes }
      /** the spaces this scope's block binds with `let` */
      val locals: mutable.Set[String] = mutable.Set.empty
      /** the node whose value each local is (a node that passes another's value on — `Range` of the
       *  whole, `Union` with ∅ — owns none) */
      private val owner = mutable.Map.empty[String, Int]
      private val vals = new Array[Val](g.nodes.length)
      def fill(j: Int, x: Val): Unit = vals(j) = x
      /** whether node `j`'s value is computed (or, in a proxy, passed in) */
      def ready(j: Int): Boolean = vals(j) != null
      private val slot: Map[Int, Int] = g.nodes.iterator.zipWithIndex
        .collect { case (Left(n), j) if n.operation.startsWith("Extract") => j }.zipWithIndex.toMap
      /** the cursor this loop scope moves, if any, and what the compiler knows of the cursor's path, from
       *  its base, at this scope's groups */
      var moves: Cursor = null
      var trail: Option[Vector[Item]] = Some(Vector.empty)
      /** the binder nodes that are a cursor's focus — a loop's rest, a zipper parameter — and read there */
      val foci: mutable.Map[Int, Cursor] = mutable.Map.empty
      /** whether this scope's code runs at most once per run of the scope around it: a test's body */
      var once = false
      /** a loop scope's head, as the compiler knows it */
      var headItem: Option[Item] = None

      def at(c: (Int, Int)): Val = atIn(c, b)
      /** node `c`, read by code in block `into` of this scope: a lazy node of a scope around is forced there */
      private def atIn(c: (Int, Int), into: Block): Val =
        val x =
          if c._1 < g.level && chain(c._1).isLazy(c._2) then forced.getOrElseUpdate((into, c), chain(c._1).force(c._2, into))
          else chain(c._1).demand(c._2)
        chain.drop(c._1).find(_.detached).fold(x)(_.unslice(x))
      def node(c: (Int, Int)): Either[Node[(Int, Int)], RecursiveOpGraph] = chain(c._1).g.nodes(c._2)
      def kindOf(c: (Int, Int)): String = node(c).fold(_.kind, _ => "space")

      // ---- lazy nodes ([[Plan.lazyNodes]]): each computed the first time a loop inside needs it, into a
      // `OnceCell` declared where the node would be computed, beside the closure that computes it, called
      // where it is read.  A loop between may have moved a cursor of this scope or one around by then, so
      // the closure reads none (`detached`), and a node that needs a value of this scope only a cursor
      // holds (`foci`: a loop's rest) is not lazy

      private lazy val lazies: Set[Int] = if proxy then Set.empty else Plan.lazyNodes(g, node).filterNot(readsFocus)
      /** each lazy node's cell and closure */
      private val cells = mutable.Map.empty[Int, (String, String)]
      /** the lazy nodes of scopes around read in each block of this scope, set there by now */
      private val forced = mutable.Map.empty[(Block, (Int, Int)), Val]
      /** whether this scope computes a lazy node in its closure (see `force`), and the block before the
       *  closure, where a path that is a slice of a cursor's path around is copied out: the closure
       *  borrows no zipper, which the code after it moves */
      private var detached = false
      private var pre: Block = null
      def unslice(x: Val): Val = x match
        case Val.P(rs, false, items) if rs.contains(".path()") =>
          val q = v("p"); pre.line(s"let $q = zp::path($rs);"); Val.P(s"&$q", items = items)
        case other => other
      def isLazy(j: Int): Boolean = vals(j) == null && lazies(j) && !foci.contains(j)
      private def readsFocus(j: Int): Boolean =
        val seen = mutable.Set.empty[Int]
        def go(k: Int): Boolean = seen.add(k) && vals(k) == null && (foci.contains(k) || (g.nodes(k) match
          case Left(n) => n.inputs.exists(c => c._1 == g.level && go(c._2))
          case Right(sg) => (sg.root.inputs ++ externalRefs(sg)).exists(c => c._1 == g.level && go(c._2))))
        go(j)
      /** lazy node `j`, read in block `into` (code that runs inside this scope's): its cell's value, set
       *  there if it is not yet */
      def force(j: Int, into: Block): Val =
        val (cell, mk) = cells.getOrElseUpdate(j, {
          val c = v("lz"); val mk = v("mk")
          val db = home.getOrElse(j, b0)
          val fb = Block(db.indent + "  ")
          val s = Scope(g, outer, fb, binds, uses, nest, params)
          s.detached = true
          s.pre = db
          for k <- vals.indices if vals(k) != null do s.fill(k, vals(k))
          val x = sp(s.demand(j))
          fb.line(ownedFrom(s, x))
          db.line(s"let $c = std::cell::OnceCell::<zp::Space>::new();")
          db.line(s"let $mk = |rt: &mut zp::Rt| -> zp::Space {")
          db.lines(fb)
          db.line("};")
          (c, mk)
        })
        into.line(s"if $cell.get().is_none() { let _ = $cell.set($mk(rt)); }")
        val r = v("s")
        into.line(s"let $r = $cell.get().unwrap();")
        Val.S(r)

      def demand(j: Int): Val =
        if vals(j) == null then
          if proxy then throw IllegalStateException(s"an outlined loop reads ${(g.level, j)}, which it was not passed")
          val saved = b
          b = home.getOrElse(j, b0)
          try
            vals(j) = g.nodes(j) match
              case Left(n) if n.operation.startsWith("Extract") => foci.get(j) match
                // a cursor's focus as a space of its own, read where this scope's code runs: at the focus
                case Some(cur) => local(s"${cur.z}.make_map()")
                case None => binds(slot(j))
              case Left(n) => op(j, n)
              case Right(sg) => loop(sg)
            vals(j) match
              case Val.S(rs, _) if rs.startsWith("&") && locals(rs.drop(1)) => owner.getOrElseUpdate(rs.drop(1), j)
              case _ => ()
          finally b = saved
        vals(j)

      def result(): Val = at(Plan.result(g))

      // ---- cursors --------------------------------------------------------------------------------

      /** the cursor whose focus node `c` is, if code here finds it there: no loop between `c`'s scope and
       *  this one moves it (none, for a scope a lazy node's code runs in: see `force`) */
      def focus(c: (Int, Int)): Option[Cursor] =
        if chain.drop(c._1).exists(_.detached) then None
        else chain(c._1).foci.get(c._2).filter(cur => chain.drop(c._1 + 1).forall(_.moves ne cur))

      /** what the compiler knows of `cur`'s path here, from its base */
      private def trailOf(cur: Cursor): Option[Vector[Item]] =
        chain.reverseIterator.find(_.moves eq cur).fold(cur.origin)(_.trail)

      /** a path known byte by byte as a stretch of a cursor's path here: that slice of the path, which is
       *  valid wherever this scope's values are read, since loops inside only descend below it */
      private def slice(items: Vector[Item]): Option[String] =
        if !items.exists(_.isInstanceOf[Item.H]) then None
        else
          // in a lazy node's closure, only the cursors it opens itself (see `unslice`)
          val curs = chain.drop(chain.lastIndexWhere(_.detached) + 1).flatMap(s => Option(s.moves).toVector ++ s.foci.values).distinct
          curs.iterator.flatMap(cur => trailOf(cur).map(_.indexOfSlice(items)).filter(_ >= 0).map { i =>
            s"&${cur.z}.path()[${cur.pos(i)}..${cur.pos(i + items.length)}]"
          }).nextOption()

      /** what the compiler knows of path node `c`, byte by byte, without computing it */
      def itemsOf(c: (Int, Int)): Option[Vector[Item]] =
        if chain(c._1).ready(c._2) then pathVal(at(c)).items
        else node(c) match
          case Left(Node("Constant", k, _, _)) => constant(LiteralCodec.decodeConst(k)).items
          case Left(Node("Concat", _, _, Vector(a, b))) => for x <- itemsOf(a); y <- itemsOf(b) yield x ++ y
          case Left(n) if n.operation.startsWith("Extract") && Plan.binder(chain(c._1).g, 0).contains(c._2) && chain(c._1).headItem.isDefined =>
            chain(c._1).headItem.map(Vector(_))
          case Left(n) if n.operation.startsWith("Extract") => pathVal(at(c)).items
          case _ => None

      /** path node `c` as code here: a slice of a cursor's path when it is a stretch of one — nothing
       *  computed — and its value otherwise */
      def pathAt(c: (Int, Int)): Val.P =
        itemsOf(c).flatMap(is => slice(is).map(rs => Val.P(rs, items = Some(is)): Val.P)).getOrElse(pathVal(at(c)))

      /** path `p` beside a mutable use of `cur`: copied out first if it is a slice of `cur`'s path */
      private def detached(p: Val.P, cur: Cursor, into: Block): String =
        if p.rs.contains(s"${cur.z}.path()") then { val q = v("p"); into.line(s"let $q = zp::path(${p.rs});"); s"&$q" }
        else p.rs

      /** where code reads the space at `c` from: a cursor at its focus, or (`cur` none) a zipper opened on
       *  the space `open` — either after descending `descents`, each `Unwrap` around it a descent */
      private final case class Reader(cur: Option[Cursor], open: String, descents: Vector[Val.P])
      private def reader(c0: (Int, Int)): Reader =
        // down to a cursor; or, without one, to a value already computed (in an outlined loop: passed in)
        def walk(stop: ((Int, Int)) => Boolean): ((Int, Int), Vector[(Int, Int)]) =
          var c = c0
          var ds = List.empty[(Int, Int)]
          var more = true
          while more && !stop(c) do node(c) match
            case Left(Node("Unwrap", _, _, Vector(x, p))) => ds ::= p; c = x
            case _ => more = false
          (c, ds.toVector)
        def descents(ds: Vector[(Int, Int)]) = ds.map(pathAt).filterNot(_.items.contains(Vector.empty))
        // an outer value (or `Unwrap` of one) is read by a zipper standing in its own scope, which the
        // code here descends from and ascends to again, rather than by one opened on each pass
        val (c, ds) = walk(x => focus(x).isDefined || x._1 < g.level && chain(x._1).stands(x._2))
        focus(c) match
          case Some(cur) => Reader(Some(cur), "", descents(ds))
          case None =>
            val (c2, ds2) = walk(x => chain(x._1).ready(x._2))
            Reader(None, sp(at(c2)), descents(ds2))

      /** whether node `j` of this scope can have a zipper standing at it, read from loops inside: a
       *  space, read where no cursor is (a zipper there needs no zipper of its own), opened on first use */
      def stands(j: Int): Boolean =
        !proxy && !detached && (foci.contains(j) || (kindOf((g.level, j)) != "path" && !isLazy(j) && {
          val rd = reader((g.level, j))
          rd.cur.isEmpty && rd.open != none.rs && {
            // in the block node j is computed in: the scope's own, or a test's (then only it reads j)
            val z = v("z"); val blk = home.getOrElse(j, b0)
            blk.line(s"let mut $z = ${recv(rd.open)}.read_zipper();")
            rd.descents.foreach(d => blk.line(s"$z.descend_to(${d.rs});"))
            val cur = Cursor(z, param = false)
            // its path holds the descents: its trail starts with them (unknown if one is)
            cur.origin = stepsOf(rd.descents)
            foci(j) = cur
            true
          }
        }))

      /** a loop's groups: where it reads them, the head filter (`& mask`), and its head if the filter fixes it */
      private def groups(src: (Int, Int)): (Reader, String, Option[Int]) =
        val filtered = Plan.filteredSource(src, node)
        val heads = filtered.fold("")((_, keep, hs) => s" & ${maskOf(keep, hs)}")
        val known = filtered.collect { case (_, true, hs) if hs.size == 1 => label(hs.head) - 1 }
        (reader(filtered.fold(src)(_._1)), heads, known)

      /** whether a node in loop `sg` reads its `k`-th binder */
      private def reads(sg: RecursiveOpGraph, k: Int): Boolean = Plan.binder(sg, k).exists { j =>
        def go(x: RecursiveOpGraph): Boolean = x.nodes.exists {
          case Left(n) => n.inputs.contains((sg.level, j))
          case Right(s) => s.root.inputs.contains((sg.level, j)) || go(s)
        }
        Plan.result(sg) == (sg.level, j) || go(sg)
      }

      // ---- nodes ----------------------------------------------------------------------------------

      /** the operands of the union tree under node j: its single-use, not yet emitted `Union`s flattened */
      private def unionLeaves(j: Int): Vector[(Int, Int)] =
        val Left(n) = g.nodes(j): @unchecked
        n.inputs.flatMap { c =>
          if c._1 == g.level && c._2 != j && vals(c._2) == null && uses(g, c._2) == 1 then
            g.nodes(c._2) match
              case Left(Node("Union", _, _, _)) => unionLeaves(c._2)
              case _ => Vector(c)
          else Vector(c)
        }

      /** how many nodes of this scope read node `c` of it, the scope's own result counted as read once
       *  (by the scope) and the pass-through `Union(x, x)`s above it not at all: nothing computes them */
      private def readers(c: (Int, Int)): Int =
        if c == Plan.result(g) then
          val through = g.nodes.count {
            case Left(Node("Union", _, _, Vector(x, y))) => x == c && y == c
            case _ => false
          }
          uses(g, c._2) - 2 * through + 1
        else uses(g, c._2)

      /** whether node `c` is this scope's, read only once, and not computed yet */
      private def sole(c: (Int, Int)): Boolean =
        c._1 == g.level && vals(c._2) == null && (readers(c) == 1 || exclusive.get(c._2).exists(l => readersOf(c._2) == Set(l)))

      /** the nodes of this scope that read each node of it (a nested scope reading for its subtree; the
       *  scope's result read by the scope, -1) */
      private lazy val readersOf: Array[Set[Int]] =
        val rs = Array.fill(g.nodes.length)(Set.empty[Int])
        def read(c: (Int, Int), k: Int): Unit = if c._1 == g.level then rs(c._2) += k
        for (ng, k) <- g.nodes.zipWithIndex do ng match
          case Left(n) => n.inputs.foreach(read(_, k))
          case Right(sg) => (sg.root.inputs ++ externalRefs(sg)).foreach(read(_, k))
        read(Plan.result(g), -1)
        rs

      /** the nodes from `cs` down that are not computed yet and that only node `l` (a test) and each other
       *  read — what can be computed under the test rather than before it */
      private def onlyFor(cs: Seq[(Int, Int)], l: Int): Set[Int] =
        if proxy then return Set.empty
        val cand = mutable.Set.empty[Int]
        def reach(j: Int): Unit =
          if vals(j) == null && !cand(j) && !g.nodes(j).left.exists(_.operation.startsWith("Extract")) then
            cand += j
            val ins = g.nodes(j) match
              case Left(n) => n.inputs
              case Right(sg) => sg.root.inputs ++ externalRefs(sg)
            ins.filter(_._1 == g.level).foreach(x => reach(x._2))
        cs.filter(_._1 == g.level).foreach(c => reach(c._2))
        var changed = true
        while changed do
          val out = cand.filter(j => !readersOf(j).forall(k => k == l || cand(k)))
          changed = out.nonEmpty
          cand --= out
        cand.toSet

      /** the nodes from `cs` down that only node `l` (a test) reads computed into `block`, the test's, not
       *  before it — and written in place by `sink`; whether `cs`' first is one */
      private def placeIn(cs: Seq[(Int, Int)], l: Int, block: Block): Boolean =
        val d = onlyFor(cs, l)
        for j <- d do { home(j) = block; exclusive(j) = l }
        cs.headOption.exists(c => c._1 == g.level && d(c._2))

      /** whether node `j` is one only a test reads, not computed yet */
      def only(j: Int): Boolean = exclusive.get(j).exists(l => readersOf(j) == Set(l)) && vals(j) == null

      /** the index of nested scope `sg` among this scope's nodes */
      private def indexOf(sg: RecursiveOpGraph): Int = g.nodes.indexWhere(_.fold(_ => false, _ eq sg))

      private def local(e: String): Val = { val s = v("s"); b.line(s"let $s = $e;"); locals += s; Val.S(s"&$s") }

      /** a set operation over these operands, computed once in the block it goes to: distribution can
       *  recreate an operation the graph already shares (`(a ∪ b) ∩ c` next to `a ∩ c`) */
      private val pure = mutable.Map.empty[(Block, String), Val]
      private def operation(e: String): Val = pure.get((b, e)) match
        case Some(x) =>
          // a value two nodes have: neither may move it
          owner(sp(x).stripPrefix("&")) = -1
          x
        case None => val x = local(e); pure((b, e)) = x; x

      /** the union of these spaces: one owned trie grown in place */
      private def unionOf(xs: Vector[String]): Val =
        if xs.length == 1 then Val.S(xs.head)
        else
          val s = v("s")
          b.line(s"let mut $s = ${owned(xs.head)};")
          for x <- xs.tail do b.line(s"zp::grow(&mut $s, ${owned(x)});")
          locals += s
          Val.S(s"&$s")

      /** a space of its own, written by `write` through a write zipper: the lines `write` appends to the
       *  block it is given follow every value they read, which is computed into this scope's block first */
      private def built(write: (String, Block) => Unit): Val =
        val s = v("s"); val wz = v("wz")
        val wb = Block(b.indent + "  ")
        write(wz, wb)
        b.line(s"let mut $s = zp::Space::new();")
        b.line("{")
        b.line(s"  let mut $wz = $s.write_zipper();")
        b.lines(wb)
        b.line("}")
        locals += s
        Val.S(s"&$s")

      /** whether node `c` is part of a value that a write zipper writes in place rather than joins */
      private def inPlace(c: (Int, Int)): Boolean =
        focus(c).isDefined || sole(c) && (node(c) match
          case Left(Node("Wrap" | "Singleton" | "Unwrap", _, _, _)) => true
          case Left(Node("Composition", _, _, Vector(s, _))) => node(s).left.exists(_.operation == "Singleton")
          case Right(sg) => sg.root.operation == "Iteration" || sg.root.operation == "Fold"
          case _ => false)

      /** node `c`'s paths joined into the write zipper `wz` at its focus, by lines appended to `into`
       *  (their operands are computed first, into their scopes' blocks).  A node read only here is
       *  written in place: a union operand by operand, a `Wrap` below its path, a singleton as one value,
       *  an `Unwrap` and a cursor's focus joined from a zipper, a loop group by group into `wz`.  Anything
       *  else is computed and joined. */
      def sink(c: (Int, Int), wz: String, into: Block): Unit =
        def below(p: Val.P, x: (Int, Int)): Unit =
          if p.items.contains(Vector.empty) then sink(x, wz, into)
          else
            into.line(s"$wz.descend_to(${p.rs});")
            sink(x, wz, into)
            into.line(s"$wz.ascend(${len(p)});")
        focus(c) match
          case Some(cur) => into.line(s"$wz.join_into(${cur.ref});")
          case None => node(c) match
            // descended to and set, not `set_val_at`: PathMap's write zipper loses paths (and miscounts
            // them) when `set_val_at` writes below a focus that is not the root (docs/PATHMAP.md §8)
            case Left(Node("Singleton", _, _, Vector(pc))) =>
              val p = pathAt(pc)
              if p.items.contains(Vector.empty) then into.line(s"$wz.set_val(());")
              else
                into.line(s"$wz.descend_to(${p.rs});")
                into.line(s"$wz.set_val(());")
                into.line(s"$wz.ascend(${len(p)});")
            case Left(n) if n.kind == "space" && sole(c) => n.operation match
              case "Empty" => ()
              case "Union" => sinkAll(unionLeaves(c._2), wz, into)
              case "Wrap" => below(pathAt(n.inputs(1)), n.inputs(0))
              case "Composition" => (node(n.inputs(0)), node(n.inputs(1))) match
                case (Left(Node("Singleton", _, _, Vector(pc))), _) => below(pathAt(pc), n.inputs(1))
                // a test's `{ε}` times y, on either side: y if the test holds
                case (Right(sg), _) if guard(sg).isDefined && !outlining => guarded(sg, c._2, n.inputs(1), wz, into)
                case (_, Right(sg)) if guard(sg).isDefined && !outlining => guarded(sg, c._2, n.inputs(0), wz, into)
                case _ =>
                  val x = sp(at(n.inputs(0))); val y = sp(at(n.inputs(1)))
                  if x != none.rs && y != none.rs then into.line(s"zp::cat_into(&mut $wz, $x, $y);")
              case "Unwrap" =>
                val rd = reader(c)
                rd.cur match
                  case Some(cur) =>
                    val ds = rd.descents.map(d => detached(d, cur, into))
                    ds.foreach(d => into.line(s"${cur.z}.descend_to($d);"))
                    into.line(s"$wz.join_into(${cur.ref});")
                    if ds.nonEmpty then into.line(s"${cur.z}.ascend(${rd.descents.map(len).mkString(" + ")});")
                  case None if rd.open == none.rs => ()
                  case None =>
                    val z = v("rz")
                    into.line("{")
                    into.line(s"  let mut $z = ${recv(rd.open)}.read_zipper();")
                    rd.descents.foreach(d => into.line(s"  $z.descend_to(${d.rs});"))
                    into.line(s"  $wz.join_into(&$z);")
                    into.line("}")
              case _ => joined(c, wz, into)
            case Right(sg) if sole(c) && !outlining && sg.root.operation == "Iteration" => iterationInto(sg, wz, into)
            case Right(sg) if sole(c) && !outlining && sg.root.operation == "Fold" => foldInto(sg, wz, into)
            // a node of a scope around that only the test this code is under reads: written in place too
            case _ if c._1 < g.level && chain(c._1).only(c._2) && chain.drop(c._1 + 1).forall(_.once) => chain(c._1).sink(c, wz, into)
            case _ => joined(c, wz, into)

      /** a union's operands joined into `wz`: those written in place first, then values of their own
       *  (moved in), and shared ones (clones, a cursor's subtrie) last — PathMap's write zipper copies
       *  every shared node it descends through, and a shared value joined first would be descended through */
      private def sinkAll(leaves: Vector[(Int, Int)], wz: String, into: Block): Unit =
        val (shared, own) = leaves.partition(x => focus(x).isDefined || !sole(x))
        val (written, values) = own.partition(inPlace)
        (written ++ values ++ shared).foreach(sink(_, wz, into))

      /** node `c` computed, and joined into `wz` — moved there if nothing else reads it */
      private def joined(c: (Int, Int), wz: String, into: Block): Unit =
        val rs = sp(at(c))
        if rs != none.rs then
          val moved = c._1 == g.level && readers(c) == 1 && rs.startsWith("&") && owner.get(rs.drop(1)).contains(c._2)
          // a moved value is gone: an equal operation later is computed again
          if moved then pure.filterInPlace((_, x) => x != Val.S(rs))
          into.line(s"$wz.join_map_into(${if moved then rs.drop(1) else owned(rs)});")

      private def op(j: Int, n: Node[(Int, Int)]): Val =
        def in(i: Int): Val = at(n.inputs(i))
        def two(f: String): Val = { val x = sp(in(0)); val y = sp(in(1)); operation(s"zp::$f($x, $y)") }
        // `(a ∪ b) ∩ c` as `(a ∩ c) ∪ (b ∩ c)`, and `(a ∪ b) <| c` likewise (for ∩ either side): a union
        // read only here is never built, so a small `c` bounds the work, where the union of two large
        // operands would cost them both (ZipperScaleBench's `(x ∪ y) ∩ z`)
        def distributed(f: String): Option[Val] =
          def union(c: (Int, Int)): Option[Vector[(Int, Int)]] =
            if c._1 == g.level && vals(c._2) == null && uses(g, c._2) == 1 then g.nodes(c._2) match
              case Left(Node("Union", _, _, _)) => Some(unionLeaves(c._2))
              case _ => None
            else None
          val (leaves, other) = union(n.inputs(0)) match
            case Some(ls) => (ls, n.inputs(1))
            case None if f == "inter" => (union(n.inputs(1)).getOrElse(Vector.empty), n.inputs(0))
            case None => (Vector.empty, n.inputs(1))
          if leaves.isEmpty then None
          else
            val y = sp(at(other))
            Some(unionOf(leaves.map(c => sp(operation(s"zp::$f(${sp(at(c))}, $y)")))))
        // what the optimizer leaves of an empty operand: the operation's value without computing it
        def empty(i: Int): Boolean = node(n.inputs(i)) match
          case Left(Node("Empty", _, _, _)) => true
          case _ => false
        // the empty path, as a constant
        def epsilon(i: Int): Boolean = node(n.inputs(i)) match
          case Left(Node("Constant", k, _, _)) => LiteralCodec.decodeConst(k).items.isEmpty
          case _ => false
        if n.kind == "space" && n.inputs.nonEmpty then n.operation match
          case "Union" if n.inputs.length == 2 && empty(0) => return in(1)
          case "Union" if n.inputs.length == 2 && empty(1) => return in(0)
          case "Intersection" | "Restriction" | "Composition" if empty(0) || empty(1) => return none
          case "Subtraction" | "Raffination" if empty(1) => return in(0)
          case "Subtraction" | "Raffination" | "Wrap" | "Unwrap" | "TailsUnion" | "TailsIntersection" | "Range" if empty(0) => return none
          case "Wrap" | "Unwrap" if epsilon(1) => return in(0)
          case _ => ()
        n.operation match
          case "Constant" => constant(LiteralCodec.decodeConst(n.constant))
          case "Concat" =>
            val x = pathVal(in(0)); val y = pathVal(in(1))
            val items = for a <- x.items; c <- y.items yield a ++ c
            if x.items.contains(Vector.empty) then y
            else if y.items.contains(Vector.empty) then x
            else items match
              // constant bytes: a literal; a stretch of a cursor's path: a slice of it
              case Some(is) if is.forall(_.isInstanceOf[Item.K]) => constant(is.collect { case Item.K(b) => b })
              case _ => items.flatMap(slice) match
                case Some(rs) => Val.P(rs, items = items)
                case None => items.filter(_.forall { case Item.H(id) => headVars.contains(id); case Item.Z(_) => false; case _ => true }) match
                  // bytes the compiler knows and heads of loops around: an array
                  case Some(is) =>
                    val p = v("p")
                    b.line(s"let $p = [${is.map { case Item.K(k) => f"0x$k%02x"; case Item.H(id) => headVars(id); case Item.Z(_) => "" }.mkString(", ")}];")
                    Val.P(s"&$p", items = items)
                  case None => val p = v("p"); b.line(s"let $p = zp::cat_path(${x.rs}, ${y.rs});"); Val.P(s"&$p", items = items)
          case "Empty" => none
          case "Literal" => Val.S(s"&${literal(LiteralStore.resolve(n.constant))}", stable = true)
          case "Singleton" => node(n.inputs(0)) match
            // a constant's singleton is a literal
            case Left(Node("Constant", k, _, _)) => Val.S(s"&${literal(SpaceValue(Set(LiteralCodec.decodeConst(k))))}", stable = true)
            case _ => local(s"zp::single(${path(in(0))})")
          case "Union" =>
            val leaves = unionLeaves(j)
            if leaves.exists(inPlace) then built((wz, wb) => sinkAll(leaves, wz, wb))
            else unionOf(leaves.map(c => sp(at(c))))
          case "Intersection" => distributed("inter").getOrElse(two("inter"))
          case "Subtraction" => two("sub")
          case "Restriction" => distributed("res").getOrElse(two("res"))
          case "Raffination" => two("raf")
          case "Composition" => (node(n.inputs(0)), node(n.inputs(1))) match
            case (Left(Node("Singleton", _, _, Vector(pc))), _) =>       // a constant-length prefix: Wrap
              val p = path(at(pc)); local(s"zp::wrap(${sp(in(1))}, $p)")
            case (Right(sg), _) if guard(sg).isDefined && !outlining =>
              built((wz, wb) => guarded(sg, j, n.inputs(1), wz, wb))
            case (_, Right(sg)) if guard(sg).isDefined && !outlining =>
              built((wz, wb) => guarded(sg, j, n.inputs(0), wz, wb))
            case _ => two("cat")
          case "Wrap" => local(s"zp::wrap(${sp(in(0))}, ${pathAt(n.inputs(1)).rs})")
          case "Unwrap" =>
            // read from a zipper: the cursor at its source's focus, descended and ascended again
            reader((g.level, j)) match
              case Reader(Some(cur), _, ds) =>
                val ps = ds.map(d => detached(d, cur, b))
                ps.foreach(p => b.line(s"${cur.z}.descend_to($p);"))
                val s = local(s"${cur.z}.make_map()")
                if ps.nonEmpty then b.line(s"${cur.z}.ascend(${ds.map(len).mkString(" + ")});")
                s
              case Reader(None, open, ds) if ds.length == 1 => local(s"zp::unwrap($open, ${ds.head.rs})")
              case Reader(None, open, ds) if ds.isEmpty => Val.S(open)
              case Reader(None, open, ds) =>
                local(s"{ let mut z = ${recv(open)}.read_zipper(); ${ds.map(d => s"z.descend_to(${d.rs}); ").mkString}z.make_map() }")
          case "TailsUnion" => local(s"zp::tails_union(${sp(in(0))})")
          case "TailsIntersection" => local(s"zp::tails_inter(${sp(in(0))})")
          case "Range" =>
            val Array(lo, hi) = n.constant.split(",", 2).map(_.trim.toInt)
            Plan.slice(lo, hi) match
              case Slice.All => in(0)
              case Slice.Nothing => none
              case Slice.Take(from, until) => local(s"zp::take(${sp(in(0))}, $from, ${until.fold("usize::MAX")(_.toString)})")
              case Slice.Dynamic(lo, hi) => local(s"zp::range(${sp(in(0))}, $lo, $hi)")
          case "Call" => call(n)
          case other => throw Unsupported(s"no Rust for the graph operation $other")

      /** a call: path arguments by reference, space arguments by reference or — to a zipper parameter — a
       *  zipper: the cursor at the argument's focus (descended to it, and ascended after the call), or one
       *  opened on the argument */
      private def call(n: Node[(Int, Int)]): Val =
        val name = n.constant.stripSuffix(Plan.Stationary)
        val pcs = n.inputs.filter(kindOf(_) == "path")
        val scs = n.inputs.filter(kindOf(_) != "path")
        fn(name) match
          case None => local(s"zp::no_routine(${str(name)})")
          case Some(_) if plan.routines(name).refs != pcs.length || plan.routines(name).mentions != scs.length =>
            throw Unsupported(s"a call of $name with ${pcs.length + scs.length} arguments for " +
                              s"${plan.routines(name).refs + plan.routines(name).mentions} parameters")
          case Some(f) =>
            val zs = zipped.getOrElse(name, Set.empty)
            val dps = depths.getOrElse(name, Map.empty)
            // every value the arguments read is computed before a cursor moves to an argument (a path
            // passed as a depth is not computed at all)
            val ps = pcs.zipWithIndex.map((c, i) => if dps.contains(i) then Val.P("", items = itemsOf(c)): Val.P else pathAt(c))
            val lent = mutable.ArrayBuffer.empty[(Cursor, Vector[Val.P])]
            // per zipper argument: the cursor's trail where it is lent, and its positions as code
            val trails = mutable.Map.empty[Int, (Option[Vector[Item]], Int => String)]
            val ss = scs.zipWithIndex.map { (c, i) =>
              if !zs(i) then sp(at(c))
              else reader(c) match
                case Reader(Some(cur), _, ds) if !lent.exists(_._1 eq cur) =>
                  lent += (cur -> ds)
                  trails(i) = (for t <- trailOf(cur); d <- stepsOf(ds) yield t ++ d, cur.pos)
                  cur.lend
                case Reader(None, open, ds) =>
                  trails(i) = (stepsOf(ds), _.toString)
                  if ds.isEmpty then s"&mut ${recv(open)}.read_zipper()"
                  else s"&mut { let mut z = ${recv(open)}.read_zipper(); ${ds.map(d => s"z.descend_to(${d.rs}); ").mkString}z }"
                case _ => s"&mut ${recv(sp(at(c)))}.read_zipper()"
            }
            // a path parameter passed as a depth: where the argument starts in its zipper argument's path,
            // which it must end
            val pargs = ps.zipWithIndex.map { (p, i) =>
              dps.get(i) match
                case None => p.rs
                case Some(k) => (trails.get(k), p.items) match
                  case (Some((Some(t), pos)), Some(a)) if t.endsWith(a) => pos(t.length - a.length)
                  case _ => violated += ((name, i, k)); "0"
            }
            // a path that is a slice of a lent cursor's path is copied out first
            def safe(rs: String) = if lent.exists((cur, _) => rs.contains(s"${cur.z}.path()")) then s"&zp::path($rs)" else rs
            val args = pargs.map(safe) ++ ss
            val descended = lent.filter(_._2.nonEmpty).toVector
            for (cur, ds) <- descended; d <- ds do b.line(s"${cur.z}.descend_to(${detached(d, cur, b)});")
            val call = s"$f(rt${args.map(", " + _).mkString})"
            val out =
              if !n.constant.endsWith(Plan.Stationary) then local(call)
              else
                // the stationary-argument rule: ∅ when the arguments are the function's own parameters
                // (an argument that is its parameter, passed on, needs no test)
                val same = (pargs ++ ss).zip(params).collect {
                  case (x, Val.P(p, _, _)) if x != p => s"zp::path($x)[..] == $p[..]"
                  case (x, Val.S(p, _)) if x != p => s"zp::equal($x, $p)"
                }
                if same.isEmpty then none
                else local(s"if ${same.mkString(" && ")} { zp::Space::new() } else { $call }")
            for (cur, ds) <- descended do b.line(s"${cur.z}.ascend(${ds.map(len).mkString(" + ")});")
            out

      /** a loop that is a test ([[Plan.test]]) — `{ε}` if its source has a path that deep, ∅ otherwise:
       *  the guard `Range(x, -1, 0).iter(_, _, {ε})` on a hoisted value, and the loops around one that
       *  the value left — its source and depth, read from the source's groups */
      private def guard(sg: RecursiveOpGraph): Option[((Int, Int), Int)] = Plan.test(sg, node)

      /** whether the source `rd` has a path of `depth` items or more, the first among `heads`, as code
       *  (lines it needs go to `into`): the cursor descends to the groups' parent and back, and searches
       *  below them, so it is where it was after the test */
      private def hasGroup(rd: Reader, heads: String, into: Block, depth: Int = 1): String =
        def has(z: String, lend: String) =
          if depth == 1 then s"!($z.child_mask()$heads).is_empty_mask()"
          else s"zp::has_depth($lend, ${if heads.isEmpty then "zp::ALL" else heads.stripPrefix(" & ")}, $depth)"
        rd.cur match
          case Some(cur) if rd.descents.isEmpty => has(cur.z, cur.lend)
          case Some(cur) =>
            val t = v("g")
            val ds = rd.descents.map(d => detached(d, cur, into))
            into.line(s"let $t = { ${ds.map(d => s"${cur.z}.descend_to($d); ").mkString}let t = ${has(cur.z, cur.lend)}; ${cur.z}.ascend(${rd.descents.map(len).mkString(" + ")}); t };")
            t
          case None =>
            val t = v("g")
            into.line(s"let $t = { let mut z = ${recv(rd.open)}.read_zipper(); ${rd.descents.map(d => s"z.descend_to(${d.rs}); ").mkString}${has("z", "&mut z")} };")
            t

      /** `guard · y` (node `k`) written into `wz`: `y` if the guard's test holds — `y`, with what only it
       *  reads, computed under that test */
      private def guarded(sg: RecursiveOpGraph, k: Int, y: (Int, Int), wz: String, into: Block): Unit =
        val (src, depth) = guard(sg).get
        val (rd, heads, _) = groups(src)
        if rd.cur.isEmpty && rd.open == none.rs then return
        val tb = Block(into.indent + "  ")
        val test = hasGroup(rd, heads, into, depth)
        if placeIn(Seq(y), k, tb) then sink(y, wz, tb) else
          val x = sp(atIn(y, tb))
          if x != none.rs then tb.line(s"$wz.join_map_into(${owned(x)});")
        into.line(s"if $test {")
        into.lines(tb)
        into.line("}")

      // ---- loops ----------------------------------------------------------------------------------

      /** whether a loop here is a function of its own: loops nest [[FstBackend.outlineDepth]] deep in
       *  this function, or it already has [[outlineLines]] lines — a compiler's time grows faster than a
       *  function's size and the depth of its nested scopes, and the translated programs nest a thousand
       *  loops, or run thousands in a row */
      private def outlining: Boolean = nest >= FstBackend.outlineDepth || fnSize.lines > outlineLines

      private def loop(sg: RecursiveOpGraph): Val = if outlining then outline(sg) else value(sg)

      /** loop `sg`, a node of this scope, as a value of its own */
      def value(sg: RecursiveOpGraph): Val = sg.root.operation match
        case "Iteration" => built((wz, wb) => iterationInto(sg, wz, wb))
        case "Fold" => built((wz, wb) => foldInto(sg, wz, wb))
        case "Fixpoint" => val out = v("s"); fixpoint(sg, out, delta = false); locals += out; Val.S(s"&$out")
        case "DeltaFixpoint" => val out = v("s"); fixpoint(sg, out, delta = true); locals += out; Val.S(s"&$out")
        case other => throw Unsupported(s"no Rust for the graph scope $other")

      /** the loop as a function of its own, its parameters the outer values it reads (see `outlining`) */
      private def outline(sg: RecursiveOpGraph): Val =
        val ps = mutable.ArrayBuffer.empty[(String, String)]          // (declaration, argument)
        // what the loop reads outside, and what the code reads through those nodes, transitively: a
        // filtered source's operand (`groups`), a `Singleton`'s path (a Wrap, a Fold's update), an
        // `Unwrap`'s source and path (a descent), `Range(x, -1, 0)`'s `x` and a test loop's source (`guard`)
        val read = mutable.LinkedHashSet.from(sg.root.inputs ++ externalRefs(sg))
        val todo = mutable.Queue.from(read)
        while todo.nonEmpty do
          val c = todo.dequeue()
          val more = Plan.filteredSource(c, node).map(_._1).toVector ++ lastPath(c) ++ (node(c) match
            case Left(Node("Singleton", _, _, Vector(pc))) => Vector(pc)
            case Left(Node("Unwrap", _, _, ins)) => ins
            case Right(s2) => s2.root.inputs ++ lastPath(s2.root.inputs(0))
            case _ => Vector.empty)
          for x <- more if x._1 < sg.level && read.add(x) do todo += x
        val passed = read.toVector.map { c =>
          c -> (at(c) match
            case Val.P(rs, false, _) => val q = v("q"); ps += (s"$q: &[u8]" -> rs); Val.P(q)
            case Val.S(rs, false) => val q = v("q"); ps += (s"$q: &zp::Space" -> rs); Val.S(q)
            case program => program)                                    // constants: the same in every function
        }
        // the parameters a stationary self-call inside compares with
        val qs = params.map {
          case Val.P(rs, false, _) => val q = v("q"); ps += (s"$q: &[u8]" -> rs); Val.P(q)
          case Val.S(rs, false) => val q = v("q"); ps += (s"$q: &zp::Space" -> rs); Val.S(q)
          case program => program
        }
        val name = v("f")
        val outer = fnSize
        fnSize = Size()
        val fb = Block("    ")
        var proxies = Vector.empty[Scope]
        for l <- 0 until sg.level do
          val p = Scope(chain(l).g, proxies, fb, _ => throw IllegalStateException("a proxy has no binders"), uses, 1, qs, proxy = true)
          for ((cl, j), x) <- passed if cl == l do p.fill(j, x)
          proxies :+= p
        val out = proxies.last.value(sg)
        fb.line(recv(sp(out)))                                           // the value is the function's own
        fnSize = outer
        fnDefs ++= s"fn $name(rt: &mut zp::Rt${ps.map(", " + _._1).mkString}) -> zp::Space {\n"
        fb.render(fnDefs)
        fnDefs ++= "}\n\n"
        local(s"$name(rt${ps.map(", " + _._2).mkString})")

      /** the head path of a loop: its constant if the filter fixes it, else `[h]` on first use */
      private def headPath(h: String, item: Item, into: () => Block): () => Val = item match
        case Item.K(b0) => val c = constant(Vector(b0)); () => c
        case _ =>
          var hp: Val = null
          () => { if hp == null then { val p = v("hp"); into().line(s"let $p = [$h];"); hp = Val.P(s"&$p", items = Some(Vector(item))) }; hp }

      /** the child mask of these heads (`keep`), or of every other byte */
      private def maskOf(keep: Boolean, heads: Set[String]): String =
        val w = Array.fill(4)(0L)
        for item <- heads do
          val l = label(item)
          if l < 1 || l > 256 then throw Unsupported(s"$item is beyond a byte")
          w((l - 1) / 64) |= 1L << ((l - 1) % 64)
        (if keep then w else w.map(~_)).map(x => f"0x$x%x").mkString("zp::ByteMask([", ", ", "])")

      /** `Range(x, -1, 0)` (`x`'s last path): `x`, for a loop that reads neither head nor rest, since the
       *  last path has a group iff `x` has one — the guard on a hoisted value */
      private def lastPath(src: (Int, Int)): Option[(Int, Int)] = Plan.lastPath(src, node)

      /** the cursor a loop over `rd` moves (`fresh`: one it opens on the source), and the lines that put it
       *  at the groups' parent: `open` into `zb`, which is a block of its own for an opened zipper (which
       *  ends its borrow); `close` after the loop */
      private def place(rd: Reader, lb: Block): (Cursor, Block, () => Unit) =
        val (cur, fresh) = rd.cur match
          case Some(c) => (c, false)
          case None => (Cursor(v("rz"), param = false), true)
        val zb = if fresh then Block(lb.indent + "  ") else lb
        if fresh then { lb.line("{"); zb.line(s"let mut ${cur.z} = ${recv(rd.open)}.read_zipper();") }
        for d <- rd.descents do zb.line(s"${cur.z}.descend_to(${detached(d, cur, zb)});")
        val close = () =>
          if fresh then { lb.lines(zb); lb.line("}") }
          else if rd.descents.nonEmpty then zb.line(s"${cur.z}.ascend(${rd.descents.map(len).mkString(" + ")});")
        (cur, zb, close)

      /** what the compiler knows of the cursor's path at the groups of a loop over `rd`, with head `head` */
      private def trailAt(cur: Cursor, rd: Reader, head: Item): Option[Vector[Item]] =
        for t <- trailOf(cur); ds <- stepsOf(rd.descents) yield t ++ ds :+ head

      /** Iteration `sg`, a node of this scope, with each group's result joined into `wz` at its focus, by
       *  lines appended to `into` once the loop is complete */
      private def iterationInto(sg: RecursiveOpGraph, wz: String, into: Block): Unit =
        // a test of a deeper path: `{ε}` if the search finds one
        guard(sg) match
          case Some((s, d)) if d > 1 =>
            val (rd, heads, _) = groups(s)
            if rd.cur.isEmpty && rd.open == none.rs then return
            into.line(s"if ${hasGroup(rd, heads, into, d)} { $wz.set_val(()); }")
            return
          case _ => ()
        val invariant = !reads(sg, 0) && !reads(sg, 1)
        val src = if invariant then lastPath(sg.root.inputs(0)).getOrElse(sg.root.inputs(0)) else sg.root.inputs(0)
        val (rd, heads, known) = groups(src)
        if rd.cur.isEmpty && rd.open == none.rs then return               // over ∅
        // `src.iter(_, t, t)`, the union of the rests, over a whole space: TailsUnion
        if rd.cur.isEmpty && rd.descents.isEmpty && heads.isEmpty && Plan.isRest(sg) then
          into.line(s"$wz.join_map_into(zp::tails_union(${rd.open}));")
          return
        val lb = Block(into.indent)
        if invariant then
          // a body that reads neither head nor rest: its value once, if there is a group — computed under
          // that test, with what only it reads (the optimizer hoists the body's value out of the loop); the
          // test leaves the cursor where it was, so the body reads cursors as the code around it does
          val ib = Block(lb.indent + "  ")
          val inner = Scope(sg, chain, ib, _ => throw IllegalStateException("an invariant body has no binders"), uses, nest + 1, params)
          inner.once = true
          ib.line("rt.tick();")
          val r = Plan.result(sg)
          val test = hasGroup(rd, heads, lb)
          if placeIn(r +: externalRefs(sg), indexOf(sg), ib) then sink(r, wz, ib) else inner.sink(r, wz, ib)
          lb.line(s"if $test {")
          lb.lines(ib)
          lb.line("}")
          into.lines(lb)
          return
        val (cur, zb, close) = place(rd, lb)
        val ib = Block(zb.indent + "  ")
        val h = v("h")
        val head = known.fold(Item.H(scopes + 1))(Item.K(_))
        headVars(scopes + 1) = h
        val hp = headPath(h, head, () => ib)
        val inner = Scope(sg, chain, ib, k => if k == 0 then hp() else throw IllegalStateException("a rest is a focus"), uses, nest + 1, params)
        inner.headItem = Some(head)
        // the rest is the cursor's focus at the group, if anything reads it
        val rest = reads(sg, 1)
        if rest then
          inner.moves = cur
          inner.trail = trailAt(cur, rd, head)
          Plan.binder(sg, 1).foreach(j => inner.foci(j) = cur)
        ib.line("rt.tick();")
        if rest then ib.line(s"${cur.z}.descend_to_byte($h);")
        Plan.wrappedByHead(sg) match
          case Some(x) =>
            ib.line(s"$wz.descend_to_byte($h);")
            inner.sink(x, wz, ib)
            ib.line(s"$wz.ascend_byte();")
          case None => inner.sink(Plan.result(sg), wz, ib)
        if rest then ib.line(s"${cur.z}.ascend_byte();")
        zb.line(s"for $h in (${cur.z}.child_mask()$heads).iter() {")
        zb.lines(ib)
        zb.line("}")
        close()
        into.lines(lb)

      /** Fold `sg`, a node of this scope, likewise: each group's result joined into `wz`, the accumulator a
       *  path updated after each group */
      private def foldInto(sg: RecursiveOpGraph, wz: String, into: Block): Unit =
        val (rd, heads, known) = groups(sg.root.inputs(0))
        val init = path(at(sg.root.inputs(1)))
        if rd.cur.isEmpty && rd.open == none.rs then return               // over ∅
        val h = v("h"); val ap = v("ap"); val nx = v("nx")
        val lb = Block(into.indent)
        lb.line(s"let mut $ap = zp::path($init);")
        val (cur, zb, close) = place(rd, lb)
        val ib = Block(zb.indent + "  ")
        val head = known.fold(Item.H(scopes + 1))(Item.K(_))
        headVars(scopes + 1) = h
        val hp = headPath(h, head, () => ib)
        val inner = Scope(sg, chain, ib, k => if k == 0 then hp() else if k == 1 then Val.P(s"&$ap") else throw IllegalStateException("a rest is a focus"),
                          uses, nest + 1, params)
        inner.headItem = Some(head)
        val rest = reads(sg, 2)
        if rest then
          inner.moves = cur
          inner.trail = trailAt(cur, rd, head)
          Plan.binder(sg, 2).foreach(j => inner.foci(j) = cur)
        ib.line("rt.tick();")
        if rest then ib.line(s"${cur.z}.descend_to_byte($h);")
        val Left(Node("FoldStep", _, _, Vector(bodyC, stepC))) = sg.nodes.last: @unchecked
        val upd = inner.node(stepC) match
          case Left(Node("Singleton", _, _, Vector(pc))) => path(inner.at(pc))
          case other => throw IllegalStateException(s"a Fold's update is not a Singleton: $other")
        ib.line(s"let $nx = zp::path($upd);")
        inner.sink(bodyC, wz, ib)
        ib.line(s"$ap = $nx;")
        if rest then ib.line(s"${cur.z}.ascend_byte();")
        zb.line(s"for $h in (${cur.z}.child_mask()$heads).iter() {")
        zb.lines(ib)
        zb.line("}")
        close()
        into.lines(lb)

      private def enclose(out: String, body: Block): Unit =
        b.line(s"let $out = {")
        b.lines(body)
        b.line("};")

      private def fixpoint(sg: RecursiveOpGraph, out: String, delta: Boolean): Unit =
        val init = sp(at(sg.root.inputs(0)))
        val cur = v("cur"); val d = v("delta"); val step = v("step")
        val lb = Block(b.indent + "  ")
        val fb = Block(lb.indent + "  ")
        val sb = Block(fb.indent + "  ")
        // the step reads the whole value, or (a delta Fixpoint) only the last round's new paths
        val inner = Scope(sg, chain, sb, _ => Val.S(s"&${if delta then d else cur}"), uses, nest + 1, params)
        fb.line("rt.tick();")
        // the round's paths, computed in a block of their own so that its borrows end before the value grows
        val res = sp(inner.result())
        fb.line(s"let $step = {")
        fb.lines(sb)
        sb.line(ownedFrom(inner, res))
        fb.line("};")
        lb.line(s"let mut $cur = ${owned(init)};")
        if delta then
          // the first round reads the whole initial value (an additive step may add to ∅), each later
          // one the last round's new paths; a round that adds nothing ends it
          fb.line(s"$d = zp::sub(&$step, &$cur);")
          fb.line(s"if $d.is_empty() {")
          fb.line("  break;")
          fb.line("}")
          fb.line(s"zp::grow(&mut $cur, $d.clone());")
          lb.line(s"let mut $d = $cur.clone();")
          lb.line("loop {")
        else
          fb.line(s"if !zp::grow(&mut $cur, $step) {")
          fb.line("  break;")
          fb.line("}")
          lb.line("loop {")
        lb.lines(fb)
        lb.line("}")
        lb.line(cur)
        enclose(out, lb)
    end Scope

    // ---- graphs and functions ---------------------------------------------------------------------

    /** `g` emitted into `b`, its parameters bound by `binds` (by slot) and its zipper parameters (by
     *  slot) read from `cursors`; its result, and the scope */
    private def emit(g: RecursiveOpGraph, b: Block, binds: Int => Val, params: Vector[Val], cursors: Map[Int, Cursor] = Map.empty): (Val, Scope) =
      val scope = Scope(g, Vector.empty, b, binds, Uses(g), 0, params)
      for (k, cur) <- cursors; j <- Plan.binder(g, k) do scope.foci(j) = cur
      (scope.result(), scope)

    /** binds for a closed routine's slots: the first `nr`/`nm` parameters, then unbound names */
    private def bindsOf(r: Routine, nr: Int, nm: Int, ref: Int => Val, men: Int => Val): Int => Val = k =>
      if k < r.refs.length then (if k < nr then ref(k) else Val.P(s"zp::unbound_path(${str(r.refs(k).s)})", stable = true))
      else
        val m = k - r.refs.length
        if m < nm then men(m) else Val.S(s"zp::unbound_space(${str(r.mentions(m).s)})", stable = true)

    private def function(name: String): Unit =
      val f = plan.routines(name)
      val fname = fnNames(name)
      val zs = zipped.getOrElse(name, Set.empty)
      fnSize = Size()
      val fb = Block("    ")
      // lines the body asks for before everything else: a zipper parameter's depth
      val pre = Block("    ")
      fb.lines(pre)
      // what a stationary self-call compares its arguments with (a routine with zipper parameters has none)
      val params = if zs.nonEmpty then Vector.empty
                   else (0 until f.refs).map(i => Val.P(s"a$i")) ++ (0 until f.mentions).map(i => Val.S(s"b$i"))
      // written out once the body is complete: the loops it outlines are written out as they are met
      val dps = depths.getOrElse(name, Map.empty)
      val header = s"fn $fname(rt: &mut zp::Rt${(0 until f.refs).map(i => if dps.contains(i) then s", n$i: usize" else s", a$i: &[u8]").mkString}" +
        s"${(0 until f.mentions).map(i => if zs(i) then s", b$i: &mut zp::Rz<'_>" else s", b$i: &zp::Space").mkString}) -> zp::Space {\n"
      val cursors = zs.iterator.map { i =>
        val cur = Cursor(s"b$i", param = true)
        var d: String = null
        cur.base = () => { if d == null then { d = v("d"); pre.line(s"let $d = b$i.path().len();") }; d }
        // a path parameter that is this zipper's path from a depth: the trail starts with that stretch
        dps.find(_._2 == i).foreach((j, _) => { cur.origin = Some(Vector(Item.Z(i))); cur.from = s"n$j" })
        (f.closed.refs.length + i) -> cur
      }.toMap
      val pathParam = (j: Int) => dps.get(j) match
        case Some(k) => val cur = cursors(f.closed.refs.length + k); Val.P(s"&b$k.path()[n$j..${cur.base()}]", items = Some(Vector(Item.Z(k))))
        case None => Val.P(s"a$j")
      fb.line("rt.enter();")
      val (x, scope) = emit(f.graph, fb, bindsOf(f.closed, f.refs, f.mentions, pathParam, i => Val.S(s"b$i")), params.toVector, cursors)
      val res = v("res")
      fb.line(s"let $res = ${ownedFrom(scope, sp(x))};")
      fb.line("rt.leave();")
      fb.line(res)
      fnDefs ++= header
      fb.render(fnDefs)
      fnDefs ++= "}\n\n"

    def program(se: WEnv[PathValue]): Transpiled[PathValue] =
      // main's inputs are numbered in the order the code first reads them, so two programs with
      // equal code have equal input lists
      val readRefs = mutable.LinkedHashMap.empty[PathRef, Int]
      val readMentions = mutable.LinkedHashMap.empty[SpaceMention, Int]
      fnSize = Size()
      val mb = Block("    ")
      val ref = (i: Int) =>
        val x = plan.refs(i)
        if se.paths.contains(x) then Val.P(s"&i.r[${readRefs.getOrElseUpdate(x, readRefs.size)}]")
        else Val.P(s"zp::unbound_path(${str(x.s)})", stable = true)
      val men = (i: Int) =>
        val x = plan.mentions(i)
        if se.spaces.contains(x) then Val.S(s"&i.m[${readMentions.getOrElseUpdate(x, readMentions.size)}]")
        else Val.S(s"zp::unbound_space(${str(x.s)})", stable = true)
      val main = Routine(Plan.Main, plan.refs, plan.mentions, Space.Empty)
      val (res, scope) = emit(plan.main, mb, bindsOf(main, plan.refs.length, plan.mentions.length, ref, men), Vector.empty)
      mb.line(ownedFrom(scope, sp(res)))
      while pending.nonEmpty do function(pending.dequeue())
      val code = new StringBuilder
      // a value computed and then not read can name an input the code never reads: programs that batch
      // together by their code must read inputs of the same number
      code ++= s"// inputs: ${readRefs.size} paths, ${readMentions.size} spaces\n"
      for (sv, l) <- statics do
        val ps = sv.paths.toVector.map(bytes).sorted
        code ++= s"static $l: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[${ps.map(_ + " as &[u8]").mkString(", ")}]));\n"
      if statics.nonEmpty then code ++= "\n"
      code ++= fnDefs
      // the literals are built before the clock starts, as the inputs are
      code ++= s"pub fn init() {${statics.values.map(l => s" std::sync::LazyLock::force(&$l);").mkString}${if statics.isEmpty then "" else " "}}\n"
      code ++= "pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {\n"; mb.render(code); code ++= "}\n"
      def encode(pv: PathValue): Array[Int] = pv.items.iterator.map(label).toArray
      Transpiled(code.toString, readRefs.keys.toVector, readMentions.keys.toVector, encode, FstBackend.rendered(plan))
