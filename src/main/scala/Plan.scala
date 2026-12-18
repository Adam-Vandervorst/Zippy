package morkl

import scala.collection.mutable

/** ==THE GRAPH BACK-ENDS' FRONT END==
 *
 *  One program becomes one PLAN: the operation graphs of `main` and of the routines it still calls,
 *  as `execT` interprets them ([[Plan.run]]) and as the C++ and Rust back-ends compile them
 *  (FstBackend.scala, PathMapBackend.scala).  No step knows which of the three it is for:
 *
 *    1. `lowerCalls`: union-saturating recursion as a `Fixpoint`, a mutually recursive SCC as one tagged
 *       `Fixpoint`, and the acyclic routines inlined by one simultaneous substitution per call —
 *       `Inlining.Bounded`, so that a program grows at most linearly;
 *    2. [[TrieTable]] — TABLING AS A TRIE: a loop body's subterm that depends only on the loop's head,
 *       where the head ranges over a fixed space, is computed once for every head of that space, as a
 *       trie keyed by the head, and read back with `Unwrap`;
 *    3. the STATIONARY-ARGUMENT RULE: in a recursive routine `r = l ∪ r(args)` the self-call is marked
 *       `r#s`, and is ∅ when its arguments equal the routine's own parameters.  That is `eval`'s Call
 *       rule, applied at the call instead of in the callee: both give `l(v₁) ∪ … ∪ l(vₘ)` over the
 *       arguments up to the first stationary one;
 *    4. [[StaticArguments]] — LOOP-INVARIANT CODE MOTION FOR RECURSION: in a recursive routine, a
 *       subterm that reads only the parameters every recursive call passes on unchanged is the same at
 *       every depth, so it is computed once, at the calls from outside, and passed in; and a table (2)
 *       is lifted out of a routine that is not recursive, to where its set is fixed;
 *    5. [[simplify]] (the identities of ∅ and ε, constant folding, path fusion, loop-invariant code
 *       motion, which makes a value under loops that it does not read a [[test]] of their source times
 *       the value), then `transpile` and `optimize` (hoisting and sharing), each graph within the
 *       optimizer's budget;
 *    6. DELTA FIXPOINTS: a `Fixpoint` whose step distributes over unions of its variable ([[additive]])
 *       becomes a `DeltaFixpoint`, run semi-naively: the first round applies the step to the initial
 *       value, each later one to the previous round's new paths only.  For such a step `F(A ∪ Δ) = F(A) ∪ F(Δ)`, so the rounds agree with the naive
 *       `cur ∪ F(cur)` ones at every boundary (DeltaIR.scala's delta schedule; `Delta.lean`'s
 *       `delta_step_eq` for the general rule, of which this is the case without mixed terms).  A call
 *       is additive in an argument when its routine is ([[additivity]], over the whole plan).
 *
 *  What a back-end needs beyond the graphs is in [[Plan.Fn]].  There are no tables: what a memo
 *  saved is a Fixpoint's old paths (6), a head's repeated work (2), a recursion's invariant work (4),
 *  or not saved.  (2) and (4) are the hoisting `optimize` does for loops, carried to where a translated
 *  program has a routine instead of a loop: WordTranslate decodes a symbol-level `Iteration` with
 *  recursive routines, one per byte or bit of the head. */
final case class Plan(main: RecursiveOpGraph, routines: Map[String, Plan.Fn], refs: Vector[PathRef], mentions: Vector[SpaceMention]):
  def graphs: Iterator[RecursiveOpGraph] = Iterator(main) ++ routines.valuesIterator.map(_.graph)

object Plan:
  /** a routine of the plan: `closed` is it with its body's free names appended as parameters (a call
   *  passes `refs` and `mentions` of them; the rest are unbound, an error if read, as in `eval`) */
  final case class Fn(name: String, closed: Routine, refs: Int, mentions: Int, graph: RecursiveOpGraph, recursive: Boolean)

  val Main: RoutinePtr = RoutinePtr("#main")
  /** the self-call the stationary-argument rule applies to */
  val Stationary = "#s"

  /** the optimizer's budget per program and per graph: past it the best graph so far is used (every
   *  pass preserves meaning, so this only forgoes optimization) */
  val budgetMillis: Double = sys.props.get("zippy.plan.optimizeMillis").flatMap(_.toDoubleOption).getOrElse(3000.0)

  /** how large an acyclic routine called from more than one site may be and still be inlined */
  val inlineNodes: Int = sys.props.get("zippy.plan.inlineNodes").flatMap(_.toIntOption).getOrElse(64)

  def apply(top: Space, ctx: PartialFunction[RoutinePtr, Routine] = PartialFunction.empty,
            inlining: Inlining = Inlining.Bounded(inlineNodes)): Plan =
    val (fr, fm) = WSpaces.free(Symbols.fromSpace(top))
    val refs = fr.toVector.sortBy(_.s)
    val mentions = fm.toVector.sortBy(_.s)
    val (lowered0, residual0) = lowerCalls(Routine(Main, refs, mentions, top), ctx, Deadline.inMillis(budgetMillis), inlining)
    val (lowered, residual) = StaticArguments(TrieTable(lowered0), residual0.map((k, r) => k -> r.copy(body = TrieTable(r.body))))
    val calls = residual.map((k, r) => k -> callees(r.body).filter(residual.contains))
    def reaches(from: RoutinePtr): Set[RoutinePtr] =
      val out = mutable.Set.empty[RoutinePtr]; val todo = mutable.Stack.from(calls(from))
      while todo.nonEmpty do { val x = todo.pop(); if out.add(x) then calls(x).foreach(todo.push) }
      out.toSet
    val recursive = residual.keySet.filter(k => reaches(k)(k))
    val main = graph(Routine(Main, refs, mentions, lowered))
    val fns = residual.map { (k, r) =>
      val (c, nr, nm) = closed(r.copy(body = stationary(r, recursive(k))))
      k.s -> Fn(k.s, c, nr, nm, graph(c), recursive(k))
    }
    val adds = additivity(fns)
    deltas(main, adds)
    fns.valuesIterator.foreach(f => deltas(f.graph, adds))
    Plan(main, fns, refs, mentions)

  /** `r` with its body's free names (which `eval` leaves unbound in a callee) as extra parameters */
  def closed(r: Routine): (Routine, Int, Int) =
    val (fr, fm) = WSpaces.free(Symbols.fromSpace(r.body))
    val xr = fr.toVector.filterNot(r.refs.contains).sortBy(_.s)
    val xm = fm.toVector.filterNot(r.mentions.contains).sortBy(_.s)
    (r.copy(refs = r.refs ++ xr, mentions = r.mentions ++ xm), r.refs.length, r.mentions.length)

  /** the body of `r`, its self-call marked when `r` is `l ∪ r(args)`, either way round — or `r(args)`
   *  alone, which is `∅ ∪ r(args)`: `simplify` drops an ∅ operand (`TailsUnion({ε}) ∪ r(…)` is `r(…)`),
   *  and unmarked, a self-call whose arguments stop changing recurses without end */
  private def stationary(r: Routine, rec: Boolean): Space =
    def self(c: Space): Option[Space] = c match
      case Space.Call(rp, rs, ms) if rec && rp == r.name => Some(Space.Call(RoutinePtr(rp.s + Stationary), rs, ms))
      case _ => None
    r.body match
      case Space.Union(l, c) if self(c).isDefined => Space.Union(l, self(c).get)
      case Space.Union(c, l) if self(c).isDefined => Space.Union(self(c).get, l)
      case c => self(c).getOrElse(c)

  private def graph(r: Routine): RecursiveOpGraph =
    val g =
      try optimize(transpile(r.copy(body = simplify(r.body)), folds = true), Deadline.inMillis(budgetMillis))
      catch
        case e: NotImplementedError => throw FstBackend.Unsupported(s"no operation graph: ${e.getMessage}")
        case e: MatchError => throw FstBackend.Unsupported(s"no operation-graph node for a subterm: ${e.getMessage.take(120)}")
        case e: RuntimeException if e.getMessage != null && e.getMessage.endsWith("not found") =>
          throw FstBackend.Unsupported(s"an unbound name: ${e.getMessage}")
    g

  /** the generic simplifications, bottom up, before a routine becomes a graph — what the translations, the
   *  inliner and the hoisting leave of constant operands is not computed at run time, in any back-end:
   *    - the identities of ∅ and of the empty path (`Unwrap(∅, p)` is ∅, `"" · x` is `x`);
   *    - CONSTANT FOLDING: a concatenation of constant paths is one constant; the set operations, `Wrap`
   *      and `Unwrap` by a constant, `TailsUnion` and a constant's singleton, over literals, are one
   *      literal (as `eval` computes them);
   *    - PATH FUSION: `Wrap(Wrap(x, p), q)` is `Wrap(x, q · p)`, `Unwrap(Unwrap(x, p), q)` is
   *      `Unwrap(x, p · q)` and `Wrap({p}, q)` is `{q · p}` — when the outer path reads no name the inner
   *      term does not, so the fused term is hoisted as far as the inner one was;
   *    - `{p} · x` is `Wrap(x, p)`;
   *    - THE CONSUMER MOVED INTO ITS PRODUCER: a `TailsUnion` or `Unwrap(_, q)` goes through unions and
   *      into loop bodies, where it cancels the prefix a producer put in front (`Unwrap(Wrap(A, p · r), p)`
   *      is `Wrap(A, r)`; `TailsUnion(Wrap(A, x · r))` is `Wrap(A, r)` for a one-item `x`, such as a
   *      loop's head) — moved only where it cancels one (`Lower.consumeTails`, `Lower.consumeUnwrap`);
   *    - THE IDENTITY ITERATION: `A.iter(h, t, p · h · t)`, `p` reading neither binder, is
   *      `Wrap(A \ {ε}, p)` (`Lower.Iter_Ident`);
   *    - LOOP-INVARIANT CODE MOTION: the operands of an Iteration's body (the leaves of its union tree)
   *      that read neither its head nor its rest are the same at every group, so they are one value,
   *      `headed(src) · (their union)`, beside the loop over the other operands — `Lower.IterUnion_Indep`
   *      for all of them at once, and `Lower.IterInvariant_Drop` when there are no others.  A factor of
   *      a composition body that reads neither binder is outside the loop (`Lower.IterComposition_Indep`).
   *      Under a loop around it, the guard reads that loop's rest, so the loop's value is a test of its
   *      source ([[test]]) times the invariant value: the value leaves every loop it does not depend on,
   *      and each of those loops is a search for a deep enough path rather than a walk of all of them;
   *    - DISTRIBUTIVITY, last, over each union tree: `g · a ∪ g · b` is `g · (a ∪ b)` and `a · g ∪ b · g`
   *      is `(a ∪ b) · g`, so loops beside each other with invariant bodies over one source test it once. */
  def simplify(s: Space): Space =
    import Space.*
    def eps(p: Path): Boolean = p match
      case Path.Constant(pv) => pv.items.isEmpty
      case _ => false
    def cat(a: Path, b: Path): Path = (a, b) match
      case (Path.Constant(x), Path.Constant(y)) => Path.Constant(PathValue(x.items ++ y.items))
      case (Path.Concat(x, Path.Constant(y)), Path.Constant(z)) => Path.Concat(x, Path.Constant(PathValue(y.items ++ z.items)))
      case _ if eps(a) => b
      case _ if eps(b) => a
      case _ => Path.Concat(a, b)
    def pathNames(p: Path): Set[String] = p match
      case Path.Deref(r) => Set(r.s)
      case Path.Concat(l, r) => pathNames(l) ++ pathNames(r)
      case Path.Constant(_) => Set.empty
      case other => names(Singleton(other))
    def names(x: Space): Set[String] =
      val (fr, fm) = WSpaces.free(Symbols.fromSpace(x))
      fr.map(_.s) ++ fm.map(_.s)
    def lit(ps: Set[PathValue]): Space = if ps.isEmpty then Empty else Literal(SpaceValue(ps))
    def prefixed(x: PathValue, ys: Set[PathValue]) = ys.exists(y => x.items.startsWith(y.items))
    def leaves(x: Space): Vector[Space] = x match
      case Union(a, b) => leaves(a) ++ leaves(b)
      case _ => Vector(x)
    val epsilon = lit(Set(PathValue(Nil)))
    // the path refs and space mentions a term reads and does not bind, once per subterm (a loop's body
    // is asked at every loop around it)
    val freeMemo = new java.util.IdentityHashMap[Space, (Set[String], Set[String])]()
    def pfree(p: Path): (Set[String], Set[String]) = p match
      case Path.Deref(r) => (Set(r.s), Set.empty)
      case Path.Concat(l, r) => both(pfree(l), pfree(r))
      case Path.GroundedPP(q, _) => pfree(q)
      case Path.GroundedSP(x, _) => free(x)
      case _ => (Set.empty, Set.empty)
    def both(a: (Set[String], Set[String]), b: (Set[String], Set[String])) = (a._1 ++ b._1, a._2 ++ b._2)
    def free(x: Space): (Set[String], Set[String]) =
      val hit = freeMemo.get(x)
      if hit != null then hit
      else
        val out = x match
          case Mention(m) => (Set.empty[String], Set(m.s))
          case Call(_, rs, ms) => (rs.map(pfree) ++ ms.map(free)).foldLeft((Set.empty[String], Set.empty[String]))(both)
          case Singleton(p) => pfree(p)
          case Wrap(y, p) => both(free(y), pfree(p))
          case Unwrap(y, p) => both(free(y), pfree(p))
          case Union(a, b) => both(free(a), free(b))
          case Intersection(a, b) => both(free(a), free(b))
          case Subtraction(a, b) => both(free(a), free(b))
          case Restriction(a, b) => both(free(a), free(b))
          case Raffination(a, b) => both(free(a), free(b))
          case Composition(a, b) => both(free(a), free(b))
          case Iteration(src, h, r, t) => val (tr, tm) = free(t); both(free(src), (tr - h.s, tm - r.s))
          case Fold(src, init, acc, h, r, t, upd) =>
            val (tr, tm) = both(free(t), pfree(upd)); both(both(free(src), pfree(init)), (tr - acc.s - h.s, tm - r.s))
          case Fixpoint(init, rec, body) => val (br, bm) = free(body); both(free(init), (br, bm - rec.s))
          case TailsUnion(y) => free(y)
          case TailsIntersection(y) => free(y)
          case Range(y, _, _) => free(y)
          case GroundedPS(p, _) => pfree(p)
          case GroundedSS(y, _) => free(y)
          case Empty | Literal(_) => (Set.empty[String], Set.empty[String])
        freeMemo.put(x, out)
        out
    def invariant(h: PathRef, r: SpaceMention)(x: Space): Boolean = { val (rs, ms) = free(x); !rs(h.s) && !ms(r.s) }
    // the value once if the loop runs a group: bare over a source that provably has one
    // THE GUARD ASKS NO ORDER: `src.iter(_, _, {ε})` is {ε} iff the source has a group, which every
    // back-end compiles as one test (Plan.test) and every translation as one loop over the target's first
    // items.  `Lower.headedGuard`'s `Range(src, -1, 0)` (the last path in the canonical order, headed iff
    // any is) asks for an order: lenprefix cannot keep it, and after a translation it is an ordered
    // slice of the encoded source, materialized and walked (puzzle15 in C++, docs/PATHMAP.md §7 step 9)
    def headed(src: Space, x: Space): Space =
      if Lower.provablyHeaded(src) then x
      else Composition(Iteration(src, PathRef("_").known(1), SpaceMention("_"), epsilon), x)
    // DISTRIBUTIVITY over a union's operands: `g · a ∪ g · b` is `g · (a ∪ b)` — one test, or one
    // concatenation, for both — and `a · g ∪ b · g` is `(a ∪ b) · g`; None when no factor is shared
    def distribute(ls: Vector[Space]): Option[Space] =
      def by(key: PartialFunction[Space, (Space, Space)], make: (Space, Space) => Space)(ls: Vector[Space]): Vector[Space] =
        val keys = ls.map(key.lift)
        val twice = keys.flatten.map(_._1).groupBy(identity).collect { case (g, gs) if gs.size > 1 => g }.toSet
        if twice.isEmpty then ls
        else
          val done = scala.collection.mutable.Set.empty[Space]
          ls.zip(keys).flatMap {
            case (_, Some((g, _))) if twice(g) =>
              if done.add(g) then Some(make(g, keys.collect { case Some((`g`, y)) => y }.reduceLeft(Union(_, _)))) else None
            case (l, _) => Some(l)
          }
      val out = by({ case Composition(x, g) => (g, x) }, (g, x) => Composition(x, g))(
                  by({ case Composition(g, y) => (g, y) }, Composition(_, _))(ls))
      if out.length == ls.length then None else Some(out.reduceLeft(Union(_, _)))
    def mapLeaves(x: Space, f: Space => Space): Space = x match
      case Union(a, b) => Union(mapLeaves(a, f), mapLeaves(b, f))
      case _ => f(x)
    // once per union tree, at its top (so a long one costs its length, not its length squared), after
    // the rules below have made the guards it shares
    def factor(x: Space): Space = subs(x)(spre = { case u @ Union(_, _) =>
      val ls = leaves(u).map(factor)
      distribute(ls).getOrElse { val it = ls.iterator; mapLeaves(u, _ => it.next()) }
    })
    // what is one item: an iteration's or fold's head (by name, where the name means nothing else)
    val heads = Lower.headRefs(s)
    val one = (r: PathRef) => r.lengthHint == 1 || heads(r.s)
    // the prefix `p` puts before the head `h` in `A.iter(h, t, p · h · t)`, when it reads neither binder
    def identityPrefix(q: Path, h: PathRef, r: SpaceMention): Option[Path] = q match
      case Path.Deref(`h`) => Some(Path.ZERO)
      case Path.Concat(pre, Path.Deref(`h`)) if invariant(h, r)(Singleton(pre)) => Some(pre)
      case _ => None
    // a consumer moved into its producer, to the prefixes it cancels (Lower's consumer laws)
    object Consumed:
      def unapply(x: Space): Option[Space] = x match
        case TailsUnion(y) => Lower.consumeTails(y, one, norm)
        case Unwrap(y, q) => Lower.consumeUnwrap(y, q, norm)
        case _ => None
    // the rules once more on a node that a rule built
    def norm(x: Space): Space = rules.applyOrElse(x, identity)
    lazy val rules: PartialFunction[Space, Space] = {
      case Union(Empty, x) => x
      case Union(x, Empty) => x
      case Intersection(Empty, _) | Intersection(_, Empty) => Empty
      case Restriction(Empty, _) | Restriction(_, Empty) => Empty
      case Composition(Empty, _) | Composition(_, Empty) => Empty
      case Subtraction(x, Empty) => x
      case Raffination(x, Empty) => x
      case Subtraction(Empty, _) | Raffination(Empty, _) => Empty
      case Wrap(Empty, _) | Unwrap(Empty, _) | TailsUnion(Empty) | Range(Empty, _, _) => Empty
      case Iteration(Empty, _, _, _) => Empty
      case Wrap(x, p) if eps(p) => x
      case Unwrap(x, p) if eps(p) => x
      // constant folding
      case Literal(SpaceValue(ps)) if ps.isEmpty => Empty
      case Singleton(Path.Constant(p)) => lit(Set(p))
      case Union(Literal(a), Literal(b)) => lit(a.paths ++ b.paths)
      case Intersection(Literal(a), Literal(b)) => lit(a.paths intersect b.paths)
      case Subtraction(Literal(a), Literal(b)) => lit(a.paths diff b.paths)
      case Restriction(Literal(a), Literal(b)) => lit(a.paths.filter(prefixed(_, b.paths)))
      case Raffination(Literal(a), Literal(b)) => lit(a.paths.filterNot(prefixed(_, b.paths)))
      case Composition(Literal(a), Literal(b)) if a.paths.size.toLong * b.paths.size <= 100_000 =>
        lit(for x <- a.paths; y <- b.paths yield PathValue(x.items ++ y.items))
      case Wrap(Literal(a), Path.Constant(p)) => lit(a.paths.map(x => PathValue(p.items ++ x.items)))
      case Unwrap(Literal(a), Path.Constant(p)) =>
        lit(a.paths.collect { case x if x.items.startsWith(p.items) => PathValue(x.items.drop(p.items.length)) })
      case TailsUnion(Literal(a)) => lit(a.paths.collect { case PathValue(_ :: r) => PathValue(r) })
      // path fusion, where it costs no hoisting
      case Wrap(Wrap(x, p), q) if pathNames(q).subsetOf(names(x) ++ pathNames(p)) => Wrap(x, cat(q, p))
      case Unwrap(Unwrap(x, p), q) if pathNames(q).subsetOf(names(x) ++ pathNames(p)) => Unwrap(x, cat(p, q))
      case Wrap(Singleton(p), q) if pathNames(q).subsetOf(pathNames(p)) => Singleton(cat(q, p))
      case Composition(Singleton(p), x) => Wrap(x, p)
      // the consumer moved into its producer: a `TailsUnion` or `Unwrap` through unions and loop bodies
      // to the wraps whose prefix it cancels, so the evidence the consumer drops is never built
      case Consumed(y) => y
      // the identity iteration: every headed path of the source (under an invariant prefix)
      case Iteration(src, h, r, Wrap(Mention(m), q)) if m == r && identityPrefix(q, h, r).isDefined =>
        val pre = identityPrefix(q, h, r).get
        if eps(pre) then Subtraction(src, epsilon) else Wrap(Subtraction(src, epsilon), pre)
      // loop-invariant code motion; a body that is a test already (`⊆ {ε}`, a guard's own) stays
      case Iteration(src, h, r, body) if !Lower.provablyEpsSubset(body) && leaves(body).exists(invariant(h, r)) =>
        val (fixed, varying) = leaves(body).partition(invariant(h, r))
        val once = headed(src, fixed.reduceLeft(Union(_, _)))
        if varying.isEmpty then once else Union(Iteration(src, h, r, varying.reduceLeft(Union(_, _))), once)
      case Iteration(src, h, r, Composition(g, x)) if invariant(h, r)(g) => Composition(g, Iteration(src, h, r, x))
      case Iteration(src, h, r, Composition(x, g)) if invariant(h, r)(g) => Composition(Iteration(src, h, r, x), g)
    }
    factor(subs(s)(spost = rules, ppost = {
      case Path.Concat(l, r) => cat(l, r)
    }))

  /** [[simplify]] on a symbol-level program's main and routine bodies, before a translation lowers its
   *  items to bytes or bits: there a head is one symbol, and a consumer drops one symbol, which after a
   *  translation are several bytes or bits and a decoder loop (FstRun.plan) */
  def simplifyProgram(p: WProgram[PathValue]): WProgram[PathValue] =
    WProgram(Symbols.fromSpace(simplify(Symbols.toSpace(p.main))),
             p.routines.map((k, r) => k -> r.copy(body = Symbols.fromSpace(simplify(Symbols.toSpace(r.body))))))

  /** mark every additive Fixpoint scope of `g` (nested ones included) a `DeltaFixpoint` */
  private def deltas(g: RecursiveOpGraph, adds: Additivity): Unit = g.nodes.foreach {
    case Right(sg) =>
      deltas(sg, adds)
      if sg.root.operation == "Fixpoint" && additive(sg, adds) then sg.root = sg.root.copy(operation = "DeltaFixpoint")
    case _ => ()
  }

  // ---- the additive analysis -------------------------------------------------------------------------

  /** how a node depends on a scope's variable: not at all, additively (`F(A ∪ B) = F(A) ∪ F(B)`), or
   *  otherwise */
  private enum Dep:
    case Free, Lin, Bad

  /** per routine: how many path arguments a call passes, and the space arguments (by index among them)
   *  the routine's value distributes over unions of */
  type Additivity = Map[String, (Int, Set[Int])]

  /** whether Fixpoint scope `sg`'s step distributes over unions of its variable */
  def additive(sg: RecursiveOpGraph, adds: Additivity = Map.empty): Boolean =
    dependence(sg, binder(sg, 0).getOrElse(0), adds) != Dep.Bad

  /** which space parameters each routine of the plan is additive in: the greatest assignment its
   *  bodies confirm, every parameter first assumed additive.  For a recursive routine that is sound by
   *  induction on the depth of its recursion: its value is the limit of approximations that start at ∅
   *  (additive) and apply the body (additive whenever the calls in it are). */
  def additivity(fns: Map[String, Fn]): Additivity =
    var adds: Additivity = fns.map((k, f) => k -> (f.refs, (0 until f.mentions).toSet))
    var changed = true
    while changed do
      val next = fns.map((k, f) => k -> (f.refs, adds(k)._2.filter(m =>
        binder(f.graph, f.closed.refs.length + m).forall(v => dependence(f.graph, v, adds) != Dep.Bad))))
      changed = next != adds
      adds = next
    adds

  /** the dependence of scope `g`'s result on its slot `v`; values from outside `g` are fixed */
  private def dependence(g: RecursiveOpGraph, v: Int, adds: Additivity): Dep =
    import Dep.*
    val dep = new Array[Dep](g.nodes.length)
    def at(c: (Int, Int)): Dep = if c._1 < g.level then Free else dep(c._2)
    def all(ds: Seq[Dep]): Dep = if ds.contains(Bad) then Bad else if ds.contains(Lin) then Lin else Free
    // one operand additive and the others fixed
    def one(ds: Seq[Dep]): Dep = if ds.forall(_ == Free) then Free else if ds.count(_ == Lin) == 1 && !ds.contains(Bad) then Lin else Bad
    for j <- g.nodes.indices do dep(j) = g.nodes(j) match
      case Left(_) if j == v => Lin
      case Left(n) if n.kind == "path" => Free
      case Left(n) =>
        val ins = n.inputs.map(at)
        n.operation match
          case "Union" => all(ins)
          case "Intersection" | "Composition" | "Restriction" => one(ins)
          case "Subtraction" | "Raffination" => if ins(1) != Free then (if ins.forall(_ == Free) then Free else Bad) else ins(0)
          case "Wrap" | "Unwrap" | "TailsUnion" => ins(0)
          // a call (not a stationary one, whose test is an equality) additive in its one varying argument
          case "Call" if !n.constant.endsWith(Stationary) && adds.contains(n.constant) =>
            val (nr, as) = adds(n.constant)
            val varying = ins.indices.filter(ins(_) != Free)
            if varying.isEmpty then Free
            else if varying.length == 1 && ins(varying.head) == Lin && varying.head >= nr && as(varying.head - nr) then Lin
            else Bad
          case _ => if ins.forall(_ == Free) then Free else Bad
      case Right(sg) =>
        val ext = (sg.root.inputs ++ externalRefs(sg)).filter(_._1 == g.level).map(at)
        if ext.forall(_ == Free) then Free
        // a test of an additive source is additive: A ∪ B has a path that long iff A or B has
        else if test(sg, g.lookup).exists((s, _) => at(s) == Lin) &&
                externalRefs(sg).filter(_._1 == g.level).forall(at(_) == Free) then Lin
        else if sg.root.operation == "Iteration" && at(sg.root.inputs(0)) == Lin &&
                externalRefs(sg).filter(_._1 == g.level).forall(at(_) == Free) &&
                dependence(sg, binder(sg, 1).getOrElse(1), adds) != Bad then Lin   // over an additive source, a body additive in its rest
        else Bad
    dep(g.nodes.length - 1)

  // ---- the graphs' shapes, as the compilers read them ----------------------------------------------------

  /** how often each node is read: once per reading node in its own scope, twice from a nested one
   *  (read once per group or round) */
  final class Uses(root: RecursiveOpGraph):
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
  def externalRefs(sg: RecursiveOpGraph): Vector[(Int, Int)] =
    val out = mutable.LinkedHashSet.empty[(Int, Int)]
    def go(g: RecursiveOpGraph): Unit = g.nodes.foreach {
      case Left(n) => n.inputs.foreach(c => if c._1 < sg.level then out += c)
      case Right(s) => s.root.inputs.foreach(c => if c._1 < sg.level then out += c); go(s)
    }
    go(sg)
    out.toVector

  /** the nodes of scope `g` computed the first time they are needed, not in order: spaces (and loops)
   *  that only the bodies of loops inside read, and only where those may not get to them — under a test,
   *  in a loop that runs at most once, in a body computed once if the source has a group — directly or
   *  through other such nodes.  They are values hoisted out of loops and needed only on some of their
   *  paths, so each is computed at most once per run of `g`, and only if needed.  One that a loop's body
   *  reads on every group is computed before the loop: it is needed unless the loop is empty, and
   *  deferring it costs a check on every group.  A node of `g` read by one that is not lazy (a nested
   *  loop's source included), the result, a binder and a constant are not lazy.  `node` reads the
   *  scopes around `g`. */
  def lazyNodes(g: RecursiveOpGraph, node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Set[Int] =
    val n = g.nodes.length
    def own(c: (Int, Int)): Boolean = c._1 == g.level
    val readers = Array.fill(n)(mutable.Set.empty[Int])          // the nodes of `g` that read each
    val nested = Array.fill(n)(Vector.empty[RecursiveOpGraph])     // the loops whose bodies read each
    for (ng, k) <- g.nodes.zipWithIndex do ng match
      case Left(nd) => nd.inputs.filter(own).foreach(c => readers(c._2) += k)
      case Right(sg) =>
        sg.root.inputs.filter(own).foreach(c => readers(c._2) += k)
        externalRefs(sg).filter(own).foreach(c => nested(c._2) :+= sg)
    val r = result(g)
    var lz = (0 until n).filter { j =>
      j != n - 1 && !(own(r) && r._2 == j) && (nested(j).nonEmpty || readers(j).nonEmpty) && (g.nodes(j) match
        case Left(nd) => nd.kind == "space" && nd.inputs.nonEmpty && !nd.operation.startsWith("Extract")
        case Right(_) => true) && nested(j).forall(sg => guardedReads(sg, (g.level, j), Vector(g), node))
    }.toSet
    var changed = true
    while changed do
      val out = lz.filter(j => !readers(j).forall(lz))
      changed = out.nonEmpty
      lz --= out
    lz

  /** whether loop `sg` (nested in `chain`'s last scope) reads node `c` of a scope around only where it
   *  may well not get to it: behind a selective guard, one that asks for a group of a filtered source
   *  (`x <| Y`) — everywhere, if `sg` runs its body at most once, or computes it once if such a source
   *  has a group (a test, an invariant body); else only in nodes computed under such a test (`test · y`,
   *  and what only such nodes read), or in such loops inside.  A guard that asks only whether a rest has
   *  a group (`src.iter(_, _, {ε})`) nearly always holds, so what it guards is computed before the loop */
  private def guardedReads(sg: RecursiveOpGraph, c: (Int, Int), chain: Vector[RecursiveOpGraph],
                           outer: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Boolean =
    val here = chain :+ sg
    val base = chain.head.level
    def at(x: (Int, Int)): Either[Node[(Int, Int)], RecursiveOpGraph] =
      if x._1 >= base && x._1 - base < here.length then here(x._1 - base).nodes(x._2) else outer(x)
    def ins(ng: Either[Node[(Int, Int)], RecursiveOpGraph]): Vector[(Int, Int)] = ng match
      case Left(nd) => nd.inputs
      case Right(t) => t.root.inputs ++ externalRefs(t)
    def selective(src: (Int, Int)): Boolean = filteredSource(src, at).exists(_._2)
    def isTest(x: (Int, Int)): Boolean = at(x).toOption.exists(t => test(t, at).exists((s, _) => selective(s)))
    atMostOnce(sg, at) || (invariantResult(sg).isDefined || test(sg, at).isDefined) && selective(sg.root.inputs(0)) || {
      val m = sg.nodes.length
      // the nodes of `sg` computed only under a test: the `y` of `test · y`, and what only those read
      val readers = Array.fill(m)(List.empty[Int])
      for (ng, k) <- sg.nodes.zipWithIndex; x <- ins(ng) if x._1 == sg.level do readers(x._2) ::= k
      def testOf(k: Int, x: (Int, Int)): Boolean = sg.nodes(k) match
        case Left(nd) => nd.operation == "Composition" && nd.inputs.count(_ == x) == 1 && nd.inputs.exists(y => y != x && isTest(y))
        case _ => false
      val r = result(sg)
      var under = (0 until m).filter(k => k != m - 1 && !(r._1 == sg.level && r._2 == k) && readers(k).nonEmpty).toSet
      var changed = true
      while changed do
        val out = under.filter(k => !readers(k).forall(q => testOf(q, (sg.level, k)) || under(q)))
        changed = out.nonEmpty
        under --= out
      r != c && sg.nodes.indices.forall { k =>
        val ng = sg.nodes(k)
        !ins(ng).contains(c) || under(k) || testOf(k, c) || (ng match
          case Right(t) => !t.root.inputs.contains(c) && guardedReads(t, c, here, outer)
          case _ => false)
      }
    }

  /** whether loop `sg` runs its body at most once per run of the scope around it: its source has one
   *  group at most — `x <| Y` with every path of `Y` starting with one item, a one-path slice, a literal
   *  whose paths share their first item, a singleton (push_out's `atMostOnce`, on the plan's graphs) */
  def atMostOnce(sg: RecursiveOpGraph, node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Boolean =
    def firsts(ps: Set[PathValue]): Int = ps.map(_.items.headOption).size
    (sg.root.operation == "Iteration" || sg.root.operation == "Fold") && sg.root.inputs.nonEmpty && (node(sg.root.inputs(0)) match
      case Left(Node("Restriction", _, _, Vector(_, y))) => node(y) match
        case Left(Node("Literal", k, _, _)) => val ps = LiteralStore.resolve(k).paths; ps.nonEmpty && ps.forall(_.items.nonEmpty) && firsts(ps) == 1
        case Left(Node("Singleton", _, _, Vector(p))) => node(p) match
          case Left(Node("Constant", k, _, _)) => LiteralCodec.decodeConst(k).items.nonEmpty
          case _ => false
        case _ => false
      case Left(Node("Range", k, _, _)) => k.split(",", 2).map(_.trim.toIntOption) match
        case Array(Some(lo), Some(hi)) => hi - lo == 1
        case _ => false
      case Left(Node("Literal", k, _, _)) => firsts(LiteralStore.resolve(k).paths) <= 1
      case Left(Node("Singleton", _, _, _)) => true
      case _ => false)

  /** scope `g`'s result node, past the pass-through `Union(x, x)`s the optimizer leaves */
  def result(g: RecursiveOpGraph): (Int, Int) =
    var c = (g.level, g.nodes.length - 1)
    var more = true
    while more && c._1 == g.level do
      g.nodes(c._2) match
        case Left(n) if n.operation == "Union" && n.inputs.length == 2 && n.inputs(0) == n.inputs(1) => c = n.inputs(0)
        case _ => more = false
    c

  /** the node of scope `g`'s `k`-th binder (an Iteration's head 0 and rest 1; a Fold's head, accumulator, rest) */
  def binder(g: RecursiveOpGraph, k: Int): Option[Int] =
    g.nodes.indices.filter(j => g.nodes(j).left.exists(_.operation.startsWith("Extract"))).lift(k)

  private def own(g: RecursiveOpGraph, c: (Int, Int)): Option[Node[(Int, Int)]] =
    if c._1 == g.level then g.nodes(c._2).left.toOption else None

  /** whether loop `sg`'s value is its heads: its result is the `Singleton` of its own head */
  def isHead(sg: RecursiveOpGraph): Boolean = own(sg, result(sg)) match
    case Some(Node("Singleton", _, _, Vector(h))) => h._1 == sg.level && binder(sg, 0).contains(h._2)
    case _ => false

  /** whether loop `sg`'s value is its rests' union: its result is its own rest */
  def isRest(sg: RecursiveOpGraph): Boolean =
    val c = result(sg)
    c._1 == sg.level && binder(sg, 1).contains(c._2)

  /** loop `sg`'s result when it is a value from outside the loop */
  def invariantResult(sg: RecursiveOpGraph): Option[(Int, Int)] =
    Some(result(sg)).filter(_._1 < sg.level)

  /** `X` when loop `sg`'s result is `X` under its own head — `Wrap(X, h)` or `Singleton(h) · X` */
  def wrappedByHead(sg: RecursiveOpGraph): Option[(Int, Int)] =
    val head = (sg.level, binder(sg, 0).getOrElse(-1))
    own(sg, result(sg)) match
      case Some(Node("Wrap", _, _, Vector(x, h))) if h == head => Some(x)
      case Some(Node("Composition", _, _, Vector(s, x))) => own(sg, s) match
        case Some(Node("Singleton", _, _, Vector(h))) if h == head => Some(x)
        case _ => None
      case _ => None

  /** an Iteration's source `x <| Y` or `x \| Y` with `Y` a constant set of one-item paths: the groups of
   *  `x` whose head is in `Y` (`keep`) or is not, each with its rest in `x` — so the loop runs over `x`'s
   *  own groups, filtered by head, and neither operation is computed.  (The translations' decoders
   *  iterate this way at every item: `(s <| "00").iter(…) \/ (s \| "00").iter(…)`.)  `node` reads a
   *  coordinate of the scope chain; the result is `x`'s coordinate, `keep`, and the heads. */
  def filteredSource(src: (Int, Int), node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Option[((Int, Int), Boolean, Set[String])] =
    node(src) match
      case Left(Node(op @ ("Restriction" | "Raffination"), _, _, Vector(x, y))) =>
        val heads: Option[Set[PathValue]] = node(y) match
          case Left(Node("Literal", k, _, _)) => Some(LiteralStore.resolve(k).paths)
          case Left(Node("Singleton", _, _, Vector(pc))) => node(pc) match
            case Left(Node("Constant", k, _, _)) => Some(Set(LiteralCodec.decodeConst(k)))
            case _ => None
          case _ => None
        heads.filter(_.forall(_.items.length == 1)).map(hs => (x, op == "Restriction", hs.map(_.items.head)))
      case _ => None

  /** `x` for `Range(x, -1, 0)`, `x`'s last path, which has a group iff `x` has one (ε sorts first) — the
   *  source of the guard push_out puts on a loop's invariant union operand, and of `Lower.headedGuard` */
  def lastPath(c: (Int, Int), node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Option[(Int, Int)] = node(c) match
    case Left(Node("Range", k, _, Vector(x))) if k.split(",", 2).map(_.trim).sameElements(Array("-1", "0")) => Some(x)
    case _ => None

  /** loop `sg` as a TEST: `{ε}` if its source has a path of at least `depth` items, ∅ otherwise.  A loop
   *  whose value at each group is `{ε}` is one of depth 1 — a guard, whose source `Range(x, -1, 0)` is
   *  read as `x` ([[lastPath]]); a loop whose value at each group is a test of its rest is one of the
   *  rest's depth plus one.  `node` reads the coordinates around `sg`.  The result is the source and the
   *  depth, `minLength` permitting less ([[minLength]]: a source whose every path is at least that long
   *  has one iff it has a group). */
  def test(sg: RecursiveOpGraph, node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Option[((Int, Int), Int)] =
    def go(sg: RecursiveOpGraph, node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Option[((Int, Int), Int)] =
      if sg.root.operation != "Iteration" then None
      else
        def at(c: (Int, Int)) = if c._1 == sg.level then sg.nodes(c._2) else node(c)
        val src = sg.root.inputs(0)
        val c = result(sg)
        if c._1 != sg.level then None
        else at(c) match
          case Left(Node("Singleton", _, _, Vector(pc))) => at(pc) match
            case Left(Node("Constant", k, _, _)) if LiteralCodec.decodeConst(k).items.isEmpty => Some((lastPath(src, at).getOrElse(src), 1))
            case _ => None
          case Left(Node("Literal", k, _, _)) if LiteralStore.resolve(k).paths == Set(PathValue(Nil)) => Some((lastPath(src, at).getOrElse(src), 1))
          case Right(inner) => binder(sg, 1).flatMap(r => go(inner, at).collect { case (s, d) if s == (sg.level, r) => (src, d + 1) })
          case _ => None
    go(sg, node).map((s, d) => if d > 1 && minLength(s, node) >= d then (s, 1) else (s, d))

  /** a lower bound on the number of items of every path of node `c` (0 when nothing is known): what a
   *  restriction by, a concatenation with or a wrap in a constant puts in front of its paths */
  def minLength(c: (Int, Int), node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Int =
    def go(c: (Int, Int), fuel: Int): Int = if fuel == 0 then 0 else node(c) match
      case Left(Node("Literal", k, _, _)) =>
        val ps = LiteralStore.resolve(k).paths
        if ps.isEmpty then Int.MaxValue else ps.iterator.map(_.items.length).min
      case Left(Node("Singleton", _, _, Vector(p))) => constantLength(p, node).getOrElse(0)
      case Left(Node("Restriction" | "Intersection", _, _, Vector(x, y))) => go(x, fuel - 1) max go(y, fuel - 1)
      case Left(Node("Union", _, _, Vector(x, y))) => go(x, fuel - 1) min go(y, fuel - 1)
      case Left(Node("Subtraction" | "Raffination" | "Range", _, _, ins)) => go(ins(0), fuel - 1)
      case Left(Node("Composition", _, _, Vector(x, y))) => (go(x, fuel - 1).toLong + go(y, fuel - 1)).min(Int.MaxValue).toInt
      case Left(Node("Wrap", _, _, Vector(x, p))) => (go(x, fuel - 1).toLong + constantLength(p, node).getOrElse(0)).min(Int.MaxValue).toInt
      case _ => 0
    go(c, 32)

  private def constantLength(p: (Int, Int), node: ((Int, Int)) => Either[Node[(Int, Int)], RecursiveOpGraph]): Option[Int] = node(p) match
    case Left(Node("Constant", k, _, _)) => Some(LiteralCodec.decodeConst(k).items.length)
    case _ => None

  /** `Range(lo, hi)`'s bounds normalized as far as they alone decide (`RangeBounds.normalize`): the
   *  operand itself, nothing, the canonical ranks `from until` (`until` past the end meaning the
   *  end), or — a bound counted from the end — only at run time */
  enum Slice:
    case All, Nothing
    case Take(from: Int, until: Option[Int])
    case Dynamic(lo: Int, hi: Int)

  def slice(lo: Int, hi: Int): Slice =
    if lo >= 0 && hi > 0 then
      val (from, until) = if lo == 0 then (0, hi) else (lo - 1, hi - 1)
      if until <= from then Slice.Nothing else Slice.Take(from, Some(until))
    else if lo >= 0 && hi == 0 then
      if lo <= 1 then Slice.All else Slice.Take(lo - 1, None)
    else Slice.Dynamic(lo, hi)

  // ---- running a plan: execT ----------------------------------------------------------------------------

  /** the plan's value under `execT`, its inputs from `env` */
  def run(p: Plan, env: WEnv[PathValue]): SpaceValue =
    val index: PartialFunction[String, RecursiveOpGraph] = { case k if p.routines.contains(k) => p.routines(k).graph }
    runGraphT(p.main,
              p.refs.collect { case r if env.paths.contains(r) => r.s -> Interner.internPath(env.paths(r).items) }.toMap,
              p.mentions.collect { case m if env.spaces.contains(m) => m.s -> ITrie.fromSpaceValue(SpaceValue(env.spaces(m))) }.toMap,
              index).toSpaceValue

/** ==TABLING AS A TRIE==
 *
 *  A subterm `E` of an Iteration's body that reads the head `h` and nothing bound by a loop around it —
 *  under an Iteration whose source is drawn from a space `U` that is also fixed for those loops (`U`,
 *  `U \ X`, `U ∩ X`, `X ∩ U`, `U <| X` or `U \| X`) — equals `Unwrap(T, h)` for the trie
 *  `T = U.iter(h', _, h' · E[h := h'])`, at every head `h` of the source, which is a head of `U`.  `T`
 *  depends on nothing the loops bind, so the graph optimizer hoists it out of them: `E` is computed
 *  once per head of `U` rather than once per head per pass of the enclosing loops.  n-queens' `aoe(q, k,
 *  n)` is the example: one trie of attacked squares per row, read once per placement.
 *
 *  A head may be spread over a chain of Iterations, each over the rest of the one before, or over that
 *  rest restricted or raffinated by a fixed set — `s.iter(b₀, r₀, r₀.iter(b₁, r₁, …))`, as a symbol is
 *  iterated item by item where it is several bytes or bits (`interned4`), or `(r₀ \| "00").iter(b₁, …)`
 *  where it is decoded (`cstring-unrolled`).  Then `E` may read any of `b₀ … bₖ`, and `T` is the same
 *  chain over `U` down to the last head `E` reads, read back with `Unwrap(T, b₀ · … · bⱼ)`.  The source
 *  may be any chain of subtractions, restrictions, raffinations and intersections down to a fixed `U`:
 *  its heads are heads of `U`.
 *
 *  Only a subterm with a loop or a call in it is tabled, and only in an Iteration nested in another
 *  loop (otherwise the trie would be computed as often as the subterm). */
object TrieTable:
  import Space.*

  def apply(s: Space): Space = Run().go(s, Set.empty)

  /** the names of a table's binders, unique across plans: a table may be hoisted out of its routine */
  private val fresh = java.util.concurrent.atomic.AtomicLong(0)
  def isTable(h: PathRef): Boolean = h.s.startsWith("#tab")

  /** the names a term reads but does not bind, refs and mentions alike */
  private def names(x: Space): Set[String] =
    val (fr, fm) = WSpaces.free(Symbols.fromSpace(x))
    fr.map(_.s) ++ fm.map(_.s)

  private def costly(x: Space): Boolean =
    collect(x)({ case _: Iteration | _: Fixpoint | _: Fold | _: Call => () })._1.nonEmpty

  private final class Run:
    private def freshName(stem: String): String = s"#tab${fresh.incrementAndGet()}#$stem"

    /** `bound`: the names the loops around `x` bind */
    def go(x: Space, bound: Set[String]): Space = x match
      case Iteration(src, h, t, body) =>
        val src2 = go(src, bound)
        val inner = bound + h.s + t.s
        val body2 = go(body, inner)
        fixedPart(src2, bound) match
          case Some(u) if bound.nonEmpty => Iteration(src2, h, t, table(body2, Vector(Level(h, t, identity)), u, inner, Set.empty))
          case _ => Iteration(src2, h, t, body2)
      case Fold(src, i, a, h, r, body, u) => Fold(go(src, bound), i, a, h, r, go(body, bound + a.s + h.s + r.s), u)
      case Fixpoint(init, rec, body) => Fixpoint(go(init, bound), rec, go(body, bound + rec.s))
      case Union(a, b) => Union(go(a, bound), go(b, bound))
      case Intersection(a, b) => Intersection(go(a, bound), go(b, bound))
      case Subtraction(a, b) => Subtraction(go(a, bound), go(b, bound))
      case Restriction(a, b) => Restriction(go(a, bound), go(b, bound))
      case Raffination(a, b) => Raffination(go(a, bound), go(b, bound))
      case Composition(a, b) => Composition(go(a, bound), go(b, bound))
      case Wrap(a, p) => Wrap(go(a, bound), p)
      case Unwrap(a, p) => Unwrap(go(a, bound), p)
      case TailsUnion(a) => TailsUnion(go(a, bound))
      case TailsIntersection(a) => TailsIntersection(go(a, bound))
      case Range(a, lo, hi) => Range(go(a, bound), lo, hi)
      case Call(r, rs, ms) => Call(r, rs, ms.map(go(_, bound)))
      case other => other

    /** the space the source's heads are drawn from, if it is fixed for the loops around */
    private def fixedPart(src: Space, bound: Set[String]): Option[Space] =
      def fixed(u: Space) = (names(u) intersect bound).isEmpty
      def within(a: Space) = if fixed(a) then Some(a) else fixedPart(a, bound)
      if fixed(src) then None                                 // the whole loop is fixed: the optimizer hoists it
      else src match
        case Subtraction(a, _) => within(a)
        case Raffination(a, _) => within(a)
        case Restriction(a, _) => within(a)
        case Intersection(a, b) => if fixed(b) then Some(b) else within(a).orElse(fixedPart(b, bound))
        case _ => None

    /** one Iteration of a chain: its head and rest, and its source as a function of the rest before */
    private final case class Level(h: PathRef, t: SpaceMention, source: Space => Space)

    /** the source of an Iteration that continues a chain whose last rest is `t`: that rest, or it
     *  restricted or raffinated by a set fixed in `scope` */
    private def continued(src: Space, t: SpaceMention, scope: Set[String]): Option[Space => Space] =
      def fixed(c: Space) = (names(c) intersect scope).isEmpty
      src match
        case Mention(t0) if t0 == t => Some(x => x)
        case Restriction(Mention(t0), c) if t0 == t && fixed(c) => Some(x => Restriction(x, c))
        case Raffination(Mention(t0), c) if t0 == t && fixed(c) => Some(x => Raffination(x, c))
        case _ => None

    /** `body` with its maximal costly subterms that read some of the chain's heads and no other
     *  loop-bound name tabled over `u`; `local`: the names binders inside `body` bind above the current
     *  subterm (a chain's rests among them) */
    private def table(body: Space, levels: Vector[Level], u: Space, bound: Set[String], local: Set[String]): Space =
      def rec(x: Space, local2: Set[String]): Space = table(x, levels, u, bound, local2)
      val heads = levels.map(_.h)
      val ns = names(body)
      val read = heads.lastIndexWhere(h => ns(h.s))
      if read >= 0 && (ns -- heads.map(_.s) intersect (bound ++ local)).isEmpty && costly(body) then
        val ls = levels.take(read + 1)
        val h2 = ls.map(_ => PathRef(freshName("h")).known(1))
        val t2 = ls.map(_ => SpaceMention(freshName("t")))
        val e2 = Subst(body, paths = ls.map(_.h).zip(h2.map(Path.Deref(_))).toMap)
        val key = (hs: Vector[PathRef]) => hs.map(h => Path.Deref(h): Path).reduceLeft(Path.Concat(_, _))
        val keyed: Space = Composition(Singleton(key(h2)), e2)
        val trie = ls.indices.foldRight(keyed)((i, inner) =>
          Iteration(if i == 0 then u else ls(i).source(Mention(t2(i - 1))), h2(i), t2(i), inner))
        Unwrap(trie, key(ls.map(_.h)))
      else body match
        case Iteration(src, h1, t1, b) => continued(src, levels.last.t, bound ++ local) match
          case Some(f) => Iteration(rec(src, local), h1, t1, table(b, levels :+ Level(h1, t1, f), u, bound, local + h1.s + t1.s))
          case None => Iteration(rec(src, local), h1, t1, rec(b, local + h1.s + t1.s))
        case Fold(src, i, a, h1, r1, b, upd) => Fold(rec(src, local), i, a, h1, r1, rec(b, local + a.s + h1.s + r1.s), upd)
        case Fixpoint(init, v, b) => Fixpoint(rec(init, local), v, rec(b, local + v.s))
        case Union(a, b) => Union(rec(a, local), rec(b, local))
        case Intersection(a, b) => Intersection(rec(a, local), rec(b, local))
        case Subtraction(a, b) => Subtraction(rec(a, local), rec(b, local))
        case Restriction(a, b) => Restriction(rec(a, local), rec(b, local))
        case Raffination(a, b) => Raffination(rec(a, local), rec(b, local))
        case Composition(a, b) => Composition(rec(a, local), rec(b, local))
        case Wrap(a, p) => Wrap(rec(a, local), p)
        case Unwrap(a, p) => Unwrap(rec(a, local), p)
        case TailsUnion(a) => TailsUnion(rec(a, local))
        case TailsIntersection(a) => TailsIntersection(rec(a, local))
        case Range(a, lo, hi) => Range(rec(a, local), lo, hi)
        case Call(r, rs, ms) => Call(r, rs, ms.map(rec(_, local)))
        case other => other

/** ==LOOP-INVARIANT CODE MOTION FOR RECURSION==
 *
 *  A recursive routine is a loop, and its STATIC parameters — those every recursive call passes on
 *  unchanged, in the same position — are the loop's invariants.  A subterm of its body that reads only
 *  static parameters (and calls nothing of its own recursion) has the same value at every depth of
 *  the recursion: it becomes a parameter of its own, computed at each call from outside the recursion
 *  (by substituting that call's arguments) and passed on unchanged inside it.  Hoisted to the call,
 *  it is in the caller's graph, whose optimizer can hoist it further, out of the caller's loops.
 *
 *  This is what `optimize`'s hoisting does for an Iteration's body, done where WordTranslate has put a
 *  routine in the Iteration's place: a decoder `q(acc, ft…; s)` peels one byte (or bit) of each head
 *  per call and passes the outer heads `ft…` on unchanged, so the body's work on the outer heads alone
 *  is done once per decoded loop instead of once per step of the decoding.
 *
 *  A routine that is not recursive is a loop of one round: what it computes from its parameters alone
 *  it computes per call either way.  Two kinds of term are hoisted out of it all the same:
 *
 *    - its TABLES ([[TrieTable]]): a table is built for every head of a set the routine's loops do not
 *      change, but the routine may be called once per group of a loop around the call, where the set
 *      does not change either — hoisted, the table is built where its set is fixed, not once per call;
 *    - its costly terms (a loop or a call in them) that read only PASSED-ON parameters: those every
 *      call gives the caller's own parameter.  In the caller the term then reads only the caller's
 *      parameters, and it is hoisted again, up a chain of routines to where those values are bound.
 *      A decoder chain that counts down ([[LengthPrefixCode]]: `q₃ → q₂ → q₁ → body`) passes the outer
 *      heads on unchanged, so the body's work on them is done once per decoded loop, as it is out of a
 *      recursive decoder.
 *
 *  Routines are processed callees first, so a caller sees the terms hoisted into its calls.  A mutually
 *  recursive group is processed as one, when its routines have the same arity: a position is static
 *  when every call within the group passes the caller's own parameter there. */
object StaticArguments:
  import Space.*

  def apply(top: Space, routines: Map[RoutinePtr, Routine]): (Space, Map[RoutinePtr, Routine]) =
    var rs = routines
    var main = top
    for group <- bottomUp(routines) do
      val members = group.toVector.sortBy(_.s).map(rs)
      hoist(members, passedOn(members.head, main, rs)).foreach { (members, external) =>
        rs = rs ++ members.map(r => r.name -> r)
        main = external(main)
        rs = rs.map((k, r) => k -> (if group(k) then r else r.copy(body = external(r.body))))
      }
    (main, rs)

  /** the routines' strongly connected groups, callees before callers */
  private def bottomUp(routines: Map[RoutinePtr, Routine]): Vector[Set[RoutinePtr]] =
    val calls = routines.map((k, r) => k -> callees(r.body).filter(routines.contains))
    def reach(k: RoutinePtr): Set[RoutinePtr] =
      val out = mutable.Set.empty[RoutinePtr]; val todo = mutable.Stack.from(calls(k))
      while todo.nonEmpty do { val x = todo.pop(); if out.add(x) then calls(x).foreach(todo.push) }
      out.toSet
    val reaches = routines.keySet.iterator.map(k => k -> reach(k)).toMap
    val group = routines.keySet.iterator.map(k => k -> (reaches(k).filter(o => reaches(o)(k)) + k)).toMap
    val out = Vector.newBuilder[Set[RoutinePtr]]
    val done = mutable.Set.empty[Set[RoutinePtr]]
    def visit(g: Set[RoutinePtr]): Unit =
      if done.add(g) then
        for k <- g.toVector.sortBy(_.s); c <- calls(k).toVector.sortBy(_.s) if !g(c) do visit(group(c))
        out += g
    routines.keySet.toVector.sortBy(_.s).foreach(k => visit(group(k)))
    out.result()

  /** every call in `s`, those in other calls' arguments included */
  private def calls(s: Space): Vector[Call] = s match
    case c @ Call(_, _, ms) => c +: ms.flatMap(calls)
    case _ => SpatialAnalysis.childrenOf(s).flatMap(calls)

  /** the parameters of `f` that every call of it passes the caller's own parameter (main's: its free
   *  names), by name; none when nothing calls it */
  private def passedOn(f: Routine, main: Space, rs: Map[RoutinePtr, Routine]): Set[String] =
    val sites = calls(main).filter(_.r == f.name).map(c => (names(main), c)) ++
      rs.valuesIterator.filter(_.name != f.name).flatMap(g =>
        calls(g.body).filter(_.r == f.name).map(c => ((g.refs.map(_.s) ++ g.mentions.map(_.s)).toSet, c)))
    if sites.isEmpty then Set.empty
    else
      val refs = f.refs.indices.filter(i => sites.forall((ps, c) => c.refs.lift(i).exists {
        case Path.Deref(p) => ps(p.s)
        case _ => false
      }))
      val mentions = f.mentions.indices.filter(j => sites.forall((ps, c) => c.mentions.lift(j).exists {
        case Mention(m) => ps(m.s)
        case _ => false
      }))
      refs.map(f.refs(_).s).toSet ++ mentions.map(f.mentions(_).s)

  private def costly(x: Space): Boolean =
    collect(x)({ case _: Iteration | _: Fixpoint | _: Fold | _: Call => () })._1.nonEmpty

  /** the names a binder in `s` binds */
  private def binders(s: Space): Set[String] = (s match
    case Iteration(_, h, t, _) => Set(h.s, t.s)
    case Fold(_, _, a, h, t, _, _) => Set(a.s, h.s, t.s)
    case Fixpoint(_, v, _) => Set(v.s)
    case _ => Set.empty[String]) ++ SpatialAnalysis.childrenOf(s).flatMap(binders)

  private def names(x: Space): Set[String] =
    val (fr, fm) = WSpaces.free(Symbols.fromSpace(x))
    fr.map(_.s) ++ fm.map(_.s)

  /** a recursive group with its invariant terms hoisted, and the rewrite of the calls into it from
   *  outside; `None` when nothing is hoisted */
  private def hoist(members: Vector[Routine], passed: Set[String]): Option[(Vector[Routine], Space => Space)] =
    val group = members.map(_.name).toSet
    val recursive = members.exists(f => callees(f.body).exists(group))
    val nr = members.head.refs.length
    val nm = members.head.mentions.length
    if members.exists(r => r.refs.length != nr || r.mentions.length != nm) then return None
    val inner = for f <- members; c <- calls(f.body) if group(c.r) yield (f, c)
    if inner.exists((_, c) => c.refs.length != nr || c.mentions.length != nm) then return None
    val sr = (0 until nr).filter(i => inner.forall((f, c) => c.refs(i) == Path.Deref(f.refs(i))))
    val sm = (0 until nm).filter(j => inner.forall((f, c) => c.mentions(j) == Mention(f.mentions(j))))
    if sr.isEmpty && sm.isEmpty then return None
    def canonRef(i: Int) = PathRef(s"#st$i")
    def canonMention(j: Int) = SpaceMention(s"#sm$j")
    // the hoisted terms, over the canonical names of the static positions; equal ones share a parameter
    val terms = mutable.LinkedHashMap.empty[Space, SpaceMention]
    val rewritten = members.map { f =>
      val static = sr.map(f.refs(_).s).toSet ++ sm.map(f.mentions(_).s)
      if (binders(f.body) intersect static).nonEmpty then f       // a binder shadows a parameter: leave it
      else
        val canon = (e: Space) => Subst(e, paths = sr.map(i => f.refs(i) -> Path.Deref(canonRef(i))).toMap,
                                        mentions = sm.map(j => f.mentions(j) -> Mention(canonMention(j))).toMap)
        def worth(e: Space): Boolean = e match
          case Mention(_) | Literal(_) | Empty | Singleton(_) => false
          case Iteration(_, h, _, _) if TrieTable.isTable(h) => true
          case _ => recursive || (costly(e) && names(e).subsetOf(passed))
        def invariant(e: Space): Boolean = names(e).subsetOf(static) && !callSites(e).exists(group)
        f.copy(body = subs(f.body)(spre = {
          case e if worth(e) && invariant(e) => Mention(terms.getOrElseUpdate(canon(e), SpaceMention(s"#inv${f.name.s}#${terms.size}")))
        }))
    }
    if terms.isEmpty then return None
    val extra = terms.values.toVector
    val members2 = rewritten.map(f => f.copy(mentions = f.mentions ++ extra, body = subs(f.body)(spost = {
      case Call(g, rs, ms) if group(g) => Call(g, rs, ms ++ extra.map(Mention(_)))
    })))
    val external = (s: Space) => subs(s)(spost = {
      case Call(g, rs, ms) if group(g) && rs.length == nr && ms.length == nm =>
        // one argument per hoisted term, in order: two terms can be equal at a call (`f(a, a)`), and stay two
        Call(g, rs, ms ++ terms.keys.toVector.map(t => Subst(t, paths = sr.map(i => canonRef(i) -> rs(i)).toMap,
                                                              mentions = sm.map(j => canonMention(j) -> ms(j)).toMap)))
    })
    Some((members2, external))
