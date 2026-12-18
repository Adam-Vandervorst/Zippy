package morkl

import java.io.{File, PrintWriter}
import java.nio.file.Files
import morkl.Syntax.{*, given}
import scala.collection.mutable
import scala.language.implicitConversions

/** ==THE CORNERSTONES ON THE COMPILED BACK-ENDS==
 *
 *  `Test/runMain morkl.CornerstoneFst <out dir> [seconds] [--backend fst|pm]` writes
 *
 *    - `<out>/code/<stone>/NN-<target>.{zippy,graph,cc|rs,dat}`: each of EquivPipelineTest's seven
 *      cornerstones, exactly as the pipeline runs it, and MORKL's scc, in each of FstRun's thirteen
 *      targets — the program in that target's dialect, the optimized operation graph it is compiled
 *      from, the C++ or Rust (one standalone translation unit or crate, `main` included) and the inputs
 *      it reads — plus `<out>/code/index.tsv` (one row per file: sizes, loops, materializations);
 *    - `<out>/capture/cases-cornerstones.bin`: each stone at the pipeline's size and at larger sizes, as
 *      `WordsOracle.Case`s whose suite is `<stone>/<size>`, for `FstRun` to time on every executor.
 *
 *  The programs are EquivPipelineTest's (and CornerstoneTypes'), and scc is MORKL.scala's with a
 *  deterministic pivot (see [[sccLeast]]); the larger sizes keep each program and grow its inputs, so
 *  most of them share the instance's code. */
object CornerstoneFst:
  import Space.*

  final case class Stone(name: String, size: String, program: Space, sc: SpaceContext = SpaceContextMap(Map.empty),
                         rc: PartialFunction[RoutinePtr, Routine] = PartialFunction.empty)

  val about: Map[String, String] = Map(
    "aunt" -> "the aunts of every person in a family (AuntQuery), one routine body over two input spaces",
    "datalog-sn" -> "semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty",
    "gol" -> "one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range",
    "puzzle15" -> "one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines",
    "temperature" -> "a spatial range query: two prefix restrictions of a bit-coded world, unioned",
    "nqueens" -> "all n-queens placements: k nested iterations calling `aoe` (the attacked squares)",
    "puzzle3-full" -> "the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion",
    "scc" -> "strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets")

  // ---- the stones -----------------------------------------------------------------------------------

  private def ctx(ms: (String, SpaceValue)*): SpaceContext = SpaceContextMap(ms.map((k, v) => SpaceMention(k) -> v).toMap)

  def aunt(size: String, family: SpaceValue, people: SpaceValue): Stone =
    Stone("aunt", size, Routines.aunt_query_routine.body, ctx("family" -> family, "people" -> people))

  /** `n` people in AuntQuery.context's relations: after the first four, each has a father and a mother
   *  among the forty born just before them */
  def genealogy(n: Int, seed: Int): (SpaceValue, SpaceValue) =
    val r = scala.util.Random(seed)
    val female = Vector.tabulate(n)(i => if i < 4 then i % 2 == 1 else r.nextBoolean())
    val facts = mutable.ArrayBuffer.empty[String]
    for i <- 0 until n do
      facts += s"${if female(i) then "female" else "male"}.p$i"
      facts += s"person.p$i"
      if i >= 4 then
        val window = (math.max(0, i - 40) until i).toVector
        for parent <- Seq(window.filterNot(female), window.filter(female)) if parent.nonEmpty do
          val q = parent(r.nextInt(parent.size))
          facts += s"parent.p$q.p$i"; facts += s"child.p$i.p$q"
    (SpaceValue(facts.map(Syntax.parse).toSet), SpaceValue((0 until n).map(i => Syntax.parse(s"p$i")).toSet))

  def join(r: Space, s: Space): Space = r.iter(P"n", S"nbs", P"n" x \/(s <| S"nbs"))
  val snTC: Routine = Routine(RoutinePtr("sn_tc"), Vector.empty, Vector("e", "all", "delta").map(SpaceMention(_)),
    S"all" \/ Space.Call(RoutinePtr("sn_tc"), Vector.empty,
      Vector(S"e", S"all" \/ (join(S"delta", S"e") \ S"all"), join(S"delta", S"e") \ S"all")))
  def datalog(size: String, edges: Iterable[(Int, Int)]): Stone =
    val e = Mention(SpaceMention("edges"))
    Stone("datalog-sn", size, Space.Call(RoutinePtr("sn_tc"), Vector.empty, Vector(e, e, e)),
          ctx("edges" -> SpaceValue(edges.map((a, b) => PathValue(List(a.toString, b.toString))).toSet)), Syntax.mod(snTC))

  def gol(size: String, live: Set[(Int, Int)]): Stone =
    Stone("gol", size, Space.Call(RoutinePtr("nextStep"), Vector(), Vector(Mention(SpaceMention("field")))),
          ctx("field" -> GoL.field(live)), GoL.rulesFor(live).defs)
  def soup(side: Int, seed: Int): Set[(Int, Int)] =
    val r = scala.util.Random(seed)
    (for x <- 0 until side; y <- 0 until side if r.nextInt(3) == 0 yield (x, y)).toSet

  val fifteen: Sliding.Puzzle = Sliding.puzzle(4, 4)
  def puzzle15(size: String, frontier: Set[PathValue]): Stone =
    Stone("puzzle15", size, fifteen.expandStep(Mention(SpaceMention("frontier"))), ctx("frontier" -> SpaceValue(frontier)), fifteen.defs)
  /** the boards exactly `d` moves from the solved one */
  def layer(d: Int): Set[PathValue] =
    var seen = Set(fifteen.initial); var cur = Set(fifteen.initial)
    for _ <- 1 to d do
      val next = eval(fifteen.expandStep(Literal(SpaceValue(cur))))(using rc = fifteen.defs).paths -- seen
      seen ++= next; cur = next
    cur

  /** MORKL.scala's `scc` (forward-backward reachability, the `scc` test of class Routines) with the
   *  least remaining node as its pivot — `Range(nodes, 1, 2)` — where the test `sample`s one at random:
   *  a grounded function, which neither compiled back-end runs, and whose pick depends on a JVM hash
   *  set's order.  Each component of two or more nodes is listed under its least node, as `v.w` for
   *  every other member `w`.  `reachable` is the test's: a union-saturating self-call, which `lower`
   *  turns into a Fixpoint; `scc` stays a recursive routine. */
  val sccLeast: Routine = R"scc"(S"fwd", S"bwd", S"nodes") :=
    Space.Range(S"nodes", 1, 2).iter(P"v", S"_", {
      val pred: Space = R"reachable"(S"fwd", S"nodes", sP"v")
      val desc: Space = R"reachable"(S"bwd", S"nodes", sP"v")
      (P"v" x ((pred /\ desc) \ sP"v")) \/
        R"scc"(S"fwd", S"bwd", pred \ desc) \/
        R"scc"(S"fwd", S"bwd", desc \ pred) \/
        R"scc"(S"fwd", S"bwd", (S"nodes" \ pred) \ desc)
    })
  /** the test's call: the edges, their transpose and every node, from one `edge.<from>.<to>` space */
  def scc(size: String, edges: Iterable[(String, String)]): Stone =
    val g = S"g"
    val transpose = g("edge").iter(P"x", S"r", S"r".iter(P"y", S"_", Singleton(P"y" x P"x")))
    val nodes = g("edge").iter(P"fwd", S"_1", sP"fwd") \/ transpose.iter(P"bwd", S"_2", sP"bwd")
    Stone("scc", size, R"scc"(g("edge"), transpose, nodes),
          ctx("g" -> SpaceValue(edges.map((a, b) => PathValue(List("edge", a, b))).toSet)), Syntax.mod(sccLeast, Routines.reachable_routine))
  /** the test's graph g3: {a}, {b}, {c}, {d}, {x, y, z} and the 5-cycle {s, t, u, v, w} */
  val g3: Vector[(String, String)] = Vector("a" -> "b", "a" -> "d", "d" -> "c", "x" -> "y", "y" -> "x", "x" -> "z", "z" -> "y",
    "s" -> "t", "t" -> "u", "u" -> "v", "v" -> "w", "w" -> "s")
  /** `k` cycles of `n` nodes, each cycle's first node pointing into the next cycle */
  def cycles(k: Int, n: Int): Vector[(String, String)] =
    (for c <- 0 until k; i <- 0 until n yield (s"c${c}n$i", s"c${c}n${(i + 1) % n}")).toVector ++
      (for c <- 0 until k - 1 yield (s"c${c}n0", s"c${c + 1}n${n / 2}"))
  def randomGraph(n: Int, m: Int, seed: Int): Vector[(String, String)] =
    val r = scala.util.Random(seed)
    Vector.fill(m)((s"n${r.nextInt(n)}", s"n${r.nextInt(n)}")).distinct

  /** `cells` cells of a `bits`-bit world, the first and last quarter of it queried */
  def temperature(size: String, bits: Int, seed: Int): Stone =
    val rr = scala.util.Random(seed)
    val n = 1 << bits
    val cells = (0 until n).map(i => PathValue(NOAA.bits(i, bits) :+ Vector("VC", "C", "N", "W", "VW")(rr.nextInt(5)))).toSet
    temperatureQuery(size, SpaceValue(cells), NOAA.interval(0, n / 4, bits), NOAA.interval(3 * n / 4, n, bits))
  def temperatureQuery(size: String, world: SpaceValue, lo: SpaceValue, hi: SpaceValue): Stone =
    val w = Mention(SpaceMention("world"))
    Stone("temperature", size, Union(Restriction(w, Literal(lo)), Restriction(w, Literal(hi))), ctx("world" -> world))

  def nqueens(n: Int): Stone =
    val b = NQueens.board(n)
    Stone("nqueens", s"n=$n", b.program, rc = b.defs)

  /** as EquivPipelineTest.puzzleFixpoint: the solved board closed under one expansion, calls inlined */
  def puzzleFull(rows: Int, cols: Int): Stone =
    val p = Sliding.puzzle(rows, cols)
    val rec = SpaceMention("reach")
    val step = Space.Fixpoint(Space.Singleton(Path.Constant(p.initial)), rec, Space.Union(Space.Mention(rec), p.expandStep(Space.Mention(rec))))
    val (lowered, residual) = lowerCalls(Routine(RoutinePtr("main"), Vector.empty, Vector.empty, step), p.defs)
    require(residual.isEmpty, s"puzzle${rows * cols - 1}-full: unexpected residual ${residual.keys}")
    Stone("puzzle3-full", s"${rows}x$cols", lowered)

  /** the seven, as EquivPipelineTest runs them */
  def instances: Vector[Stone] = Vector(
    Stone("aunt", "pipeline", Routines.aunt_query_routine.body, AuntQuery.context),
    datalog("pipeline", Seq(0 -> 1, 1 -> 2, 2 -> 3)),
    gol("pipeline", Set((1, 0), (1, 1), (1, 2))),
    puzzle15("pipeline", Set(fifteen.initial)),
    temperature("pipeline", 4, 12),
    { val s = nqueens(4); s.copy(size = "pipeline") },
    { val s = puzzleFull(2, 2); s.copy(size = "pipeline") },
    scc("g3", g3))

  /** the same programs on larger inputs (each built only when asked for) */
  def larger: Vector[() => Stone] = Vector(
    () => { val (f, p) = genealogy(200, 1); aunt("200 people", f, p) },
    () => { val (f, p) = genealogy(1000, 2); aunt("1000 people", f, p) },
    () => datalog("chain 32", (0 until 31).map(i => i -> (i + 1))),
    () => { val r = scala.util.Random(3); datalog("random 64/96", Seq.fill(96)(r.nextInt(64) -> r.nextInt(64)).distinct) },
    () => gol("glider", Set((1, 0), (2, 1), (0, 2), (1, 2), (2, 2))),
    () => gol("soup 8x8", soup(8, 4)),
    () => gol("soup 16x16", soup(16, 5)),
    () => puzzle15("layer 4", layer(4)),
    () => puzzle15("layer 8", layer(8)),
    () => temperature("256 cells", 8, 12),
    () => temperature("4096 cells", 12, 12),
    () => NOAA.file.map(f => temperatureQuery("NOAA slice", NOAA.worldBin(NOAA.load(f.getPath)),
                                             NOAA.interval(0, 15, 6), NOAA.interval(48, 63, 6)))
             .getOrElse(throw RuntimeException("noaa_slice.txt not found")),
    () => nqueens(6),
    () => nqueens(8),
    () => puzzleFull(2, 3),
    () => puzzleFull(2, 4),
    () => scc("cycles 8x8", cycles(8, 8)),
    () => scc("random 64/128", randomGraph(64, 128, 7)),
    () => scc("random 256/384", randomGraph(256, 384, 8)))

  // ---- output -----------------------------------------------------------------------------------------

  def slug(target: String): String =
    f"${FstRun.allTargets.indexOf(target) + 1}%02d-" + target.replace("->", "-to-").replace("(", "-of-").replace(")", "")

  private def alphabet(dialect: String): Alphabet[Any] = (dialect match
    case "bits" => Bits.alphabet
    case "bytes" => Bytes.alphabet
    case _ => Symbols.alphabet).asInstanceOf[Alphabet[Any]]

  private def write(f: File, s: String): Unit = { f.getParentFile.mkdirs(); Files.writeString(f.toPath, s) }

  /** the case of `s`, or why there is none; `eval` stopped after `seconds` */
  def caseOf(s: Stone, seconds: Int): Either[String, WordsOracle.Case] =
    val box = new java.util.concurrent.atomic.AtomicReference[Either[String, WordsOracle.Case]](null)
    val t = new Thread(() => {
      box.set(try WordsOracle.caseOf(s"${s.name}/${s.size}", s.program, PathContextMap(Map.empty), s.sc, s.rc)
              catch case e: Throwable => Left(s"${e.getClass.getSimpleName}: ${e.getMessage}"))
      ()
    })
    t.setDaemon(true); t.start(); t.join(seconds * 1000L)
    Option(box.get).getOrElse(Left(s"eval took over $seconds s"))

  /** the files of one stone's instance in every target, and their index rows */
  def dump(c: WordsOracle.Case, name: String, dir: File, ids: () => Long, backend: FstRun.Backend = FstRun.Backend.fst): Vector[String] =
    val rust = backend.lang == PathMapBackend.Rust
    val (planned, refused) = FstRun.plan(c, 0, FstRun.allTargets.toSet, 1, ids, backend)
    val rows = planned.sortBy(j => FstRun.allTargets.indexOf(j.target)).map { j =>
      val sl = slug(j.target)
      val t = j.job.t
      val dialect = j.job.labels.dialect
      given A: Alphabet[Any] = alphabet(dialect)
      val p = j.program.asInstanceOf[WProgram[Any]]
      val env = j.job.env.asInstanceOf[WEnv[Any]]
      val zippy = new StringBuilder
      zippy ++= s"# cornerstone $name, target ${j.target} ($dialect dialect)\n# ${about(name)}\n\n"
      for r <- p.routines.values.toVector.sortBy(_.name.s) do zippy ++= WSpaces.show(r) ++= "\n\n"
      zippy ++= s"main = ${WSpaces.show(p.main)}\n\n"
      for (m, v) <- env.spaces.toVector.sortBy(_._1.s) do zippy ++= s"# S\"${m.s}\": ${v.size} paths\n"
      for (r, w) <- env.paths.toVector.sortBy(_._1.s) do zippy ++= s"# P\"${r.s}\" = ${A.show(w)}\n"
      zippy ++= s"# value: ${j.want.size} paths\n"
      write(File(dir, s"$sl.zippy"), zippy.toString)

      val b = FstBackend.Batch(dir, sl, backend.lang)
      b.add(j.job)
      b.write()
      def few(n: Int) = s"$n paths"
      val header = new StringBuilder
      header ++= s"// cornerstone $name: ${about(name)}\n"
      header ++= s"// target ${j.target} ($dialect dialect), compiled from the optimized graph in $sl.graph; program key ${t.key}\n"
      header ++= s"// constants and literals are in the code; inputs, bound by position from $sl.dat " +
        s"(`C <id> <program> <repetitions>`, then R/M lines, `E`):\n"
      for (r, i) <- t.refs.zipWithIndex do header ++= s"//   R[$i] = P\"${r.s}\"\n"
      for (m, i) <- t.mentions.zipWithIndex do header ++= s"//   M[$i] = S\"${m.s}\", ${few(env.spaces(m).size)}\n"
      header ++= s"// value: ${j.want.size} paths\n"
      if rust then
        header ++= s"// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$$ZIPPY_PM/libzippy_pm.rlib " +
          s"-L dependency=$$ZIPPY_PM/deps $sl.rs -o $sl\n"
        header ++= s"// run:   ./$sl $sl.dat [--counts | --check]\n\n"
      else
        header ++= s"// build: c++ -std=c++17 -O2 -I<repo>/cpp $sl.cc -L$$ZIPPY_FST -lzippy_fst -Wl,-rpath,$$ZIPPY_FST -o $sl\n"
        header ++= s"// run:   ./$sl $sl.dat [--crosscheck | --lib | --counts]\n\n"
      val src = Files.readString(b.src.toPath)
      write(b.src, header.toString + src)
      write(File(dir, s"$sl.graph"), s"# cornerstone $name, target ${j.target}: the optimized operation graph of each compiled routine\n${t.graph}")
      val code = t.code
      def count(re: String) = re.r.findAllMatchIn(code).size
      val (fns, loops, mats, consts, lits) =
        if rust then (count("(?m)^fn r\\d+\\("), count("for h\\d+ in |loop \\{|while !"), count("(?m)^ *let (mut )?s\\d+ = "),
                      "b\"[^\"]*\"".r.findAllIn(code.linesIterator.filterNot(_.startsWith("static L")).mkString("\n")).toSet.size,
                      count("(?m)^static L\\d+:"))
        else (count("(?m)^static zf::S r\\d+\\(.*\\{$"), count("for \\(|while \\("), count("zf::mat\\(|\\.done\\(\\)|st\\.(unwrap|range|take|heads)\\("),
              count("(?m)^static const zf::Path K\\d+"), count("(?m)^static zf::S L\\d+"))
      Seq(name, j.target, dialect, sl, code.linesIterator.size, code.length, fns, loops, mats,
          t.graph.linesIterator.count(l => !l.startsWith("==")), consts, lits, t.mentions.size, j.want.size, t.key).mkString("\t")
    }
    rows ++ refused.map((t, v) => s"$name\t$t\t\t\t\t\t\t\t\t\t\t\t\trefused: $v")

  def main(args: Array[String]): Unit =
    FstBackend.keepGraphs = true
    val out = File(args(0))
    val seconds = args.lift(1).flatMap(_.toIntOption).getOrElse(120)
    val backend = FstRun.Backend.named(args.sliding(2).collectFirst { case Array("--backend", b) => b }.getOrElse("fst"))
    val ids = java.util.concurrent.atomic.AtomicLong(0)
    val cases = mutable.ArrayBuffer.empty[WordsOracle.Case]
    val index = mutable.ArrayBuffer("stone\ttarget\tdialect\tfile\tlines\tbytes\troutine_fns\tloops\tmaterializations\tgraph_nodes\tconsts\tliterals\tmentions\tvalue_paths\tkey")
    for s <- instances do
      caseOf(s, seconds) match
        case Left(why) => println(s"[cornerstones] ${s.name}/${s.size}: no case ($why)")
        case Right(c) =>
          println(f"[cornerstones] ${s.name}/${s.size}: ${c.out.size} paths, eval ${c.evalNanos / 1e6}%.2f ms")
          cases += c
          index ++= dump(c, s.name, File(out, s"code/${s.name}"), () => ids.incrementAndGet(), backend)
    write(File(out, "code/index.tsv"), index.mkString("", "\n", "\n"))
    for mk <- larger do
      val s = try Right(mk()) catch case e: Throwable => Left(e.toString)
      s match
        case Left(why) => println(s"[cornerstones] a larger stone could not be built: $why")
        case Right(s) =>
          caseOf(s, seconds) match
            case Left(why) => println(s"[cornerstones] ${s.name}/${s.size}: no case ($why)")
            case Right(c) =>
              println(f"[cornerstones] ${s.name}/${s.size}: ${c.out.size} paths, ${c.env.spaces.values.map(_.size).sum} input paths, eval ${c.evalNanos / 1e6}%.2f ms")
              cases += c
    File(out, "capture").mkdirs()
    WordsOracle.writeCases(File(out, "capture/cases-cornerstones.bin"), cases)
    println(s"[cornerstones] ${cases.size} cases written")
    sys.exit(0)
