package morkl

import munit.FunSuite
import scala.util.Random
import scala.concurrent.duration.Duration
import Syntax.{*, given}
import scala.language.implicitConversions

/** Random words and programs of every word language: WordLanguagesCheck's and FstBackendCheck's. */
object WordGen:
  import WSpace.*

  // ---- random words ------------------------------------------------------------------------------

  val pool = Vector("a", "ab", "b", "c", "é", "z", "\uFFFD", "\uD834\uDD1E")   // é: 2 bytes, U+FFFD: 3, U+1D11E: a surrogate pair
  def symWord(r: Random): PathValue = PathValue(List.fill(r.nextInt(4))(pool(r.nextInt(pool.length))))
  def bitWord(r: Random): Bits = Bits.fromSeq(Vector.fill(r.nextInt(7))(r.nextBoolean()))
  val bytePool = Vector(0, 1, 2, 127, 128, 255)
  def byteWord(r: Random): Bytes = Bytes.fromInts(Vector.fill(r.nextInt(5))(bytePool(r.nextInt(bytePool.length))))
  /** integers whose two's-complement spellings are 1, 2 and 9 bytes, with both signs at the byte edges */
  val intPool = Vector("0", "1", "-1", "127", "128", "-128", "-129", "255", "256", "65536", "-1000000000000000000000")
  def intWord(r: Random): PathValue = PathValue(List.fill(r.nextInt(4))(intPool(r.nextInt(intPool.length))))
  def intTerm(r: Random): PathValue =
    if r.nextInt(10) == 0 then PathValue(Nil) else PathValue(List.fill(1 + r.nextInt(2))(intPool(Vector(1, 4, 10)(r.nextInt(3)))))

  // words for random PROGRAMS draw from smaller alphabets, so that the spaces a program meets overlap
  // and its ∩ \ <| Unwrap results are not almost always empty (see `nonVacuous`)
  def symTerm(r: Random): PathValue =
    if r.nextInt(10) == 0 then PathValue(Nil) else PathValue(List.fill(1 + r.nextInt(2))(pool(Vector(0, 4, 7)(r.nextInt(3)))))
  def bitTerm(r: Random): Bits = Bits.fromSeq(Vector.fill(r.nextInt(5))(r.nextBoolean()))
  def byteTerm(r: Random): Bytes = Bytes.fromInts(Vector.fill(r.nextInt(4))(Vector(0, 1, 255)(r.nextInt(3))))

  // ---- random programs ---------------------------------------------------------------------------

  /** a random program over words `W`.  Every constructor but `Call` and the grounded ones; `Fixpoint`
   *  bodies only shrink paths or meet them with a fixed space, so evaluation terminates. */
  def randProg[W](depth: Int, ms: Vector[String], ps: Vector[String], word: Random => W, r: Random): WSpace[W] =
    def lit(): WSpace[W] = Literal((0 to r.nextInt(4)).map(_ => word(r)).toSet)
    def wpath(): WPath[W] =
      if ps.nonEmpty && r.nextInt(3) == 0 then WPath.Deref(PathRef(ps(r.nextInt(ps.length))))
      else WPath.Constant(word(r))
    def leaf(): WSpace[W] = r.nextInt(8) match
      case 0 => Empty()
      case 1 | 2 | 3 if ms.nonEmpty => Mention(SpaceMention(ms(r.nextInt(ms.length))))
      case 4 => Singleton(wpath())
      case _ => lit()
    if depth <= 0 then leaf()
    else
      def sub() = randProg(depth - 1, ms, ps, word, r)
      def name(k: String) = s"$k${r.nextInt(999)}"
      // weighted towards the constructors that keep a result inhabited; every constructor still drawn
      r.nextInt(24) match
        case 0 | 1 | 2 | 3 => Union(sub(), sub())
        case 4 => Intersection(sub(), sub())
        case 5 => Subtraction(sub(), sub())
        case 6 => Restriction(sub(), sub())
        case 7 => Raffination(sub(), sub())
        case 8 | 9 => Composition(sub(), sub())
        case 10 | 11 => Wrap(sub(), wpath())
        case 12 => Unwrap(sub(), wpath())
        case 13 => TailsUnion(sub())
        case 14 => TailsIntersection(sub())
        case 15 => val lo = r.nextInt(3); Range(sub(), lo, lo + 1 + r.nextInt(3))
        case 16 => Range(sub(), -1 - r.nextInt(2), 0)
        case 17 => WSpaces.Head(sub())
        case 18 | 19 | 20 =>
          val h = name("h"); val t = name("t")
          Iteration(sub(), PathRef(h).known(1), SpaceMention(t), randProg(depth - 1, ms :+ t, ps :+ h, word, r))
        case 21 =>
          val acc = name("acc"); val h = name("h"); val t = name("t")
          val update: WPath[W] = r.nextInt(4) match
            case 0 => WPath.Concat(WPath.Deref(PathRef(acc)), WPath.Deref(PathRef(h)))
            case 1 => WPath.Deref(PathRef(h))
            case 2 => WPath.Concat(WPath.Deref(PathRef(h)), WPath.Deref(PathRef(acc)))
            case _ => WPath.Deref(PathRef(acc))
          Fold(sub(), WPath.Constant(word(r)), PathRef(acc), PathRef(h).known(1), SpaceMention(t),
               randProg(depth - 1, ms :+ t, ps :+ acc :+ h, word, r), update)
        case 22 =>
          val rec = SpaceMention(name("rec"))
          val step: WSpace[W] = r.nextInt(5) match
            case 0 => TailsUnion(Mention(rec))
            case 1 => Unwrap(Mention(rec), WPath.Constant(word(r)))
            case 2 => Intersection(Mention(rec), sub())
            case 3 => Restriction(sub(), Mention(rec))
            case _ => Range(TailsUnion(Mention(rec)), 0, 2)
          Fixpoint(sub(), rec, step)
        case _ => leaf()

  def randEnv[W](p: WProgram[W], word: Random => W, r: Random): WEnv[W] =
    val (refs, ms) = WSpaces.free(p.main)
    WEnv(refs.iterator.map(pr => pr -> word(r)).toMap,
         ms.iterator.map(m => m -> (0 until 1 + r.nextInt(7)).map(_ => word(r)).toSet).toMap)

  /** transitive closure three ways — a self-recursive routine in the `fixpoint` idiom (whose termination
   *  is `eval`'s self-call short-cut), a `Fixpoint`, and a routine with a path parameter — plus folds
   *  whose result depends on the visiting order, and grounded functions */
  val handWritten: Vector[(String, WProgram[PathValue], WEnv[PathValue])] =
    val E = S"E"; val last = S"last"
    // join(X) = { x.z | x.y ∈ X, y.z ∈ E }
    def join(x: Space): Space =
      Space.Iteration(x, PathRef("x").known(1), SpaceMention("xr"),
        Space.Iteration(S"xr", PathRef("y").known(1), SpaceMention("_"),
          Space.Iteration(Space.Unwrap(E, P"y"), PathRef("z").known(1), SpaceMention("_"), Space.Singleton(P"x" x P"z"))))
    val tc = Routine(R"tc", Vector(), Vector(SpaceMention("last"), SpaceMention("E")), last \/ R"tc"(last \/ join(last), E))
    // everything reachable from n, with n passed along as a path parameter (routines are closed: E is passed too)
    val reachFrom = Routine(R"reach", Vector(PathRef("n")), Vector(SpaceMention("seen"), SpaceMention("E")),
      S"seen" \/ R"reach"(P"n", S"seen" \/ Space.Iteration(S"seen", PathRef("v").known(1), SpaceMention("_"), Space.Unwrap(E, P"v")), E))
    val edges = SpaceValue(Set[PathValue]("a.b", "b.c", "c.d", "d.b", "é.a", "b.é"))
    val env = Symbols.env(Map(PathRef("n") -> PathValue("a" :: Nil)), Map(SpaceMention("E") -> edges))
    val walk = Routine(R"walk", Vector(), Vector(SpaceMention("m")),
      Space.Iteration(S"m", PathRef("h").known(1), SpaceMention("r"), Space.Singleton(P"h") \/ R"walk"(S"r")))
    val walkSpec = walk.copy(body = Space.Iteration(S"m", PathRef("h").known(1), SpaceMention("r"),
      Space.Singleton(P"h") \/ Space.Iteration(S"r", PathRef("g").known(1), SpaceMention("_"), Space.Singleton(P"g"))))
    val rev: PathValue => PathValue = pv => PathValue(pv.items.reverse)
    val count: SpaceValue => PathValue = sv => PathValue(("n" + sv.paths.size % 8) :: Nil)   // stays inside the table
    val names = SpaceValue(Set[PathValue]("n0", "n1", "n2", "n3", "n4", "n5", "n6", "n7"))
    Vector(
      "tc (routine)" -> Symbols.program(R"tc"(E, E), Seq(tc)),
      "tc (Fixpoint)" -> Symbols.program(Space.Fixpoint(E, SpaceMention("last"), join(last))),
      "reach (path parameter)" -> Symbols.program(R"reach"(P"n", Space.Singleton(P"n"), E), Seq(reachFrom)),
      "fold: acc.h, order-sensitive" -> Symbols.program(E.fold("start", "acc", "h", "rest", Space.Wrap(S"rest", P"acc"), P"acc" x P"h")),
      "fold: h.acc, rest in the body" -> Symbols.program(E.fold("", "acc", "h", "rest", (S"rest" x Space.Singleton(P"acc")) \/ Space.Singleton(P"h"), P"h" x P"acc")),
      "fold: shadowing acc by h" -> Symbols.program(E.fold("q", "h", "h", "_", Space.Singleton(P"h" x P"h"), P"h")),
      "fold inside an iteration" -> Symbols.program(Space.Iteration(E, PathRef("k").known(1), SpaceMention("ks"),
        S"ks".fold("k", "acc", "h", "_", Space.Singleton(P"acc" x P"k"), P"acc" x P"h"))),
      "grounded: reverse every path" -> Symbols.program(Space.GroundedSS(E, sv => SpaceValue(sv.paths.map(rev)))),
      "grounded: count, inside an iteration" -> Symbols.program(Space.Iteration(E, PathRef("k").known(1), SpaceMention("ks"),
        Space.Singleton(Path.Concat(P"k", Path.GroundedSP(S"ks" \/ Space.Literal(names), count))))),
      "tails: ∩ over heads, ∪ of tails, nested" -> Symbols.program(Space.TailsIntersection(Space.Composition(E, E)) \/ Space.TailsUnion(Space.TailsUnion(E x E))),
      "range over a product" -> Symbols.program(Space.Range(E x E, 3, 9) \/ Space.Range(E, -2, 0)),
      // a routine filed under a key that is not its name, as SpatialPipeline files a specialised `walk`
      // under `walk$spec`: a `Call` resolves by the key, and the translation must keep it (the oracle
      // run over SpatialPipelineCheck found the translator re-keying the table by name)
      "routine key differs from its name" -> WProgram(Symbols.fromSpace(R"walk$$spec"(Space.Literal(edges)) \/ R"walk"(E)),
        Map(R"walk$$spec" -> Symbols.fromRoutine(walkSpec), R"walk" -> Symbols.fromRoutine(walk))),
    ).map((what, p) => (what, p, env))


/** Zippy_bits and Zippy_bytes (WordLanguages.scala), their codes (WordCodes.scala) and the seven
 *  translations (WordTranslate.scala).
 *
 *  The claim under test is the commuting square of every translation `t` with code `c`:
 *
 *      WEval.run(t.program(p), t.env(e))  ==  WEval.run(p, e).map(c.encode)
 *
 *  checked over the fuzzed corpus, over random programs native to each language (every constructor but
 *  `Call` and the grounded ones), and over hand-written programs for those two.  Underneath it: the
 *  word algebras against a list model, the code properties the translation relies on (homomorphism,
 *  prefix reflection, order preservation), and `WEval` against `eval` on Zippy_symbols. */
class WordLanguagesCheck extends FunSuite:
  override val munitTimeout = Duration(30, "min")
  import WSpace.*
  import WordGen.*

  private val symbols = Symbols.alphabet
  private val bits = Bits.alphabet
  private val bytes = Bytes.alphabet

  private def sign(i: Int): Int = Integer.signum(i)

  // ---- the commuting square ----------------------------------------------------------------------

  /** squares checked, and how many of them had a nonempty result — a suite of squares over programs
   *  that all evaluate to ∅ would pass against any translation, so each sweep asserts a floor */
  private var squares = 0
  private var inhabited = 0
  private def startSweep(): Unit = { squares = 0; inhabited = 0 }
  private def nonVacuous(label: String, floor: Double = 0.4): Unit =
    System.out.println(f"WORDS: $label: $inhabited%d of $squares%d squares have a nonempty result")
    assert(inhabited >= floor * squares, s"$label: only $inhabited of $squares squares are inhabited")
    squares = 0; inhabited = 0

  /** checks the square for one translation and returns the translated program and environment */
  private def commutes[A, B](t: Translate[A, B], p: WProgram[A], e: WEnv[A], what: => String): (WProgram[B], WEnv[B]) =
    val want = WEval.run(p, e)(using t.code.source).map(t.code.encode)
    val tp = t.program(p); val te = t.env(e)
    val got = WEval.run(tp, te)(using t.code.target)
    squares += 1
    if want.nonEmpty then inhabited += 1
    if got != want then
      given Alphabet[B] = t.code.target
      fail(s"${t.code.name}${if t.unroll then " (unrolled)" else ""} does not commute on $what\n" +
           s"  program: ${WSpaces.show(p.main)(using t.code.source)}\n" +
           s"  want: ${want.map(t.code.target.show).toVector.sorted}\n  got:  ${got.map(t.code.target.show).toVector.sorted}")
    (tp, te)

  /** whether a program orders its paths: a `Range` or a `Fold`, which a code that is not order-preserving
   *  cannot translate */
  private def ordered[W](p: WProgram[W]): Boolean =
    def go(s: WSpace[W]): Boolean = (s match
      case Range(_, _, _) | Fold(_, _, _, _, _, _, _) => true
      case _ => false) || WSpaces.children(s).exists(go)
    go(p.main) || p.routines.valuesIterator.exists(r => go(r.body))

  /** the square for a length-prefix code, or its refusal: exactly the programs that order their paths */
  private def lengthPrefixed(code: LengthPrefixCode, p: WProgram[PathValue], e: WEnv[PathValue], what: => String): Int =
    try
      commutes(Translate(code), p, e, what)
      assert(!ordered(p), s"${code.name} translated an ordered program: $what")
      1
    catch case _: Translate.Unordered =>
      assert(ordered(p), s"${code.name} refused an unordered program: $what")
      0

  /** every translation whose source is Zippy_symbols, then onwards through the bit and byte injections */
  private def allFromSymbols(p: WProgram[PathValue], e: WEnv[PathValue], what: => String): Int =
    val table = SymbolTable.collect(p, e)
    var n = 0
    val (bp, be) = commutes(Translate.symbolsToBits(table), p, e, what); n += 1
    commutes(Translate.symbolsToBits(table, unroll = true), p, e, what); n += 1
    val (cp, ce) = commutes(Translate.symbolsToBytes(), p, e, what); n += 1
    commutes(Translate.symbolsToBytes(Some(table), unroll = true), p, e, what); n += 1
    val (ip, ie) = commutes(Translate.symbolsToInternedBytes(table), p, e, what); n += 1
    n += lengthPrefixed(LengthPrefixCode.bounded(table), p, e, what)
    // the injections and the one-to-eight expansion, applied to translated programs
    val (bbp, bbe) = commutes(Translate.bitsToBytes, bp, be, s"fibonacci($what)"); n += 1
    commutes(Translate.bitsToSymbols(), bp, be, s"fibonacci($what)"); n += 1
    commutes(Translate.bytesToBits, cp, ce, s"cstring($what)"); n += 1
    commutes(Translate.bytesToSymbols(), cp, ce, s"cstring($what)"); n += 1
    commutes(Translate.bytesToBits, ip, ie, s"interned4($what)"); n += 1
    commutes(Translate.bytesToSymbols(), bbp, bbe, s"bits->bytes(fibonacci($what))"); n += 1
    n

  // ---- the word algebras -------------------------------------------------------------------------

  test("Bits and Bytes are the free monoid with its canonical order (against a list model)") {
    val r = new Random(11)
    val seqOrd = Ordering.Implicits.seqOrdering[Vector, Int]
    for _ <- 0 until 3000 do
      val a = Vector.fill(r.nextInt(7))(r.nextInt(2)); val b = Vector.fill(r.nextInt(7))(r.nextInt(2))
      val wa = Bits.fromSeq(a.map(_ == 1)); val wb = Bits.fromSeq(b.map(_ == 1))
      assertEquals(wa.toSeq.map(if _ then 1 else 0), a)
      assertEquals(bits.length(wa), a.length)
      assertEquals(bits.concat(wa, wb).toSeq.map(if _ then 1 else 0), a ++ b)
      if a.nonEmpty then
        assertEquals(bits.head(wa).toSeq.map(if _ then 1 else 0), a.take(1))
        assertEquals(bits.tail(wa).toSeq.map(if _ then 1 else 0), a.tail)
      assertEquals(bits.startsWith(wa, wb), a.startsWith(b))
      val k = r.nextInt(a.length + 1)
      assertEquals(bits.drop(wa, k).toSeq.map(if _ then 1 else 0), a.drop(k))
      assertEquals(sign(bits.compare(wa, wb)), sign(seqOrd.compare(a, b)))
      assertEquals(Bits.parse(bits.show(wa)), wa)

      val c = Vector.fill(r.nextInt(5))(bytePool(r.nextInt(bytePool.length)))
      val d = Vector.fill(r.nextInt(5))(bytePool(r.nextInt(bytePool.length)))
      val wc = Bytes.fromInts(c); val wd = Bytes.fromInts(d)
      assertEquals(bytes.concat(wc, wd).toVector, c ++ d)
      if c.nonEmpty then
        assertEquals(bytes.head(wc).toVector, c.take(1))
        assertEquals(bytes.tail(wc).toVector, c.tail)
      assertEquals(bytes.startsWith(wc, wd), c.startsWith(d))
      assertEquals(bytes.drop(wc, k min c.length).toVector, c.drop(k))
      assertEquals(sign(bytes.compare(wc, wd)), sign(seqOrd.compare(c, d)))   // UNSIGNED: 128 and 255 sort last
      assertEquals(Bytes.parse(bytes.show(wc)), wc)
      assertEquals(wc == wd, c == d)
      if c == d then assertEquals(wc.hashCode, wd.hashCode)
  }

  test("Head is bounded by the alphabet: at most 2 bits, at most 256 bytes") {
    val r = new Random(12)
    for _ <- 0 until 300 do
      val vb = (0 until r.nextInt(40)).map(_ => bitWord(r)).toSet
      val hb = WEval.eval(WSpaces.Head(Literal(vb)), WEnv.empty[Bits], Map.empty)(using bits)
      assert(hb.subsetOf(Set(Bits.zero, Bits.one)), hb)
      val vy = (0 until r.nextInt(600)).map(_ => Bytes.fromInts(Vector.fill(1 + r.nextInt(3))(r.nextInt(256)))).toSet
      val hy = WEval.eval(WSpaces.Head(Literal(vy)), WEnv.empty[Bytes], Map.empty)(using bytes)
      assert(hy.size <= 256 && hy.forall(_.length == 1))
      assertEquals(hy, vy.map(w => bytes.head(w)))
  }

  // ---- the codes ---------------------------------------------------------------------------------

  /** homomorphism, decoding, order preservation (hence injectivity) and prefix reflection */
  private def lawful[A, B](c: Code[A, B], word: Random => A): Unit =
    val r = new Random(c.name.hashCode.toLong)
    val S = c.source; val T = c.target
    for _ <- 0 until 2000 do
      val a = word(r); val b = word(r)
      val ea = c.encode(a); val eb = c.encode(b)
      assertEquals(c.decode(ea), a, s"${c.name}: decode . encode")
      assertEquals(c.encode(S.concat(a, b)), T.concat(ea, eb), s"${c.name}: homomorphism")
      if c.orderPreserving then
        assertEquals(sign(T.compare(ea, eb)), sign(S.compare(a, b)), s"${c.name}: order on ${S.show(a)} vs ${S.show(b)}")
      else assertEquals(ea == eb, a == b, s"${c.name}: injective on ${S.show(a)} vs ${S.show(b)}")
      assertEquals(T.startsWith(ea, eb), S.startsWith(a, b), s"${c.name}: prefixes on ${S.show(a)} vs ${S.show(b)}")
      c.peel match
        case Peel.Width(n) => assertEquals(T.length(ea), n * S.length(a))
        case Peel.Automaton(_, _, bound) =>
          assert(c.split(ea).forall(w => bound.forall(T.length(w) <= _)), s"${c.name}: a codeword beyond the bound")
        case Peel.LengthPrefixed(maxBytes, _) =>
          assert(c.split(ea).forall(w => T.length(w) <= maxBytes + 1), s"${c.name}: a codeword beyond the bound")

  test("every code is a prefix-free monoid embedding, order-preserving but for the length-prefix code") {
    val table = SymbolTable.of(pool)
    lawful(FibonacciCode(table), symWord)
    lawful(CStringCode.bounded(table), symWord)
    lawful(InternedBytesCode(table), symWord)
    lawful(LengthPrefixCode.bounded(table), symWord)
    lawful(LengthPrefixCode(255), symWord)
    lawful(LengthPrefixCode(255, LengthPrefixCode.Spelling.Integer), intWord)
    lawful(LengthPrefixCode(9, LengthPrefixCode.Spelling.Integer), intWord)
    lawful(BitsAsBytes, bitWord)
    lawful(BytesAsBits, byteWord)
    lawful(BitsAsSymbols(), bitWord)
    lawful(BytesAsSymbols(), byteWord)
    lawful(BytesAsBits, (r: Random) => Bytes.fromInts(Vector.fill(r.nextInt(4))(r.nextInt(256))))
  }

  test("Fibonacci codewords: the first few by hand, the 11 terminator, and maxBits") {
    assertEquals((1 to 8).map(n => bits.show(Fibonacci.codeword(n))).toVector,
                 Vector("11", "011", "0011", "1011", "00011", "10011", "01011", "000011"))
    for n <- 1 to 2000 do
      val s = bits.show(Fibonacci.codeword(n))
      assert(s.endsWith("11") && s.indexOf("11") == s.length - 2, s"$n -> $s")
    val code = FibonacciCode(SymbolTable.of((1 to 100).map(i => f"s$i%03d")))
    assertEquals(code.maxBits, code.codewords.map(_.length).max)
    assertEquals(code.maxBits, bits.length(Fibonacci.codeword(100)))      // the first 100 codewords
    assertEquals((1 to 100).map(i => code.id(f"s$i%03d")).toSet, (1 to 100).toSet)
  }

  test("NUL-terminated CESU-8 is ordered like String.compareTo, where UTF-8 is not") {
    val a = "\uFFFD"; val b = "\uD834\uDD1E"   // U+FFFD vs U+1D11E: UTF-16 puts the surrogate pair FIRST
    assert(b.compareTo(a) < 0)
    val code = CStringCode.unbounded
    assert(bytes.compare(code.encode(PathValue(b :: Nil)), code.encode(PathValue(a :: Nil))) < 0)
    val utf8 = (s: String) => Bytes.fromArray(s.getBytes(java.nio.charset.StandardCharsets.UTF_8))
    assert(bytes.compare(utf8(b), utf8(a)) > 0, "plain UTF-8 orders them the other way")
    intercept[IllegalArgumentException](code.encode(PathValue("a\u0000b" :: Nil)))
  }

  // ---- WEval is eval ----------------------------------------------------------------------------

  test("WEval over Zippy_symbols agrees with eval on random programs") {
    var n = 0
    for seed <- 0 until 600 do
      val r = new Random(seed * 0x9E3779B1L + 7)
      val p = WProgram(randProg(4, Vector("x", "y"), Vector("p"), symTerm, r))
      val e = randEnv(p, symTerm, r)
      val want = eval(Symbols.toSpace(p.main))(using PathContextMap(e.paths), SpaceContextMap(e.spaces.map((k, v) => k -> SpaceValue(v))))
      assertEquals(WEval.run(p, e)(using symbols), want.paths, s"seed=$seed ${Symbols.toSpace(p.main).show}")
      assertEquals(Symbols.fromSpace(Symbols.toSpace(p.main)), p.main)
      n += 1
    System.out.println(s"WORDS: WEval == eval on $n random symbol programs")
  }

  // ---- the translations --------------------------------------------------------------------------

  test("the seven translations commute with evaluation on the fuzzed corpus") {
    startSweep()
    val limit = sys.props.get("words.corpus").map(_.toInt).getOrElse(1000)
    val recs = Corpus.load(limit)
    val A = SpaceFuzzer.alphabet
    var n = 0
    for (rec, i) <- recs.zipWithIndex do
      val p = Symbols.program(rec.prog)
      for k <- 0 until 2 do
        val r = new Random(i * 31L + k)
        def word(r: Random) = PathValue(List.fill(1 + r.nextInt(3))(A(r.nextInt(A.length))))
        val e = randEnv(p, word, r)
        val want = eval(rec.prog)(using PathContextMap(e.paths), SpaceContextMap(e.spaces.map((k, v) => k -> SpaceValue(v))))
        assertEquals(WEval.run(p, e)(using symbols), want.paths, s"corpus #$i")
        n += allFromSymbols(p, e, s"corpus #$i")
    System.out.println(s"WORDS: $n commuting squares over ${recs.length} corpus programs")
    nonVacuous("corpus")
  }

  test("the seven translations commute with evaluation on random programs of every language") {
    var n = 0
    startSweep()
    for seed <- 0 until 300 do
      val r = new Random(seed * 0x85EBCA77L + 3)
      val p = WProgram(randProg(4, Vector("x", "y"), Vector("p"), symTerm, r))
      n += allFromSymbols(p, randEnv(p, symTerm, r), s"random symbol program $seed")

      val pb = WProgram(randProg(4, Vector("x", "y"), Vector("p"), bitTerm, r))
      val eb = randEnv(pb, bitTerm, r)
      commutes(Translate.bitsToBytes, pb, eb, s"random bit program $seed")
      commutes(Translate.bitsToSymbols(), pb, eb, s"random bit program $seed")

      val py = WProgram(randProg(3, Vector("x", "y"), Vector("p"), byteTerm, r))
      val ey = randEnv(py, byteTerm, r)
      commutes(Translate.bytesToBits, py, ey, s"random byte program $seed")
      commutes(Translate.bytesToSymbols(), py, ey, s"random byte program $seed")
      n += 4
    System.out.println(s"WORDS: $n commuting squares over random programs")
    nonVacuous("random programs")
  }


  test("the seven translations commute on routines, recursion, order-sensitive folds and grounded functions") {
    var n = 0
    startSweep()
    for (what, p, e) <- handWritten do n += allFromSymbols(p, e, what)
    System.out.println(s"WORDS: $n commuting squares over ${handWritten.length} hand-written programs")
    nonVacuous("hand-written", floor = 1.0)
  }

  test("length-prefixed bytes: the bound is the code's size, a longer symbol has no codeword, integers spell as two's complement") {
    // "\uD834\uDD1E" is 6 bytes of CESU-8: no codeword under a 4-byte bound, one under the table's own
    val table = SymbolTable.of(pool)
    assertEquals(LengthPrefixCode.bounded(table).maxBytes, 6)
    assertEquals(LengthPrefixCode.bounded(table, cap = 4).maxBytes, 4)
    intercept[NoCodeword](LengthPrefixCode(4).encode(PathValue("\uD834\uDD1E" :: Nil)))
    assertEquals(LengthPrefixCode(4).encode(PathValue("ab" :: "é" :: Nil)), Bytes.fromInts(Vector(2, 0x61, 0x62, 2, 0xC3, 0xA9)))
    // PathMap's OEIS benchmark: BigInt::to_signed_bytes_be behind a length byte
    val ints = LengthPrefixCode(255, LengthPrefixCode.Spelling.Integer)
    assertEquals(ints.encode(PathValue("0" :: "128" :: "-129" :: Nil)), Bytes.fromInts(Vector(1, 0, 2, 0, 128, 2, 0xFF, 0x7F)))
    intercept[NoCodeword](ints.encode(PathValue("007" :: Nil)))       // not canonical: "7" spells the same
    intercept[NoCodeword](ints.encode(PathValue("a" :: Nil)))
    // the decoder has a state per byte still to read: maxBytes + 1 routines decode an Iteration, and
    // they count down, so none recurses; TailsUnion is one routine whatever the bound
    for maxBytes <- Vector(1, 4, 63) do
      val p = WProgram[PathValue](Union(Iteration(Mention(SpaceMention("x")), PathRef("h"), SpaceMention("t"), Singleton(WPath.Deref(PathRef("h")))),
                             TailsUnion(Mention(SpaceMention("x")))))
      val tp = Translate(LengthPrefixCode(maxBytes)).program(p)
      val decoders = tp.routines.keys.count(_.s.matches("§iter\\d+\\.q\\d+"))
      assertEquals(decoders, maxBytes + 1, s"maxBytes $maxBytes: ${tp.routines.keys.map(_.s).toVector.sorted}")
      assertEquals(tp.routines.keys.count(_.s.startsWith("§tails∪")), 1)
      assert(acyclic(callGraph(tp)), s"maxBytes $maxBytes: a length-prefixed decoder recurses")
    // Range and Fold, which order paths, have no translation
    intercept[Translate.Unordered](Translate(LengthPrefixCode(4)).program(WProgram(Range(Mention[PathValue](SpaceMention("x")), 1, 2))))
  }

  test("the length-prefix code with integer spellings commutes with evaluation on random integer programs") {
    var n = 0
    startSweep()
    for seed <- 0 until 300 do
      val r = new Random(seed * 0x9E3779B1L + 7)
      val p = WProgram(randProg(4, Vector("x", "y"), Vector("p"), intTerm, r))
      val e = randEnv(p, intTerm, r)
      n += lengthPrefixed(LengthPrefixCode(255, LengthPrefixCode.Spelling.Integer), p, e, s"random integer program $seed")
      n += lengthPrefixed(LengthPrefixCode(9, LengthPrefixCode.Spelling.Integer), p, e, s"random integer program $seed")
    System.out.println(s"WORDS: $n commuting squares over random integer programs")
    nonVacuous("random integer programs")
  }

  test("a symbol a grounded function invents has no interned codeword, and says so") {
    val p = Symbols.program(Space.GroundedSS(S"E", sv => SpaceValue(sv.paths.map(pv => PathValue(pv.items.map(_ + "!"))))))
    val e = Symbols.env(Map.empty, Map(SpaceMention("E") -> SpaceValue(Set[PathValue]("a"))))
    val t = Translate.symbolsToBits(SymbolTable.collect(p, e))
    val err = intercept[NoSuchElementException](WEval.run(t.program(p), t.env(e))(using bits))
    assert(err.getMessage.contains("\"a!\" is not in the symbol table"), err.getMessage)
    // the table-free code has no such limit
    commutes(Translate.symbolsToBytes(), p, e, "an inventing grounded function")
  }

  // ---- the shape of the translations -------------------------------------------------------------

  /** the routines a translation generated, and the calls between them */
  private def callGraph[W](p: WProgram[W]): Map[RoutinePtr, Set[RoutinePtr]] =
    def calls(s: WSpace[W]): Iterator[RoutinePtr] =
      (s match { case Call(r, _, _) => Iterator(r); case _ => Iterator.empty }) ++
        WSpaces.children(s).iterator.flatMap(calls) ++
        WSpaces.pathsOf(s).iterator.flatMap { case WPath.GroundedSP(x, _) => calls(x); case _ => Iterator.empty }
    p.routines.collect { case (n, r) if n.s.startsWith("§") => n -> calls(r.body).filter(_.s.startsWith("§")).toSet }

  private def acyclic(g: Map[RoutinePtr, Set[RoutinePtr]]): Boolean =
    val done = collection.mutable.Set.empty[RoutinePtr]
    def visit(n: RoutinePtr, path: Set[RoutinePtr]): Boolean =
      if path(n) then false
      else if done(n) then true
      else { val ok = g.getOrElse(n, Set.empty).forall(visit(_, path + n)); done += n; ok }
    g.keys.forall(visit(_, Set.empty))

  test("unrolled decoders: no recursion, one routine per (state, depth) within maxBits, exact length annotations") {
    for (what, p, e) <- handWritten.filterNot(_._1.startsWith("fold")) do       // a fold's own routine recurses by design
      val table = SymbolTable.collect(p, e)
      val code = FibonacciCode(table)
      val rec = Translate(code).program(p)
      val unr = Translate(code, unroll = true).program(p)
      if callGraph(rec).nonEmpty then assert(!acyclic(callGraph(rec)), s"$what: the recursive decoders should recurse")
      assert(acyclic(callGraph(unr)), s"$what: an unrolled decoder family recurses")
      for (name, r) <- unr.routines if name.s.matches("§iter\\d+\\.q\\d+\\.d\\d+") do
        val d = name.s.split("\\.d").last.toInt
        assert(d < code.maxBits, s"$what: ${name.s} is deeper than maxBits = ${code.maxBits}")
        for acc <- r.refs.headOption if acc.s.startsWith("§acc") do
          assertEquals(acc.lengthHint, d, s"$what: ${name.s}'s accumulator")
  }

  /** the constructor tree of a term, words and names erased */
  private def shape[W](s: WSpace[W]): String = s.productPrefix + WSpaces.children(s).map(shape).mkString("(", ",", ")")

  test("letter-to-letter translations are node for node; one-to-eight is 8 nested bit iterations") {
    val r = new Random(5)
    for _ <- 0 until 200 do
      val p = WProgram(randProg(4, Vector("x"), Vector("p"), bitWord, r))
      val tb = Translate.bitsToBytes.program(p)
      val ts = Translate.bitsToSymbols().program(p)
      assertEquals(shape(tb.main), shape(p.main)); assert(tb.routines.isEmpty)
      assertEquals(shape(ts.main), shape(p.main)); assert(ts.routines.isEmpty)
    val head = WProgram(WSpaces.Head(Mention[Bytes](SpaceMention("x"))))
    def depth(s: WSpace[Bits]): Int = s match
      case Iteration(_, _, _, body) => 1 + depth(body)
      case _ => 0
    val bitsHead = Translate.bytesToBits.program(head)
    assertEquals(depth(bitsHead.main), 8)
    assert(bitsHead.routines.isEmpty)
    val tails = Translate.bytesToBits.program(WProgram(TailsUnion(Mention[Bytes](SpaceMention("x")))))
    assertEquals(shape(tails.main), "TailsUnion(" * 8 + "Mention()" + ")" * 8)
  }
end WordLanguagesCheck
