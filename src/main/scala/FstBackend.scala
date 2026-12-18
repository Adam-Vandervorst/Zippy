package morkl

import java.io.{File, PrintWriter}
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import scala.collection.mutable
import Plan.{Slice, Uses, externalRefs}

/** ==THE C++ BACK-END: ZIPPY COMPILED TO C++ OVER OPENFST==
 *
 *  One back-end for all three dialects.  A program `WProgram[W]` — Zippy_symbols (`W = PathValue`),
 *  Zippy_bits or Zippy_bytes — is read as symbols, item for item (`BitsAsSymbols`, `BytesAsSymbols`),
 *  and compiled from its [[Plan]], the artifact the operation-graph executor (`execT`) runs: the same
 *  lowering, the same graphs, the same delta Fixpoints and stationary self-calls (Plan.scala).  Every
 *  graph becomes straight C++ against cpp/zippy_fst.h ([[Compiler]]), node for node as `execT` runs it:
 *
 *    - an Iteration or Fold is a `for` over the arcs of its source, and its binders are locals: the
 *      head is the arc's label and the group's rest is the arc's target, so binding it is free;
 *    - a Fixpoint is a `for (;;)` until the state id stops changing, and a `DeltaFixpoint` one that
 *      feeds each round only the last round's new paths, until there are none;
 *    - the set algebra between two materializations is ONE lazily composed automaton: `Union`,
 *      `Intersection`, `Subtraction`, `Restriction`, `Raffination`, `Composition`, `Wrap`, `Unwrap`,
 *      `TailsUnion` and `TailsIntersection` build a view whose type is the expression, and nothing is
 *      stored until the view is walked once, by `zf::mat`;
 *    - a value is materialized (into the hash-consed OpenFst store) only where it must be: when it
 *      is used twice or inside a loop, is a scope's result, a routine argument, `Range`'s operand,
 *      the right operand of a `Composition`, or a loop's source;
 *    - routines are C++ functions, and a stationary self-call (`r#s`) is ∅ when its arguments equal
 *      the function's parameters — stored spaces are equal iff their states are;
 *    - what the compiler knows stays in the code: constants are static paths, literal spaces states
 *      built before the clock starts, `Range`'s bounds normalized.
 *
 *  The dialects differ only in their LABELS ([[Labels]]): a symbol's rank in the program's sorted
 *  symbol table, a bit, a byte — each plus one, since OpenFst reserves label 0 for epsilon.  Label
 *  order is item order, so the store's sorted arcs ARE the canonical order `Range` and `Fold` use.
 *
 *  Generated code reads only main's free names at run time, bound by position.  [[FstBackend.Batch]]
 *  compiles many programs into one binary and runs their cases from a data file; FstRun.scala drives
 *  a whole captured test run through it.  Grounded functions have no C++ counterpart and are refused
 *  ([[Unsupported]]). */
object FstBackend:

  final class Unsupported(msg: String) extends RuntimeException(msg)

  /** a dialect's labels: positive ints whose order is the alphabet's item order */
  trait Labels[W]:
    def dialect: String
    /** how many labels there are: they are 1..size */
    def size: Int
    def encode(w: W): Array[Int]
    def decode(ls: Array[Int]): W

  object Labels:
    val bits: Labels[Bits] = new Labels[Bits]:
      def dialect = "bits"
      def size = 2
      def encode(w: Bits) = w.toSeq.iterator.map(b => if b then 2 else 1).toArray
      def decode(ls: Array[Int]) = Bits.fromSeq(ls.iterator.map(_ == 2))
    val bytes: Labels[Bytes] = new Labels[Bytes]:
      def dialect = "bytes"
      def size = 256
      def encode(w: Bytes) = Array.tabulate(w.length)(w(_) + 1)
      def decode(ls: Array[Int]) = Bytes.fromInts(ls.iterator.map(_ - 1))
    /** a symbol's rank in `table` (sorted, so rank order is `String` order), plus one */
    def symbols(table: SymbolTable): Labels[PathValue] = new Labels[PathValue]:
      def dialect = "symbols"
      def size = table.size
      def encode(w: PathValue) = w.items.iterator.map(table.rank(_) + 1).toArray
      def decode(ls: Array[Int]) = PathValue(ls.iterator.map(l => table.symbol(l - 1)).toList)
    def symbolsFor(p: WProgram[PathValue], e: WEnv[PathValue]): Labels[PathValue] = symbols(SymbolTable.collect(p, e))

    /** the labels of a dialect whose alphabet is fixed, by its [[Alphabet]] */
    def fixed[W](using A: Alphabet[W]): Option[Labels[W]] = A.name match
      case "bits" => Some(bits.asInstanceOf[Labels[W]])
      case "bytes" => Some(bytes.asInstanceOf[Labels[W]])
      case _ => None

  /** one program: `code` defines `run` (and, in C++, `init`), to be wrapped in a namespace or module of
   *  the caller's choosing; its only run-time inputs are main's free `refs` (R) and `mentions` (M) that
   *  the environment binds, by position.  Equal `code` means interchangeable programs.  `graph` is the
   *  plan's operation graphs, rendered (when [[keepGraphs]]). */
  final case class Transpiled[W](code: String, refs: Vector[PathRef], mentions: Vector[SpaceMention],
                                 encode: PathValue => Array[Int], graph: String):
    lazy val key: String =
      val d = java.security.MessageDigest.getInstance("SHA-1").digest(code.getBytes(StandardCharsets.UTF_8))
      d.take(10).map(b => f"${b & 0xff}%02x").mkString

  /** compile `p` in the dialect of `labels`; main's free refs and mentions that `env` does not bind stay
   *  unbound (an error if evaluation reaches them, as in `eval`) */
  def transpile[W](p: WProgram[W], env: WEnv[W], labels: Labels[W]): Transpiled[W] =
    val (sp, se, label) = asSymbols(p, env, labels)
    Compiler(label, plan(sp)).program(se).asInstanceOf[Transpiled[W]]

  /** a Zippy_symbols program's [[Plan]]: what `execT` runs and both back-ends compile */
  private[morkl] def plan(sp: WProgram[PathValue]): Plan =
    Plan(Symbols.toSpace(sp.main), sp.routines.map((k, r) => k -> Symbols.toRoutine(r)))

  /** `p` and `env` read as Zippy_symbols, item for item, and each item's label */
  private[morkl] def asSymbols[W](p: WProgram[W], env: WEnv[W], labels: Labels[W]): (WProgram[PathValue], WEnv[PathValue], String => Int) =
    labels.dialect match
      case "bits" =>
        val t = Translate(BitsAsSymbols())
        (t.program(p.asInstanceOf[WProgram[Bits]]), t.env(env.asInstanceOf[WEnv[Bits]]),
         (s: String) => s match { case "0" => 1; case "1" => 2; case _ => throw Unsupported(s"$s is not a bit") })
      case "bytes" =>
        val t = Translate(BytesAsSymbols())
        (t.program(p.asInstanceOf[WProgram[Bytes]]), t.env(env.asInstanceOf[WEnv[Bytes]]), (s: String) => Integer.parseInt(s, 16) + 1)
      case _ =>
        val l = labels.asInstanceOf[Labels[PathValue]]
        (p.asInstanceOf[WProgram[PathValue]], env.asInstanceOf[WEnv[PathValue]], (s: String) => l.encode(PathValue(s :: Nil))(0))

  /** how deep loops nest in one C++ function before the next is a function of its own */
  private[morkl] val outlineDepth: Int = sys.props.get("zippy.fst.outlineDepth").flatMap(_.toIntOption).getOrElse(20)

  /** whether [[Transpiled.graph]] is filled in (it is for the cornerstone dumps, not for a replay) */
  @volatile var keepGraphs: Boolean = false

  /** `RecursiveOpGraph.show`'s layout, in time linear in the graph (`show` renders each scope twice) */
  private[morkl] def render(graphs: StringBuilder, g: RecursiveOpGraph, indent: String, head: String = ""): Unit =
    graphs ++= head ++= g.root.show += '\n'
    for (ng, i) <- g.nodes.zipWithIndex do ng match
      case Left(n) => graphs ++= indent ++= s"$i ${n.show}\n"
      case Right(sg) => render(graphs, sg, (indent + "  ").take(48), s"$indent$i ")

  /** the plan's graphs, rendered */
  private[morkl] def rendered(plan: Plan): String =
    val graphs = new StringBuilder
    if keepGraphs then
      for (name, g) <- Iterator("#main" -> plan.main) ++ plan.routines.iterator.map((k, f) => k -> f.graph) do
        graphs ++= s"== $name\n"
        render(graphs, g, "")
    graphs.toString

  private final class Compiler(label: String => Int, plan: Plan):
    private var fresh = 0
    private def v(stem: String): String = { fresh += 1; s"$stem$fresh" }

    private def str(s: String): String =
      "\"" + s.flatMap {
        case '"' => "\\\""
        case '\\' => "\\\\"
        case c if c < ' ' || c > '~' => "?"             // names only reach error messages
        case c => c.toString
      } + "\""

    private def labels(pv: PathValue): String = pv.items.map(label).mkString("{", ", ", "}")

    // ---- the program's data: constants as static paths, literals as states built before the clock --

    private val consts = mutable.LinkedHashMap.empty[PathValue, String]
    private def constant(pv: PathValue): String = consts.getOrElseUpdate(pv, s"K${consts.size}")
    private val lits = mutable.LinkedHashMap.empty[SpaceValue, String]
    private def literal(sv: SpaceValue): String = lits.getOrElseUpdate(sv, s"L${lits.size}")

    // ---- routines: one C++ function per routine the plan keeps ---------------------------------------

    private val fnNames = mutable.LinkedHashMap.empty[String, String]
    private val pending = mutable.Queue.empty[String]
    private val protos = new StringBuilder
    private val fnDefs = new StringBuilder
    private def fn(name: String): Option[String] =
      plan.routines.get(name).map(_ => fnNames.getOrElseUpdate(name, { pending += name; s"r${fnNames.size}" }))

    // ---- values ---------------------------------------------------------------------------------------

    /** what a graph node is in the generated code: a path lvalue, a stored space, or a lazy view (an
     *  expression used once, where it is consumed); `stable` values are the program's own constants */
    private enum Val:
      case P(cpp: String, stable: Boolean = false)
      case B(cpp: String, stable: Boolean = false)
      case V(cpp: String)

    private def view(x: Val): String = x match
      case Val.B(c, _) => s"zf::base($c)"
      case Val.V(c) => c
      case Val.P(c, _) => throw IllegalStateException(s"a path where a space belongs: $c")
    private def stored(x: Val): String = x match
      case Val.B(c, _) => c
      case Val.V(c) => s"zf::mat(st, $c)"
      case Val.P(c, _) => throw IllegalStateException(s"a path where a space belongs: $c")
    private def path(x: Val): String = x match
      case Val.P(c, _) => c
      case other => throw IllegalStateException(s"a space where a path belongs: $other")

    /** lines of code, and nested blocks held by reference — written out once, by `render` — so a deep
     *  nest of loops costs its own size, not its size times its depth; indentation stops growing at 24
     *  levels for the same reason */
    private final class Block(indent0: String):
      val indent: String = indent0.take(48)
      private val parts = mutable.ArrayBuffer.empty[AnyRef]
      def line(s: String): Unit = parts += (indent + s)
      def lines(other: Block): Unit = parts += other
      def render(sb: StringBuilder): Unit = parts.foreach {
        case s: String => sb ++= s += '\n'
        case b: Block => b.render(sb)
      }

    /** one graph scope being emitted, node for node as `execT` runs it.  A node's code is written when
     *  the node is first needed — into its own scope's block, which precedes any loop that needs it,
     *  since a loop's text is appended only once its body is complete — so a node nothing reads costs
     *  nothing.  `depth` counts the loops around this scope in its C++ function; a `proxy` stands for a
     *  scope of another function and knows only the values passed in (see `outline`).  `params` are the
     *  function's own parameters, which a stationary self-call compares its arguments with. */
    private final class Scope(val g: RecursiveOpGraph, outer: Vector[Scope], val b: Block, binds: Int => Val,
                              uses: Uses, depth: Int, params: Vector[Val], proxy: Boolean = false):
      val chain: Vector[Scope] = outer :+ this
      private val vals = new Array[Val](g.nodes.length)
      def fill(j: Int, x: Val): Unit = vals(j) = x
      private val slot: Map[Int, Int] = g.nodes.iterator.zipWithIndex
        .collect { case (Left(n), j) if n.operation.startsWith("Extract") => j }.zipWithIndex.toMap

      /** this scope as a branch writing into `into`: what is computed so far is read as it is, and what
       *  the branch computes stays in it */
      def under(into: Block): Scope =
        val s = Scope(g, outer, into, binds, uses, depth, params, proxy)
        for j <- vals.indices if vals(j) != null do s.fill(j, vals(j))
        s.memos ++= memos
        s.forced ++= forced
        s

      // ---- lazy nodes ([[Plan.lazyNodes]]): each computed the first time a loop inside needs it, into a
      // memo declared in this scope's block beside the lambda that computes it, called where it is read

      private lazy val lazies: Set[Int] = if proxy then Set.empty else Plan.lazyNodes(g, node)
      /** each lazy node's memo and lambda, declared in this block */
      private val memos = mutable.Map.empty[Int, (String, String)]
      /** the lazy nodes of scopes around read here, each a memo that this block has set by now */
      private val forced = mutable.Map.empty[(Int, Int), Val]
      def isLazy(j: Int): Boolean = vals(j) == null && lazies(j)
      /** lazy node `j`, read in block `into` (code that runs inside this scope's): its memo, set there if
       *  it is not yet */
      def force(j: Int, into: Block): Val =
        val (m, mk) = memos.getOrElseUpdate(j, {
          val m = v("m"); val mk = v("mk")
          val fb = Block(b.indent + "  ")
          fb.line(s"return ${stored(under(fb).demand(j))};")
          b.line(s"zf::S $m = zf::kUnset;")
          b.line(s"auto $mk = [&]() -> zf::S {")
          b.lines(fb)
          b.line("};")
          (m, mk)
        })
        into.line(s"if ($m == zf::kUnset) $m = $mk();")
        Val.B(m)
      /** node `c`, read in block `into` of this scope: a lazy one is forced there */
      private def lazily(c: (Int, Int), into: Block): Val =
        if c._1 == g.level && isLazy(c._2) then force(c._2, into) else under(into).at(c)
      private def deferred(c: (Int, Int)): Boolean = chain(c._1).isLazy(c._2)

      def at(c: (Int, Int)): Val =
        if c._1 < g.level && chain(c._1).isLazy(c._2) then forced.getOrElseUpdate(c, chain(c._1).force(c._2, b))
        else chain(c._1).demand(c._2)
      def node(c: (Int, Int)): Either[Node[(Int, Int)], RecursiveOpGraph] = chain(c._1).g.nodes(c._2)
      def kindOf(c: (Int, Int)): String = node(c).fold(_.kind, _ => "space")

      def demand(j: Int): Val =
        if vals(j) == null then
          if proxy then throw IllegalStateException(s"an outlined loop reads ${(g.level, j)}, which it was not passed")
          vals(j) = g.nodes(j) match
            case Left(n) if n.operation.startsWith("Extract") => binds(slot(j))
            case Left(n) => op(j, n, result = false)
            case Right(sg) => loop(sg)
        vals(j)

      /** the result's value, not materialized: the caller decides */
      def result(): Val =
        val c = Plan.result(g)
        if c._1 != g.level || vals(c._2) != null then at(c)
        else node(c) match
          case Left(n) if !n.operation.startsWith("Extract") => op(c._2, n, result = true)
          case _ => at(c)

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

      private def op(j: Int, n: Node[(Int, Int)], result: Boolean): Val =
        def in(i: Int): Val = at(n.inputs(i))
        // a view read more than once is stored once; a view read once is inlined where it is read
        def bind(e: String): Val =
          if !result && uses(g, j) > 1 then { val s = v("s"); b.line(s"const zf::S $s = zf::mat(st, $e);"); Val.B(s) }
          else Val.V(e)
        def local(e: String): Val = { val s = v("s"); b.line(s"const zf::S $s = $e;"); Val.B(s) }
        def two(f: String): Val = { val x = view(in(0)); val y = view(in(1)); bind(s"zf::$f($x, $y)") }
        // `y` if the test holds: a `y` only this node reads is computed in the branch, so a call or a
        // loop the test guards runs only when it holds, and so is a lazy one ([[Plan.lazyNodes]]: one the
        // plan hoisted out of the loops this test is in)
        def tested(t: ((Int, Int), Int), y: (Int, Int)): Val =
          val test = hasDepth(t)
          if (y._1 != g.level || uses(g, y._2) != 1) && !deferred(y) then local(s"$test ? ${stored(at(y))} : zf::kEmpty")
          else
            val out = v("s"); val ib = Block(b.indent + "  ")
            ib.line(s"$out = ${stored(lazily(y, ib))};")
            b.line(s"zf::S $out = zf::kEmpty;")
            b.line(s"if ($test) {")
            b.lines(ib)
            b.line("}")
            Val.B(out)
        // a wrap's operand, stored first when it is a composite view: wrapping a stored state adds the
        // prefix's states only, where materializing `Wrap<view>` as one keys its memo by the whole view at
        // every state (aunt in fibonacci: 12%)
        def wrapped(x: Val): String = x match
          case Val.V(e) => val s = v("s"); b.line(s"const zf::S $s = zf::mat(st, $e);"); s"zf::base($s)"
          case other => view(other)
        def twoSt(f: String): Val = { val x = view(in(0)); val y = view(in(1)); bind(s"zf::$f(st, $x, $y)") }
        n.operation match
          case "Constant" => Val.P(constant(LiteralCodec.decodeConst(n.constant)), stable = true)
          case "Concat" =>
            val x = path(in(0)); val y = path(in(1))
            val p = v("p"); b.line(s"const zf::Path $p = zf::Path::cat($x, $y);"); Val.P(p)
          case "Empty" => Val.B("zf::kEmpty", stable = true)
          case "Literal" => Val.B(literal(LiteralStore.resolve(n.constant)), stable = true)
          case "Singleton" => node(n.inputs(0)) match
            // a constant's singleton is a literal
            case Left(Node("Constant", k, _, _)) => Val.B(literal(SpaceValue(Set(LiteralCodec.decodeConst(k)))), stable = true)
            case _ => bind(s"zf::single(st, ${path(in(0))})")
          case "Union" =>
            // a union of three or more operands is one n-ary union of their stored values: a binary
            // tree of views walks every level for every state, and copies every level's state
            val leaves = unionLeaves(j)
            if leaves.length >= 3 then
              val xs = leaves.map(c => stored(at(c)))
              bind(s"zf::union_of({${xs.mkString(", ")}})")
            else two("uni")
          case "Intersection" => two("inter")
          case "Subtraction" => two("sub")
          case "Restriction" => twoSt("res")
          case "Raffination" => twoSt("raf")
          case "Composition" => node(n.inputs(0)) match
            case Left(Node("Singleton", _, _, Vector(pc))) =>       // a constant-length prefix: Wrap
              val p = path(at(pc)); bind(s"zf::wrap(${wrapped(in(1))}, $p)")
            // a test's value times y, on either side (a hoisted value under its guard): y if the test holds
            case Right(sg) if Plan.test(sg, node).isDefined => tested(Plan.test(sg, node).get, n.inputs(1))
            case _ => node(n.inputs(1)) match
              case Right(sg) if Plan.test(sg, node).isDefined => tested(Plan.test(sg, node).get, n.inputs(0))
              case _ => val x = view(in(0)); bind(s"zf::cat($x, ${stored(in(1))})")
          case "Wrap" | "Unwrap" if (node(n.inputs(1)) match
              case Left(Node("Constant", k, _, _)) => LiteralCodec.decodeConst(k).items.isEmpty
              case _ => false) => in(0)                           // by the empty path: the operand
          case "Wrap" => val x = wrapped(in(0)); bind(s"zf::wrap($x, ${path(in(1))})")
          case "Unwrap" => in(0) match
            case Val.B(c, _) => local(s"st.unwrap($c, ${path(in(1))})")
            case x => val e = view(x); bind(s"zf::unwrap(st, $e, ${path(in(1))})")
          case "TailsUnion" => bind(s"zf::tails_union(st, ${view(in(0))})")
          case "TailsIntersection" => bind(s"zf::tails_inter(st, ${view(in(0))})")
          case "Range" =>
            val Array(lo, hi) = n.constant.split(",", 2).map(_.trim.toInt)
            Plan.slice(lo, hi) match
              case Slice.All => in(0)
              case Slice.Nothing => Val.B("zf::kEmpty", stable = true)
              case Slice.Take(from, until) => local(s"st.take(${stored(in(0))}, $from, ${until.fold("UINT64_MAX")(u => s"${u}u")})")
              case Slice.Dynamic(lo, hi) => local(s"st.range(${stored(in(0))}, $lo, $hi)")
          case "Call" =>
            val name = n.constant.stripSuffix(Plan.Stationary)
            val args = n.inputs.map(c => (kindOf(c), at(c)))
            val ps = args.collect { case ("path", x) => path(x) }
            val ss = args.collect { case (k, x) if k != "path" => stored(x) }
            fn(name) match
              case None => local(s"zf::no_routine(${str(name)})")
              case Some(_) if plan.routines(name).refs != ps.length || plan.routines(name).mentions != ss.length =>
                throw Unsupported(s"a call of $name with ${ps.length + ss.length} arguments for " +
                                  s"${plan.routines(name).refs + plan.routines(name).mentions} parameters")
              case Some(f) =>
                val call = s"$f(rt${(ps ++ ss).map(", " + _).mkString})"
                if !n.constant.endsWith(Plan.Stationary) then local(call)
                else
                  // the stationary-argument rule: ∅ when the arguments are the function's own parameters
                  // (stored spaces are equal iff their states are; one passed on needs no test)
                  val same = (ps ++ ss).zip(params).map((x, p) => (x, p match { case Val.P(c, _) => c; case q => stored(q) }))
                    .collect { case (x, p) if x != p => s"$x == $p" }
                  if same.isEmpty then Val.B("zf::kEmpty", stable = true)
                  else local(s"(${same.mkString(" && ")}) ? zf::kEmpty : $call")
          case other => throw Unsupported(s"no C++ for the graph operation $other")

      // ---- loops ----------------------------------------------------------------------------------

      private def loop(sg: RecursiveOpGraph): Val =
        if depth >= outlineDepth then outline(sg)
        else { val out = v("s"); inlineLoop(sg, out); Val.B(out) }

      def inlineLoop(sg: RecursiveOpGraph, out: String): Unit = sg.root.operation match
        case "Iteration" => iteration(sg, out)
        case "Fixpoint" => fixpoint(sg, out, delta = false)
        case "DeltaFixpoint" => fixpoint(sg, out, delta = true)
        case "Fold" => fold(sg, out)
        case other => throw Unsupported(s"no C++ for the graph scope $other")

      /** the loop as a function of its own, its parameters the outer values it reads, when loops nest
       *  [[outlineDepth]] deep in one function: a C++ compiler's time grows with the depth of a
       *  function's nested scopes, and the translated programs nest a thousand */
      private def outline(sg: RecursiveOpGraph): Val =
        val ps = mutable.ArrayBuffer.empty[(String, String)]              // (declaration, argument)
        def pass(x: Val): Val = x match
          case Val.P(cpp, false) => val q = v("q"); ps += (s"const zf::Path& $q" -> cpp); Val.P(q)
          case Val.B(cpp, false) => val q = v("q"); ps += (s"zf::S $q" -> cpp); Val.B(q)
          case Val.V(cpp) => val q = v("q"); ps += (s"zf::S $q" -> s"zf::mat(st, $cpp)"); Val.B(q)
          case program => program                                       // constants: the same in every function
        val read0 = (sg.root.inputs ++ externalRefs(sg)).distinct
        // a test outside is read through to its source, which `test · y` inside tests (`tested`); a
        // guard's `Range(x, -1, 0)` outside is read through: a test reads `x` (`hasDepth`); and so is a
        // filtered source: a loop or a test over it reads its operand (`iteration`, `hasDepth`)
        val tests = read0.flatMap(c => node(c).toOption.flatMap(Plan.test(_, node)).map(_._1))
        val read1 = read0 ++ tests ++ (read0 ++ tests).flatMap(c => Plan.lastPath(c, node))
        val read = (read1 ++ read1.flatMap(c => Plan.filteredSource(c, node).map(_._1))).distinct
        // a `Singleton` outside is also read through: its path, by a `Composition` (a Wrap) or a Fold
        val through = read.flatMap(c => node(c) match
          case Left(Node("Singleton", _, _, Vector(pc))) if pc._1 < sg.level => Some(pc)
          case _ => None)
        val passed = (read ++ through).distinct.map(c => c -> pass(at(c)))
        // the parameters a stationary self-call inside compares with
        val qs = params.map(pass)
        val name = v("f")
        val fb = Block("  ")
        fb.line("zf::Store& st = rt.st;")
        var proxies = Vector.empty[Scope]
        for l <- 0 until sg.level do
          val p = Scope(chain(l).g, proxies, fb, _ => throw IllegalStateException("a proxy has no binders"), uses, 1, qs, proxy = true)
          for ((cl, j), x) <- passed if cl == l do p.fill(j, x)
          proxies :+= p
        val out = v("s")
        proxies.last.inlineLoop(sg, out)
        fb.line(s"return $out;")
        val sig = s"static zf::S $name(zf::Rt& rt${ps.map(", " + _._1).mkString})"
        protos ++= sig ++= ";\n"
        fnDefs ++= sig ++= " {\n"; fb.render(fnDefs); fnDefs ++= "}\n"
        local0(s"$name(rt${ps.map(", " + _._2).mkString})")

      private def local0(e: String): Val = { val s = v("s"); b.line(s"const zf::S $s = $e;"); Val.B(s) }

      private def headPath(h: String, into: () => Block): () => Val =
        var hp: Val = null
        () => { if hp == null then { val p = v("hp"); into().line(s"const zf::Path $p = zf::Path::one($h);"); hp = Val.P(p) }; hp }

      /** a loop's input in a local */
      private def input(c: (Int, Int)): String = at(c) match
        case Val.V(e) => val s = v("s"); b.line(s"const zf::S $s = zf::mat(st, $e);"); s
        case x => stored(x)

      private def enclose(out: String, body: Block): Unit =
        b.line(s"zf::S $out;")
        b.line("{")
        b.lines(body)
        b.line("}")

      /** whether a test's source has a path of its depth, as code: a search that stops at the first, over
       *  a filtered source's own arcs (as `iteration` loops over them) */
      private def hasDepth(t: ((Int, Int), Int)): String =
        val (s, d) = t
        Plan.filteredSource(s, node) match
          case Some((x, keep, hs)) =>
            s"zf::has_depth_in(st, ${input(x)}, $d, {${hs.toVector.map(label).sorted.mkString(", ")}}, $keep)"
          case None =>
            val x = input(s)
            if d == 1 then s"zf::has_groups(st, $x)" else s"zf::has_depth(st, $x, $d)"

      private def iteration(sg: RecursiveOpGraph, out: String): Unit =
        // a test ([[Plan.test]]): `{ε}` if its source has a path that deep
        Plan.test(sg, node).foreach { t =>
          b.line(s"const zf::S $out = ${hasDepth(t)} ? ${literal(SpaceValue(Set(PathValue(Nil))))} : zf::kEmpty;")
          return
        }
        // over `x <| Y` or `x \| Y` for one-item heads `Y`: over `x`'s arcs, those with (or without)
        // a label of `Y`
        val filtered = Plan.filteredSource(sg.root.inputs(0), node)
        val src = input(filtered.fold(sg.root.inputs(0))(_._1))
        if filtered.isEmpty then
          // `src.iter(h, _, {h})`, the heads; `src.iter(_, t, t)`, the union of the rests: TailsUnion
          if Plan.isHead(sg) then { b.line(s"const zf::S $out = st.heads($src);"); return }
          if Plan.isRest(sg) then { b.line(s"const zf::S $out = zf::mat(st, zf::tails_union(st, zf::base($src)));"); return }
          // a body that reads neither head nor rest: its value once, if there is a group — computed under
          // that test if it is lazy
          Plan.invariantResult(sg).foreach { x =>
            if !deferred(x) then b.line(s"const zf::S $out = zf::has_groups(st, $src) ? ${stored(at(x))} : zf::kEmpty;")
            else
              val ib = Block(b.indent + "  ")
              ib.line(s"$out = ${stored(lazily(x, ib))};")
              b.line(s"zf::S $out = zf::kEmpty;")
              b.line(s"if (zf::has_groups(st, $src)) {")
              b.lines(ib)
              b.line("}")
            return
          }
        val it = v("it"); val h = v("h"); val t = v("t"); val acc = v("acc"); val r = v("r")
        val lb = Block(b.indent + "  ")                        // the loop
        val ib = Block(lb.indent + "  ")                       // its body
        val hp = headPath(h, () => ib)
        val inner = Scope(sg, chain, ib, k => if k == 0 then hp() else Val.B(t), uses, depth + 1, params)
        for (_, keep, hs) <- filtered do
          val in = hs.toVector.map(label).sorted.map(l => s"$it.label == $l").mkString(" || ")
          ib.line(if keep then s"if (!(${if in.isEmpty then "false" else in})) continue;" else if in.isEmpty then "" else s"if ($in) continue;")
        ib.line("rt.tick();")
        ib.line(s"const zf::Label $h = $it.label;")
        ib.line(s"const zf::S $t = $it.target;")
        val wrapped = Plan.wrappedByHead(sg)
        val res = wrapped.map(x => stored(inner.at(x))).getOrElse(stored(inner.result()))
        ib.line(s"const zf::S $r = $res;")
        ib.line(if wrapped.isDefined then s"$acc.arc($h, $r);" else s"$acc.add($r);")
        lb.line(s"zf::Acc $acc(st);")
        lb.line(s"for (zf::Arcs $it(st, $src); $it.next();) {")
        lb.lines(ib)
        lb.line("}")
        lb.line(s"$out = $acc.done();")
        enclose(out, lb)

      private def fixpoint(sg: RecursiveOpGraph, out: String, delta: Boolean): Unit =
        val init = input(sg.root.inputs(0))
        val cur = v("cur"); val d = v("delta"); val step = v("step")
        val lb = Block(b.indent + "  ")
        val fb = Block(lb.indent + "  ")
        // the step reads the whole value, or (a delta Fixpoint) only the last round's new paths
        val inner = Scope(sg, chain, fb, _ => Val.B(if delta then d else cur), uses, depth + 1, params)
        fb.line("rt.tick();")
        fb.line(s"const zf::S $step = ${stored(inner.result())};")
        lb.line(s"zf::S $cur = $init;")
        if delta then
          // the first round reads the whole initial value (an additive step may add to ∅), each later
          // one the last round's new paths; a round that adds nothing ends it.  The union with `cur` is
          // the store's, whose memo outlives the round
          fb.line(s"$d = st.sub($step, $cur);")
          fb.line(s"if ($d == zf::kEmpty) break;")
          fb.line(s"$cur = st.uni($cur, $d);")
          lb.line(s"zf::S $d = $init;")
          lb.line("for (;;) {")
        else
          val nx = v("nx")
          fb.line(s"const zf::S $nx = st.uni($cur, $step);")
          fb.line(s"if ($nx == $cur) break;")
          fb.line(s"$cur = $nx;")
          lb.line("for (;;) {")
        lb.lines(fb)
        lb.line("}")
        lb.line(s"$out = $cur;")
        enclose(out, lb)

      private def fold(sg: RecursiveOpGraph, out: String): Unit =
        val src = input(sg.root.inputs(0))
        val init = path(at(sg.root.inputs(1)))
        val it = v("it"); val h = v("h"); val t = v("t"); val acc = v("acc"); val o = v("o"); val nx = v("nx")
        val lb = Block(b.indent + "  ")
        val fb = Block(lb.indent + "  ")
        val hp = headPath(h, () => fb)
        val inner = Scope(sg, chain, fb, k => if k == 0 then hp() else if k == 1 then Val.P(acc) else Val.B(t), uses, depth + 1, params)
        fb.line("rt.tick();")
        fb.line(s"const zf::Label $h = $it.label;")
        fb.line(s"const zf::S $t = $it.target;")
        val Left(Node("FoldStep", _, _, Vector(bodyC, stepC))) = sg.nodes.last: @unchecked
        fb.line(s"$o.add(${stored(inner.at(bodyC))});")
        val upd = inner.node(stepC) match
          case Left(Node("Singleton", _, _, Vector(pc))) => path(inner.at(pc))
          case other => throw IllegalStateException(s"a Fold's update is not a Singleton: $other")
        fb.line(s"zf::Path $nx = $upd;")
        fb.line(s"$acc = std::move($nx);")
        lb.line(s"zf::Path $acc = $init;")
        lb.line(s"zf::Acc $o(st);")
        lb.line(s"for (zf::Arcs $it(st, $src); $it.next();) {")
        lb.lines(fb)
        lb.line("}")
        lb.line(s"$out = $o.done();")
        enclose(out, lb)
    end Scope

    // ---- graphs and functions ---------------------------------------------------------------------

    /** `g` emitted into `b`, its parameters bound by `binds` (by slot); its result */
    private def emit(g: RecursiveOpGraph, b: Block, binds: Int => Val, params: Vector[Val]): Val =
      Scope(g, Vector.empty, b, binds, Uses(g), 0, params).result()

    /** binds for a closed routine's slots: the first `nr`/`nm` parameters, then unbound names */
    private def bindsOf(r: Routine, nr: Int, nm: Int, ref: Int => Val, men: Int => Val): Int => Val = k =>
      if k < r.refs.length then (if k < nr then ref(k) else Val.P(s"zf::unbound_path(${str(r.refs(k).s)})", stable = true))
      else
        val m = k - r.refs.length
        if m < nm then men(m) else Val.B(s"zf::unbound_space(${str(r.mentions(m).s)})", stable = true)

    private def function(name: String): Unit =
      val f = plan.routines(name)
      val fname = fnNames(name)
      val sig = s"static zf::S $fname(zf::Rt& rt${(0 until f.refs).map(i => s", const zf::Path& a$i").mkString}" +
        s"${(0 until f.mentions).map(i => s", zf::S b$i").mkString})"
      protos ++= sig ++= ";\n"
      val fb = Block("  ")
      fb.line("zf::Store& st = rt.st;")
      fb.line("zf::Frame fr(rt);")
      val params = (0 until f.refs).map(i => Val.P(s"a$i")) ++ (0 until f.mentions).map(i => Val.B(s"b$i"))
      val res = emit(f.graph, fb, bindsOf(f.closed, f.refs, f.mentions, i => Val.P(s"a$i"), i => Val.B(s"b$i")), params.toVector)
      fb.line(s"return ${stored(res)};")
      fnDefs ++= s"$sig {\n"; fb.render(fnDefs); fnDefs ++= "}\n"

    def program(se: WEnv[PathValue]): Transpiled[PathValue] =
      // main's inputs are numbered in the order the code first reads them: code is generated on
      // demand, so a program can have a free name nothing reads, and two programs with equal code must
      // then still have equal input lists
      val readRefs = mutable.LinkedHashMap.empty[PathRef, Int]
      val readMentions = mutable.LinkedHashMap.empty[SpaceMention, Int]
      val mb = Block("  ")
      mb.line("zf::Store& st = rt.st;")
      mb.line("const zf::Path* R = rt.refs.data();")
      mb.line("const zf::S* M = rt.mens.data();")
      val ref = (i: Int) =>
        val x = plan.refs(i)
        if se.paths.contains(x) then Val.P(s"R[${readRefs.getOrElseUpdate(x, readRefs.size)}]")
        else Val.P(s"zf::unbound_path(${str(x.s)})", stable = true)
      val men = (i: Int) =>
        val x = plan.mentions(i)
        if se.spaces.contains(x) then Val.B(s"M[${readMentions.getOrElseUpdate(x, readMentions.size)}]")
        else Val.B(s"zf::unbound_space(${str(x.s)})", stable = true)
      val main = Routine(Plan.Main, plan.refs, plan.mentions, Space.Empty)
      val res = emit(plan.main, mb, bindsOf(main, plan.refs.length, plan.mentions.length, ref, men), Vector.empty)
      mb.line(s"return ${stored(res)};")
      while pending.nonEmpty do function(pending.dequeue())
      val code = new StringBuilder
      for (pv, k) <- consts do code ++= s"static const zf::Path $k${labels(pv)};\n"
      // a literal's paths as plain arrays — every path's labels in one, each path's end in another — which
      // a compiler takes in its stride, where a braced list of path objects of 100,000 labels took GCC
      // 75 GB
      for (sv, l) <- lits do
        val ps = sv.paths.toVector.map(pv => pv.items.map(label).toArray).sortWith(lexLess)
        code ++= s"static const zf::Label ${l}d[] = {${if ps.forall(_.isEmpty) then "0" else ps.flatten.mkString(", ")}};\n"
        code ++= s"static const uint32_t ${l}e[] = {${ps.scanLeft(0)(_ + _.length).tail.mkString(", ")}};\n"
        code ++= s"static zf::S $l = zf::kEmpty;\n"
      code ++= protos
      code ++= fnDefs
      // literals are states of the evaluation's store, built before its clock starts
      code ++= "void init(zf::Rt& rt) {\n"
      for (sv, l) <- lits do code ++= s"  $l = rt.st.lit(${l}d, ${l}e, ${sv.paths.size});\n"
      code ++= "}\n"
      code ++= "zf::S run(zf::Rt& rt) {\n"; mb.render(code); code ++= "}\n"
      def encode(pv: PathValue): Array[Int] = pv.items.iterator.map(label).toArray
      Transpiled(code.toString, readRefs.keys.toVector, readMentions.keys.toVector, encode, rendered(plan))

  // ---- batches ------------------------------------------------------------------------------------

  /** one evaluation for a batch: a transpiled program, its environment and labels */
  final case class Job[W](id: Long, t: Transpiled[W], env: WEnv[W], labels: Labels[W], reps: Int = 1)

  /** what the runner reported for one job */
  enum Outcome:
    /** `work`: the store's states (C++) or the steps taken (Rust); the times over the repetitions, and
     *  the time the runner took to build the inputs (before the clock starts) */
    case Value(paths: Vector[Array[Int]], bestNanos: Long, firstNanos: Long, work: Long, meanNanos: Double, sdNanos: Double,
               inputsNanos: Long = 0)
    case Failed(kind: String, message: String)

  /** a batch's source language: how its distinct programs are written out as one compilable unit */
  trait Lang:
    def ext: String
    /** the programs, the `i`-th as program `i` of the runner's table, with the runner's `main` */
    def source(programs: Seq[Transpiled[?]]): String

  /** a located compiler for a [[Lang]] */
  trait Toolchain:
    def lang: Lang
    /** compile `src` into `bin` at optimization level `opt`; `None` on success, else the compiler's complaint */
    def compile(src: File, bin: File, opt: String, minutes: Long): Option[String]

  /** run `cmd`, its output to `log`; `None` on success (the log deleted), else the log */
  private[morkl] def build(cmd: Seq[String], log: File, minutes: Long, env: Map[String, String] = Map.empty): Option[String] =
    val pb = new ProcessBuilder(cmd*).redirectErrorStream(true).redirectOutput(log)
    env.foreach((k, v) => pb.environment.put(k, v))
    val pr = pb.start()
    if !pr.waitFor(minutes, java.util.concurrent.TimeUnit.MINUTES) then
      pr.descendants().forEach(_.destroyForcibly())        // the compiler proper, not just its driver
      pr.destroyForcibly()
      Some(s"compilation timed out after $minutes minutes")
    else if pr.exitValue == 0 then { log.delete(); None }
    else Some(Files.readString(log.toPath))

  /** C++ against cpp/zippy_fst.h: one translation unit, each program in a namespace of its own */
  object Cpp extends Lang:
    def ext = "cc"
    def source(programs: Seq[Transpiled[?]]): String =
      val sb = new StringBuilder("#include \"zippy_fst.h\"\n\n")
      for (t, i) <- programs.zipWithIndex do sb ++= s"namespace p$i {\n${t.code}}\n\n"
      sb ++= "static const zf::Program programs[] = {\n"
      for (t, i) <- programs.zipWithIndex do
        sb ++= s"  {\"${t.key}\", &p$i::init, &p$i::run, ${t.refs.length}, ${t.mentions.length}},\n"
      sb ++= "};\n\nint main(int argc, char** argv) {\n" +
        "  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));\n}\n"
      sb.toString

  /** where the runtime lives: `$ZIPPY_FST` is the CMake build directory of `cpp/` (holding
   *  libzippy_fst), `cpp/` itself is found beside `toolchain.conf`, and the compiler is the `cxx` tool */
  final case class Runtime(build: File, include: File, cxx: String) extends Toolchain:
    def lang: Lang = Cpp
    // -O2: generated code is loops over view templates, which are only fast once inlined
    def compile(src: File, bin: File, opt: String, minutes: Long): Option[String] =
      FstBackend.build(Seq(cxx, "-std=c++17", opt, "-w", s"-I${include.getPath}", src.getPath, "-o", bin.getPath,
                           s"-L${this.build.getPath}", "-lzippy_fst", s"-Wl,-rpath,${this.build.getAbsolutePath}"),
                       new File(bin.getPath + ".compile.txt"), minutes)
  object Runtime:
    def locate(): Either[String, Runtime] =
      val build = sys.env.get("ZIPPY_FST").map(_.trim).filter(_.nonEmpty).map(new File(_))
      val root = Iterator.iterate(new File("").getAbsoluteFile)(_.getParentFile).takeWhile(_ != null)
        .find(d => new File(d, "toolchain.conf").exists)
      val cxx = Tools.tool("cxx")
      for
        b <- build.filter(d => new File(d, "libzippy_fst.so").exists || new File(d, "libzippy_fst.dylib").exists)
               .toRight("C++ back-end not built: run `cmake -S cpp -B <dir> -DOPENFST_SOURCE_DIR=<openfst checkout> && cmake --build <dir>` and set $ZIPPY_FST to <dir>")
        r <- root.toRight("toolchain.conf not found above the working directory")
        c <- cxx.path.toRight(cxx.missing)
      yield Runtime(b, new File(r, "cpp"), c)

  /** a batch: distinct programs compiled into one binary, and the jobs that run on them */
  final class Batch(val dir: File, val name: String, val lang: Lang = Cpp):
    private val programs = mutable.LinkedHashMap.empty[String, (Int, String, Transpiled[?])]
    // the data file is written as jobs are added: a benchmark's inputs, in thirteen targets, outgrow
    // any one in-memory string
    private var data: java.io.Writer = null
    private var written = 0L
    private val jobIds = mutable.ArrayBuffer.empty[Long]
    def size: Int = jobIds.size
    def programCount: Int = programs.size
    def codeSize: Int = programs.valuesIterator.map(_._2.length).sum
    def dataSize: Long = written
    def ids: Seq[Long] = jobIds.toSeq

    def add[W](j: Job[W]): Unit =
      if data == null then
        dir.mkdirs()
        data = java.io.BufferedWriter(java.io.OutputStreamWriter(java.io.FileOutputStream(dat), StandardCharsets.US_ASCII), 1 << 20)
      val (idx, _, _) = programs.getOrElseUpdate(j.t.code, (programs.size, j.t.code, j.t))
      jobIds += j.id
      val sb = new java.lang.StringBuilder
      def flush(): Unit = { data.append(sb); written += sb.length; sb.setLength(0) }
      def labels(w: Array[Int]): Unit =
        sb.append(w.length); w.foreach(l => { sb.append(' '); sb.append(l) }); sb.append('\n')
        if sb.length > (1 << 20) then flush()
      def paths(tag: Char, v: Set[W]): Unit =
        val enc = v.toVector.map(j.labels.encode).sortWith(lexLess)
        sb.append(tag).append(' ').append(enc.length).append('\n')
        enc.foreach(labels)
      sb.append(s"C ${j.id} $idx ${j.reps}\n")
      j.t.refs.foreach(r => { sb.append("R "); labels(j.labels.encode(j.env.paths(r))) })
      j.t.mentions.foreach(m => paths('M', j.env.spaces(m)))
      sb.append("E\n")
      flush()

    def source: String = lang.source(programs.valuesIterator.map(_._3).toVector)

    def src: File = new File(dir, s"$name.${lang.ext}")
    def bin: File = new File(dir, name)
    def dat: File = new File(dir, s"$name.dat")

    def write(): Unit =
      dir.mkdirs()
      Files.writeString(src.toPath, source)
      if data != null then { data.close(); data = null }

    /** compile and link; `None` on success, else the compiler's complaint */
    def compile(tc: Toolchain, opt: String = "-O2", compileMinutes: Long = 30): Option[String] =
      tc.compile(src, bin, opt, compileMinutes)

    /** run every job; a job the binary died on is `Failed("crash", …)` and the rest are resumed */
    def run(options: Seq[String] = Nil, timeoutSeconds: Long = 3600): Map[Long, Outcome] =
      val got = mutable.LinkedHashMap.empty[Long, Outcome]
      var after = -1L
      var done = false
      while !done do
        val cmd = Seq(bin.getPath, dat.getPath) ++ options ++ (if after >= 0 then Seq("--after", after.toString) else Nil)
        val pr = new ProcessBuilder(cmd*).redirectError(ProcessBuilder.Redirect.DISCARD).start()
        val in = new java.io.BufferedReader(new java.io.InputStreamReader(pr.getInputStream, StandardCharsets.US_ASCII), 1 << 20)
        val killer = new Thread(() => {
          try { Thread.sleep(timeoutSeconds * 1000); pr.destroyForcibly(); () }
          catch case _: InterruptedException => ()
        })
        killer.setDaemon(true); killer.start()
        var started = -1L
        var line = in.readLine()
        while line != null do
          if line.startsWith("S ") then started = line.drop(2).toLong
          else if line.startsWith("C ") then
            val f = line.split(" ", 5)
            val id = f(1).toLong
            if f(2) == "ok" then
              val n = f(3).toInt
              val ps = Vector.fill(n) {
                val l = in.readLine().split(' ')
                Array.tabulate(l(0).toInt)(i => l(i + 1).toInt)
              }
              val t = f(4).split(' ')
              got(id) = Outcome.Value(ps, t(0).toLong, t(1).toLong, t(2).toLong, t(3).toDouble, t(4).toDouble,
                                      if t.length > 5 then t(5).toLong else 0)
            else got(id) = Outcome.Failed(f(3), if f.length > 4 then f(4) else "")
            started = -1L
          line = in.readLine()
        val rc = pr.waitFor()
        killer.interrupt()
        if started >= 0 then
          got(started) = Outcome.Failed("crash", s"runner exited with $rc")
          after = started
        else done = true
      got.toMap

  private def lexLess(a: Array[Int], b: Array[Int]): Boolean =
    java.util.Arrays.compare(a, b) < 0

  /** compile and run one batch of jobs: the outcome per job id, or the compiler's complaint */
  def runJobs(dir: File, name: String, jobs: Seq[Job[?]], rt: Toolchain, options: Seq[String] = Nil): Either[String, Map[Long, Outcome]] =
    val b = Batch(dir, name, rt.lang)
    jobs.foreach(j => b.add(j))
    b.write()
    b.compile(rt) match
      case Some(err) => Left(err)
      case None => Right(b.run(options))

  /** evaluate one program on the C++ back-end — transpile, compile, run — in its dialect's labels:
   *  the value, or why there is none */
  def evaluate[W](p: WProgram[W], env: WEnv[W] = WEnv.empty[W], options: Seq[String] = Nil)(using A: Alphabet[W]): Either[String, Set[W]] =
    val labels = Labels.fixed[W].getOrElse(
      Labels.symbolsFor(p.asInstanceOf[WProgram[PathValue]], env.asInstanceOf[WEnv[PathValue]]).asInstanceOf[Labels[W]])
    for
      rt <- Runtime.locate()
      t <- try Right(transpile(p, env, labels)) catch case u: Unsupported => Left(u.getMessage)
      dir = Files.createTempDirectory("zippy-fst").toFile
      got <- runJobs(dir, "one", Seq(Job(1, t, env, labels)), rt, options)
      v <- decode(got.getOrElse(1L, Outcome.Failed("missing", "no outcome")), labels)
    yield v

  /** the decoded value of an outcome, for comparison with a reference `Set[W]` */
  def decode[W](o: Outcome, labels: Labels[W]): Either[String, Set[W]] = o match
    case v: Outcome.Value => Right(v.paths.iterator.map(labels.decode).toSet)
    case Outcome.Failed(k, m) => Left(s"$k: $m")
