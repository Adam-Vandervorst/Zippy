package morkl

import java.io.File
import scala.collection.mutable
import FstBackend.{Labels, Lang, Toolchain, Transpiled, Unsupported, Uses, externalRefs}

/** ==THE PATHMAP BACK-END: ZIPPY COMPILED TO RUST OVER BYTE TRIES==
 *
 *  Programs of every dialect whose items fit in a byte — Zippy_bytes, Zippy_bits, and Zippy_symbols
 *  with at most 256 symbols — compiled to Rust against rust/src/lib.rs, where a space is a
 *  `PathMap<()>` (github.com/Adam-Vandervorst/PathMap, at #163) and a path item is a byte.  The
 *  front end is the C++ back-end's (FstBackend.scala): the program read as symbols, `lower`ed, and
 *  each routine's operation graph `optimize`d — the artifact the graph executor (`execT`) runs.  The
 *  graph then becomes Rust ([[Compiler]]):
 *
 *    - every node is an owned `Space` (a `let`), read by reference: PathMap's values are persistent
 *      and structurally shared, so a node is computed once, a clone is a reference count, and an
 *      operation copies only the trie nodes it changes.  The operators are PathMap's own (`join`,
 *      `meet`, `subtract`, `restrict`, grafts, `join_k_path_into` and `meet_k_path_into`), as
 *      PathMap#171's Lean model of Zippy defines them;
 *    - an Iteration or Fold is a `for` over the groups of its source — each head byte of the root's
 *      `child_mask`, and the child below it as the rest, a node pointer — and a Fixpoint is a `loop`
 *      that `join_into`s each round until PathMap reports `Identity`;
 *    - a loop whose every group's result is under its head grafts the results at the heads, in head
 *      order, instead of unioning them;
 *    - residual (recursive) routines are Rust functions, `eval`'s self-call short-cut included;
 *    - results are TABLED by what they read, as on the C++ back-end: a loop's groups inside a Fixpoint
 *      or a recursive routine, a loop nested in a loop as a whole, and every routine call.  A space
 *      in a key is its 128-bit logical hash (rust/src/lib.rs, `Rt::hash`).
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
    Compiler(label).program(sp, se).asInstanceOf[Transpiled[W]]

  // ---- batches ------------------------------------------------------------------------------------

  /** Rust against rust/src/lib.rs: one crate, each program a module of its own */
  object Rust extends Lang:
    def ext = "rs"
    def source(programs: Seq[Transpiled[?]]): String =
      val sb = new StringBuilder("use zippy_pm as zp;\n\n")
      for (t, i) <- programs.zipWithIndex do sb ++= s"mod p$i {\nuse zippy_pm as zp;\n\n${t.code}}\n\n"
      sb ++= "static PROGRAMS: &[zp::Program] = &[\n"
      for (t, i) <- programs.zipWithIndex do
        sb ++= s"  zp::Program { key: \"${t.key}\", run: p$i::run, consts: ${t.consts.length}, lits: ${t.lits.length}, " +
          s"refs: ${t.refs.length}, mens: ${t.mentions.length} },\n"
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

  /** what a routine's body costs, to decide whether a call is worth a table lookup: a loop or a call
   *  is worth it, an operation on spaces counts 1, a leaf nothing; worth it from 4 */
  private val worthTabling = 4
  private def cost(x: WSpace[PathValue]): Int = x match
    case _: WSpace.Iteration[?] | _: WSpace.Fixpoint[?] | _: WSpace.Fold[?] | _: WSpace.Call[?] => worthTabling
    case _ =>
      val cs = WSpaces.children(x)
      if cs.isEmpty then 0 else 1 + cs.map(cost).sum

  /** how many lines a Rust function may have before its next loop is a function of its own */
  @volatile var outlineLines: Int = sys.props.get("zippy.pm.outlineLines").flatMap(_.toIntOption).getOrElse(2500)

  // ---- the compiler -------------------------------------------------------------------------------

  private final class Compiler(label: String => Int):
    import Space.*

    private val consts = mutable.LinkedHashMap.empty[PathValue, Int]
    private val lits = mutable.LinkedHashMap.empty[SpaceValue, Int]
    private var fresh = 0
    private def v(stem: String): String = { fresh += 1; s"$stem$fresh" }
    private var sites = 0
    private def site(): Int = { sites += 1; sites }
    private val graphs = new StringBuilder

    private def str(s: String): String =
      "\"" + s.flatMap {
        case '"' => "\\\""
        case '\\' => "\\\\"
        case c if c < ' ' || c > '~' => "?"             // names only reach error messages
        case c => c.toString
      } + "\""

    // ---- routines: one Rust function per routine a graph calls, and per short-cut variant ---------

    private var routines = Map.empty[RoutinePtr, Routine]
    private var recursive = Set.empty[RoutinePtr]
    /** `eval`'s self-call short-cut: a routine whose body is `l \/ self(refs; mentions)` */
    private var shortcut = Map.empty[RoutinePtr, (Space, Vector[Path], Vector[Space])]
    private val fnNames = mutable.LinkedHashMap.empty[String, Option[String]]
    private val pending = mutable.Queue.empty[String]
    private val fnDefs = new StringBuilder

    /** a call site's routine (by the graph's `Call` constant) as a Rust function name; `None` if undefined */
    private def fn(constant: String, nrefs: Int, nmens: Int): Option[String] =
      fnNames.getOrElseUpdate(constant, {
        val key = RoutinePtr(constant.stripSuffix("#s"))
        routines.get(key).map { r =>
          if r.refs.length != nrefs || r.mentions.length != nmens then
            throw Unsupported(s"a call of ${key.s} with ${nrefs + nmens} arguments for ${r.refs.length + r.mentions.length} parameters")
          pending += constant
          s"r${fnNames.size}" + (if constant.endsWith("#s") then "s" else "")
        }
      })

    /** rename every call site that `eval` would take the short-cut at: the self-call in the body itself */
    private def renamed(s: Space): Space = subs(s)(spre = {
      case Call(rp, rs, ms) if shortcut.get(rp).exists((_, a, b) => a == rs && b == ms) =>
        Call(RoutinePtr(rp.s + "#s"), rs, ms.map(renamed))
    })

    // ---- values ---------------------------------------------------------------------------------------

    /** what a graph node is in the generated code: a path (an expression of type `&[u8]`) or a space
     *  (of type `&Space`); `stable` values are the program's own constants, and a `rec` value is a
     *  Fixpoint's own, a new one every round */
    private enum Val:
      case P(rs: String, stable: Boolean = false)
      case S(rs: String, stable: Boolean = false, rec: Boolean = false)

    /** what a table key reads: a head byte, a space by its expression, or a graph node by its
     *  coordinate (a space hashed once, where it is bound) */
    private enum Part:
      case KByte(rs: String)
      case KSpace(rs: String)
      case KNode(c: (Int, Int))

    private def sp(x: Val): String = x match
      case Val.S(r, _, _) => r
      case Val.P(r, _) => throw IllegalStateException(s"a path where a space belongs: $r")
    private def path(x: Val): String = x match
      case Val.P(r, _) => r
      case other => throw IllegalStateException(s"a space where a path belongs: $other")
    /** a space expression's value, owned: a clone, which is a reference count */
    private def owned(rs: String): String = s"${rs.stripPrefix("&")}.clone()"
    /** the same, at the end of `scope`'s block: a value of its own is moved out (which keeps its trie
     *  uniquely owned, so the loop that receives it grows it in place) */
    private def ownedFrom(scope: Scope, rs: String): String =
      if rs.startsWith("&") && scope.locals(rs.drop(1)) then rs.drop(1) else owned(rs)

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

    /** one graph scope being emitted.  A node's code is written when the node is first needed — into
     *  its own scope's block, which precedes any loop that needs it, since a loop's text is appended
     *  only once its body is complete — so a node nothing reads costs nothing.  `depth` counts the loops
     *  around this scope, and `nest` those around it in its Rust function; a `proxy` stands for a scope
     *  of another function and knows only the values passed in (see `outline`). */
    private final class Scope(val g: RecursiveOpGraph, outer: Vector[Scope], val b: Block, binds: Int => Val,
                              val tabled: Boolean, uses: Uses, val depth: Int, nest: Int, proxy: Boolean = false):
      val chain: Vector[Scope] = outer :+ this
      /** the spaces this scope's block binds with `let` */
      val locals: mutable.Set[String] = mutable.Set.empty
      private val vals = new Array[Val](g.nodes.length)
      def fill(j: Int, x: Val): Unit = vals(j) = x
      private val slot: Map[Int, Int] = g.nodes.iterator.zipWithIndex
        .collect { case (Left(n), j) if n.operation.startsWith("Extract") => j }.zipWithIndex.toMap

      def at(c: (Int, Int)): Val = chain(c._1).demand(c._2)

      private val hashed = mutable.Map.empty[Int, String]
      /** node j's table-key token (a space's), computed once in this scope's block: a value read by the
       *  keys of loops inside this scope is named where it is bound, not once per group */
      def hashOf(j: Int): String = hashed.getOrElseUpdate(j, {
        val x = sp(demand(j)); val h = v("hs"); b.line(s"let $h = rt.token($x);"); h
      })
      def node(c: (Int, Int)): Either[Node[(Int, Int)], RecursiveOpGraph] = chain(c._1).g.nodes(c._2)
      def kindOf(c: (Int, Int)): String = node(c).fold(_.kind, _ => "space")

      def demand(j: Int): Val =
        if vals(j) == null then
          if proxy then throw IllegalStateException(s"an outlined loop reads ${(g.level, j)}, which it was not passed")
          vals(j) = g.nodes(j) match
            case Left(n) if n.operation.startsWith("Extract") => binds(slot(j))
            case Left(n) => op(j, n)
            case Right(sg) => loop(sg)
        vals(j)

      /** the scope's result node, past the pass-through `Union(x, x)`s the optimizer leaves */
      def resultCoord: (Int, Int) =
        var c = (g.level, g.nodes.length - 1)
        var more = true
        while more do
          node(c) match
            case Left(n) if c._1 == g.level && n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) => c = n.inputs(0)
            case _ => more = false
        c

      def result(): Val = at(resultCoord)

      /** `X` when the result is `X` under the scope's own head — `Wrap(X, h)` or `Singleton(h) x X` */
      def wrappedByHead: Option[(Int, Int)] =
        val c = resultCoord
        val head = (g.level, slot.find(_._2 == 0).map(_._1).getOrElse(-1))
        if c._1 != g.level then None
        else node(c) match
          case Left(Node("Wrap", _, _, Vector(x, h))) if h == head => Some(x)
          case Left(Node("Composition", _, _, Vector(s, x))) => node(s) match
            case Left(Node("Singleton", _, _, Vector(h))) if h == head => Some(x)
            case _ => None
          case _ => None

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

      private def op(j: Int, n: Node[(Int, Int)]): Val =
        def in(i: Int): Val = at(n.inputs(i))
        def local(e: String): Val = { val s = v("s"); b.line(s"let $s = $e;"); locals += s; Val.S(s"&$s") }
        def two(f: String): Val = { val x = sp(in(0)); val y = sp(in(1)); local(s"zp::$f($x, $y)") }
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
            val parts = leaves.map(c => sp(local(s"zp::$f(${sp(at(c))}, $y)")))
            Some(local(if parts.length == 2 then s"zp::union(${parts(0)}, ${parts(1)})" else s"zp::union_all(&[${parts.mkString(", ")}])"))
        // what the optimizer leaves of an empty operand: the operation's value without computing it
        def empty(i: Int): Boolean = node(n.inputs(i)) match
          case Left(Node("Empty", _, _, _)) => true
          case _ => false
        val none = Val.S("&zp::EMPTY", stable = true)
        if n.kind == "space" && n.inputs.nonEmpty then n.operation match
          case "Union" if n.inputs.length == 2 && empty(0) => return in(1)
          case "Union" if n.inputs.length == 2 && empty(1) => return in(0)
          case "Intersection" | "Restriction" | "Composition" if empty(0) || empty(1) => return none
          case "Subtraction" | "Raffination" if empty(1) => return in(0)
          case "Subtraction" | "Raffination" | "Wrap" | "Unwrap" | "TailsUnion" | "TailsIntersection" | "Range" if empty(0) => return none
          case _ => ()
        n.operation match
          case "Constant" => Val.P(s"&i.k[${consts.getOrElseUpdate(LiteralCodec.decodeConst(n.constant), consts.size)}]", stable = true)
          case "Concat" =>
            val x = path(in(0)); val y = path(in(1))
            val p = v("p"); b.line(s"let $p = zp::cat_path($x, $y);"); Val.P(s"&$p")
          case "Empty" => Val.S("&zp::EMPTY", stable = true)
          case "Literal" => Val.S(s"&i.l[${lits.getOrElseUpdate(LiteralStore.resolve(n.constant), lits.size)}]", stable = true)
          case "Singleton" => node(n.inputs(0)) match
            // a constant's singleton is a literal, built with the inputs rather than at every call
            case Left(Node("Constant", k, _, _)) =>
              Val.S(s"&i.l[${lits.getOrElseUpdate(SpaceValue(Set(LiteralCodec.decodeConst(k))), lits.size)}]", stable = true)
            case _ => local(s"zp::single(${path(in(0))})")
          case "Union" =>
            // a union of three or more operands is accumulated in place, into one owned trie
            val leaves = unionLeaves(j)
            if leaves.length >= 3 then local(s"zp::union_all(&[${leaves.map(c => sp(at(c))).mkString(", ")}])")
            else two("union")
          case "Intersection" => distributed("inter").getOrElse(two("inter"))
          case "Subtraction" => two("sub")
          case "Restriction" => distributed("res").getOrElse(two("res"))
          case "Raffination" => two("raf")
          case "Composition" => node(n.inputs(0)) match
            case Left(Node("Singleton", _, _, Vector(pc))) =>       // a constant-length prefix: Wrap
              val p = path(at(pc)); local(s"zp::wrap(${sp(in(1))}, $p)")
            case _ => two("cat")
          case "Wrap" => local(s"zp::wrap(${sp(in(0))}, ${path(in(1))})")
          case "Unwrap" => local(s"zp::unwrap(${sp(in(0))}, ${path(in(1))})")
          case "TailsUnion" => local(s"zp::tails_union(${sp(in(0))})")
          case "TailsIntersection" => local(s"zp::tails_inter(${sp(in(0))})")
          case "Range" =>
            val Array(lo, hi) = n.constant.split(",", 2)
            local(s"zp::range(${sp(in(0))}, ${lo.trim.toInt}, ${hi.trim.toInt})")
          case "Call" =>
            val args = n.inputs.map(c => (kindOf(c), at(c)))
            val ps = args.collect { case ("path", x) => path(x) }
            val ss = args.collect { case (k, x) if k != "path" => sp(x) }
            fn(n.constant, ps.length, ss.length) match
              case Some(f) => local(s"$f(rt, i${(ps ++ ss).map(", " + _).mkString})")
              case None => local(s"zp::no_routine(${str(n.constant.stripSuffix("#s"))})")
          case other => throw Unsupported(s"no Rust for the graph operation $other")

      // ---- loops ----------------------------------------------------------------------------------

      private def loop(sg: RecursiveOpGraph): Val =
        if nest >= FstBackend.outlineDepth || fnSize.lines > outlineLines then outline(sg)
        else { val out = v("s"); inlineLoop(sg, out); locals += out; Val.S(s"&$out") }

      def inlineLoop(sg: RecursiveOpGraph, out: String): Unit = sg.root.operation match
        case "Iteration" => iteration(sg, out)
        case "Fixpoint" => fixpoint(sg, out)
        case "Fold" => fold(sg, out)
        case other => throw Unsupported(s"no Rust for the graph scope $other")

      /** the loop as a function of its own, its parameters the outer values it reads (as a table key
       *  lists them), when loops nest [[FstBackend.outlineDepth]] deep in one function or the function
       *  already has [[outlineLines]] lines: a compiler's time grows faster than a function's size and
       *  the depth of its nested scopes, and the translated programs nest a thousand loops, or run
       *  thousands in a row */
      private def outline(sg: RecursiveOpGraph): Val =
        val params = mutable.ArrayBuffer.empty[(String, String)]          // (declaration, argument)
        val read = (sg.root.inputs ++ externalRefs(sg)).distinct
        // a `Singleton` outside is also read through: its path, by a `Composition` (a Wrap) or a Fold
        val through = read.flatMap(c => node(c) match
          case Left(Node("Singleton", _, _, Vector(pc))) if pc._1 < sg.level => Some(pc)
          case _ => None)
        val passed = (read ++ through).distinct.map { c =>
          c -> (at(c) match
            case Val.P(rs, false) => val q = v("q"); params += (s"$q: &[u8]" -> rs); Val.P(q)
            case Val.S(rs, false, rec) => val q = v("q"); params += (s"$q: &zp::Space" -> rs); Val.S(q, rec = rec)
            case program => program)                                    // constants: the same in every function
        }
        val name = v("f")
        val outer = fnSize
        fnSize = Size()
        val fb = Block("    ")
        var proxies = Vector.empty[Scope]
        for l <- 0 until sg.level do
          val p = Scope(chain(l).g, proxies, fb, _ => throw IllegalStateException("a proxy has no binders"), tabled, uses,
                        chain(l).depth, 1, proxy = true)
          for ((cl, j), x) <- passed if cl == l do p.fill(j, x)
          proxies :+= p
        val out = v("s")
        proxies.last.inlineLoop(sg, out)
        fb.line(out)                                                     // `let out` is the function's own
        fnSize = outer
        fnDefs ++= s"fn $name(rt: &mut zp::Rt, i: &zp::In${params.map(", " + _._1).mkString}) -> zp::Space {\n"
        fb.render(fnDefs)
        fnDefs ++= "}\n\n"
        val s0 = v("s")
        b.line(s"let $s0 = $name(rt, i${params.map(", " + _._2).mkString});")
        locals += s0
        Val.S(s"&$s0")

      private def headPath(h: String, into: () => Block): () => Val =
        var hp: Val = null
        () => { if hp == null then { val p = v("hp"); into().line(s"let $p = [$h];"); hp = Val.P(s"&$p") }; hp }

      /** a loop nested in a loop is tabled WHOLE, by its structure, its inputs and the outer values it
       *  reads — the memo an inlined routine body had as a call: `aoe(q, k, n)` inside n-queens'
       *  placements is computed once per q */
      private def whole: Boolean = depth >= 1

      /** whether loop `sg`'s value is its heads: its result is the `Singleton` of its own head */
      private def isHead(sg: RecursiveOpGraph): Boolean =
        val head = sg.nodes.indices.find(j => sg.nodes(j).left.exists(_.operation.startsWith("Extract")))
        var c = sg.nodes.length - 1
        var more = true
        while more do
          sg.nodes(c) match
            case Left(n) if n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) && n.inputs(0)._1 == sg.level =>
              c = n.inputs(0)._2
            case _ => more = false
        sg.nodes(c) match
          case Left(Node("Singleton", _, _, Vector((l, j)))) => l == sg.level && head.contains(j)
          case _ => false

      /** whether loop `sg`'s value is its rests' union: its result is its own rest */
      private def isRest(sg: RecursiveOpGraph): Boolean =
        val extracts = sg.nodes.indices.filter(j => sg.nodes(j).left.exists(_.operation.startsWith("Extract")))
        var c = sg.nodes.length - 1
        var more = true
        while more do
          sg.nodes(c) match
            case Left(n) if n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) && n.inputs(0)._1 == sg.level =>
              c = n.inputs(0)._2
            case _ => more = false
        extracts.length >= 2 && c == extracts(1)

      /** loop `sg`'s result when it is a value from outside the loop (past pass-through unions) */
      private def invariantResult(sg: RecursiveOpGraph): Option[(Int, Int)] =
        var c = (sg.level, sg.nodes.length - 1)
        var more = true
        while more && c._1 == sg.level do
          sg.nodes(c._2) match
            case Left(n) if n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) => c = n.inputs(0)
            case _ => more = false
        if c._1 < sg.level then Some(c) else None

      /** whether loop `sg`'s body has a loop or a call in it: a group's body of plain operations costs
       *  less than its key (n-queens and the sliding puzzles are slower with such groups tabled) */
      private def costly(sg: RecursiveOpGraph): Boolean = sg.nodes.exists {
        case Right(_) => true
        case Left(n) => n.operation == "Call"
      }

      /** whether one of these values is a Fixpoint's own: a table keyed by it never hits */
      private def readsRec(cs: Seq[(Int, Int)]): Boolean = cs.exists(c => at(c) match
        case Val.S(_, _, true) => true
        case _ => false)

      /** whether loop `sg` is tabled whole: it is nested in a loop, and what it reads is not a Fixpoint's
       *  own value */
      private def wholeTable(sg: RecursiveOpGraph): Boolean = whole && !readsRec(sg.root.inputs ++ externalRefs(sg))

      /** the loop's code `body` (statements, then its value) bound to `out` in this scope's block */
      private def enclose(sg: RecursiveOpGraph, out: String, body: Block, table: Boolean): Unit =
        if table then
          val k = tableKey(sg, b, sg.root.inputs.map(Part.KNode(_)), whole = true)
          b.line(s"let $out = match rt.look(&$k) {")
          b.line("  Some(v) => v,")
          b.line("  None => {")
          b.line("    let v = {")
          b.lines(body)
          b.line("    };")
          b.line(s"    rt.keep($k, &v);")
          b.line("    v")
          b.line("  }")
          b.line("};")
        else
          b.line(s"let $out = {")
          b.lines(body)
          b.line("};")

      private def loopIndent(table: Boolean): String = b.indent + (if table then "      " else "  ")

      private def iteration(sg: RecursiveOpGraph, out: String): Unit =
        val src = sp(at(sg.root.inputs(0)))
        // `src.iter(h, _, {h})`, the heads: the root's child mask
        if isHead(sg) then { b.line(s"let $out = zp::head($src);"); return }
        // `src.iter(_, t, t)`, the union of the rests: TailsUnion, PathMap's `join_k_path_into`
        if isRest(sg) then { b.line(s"let $out = zp::tails_union($src);"); return }
        // a body that reads neither head nor rest: its value once, if there is a group
        invariantResult(sg).foreach { x =>
          b.line(s"let $out = if zp::has_groups($src) { ${owned(sp(at(x)))} } else { zp::Space::new() };")
          return
        }
        val table = wholeTable(sg)
        // a group is tabled when its body is worth a lookup: it has a loop or a call
        val groupTable = tabled && costly(sg) && !readsRec(externalRefs(sg))
        val h = v("h"); val t = v("t"); val acc = v("acc"); val r = v("r")
        val lb = Block(loopIndent(table))                       // the loop
        val ib = Block(lb.indent + "  ")                        // its body
        val bb = if groupTable then Block(ib.indent + "    ") else ib  // the body proper (under the group table)
        val hp = headPath(h, () => bb)
        val inner = Scope(sg, chain, bb, k => if k == 0 then hp() else Val.S(s"&$t"), tabled, uses, depth + 1, nest + 1)
        ib.line("rt.tick();")
        val key = if groupTable then Some(tableKey(sg, ib, Seq(Part.KByte(h), Part.KSpace(s"&$t")), whole = false)) else None
        val wrapped = inner.wrappedByHead
        val res = sp(wrapped.map(x => inner.at(x)).getOrElse(inner.result()))
        key match
          case Some(k) =>
            ib.line(s"let $r = match rt.look(&$k) {")
            ib.line("  Some(v) => v,")
            ib.line("  None => {")
            ib.lines(bb)
            bb.line(s"let v = ${ownedFrom(inner, res)};")
            bb.line(s"rt.keep($k, &v);")
            bb.line("v")
            ib.line("  }")
            ib.line("};")
            ib.line(if wrapped.isDefined then s"$acc.arc($h, $r);" else s"$acc.add($r);")
          case None =>
            val x = ownedFrom(inner, res)
            ib.line(if wrapped.isDefined then s"$acc.arc($h, $x);" else s"$acc.add($x);")
        lb.line(s"let mut $acc = zp::Acc::new();")
        lb.line(s"for ($h, $t) in zp::groups($src) {")
        lb.lines(ib)
        lb.line("}")
        lb.line(s"$acc.done()")
        enclose(sg, out, lb, table)

      private def fixpoint(sg: RecursiveOpGraph, out: String): Unit =
        val init = sp(at(sg.root.inputs(0)))
        val table = wholeTable(sg)
        val cur = v("cur"); val step = v("step")
        val lb = Block(loopIndent(table))
        val fb = Block(lb.indent + "  ")
        val sb = Block(fb.indent + "  ")
        val inner = Scope(sg, chain, sb, _ => Val.S(s"&$cur", rec = true), tabled = true, uses, depth + 1, nest + 1)
        fb.line("rt.tick();")
        // the round's new paths, computed in a block of their own so that its borrows of `cur` end
        // before `cur` grows
        val res = sp(inner.result())
        fb.line(s"let $step = {")
        fb.lines(sb)
        sb.line(ownedFrom(inner, res))
        fb.line("};")
        fb.line(s"if !zp::grow(&mut $cur, $step) {")
        fb.line("  break;")
        fb.line("}")
        lb.line(s"let mut $cur = ${owned(init)};")
        lb.line("loop {")
        lb.lines(fb)
        lb.line("}")
        lb.line(cur)
        enclose(sg, out, lb, table)

      private def fold(sg: RecursiveOpGraph, out: String): Unit =
        val src = sp(at(sg.root.inputs(0)))
        val init = path(at(sg.root.inputs(1)))
        val table = wholeTable(sg)
        val h = v("h"); val t = v("t"); val ap = v("ap"); val o = v("o"); val nx = v("nx")
        val lb = Block(loopIndent(table))
        val fb = Block(lb.indent + "  ")
        val hp = headPath(h, () => fb)
        val inner = Scope(sg, chain, fb, k => if k == 0 then hp() else if k == 1 then Val.P(s"&$ap") else Val.S(s"&$t"), tabled, uses, depth + 1, nest + 1)
        fb.line("rt.tick();")
        val Left(Node("FoldStep", _, _, Vector(bodyC, stepC))) = sg.nodes.last: @unchecked
        val body = sp(inner.at(bodyC))
        val upd = inner.node(stepC) match
          case Left(Node("Singleton", _, _, Vector(pc))) => path(inner.at(pc))
          case other => throw IllegalStateException(s"a Fold's update is not a Singleton: $other")
        fb.line(s"let $nx = zp::path($upd);")
        fb.line(s"$o.add(${ownedFrom(inner, body)});")
        fb.line(s"$ap = $nx;")
        lb.line(s"let mut $ap = zp::path($init);")
        lb.line(s"let mut $o = zp::Acc::new();")
        lb.line(s"for ($h, $t) in zp::groups($src) {")
        lb.lines(fb)
        lb.line("}")
        lb.line(s"$o.done()")
        enclose(sg, out, lb, table)

      /** a table key: the loop's structure, what is tabled — one group (`whole = false`: its head and
       *  rest) or the whole loop (its inputs) — and every non-constant outer value the loop reads.  Keyed
       *  by structure, not by site, the copies of one loop — a routine body and the short-cut's
       *  re-evaluation of its arguments, say — share one table. */
      private def tableKey(sg: RecursiveOpGraph, into: Block, own: Seq[Part], whole: Boolean): String =
        val k = v("k")
        val shape = structuralHash(sg)
        into.line(f"let mut $k = rt.key(0x${if whole then ~shape else shape}%016x);")
        def node(c: (Int, Int), always: Boolean): Unit = at(c) match
          case Val.P(rs, stable) => if always || !stable then into.line(s"$k.path($rs);")
          case Val.S(_, stable, _) => if always || !stable then into.line(s"$k.hash(${chain(c._1).hashOf(c._2)});")
        own.foreach {
          case Part.KByte(x) => into.line(s"$k.byte($x);")
          case Part.KSpace(x) => into.line(s"$k.space(rt, $x);")
          case Part.KNode(c) => node(c, always = true)
        }
        for c <- externalRefs(sg) do node(c, always = false)
        k
    end Scope

    // ---- graphs and functions ---------------------------------------------------------------------

    /** `r`'s optimized graph emitted into `b`, its parameters bound by `binds` (by slot); its result,
     *  and the scope that bound it */
    private def graph(r: Routine, b: Block, binds: Int => Val, tabled: Boolean): (Val, Scope) =
      val g =
        try morkl.optimize(morkl.transpile(r, folds = true), Deadline.inMillis(FstBackend.budgetMillis))
        catch
          case e: NotImplementedError => throw Unsupported(s"no operation graph: ${e.getMessage}")
          case e: MatchError => throw Unsupported(s"no operation-graph node for a subterm: ${e.getMessage.take(120)}")
      if FstBackend.keepGraphs then
        graphs ++= s"== ${r.name.s}(${(r.refs.map(_.s) ++ r.mentions.map(_.s)).mkString(", ")})\n"
        FstBackend.render(graphs, g, "")
      val scope = Scope(g, Vector.empty, b, binds, tabled, Uses(g), 0, 0)
      (scope.result(), scope)

    /** binds for a closed routine's slots: the first `nr`/`nm` parameters, then unbound names */
    private def params(r: Routine, nr: Int, nm: Int, ref: Int => Val, men: Int => Val): Int => Val = k =>
      if k < r.refs.length then (if k < nr then ref(k) else Val.P(s"zp::unbound_path(${str(r.refs(k).s)})", stable = true))
      else
        val m = k - r.refs.length
        if m < nm then men(m) else Val.S(s"zp::unbound_space(${str(r.mentions(m).s)})", stable = true)

    private def function(constant: String): Unit =
      val short = constant.endsWith("#s")
      val key = RoutinePtr(constant.stripSuffix("#s"))
      val r = routines(key)
      val name = fnNames(constant).get
      fnSize = Size()
      val fb = Block("    ")
      // written out once the body is complete: the loops it outlines are written out as they are met
      val header = s"fn $name(rt: &mut zp::Rt, i: &zp::In${r.refs.indices.map(i => s", a$i: &[u8]").mkString}" +
        s"${r.mentions.indices.map(i => s", b$i: &zp::Space").mkString}) -> zp::Space {\n"
      val k = v("k"); val res = v("res")
      // a call is tabled when the routine is recursive, has a loop or a call in it (a forwarding call's
      // table spares the chain below it: the cstring decoders), or is worth a lookup on its own
      // (gol's `neigh`, nine compositions); a body of one or two operations costs less than its key
      val table = recursive(key) || cost(Symbols.fromSpace(r.body)) >= worthTabling
      if table then
        fb.line(s"let mut $k = rt.key(${site()});")
        for i <- r.refs.indices do fb.line(s"$k.path(a$i);")
        for i <- r.mentions.indices do fb.line(s"$k.space(rt, b$i);")
        fb.line(s"if let Some(v) = rt.look(&$k) {")
        fb.line("    return v;")
        fb.line("}")
        fb.line("rt.enter();")
      val tabled = recursive(key)
      def body(of: Space, into: Block): (String, Scope) =
        val (c, nr, nm) = FstBackend.closed(Routine(key, r.refs, r.mentions, of))
        val (x, scope) = graph(c, into, params(c, nr, nm, i => Val.P(s"a$i"), i => Val.S(s"b$i")), tabled)
        (sp(x), scope)
      if !short then
        val (x, scope) = body(r.body, fb)
        fb.line(s"let $res = ${ownedFrom(scope, x)};")
      else
        // as `eval`: the arguments re-evaluated in the callee, in order, each equal to what was passed
        // (paths, then spaces, stopping at the first that differs) — then only `l`
        val (l, rs, ms) = shortcut(key)
        val same = v("same")
        fb.line(s"let mut $same = true;")
        for (q, i) <- rs.zipWithIndex do
          val cb = Block(fb.indent + "    ")
          if q != Path.Deref(r.refs(i)) then                     // a parameter passed on is equal to itself
            val (x, _) = body(Singleton(q), cb)
            fb.line(s"if $same {"); fb.lines(cb); fb.line(s"    $same = zp::is_single($x, a$i);"); fb.line("}")
        for (m, i) <- ms.zipWithIndex do
          val cb = Block(fb.indent + "    ")
          if m != Mention(r.mentions(i)) then
            val (x, _) = body(renamed(m), cb)
            fb.line(s"if $same {"); fb.lines(cb); fb.line(s"    $same = rt.same($x, b$i);"); fb.line("}")
        val lb = Block(fb.indent + "    ")
        val (lx, ls) = body(renamed(l), lb)
        val full = fn(key.s, r.refs.length, r.mentions.length).get
        fb.line(s"let $res = if $same {"); fb.lines(lb); fb.line(s"    ${ownedFrom(ls, lx)}")
        fb.line("} else {")
        fb.line(s"    $full(rt, i${(r.refs.indices.map(i => s", a$i") ++ r.mentions.indices.map(i => s", b$i")).mkString})")
        fb.line("};")
      if table then
        fb.line("rt.leave();")
        fb.line(s"rt.keep($k, &$res);")
      fb.line(res)
      fnDefs ++= header
      fb.render(fnDefs)
      fnDefs ++= "}\n\n"

    def program(sp0: WProgram[PathValue], se: WEnv[PathValue]): Transpiled[PathValue] =
      val main = Symbols.toSpace(sp0.main)
      val defs = sp0.routines.map((k, r) => k -> Symbols.toRoutine(r))
      val (fr, fm) = WSpaces.free(sp0.main)
      val refs = fr.toVector.sortBy(_.s)
      val mentions = fm.toVector.sortBy(_.s)
      val (top, lowered, rec) = FstBackend.lower(Routine(FstBackend.Main, refs, mentions, main), defs)
      routines = defs ++ lowered
      recursive = rec
      shortcut = lowered.collect { case (k, Routine(_, _, _, Union(l, Call(rp, rs, ms)))) if rp == k && rec(k) => k -> (l, rs, ms) }
      routines = routines.map((k, r) => k -> r.copy(body = renamed(r.body)))
      // main's inputs are numbered in the order the code first reads them, as constants and literals
      // are, so two programs with equal code have equal input lists
      val readRefs = mutable.LinkedHashMap.empty[PathRef, Int]
      val readMentions = mutable.LinkedHashMap.empty[SpaceMention, Int]
      fnSize = Size()
      val mb = Block("    ")
      val ref = (i: Int) =>
        val x = refs(i)
        if se.paths.contains(x) then Val.P(s"&i.r[${readRefs.getOrElseUpdate(x, readRefs.size)}]")
        else Val.P(s"zp::unbound_path(${str(x.s)})", stable = true)
      val men = (i: Int) =>
        val x = mentions(i)
        if se.spaces.contains(x) then Val.S(s"&i.m[${readMentions.getOrElseUpdate(x, readMentions.size)}]")
        else Val.S(s"zp::unbound_space(${str(x.s)})", stable = true)
      val (c, nr, nm) = FstBackend.closed(Routine(FstBackend.Main, refs, mentions, renamed(top)))
      val (res, scope) = graph(c, mb, params(c, nr, nm, ref, men), tabled = false)
      mb.line(ownedFrom(scope, sp(res)))
      while pending.nonEmpty do function(pending.dequeue())
      val code = new StringBuilder
      code ++= fnDefs
      code ++= "pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {\n"; mb.render(code); code ++= "}\n"
      def encode(pv: PathValue): Array[Int] = pv.items.iterator.map(label).toArray
      // every constant has a byte, or no program
      for w <- consts.keysIterator ++ lits.keysIterator.flatMap(_.paths) do
        if encode(w).exists(l => l < 1 || l > 256) then throw Unsupported(s"${w.show} has an item beyond a byte")
      // the input lists' lengths are part of the code, so that programs batched as one (by equal code)
      // always read equally many inputs: a node demanded only to be left out (a constant in a key) has an
      // index but no text
      code ++= s"// inputs: K ${consts.size}, L ${lits.size}, R ${readRefs.size}, M ${readMentions.size}\n"
      Transpiled(code.toString, consts.keys.toVector, lits.keys.toVector, readRefs.keys.toVector, readMentions.keys.toVector,
                 encode, graphs.toString)
