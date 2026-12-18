package morkl

/** ==PREFIX CODES: HOW ONE LANGUAGE'S ITEMS ARE SPELLED IN ANOTHER'S==
 *
 *  A translation between two word languages (WordTranslate.scala) is determined by a [[Code]]: a
 *  codeword in the target alphabet for every item of the source alphabet, extended to words by
 *  concatenation.  Every code here has the three properties the translation's correctness rests on:
 *
 *    1. PREFIX-FREE.  No codeword is a prefix of another, so `encode` is an injective monoid
 *       homomorphism and, for words in its image, `encode(w)` starts with `encode(p)` iff `w` starts
 *       with `p`.  That makes ∪ ∩ \ · Wrap Unwrap Restriction Raffination Fixpoint commute with it
 *       structurally — no length or boundary information has to be stored anywhere.
 *    2. ORDER-PRESERVING.  `encode` is monotone in the canonical orders, so `Range` (which slices by
 *       that order) and `Fold` (which visits groups in it) commute with it too.  For interned codes
 *       this is why the table is a SORTED, frozen universe rather than an append-only interner.  The
 *       one exception is [[LengthPrefixCode]] (a short symbol spells below a long one whatever its
 *       text): under it, `Range` and `Fold` have no translation ([[Code.orderPreserving]]).
 *    3. DECODABLE BY A SMALL AUTOMATON ([[Peel]]).  The four operations that look at the FIRST ITEM —
 *       `Iteration`, `Fold`, `TailsUnion`, `TailsIntersection` — cannot commute structurally, because
 *       one source item is several target items.  The translator implements them by walking this
 *       automaton with ordinary target-language operations and routines.
 *
 *  The codes, by the translation they drive:
 *
 *    symbols -> bits    [[FibonacciCode]]      interned, Fibonacci codewords (self-delimiting `…11`)
 *    symbols -> bytes   [[CStringCode]]        the symbol's own characters, NUL-terminated
 *    symbols -> bytes   [[LengthPrefixCode]]   a length byte, then the symbol's text (or integer)
 *    symbols -> bytes   [[InternedBytesCode]]  interned, a fixed 4-byte big-endian id
 *    bits    -> bytes   [[BitsAsBytes]]        0 -> 0x00, 1 -> 0x01           (letter-to-letter)
 *    bytes   -> bits    [[BytesAsBits]]        a byte -> its 8 bits, MSB first (one-to-eight)
 *    bits    -> symbols [[BitsAsSymbols]]      0 -> "0", 1 -> "1"             (letter-to-letter)
 *    bytes   -> symbols [[BytesAsSymbols]]     b -> "00" … "ff"               (letter-to-letter) */
trait Code[A, B]:
  def name: String
  def source: Alphabet[A]
  def target: Alphabet[B]
  def peel: Peel[B]
  /** the codeword of a one-item source word */
  def encodeItem(item: A): B
  /** the one-item source word a codeword spells */
  def decodeItem(codeword: B): A
  /** whether `encode` is monotone in the canonical orders (property 2), as `Range` and `Fold` need */
  def orderPreserving: Boolean = true

  final def encode(w: A): B = target.fromItems(source.items(w).map(encodeItem))
  /** the inverse of `encode` on its image; throws on a word that is not a concatenation of codewords */
  final def decode(w: B): A = source.fromItems(split(w).map(decodeItem))

  /** the codewords a word in the image of `encode` is made of, by running [[peel]] */
  final def split(w: B): Iterator[B] =
    val T = target
    def take(x: B, n: Int): B = T.fromItems(T.items(x).take(n))
    def run(a: Peel.Automaton[B]): Iterator[B] =
      val Peel.Automaton(start, edges, _) = a
      Iterator.unfold(w) { x =>
        if T.isEmpty(x) then None
        else
          var q = start; var n = 0; var rest = x; var accepted = false
          while !accepted do
            require(!T.isEmpty(rest), s"$name: a truncated codeword in ${T.show(w)}")
            val item = T.head(rest)
            rest = T.tail(rest); n += 1
            edges(q).find(_.guard.admits(item)) match
              case Some(Edge(_, Next.Accept)) => accepted = true
              case Some(Edge(_, Next.Go(q2))) => q = q2
              case None => throw IllegalArgumentException(s"$name: no codeword continues with ${T.show(item)} in ${T.show(w)}")
          Some((take(x, n), rest))
      }
    peel match
      case Peel.Width(n) =>
        Iterator.unfold(w) { x =>
          if T.isEmpty(x) then None
          else
            require(T.length(x) >= n, s"$name: a trailing partial codeword in ${T.show(w)}")
            Some((take(x, n), T.drop(x, n)))
        }
      case a @ Peel.Automaton(_, _, _) => run(a)
      case Peel.LengthPrefixed(_, a) => run(a)

  /** a source length hint (in source items, see [[PathRef.known]]) in target items; -1 when the
   *  codewords have different lengths and the target length is therefore not determined */
  def hint(k: Int): Int =
    if k < 0 then -1
    else peel match
      case Peel.Width(n) => k * n
      case Peel.Automaton(_, _, _) | Peel.LengthPrefixed(_, _) => if k == 0 then 0 else -1


/** How to read ONE source item off the front of a target word. */
enum Peel[B]:
  /** every codeword is exactly `n` target items, and every `n` items are a codeword */
  case Width(n: Int)
  /** a deterministic automaton over target items: from `start`, take the edge whose guard admits the
   *  next item, until an `Accept` edge ends the codeword.  `depthBound` is the length of the longest
   *  codeword when the code is finite: the depth a decoder can be unrolled to. */
  case Automaton(start: Int, edges: Vector[Vector[Edge[B]]], depthBound: Option[Int])
  /** a length item `n`, then `n` items: at most `maxBytes` of them.  `decoder` is the same as an
   *  automaton — a length `n` goes to state `n`, "n items remain", and every state counts down — which
   *  `Iteration` and `TailsIntersection` decode with; `TailsUnion` needs no automaton (WordTranslate). */
  case LengthPrefixed(maxBytes: Int, decoder: Automaton[B])

/** `Is(c)` admits exactly the item `c`; `Not(cs)` admits every item except those in `cs`. */
enum Guard[B]:
  case Is(item: B)
  case Not(items: Vector[B])

  def admits(item: B): Boolean = this match
    case Is(c) => c == item
    case Not(cs) => !cs.contains(item)

enum Next:
  case Go(state: Int)
  case Accept

final case class Edge[B](guard: Guard[B], next: Next)


/** A FROZEN, SORTED universe of symbols.  `rank` is a symbol's position in `String` order, which is
 *  what lets an interned code be order-preserving (property 2 above): the process-wide [[Interner]]
 *  numbers symbols in first-seen order and could not.  Built from everything a program and its
 *  inputs mention ([[SymbolTable.collect]]); a symbol outside it — e.g. one produced by a grounded
 *  function — has no codeword, and encoding it fails loudly. */
final class SymbolTable private (val symbols: Vector[String]):
  private val index: Map[String, Int] = symbols.iterator.zipWithIndex.toMap
  def size: Int = symbols.length
  def contains(s: String): Boolean = index.contains(s)
  def rank(s: String): Int =
    index.getOrElse(s, throw new NoSuchElementException(s"symbol \"$s\" is not in the symbol table (${symbols.length} symbols)"))
  def symbol(r: Int): String = symbols(r)
  override def toString: String = symbols.mkString("SymbolTable(", ", ", ")")

object SymbolTable:
  def of(symbols: IterableOnce[String]): SymbolTable = new SymbolTable(symbols.iterator.toVector.distinct.sorted)

  /** every symbol occurring in the program's constants and in the given inputs */
  def collect(p: WProgram[PathValue], envs: WEnv[PathValue]*): SymbolTable =
    val terms = Iterator(p.main) ++ p.routines.valuesIterator.map(_.body)
    val inProgram = terms.flatMap(WSpaces.words)
    val inInputs = envs.iterator.flatMap(e => e.paths.valuesIterator ++ e.spaces.valuesIterator.flatten)
    of((inProgram ++ inInputs).flatMap(_.items))


object Fibonacci:
  /** the Fibonacci codeword of `n` >= 1: the Zeckendorf digits of `n`, least significant (F(2) = 1)
   *  first, then a closing 1.  Zeckendorf digits never contain `11`, so the first `11` ends a codeword:
   *  1 -> 11, 2 -> 011, 3 -> 0011, 4 -> 1011, 5 -> 00011, … */
  def codeword(n: Int): Bits =
    require(n >= 1, s"Fibonacci codes start at 1 (got $n)")
    val fibs = Iterator.iterate((1L, 2L))((a, b) => (b, a + b)).map(_._1).takeWhile(_ <= n).toVector
    val digits = Array.fill(fibs.length)(false)
    var r = n.toLong
    for i <- fibs.indices.reverse do
      if fibs(i) <= r then { digits(i) = true; r -= fibs(i) }
    Bits.fromSeq(digits.iterator ++ Iterator(true))

/** INTERNED SYMBOLS AS FIBONACCI CODEWORDS — Zippy_symbols to Zippy_bits.
 *
 *  The table's `size` symbols get the first `size` Fibonacci codewords, assigned in LEXICOGRAPHIC order
 *  of the codewords so that the code is order-preserving: the `r`-th symbol in `String` order gets the
 *  `r`-th smallest codeword.  (Its interned id is the Fibonacci index of that codeword, see [[id]].)
 *
 *  A codeword ends at its first `11`, so the decoder is a two-state automaton — state 0 "the last bit
 *  was not a 1", state 1 "it was" — and the longest codeword, [[maxBits]], is a real bound on how deep
 *  that automaton can recurse inside one symbol: what the unrolled translation unrolls to. */
final class FibonacciCode(val table: SymbolTable) extends Code[PathValue, Bits]:
  def name = "fibonacci"
  def source = Symbols.alphabet
  def target = Bits.alphabet
  /** `codewords(r)` spells the symbol of rank `r` */
  val codewords: Vector[Bits] = (1 to table.size).map(Fibonacci.codeword).toVector.sorted(using Bits.alphabet.ordering)
  private val rankOf: Map[Bits, Int] = codewords.iterator.zipWithIndex.toMap
  private val indexOf: Map[Bits, Int] = (1 to table.size).iterator.map(n => Fibonacci.codeword(n) -> n).toMap
  /** the length of the longest codeword: no decoder goes deeper than this inside one symbol */
  val maxBits: Int = codewords.iterator.map(_.length).maxOption.getOrElse(0)
  val peel: Peel[Bits] = Peel.Automaton(0, Vector(
      Vector(Edge(Guard.Is(Bits.zero), Next.Go(0)), Edge(Guard.Is(Bits.one), Next.Go(1))),
      Vector(Edge(Guard.Is(Bits.zero), Next.Go(0)), Edge(Guard.Is(Bits.one), Next.Accept))),
    Some(maxBits))
  /** the interned id of a symbol: the `n` whose Fibonacci codeword spells it */
  def id(symbol: String): Int = indexOf(codewords(table.rank(symbol)))
  def encodeItem(item: PathValue): Bits = codewords(table.rank(item.items.head))
  def decodeItem(c: Bits): PathValue =
    PathValue(table.symbol(rankOf.getOrElse(c, throw new NoSuchElementException(s"${Bits.alphabet.show(c)} is not one of the ${table.size} assigned codewords"))) :: Nil)

/** STRING SYMBOLS AS NUL-TERMINATED BYTE STRINGS — Zippy_symbols to Zippy_bytes, with no table.
 *
 *  A symbol is spelled by its characters followed by a 0 byte, so the decoder is a one-state automaton
 *  (0 accepts, anything else continues) and the first byte of a translated path is the first byte of
 *  its first symbol's text.  Characters are encoded as CESU-8 — each UTF-16 unit as its own 1–3 byte
 *  UTF-8 sequence — because that is the UTF-8 variant whose unsigned byte order IS `String.compareTo`
 *  order (plain UTF-8 orders supplementary characters differently); with the 0 terminator below every
 *  other byte, the code is order-preserving.  A symbol containing U+0000 has no codeword.
 *
 *  `maxBytes`, the longest codeword when known (see [[CStringCode.bounded]]), is what unrolling needs. */
final class CStringCode(val maxBytes: Option[Int] = None) extends Code[PathValue, Bytes]:
  def name = "cstring"
  def source = Symbols.alphabet
  def target = Bytes.alphabet
  val peel: Peel[Bytes] = Peel.Automaton(0, Vector(
      Vector(Edge(Guard.Is(Bytes(0)), Next.Accept), Edge(Guard.Not(Vector(Bytes(0))), Next.Go(0)))),
    maxBytes)
  def encodeItem(item: PathValue): Bytes = Bytes.fromInts(CStringCode.cesu8(item.items.head) :+ 0)
  def decodeItem(c: Bytes): PathValue =
    require(c.length >= 1 && c(c.length - 1) == 0, s"not NUL-terminated: $c")
    PathValue(CStringCode.uncesu8(c.toVector.init) :: Nil)

object CStringCode:
  val unbounded: CStringCode = CStringCode()
  /** the code with its longest codeword computed from a symbol table, so that it can be unrolled */
  def bounded(table: SymbolTable): CStringCode =
    CStringCode(Some(table.symbols.iterator.map(cesu8(_).length + 1).maxOption.getOrElse(1)))

  def cesu8(s: String): Vector[Int] =
    require(!s.contains('\u0000'), s"symbol \"$s\" contains U+0000, which is the terminator")
    cesu8Units(s)

  /** each UTF-16 unit of `s` as its own 1–3 byte UTF-8 sequence, U+0000 included */
  def cesu8Units(s: String): Vector[Int] = s.iterator.flatMap { c =>
    val u = c.toInt
    if u < 0x80 then Iterator(u)
    else if u < 0x800 then Iterator(0xC0 | (u >> 6), 0x80 | (u & 0x3F))
    else Iterator(0xE0 | (u >> 12), 0x80 | ((u >> 6) & 0x3F), 0x80 | (u & 0x3F))
  }.toVector

  def uncesu8(bs: Vector[Int]): String =
    val sb = new StringBuilder
    var i = 0
    while i < bs.length do
      val b = bs(i)
      if b < 0x80 then { sb += b.toChar; i += 1 }
      else if (b & 0xE0) == 0xC0 then { sb += (((b & 0x1F) << 6) | (bs(i + 1) & 0x3F)).toChar; i += 2 }
      else { sb += (((b & 0x0F) << 12) | ((bs(i + 1) & 0x3F) << 6) | (bs(i + 2) & 0x3F)).toChar; i += 3 }
    sb.toString

/** a word the code cannot spell: a symbol longer than a [[LengthPrefixCode]] allows, say */
final class NoCodeword(msg: String) extends IllegalArgumentException(msg)

/** SYMBOLS AS LENGTH-PREFIXED BYTE STRINGS — Zippy_symbols to Zippy_bytes, with no table.
 *
 *  A symbol is spelled by one byte holding the length of its spelling, then the spelling: its text as
 *  CESU-8 ([[LengthPrefixCode.Spelling.Text]]), or, for symbols that are decimal integers, the integer's
 *  minimal two's-complement big-endian bytes ([[LengthPrefixCode.Spelling.Integer]] — how PathMap's
 *  OEIS benchmark spells its numbers, `BigInt::to_signed_bytes_be`).
 *
 *  `maxBytes` (1 to 255) bounds a spelling, and it is the size of the code: its decoder has a state per
 *  number of bytes still to read, so every translated `Iteration` decodes with `maxBytes + 1` small
 *  routines.  A symbol spelled longer has no codeword ([[NoCodeword]]); [[LengthPrefixCode.bounded]]
 *  takes the least bound a symbol table needs, under a cap.
 *
 *  Prefix-free (the length says where a codeword ends) and decodable, but not order-preserving: "b"
 *  (length 1) spells below "aa" (length 2), where `String` order has "aa" first.  So `Range` and `Fold`
 *  have no translation under it. */
final class LengthPrefixCode(val maxBytes: Int = 255, val spelling: LengthPrefixCode.Spelling = LengthPrefixCode.Spelling.Text)
    extends Code[PathValue, Bytes]:
  import LengthPrefixCode.Spelling
  require(1 <= maxBytes && maxBytes <= 255, s"a length byte bounds a spelling to 1..255 bytes (got $maxBytes)")
  def name = s"lenprefix$maxBytes"
  def source = Symbols.alphabet
  def target = Bytes.alphabet
  override def orderPreserving = false
  val peel: Peel[Bytes] = Peel.LengthPrefixed(maxBytes, Peel.Automaton(0,
    (Vector(Edge(Guard.Is(Bytes(0)), Next.Accept)) ++ (1 to maxBytes).map(n => Edge(Guard.Is(Bytes(n)), Next.Go(n)))) +:
      (1 to maxBytes).map(k => Vector(Edge(Guard.Not(Vector.empty[Bytes]), if k == 1 then Next.Accept else Next.Go(k - 1)))).toVector,
    Some(maxBytes + 1)))
  def spell(symbol: String): Vector[Int] = spelling match
    case Spelling.Text => CStringCode.cesu8Units(symbol)
    case Spelling.Integer =>
      val n = try BigInt(symbol) catch case _: NumberFormatException => throw NoCodeword(s"$name: \"$symbol\" is not an integer")
      if n.toString != symbol then throw NoCodeword(s"$name: \"$symbol\" is not an integer in canonical form")
      n.toByteArray.iterator.map(_ & 0xff).toVector
  def encodeItem(item: PathValue): Bytes =
    val bs = spell(item.items.head)
    if bs.length > maxBytes then throw NoCodeword(s"$name: \"${item.items.head.take(40)}\" is spelled in ${bs.length} bytes")
    Bytes.fromInts(bs.length +: bs)
  def decodeItem(c: Bytes): PathValue =
    val v = c.toVector
    require(v.nonEmpty && v.head == v.length - 1, s"$name: not one length-prefixed codeword: $c")
    PathValue((spelling match
      case Spelling.Text => CStringCode.uncesu8(v.tail)
      case Spelling.Integer => BigInt(v.tail.map(_.toByte).toArray).toString) :: Nil)

object LengthPrefixCode:
  enum Spelling:
    case Text, Integer

  /** the least bound the table's symbols need, but at most `cap`: a longer symbol has no codeword */
  def bounded(table: SymbolTable, cap: Int = 255, spelling: Spelling = Spelling.Text): LengthPrefixCode =
    val probe = LengthPrefixCode(255, spelling)
    val longest = table.symbols.iterator.map(s => try probe.spell(s).length catch case _: NoCodeword => 0).maxOption.getOrElse(1)
    LengthPrefixCode(longest.max(1).min(cap), spelling)

  /** the bound and spelling the replays use: `-Dzippy.lenprefix.maxBytes` (255) and
   *  `-Dzippy.lenprefix.spelling` (`text` or `integer`) */
  def configured(table: SymbolTable): LengthPrefixCode =
    val cap = sys.props.get("zippy.lenprefix.maxBytes").flatMap(_.toIntOption).getOrElse(255)
    val spelling = sys.props.get("zippy.lenprefix.spelling").map(_.toLowerCase) match
      case Some("integer") => Spelling.Integer
      case _ => Spelling.Text
    bounded(table, cap, spelling)

/** INTERNED SYMBOLS AS FIXED-WIDTH IDS — Zippy_symbols to Zippy_bytes, the high-performance encoding.
 *
 *  A symbol is its table rank as `width` big-endian bytes (4 by default: the interned id as an int).
 *  Fixed width means the decoder needs no automaton at all — one source `Iteration` is `width` nested
 *  byte `Iteration`s — and big-endian ranks of a sorted table are order-preserving. */
final class InternedBytesCode(val table: SymbolTable, val width: Int = 4) extends Code[PathValue, Bytes]:
  require(1 <= width && width <= 4, s"width must be 1..4 bytes (got $width)")
  require(BigInt(table.size) <= BigInt(256).pow(width), s"${table.size} symbols do not fit in $width bytes")
  def name = s"interned$width"
  def source = Symbols.alphabet
  def target = Bytes.alphabet
  val peel: Peel[Bytes] = Peel.Width(width)
  def encodeItem(item: PathValue): Bytes =
    val r = table.rank(item.items.head)
    Bytes.fromInts((width - 1 to 0 by -1).map(i => (r >>> (8 * i)) & 0xff))
  def decodeItem(c: Bytes): PathValue = PathValue(table.symbol(c.toVector.foldLeft(0)((n, b) => (n << 8) | b)) :: Nil)

/** Zippy_bits into Zippy_bytes: a bit is the byte 0 or 1.  Letter-to-letter, so every constructor —
 *  `Iteration` included — translates to itself. */
object BitsAsBytes extends Code[Bits, Bytes]:
  def name = "bits->bytes"
  def source = Bits.alphabet
  def target = Bytes.alphabet
  val peel: Peel[Bytes] = Peel.Width(1)
  def encodeItem(item: Bits): Bytes = Bytes(if item == Bits.one then 1 else 0)
  def decodeItem(c: Bytes): Bits = c(0) match
    case 0 => Bits.zero
    case 1 => Bits.one
    case b => throw IllegalArgumentException(s"byte $b is not the image of a bit")

/** Zippy_bytes into Zippy_bits: a byte is its 8 bits, most significant first (so the unsigned byte
 *  order is preserved).  Fixed width 8: every byte operation that looks at a first item becomes an
 *  8-deep nest of bit operations. */
object BytesAsBits extends Code[Bytes, Bits]:
  def name = "bytes->bits"
  def source = Bytes.alphabet
  def target = Bits.alphabet
  val peel: Peel[Bits] = Peel.Width(8)
  def encodeItem(item: Bytes): Bits =
    val b = item(0)
    Bits.fromSeq((7 to 0 by -1).iterator.map(i => ((b >> i) & 1) == 1))
  def decodeItem(c: Bits): Bytes = Bytes(c.toSeq.foldLeft(0)((n, b) => (n << 1) | (if b then 1 else 0)))

/** Zippy_bits into Zippy_symbols: the two bits are ascribed two symbols, and they are the only symbols
 *  the translated program contains.  `zero` must sort before `one`. */
final class BitsAsSymbols(val zero: String = "0", val one: String = "1") extends Code[Bits, PathValue]:
  require(zero < one, s"the symbol for 0 must sort before the symbol for 1 (\"$zero\", \"$one\")")
  def name = "bits->symbols"
  def source = Bits.alphabet
  def target = Symbols.alphabet
  val peel: Peel[PathValue] = Peel.Width(1)
  def encodeItem(item: Bits): PathValue = PathValue((if item == Bits.one then one else zero) :: Nil)
  def decodeItem(c: PathValue): Bits = c.items match
    case `zero` :: Nil => Bits.zero
    case `one` :: Nil => Bits.one
    case _ => throw IllegalArgumentException(s"${c.show} is not the image of a bit")

/** Zippy_bytes into Zippy_symbols: the 256 bytes are ascribed 256 symbols (two hex digits by default),
 *  and they are the only symbols the translated program contains.  The names must sort like the bytes. */
final class BytesAsSymbols(val names: Vector[String] = Vector.tabulate(256)(b => f"$b%02x")) extends Code[Bytes, PathValue]:
  require(names.length == 256, s"need 256 names (got ${names.length})")
  require(names.iterator.zip(names.iterator.drop(1)).forall(_ < _), "the byte names must be strictly increasing")
  private val byName: Map[String, Int] = names.iterator.zipWithIndex.toMap
  def name = "bytes->symbols"
  def source = Bytes.alphabet
  def target = Symbols.alphabet
  val peel: Peel[PathValue] = Peel.Width(1)
  def encodeItem(item: Bytes): PathValue = PathValue(names(item(0)) :: Nil)
  def decodeItem(c: PathValue): Bytes =
    Bytes(byName.getOrElse(c.items.head, throw IllegalArgumentException(s"${c.show} is not the image of a byte")))
