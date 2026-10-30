package morkl

import java.io.{File, PrintWriter}
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import scala.collection.mutable

/** ==THE C++ BACK-END: ZIPPY COMPILED TO C++ OVER OPENFST==
 *
 *  One back-end for all three dialects.  A program `WProgram[W]` — Zippy_symbols (`W = PathValue`),
 *  Zippy_bits or Zippy_bytes — is compiled from the artifact the operation-graph executor (`execT`) runs:
 *
 *    1. bits and bytes are read as symbols, item for item (`BitsAsSymbols`, `BytesAsSymbols`);
 *    2. `lowerCalls` inlines the acyclic routines and lowers union-saturating recursion to `Fixpoint`;
 *    3. `transpile` builds the operation graph and `optimize` hoists loop invariants out of their loops and
 *       shares common subexpressions (MORKL.scala);
 *    4. every graph becomes straight C++ against cpp/zippy_fst.h ([[Compiler]]):
 *       - an Iteration, Fold or Fixpoint scope is a loop — `for` over the arcs of its source, `for (;;)`
 *         until the state id stops changing — and its binders are locals: the head is the arc's label
 *         and the group's rest is the arc's target, so binding it is free;
 *       - the set algebra between two materializations is ONE lazily composed automaton: `Union`,
 *         `Intersection`, `Subtraction`, `Restriction`, `Raffination`, `Composition`, `Wrap`, `Unwrap`,
 *         `TailsUnion` and `TailsIntersection` build a view whose type is the expression, and nothing is
 *         stored until the view is walked once, by `zf::mat`;
 *       - a value is materialized (into the hash-consed OpenFst store) only where it must be: when it
 *         is used twice or inside a loop, is a scope's result, a routine argument, `Range`'s operand,
 *         the right operand of a `Composition`, or a loop's source;
 *       - residual (recursive) routines are C++ functions, `eval`'s self-call short-cut included;
 *       - results are TABLED by what they read: a loop's groups inside a Fixpoint or a recursive
 *         routine (the next round meets them again), a loop nested in a loop as a whole, and every
 *         routine call.
 *
 *  The dialects differ only in their LABELS ([[Labels]]): a symbol's rank in the program's sorted
 *  symbol table, a bit, a byte — each plus one, since OpenFst reserves label 0 for epsilon.  Label
 *  order is item order, so the store's sorted arcs ARE the canonical order `Range` and `Fold` use.
 *
 *  Generated code holds no data: path constants, literals and the program's inputs are bound by
 *  position at run time, so programs that differ only in their constants share one compiled
 *  function.  [[FstBackend.Batch]] compiles many programs into one binary and runs their cases from
 *  a data file; FstRun.scala drives a whole captured test run through it.  Grounded functions have no
 *  C++ counterpart and are refused ([[Unsupported]]). */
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

  /** one program as C++: `code` defines `run` (to be wrapped in a namespace of the caller's choosing),
   *  and its inputs are bound by position — `consts` (K) and `lits` (L), as symbols and labelled by
   *  `encode`, then main's free `refs` (R) and `mentions` (M) that the environment binds.  Equal `code`
   *  means interchangeable programs.  `graph` is the optimized operation graph it was compiled from. */
  final case class Transpiled[W](code: String, consts: Vector[PathValue], lits: Vector[SpaceValue],
                                 refs: Vector[PathRef], mentions: Vector[SpaceMention],
                                 encode: PathValue => Array[Int], graph: String):
    lazy val key: String =
      val d = java.security.MessageDigest.getInstance("SHA-1").digest(code.getBytes(StandardCharsets.UTF_8))
      d.take(10).map(b => f"${b & 0xff}%02x").mkString

  /** compile `p` in the dialect of `labels`; main's free refs and mentions that `env` does not bind stay
   *  unbound (an error if evaluation reaches them, as in `eval`) */
  def transpile[W](p: WProgram[W], env: WEnv[W], labels: Labels[W]): Transpiled[W] =
    val (sp, se, label) = asSymbols(p, env, labels)
    Compiler(label).program(sp, se).asInstanceOf[Transpiled[W]]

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

  /** how long one program's lowering and each graph's optimization may take; past it the best graph
   *  so far is compiled (every pass preserves meaning, so this only forgoes optimization) */
  private[morkl] val budgetMillis: Double = sys.props.get("zippy.fst.optimizeMillis").flatMap(_.toDoubleOption).getOrElse(3000.0)

  private[morkl] val Main = RoutinePtr("#main")

  /** the expanded size under which an acyclic routine called more than once is inlined */
  private val inlineNodes: Int = sys.props.get("zippy.fst.inlineNodes").flatMap(_.toIntOption).getOrElse(64)

  /** how deep loops nest in one C++ function before the next is a function of its own */
  private[morkl] val outlineDepth: Int = sys.props.get("zippy.fst.outlineDepth").flatMap(_.toIntOption).getOrElse(20)

  /** whether [[Transpiled.graph]] is filled in (it is for the cornerstone dumps, not for a replay) */
  @volatile var keepGraphs: Boolean = false

  /** `lowerCalls`, with bounded inlining.  Recursion is lowered as there — a union-saturating
   *  self-recursion or a mutually recursive SCC becomes a `Fixpoint` — but an acyclic routine is
   *  inlined only if no call of it is inside a loop, its body has no free names of its own, and it is
   *  called once or its body with every inlined callee expanded stays under [[inlineNodes]] nodes;
   *  and a call is inlined by one simultaneous substitution (`Subst`).  (Inlining every acyclic routine is exponential in the translated programs,
   *  whose Iterations are chains of decoder routines, each calling the next once per item.)  The
   *  rest stay routines: C++ functions with call tables (Rust functions on the PathMap back-end).
   *  Returns main's body, the routines by key, and the recursive ones. */
  private[morkl] def lower(main: Routine, ctx: Map[RoutinePtr, Routine]): (Space, Map[RoutinePtr, Routine], Set[RoutinePtr]) =
    import Space.*
    val seen = mutable.LinkedHashMap.empty[RoutinePtr, Routine]
    def gather(s: Space): Unit =
      for rp <- callees(s) if ctx.contains(rp) && !seen.contains(rp) do { seen(rp) = ctx(rp); gather(ctx(rp).body) }
    gather(main.body)
    val lowered = (seen.toMap + (main.name -> main)).map((k, r) => k -> asFixpoint(r).getOrElse(r))
    def edgesOf(m: Map[RoutinePtr, Routine]) = m.map((k, r) => k -> callees(r.body).filter(m.contains))
    def reach(es: Map[RoutinePtr, Set[RoutinePtr]], from: RoutinePtr): Set[RoutinePtr] =
      val out = mutable.Set.empty[RoutinePtr]; val todo = mutable.Stack.from(es(from))
      while todo.nonEmpty do { val x = todo.pop(); if out.add(x) then es(x).foreach(todo.push) }
      out.toSet
    val edges = edgesOf(lowered)
    val recursive = lowered.keySet.filter(k => reach(edges, k)(k))
    var lowered2 = lowered
    for scc <- recursive.map(k => recursive.filter(o => o == k || (reach(edges, k)(o) && reach(edges, o)(k)))) if scc.size >= 2 do
      lowerMutualSCC(scc.toVector.sortBy(_.s), lowered).foreach(rw => lowered2 = lowered2 ++ rw)
    val edges2 = edgesOf(lowered2)
    val rec = lowered2.keySet.filter(k => reach(edges2, k)(k))
    val sites = mutable.Map.empty[RoutinePtr, Int].withDefaultValue(0)
    for r <- lowered2.values; c <- collect(r.body)({ case Call(rp, _, _) => rp })._1 do sites(c._2) += 1
    // a routine called inside a loop body is called once per group: it stays a function, whose call
    // table makes a repeated call — `aoe(q, k, n)` for the same q, `neigh(x, y)` for the same cell — a lookup
    val inLoop = mutable.Set.empty[RoutinePtr]
    def loopCalls(x: WSpace[PathValue], inside: Boolean): Unit = x match
      case WSpace.Call(rp, _, ms) => if inside then inLoop += rp; ms.foreach(loopCalls(_, inside))
      case WSpace.Iteration(src, _, _, body) => loopCalls(src, inside); loopCalls(body, true)
      case WSpace.Fixpoint(init, _, body) => loopCalls(init, inside); loopCalls(body, true)
      case WSpace.Fold(src, _, _, _, _, body, _) => loopCalls(src, inside); loopCalls(body, true)
      case _ => WSpaces.children(x).foreach(loopCalls(_, inside))
    for r <- lowered2.values do loopCalls(Symbols.fromSpace(r.body), false)
    val expanded = mutable.Map.empty[RoutinePtr, Int]
    // a callee's free names are unbound in `eval`'s Call; inlined, the caller's scope would bind them
    def closedOver(r: Routine): Boolean =
      val (fr, fm) = WSpaces.free(Symbols.fromSpace(r.body))
      fr.subsetOf(r.refs.toSet) && fm.subsetOf(r.mentions.toSet)
    def inlinable(k: RoutinePtr): Boolean =
      k != main.name && !rec(k) && !inLoop(k) && closedOver(lowered2(k)) && (sites(k) == 1 || size(k) <= inlineNodes)
    def size(k: RoutinePtr): Int = expanded.get(k) match
      case Some(n) => n
      case None =>
        val calls = collect(lowered2(k).body)({ case Call(rp, _, _) if lowered2.contains(rp) => rp })._1.map(_._2)
        val n = collect(lowered2(k).body)({ case _ => 1 })._1.size + calls.filter(inlinable).map(size).sum
        expanded(k) = n
        n
    val inl = lowered2.filter((k, _) => inlinable(k))
    // one SIMULTANEOUS, capture-avoiding substitution per call (`Subst`), parameters bound as `eval`'s
    // Call binds them (`Map.from`, a later duplicate winning).  `Lower.inline`, which `inlineCalls`
    // runs, substitutes one parameter at a time, so an argument naming a later parameter — `g(s1, x)`
    // for `g(s0, s1) = s0` — is substituted again.
    def once(x: Space): Space = subs(x)(spost = {
      case Call(rp, rs, ms) if inl.get(rp).exists(r => r.refs.length == rs.length && r.mentions.length == ms.length) =>
        val r = inl(rp)
        Subst(r.body, mentions = Map.from(r.mentions zip ms), paths = Map.from(r.refs zip rs))
    })
    def inlined(b: Space): Space = all_forever(b, List(once), Deadline.inMillis(budgetMillis))
    (inlined(lowered2(main.name).body), (lowered2 - main.name).map((k, r) => k -> r.copy(body = inlined(r.body))), rec)

  /** `RecursiveOpGraph.show`'s layout, in time linear in the graph (`show` renders each scope twice) */
  private[morkl] def render(graphs: StringBuilder, g: RecursiveOpGraph, indent: String, head: String = ""): Unit =
    graphs ++= head ++= g.root.show += '\n'
    for (ng, i) <- g.nodes.zipWithIndex do ng match
      case Left(n) => graphs ++= indent ++= s"$i ${n.show}\n"
      case Right(sg) => render(graphs, sg, (indent + "  ").take(48), s"$indent$i ")

  /** a routine with its body's free names (which `eval` leaves unbound in a callee) as extra parameters */
  private[morkl] def closed(r: Routine): (Routine, Int, Int) =
    val (fr, fm) = WSpaces.free(Symbols.fromSpace(r.body))
    val xr = fr.toVector.filterNot(r.refs.contains).sortBy(_.s)
    val xm = fm.toVector.filterNot(r.mentions.contains).sortBy(_.s)
    (r.copy(refs = r.refs ++ xr, mentions = r.mentions ++ xm), r.refs.length, r.mentions.length)

  /** how often each node is read: once per reading node in its own scope, twice from a nested one
   *  (read once per group or round) */
  private[morkl] final class Uses(root: RecursiveOpGraph):
    private val m = new java.util.IdentityHashMap[RecursiveOpGraph, Array[Int]]()
    go(Vector(root))
    def apply(g: RecursiveOpGraph, j: Int): Int = m.get(g)(j)
    private def go(chain: Vector[RecursiveOpGraph]): Unit =
      val g = chain.last
      m.put(g, new Array[Int](g.nodes.length))
      def add(c: (Int, Int)): Unit = m.get(chain(c._1))(c._2) += (if c._1 < g.level then 2 else 1)
      for ng <- g.nodes do ng match
        case Left(n) => n.inputs.foreach(add)
        case Right(sg) => sg.root.inputs.foreach(add); go(chain :+ sg)

  /** the coordinates outside `sg` that its subtree reads */
  private[morkl] def externalRefs(sg: RecursiveOpGraph): Vector[(Int, Int)] =
    val out = mutable.LinkedHashSet.empty[(Int, Int)]
    def go(g: RecursiveOpGraph): Unit = g.nodes.foreach {
      case Left(n) => n.inputs.foreach(c => if c._1 < sg.level then out += c)
      case Right(s) => s.root.inputs.foreach(c => if c._1 < sg.level then out += c); go(s)
    }
    go(sg)
    out.toVector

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

    // ---- routines: one C++ function per routine a graph calls, and per short-cut variant ------------

    private var routines = Map.empty[RoutinePtr, Routine]
    private var recursive = Set.empty[RoutinePtr]
    /** `eval`'s self-call short-cut: a routine whose body is `l \/ self(refs; mentions)` */
    private var shortcut = Map.empty[RoutinePtr, (Space, Vector[Path], Vector[Space])]
    private val fnNames = mutable.LinkedHashMap.empty[String, Option[String]]
    private val pending = mutable.Queue.empty[String]
    private val protos = new StringBuilder
    private val fnDefs = new StringBuilder

    /** a call site's routine (by the graph's `Call` constant) as a C++ function name; `None` if undefined */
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
      override def toString: String = { val sb = new StringBuilder; render(sb); sb.toString }

    /** one graph scope being emitted.  A node's code is written when the node is first needed —
     *  into its own scope's block, which precedes any loop that needs it, since a loop's text is
     *  appended only once its body is complete — so a node nothing reads costs nothing.  `depth`
     *  counts the loops around this scope in its C++ function; a `proxy` stands for a scope of another
     *  function and knows only the values passed in (see `outline`). */
    private final class Scope(val g: RecursiveOpGraph, outer: Vector[Scope], val b: Block, binds: Int => Val,
                              val tabled: Boolean, uses: Uses, depth: Int, proxy: Boolean = false):
      val chain: Vector[Scope] = outer :+ this
      private val vals = new Array[Val](g.nodes.length)
      def fill(j: Int, x: Val): Unit = vals(j) = x
      private val slot: Map[Int, Int] = g.nodes.iterator.zipWithIndex
        .collect { case (Left(n), j) if n.operation.startsWith("Extract") => j }.zipWithIndex.toMap

      def at(c: (Int, Int)): Val = chain(c._1).demand(c._2)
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

      /** the scope's result node, past the pass-through `Union(x, x)`s the optimizer leaves */
      def resultCoord: (Int, Int) =
        var c = (g.level, g.nodes.length - 1)
        var more = true
        while more do
          node(c) match
            case Left(n) if c._1 == g.level && n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) => c = n.inputs(0)
            case _ => more = false
        c

      /** the result's value, not materialized: the caller decides */
      def result(): Val =
        val c = resultCoord
        if c._1 != g.level || vals(c._2) != null then at(c)
        else node(c) match
          case Left(n) if !n.operation.startsWith("Extract") => op(c._2, n, result = true)
          case _ => at(c)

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

      private def op(j: Int, n: Node[(Int, Int)], result: Boolean): Val =
        def in(i: Int): Val = at(n.inputs(i))
        // a view read more than once is stored once; a view read once is inlined where it is read
        def bind(e: String): Val =
          if !result && uses(g, j) > 1 then { val s = v("s"); b.line(s"const zf::S $s = zf::mat(st, $e);"); Val.B(s) }
          else Val.V(e)
        def local(e: String): Val = { val s = v("s"); b.line(s"const zf::S $s = $e;"); Val.B(s) }
        def two(f: String): Val = { val x = view(in(0)); val y = view(in(1)); bind(s"zf::$f($x, $y)") }
        def twoSt(f: String): Val = { val x = view(in(0)); val y = view(in(1)); bind(s"zf::$f(st, $x, $y)") }
        n.operation match
          case "Constant" => Val.P(s"K[${consts.getOrElseUpdate(LiteralCodec.decodeConst(n.constant), consts.size)}]", stable = true)
          case "Concat" =>
            val x = path(in(0)); val y = path(in(1))
            val p = v("p"); b.line(s"const zf::Path $p = zf::Path::cat($x, $y);"); Val.P(p)
          case "Empty" => Val.B("zf::kEmpty", stable = true)
          case "Literal" => Val.B(s"L[${lits.getOrElseUpdate(LiteralStore.resolve(n.constant), lits.size)}]", stable = true)
          case "Singleton" => bind(s"zf::single(st, ${path(in(0))})")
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
              val p = path(at(pc)); bind(s"zf::wrap(${view(in(1))}, $p)")
            case _ => val x = view(in(0)); bind(s"zf::cat($x, ${stored(in(1))})")
          case "Wrap" => val x = view(in(0)); bind(s"zf::wrap($x, ${path(in(1))})")
          case "Unwrap" => in(0) match
            case Val.B(c, _) => local(s"st.unwrap($c, ${path(in(1))})")
            case x => val e = view(x); bind(s"zf::unwrap(st, $e, ${path(in(1))})")
          case "TailsUnion" => bind(s"zf::tails_union(st, ${view(in(0))})")
          case "TailsIntersection" => bind(s"zf::tails_inter(st, ${view(in(0))})")
          case "Range" =>
            val Array(lo, hi) = n.constant.split(",", 2)
            local(s"st.range(${stored(in(0))}, ${lo.trim.toInt}, ${hi.trim.toInt})")
          case "Call" =>
            val args = n.inputs.map(c => (kindOf(c), at(c)))
            val ps = args.collect { case ("path", x) => path(x) }
            val ss = args.collect { case (k, x) if k != "path" => stored(x) }
            fn(n.constant, ps.length, ss.length) match
              case Some(f) => local(s"$f(rt${(ps ++ ss).map(", " + _).mkString})")
              case None => local(s"zf::no_routine(${str(n.constant.stripSuffix("#s"))})")
          case other => throw Unsupported(s"no C++ for the graph operation $other")

      // ---- loops ----------------------------------------------------------------------------------

      private def loop(sg: RecursiveOpGraph): Val =
        if depth >= outlineDepth then outline(sg)
        else { val out = v("s"); inlineLoop(sg, out); Val.B(out) }

      def inlineLoop(sg: RecursiveOpGraph, out: String): Unit = sg.root.operation match
        case "Iteration" => iteration(sg, out)
        case "Fixpoint" => fixpoint(sg, out)
        case "Fold" => fold(sg, out)
        case other => throw Unsupported(s"no C++ for the graph scope $other")

      /** the loop as a function of its own, its parameters the outer values it reads (as a table key
       *  lists them), when loops nest [[outlineDepth]] deep in one function: a C++ compiler's time grows
       *  with the depth of a function's nested scopes, and the translated programs nest a thousand */
      private def outline(sg: RecursiveOpGraph): Val =
        val params = mutable.ArrayBuffer.empty[(String, String)]          // (declaration, argument)
        val read = (sg.root.inputs ++ externalRefs(sg)).distinct
        // a `Singleton` outside is also read through: its path, by a `Composition` (a Wrap) or a Fold
        val through = read.flatMap(c => node(c) match
          case Left(Node("Singleton", _, _, Vector(pc))) if pc._1 < sg.level => Some(pc)
          case _ => None)
        val passed = (read ++ through).distinct.map { c =>
          c -> (at(c) match
            case Val.P(cpp, false) => val q = v("q"); params += (s"const zf::Path& $q" -> cpp); Val.P(q)
            case Val.B(cpp, false) => val q = v("q"); params += (s"zf::S $q" -> cpp); Val.B(q)
            case Val.V(cpp) => val q = v("q"); params += (s"zf::S $q" -> s"zf::mat(st, $cpp)"); Val.B(q)
            case program => program)                                    // constants: the same in every function
        }
        val name = v("f")
        val fb = Block("  ")
        prelude(fb)
        var proxies = Vector.empty[Scope]
        for l <- 0 until sg.level do
          val p = Scope(chain(l).g, proxies, fb, _ => throw IllegalStateException("a proxy has no binders"), tabled, uses, 1, proxy = true)
          for ((cl, j), x) <- passed if cl == l do p.fill(j, x)
          proxies :+= p
        val out = v("s")
        proxies.last.inlineLoop(sg, out)
        fb.line(s"return $out;")
        val sig = s"static zf::S $name(zf::Rt& rt${params.map(", " + _._1).mkString})"
        protos ++= sig ++= ";\n"
        fnDefs ++= sig ++= " {\n"; fb.render(fnDefs); fnDefs ++= "}\n"
        val s0 = v("s")
        b.line(s"const zf::S $s0 = $name(rt${params.map(", " + _._2).mkString});")
        Val.B(s0)

      private def headPath(h: String, into: () => Block): () => Val =
        var hp: Val = null
        () => { if hp == null then { val p = v("hp"); into().line(s"const zf::Path $p = zf::Path::one($h);"); hp = Val.P(p) }; hp }

      /** a loop's input in a local: a source walked by the loop and keyed by its table is stored once */
      private def input(c: (Int, Int)): String = at(c) match
        case Val.V(e) => val s = v("s"); b.line(s"const zf::S $s = zf::mat(st, $e);"); s
        case x => stored(x)

      /** a loop's code (`body`, which sets `out`) in this scope's block.  A loop inside another loop is
       *  tabled WHOLE, by its structure, its inputs and the outer values it reads — the memo an inlined
       *  routine body had as a call: `aoe(q, k, n)` inside n-queens' placements is computed once per q */
      private def enclose(sg: RecursiveOpGraph, out: String, body: Block, inputs: Seq[String]): Unit =
        b.line(s"zf::S $out;")
        if depth >= 1 then
          val k = tableKey(sg, b, inputs, whole = true)
          b.line(s"if (!rt.look($k, $out)) {")
          b.lines(body)
          b.line(s"  rt.keep($k, $out);")
          b.line("}")
        else
          b.line("{")
          b.lines(body)
          b.line("}")

      private def iteration(sg: RecursiveOpGraph, out: String): Unit =
        val src = input(sg.root.inputs(0))
        val it = v("it"); val h = v("h"); val t = v("t"); val acc = v("acc"); val r = v("r")
        val lb = Block(b.indent + "  ")                        // the loop
        val ib = Block(lb.indent + "  ")                       // its body
        val bb = if tabled then Block(ib.indent + "  ") else ib  // the body proper (under the group table)
        val hp = headPath(h, () => bb)
        val inner = Scope(sg, chain, bb, k => if k == 0 then hp() else Val.B(t), tabled, uses, depth + 1)
        ib.line("rt.tick();")
        ib.line(s"const zf::Label $h = $it.label;")
        ib.line(s"const zf::S $t = $it.target;")
        val key = if tabled then Some(tableKey(sg, ib, Seq(h, t), whole = false)) else None
        val wrapped = inner.wrappedByHead
        val res = wrapped.map(x => stored(inner.at(x))).getOrElse(stored(inner.result()))
        key match
          case Some(k) =>
            ib.line(s"zf::S $r;")
            ib.line(s"if (!rt.look($k, $r)) {")
            ib.lines(bb)
            ib.line(s"  $r = $res;")
            ib.line(s"  rt.keep($k, $r);")
            ib.line("}")
          case None => ib.line(s"const zf::S $r = $res;")
        ib.line(if wrapped.isDefined then s"$acc.arc($h, $r);" else s"$acc.add($r);")
        lb.line(s"zf::Acc $acc(st);")
        lb.line(s"for (zf::Arcs $it(st, $src); $it.next();) {")
        lb.lines(ib)
        lb.line("}")
        lb.line(s"$out = $acc.done();")
        enclose(sg, out, lb, Seq(src))

      private def fixpoint(sg: RecursiveOpGraph, out: String): Unit =
        val init = input(sg.root.inputs(0))
        val cur = v("cur"); val nx = v("nx")
        val lb = Block(b.indent + "  ")
        val fb = Block(lb.indent + "  ")
        val inner = Scope(sg, chain, fb, _ => Val.B(cur), tabled = true, uses, depth + 1)
        fb.line("rt.tick();")
        // the step is one fused walk; its union with `cur` is the store's, whose memo outlives the round:
        // most of `cur` is met again in the next round, and a pair met before is a lookup
        val step = stored(inner.result())
        fb.line(s"const zf::S $nx = st.uni($cur, $step);")
        fb.line(s"if ($nx == $cur) break;")
        fb.line(s"$cur = $nx;")
        lb.line(s"zf::S $cur = $init;")
        lb.line("for (;;) {")
        lb.lines(fb)
        lb.line("}")
        lb.line(s"$out = $cur;")
        enclose(sg, out, lb, Seq(init))

      private def fold(sg: RecursiveOpGraph, out: String): Unit =
        val src = input(sg.root.inputs(0))
        val init = path(at(sg.root.inputs(1)))
        val it = v("it"); val h = v("h"); val t = v("t"); val acc = v("acc"); val o = v("o"); val nx = v("nx")
        val lb = Block(b.indent + "  ")
        val fb = Block(lb.indent + "  ")
        val hp = headPath(h, () => fb)
        val inner = Scope(sg, chain, fb, k => if k == 0 then hp() else if k == 1 then Val.P(acc) else Val.B(t), tabled, uses, depth + 1)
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
        enclose(sg, out, lb, Seq(src, init))

      /** a table key: the loop's structure, what is tabled — one group (`whole = false`: its head and
       *  rest) or the whole loop (its inputs) — and every non-constant outer value the loop reads.  Keyed
       *  by structure, not by site, the copies of one loop — a routine body and the short-cut's
       *  re-evaluation of its arguments, say — share one table. */
      private def tableKey(sg: RecursiveOpGraph, into: Block, own: Seq[String], whole: Boolean): String =
        val k = v("k")
        val shape = structuralHash(sg)
        into.line(s"zf::Key $k(${(shape >>> 32).toInt});")
        into.line(s"$k.add(${if whole then ~shape.toInt else shape.toInt});")
        for x <- own do into.line(s"$k.add($x);")
        for c <- externalRefs(sg) do at(c) match
          case Val.P(cpp, false) => into.line(s"$k.add($cpp);")
          case Val.B(cpp, false) => into.line(s"$k.add($cpp);")
          case Val.V(cpp) => into.line(s"$k.add(zf::mat(st, $cpp));")
          case _ => ()
        k
    end Scope

    // ---- graphs and functions ---------------------------------------------------------------------

    /** `r`'s optimized graph emitted into `b`, its parameters bound by `binds` (by slot); its result */
    private def graph(r: Routine, b: Block, binds: Int => Val, tabled: Boolean): Val =
      val g =
        try morkl.optimize(morkl.transpile(r, folds = true), Deadline.inMillis(budgetMillis))
        catch
          case e: NotImplementedError => throw Unsupported(s"no operation graph: ${e.getMessage}")
          case e: MatchError => throw Unsupported(s"no operation-graph node for a subterm: ${e.getMessage.take(120)}")
      if keepGraphs then
        graphs ++= s"== ${r.name.s}(${(r.refs.map(_.s) ++ r.mentions.map(_.s)).mkString(", ")})\n"
        render(graphs, g, "")
      Scope(g, Vector.empty, b, binds, tabled, Uses(g), 0).result()

    /** binds for a closed routine's slots: the first `nr`/`nm` parameters, then unbound names */
    private def params(r: Routine, nr: Int, nm: Int, ref: Int => Val, men: Int => Val): Int => Val = k =>
      if k < r.refs.length then (if k < nr then ref(k) else Val.P(s"zf::unbound_path(${str(r.refs(k).s)})", stable = true))
      else
        val m = k - r.refs.length
        if m < nm then men(m) else Val.B(s"zf::unbound_space(${str(r.mentions(m).s)})", stable = true)

    private def prelude(b: Block): Unit =
      b.line("zf::Store& st = rt.st;")
      b.line("const zf::Path* K = rt.consts.data();")
      b.line("const zf::S* L = rt.lits.data();")

    private def function(constant: String): Unit =
      val short = constant.endsWith("#s")
      val key = RoutinePtr(constant.stripSuffix("#s"))
      val r = routines(key)
      val name = fnNames(constant).get
      val sig = s"static zf::S $name(zf::Rt& rt${r.refs.indices.map(i => s", const zf::Path& a$i").mkString}" +
        s"${r.mentions.indices.map(i => s", zf::S b$i").mkString})"
      protos ++= sig ++= ";\n"
      val fb = Block("  ")
      prelude(fb)
      fb.line("zf::Frame fr(rt);")
      val k = v("k"); val res = v("res")
      fb.line(s"zf::Key $k(${-site()});")
      for i <- r.refs.indices do fb.line(s"$k.add(a$i);")
      for i <- r.mentions.indices do fb.line(s"$k.add(b$i);")
      fb.line(s"zf::S $res;")
      fb.line(s"if (rt.look($k, $res)) return $res;")
      val tabled = recursive(key)
      def body(of: Space, into: Block): Val =
        val (c, nr, nm) = closed(Routine(key, r.refs, r.mentions, of))
        graph(c, into, params(c, nr, nm, i => Val.P(s"a$i"), i => Val.B(s"b$i")), tabled)
      if !short then fb.line(s"$res = ${stored(body(r.body, fb))};")
      else
        // as `eval`: the arguments re-evaluated in the callee, in order, each equal to what was passed
        // (paths, then spaces, stopping at the first that differs) — then only `l`
        val (l, rs, ms) = shortcut(key)
        val same = v("same")
        fb.line(s"bool $same = true;")
        for (q, i) <- rs.zipWithIndex do
          val cb = Block(fb.indent + "  ")
          if q != Path.Deref(r.refs(i)) then                     // a parameter passed on is equal to itself
            val x = stored(body(Singleton(q), cb))
            fb.line(s"if ($same) {"); fb.lines(cb); fb.line(s"  $same = $x == st.wrap(st.eps(), a$i);"); fb.line("}")
        for (m, i) <- ms.zipWithIndex do
          val cb = Block(fb.indent + "  ")
          if m != Mention(r.mentions(i)) then
            val x = stored(body(renamed(m), cb))
            fb.line(s"if ($same) {"); fb.lines(cb); fb.line(s"  $same = $x == b$i;"); fb.line("}")
        val lb = Block(fb.indent + "  ")
        val lx = stored(body(renamed(l), lb))
        val full = fn(key.s, r.refs.length, r.mentions.length).get
        fb.line(s"if ($same) {"); fb.lines(lb); fb.line(s"  $res = $lx;")
        fb.line(s"} else {")
        fb.line(s"  $res = $full(rt${(r.refs.indices.map(i => s", a$i") ++ r.mentions.indices.map(i => s", b$i")).mkString});")
        fb.line("}")
      fb.line(s"rt.keep($k, $res);")
      fb.line(s"return $res;")
      fnDefs ++= s"$sig {\n"; fb.render(fnDefs); fnDefs ++= "}\n"

    def program(sp: WProgram[PathValue], se: WEnv[PathValue]): Transpiled[PathValue] =
      val main = Symbols.toSpace(sp.main)
      val defs = sp.routines.map((k, r) => k -> Symbols.toRoutine(r))
      val (fr, fm) = WSpaces.free(sp.main)
      val refs = fr.toVector.sortBy(_.s)
      val mentions = fm.toVector.sortBy(_.s)
      val (top, lowered, rec) = lower(Routine(Main, refs, mentions, main), defs)
      routines = defs ++ lowered
      recursive = rec
      shortcut = lowered.collect { case (k, Routine(_, _, _, Union(l, Call(rp, rs, ms)))) if rp == k && rec(k) => k -> (l, rs, ms) }
      routines = routines.map((k, r) => k -> r.copy(body = renamed(r.body)))
      // main's inputs are numbered in the order the code first reads them, as constants and literals
      // are: code is generated on demand, so a program can have a free name nothing reads, and two
      // programs with equal code must then still have equal input lists
      val readRefs = mutable.LinkedHashMap.empty[PathRef, Int]
      val readMentions = mutable.LinkedHashMap.empty[SpaceMention, Int]
      val mb = Block("  ")
      prelude(mb)
      mb.line("const zf::Path* R = rt.refs.data();")
      mb.line("const zf::S* M = rt.mens.data();")
      val ref = (i: Int) =>
        val x = refs(i)
        if se.paths.contains(x) then Val.P(s"R[${readRefs.getOrElseUpdate(x, readRefs.size)}]")
        else Val.P(s"zf::unbound_path(${str(x.s)})", stable = true)
      val men = (i: Int) =>
        val x = mentions(i)
        if se.spaces.contains(x) then Val.B(s"M[${readMentions.getOrElseUpdate(x, readMentions.size)}]")
        else Val.B(s"zf::unbound_space(${str(x.s)})", stable = true)
      val (c, nr, nm) = closed(Routine(Main, refs, mentions, renamed(top)))
      val res = graph(c, mb, params(c, nr, nm, ref, men), tabled = false)
      mb.line(s"return ${stored(res)};")
      while pending.nonEmpty do function(pending.dequeue())
      val code = new StringBuilder
      code ++= protos
      code ++= fnDefs
      code ++= "zf::S run(zf::Rt& rt) {\n"; mb.render(code); code ++= "}\n"
      def encode(pv: PathValue): Array[Int] = pv.items.iterator.map(label).toArray
      consts.keysIterator.foreach(encode)                    // every constant has a label, or no program
      lits.keysIterator.foreach(_.paths.foreach(encode))
      Transpiled(code.toString, consts.keys.toVector, lits.keys.toVector, readRefs.keys.toVector, readMentions.keys.toVector,
                 encode, graphs.toString)

  // ---- batches ------------------------------------------------------------------------------------

  /** one evaluation for a batch: a transpiled program, its environment and labels */
  final case class Job[W](id: Long, t: Transpiled[W], env: WEnv[W], labels: Labels[W], reps: Int = 1)

  /** what the runner reported for one job */
  enum Outcome:
    case Value(paths: Vector[Array[Int]], bestNanos: Long, firstNanos: Long, states: Long)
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
        sb ++= s"  {\"${t.key}\", &p$i::run, ${t.consts.length}, ${t.lits.length}, ${t.refs.length}, ${t.mentions.length}},\n"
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
      j.t.consts.foreach(w => { sb.append("K "); labels(j.t.encode(w)) })
      for sv <- j.t.lits do
        val enc = sv.paths.toVector.map(j.t.encode).sortWith(lexLess)
        sb.append("L ").append(enc.length).append('\n')
        enc.foreach(labels)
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
              got(id) = Outcome.Value(ps, f(4).split(' ')(0).toLong, f(4).split(' ')(1).toLong, f(4).split(' ')(2).toLong)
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
    case Outcome.Value(ps, _, _, _) => Right(ps.iterator.map(labels.decode).toSet)
    case Outcome.Failed(k, m) => Left(s"$k: $m")
