package morkl

import scala.collection.mutable

/** ==ZIPPY OVER A FIXED ALPHABET: Zippy_bits AND Zippy_bytes==
 *
 *  Zippy proper (`Space`, MORKL.scala) is Zippy over SYMBOLS: a path item is an arbitrary string and
 *  the trie under a node can branch any number of ways.  The languages here are the same algebra over
 *  a FIXED alphabet — two items for Zippy_bits, 256 for Zippy_bytes — and they are not new languages
 *  so much as new instances: [[WSpace]] has exactly the constructors of [[Space]], one for one, with the
 *  word type `W` as its only parameter.  What changes is what each constructor can promise.  `Iteration`
 *  binds `symbol` to ONE ITEM of the alphabet, so in Zippy_bits `Head(x)` is one of `{}`, `{0}`, `{1}`,
 *  `{0, 1}` and in Zippy_bytes it has at most 256 paths — a 256-bit mask — where `Space`'s head set is
 *  bounded only by the size of the space.
 *
 *  A language instance is an [[Alphabet]]: the free monoid of words with its canonical order.
 *  Three instances exist:
 *
 *    - [[Bits]]    Zippy_bits.   A word is ONE big integer (sentinel-encoded, see [[Bits]]), so the
 *                  reference backend — a `Set[Bits]` — is a set of big ints.
 *    - [[Bytes]]   Zippy_bytes.  A word is a byte array; the reference backend is a set of byte arrays.
 *    - [[Symbols]] Zippy_symbols, i.e. `Space` itself, embedded as `WSpace[PathValue]` so that
 *                  [[WEval]] can be checked against `eval` and so that one translator
 *                  (WordTranslate.scala) serves every pair of languages.
 *
 *  [[WEval]] is the reference evaluator for every instance: a transcription of `eval` in which the only
 *  alphabet-specific operations are the [[Alphabet]] methods.  The translations between the languages
 *  are in WordCodes.scala and WordTranslate.scala; docs/WORDS.md is the design note. */
trait Alphabet[W]:
  def name: String
  /** how many distinct one-item words there are: the most groups one `Iteration` can visit */
  def arity: Option[Int]
  def empty: W
  def length(w: W): Int
  def concat(a: W, b: W): W
  /** the first item, as a one-item word.  Undefined on the empty word. */
  def head(w: W): W
  def tail(w: W): W
  def startsWith(w: W, p: W): Boolean
  def drop(w: W, n: Int): W
  /** THE canonical order: item order, and a proper prefix before its extensions — the order `Range`
   *  slices by and `Fold` visits groups in.  For symbols it is [[pathValueOrdering]]. */
  def compare(a: W, b: W): Int
  def show(w: W): String
  /** two distinct one-item words (`i` ∈ {0, 1}), for translations that tag paths inside a space */
  def tag(i: Int): W

  final def isEmpty(w: W): Boolean = length(w) == 0
  /** the items of `w`, each as a one-item word (an instance overrides this when `tail` copies, so that
   *  it is linear in the word) */
  def items(w: W): Iterator[W] =
    Iterator.unfold(w)(x => if isEmpty(x) then None else Some((head(x), tail(x))))
  /** the words concatenated (an instance overrides this when `concat` copies, so that it is linear) */
  def fromItems(ws: IterableOnce[W]): W = ws.iterator.foldLeft(empty)(concat)
  final val ordering: Ordering[W] = (a, b) => compare(a, b)


/** A bit path as ONE big integer: the bits `b1 … bn` are stored as the binary numeral `1 b1 … bn`.
 *  The leading 1 is a sentinel that keeps leading zeros apart (`0` and `00` are different paths), so ε
 *  is 1, `0` is 2, `1` is 3, `00` is 4 — the heap numbering of the infinite binary trie.  At run time
 *  a Zippy_bits space is literally a set of big ints.
 *
 *  Note that the NUMERIC order of the codes is shortlex, not the canonical order; [[Bits.alphabet]]'s
 *  `compare` aligns the two codes at the shorter length instead. */
opaque type Bits = BigInt

object Bits:
  val empty: Bits = BigInt(1)
  val zero: Bits = BigInt(2)
  val one: Bits = BigInt(3)
  def bit(b: Boolean): Bits = if b then one else zero
  def apply(bs: Boolean*): Bits = fromSeq(bs)
  def fromSeq(bs: IterableOnce[Boolean]): Bits = bs.iterator.foldLeft(empty)((n, b) => (n << 1) | (if b then 1 else 0))
  /** `"0110"`; `""` and `"ε"` are the empty word */
  def parse(s: String): Bits =
    if s == "ε" then empty
    else fromSeq(s.iterator.map {
      case '0' => false
      case '1' => true
      case c => throw IllegalArgumentException(s"not a bit: '$c' in \"$s\"")
    })
  def fromCode(n: BigInt): Bits =
    require(n >= 1, s"a bit-path code carries its sentinel, so it is >= 1 (got $n)")
    n

  extension (b: Bits)
    def code: BigInt = b
    def length: Int = b.bitLength - 1
    def bit(i: Int): Boolean = b.testBit(b.bitLength - 2 - i)
    def toSeq: Vector[Boolean] = Vector.tabulate(b.bitLength - 1)(i => b.testBit(b.bitLength - 2 - i))

  private def mask(n: Int): BigInt = (BigInt(1) << n) - 1

  given alphabet: Alphabet[Bits] with
    def name = "bits"
    def arity = Some(2)
    def empty = Bits.empty
    def length(w: Bits) = w.bitLength - 1
    def concat(a: Bits, b: Bits) =
      val lb = b.bitLength - 1
      (a << lb) | (b ^ (BigInt(1) << lb))        // clear b's sentinel, append its bits
    def head(w: Bits) = w >> (w.bitLength - 2)
    def tail(w: Bits) =
      val n = w.bitLength - 2                    // length of the tail
      (w & mask(n)) | (BigInt(1) << n)
    def startsWith(w: Bits, p: Bits) =
      val d = w.bitLength - p.bitLength
      d >= 0 && (w >> d) == p
    def drop(w: Bits, n: Int) =
      val m = w.bitLength - 1 - n
      (w & mask(m)) | (BigInt(1) << m)
    def compare(a: Bits, b: Bits) =
      val la = a.bitLength; val lb = b.bitLength
      val m = la min lb                          // both prefixes keep the sentinel at the same place
      val c = (a >> (la - m)).compare(b >> (lb - m))
      if c != 0 then c else Integer.compare(la, lb)
    def show(w: Bits) = if w == Bits.empty then "ε" else w.toSeq.map(if _ then '1' else '0').mkString
    def tag(i: Int) = Bits.bit(i != 0)


/** A byte path.  Immutable by construction (the array never escapes), compared by content and in
 *  UNSIGNED lexicographic order — the order of a radix-256 trie, and of PathMap's paths. */
final class Bytes private (private val a: Array[Byte]):
  def length: Int = a.length
  /** the `i`-th byte, unsigned */
  def apply(i: Int): Int = a(i) & 0xff
  def toArray: Array[Byte] = a.clone()
  def toVector: Vector[Int] = Vector.tabulate(a.length)(apply)
  override def equals(o: Any): Boolean = o match
    case b: Bytes => java.util.Arrays.equals(a, b.a)
    case _ => false
  override def hashCode: Int = java.util.Arrays.hashCode(a)
  override def toString: String = Bytes.alphabet.show(this)

object Bytes:
  val empty: Bytes = new Bytes(Array.emptyByteArray)
  def apply(xs: Int*): Bytes = fromInts(xs)
  def fromInts(xs: IterableOnce[Int]): Bytes =
    new Bytes(xs.iterator.map { x =>
      require(0 <= x && x <= 255, s"not a byte: $x"); x.toByte
    }.toArray)
  def fromArray(arr: Array[Byte]): Bytes = new Bytes(arr.clone())
  /** `"61.62.00"` (two hex digits per byte); `""` and `"ε"` are the empty word */
  def parse(s: String): Bytes =
    if s.isEmpty || s == "ε" then empty else fromInts(s.split('.').iterator.map(Integer.parseInt(_, 16)))

  given alphabet: Alphabet[Bytes] with
    def name = "bytes"
    def arity = Some(256)
    def empty = Bytes.empty
    def length(w: Bytes) = w.a.length
    def concat(x: Bytes, y: Bytes) =
      if x.a.length == 0 then y else if y.a.length == 0 then x else new Bytes(Array.concat(x.a, y.a))
    override def items(w: Bytes) = w.a.iterator.map(b => new Bytes(Array(b)))
    override def fromItems(ws: IterableOnce[Bytes]) =
      val out = Array.newBuilder[Byte]
      ws.iterator.foreach(w => out.addAll(w.a))
      new Bytes(out.result())
    def head(w: Bytes) = new Bytes(java.util.Arrays.copyOfRange(w.a, 0, 1))
    def tail(w: Bytes) = new Bytes(java.util.Arrays.copyOfRange(w.a, 1, w.a.length))
    def startsWith(w: Bytes, p: Bytes) =
      p.a.length <= w.a.length && java.util.Arrays.equals(w.a, 0, p.a.length, p.a, 0, p.a.length)
    def drop(w: Bytes, n: Int) = new Bytes(java.util.Arrays.copyOfRange(w.a, n, w.a.length))
    def compare(x: Bytes, y: Bytes) = java.util.Arrays.compareUnsigned(x.a, y.a)
    def show(w: Bytes) = if w.a.isEmpty then "ε" else w.toVector.map(b => f"$b%02x").mkString(".")
    def tag(i: Int) = Bytes(i)


/** Zippy_symbols as an [[Alphabet]] instance, and the isomorphism between `Space` and
 *  `WSpace[PathValue]`.  A grounded function is carried across by wrapping it, so the round trip is the
 *  identity on everything but grounded closures. */
object Symbols:
  given alphabet: Alphabet[PathValue] with
    def name = "symbols"
    def arity = None
    val empty = PathValue(Nil)
    def length(w: PathValue) = w.items.length
    def concat(a: PathValue, b: PathValue) = PathValue(a.items ++ b.items)
    override def items(w: PathValue) = w.items.iterator.map(i => PathValue(i :: Nil))
    override def fromItems(ws: IterableOnce[PathValue]) = PathValue(ws.iterator.flatMap(_.items).toList)
    def head(w: PathValue) = PathValue(w.items.head :: Nil)
    def tail(w: PathValue) = PathValue(w.items.tail)
    def startsWith(w: PathValue, p: PathValue) = w.items.startsWith(p.items)
    def drop(w: PathValue, n: Int) = PathValue(w.items.drop(n))
    /** [[pathValueOrdering]]'s order, without its effort hook: counted regions measure `eval`, not this */
    def compare(a: PathValue, b: PathValue): Int =
      var x = a.items; var y = b.items
      while x.nonEmpty && y.nonEmpty do
        val c = x.head.compareTo(y.head)
        if c != 0 then return c
        x = x.tail; y = y.tail
      Integer.compare(a.items.length, b.items.length)
    def show(w: PathValue) = w.show
    def tag(i: Int) = PathValue(i.toString :: Nil)

  def fromPath(p: Path): WPath[PathValue] = p match
    case Path.Deref(pr) => WPath.Deref(pr)
    case Path.Constant(pv) => WPath.Constant(pv)
    case Path.Concat(l, r) => WPath.Concat(fromPath(l), fromPath(r))
    case Path.GroundedPP(q, f) => WPath.GroundedPP(fromPath(q), f)
    case Path.GroundedSP(s, f) => WPath.GroundedSP(fromSpace(s), ps => f(SpaceValue(ps)))

  def fromSpace(s: Space): WSpace[PathValue] =
    import WSpace.*
    s match
      case Space.Empty => Empty()
      case Space.Call(r, refs, ms) => Call(r, refs.map(fromPath), ms.map(fromSpace))
      case Space.Mention(m) => Mention(m)
      case Space.Singleton(p) => Singleton(fromPath(p))
      case Space.Literal(SpaceValue(ps)) => Literal(ps)
      case Space.Union(x, y) => Union(fromSpace(x), fromSpace(y))
      case Space.Intersection(x, y) => Intersection(fromSpace(x), fromSpace(y))
      case Space.Subtraction(x, y) => Subtraction(fromSpace(x), fromSpace(y))
      case Space.Restriction(x, y) => Restriction(fromSpace(x), fromSpace(y))
      case Space.Raffination(x, y) => Raffination(fromSpace(x), fromSpace(y))
      case Space.Composition(x, y) => Composition(fromSpace(x), fromSpace(y))
      case Space.Iteration(src, h, rest, body) => Iteration(fromSpace(src), h, rest, fromSpace(body))
      case Space.Fixpoint(init, rec, body) => Fixpoint(fromSpace(init), rec, fromSpace(body))
      case Space.Fold(src, initial, acc, h, rest, body, update) =>
        Fold(fromSpace(src), fromPath(initial), acc, h, rest, fromSpace(body), fromPath(update))
      case Space.Wrap(x, p) => Wrap(fromSpace(x), fromPath(p))
      case Space.Unwrap(x, p) => Unwrap(fromSpace(x), fromPath(p))
      case Space.TailsUnion(x) => TailsUnion(fromSpace(x))
      case Space.TailsIntersection(x) => TailsIntersection(fromSpace(x))
      case Space.GroundedPS(p, f) => GroundedPS(fromPath(p), w => f(w).paths)
      case Space.GroundedSS(x, f) => GroundedSS(fromSpace(x), ps => f(SpaceValue(ps)).paths)
      case Space.Range(x, lo, hi) => Range(fromSpace(x), lo, hi)

  def toPath(p: WPath[PathValue]): Path = p match
    case WPath.Deref(pr) => Path.Deref(pr)
    case WPath.Constant(pv) => Path.Constant(pv)
    case WPath.Concat(l, r) => Path.Concat(toPath(l), toPath(r))
    case WPath.GroundedPP(q, f) => Path.GroundedPP(toPath(q), f)
    case WPath.GroundedSP(s, f) => Path.GroundedSP(toSpace(s), sv => f(sv.paths))

  def toSpace(s: WSpace[PathValue]): Space =
    import WSpace.*
    s match
      case Empty() => Space.Empty
      case Call(r, refs, ms) => Space.Call(r, refs.map(toPath), ms.map(toSpace))
      case Mention(m) => Space.Mention(m)
      case Singleton(p) => Space.Singleton(toPath(p))
      case Literal(ps) => Space.Literal(SpaceValue(ps))
      case Union(x, y) => Space.Union(toSpace(x), toSpace(y))
      case Intersection(x, y) => Space.Intersection(toSpace(x), toSpace(y))
      case Subtraction(x, y) => Space.Subtraction(toSpace(x), toSpace(y))
      case Restriction(x, y) => Space.Restriction(toSpace(x), toSpace(y))
      case Raffination(x, y) => Space.Raffination(toSpace(x), toSpace(y))
      case Composition(x, y) => Space.Composition(toSpace(x), toSpace(y))
      case Iteration(src, h, rest, body) => Space.Iteration(toSpace(src), h, rest, toSpace(body))
      case Fixpoint(init, rec, body) => Space.Fixpoint(toSpace(init), rec, toSpace(body))
      case Fold(src, initial, acc, h, rest, body, update) =>
        Space.Fold(toSpace(src), toPath(initial), acc, h, rest, toSpace(body), toPath(update))
      case Wrap(x, p) => Space.Wrap(toSpace(x), toPath(p))
      case Unwrap(x, p) => Space.Unwrap(toSpace(x), toPath(p))
      case TailsUnion(x) => Space.TailsUnion(toSpace(x))
      case TailsIntersection(x) => Space.TailsIntersection(toSpace(x))
      case GroundedPS(p, f) => Space.GroundedPS(toPath(p), pv => SpaceValue(f(pv)))
      case GroundedSS(x, f) => Space.GroundedSS(toSpace(x), sv => SpaceValue(f(sv.paths)))
      case Range(x, lo, hi) => Space.Range(toSpace(x), lo, hi)

  def fromRoutine(r: Routine): WRoutine[PathValue] = WRoutine(r.name, r.refs, r.mentions, fromSpace(r.body))
  def toRoutine(r: WRoutine[PathValue]): Routine = Routine(r.name, r.refs, r.mentions, toSpace(r.body))
  def program(main: Space, routines: Iterable[Routine] = Nil): WProgram[PathValue] =
    WProgram(fromSpace(main), routines.iterator.map(r => r.name -> fromRoutine(r)).toMap)
  def env(paths: Map[PathRef, PathValue], spaces: Map[SpaceMention, SpaceValue]): WEnv[PathValue] =
    WEnv(paths, spaces.map((k, v) => k -> v.paths))


/** A path expression over words `W` — [[Path]] with `PathValue` replaced by `W`. */
enum WPath[W]:
  case Deref(pr: PathRef)
  case Constant(w: W)
  case Concat(l: WPath[W], r: WPath[W])
  case GroundedPP(p: WPath[W], f: W => W)
  case GroundedSP(s: WSpace[W], f: Set[W] => W)

/** A space expression over words `W` — [[Space]], constructor for constructor.  `Iteration` and `Fold`
 *  bind `symbol` to a ONE-ITEM word of the alphabet: a bit in Zippy_bits, a byte in Zippy_bytes. */
enum WSpace[W]:
  case Empty()
  case Call(r: RoutinePtr, refs: Vector[WPath[W]], mentions: Vector[WSpace[W]])
  case Mention(variable: SpaceMention)
  case Singleton(p: WPath[W])
  case Literal(v: Set[W])
  case Union(x: WSpace[W], y: WSpace[W])
  case Intersection(x: WSpace[W], y: WSpace[W])
  case Subtraction(x: WSpace[W], y: WSpace[W])
  case Restriction(x: WSpace[W], y: WSpace[W])
  case Raffination(x: WSpace[W], y: WSpace[W])
  case Composition(x: WSpace[W], y: WSpace[W])
  case Iteration(src: WSpace[W], symbol: PathRef, rest: SpaceMention, templates: WSpace[W])
  case Fixpoint(init: WSpace[W], rec: SpaceMention, body: WSpace[W])
  case Fold(src: WSpace[W], initial: WPath[W], acc: PathRef, symbol: PathRef, rest: SpaceMention, templates: WSpace[W], update: WPath[W])
  case Wrap(src: WSpace[W], p: WPath[W])
  case Unwrap(src: WSpace[W], p: WPath[W])
  case TailsUnion(src: WSpace[W])
  case TailsIntersection(src: WSpace[W])
  case GroundedPS(p: WPath[W], f: W => Set[W])
  case GroundedSS(p: WSpace[W], f: Set[W] => Set[W])
  case Range(x: WSpace[W], lo: Int, hi: Int)

type BitSpace = WSpace[Bits]
type ByteSpace = WSpace[Bytes]

final case class WRoutine[W](name: RoutinePtr, refs: Vector[PathRef], mentions: Vector[SpaceMention], body: WSpace[W])

/** A closed unit of translation: the term, and the routine table its `Call`s resolve against — by KEY,
 *  as in `eval`; a routine's own `name` need not be its key.  Its free refs and mentions are its inputs,
 *  bound by a [[WEnv]]. */
final case class WProgram[W](main: WSpace[W], routines: Map[RoutinePtr, WRoutine[W]] = Map.empty[RoutinePtr, WRoutine[W]])

/** Bindings for free refs and mentions.  `_` is the throwaway binder, exactly as in [[PathContext]]:
 *  binding it is a no-op.  (A routine call binds its parameters wholesale, `_` included, as `eval` does.) */
final case class WEnv[W](paths: Map[PathRef, W], spaces: Map[SpaceMention, Set[W]]):
  def bind(pr: PathRef, w: W): WEnv[W] = if pr.s == "_" then this else copy(paths = paths.updated(pr, w))
  def bind(sm: SpaceMention, v: Set[W]): WEnv[W] = if sm.s == "_" then this else copy(spaces = spaces.updated(sm, v))
  def path(pr: PathRef): W = paths.getOrElse(pr, throw RuntimeException(s"$pr path ref not resolved"))
  def space(sm: SpaceMention): Set[W] = spaces.getOrElse(sm, throw RuntimeException(s"$sm space mention not resolved"))

object WEnv:
  def empty[W]: WEnv[W] = WEnv(Map.empty, Map.empty)


/** THE REFERENCE BACKEND of every word language: `eval` (MORKL.scala) transcribed case for case, with
 *  `Set[W]` for `Set[PathValue]` and the [[Alphabet]] for list operations.  Kept deliberately as close
 *  to `eval` as the types allow — including the self-call short-cut in `Call`, which is what stops the
 *  `fixpoint` routine idiom from recursing forever — so that `Symbols` instances agree with `eval`
 *  exactly (WordLanguagesCheck). */
object WEval:
  import WSpace.*

  def run[W](p: WProgram[W], env: WEnv[W] = WEnv.empty[W])(using Alphabet[W]): Set[W] = eval(p.main, env, p.routines)

  /** Thrown by an evaluation that ran out of the budget [[budgeted]] gave it. */
  final class OutOfBudget extends RuntimeException("evaluation budget exhausted", null, false, false)
  // set once the first budget is opened; until then evaluation pays nothing for metering
  private var metered = false
  private val fuel = new ThreadLocal[Array[Long]]

  /** run `body` on this thread with at most `steps` evaluation steps and until `deadlineNanos`
   *  (`System.nanoTime`), else [[OutOfBudget]] — for callers that must not let one evaluation run away */
  def budgeted[A](steps: Long, deadlineNanos: Long)(body: => A): A =
    val prev = fuel.get
    fuel.set(Array(steps, deadlineNanos))
    metered = true
    try body finally if prev == null then fuel.remove() else fuel.set(prev)

  private def tick(): Unit =
    val f = fuel.get
    if f != null then
      f(0) -= 1
      if f(0) <= 0 || ((f(0) & 0xfff) == 0 && System.nanoTime > f(1)) then throw OutOfBudget()

  /** the head groups of a space: first item -> the tails under it.  Headless (empty) words are skipped. */
  def groups[W](v: Set[W])(using A: Alphabet[W]): Map[W, Set[W]] =
    v.iterator.filterNot(A.isEmpty).toSet.groupMap(A.head)(A.tail)

  def eval[W](s: WSpace[W], env: WEnv[W], rc: Map[RoutinePtr, WRoutine[W]])(using A: Alphabet[W]): Set[W] =
    def path(p: WPath[W]): W = p match
      case WPath.Deref(pr) => env.path(pr)
      case WPath.Constant(w) => w
      case WPath.Concat(l, r) => A.concat(path(l), path(r))
      case WPath.GroundedPP(q, f) => f(path(q))
      case WPath.GroundedSP(x, f) => f(rec(x))
    def rec(x: WSpace[W]): Set[W] =
      if metered then tick()
      recD(x)
    def recD(x: WSpace[W]): Set[W] = x match
      case Empty() => Set.empty
      case Call(rp, refs, mentions) =>
        val refvs = refs.map(path)
        val mentionvs = mentions.map(rec)
        val r = rc.getOrElse(rp, throw RuntimeException(s"routine ${rp.s} not defined"))
        val callee = WEnv(Map.from(r.refs zip refvs), Map.from(r.mentions zip mentionvs))
        r.body match
          case Union(l, Call(`rp`, `refs`, `mentions`))
              if (refs zip refvs).forall((q, v) => eval(Singleton(q), callee, rc).head == v) &&
                 (mentions zip mentionvs).forall((m, v) => eval(m, callee, rc) == v) =>
            eval(l, callee, rc)
          case body => eval(body, callee, rc)
      case Mention(m) => env.space(m)
      case Singleton(p) => Set(path(p))
      case Literal(v) => v
      case Union(x, y) => rec(x) union rec(y)
      case Intersection(x, y) => rec(x) intersect rec(y)
      case Subtraction(x, y) => rec(x) removedAll rec(y)
      case Restriction(x, y) =>
        val ps = rec(y)
        rec(x).filter(w => ps.exists(A.startsWith(w, _)))
      case Raffination(x, y) =>
        val v = rec(x); val ps = rec(y)
        v.filterNot(w => ps.exists(A.startsWith(w, _)))
      case Composition(x, y) =>
        val ys = rec(y)
        for a <- rec(x); b <- ys yield A.concat(a, b)
      case Wrap(x, p) =>
        val v = rec(x); val q = path(p)
        v.map(A.concat(q, _))
      case Unwrap(x, p) =>
        val q = path(p); val n = A.length(q)
        rec(x).collect { case w if A.startsWith(w, q) => A.drop(w, n) }
      case TailsUnion(x) => rec(x).collect { case w if !A.isEmpty(w) => A.tail(w) }
      case TailsIntersection(x) =>
        val gs = groups(rec(x))
        if gs.isEmpty then Set.empty else gs.valuesIterator.reduce(_ intersect _)
      case Iteration(src, symbol, rest, body) =>
        Set.from(for (h, tails) <- groups(rec(src)); w <- eval(body, env.bind(symbol, h).bind(rest, tails), rc) yield w)
      case Fixpoint(init, r, body) =>
        var cur = rec(init)
        var stop = false
        while !stop do
          val nxt = cur union eval(body, env.bind(r, cur), rc)
          if nxt == cur then stop = true else cur = nxt
        cur
      case Fold(src, initial, acc, symbol, rest, body, update) =>
        var accValue = path(initial)
        val out = Set.newBuilder[W]
        for (h, tails) <- groups(rec(src)).toSeq.sortWith((a, b) => A.compare(a._1, b._1) < 0) do
          val e = env.bind(acc, accValue).bind(symbol, h).bind(rest, tails)
          out ++= eval(body, e, rc)
          accValue = eval(Singleton(update), e, rc).head
        out.result()
      case GroundedPS(p, f) => f(path(p))
      case GroundedSS(x, f) => f(rec(x))
      case Range(x, lo, hi) =>
        val v = rec(x)
        val (from, until) = RangeBounds.normalize(v.size, lo, hi)
        if until <= from then Set.empty
        else if from == 0 && until == v.size then v
        else v.toVector.sorted(using A.ordering).slice(from, until).toSet
    rec(s)


/** Syntax-level utilities shared by the evaluator, the translator and the tests. */
object WSpaces:
  import WSpace.*

  /** `Head(x)`: the first items of `x`.  In Zippy_bits a subset of {0, 1}; in Zippy_bytes at most 256. */
  def Head[W](x: WSpace[W]): WSpace[W] =
    val h = PathRef("h").known(1)
    Iteration(x, h, SpaceMention("_"), Singleton(WPath.Deref(h)))

  /** the free path refs and free space mentions of a term — what a closure-converted copy of it has to
   *  be passed.  `_` is never bound (binding it is a no-op), so a `_` occurrence is always free. */
  def free[W](s: WSpace[W]): (Set[PathRef], Set[SpaceMention]) = free(s :: Nil, Nil)

  def free[W](spaces: Seq[WSpace[W]], paths: Seq[WPath[W]]): (Set[PathRef], Set[SpaceMention]) =
    val refs = mutable.LinkedHashSet.empty[PathRef]
    val ms = mutable.LinkedHashSet.empty[SpaceMention]
    def bp(b: Set[String], pr: PathRef) = if pr.s == "_" then b else b + pr.s
    def bs(b: Set[String], sm: SpaceMention) = if sm.s == "_" then b else b + sm.s
    def path(p: WPath[W], rb: Set[String], mb: Set[String]): Unit = p match
      case WPath.Deref(pr) => if !rb(pr.s) then refs += pr
      case WPath.Constant(_) => ()
      case WPath.Concat(l, r) => path(l, rb, mb); path(r, rb, mb)
      case WPath.GroundedPP(q, _) => path(q, rb, mb)
      case WPath.GroundedSP(x, _) => space(x, rb, mb)
    def space(x: WSpace[W], rb: Set[String], mb: Set[String]): Unit = x match
      case Empty() | Literal(_) => ()
      case Mention(m) => if !mb(m.s) then ms += m
      case Call(_, rs, xs) => rs.foreach(path(_, rb, mb)); xs.foreach(space(_, rb, mb))
      case Singleton(p) => path(p, rb, mb)
      case Union(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Intersection(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Subtraction(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Restriction(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Raffination(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Composition(a, b) => space(a, rb, mb); space(b, rb, mb)
      case Iteration(src, h, rest, body) => space(src, rb, mb); space(body, bp(rb, h), bs(mb, rest))
      case Fixpoint(init, r, body) => space(init, rb, mb); space(body, rb, bs(mb, r))
      case Fold(src, initial, acc, h, rest, body, update) =>
        space(src, rb, mb); path(initial, rb, mb)
        val rb2 = bp(bp(rb, acc), h); val mb2 = bs(mb, rest)
        space(body, rb2, mb2); path(update, rb2, mb2)
      case Wrap(a, p) => space(a, rb, mb); path(p, rb, mb)
      case Unwrap(a, p) => space(a, rb, mb); path(p, rb, mb)
      case TailsUnion(a) => space(a, rb, mb)
      case TailsIntersection(a) => space(a, rb, mb)
      case GroundedPS(p, _) => path(p, rb, mb)
      case GroundedSS(a, _) => space(a, rb, mb)
      case Range(a, _, _) => space(a, rb, mb)
    spaces.foreach(space(_, Set.empty, Set.empty)); paths.foreach(path(_, Set.empty, Set.empty))
    (refs.toSet, ms.toSet)

  /** `s[pr := rep]` for the FREE occurrences of `pr`: stops under a binder that rebinds `pr`.  The caller
   *  guarantees that `rep`'s own refs are not bound anywhere inside `s` (it only ever substitutes fresh
   *  names), so no capture can occur. */
  def substRef[W](s: WSpace[W], pr: PathRef, rep: WPath[W]): WSpace[W] =
    def path(p: WPath[W]): WPath[W] = p match
      case WPath.Deref(q) => if q.s == pr.s then rep else p
      case WPath.Constant(_) => p
      case WPath.Concat(l, r) => WPath.Concat(path(l), path(r))
      case WPath.GroundedPP(q, f) => WPath.GroundedPP(path(q), f)
      case WPath.GroundedSP(x, f) => WPath.GroundedSP(space(x), f)
    def space(x: WSpace[W]): WSpace[W] = x match
      case Empty() | Literal(_) | Mention(_) => x
      case Call(r, rs, xs) => Call(r, rs.map(path), xs.map(space))
      case Singleton(p) => Singleton(path(p))
      case Union(a, b) => Union(space(a), space(b))
      case Intersection(a, b) => Intersection(space(a), space(b))
      case Subtraction(a, b) => Subtraction(space(a), space(b))
      case Restriction(a, b) => Restriction(space(a), space(b))
      case Raffination(a, b) => Raffination(space(a), space(b))
      case Composition(a, b) => Composition(space(a), space(b))
      case Iteration(src, h, rest, body) => Iteration(space(src), h, rest, if h.s == pr.s then body else space(body))
      case Fixpoint(init, r, body) => Fixpoint(space(init), r, space(body))
      case Fold(src, initial, acc, h, rest, body, update) =>
        val shadowed = acc.s == pr.s || h.s == pr.s
        Fold(space(src), path(initial), acc, h, rest,
             if shadowed then body else space(body), if shadowed then update else path(update))
      case Wrap(a, p) => Wrap(space(a), path(p))
      case Unwrap(a, p) => Unwrap(space(a), path(p))
      case TailsUnion(a) => TailsUnion(space(a))
      case TailsIntersection(a) => TailsIntersection(space(a))
      case GroundedPS(p, f) => GroundedPS(path(p), f)
      case GroundedSS(a, f) => GroundedSS(space(a), f)
      case Range(a, lo, hi) => Range(space(a), lo, hi)
    space(s)

  /** every identifier a program uses (refs, mentions, routine names): what fresh names must avoid */
  def names[W](p: WProgram[W]): Set[String] =
    val out = mutable.Set.empty[String]
    def path(q: WPath[W]): Unit = q match
      case WPath.Deref(pr) => out += pr.s
      case WPath.Constant(_) => ()
      case WPath.Concat(l, r) => path(l); path(r)
      case WPath.GroundedPP(x, _) => path(x)
      case WPath.GroundedSP(x, _) => space(x)
    def space(x: WSpace[W]): Unit =
      x match
        case Call(r, _, _) => out += r.s
        case Mention(m) => out += m.s
        case Iteration(_, h, rest, _) => out += h.s; out += rest.s
        case Fixpoint(_, r, _) => out += r.s
        case Fold(_, _, acc, h, rest, _, _) => out += acc.s; out += h.s; out += rest.s
        case _ => ()
      children(x).foreach(space); pathsOf(x).foreach(path)
    for (k, r) <- p.routines do
      out += k.s; out += r.name.s; r.refs.foreach(out += _.s); r.mentions.foreach(out += _.s); space(r.body)
    space(p.main)
    out.toSet

  /** the constant words of a term (literal paths and path constants), e.g. to build a symbol table */
  def words[W](s: WSpace[W]): Iterator[W] =
    def path(q: WPath[W]): Iterator[W] = q match
      case WPath.Constant(w) => Iterator(w)
      case WPath.Concat(l, r) => path(l) ++ path(r)
      case WPath.GroundedPP(x, _) => path(x)
      case WPath.GroundedSP(x, _) => words(x)
      case WPath.Deref(_) => Iterator.empty
    (s match { case Literal(v) => v.iterator; case _ => Iterator.empty }) ++
      pathsOf(s).iterator.flatMap(path) ++ children(s).iterator.flatMap(words)

  /** the immediate sub-spaces of a node (`GroundedSP` arguments are reached through [[pathsOf]]) */
  def children[W](s: WSpace[W]): Seq[WSpace[W]] = s match
    case Empty() | Mention(_) | Literal(_) | Singleton(_) | GroundedPS(_, _) => Nil
    case Call(_, _, xs) => xs
    case Union(a, b) => Seq(a, b)
    case Intersection(a, b) => Seq(a, b)
    case Subtraction(a, b) => Seq(a, b)
    case Restriction(a, b) => Seq(a, b)
    case Raffination(a, b) => Seq(a, b)
    case Composition(a, b) => Seq(a, b)
    case Iteration(src, _, _, body) => Seq(src, body)
    case Fixpoint(init, _, body) => Seq(init, body)
    case Fold(src, _, _, _, _, body, _) => Seq(src, body)
    case Wrap(a, _) => Seq(a)
    case Unwrap(a, _) => Seq(a)
    case TailsUnion(a) => Seq(a)
    case TailsIntersection(a) => Seq(a)
    case GroundedSS(a, _) => Seq(a)
    case Range(a, _, _) => Seq(a)

  /** the path expressions held directly by a node */
  def pathsOf[W](s: WSpace[W]): Seq[WPath[W]] = s match
    case Call(_, rs, _) => rs
    case Singleton(p) => Seq(p)
    case Fold(_, initial, _, _, _, _, update) => Seq(initial, update)
    case Wrap(_, p) => Seq(p)
    case Unwrap(_, p) => Seq(p)
    case GroundedPS(p, _) => Seq(p)
    case _ => Nil

  def show[W](p: WPath[W])(using A: Alphabet[W]): String = p match
    case WPath.Deref(pr) => s"P\"${pr.s}\""
    case WPath.Constant(w) => s"\"${A.show(w)}\""
    case WPath.Concat(l, r) => s"${show(l)} x ${show(r)}"
    case WPath.GroundedPP(q, f) => s"PP${f.hashCode()}(${show(q)})"
    case WPath.GroundedSP(x, f) => s"SP${f.hashCode()}(${show(x)})"

  /** the surface syntax `Space.show` prints, with words in the alphabet's own notation */
  def show[W](s: WSpace[W])(using A: Alphabet[W]): String = s match
    case Empty() => "Empty"
    case Call(r, rs, xs) => s"${r.s}(${rs.map(show).mkString(", ")}; ${xs.map(show).mkString(", ")})"
    case Mention(m) => s"S\"${m.s}\""
    case Singleton(p) => s"Singleton(${show(p)})"
    case Literal(v) => v.toVector.sorted(using A.ordering).map(w => s"\"${A.show(w)}\"").mkString("Literal(", ", ", ")")
    case Union(x, y) => s"(${show(x)} \\/ ${show(y)})"
    case Intersection(x, y) => s"(${show(x)} /\\ ${show(y)})"
    case Subtraction(x, y) => s"(${show(x)} \\ ${show(y)})"
    case Restriction(x, y) => s"(${show(x)} <| ${show(y)})"
    case Raffination(x, y) => s"(${show(x)} \\| ${show(y)})"
    case Composition(x, y) => s"(${show(x)} x ${show(y)})"
    case Iteration(src, h, rest, body) => s"${show(src)}.iter(P\"${h.s}\", S\"${rest.s}\", ${show(body)})"
    case Fixpoint(init, r, body) => s"${show(init)}.fix(S\"${r.s}\", ${show(body)})"
    case Fold(src, initial, acc, h, rest, body, update) =>
      s"${show(src)}.fold(${show(initial)} -> P\"${acc.s}\", P\"${h.s}\", S\"${rest.s}\", ${show(body)}, ${show(update)})"
    case Wrap(x, p) => s"(${show(p)} x ${show(x)})"
    case Unwrap(x, p) => s"${show(x)}(${show(p)})"
    case TailsUnion(x) => s"TailsUnion(${show(x)})"
    case TailsIntersection(x) => s"TailsIntersection(${show(x)})"
    case GroundedPS(p, f) => s"PS${f.hashCode()}(${show(p)})"
    case GroundedSS(x, f) => s"SS${f.hashCode()}(${show(x)})"
    case Range(x, lo, hi) => s"Range(${show(x)}, $lo, $hi)"

  def show[W](r: WRoutine[W])(using Alphabet[W]): String =
    s"${r.name.s}(${r.refs.map(p => s"P\"${p.s}\"").mkString(", ")}; ${r.mentions.map(m => s"S\"${m.s}\"").mkString(", ")}) = ${show(r.body)}"
