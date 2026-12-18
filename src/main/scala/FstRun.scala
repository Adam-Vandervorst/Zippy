package morkl

import java.io.{File, PrintWriter}
import java.util.concurrent.{Executors, TimeUnit}
import java.util.concurrent.atomic.{AtomicInteger, AtomicLong}
import scala.collection.mutable
import scala.concurrent.{Await, ExecutionContext, Future}
import scala.concurrent.duration.Duration

/** ==EVERY CAPTURED EVALUATION, ON A COMPILED BACK-END, IN EVERY DIALECT==
 *
 *  `runMain morkl.FstRun <capture dir> <work dir> [options]` replays the cases a test run captured
 *  (`-Dzippy.words.capture`, WordsOracle.scala) on a compiled back-end: the OpenFst one
 *  (FstBackend.scala, `--backend fst`, the default) or the PathMap one (PathMapBackend.scala,
 *  `--backend pm`, which runs the targets whose alphabet fits in a byte).  Each case
 *  runs as thirteen TARGETS: Zippy_symbols directly, and the twelve translations of WordsOracle's
 *  matrix — Fibonacci bits (recursive and unrolled), NUL-terminated, interned and length-prefixed bytes, and the
 *  onward bits->bytes, bits->symbols, bytes->bits and bytes->symbols translations — each compared
 *  with `eval`'s own value, encoded.  So every dialect is exercised on every program the suite runs.
 *
 *  Cases are processed in chunks: translate and transpile (in parallel), group the jobs by program
 *  into batches of distinct programs, compile every batch, run every binary, decode and compare.
 *
 *  Options:
 *    --backend fst|pm|plan  the back-end (fst); `plan` interprets each job's Plan with `execT` instead
 *    --seconds N       with `plan`, how long a job may run (600)
 *    --targets a,b,…   a subset of the targets (default: all)
 *    --suites REGEX    only cases recorded by matching suites
 *    --executors REGEX only cases recorded by matching executors (`eval`, `evalI`, `execZ`)
 *    --every N         only every N-th of those cases (a sample)
 *    --lenprefix-max N the `lenprefix` target's bound on a spelling, in bytes (255; the least the
 *                      case's symbols need, up to N); --lenprefix-spelling text|integer (text)
 *    --from N          skip the first N of them (to resume a run; cases keep their numbers)
 *    --chunk N         cases per chunk (20000)          --batch N   programs per binary (250)
 *    --jobs N          parallel compilers/runners (cores - 2)
 *    --reps N          evaluations per job; best, mean and standard deviation reported (1)
 *    --jvm N           also time `eval` and `evalI` on each case, best of N (0: off)
 *    --runner ARGS     options passed to every runner (e.g. "--crosscheck", "--lib", "--millis 60000")
 *    --opt FLAG        the optimization level of the generated code (-O2; `-On` is rustc's opt-level n)
 *    --keep x          keep each batch's source, data and binary
 *
 *  Output in the work directory: `results.tsv` (one row per job: suite, target, verdict, sizes and
 *  times; the `cpp_*` columns are the compiled back-end's, whichever it is), `summary.tsv` (verdict counts per suite and target), `batches.tsv` (per binary: programs,
 *  jobs, code size, compile and run seconds) and `fail-<n>.txt` for the first failures of each
 *  target. */
object FstRun:
  import FstBackend.*

  val allTargets: Vector[String] = Vector(
    "symbols", "fibonacci", "fibonacci-unrolled", "cstring", "cstring-unrolled", "interned4", "lenprefix",
    "bits->bytes(fibonacci)", "bits->symbols(fibonacci)", "bytes->symbols(bits->bytes(fibonacci))",
    "bytes->bits(cstring)", "bytes->symbols(cstring)", "bytes->bits(interned4)")

  /** a back-end FstRun drives: how a program is transpiled, the language of its batches, and where
   *  their compiler is */
  final case class Backend(name: String, transpile: [W] => (WProgram[W], WEnv[W], Labels[W]) => Transpiled[W],
                           lang: Lang, locate: () => Either[String, Toolchain])
  object Backend:
    val fst: Backend = Backend("fst", [W] => (p: WProgram[W], e: WEnv[W], l: Labels[W]) => FstBackend.transpile(p, e, l),
                               FstBackend.Cpp, () => FstBackend.Runtime.locate())
    val pm: Backend = Backend("pm", [W] => (p: WProgram[W], e: WEnv[W], l: Labels[W]) => PathMapBackend.transpile(p, e, l),
                              PathMapBackend.Rust, () => PathMapBackend.Runtime.locate())
    /** no compiler: each job's [[Plan]] interpreted by `execT` ([[interpret]]), which validates the
     *  front end the compiled back-ends share */
    val plan: Backend = Backend("plan", [W] => (p: WProgram[W], e: WEnv[W], l: Labels[W]) =>
                                  Transpiled[W]("", Vector.empty, Vector.empty, _ => Array.empty, ""),
                                FstBackend.Cpp, () => Right(null))
    def named(s: String): Backend = s match
      case "fst" | "cpp" => fst
      case "pm" | "rust" | "pathmap" => pm
      case "plan" | "execT" => plan
      case other => throw IllegalArgumentException(s"no back-end $other (fst, pm, plan)")

  /** a job evaluated by `execT` on its plan, within `seconds` (a run past them is abandoned, `budget`) */
  def interpret(j: Planned[?], seconds: Long): Outcome =
    val result = new java.util.concurrent.atomic.AtomicReference[Outcome](null)
    val t = new Thread(null, () => result.set(
      try
        val (sp, se, label) = FstBackend.asSymbols(j.program.asInstanceOf[WProgram[Any]], j.job.env.asInstanceOf[WEnv[Any]],
                                                   j.job.labels.asInstanceOf[Labels[Any]])
        val plan = FstBackend.plan(sp)
        val t0 = System.nanoTime
        val v = Plan.run(plan, se)
        val ns = System.nanoTime - t0
        val ps = v.paths.toArray.map(_.items.iterator.map(label).toArray)
        java.util.Arrays.sort(ps, (a: Array[Int], b: Array[Int]) => java.util.Arrays.compare(a, b))
        Outcome.Value(ps.toVector, ns, ns, 0, ns.toDouble, 0)
      catch
        case u: Unsupported => Outcome.Failed("compile-unsupported", u.getMessage)
        case _: StackOverflowError => Outcome.Failed("stack", "")
        case e: Throwable => Outcome.Failed(e.getClass.getSimpleName, String.valueOf(e.getMessage).take(200))
    ), "execT", 1L << 30)
    t.setDaemon(true)
    t.start()
    t.join(seconds * 1000)
    Option(result.get).getOrElse(Outcome.Failed("budget", s"over $seconds s"))

  /** one job with what it must produce, and the program (in the target's dialect) it was transpiled from */
  final case class Planned[W](suite: String, executor: String, target: String, job: Job[W], want: Set[W], evalNanos: Long, caseNo: Long,
                              program: WProgram[W])

  /** whether the generic pass runs on a case's symbol-level program before the translations
   *  (`-Dzippy.translate.simplify=false` turns it off, for an A/B) */
  val simplifyFirst: Boolean = sys.props.get("zippy.translate.simplify").forall(_ != "false")

  /** the jobs of one case, or the verdicts of the targets that could not be built */
  def plan(c: WordsOracle.Case, caseNo: Long, targets: Set[String], reps: Int, nextId: () => Long,
           backend: Backend = Backend.fst): (Vector[Planned[?]], Vector[(String, String)]) =
    val jobs = Vector.newBuilder[Planned[?]]
    val refused = Vector.newBuilder[(String, String)]
    def attempt[A](target: String)(body: => A): Option[A] =
      try Some(body)
      catch
        case u: Unsupported => refused += target -> "unsupported"; None
        case _: Translate.Unordered => refused += target -> "translate-unordered"; None
        case _: NoCodeword => refused += target -> "translate-no-codeword"; None
        case e: NoSuchElementException if e.getMessage != null && e.getMessage.contains("symbol table") => refused += target -> "translate-out-of-table"; None
        case _: StackOverflowError => refused += target -> "translate-stack"; None
        case t: Throwable => refused += target -> s"translate-error-${t.getClass.getSimpleName}"; None
    def add[W](target: String, p: WProgram[W], e: WEnv[W], want: Set[W], labels: Labels[W]): Unit =
      if targets(target) then
        attempt(target)(backend.transpile(p, e, labels)).foreach { t =>
          jobs += Planned(c.suite, Option(c.executor).getOrElse("eval"), target, Job(nextId(), t, e, labels, reps), want, c.evalNanos, caseNo, p)
        }
    /** a translation, and its value; `None` if it cannot be built */
    def via[A, B](target: String, t: Translate[A, B], p: WProgram[A], e: WEnv[A], want: Set[A]): Option[(WProgram[B], WEnv[B], Set[B])] =
      attempt(target)((t.program(p), t.env(e), want.map(t.code.encode)))

    val p0 = c.program; val e = c.env; val out = c.out
    add("symbols", p0, e, out, Labels.symbolsFor(p0, e))
    val table = SymbolTable.collect(p0, e)
    // the generic pass at the symbol level, before the translations lower a symbol to several bytes or
    // bits (Plan.simplifyProgram): there a head is one item, and a consumer drops one
    val p = if simplifyFirst then (try Plan.simplifyProgram(p0) catch case _: Exception | _: StackOverflowError => p0) else p0
    val fib = FibonacciCode(table)
    val needBits = Set("fibonacci", "bits->bytes(fibonacci)", "bits->symbols(fibonacci)", "bytes->symbols(bits->bytes(fibonacci))").exists(targets)
    val bits = if needBits then via("fibonacci", Translate(fib), p, e, out) else None
    bits.foreach((bp, be, bw) => add("fibonacci", bp, be, bw, Labels.bits))
    if targets("fibonacci-unrolled") then
      via("fibonacci-unrolled", Translate(fib, unroll = true), p, e, out).foreach((bp, be, bw) => add("fibonacci-unrolled", bp, be, bw, Labels.bits))
    val needCstr = Set("cstring", "bytes->bits(cstring)", "bytes->symbols(cstring)").exists(targets)
    val cstr = if needCstr then via("cstring", Translate(CStringCode.unbounded), p, e, out) else None
    cstr.foreach((yp, ye, yw) => add("cstring", yp, ye, yw, Labels.bytes))
    if targets("cstring-unrolled") then
      via("cstring-unrolled", Translate(CStringCode.bounded(table), unroll = true), p, e, out).foreach((yp, ye, yw) => add("cstring-unrolled", yp, ye, yw, Labels.bytes))
    val needI4 = Set("interned4", "bytes->bits(interned4)").exists(targets)
    val ids = if needI4 then via("interned4", Translate(InternedBytesCode(table)), p, e, out) else None
    ids.foreach((ip, ie, iw) => add("interned4", ip, ie, iw, Labels.bytes))
    if targets("lenprefix") then
      via("lenprefix", Translate(LengthPrefixCode.configured(table)), p, e, out).foreach((lp, le, lw) => add("lenprefix", lp, le, lw, Labels.bytes))
    for (bp, be, bw) <- bits do
      if Set("bits->bytes(fibonacci)", "bytes->symbols(bits->bytes(fibonacci))").exists(targets) then
        for (yp, ye, yw) <- via("bits->bytes(fibonacci)", Translate.bitsToBytes, bp, be, bw) do
          add("bits->bytes(fibonacci)", yp, ye, yw, Labels.bytes)
          if targets("bytes->symbols(bits->bytes(fibonacci))") then
            val names = BytesAsSymbols()
            for (sp, se, sw) <- via("bytes->symbols(bits->bytes(fibonacci))", Translate(names), yp, ye, yw) do
              add("bytes->symbols(bits->bytes(fibonacci))", sp, se, sw, Labels.symbolsFor(sp, se))
      if targets("bits->symbols(fibonacci)") then
        for (sp, se, sw) <- via("bits->symbols(fibonacci)", Translate(BitsAsSymbols()), bp, be, bw) do
          add("bits->symbols(fibonacci)", sp, se, sw, Labels.symbolsFor(sp, se))
    for (yp, ye, yw) <- cstr do
      if targets("bytes->bits(cstring)") then
        for (xp, xe, xw) <- via("bytes->bits(cstring)", Translate.bytesToBits, yp, ye, yw) do add("bytes->bits(cstring)", xp, xe, xw, Labels.bits)
      if targets("bytes->symbols(cstring)") then
        for (sp, se, sw) <- via("bytes->symbols(cstring)", Translate(BytesAsSymbols()), yp, ye, yw) do
          add("bytes->symbols(cstring)", sp, se, sw, Labels.symbolsFor(sp, se))
    for (ip, ie, iw) <- ids do
      if targets("bytes->bits(interned4)") then
        for (xp, xe, xw) <- via("bytes->bits(interned4)", Translate.bytesToBits, ip, ie, iw) do add("bytes->bits(interned4)", xp, xe, xw, Labels.bits)
    (jobs.result(), refused.result())

  // ---- bookkeeping --------------------------------------------------------------------------------

  private final class Summary:
    private val counts = mutable.TreeMap.empty[(String, String, String), Long]
    def apply(suite: String, target: String, verdict: String, n: Long = 1): Unit = synchronized {
      counts((suite, target, verdict)) = counts.getOrElse((suite, target, verdict), 0L) + n
    }
    def write(f: File): Unit = synchronized {
      val w = PrintWriter(f, "UTF-8")
      try for ((s, t, v), n) <- counts do w.println(s"$s\t$t\t$v\t$n") finally w.close()
    }
    def byTarget: Map[String, Map[String, Long]] = synchronized {
      counts.toVector.groupMapReduce(_._1._2)(x => Map(x._1._3 -> x._2))((a, b) => (a.keySet ++ b.keySet).map(k => k -> (a.getOrElse(k, 0L) + b.getOrElse(k, 0L))).toMap)
    }

  def main(args: Array[String]): Unit =
    val captureDir = new File(args(0))
    val work = new File(args(1))
    val opts = args.drop(2).grouped(2).map(a => a(0) -> (if a.length > 1 then a(1) else "")).toMap
    val targets = opts.get("--targets").map(_.split(',').toSet).getOrElse(allTargets.toSet)
    val suites = opts.get("--suites").map(_.r)
    val chunk = opts.get("--chunk").map(_.toInt).getOrElse(20000)
    val perBatch = opts.get("--batch").map(_.toInt).getOrElse(250)
    val parallel = opts.get("--jobs").map(_.toInt).getOrElse(math.max(1, java.lang.Runtime.getRuntime.availableProcessors - 2))
    val reps = opts.get("--reps").map(_.toInt).getOrElse(1)
    val jvmReps = opts.get("--jvm").map(_.toInt).getOrElse(0)
    val keep = opts.contains("--keep")
    val opt = opts.getOrElse("--opt", "-O2")
    val runnerOpts = opts.get("--runner").map(_.split(' ').filter(_.nonEmpty).toSeq).getOrElse(Nil)
    val backend = Backend.named(opts.getOrElse("--backend", "fst"))
    opts.get("--lenprefix-max").foreach(n => System.setProperty("zippy.lenprefix.maxBytes", n))
    opts.get("--lenprefix-spelling").foreach(sp => System.setProperty("zippy.lenprefix.spelling", sp))
    val tag = s"[${backend.name}]"
    val rt = backend.locate().fold(m => { System.err.println(m); sys.exit(2) }, identity)
    val interpretSeconds = opts.get("--seconds").map(_.toLong).getOrElse(600L)
    work.mkdirs()

    val pool = Executors.newFixedThreadPool(parallel)
    given ExecutionContext = ExecutionContext.fromExecutor(pool)
    val summary = Summary()
    val ids = AtomicLong(0)
    val failures = mutable.Map.empty[String, Int]
    val results = PrintWriter(File(work, "results.tsv"), "UTF-8")
    results.println("case\tsuite\texecutor\ttarget\tverdict\tpaths\tcaptured_ns\tcpp_first_ns\tcpp_best_ns\tstates\tjvm_eval_ns\tjvm_evalI_ns\tjvm_execZ_ns\tcpp_mean_ns\tcpp_sd_ns\tinputs_ns")
    val batchLog = PrintWriter(File(work, "batches.tsv"), "UTF-8")
    batchLog.println("batch\tprograms\tjobs\tcode_bytes\tcompile_s\trun_s")
    val t0 = System.nanoTime
    var caseNo = 0L
    var batchNo = 0

    val files = Option(captureDir.listFiles).getOrElse(Array.empty[File]).filter(_.getName.matches("cases-.*\\.bin")).sortBy(_.getName)
    val every = opts.get("--every").map(_.toLong).getOrElse(1L)
    // resume a run: skip the first N cases (numbered as before)
    val from = opts.get("--from").map(_.toLong).getOrElse(0L)
    caseNo = from
    val executors = opts.get("--executors").map(_.r)
    val cases = files.iterator.flatMap(WordsOracle.readCases).filter(c => suites.forall(_.findFirstIn(c.suite).isDefined))
      .filter(c => executors.forall(_.matches(Option(c.executor).getOrElse("eval"))))
      .zipWithIndex.collect { case (c, i) if i % every == 0 => c }.drop(from.toInt)
    try for group <- cases.grouped(chunk) do
      val base = caseNo
      caseNo += group.size
      // plan: translate and transpile in parallel
      val planned = Await.result(Future.traverse(group.zipWithIndex) { (c, i) =>
        Future {
          val (js, refused) = plan(c, base + i, targets, reps, () => ids.incrementAndGet(), backend)
          refused.foreach((t, v) => summary(c.suite, t, v))
          js
        }
      }, Duration.Inf).flatten
      val jvmTimes: Map[Long, (Long, Long, Long)] =
        if jvmReps <= 0 then Map.empty
        else group.zipWithIndex.map((c, i) => (base + i) -> jvmTime(c, jvmReps)).toMap
      // batch: distinct programs per binary, jobs following their program
      val byCode = planned.groupBy(_.job.t.code).values.toVector.sortBy(-_.size)
      val batches = mutable.ArrayBuffer.empty[(FstBackend.Batch, Vector[Planned[?]])]
      var cur = FstBackend.Batch(work, f"b$batchNo%05d", backend.lang); var curJobs = Vector.newBuilder[Planned[?]]
      def close(): Unit =
        if cur.size > 0 then
          batches += cur -> curJobs.result()
          batchNo += 1
          cur = FstBackend.Batch(work, f"b$batchNo%05d", backend.lang); curJobs = Vector.newBuilder[Planned[?]]
      for js <- byCode do
        for j <- js do                     // a program with many or large jobs spans several binaries
          cur.add(j.job)
          curJobs += j
          if cur.size >= 3000 || cur.dataSize > (256L << 20) then close()
        if cur.programCount >= perBatch || cur.codeSize > 2_000_000 then close()
      close()
      // compile, run and compare, each batch on its own: outcomes are dropped as soon as they are judged
      Await.result(Future.traverse(batches.toVector) { (b, js) =>
        Future {
          b.write()
          val c0 = System.nanoTime
          val compiled = if backend == Backend.plan then None else b.compile(rt, opt)
          val c1 = System.nanoTime
          val got: Map[Long, Outcome] = if backend == Backend.plan then { b.dat.delete(); b.src.delete(); js.map(j => j.job.id -> interpret(j, interpretSeconds)).toMap } else compiled match
            case Some(err) =>
              val w = PrintWriter(File(work, s"${b.name}.compile.txt"), "UTF-8"); try w.print(err) finally w.close()
              val kind = if err.startsWith("compilation timed out") then "compile-timeout" else "compile-error"
              js.map(j => j.job.id -> Outcome.Failed(kind, "")).toMap
            case None =>
              val r = b.run(runnerOpts)
              if !keep then { b.bin.delete(); b.src.delete(); b.dat.delete() }
              r
          val lines = js.map { j =>
            val o = got.get(j.job.id)
            val verdict = o match
              case None => "missing"
              case Some(Outcome.Failed(k, _)) if k.startsWith("compile-") => k
              case Some(Outcome.Failed(k, _)) => if k == "budget" || k == "stack" || k == "crash" then k else s"error-$k"
              case Some(v: Outcome.Value) => if agrees(v, j) then "pass" else "FAIL"
            summary(j.suite, j.target, verdict)
            if verdict == "FAIL" || verdict.startsWith("error-") || verdict.startsWith("compile-") || verdict == "crash" || verdict == "missing" then
              val n = failures.synchronized { val k = failures.getOrElse(j.target, 0) + 1; failures(j.target) = k; k }
              if n <= 20 then writeFailure(work, j, o)
            val (paths, first, best, states, mean, sd, inputs) = o match
              case Some(v: Outcome.Value) =>
                (v.paths.size.toString, v.firstNanos.toString, v.bestNanos.toString, v.work.toString, f"${v.meanNanos}%.0f", f"${v.sdNanos}%.0f",
                 v.inputsNanos.toString)
              case _ => ("", "", "", "", "", "", "")
            val (je, ji, jz) = jvmTimes.get(j.caseNo).map((a, b, z) => (a.toString, b.toString, z.toString)).getOrElse(("", "", ""))
            s"${j.caseNo}\t${j.suite}\t${j.executor}\t${j.target}\t$verdict\t$paths\t${j.evalNanos}\t$first\t$best\t$states\t$je\t$ji\t$jz\t$mean\t$sd\t$inputs"
          }
          results.synchronized {
            lines.foreach(results.println)
            batchLog.println(f"${b.name}\t${b.programCount}\t${b.size}\t${b.codeSize}\t${(c1 - c0) / 1e9}%.3f\t${(System.nanoTime - c1) / 1e9}%.3f")
          }
        }
      }, Duration.Inf)
      results.flush()
      summary.write(File(work, "summary.tsv"))
      val secs = (System.nanoTime - t0) / 1e9
      println(f"$tag $caseNo cases, ${ids.get} jobs, $batchNo batches, $secs%.0f s")
      for (t, vs) <- summary.byTarget.toVector.sortBy(_._1) do
        println(s"$tag   $t: ${vs.toVector.sortBy(-_._2).map((v, n) => s"$v=$n").mkString(" ")}")
    finally
      results.close()
      batchLog.close()
      pool.shutdown()
      pool.awaitTermination(1, TimeUnit.MINUTES)

  /** the runner's paths are the wanted set: compared in label space against the encoded set in the
   *  canonical order the runner emits, falling back to comparing decoded sets */
  private def agrees(v: Outcome.Value, j: Planned[?]): Boolean =
    val lab = j.job.labels.asInstanceOf[Labels[Any]]
    val want = j.want.asInstanceOf[Set[Any]]
    v.paths.size == want.size && {
      val enc = want.iterator.map(lab.encode).toArray
      java.util.Arrays.sort(enc, (a: Array[Int], b: Array[Int]) => java.util.Arrays.compare(a, b))
      enc.indices.forall(i => java.util.Arrays.equals(enc(i), v.paths(i))) ||
        v.paths.iterator.map(lab.decode).toSet == want
    }

  private def writeFailure(work: File, j: Planned[?], o: Option[Outcome]): Unit =
    val f = File(work, s"fail-${j.target.replaceAll("[^A-Za-z0-9]+", "_")}-${j.job.id}.txt")
    val w = PrintWriter(f, "UTF-8")
    try
      w.println(s"suite\t${j.suite}\ntarget\t${j.target}\ncase\t${j.caseNo}")
      w.println(s"outcome\t${o.map {
        case Outcome.Failed(k, m) => s"$k: $m"
        case v: Outcome.Value => s"${v.paths.size} paths"
      }.getOrElse("none")}")
      o match
        case Some(v: Outcome.Value) =>
          val lab = j.job.labels.asInstanceOf[Labels[Any]]
          val got = v.paths.map(lab.decode).toSet
          val want = j.want.asInstanceOf[Set[Any]]
          def few(s: Set[Any]) = s.take(30).map(_.toString).toVector.sorted.mkString("{", ", ", if s.size > 30 then s", … ${s.size}}" else "}")
          w.println(s"missing\t${few(want -- got)}\nextra\t${few(got -- want)}")
        case _ => ()
      w.println(s"refs\t${j.job.t.refs.map(_.s).mkString(" ")}\nmentions\t${j.job.t.mentions.map(_.s).mkString(" ")}")
      w.println("graph")
      w.println(j.job.t.graph)
      w.println("code")
      w.println(j.job.t.code)
    finally w.close()

  /** best-of-`n` wall clock of `eval`, `evalI` and `execZ` on a case's program (after one warm-up each);
   *  -1 for an executor that fails on it */
  def jvmTime(c: WordsOracle.Case, n: Int): (Long, Long, Long) =
    try
      val s = Symbols.toSpace(c.program.main)
      val routines = c.program.routines.map((k, r) => k -> Symbols.toRoutine(r))
      given pc: PathContext = PathContextMap(c.env.paths)
      given sc: SpaceContext = SpaceContextMap(c.env.spaces.map((k, v) => k -> SpaceValue(v)))
      given rc: PartialFunction[RoutinePtr, Routine] = routines
      given ic: Map[SpaceMention, ITrie] = c.env.spaces.map((k, v) => k -> ITrie.fromSpaceValue(SpaceValue(v)))
      def best(f: => Any): Long =
        try
          f
          (1 to n).map { _ => val t = System.nanoTime; f; System.nanoTime - t }.min
        catch case _: Throwable => -1L
      (best(eval(s)), best(evalI(s)), best(execZ(s)))
    catch case _: Throwable => (-1L, -1L, -1L)
