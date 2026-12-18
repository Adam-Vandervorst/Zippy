package morkl

import java.io.File
import scala.collection.mutable

/** ==PATHMAP'S OEIS BENCHMARK, IN ZIPPY==
 *
 *  PathMap's benches/oeis.rs (github.com/Adam-Vandervorst/PathMap) on the OEIS's stripped file, 375,842
 *  integer sequences.  It spells a number as a length byte and then its two's-complement big-endian
 *  bytes, and a sequence as its numbers' spellings in a row, and times three stages:
 *
 *    build_map  every sequence inserted under the offset byte 0;
 *    drophead   for offsets 1 to 10, the sequences under the offset before with their first number
 *               dropped (`join_k_path_into(n)` below each length byte `n`, then `join_k_path_into(1)`);
 *    query      every offset's sequences that start 1, 2, 3, 5, 8, 13 (a `restrict`).
 *
 *  In Zippy a sequence is a path of numbers, each number a symbol (its decimal text), and with `S` the
 *  sequences:
 *
 *    drophead   D = Wrap(S, "0") \/ Wrap(TailsUnion(S), "1") \/ … \/ Wrap(TailsUnion¹⁰(S), "10")
 *    query      Q = D <| {"0" 1 2 3 5 8 13, …, "10" 1 2 3 5 8 13}          (D an input)
 *
 *  and build_map is what the runners do before the clock starts: insert every path of `S`, which they
 *  time (`inputs_ns`).  Under the length-prefix code with integer spellings (FstRun `--lenprefix-spelling
 *  integer`) the numbers are spelled exactly as oeis.rs spells them, so the translated programs build
 *  and read the same tries; only the offset is spelled `[1][i]` rather than `[i]`.  The translated
 *  `TailsUnion` is oeis.rs's `drop_symbol_head_byte`: one target `TailsUnion` per number length below
 *  the length bytes (WordTranslate).
 *
 *  `Test/runMain morkl.OeisBench <oeis_stripped.txt> <capture dir>` writes the two cases, each with
 *  `eval`'s value, for FstRun to replay on either back-end in any target, and prints oeis.rs's
 *  `count_contents` (the paths under each offset) and the query's count. */
object OeisBench:
  import WSpace.*

  val maxOffset = 10
  val query: List[String] = List("1", "2", "3", "5", "8", "13")

  /** the sequences of the stripped file: `A000001 ,0,1,1,…`, numbers in canonical decimal */
  def sequences(f: File): Set[PathValue] =
    val out = mutable.HashSet.empty[PathValue]
    var lines = 0
    val src = scala.io.Source.fromFile(f, "UTF-8")
    try
      for l <- src.getLines() if !l.startsWith("#") do
        lines += 1
        val fields = l.split(',').iterator.map(_.filterNot(_.isWhitespace))
        val a = fields.next()
        require(a.startsWith("A"), s"not an A-number: $a")
        val numbers = fields.filter(_.nonEmpty).map(n => BigInt(n).toString).toList
        if numbers.nonEmpty then out += PathValue(numbers)
    finally src.close()
    require(lines == 375842, s"$lines sequences: oeis.rs expects 375842")
    out.toSet

  def offset(i: Int): WPath[PathValue] = WPath.Constant(PathValue(i.toString :: Nil))

  /** every offset's sequences: offset `i` holds the sequences with their first `i` numbers dropped */
  def drophead(s: WSpace[PathValue]): WSpace[PathValue] =
    Iterator.iterate(s)(TailsUnion(_)).take(maxOffset + 1).zipWithIndex
      .map((t, i) => Wrap(t, offset(i)): WSpace[PathValue]).reduce(Union(_, _))

  def queries: WSpace[PathValue] = Literal((0 to maxOffset).map(i => PathValue(i.toString :: query)).toSet)

  def main(args: Array[String]): Unit =
    given Alphabet[PathValue] = Symbols.alphabet
    val t0 = System.nanoTime
    val seqs = sequences(File(args(0)))
    val out = File(args(1)); out.mkdirs()
    println(f"[oeis] ${seqs.size}%,d distinct sequences, ${seqs.iterator.map(_.items.length.toLong).sum}%,d numbers " +
            f"(${(System.nanoTime - t0) / 1e9}%.1f s to read)")
    val S = SpaceMention("oeis")
    val M = SpaceMention("layers")
    val pD = WProgram[PathValue](drophead(Mention(S)))
    val eD = WEnv[PathValue](Map.empty, Map(S -> seqs))
    val t1 = System.nanoTime
    val d = WEval.run(pD, eD)
    val tD = System.nanoTime - t1
    val counts = d.groupMapReduce(_.items.head)(_ => 1L)(_ + _)
    println(f"[oeis] drophead: ${d.size}%,d paths, eval ${tD / 1e9}%.1f s; per offset (count_contents) " +
            (0 to maxOffset).map(i => f"${counts.getOrElse(i.toString, 0L)}%,d").mkString(" "))
    val pQ = WProgram[PathValue](Restriction(Mention(M), queries))
    val eQ = WEnv[PathValue](Map.empty, Map(M -> d))
    val t2 = System.nanoTime
    val q = WEval.run(pQ, eQ)
    val tQ = System.nanoTime - t2
    println(f"[oeis] query: ${q.size}%,d paths, eval ${tQ / 1e6}%.1f ms")
    WordsOracle.writeCases(File(out, "cases-oeis.bin"), Seq(
      WordsOracle.Case("oeis/drophead", pD, eD, d, tD),
      WordsOracle.Case("oeis/query", pQ, eQ, q, tQ)))
    println(s"[oeis] cases written to $out")
