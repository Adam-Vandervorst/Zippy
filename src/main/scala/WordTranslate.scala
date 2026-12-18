package morkl

import scala.collection.mutable

/** ==TRANSLATING BETWEEN THE WORD LANGUAGES==
 *
 *  `Translate(code).program(p)` turns a program over source words `A` into one over target words `B`
 *  such that, for every input environment `e` in the code's domain,
 *
 *      WEval.run(translate.program(p), translate.env(e))  ==  WEval.run(p, e).map(code.encode)
 *
 *  using nothing but the target language's own constructors and routines: no metadata travels with a
 *  path, and no operation is added to either language.  Two kinds of constructor:
 *
 *  STRUCTURAL.  Everything that only concatenates, compares or prefix-tests whole words commutes with
 *  an injective, prefix-free, order-preserving homomorphism (WordCodes.scala) and is translated node for
 *  node: ∪ ∩ \ <| \| · Wrap Unwrap Singleton Literal Mention Call Fixpoint Range, and the grounded
 *  functions (conjugated with `encode`/`decode`).
 *
 *  FIRST-ITEM.  `Iteration`, `TailsUnion`, `TailsIntersection` and `Fold` look at ONE source item, which
 *  is a whole codeword of target items (an `Iteration` whose body reads neither its head nor its rest
 *  looks at none: it is translated to one over the target's first items, since a codeword is never
 *  empty).  How they are translated depends on the code's [[Peel]]:
 *
 *    - `Width(1)` (letter-to-letter: bits<->bytes<->symbols injections) — they translate to themselves.
 *    - `Width(n)` (bytes->bits with n = 8, interned bytes with n = 4) — n nested one-item operations,
 *      binding the n items separately and substituting their concatenation for the source `symbol`.
 *    - `LengthPrefixed` (a length byte, then the symbol) — `Iteration` and `TailsIntersection` as for an
 *      automaton, whose state is the number of bytes still to read (so its routines count down, and
 *      none recurses); `TailsUnion` drops a length byte `n` and `n` bytes, `⋃ₙ TUⁿ(x / n)`, which a
 *      chain from the longest length down builds with one target `TailsUnion` per length:
 *      `TU(… TU(TU(x / m) ∪ x / (m-1)) …) ∪ x / 0`, as PathMap's own `join_k_path_into(n)` would.
 *    - `Automaton` (Fibonacci bits, NUL-terminated bytes) — a family of DECODER ROUTINES, one per
 *      automaton state, that dispatch on the next target item with an ordinary one-item `Iteration`
 *      (guarded by `Restriction` to that item) and recurse until the codeword is accepted.  The source
 *      `Iteration`'s body becomes a routine of its own, called at every accept with the codeword
 *      accumulated so far bound to `symbol`.  Free variables are passed as parameters (closure
 *      conversion), so every generated routine is closed, as routines must be.
 *
 *  For example, `Head(x)` in Zippy_symbols becomes, under the Fibonacci code (binders abbreviated),
 *
 *      §iter0.q0(P"§acc0"; S"§s0") = (S"§s0" <| "0").iter(_, r, §iter0.q0(§acc0 x "0"; r))
 *                                 \/ (S"§s0" <| "1").iter(_, r, §iter0.q1(§acc0 x "1"; r))
 *      §iter0.q1(P"§acc0"; S"§s0") = (S"§s0" <| "0").iter(_, r, §iter0.q0(§acc0 x "0"; r))
 *                                 \/ (S"§s0" <| "1").iter(_, r, §iter0.body(§acc0 x "1"; r))
 *      §iter0.body(P"h"; S"§r0")   = Singleton(P"h")
 *
 *  called as `§iter0.q0("ε"; x)`.  The recursion consumes one bit per call and accepts within the
 *  longest codeword, so the symbol table's `maxBits` bounds its depth; with `unroll = true` the family
 *  is instead one routine per (state, depth) that can still accept within `maxBits` — the accumulator's
 *  length annotation is then exact, `known(depth)` — and contains no recursion at all.
 *
 *  `TailsUnion` and `TailsIntersection` use one shared, closed decoder family each.  `TailsIntersection`
 *  must keep a head group visible one level up even when that group's own intersection is empty, so
 *  each group is re-tagged `item·t0 ∪ item·t1·(its intersection)` and one target `TailsIntersection`
 *  then `Unwrap(t1)` intersects across the groups (`t0`, `t1` = [[Alphabet.tag]]).
 *
 *  `Fold` threads an accumulator through the groups IN ORDER, which no union of decoder branches can
 *  do; it is rewritten in the SOURCE language first, as a routine that takes the least head
 *  (`Range(Head(S), 1, 2)` — canonical order, preserved by the code), runs the body on that group,
 *  and recurses on the rest with the updated accumulator:
 *
 *      §fold(acc; S) = (S <| Range(Head(S), 1, 2)).iter(h, rest, body \/ §fold(update; S \| {h}))
 *
 *  and that routine is translated like any other.  docs/WORDS.md has the correctness argument.
 *
 *  `Range`, and `Fold` through it, need an order-preserving code; under any other ([[LengthPrefixCode]])
 *  translating them throws [[Translate.Unordered]]. */
final class Translate[A, B](val code: Code[A, B], val unroll: Boolean = false):
  import WSpace.*

  code.peel match
    case Peel.Automaton(_, _, None) if unroll =>
      throw IllegalArgumentException(s"${code.name}: unrolling needs a bound on the codeword length")
    case _ => ()

  private val T: Alphabet[B] = code.target

  def value(v: Set[A]): Set[B] = v.map(code.encode)
  def env(e: WEnv[A]): WEnv[B] = WEnv(e.paths.map((k, w) => ref(k) -> code.encode(w)), e.spaces.map((k, v) => k -> value(v)))
  def program(p: WProgram[A]): WProgram[B] = Run(p).result

  /** a ref with its length annotation converted to target items (dropped when not determined) */
  private def ref(pr: PathRef): PathRef =
    val k = code.hint(pr.lengthHint)
    if k >= 0 then PathRef(pr.s).known(k) else PathRef(pr.s)

  private val any = PathRef("_")
  private def unionOf(xs: Seq[WSpace[B]]): WSpace[B] = xs.reduceOption(Union(_, _)).getOrElse(Empty())

  /** one translation run: fresh names, memo tables and the routines generated so far */
  private final class Run(p: WProgram[A]):
    private val taken = mutable.Set.from(WSpaces.names(p).iterator.map(stem))
    private val counters = mutable.Map.empty[String, Int].withDefaultValue(0)
    private val emitted = mutable.LinkedHashMap.empty[RoutinePtr, WRoutine[B]]
    private val memo = mutable.HashMap.empty[WSpace[A], WSpace[B]]
    private val sites = mutable.HashMap.empty[(String, String, WSpace[A]), Site]
    private val folds = mutable.HashMap.empty[(String, String, String, WSpace[A], WPath[A]), FoldSite]
    private val lifted = new java.util.IdentityHashMap[AnyRef, AnyRef]()
    private var tu: Option[RoutinePtr] = None
    private var ti: Option[RoutinePtr] = None

    /** a generated name's stem is everything before its first '.', and stems never repeat — so the
     *  names a family derives from its stem (`§iter3.q1.d4`) cannot meet a name already in use, even
     *  when the source program is itself the output of an earlier translation */
    private def stem(n: String): String = n.takeWhile(_ != '.')
    private def fresh(base: String): String =
      var n = s"$base${counters(base)}"
      while taken(n) do
        counters(base) += 1
        n = s"$base${counters(base)}"
      counters(base) += 1
      taken += n
      n

    private def emit(r: WRoutine[B]): Unit = emitted(r.name) = r

    val result: WProgram[B] =
      // keyed as the source table is: a `Call` resolves by the table KEY, which need not be the routine's
      // own `name` (the spatial pipeline files a specialised `walk` under `walk$spec`)
      val routines = p.routines.iterator.map((k, r) => k -> WRoutine(r.name, r.refs.map(ref), r.mentions, space(r.body))).toVector
      val main = space(p.main)
      WProgram(main, (routines.iterator ++ emitted.iterator).toMap)

    /** the same grounded function is lifted to the same closure, so equal source terms stay equal */
    private def lift[F <: AnyRef](f: AnyRef)(g: => F): F =
      val hit = lifted.get(f)
      if hit != null then hit.asInstanceOf[F] else { val n = g; lifted.put(f, n); n }

    private def path(q: WPath[A]): WPath[B] = q match
      case WPath.Deref(pr) => WPath.Deref(ref(pr))
      case WPath.Constant(w) => WPath.Constant(code.encode(w))
      case WPath.Concat(l, r) => WPath.Concat(path(l), path(r))
      case WPath.GroundedPP(x, f) => WPath.GroundedPP(path(x), lift(f)((w: B) => code.encode(f(code.decode(w)))))
      case WPath.GroundedSP(x, f) => WPath.GroundedSP(space(x), lift(f)((v: Set[B]) => code.encode(f(v.map(code.decode)))))

    private def space(s: WSpace[A]): WSpace[B] = s match
      case Empty() => Empty()
      case Call(r, rs, xs) => Call(r, rs.map(path), xs.map(space))
      case Mention(m) => Mention(m)
      case Singleton(q) => Singleton(path(q))
      case Literal(v) => Literal(value(v))
      case Union(x, y) => Union(space(x), space(y))
      case Intersection(x, y) => Intersection(space(x), space(y))
      case Subtraction(x, y) => Subtraction(space(x), space(y))
      case Restriction(x, y) => Restriction(space(x), space(y))
      case Raffination(x, y) => Raffination(space(x), space(y))
      case Composition(x, y) => Composition(space(x), space(y))
      case Wrap(x, q) => Wrap(space(x), path(q))
      case Unwrap(x, q) => Unwrap(space(x), path(q))
      case Fixpoint(init, r, body) => Fixpoint(space(init), r, space(body))
      case Range(x, lo, hi) =>
        if !code.orderPreserving then throw Translate.Unordered(code.name)
        Range(space(x), lo, hi)
      case GroundedPS(q, f) => GroundedPS(path(q), lift(f)((w: B) => f(code.decode(w)).map(code.encode)))
      case GroundedSS(x, f) => GroundedSS(space(x), lift(f)((v: Set[B]) => f(v.map(code.decode)).map(code.encode)))
      // the first-item constructors draw fresh names, so they are memoized: equal source terms must get
      // EQUAL (not merely equivalent) translations, because `eval`'s self-call short-cut compares
      // argument terms
      case tu @ TailsUnion(x) => memoized(tu)(tailsUnion(space(x)))
      case ti @ TailsIntersection(x) => memoized(ti)(tailsIntersection(space(x)))
      case it @ Iteration(_, _, _, _) => memoized(it)(iteration(it))
      case fd @ Fold(_, _, _, _, _, _, _) => memoized(fd)(fold(fd))

    private def memoized(s: WSpace[A])(t: => WSpace[B]): WSpace[B] = memo.get(s) match
      case Some(hit) => hit
      case None => val r = t; memo(s) = r; r

    // ---- Iteration ------------------------------------------------------------------------------

    private def iteration(it: Iteration[A]): WSpace[B] =
      val Iteration(src, h, rest, body) = it
      // A BODY THAT READS NEITHER BINDER reads no item: the loop is the body if the source has a group,
      // and ∅ otherwise (a test, Plan.test).  Every code maps a symbol to a non-empty codeword and ε to
      // ε, so the source has a group iff its translation has one, and the loop is one over the target's
      // first items, with no codeword decoded (and no order needed: a guard is such a loop)
      val (fr, fm) = WSpaces.free(body)
      if !fr.exists(_.s == h.s) && !fm.exists(_.s == rest.s) then
        return Iteration(space(src), any, SpaceMention("_"), space(body))
      code.peel match
        case Peel.Width(n) => widthIteration(n, space(src), h, rest, space(body))
        case a @ Peel.Automaton(_, _, _) => site(a, h, rest, body).call(space(src))
        case Peel.LengthPrefixed(_, a) => site(a, h, rest, body).call(space(src))

    /** n nested one-item iterations; the source `symbol` is the concatenation of the n bound items */
    private def widthIteration(n: Int, src: WSpace[B], h: PathRef, rest: SpaceMention, body: WSpace[B]): WSpace[B] =
      if n == 1 then Iteration(src, ref(h), rest, body)
      else
        val useH = h.s != "_"
        val bs = Vector.fill(n)(if useH then PathRef(fresh("§b")).known(1) else any)
        val rs = Vector.fill(n - 1)(SpaceMention(fresh("§r"))) :+ rest
        val inner =
          if useH then WSpaces.substRef(body, h, bs.map(b => WPath.Deref[B](b): WPath[B]).reduce(WPath.Concat(_, _)))
          else body
        (0 until n).foldRight(inner)((i, k) => Iteration(if i == 0 then src else Mention(rs(i - 1)), bs(i), rs(i), k))

    /** a source iteration site under an automaton code: its decoder family, and what to pass it */
    private final case class Site(entry: RoutinePtr, useH: Boolean, fr: Vector[PathRef], fm: Vector[SpaceMention]):
      def call(src: WSpace[B]): WSpace[B] =
        Call(entry, (if useH then Vector(WPath.Constant(T.empty)) else Vector()) ++ fr.map(WPath.Deref(_)), src +: fm.map(Mention(_)))

    private def site(a: Peel.Automaton[B], h: PathRef, rest: SpaceMention, body: WSpace[A]): Site =
      sites.getOrElse((h.s, rest.s, body), {
        val useH = h.s != "_"
        val (fr0, fm0) = WSpaces.free(body)
        val fr = fr0.filterNot(r => useH && r.s == h.s).toVector.sortBy(_.s).map(ref)
        val fm = fm0.filterNot(m => rest.s != "_" && m.s == rest.s).toVector.sortBy(_.s)
        val tb = space(body)
        val stem = fresh("§iter")
        val sP = SpaceMention(fresh("§s"))
        val accName = fresh("§acc")
        def acc(d: Int) = if unroll then PathRef(accName).known(d) else PathRef(accName)
        def frArgs = fr.map(WPath.Deref[B](_))
        def fmArgs = fm.map(Mention[B](_))
        // the body becomes a routine of its own unless it can be spliced into the one accepting routine
        val bodyR = Option.when(useH || unroll) {
          val name = RoutinePtr(s"$stem.body")
          val restP = if rest.s == "_" then SpaceMention(fresh("§r")) else rest
          emit(WRoutine(name, (if useH then Vector(ref(h)) else Vector()) ++ fr, restP +: fm, tb))
          name
        }
        val entry = family(stem, a, d => (if useH then Vector(acc(d)) else Vector()) ++ fr, sP +: fm) { (q, d, next) =>
          unionOf(a.edges(q).flatMap { edge =>
            val r = SpaceMention(fresh("§r"))
            val (sub, b, item) = guarded(edge.guard, Mention(sP), bindItem = useH)
            val accArg = if useH then Vector(WPath.Concat(WPath.Deref(acc(d)), item)) else Vector()
            edge.next match
              case Next.Go(q2) => next(q2).map(rp => Iteration(sub, b, r, Call(rp, accArg ++ frArgs, Mention(r) +: fmArgs)))
              case Next.Accept => bodyR match
                case Some(rp) => Some(Iteration(sub, b, r, Call(rp, accArg ++ frArgs, Mention(r) +: fmArgs)))
                case None => Some(Iteration(sub, b, rest, tb))
          })
        }
        val s = Site(entry, useH, fr, fm)
        sites((h.s, rest.s, body)) = s
        s
      })

    /** the routines of one decoder family; returns its entry.  One routine per automaton state — or,
     *  when unrolling, per (state, depth) that can still accept within the longest codeword, which makes
     *  the family non-recursive with call depth below that length.  `body(q, d, next)` builds the routine
     *  for state `q` at depth `d`; `next(q2)` names the routine one item deeper, or is `None` when no
     *  codeword is long enough to get through `q2` (that branch has nothing to decode and is dropped). */
    private def family(stem: String, a: Peel.Automaton[B], refs: Int => Vector[PathRef], ms: Vector[SpaceMention])
                      (body: (Int, Int, Int => Option[RoutinePtr]) => WSpace[B]): RoutinePtr =
      val bound = if unroll then a.depthBound else None
      val need = itemsToAccept(a)
      def name(q: Int, d: Int) = RoutinePtr(if unroll then s"$stem.q$q.d$d" else s"$stem.q$q")
      val seen = mutable.Set((a.start, 0))
      val todo = mutable.Queue((a.start, 0))
      while todo.nonEmpty do
        val (q, d) = todo.dequeue()
        def next(q2: Int): Option[RoutinePtr] =
          val d2 = if unroll then d + 1 else 0
          if bound.exists(d2 + need(q2) > _) then None
          else
            if seen.add((q2, d2)) then todo.enqueue((q2, d2))
            Some(name(q2, d2))
        emit(WRoutine(name(q, d), refs(d), ms, body(q, d, next)))
      name(a.start, 0)

    /** the fewest items a codeword still needs from each state (`Int.MaxValue / 2` = can never accept) */
    private def itemsToAccept(a: Peel.Automaton[B]): Vector[Int] =
      val never = Int.MaxValue / 2
      var need = Vector.fill(a.edges.length)(never)
      for _ <- a.edges.indices do
        need = Vector.tabulate(a.edges.length)(q => a.edges(q).iterator.map(_.next match
          case Next.Accept => 1
          case Next.Go(q2) => (need(q2) + 1) min never).minOption.getOrElse(never))
      need

    /** the part of `s` an edge admits, the binder for its item, and that item as a path.  `Is(c)` needs
     *  no binder — the item is the constant `c`; `Not(cs)` binds it when the caller needs it. */
    private def guarded(g: Guard[B], s: WSpace[B], bindItem: Boolean): (WSpace[B], PathRef, WPath[B]) = g match
      case Guard.Is(c) => (Restriction(s, Singleton(WPath.Constant(c))), any, WPath.Constant(c))
      case Guard.Not(cs) =>
        val b = if bindItem then PathRef(fresh("§b")).known(1) else any
        (if cs.isEmpty then s else Raffination(s, Literal(cs.toSet)), b, WPath.Deref(b))

    // ---- TailsUnion / TailsIntersection --------------------------------------------------------

    private def tailsUnion(x: WSpace[B]): WSpace[B] = code.peel match
      case Peel.Width(n) => (1 to n).foldLeft(x)((s, _) => TailsUnion(s))
      case Peel.LengthPrefixed(_, a) =>
        // one routine, so that its argument is evaluated once and read once per length
        val entry = tu.getOrElse {
          val sP = SpaceMention(fresh("§s"))
          val name = RoutinePtr(fresh("§tails∪"))
          // the length bytes, by length: `Is(c) -> Go(n)` reads n more bytes, `Is(c) -> Accept` none
          val lengths = a.edges(a.start).collect {
            case Edge(Guard.Is(c), Next.Go(n)) => n -> c
            case Edge(Guard.Is(c), Next.Accept) => 0 -> c
          }.toMap
          val chain = (lengths.keys.max to 0 by -1).foldLeft(Empty(): WSpace[B]) { (longer, n) =>
            val dropped = if longer == Empty() then Empty() else TailsUnion(longer)
            lengths.get(n).map(c => Unwrap(Mention(sP), WPath.Constant(c))) match
              case Some(here) => if dropped == Empty() then here else Union(dropped, here)
              case None => dropped
          }
          emit(WRoutine(name, Vector(), Vector(sP), chain))
          tu = Some(name); name
        }
        Call(entry, Vector(), Vector(x))
      case a @ Peel.Automaton(_, _, _) =>
        val entry = tu.getOrElse {
          val sP = SpaceMention(fresh("§s"))
          val e = family(fresh("§tails∪"), a, _ => Vector(), Vector(sP)) { (q, _, next) =>
            unionOf(a.edges(q).flatMap { edge =>
              val r = SpaceMention(fresh("§r"))
              val (sub, _, _) = guarded(edge.guard, Mention(sP), bindItem = false)
              edge.next match
                case Next.Go(q2) => next(q2).map(rp => Iteration(sub, any, r, Call(rp, Vector(), Vector(Mention(r)))))
                case Next.Accept => Some(Iteration(sub, any, r, Mention(r)))
            })
          }
          tu = Some(e); e
        }
        Call(entry, Vector(), Vector(x))

    /** one head group, tagged: `item·t0 ∪ item·t1·k` — present under `item` even when `k` is empty */
    private def tagged(item: WPath[B], k: WSpace[B]): WSpace[B] =
      Wrap(Union(Singleton(WPath.Constant(T.tag(0))), Wrap(k, WPath.Constant(T.tag(1)))), item)
    /** ⋂ over the tagged groups of `y`: `{t0} ∪ t1·⋂k`, then `Unwrap(t1)` */
    private def intersectTagged(y: WSpace[B]): WSpace[B] = Unwrap(TailsIntersection(y), WPath.Constant(T.tag(1)))

    private def tailsIntersection(x: WSpace[B]): WSpace[B] = code.peel match
      case Peel.Width(n) => widthTailsIntersection(x, n)
      case Peel.LengthPrefixed(_, a) => automatonTailsIntersection(x, a)
      case a @ Peel.Automaton(_, _, _) => automatonTailsIntersection(x, a)

    private def automatonTailsIntersection(x: WSpace[B], a: Peel.Automaton[B]): WSpace[B] =
      val entry = ti.getOrElse {
        val sP = SpaceMention(fresh("§s"))
        val e = family(fresh("§tails∩"), a, _ => Vector(), Vector(sP)) { (q, _, next) =>
          val ys = a.edges(q).flatMap { edge =>
            val r = SpaceMention(fresh("§r"))
            val (sub, b, item) = guarded(edge.guard, Mention(sP), bindItem = true)
            val k: Option[WSpace[B]] = edge.next match
              case Next.Go(q2) => next(q2).map(rp => Call(rp, Vector(), Vector(Mention(r))))
              case Next.Accept => Some(Mention(r))
            k.map(k => Iteration(sub, b, r, tagged(item, k)))
          }
          if ys.isEmpty then Empty() else intersectTagged(ys.reduce(Union(_, _)))
        }
        ti = Some(e); e
      }
      Call(entry, Vector(), Vector(x))

    /** ⋂ over n-item heads = ⋂ over the first item of (⋂ over the remaining n-1 items) */
    private def widthTailsIntersection(x: WSpace[B], n: Int): WSpace[B] =
      if n == 1 then TailsIntersection(x)
      else
        val b = PathRef(fresh("§b")).known(1)
        val r = SpaceMention(fresh("§r"))
        intersectTagged(Iteration(x, b, r, tagged(WPath.Deref(b), widthTailsIntersection(Mention(r), n - 1))))

    // ---- Fold ----------------------------------------------------------------------------------

    private final case class FoldSite(entry: RoutinePtr, fr: Vector[PathRef], fm: Vector[SpaceMention])

    private def fold(fd: Fold[A]): WSpace[B] =
      val Fold(src, initial, acc, h, rest, body, update) = fd
      code.peel match
        case Peel.Width(1) => Fold(space(src), path(initial), ref(acc), ref(h), rest, space(body), path(update))
        case _ =>
          val f = foldSite(acc, h, rest, body, update)
          Call(f.entry, path(initial) +: f.fr.map(r => WPath.Deref(ref(r))), space(src) +: f.fm.map(Mention(_)))

    /** the source-language routine `§fold(acc, fr…; S, fm…)` documented on [[Translate]], translated */
    private def foldSite(acc: PathRef, h: PathRef, rest: SpaceMention, body: WSpace[A], update: WPath[A]): FoldSite =
      val key = (acc.s, h.s, rest.s, body, update)
      folds.getOrElse(key, {
        val bound = Set(acc.s, h.s) - "_"
        val (fr0, fm0) = WSpaces.free(body :: Nil, update :: Nil)
        val fr = fr0.filterNot(r => bound(r.s)).toVector.sortBy(_.s)
        val fm = fm0.filterNot(m => rest.s != "_" && m.s == rest.s).toVector.sortBy(_.s)
        val name = RoutinePtr(fresh("§fold"))
        val accP = if acc.s == "_" then PathRef(fresh("§acc")) else acc
        val hB = if h.s == "_" then PathRef(fresh("§h")).known(1) else h
        val sP = SpaceMention(fresh("§s"))
        val S = Mention[A](sP)
        val step = Iteration(Restriction(S, Range(WSpaces.Head(S), 1, 2)), hB, rest,
          Union(body, Call(name, update +: fr.map(WPath.Deref[A](_)), Raffination(S, Singleton(WPath.Deref(hB))) +: fm.map(Mention[A](_)))))
        val f = FoldSite(name, fr, fm)
        folds(key) = f                                 // before translating `step`, which calls `name`
        emit(WRoutine(name, ref(accP) +: fr.map(ref), sP +: fm, space(step)))
        f
      })


object Translate:
  /** `Range` or `Fold` under a code that is not order-preserving */
  final class Unordered(code: String) extends UnsupportedOperationException(s"$code is not order-preserving: Range and Fold have no translation")

  /** Zippy_symbols -> Zippy_bits by interned Fibonacci codewords */
  def symbolsToBits(table: SymbolTable, unroll: Boolean = false): Translate[PathValue, Bits] = Translate(FibonacciCode(table), unroll)
  /** Zippy_symbols -> Zippy_bytes by NUL-terminated text; unrolling needs the table's longest symbol */
  def symbolsToBytes(table: Option[SymbolTable] = None, unroll: Boolean = false): Translate[PathValue, Bytes] =
    Translate(table.fold(CStringCode.unbounded)(CStringCode.bounded), unroll)
  /** Zippy_symbols -> Zippy_bytes by length-prefixed spellings of at most `maxBytes` bytes */
  def symbolsToLengthPrefixed(maxBytes: Int = 255, spelling: LengthPrefixCode.Spelling = LengthPrefixCode.Spelling.Text): Translate[PathValue, Bytes] =
    Translate(LengthPrefixCode(maxBytes, spelling))
  /** Zippy_symbols -> Zippy_bytes by fixed-width interned ids */
  def symbolsToInternedBytes(table: SymbolTable, width: Int = 4): Translate[PathValue, Bytes] = Translate(InternedBytesCode(table, width))
  val bitsToBytes: Translate[Bits, Bytes] = Translate(BitsAsBytes)
  val bytesToBits: Translate[Bytes, Bits] = Translate(BytesAsBits)
  def bitsToSymbols(zero: String = "0", one: String = "1"): Translate[Bits, PathValue] = Translate(BitsAsSymbols(zero, one))
  def bytesToSymbols(): Translate[Bytes, PathValue] = Translate(BytesAsSymbols())
