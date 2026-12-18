package morkl

import java.io.{BufferedInputStream, BufferedOutputStream, EOFException, File, FileInputStream, FileOutputStream, ObjectInputStream, ObjectOutputStream, PrintWriter}
import java.util.concurrent.atomic.AtomicInteger
import scala.collection.mutable

/** ==THE TRANSLATION ORACLE: EVERY `eval` OF A TEST RUN, THROUGH THE SEVEN TRANSLATIONS==
 *
 *  Off unless the JVM runs with `-Dzippy.words.oracle=<dir>`.  Then every TOP-LEVEL `eval` — the
 *  evaluations nested inside one (iteration bodies, routine calls, fixpoint steps) belong to it and are
 *  not checked separately — is, once it has returned its value `out`, re-expressed as a
 *  `WProgram[PathValue]` and checked:
 *
 *    - the mirror:          `WEval.run(p, e) == out`;
 *    - every translation of WordLanguagesCheck's matrix (`allFromSymbols`): Fibonacci bits (recursive
 *      and unrolled), NUL-terminated bytes (recursive and unrolled), interned 4-byte ids, length-prefixed
 *      bytes (`translate-unordered` where the program has a `Range` or `Fold`),
 *      and onwards bits->bytes, bits->symbols, bytes->bits and bytes->symbols on translated programs —
 *      each square `WEval.run(t.program(p), t.env(e)) == out.map(encode)`.
 *
 *  It must not change what a test observes, so:
 *
 *    - it never throws: every outcome, a crash included, is a recorded verdict;
 *    - it never re-runs a GROUNDED function — several tests count their invocations or make them throw
 *      on purpose — so a program containing one is skipped (WordLanguagesCheck covers grounded
 *      translation with pure functions);
 *    - it reads bindings only through contexts whose lookup is pure: `PathContextMap`/`Overlay` and the
 *      space contexts.  `PathContext.mixed` draws a fresh random value per lookup and is skipped;
 *    - none of the code it runs emits effort events, and on a thread that is counting it runs inside a
 *      region of its own, so no counted region can see it;
 *    - each translated evaluation is budgeted (steps and wall clock), and a program is checked with at
 *      most `perProgram` distinct environments, so a corpus sweep does not turn into a corpus × 13 sweep.
 *
 *  Output, per JVM (sbt forks one per suite), in `<dir>`: `summary-<pid>.tsv` written at exit (verdict
 *  counts per suite and translation, skips by reason), and for every failing or erroring square
 *  `fail-<pid>-<n>.txt` (readable) beside `fail-<pid>-<n>.ser` (the program, environment and routines,
 *  for replay).
 *
 *  Tuning (system properties): `zippy.words.oracle.perProgram` (3), `.maxPaths` (50000: inputs, literals
 *  and result together), `.steps` (20 000 000 per translated evaluation), `.millis` (20 000 per check).
 *
 *  CAPTURE.  `-Dzippy.words.capture=<dir>` (on its own or beside the oracle) records every evaluation
 *  that passes the same filters as a [[Case]] — program, inputs, `eval`'s value and how long `eval`
 *  took — in `<dir>/cases-<pid>.bin`, for back-ends that run out of process (FstBackend.scala), which
 *  replay them with [[readCases]].  Without `zippy.words.oracle` nothing is checked in-process.
 *
 *  The same hook sits at the top of `evalI` and `execZ`, so the workloads of benchmarks that time only
 *  the trie executors are observed too (a top-level evaluation is one not nested in another of the
 *  three). */
object WordsOracle:
  private val dir: Option[File] = sys.props.get("zippy.words.oracle").filter(_.nonEmpty).map(new File(_))
  private val captureDir: Option[File] = sys.props.get("zippy.words.capture").filter(_.nonEmpty).map(new File(_))
  val enabled: Boolean = dir.isDefined || captureDir.isDefined
  private def prop(k: String, d: Long): Long = sys.props.get(s"zippy.words.oracle.$k").flatMap(_.toLongOption).getOrElse(d)
  private val perProgram = prop("perProgram", 3)
  private val maxPaths = prop("maxPaths", 50000)
  private val steps = prop("steps", 20000000L)
  private val millis = prop("millis", 20000)

  private val depth = ThreadLocal.withInitial[Int](() => 0)

  /** `eval`'s hook: compute `run`, then check it if this is a top-level evaluation */
  def observed(s: Space, pc: PathContext, sc: SpaceContext, rc: PartialFunction[RoutinePtr, Routine])(run: => SpaceValue): SpaceValue =
    observe(s, pc, () => sc, rc, "eval")(run)(identity)

  /** the same hook at the top of `evalI` and `execZ` (the benchmarks time those alone), whose inputs and
   *  value are tries; they are read as sets only when the evaluation is observed */
  def observedTrie(s: Space, pc: PathContext, ic: Map[SpaceMention, ITrie], rc: PartialFunction[RoutinePtr, Routine],
                   executor: String)(run: => ITrie): ITrie =
    val sc = new SpaceContext:
      override def resolve(sm: SpaceMention): SpaceValue =
        ic.getOrElse(sm, throw RuntimeException(s"$sm space mention not resolved")).toSpaceValue
    observe(s, pc, () => sc, rc, executor)(run)(_.toSpaceValue)

  private def observe[A](s: Space, pc: PathContext, sc: () => SpaceContext, rc: PartialFunction[RoutinePtr, Routine],
                         executor: String)(run: => A)(value: A => SpaceValue): A =
    val d = depth.get
    depth.set(d + 1)
    val t0 = System.nanoTime
    val out = try run finally depth.set(d)
    val nanos = System.nanoTime - t0
    if d == 0 then
      depth.set(1)
      try
        def go(): Unit = check(s, pc, sc(), rc, value(out), nanos, executor)
        if EffortSink.isCounting then EffortSink.count(go()) else go()
      catch case t: Throwable => Stats.of(suite()).note("oracle-crash", t.getClass.getSimpleName)
      finally depth.set(0)
    out

  // ---- bookkeeping --------------------------------------------------------------------------------

  /** verdict counts for one suite: square -> verdict -> n, and skip reason -> n */
  private final class Stats:
    val squares = mutable.LinkedHashMap.empty[String, mutable.Map[String, Long]]
    val notes = mutable.LinkedHashMap.empty[String, Long]
    var nanos = 0L
    def verdict(square: String, v: String): Unit = synchronized {
      val m = squares.getOrElseUpdate(square, mutable.LinkedHashMap.empty)
      m(v) = m.getOrElse(v, 0L) + 1
    }
    def note(kind: String, detail: String = ""): Unit = synchronized {
      val k = if detail.isEmpty then kind else s"$kind:$detail"
      notes(k) = notes.getOrElse(k, 0L) + 1
    }

  private object Stats:
    private val bySuite = mutable.LinkedHashMap.empty[String, Stats]
    def of(suite: String): Stats = synchronized(bySuite.getOrElseUpdate(suite, Stats()))
    def all: Seq[(String, Stats)] = synchronized(bySuite.toVector)

  private val failures = AtomicInteger(0)
  private val seen = mutable.HashSet.empty[Int]
  private val perProgramSeen = mutable.HashMap.empty[Int, Int]

  private lazy val pid: Long = ProcessHandle.current.pid
  private lazy val register: Unit =
    dir.foreach(_.mkdirs())
    captureDir.foreach(_.mkdirs())
    Runtime.getRuntime.addShutdownHook(Thread(() => { writeSummary(); closeCapture() }))

  private val suiteCache = new java.util.concurrent.ConcurrentHashMap[String, java.lang.Boolean]()
  /** the munit suite on the stack — sbt forks one JVM per suite, scala-cli runs several in one */
  private def suite(): String =
    def isSuite(n: String): Boolean = suiteCache.computeIfAbsent(n, _ =>
      try
        var c: Class[?] = Class.forName(n, false, getClass.getClassLoader)
        var found = false
        while c != null && !found do { found = c.getName == "munit.FunSuite"; c = c.getSuperclass }
        java.lang.Boolean.valueOf(found)
      catch case _: Throwable => java.lang.Boolean.FALSE).booleanValue
    Thread.currentThread.getStackTrace.iterator.map(_.getClassName.takeWhile(_ != '$'))
      .find(n => n.startsWith("morkl.") && isSuite(n)).getOrElse("(no suite)")

  private def writeSummary(): Unit = (dir orElse captureDir).foreach { d =>
    val w = PrintWriter(File(d, s"summary-$pid.tsv"), "UTF-8")
    try
      for (suite, st) <- Stats.all do
        st.synchronized {
          w.println(s"$suite\tseconds\t${st.nanos / 1000000000.0}")
          for (k, n) <- st.notes do w.println(s"$suite\tnote\t$k\t$n")
          for (sq, m) <- st.squares; (v, n) <- m do w.println(s"$suite\tsquare\t$sq\t$v\t$n")
        }
    finally w.close()
  }

  // ---- capture ------------------------------------------------------------------------------------

  /** one recorded top-level evaluation: `executor` (`eval`, `evalI` or `execZ`) of `program` under `env`
   *  returned `out` in `evalNanos`.  The UID is the one the class had before `executor` was added, so
   *  earlier captures still read (with `executor` null, meaning `eval`). */
  @SerialVersionUID(-4659177220836045888L)
  final case class Case(suite: String, program: WProgram[PathValue], env: WEnv[PathValue], out: Set[PathValue], evalNanos: Long,
                        executor: String = "eval")

  private var sink: ObjectOutputStream = null
  private def capture(c: Case): Unit = synchronized {
    if sink == null then
      sink = ObjectOutputStream(BufferedOutputStream(FileOutputStream(File(captureDir.get, s"cases-$pid.bin")), 1 << 20))
    sink.writeObject(c)
    sink.reset()                  // no back-references: each case reads on its own, memory stays flat
  }
  private def closeCapture(): Unit = synchronized { if sink != null then { sink.close(); sink = null } }

  /** `s` under its contexts as a [[Case]] of `suite`, evaluated now with `eval` — the cases a test run
   *  would capture, built outside one (CornerstoneFst.scala); `Left` is why it cannot be one */
  def caseOf(suite: String, s: Space, pc: PathContext, sc: SpaceContext, rc: PartialFunction[RoutinePtr, Routine]): Either[String, Case] =
    try
      val t0 = System.nanoTime
      val out = eval(s)(using pc, sc, rc)
      val nanos = System.nanoTime - t0
      val (p, env) = program(s, pc, sc, rc, out, Long.MaxValue)
      Right(Case(suite, p, env, out.paths, nanos))
    catch case k: Skip => Left(k.reason)

  /** `cs` in the capture format [[readCases]] reads */
  def writeCases(f: File, cs: IterableOnce[Case]): Unit =
    val o = ObjectOutputStream(BufferedOutputStream(FileOutputStream(f), 1 << 20))
    try cs.iterator.foreach { c => o.writeObject(c); o.reset() } finally o.close()

  /** the cases one capture file holds, in the order they were recorded (a truncated tail is dropped) */
  def readCases(f: File): Iterator[Case] =
    val in =
      try ObjectInputStream(BufferedInputStream(FileInputStream(f), 1 << 20))
      catch case _: EOFException => return Iterator.empty   // a JVM that captured nothing
    def next(): Option[Case] =
      try Some(in.readObject().asInstanceOf[Case])
      catch case _: EOFException | _: java.io.StreamCorruptedException | _: java.io.OptionalDataException =>
        in.close()
        None
    Iterator.continually(next()).takeWhile(_.isDefined).map(_.get)

  // ---- the check ----------------------------------------------------------------------------------

  private final class Skip(val reason: String) extends Exception(reason, null, false, false)

  private def check(s: Space, pc: PathContext, sc: SpaceContext, rc: PartialFunction[RoutinePtr, Routine], out: SpaceValue,
                    evalNanos: Long, executor: String): Unit =
    register
    val st = Stats.of(suite())
    val t0 = System.nanoTime
    st.note("observed")
    try
      val (p, env) = program(s, pc, sc, rc, out)
      val key = (p, env).hashCode
      val programKey = p.hashCode
      val fresh = synchronized {
        if !seen.add(key) then false
        else
          val n = perProgramSeen.getOrElse(programKey, 0)
          perProgramSeen(programKey) = n + 1
          n < perProgram
      }
      if !fresh then throw Skip("repeat")
      st.note("checked")
      if captureDir.isDefined then capture(Case(suite(), p, env, out.paths, evalNanos, executor))
      if dir.isDefined then squares(st, s, p, env, out, t0 + millis * 1000000L)
    catch case k: Skip => st.note("skip", k.reason)
    finally st.synchronized { st.nanos += System.nanoTime - t0 }

  /** the program as a `WProgram[PathValue]` with every routine it can reach, and its inputs */
  private def program(s: Space, pc: PathContext, sc: SpaceContext, rc: PartialFunction[RoutinePtr, Routine],
                      out: SpaceValue, limit: Long = maxPaths): (WProgram[PathValue], WEnv[PathValue]) =
    val main = Symbols.fromSpace(s)
    val routines = mutable.LinkedHashMap.empty[RoutinePtr, WRoutine[PathValue]]
    val todo = mutable.Queue.from(calls(main))
    while todo.nonEmpty do
      val rp = todo.dequeue()
      if !routines.contains(rp) then
        if !rc.isDefinedAt(rp) then throw Skip("undefined-routine")
        val r = Symbols.fromRoutine(rc(rp))
        routines(rp) = r
        todo ++= calls(r.body)
    if (Iterator(main) ++ routines.valuesIterator.map(_.body)).exists(grounded) then throw Skip("grounded")
    val (refs, ms) = WSpaces.free(main)
    val env = WEnv(refs.iterator.map(r => r -> pathOf(pc, r).getOrElse(throw Skip("unbound"))).toMap,
                   ms.iterator.map(m => m -> spaceOf(sc, m).getOrElse(throw Skip("unbound")).paths).toMap)
    val size = out.paths.size.toLong + env.spaces.valuesIterator.map(_.size.toLong).sum +
      (Iterator(main) ++ routines.valuesIterator.map(_.body)).map(WSpaces.words(_).size.toLong).sum
    if size > limit then throw Skip("large")
    (WProgram(main, routines.toMap), env)

  private def calls(s: WSpace[PathValue]): Iterator[RoutinePtr] =
    (s match { case WSpace.Call(r, _, _) => Iterator(r); case _ => Iterator.empty }) ++
      WSpaces.children(s).iterator.flatMap(calls) ++
      WSpaces.pathsOf(s).iterator.flatMap(pathCalls)
  private def pathCalls(p: WPath[PathValue]): Iterator[RoutinePtr] = p match
    case WPath.Concat(l, r) => pathCalls(l) ++ pathCalls(r)
    case WPath.GroundedPP(q, _) => pathCalls(q)
    case WPath.GroundedSP(x, _) => calls(x)
    case _ => Iterator.empty

  private def grounded(s: WSpace[PathValue]): Boolean =
    def path(p: WPath[PathValue]): Boolean = p match
      case WPath.GroundedPP(_, _) | WPath.GroundedSP(_, _) => true
      case WPath.Concat(l, r) => path(l) || path(r)
      case _ => false
    s match
      case WSpace.GroundedPS(_, _) | WSpace.GroundedSS(_, _) => true
      case _ => WSpaces.pathsOf(s).exists(path) || WSpaces.children(s).exists(grounded)

  /** a binding, read without side effects; `PathContext.mixed` and any other context whose lookup
   *  may not be pure is refused */
  private def pathOf(pc: PathContext, pr: PathRef): Option[PathValue] = pc match
    case PathContextMap(m) => m.get(pr)
    case PathContextOverlay(parent, k, v) => if k == pr then Some(v) else pathOf(parent, pr)
    case c if c.getClass == classOf[PathContext] => None
    case _ => throw Skip("opaque-context")
  /** every space context in the tree has a pure lookup (`SpaceContext.constant` is a map read) */
  private def spaceOf(sc: SpaceContext, sm: SpaceMention): Option[SpaceValue] = sc match
    case SpaceContextMap(m) => m.get(sm)
    case SpaceContextOverlay(parent, k, v) => if k == sm then Some(v) else spaceOf(parent, sm)
    case c if c.getClass == classOf[SpaceContext] => None
    case c => try Some(c.resolve(sm)) catch case _: Throwable => None

  /** the mirror and the twelve squares of WordLanguagesCheck.allFromSymbols */
  private def squares(st: Stats, s: Space,
                      p: WProgram[PathValue], e: WEnv[PathValue], out: SpaceValue, deadline: Long): Unit =
    def budget[A](body: => A): A = WEval.budgeted(steps, deadline)(body)

    val mirror = attempt(budget(WEval.run(p, e)(using Symbols.alphabet)))
    mirror match
      case Right(v) if v == out.paths => st.verdict("mirror", "pass")
      case Right(v) => st.verdict("mirror", "FAIL"); fail(st, "mirror", s, e, p, out.paths.map(_.show), v.map(_.show))
      case Left(why) => st.verdict("mirror", why); if why.startsWith("error-") then fail(st, "mirror", s, e, p, out.paths.map(_.show), Set(lastError.get))

    /** one square: `None` when the translation itself could not be built */
    def square[A, B](name: String, t: Translate[A, B], src: WProgram[A], se: WEnv[A], want: Set[B]): Option[(WProgram[B], WEnv[B], Set[B])] =
      attempt((t.program(src), t.env(se))) match
        case Left(why) =>
          st.verdict(name, s"translate-$why")
          if why.startsWith("error-") then fail(st, s"$name (translating)", s, e, p, want.map(t.code.target.show), Set(lastError.get))
          None
        case Right((tp, te)) =>
          attempt(budget(WEval.run(tp, te)(using t.code.target))) match
            case Right(got) if got == want => st.verdict(name, "pass")
            case Right(got) =>
              st.verdict(name, "FAIL")
              fail(st, name, s, e, p, want.map(t.code.target.show), got.map(t.code.target.show))
            case Left(why) =>
              st.verdict(name, why)
              if why.startsWith("error-") then fail(st, name, s, e, p, want.map(t.code.target.show), Set(lastError.get))
          Some((tp, te, want))

    val table = SymbolTable.collect(p, e)
    val fib = FibonacciCode(table)
    val want0 = out.paths
    val bits = square("fibonacci", Translate(fib), p, e, want0.map(fib.encode))
    square("fibonacci-unrolled", Translate(fib, unroll = true), p, e, want0.map(fib.encode))
    val cstr = CStringCode.unbounded
    val bytes = square("cstring", Translate(cstr), p, e, want0.map(cstr.encode))
    square("cstring-unrolled", Translate(CStringCode.bounded(table), unroll = true), p, e, want0.map(cstr.encode))
    val i4 = InternedBytesCode(table)
    val ids = square("interned4", Translate(i4), p, e, want0.map(i4.encode))
    val lp = LengthPrefixCode.configured(table)
    attempt(want0.map(lp.encode)) match
      case Right(want) => square("lenprefix", Translate(lp), p, e, want)
      case Left(why) => st.verdict("lenprefix", s"translate-$why")
    for (bp, be, bw) <- bits do
      val bb = square("bits->bytes(fibonacci)", Translate.bitsToBytes, bp, be, bw.map(BitsAsBytes.encode))
      val toSym = BitsAsSymbols()
      square("bits->symbols(fibonacci)", Translate(toSym), bp, be, bw.map(toSym.encode))
      for (yp, ye, yw) <- bb do
        val names = BytesAsSymbols()
        square("bytes->symbols(bits->bytes(fibonacci))", Translate(names), yp, ye, yw.map(names.encode))
    for (cp, ce, cw) <- bytes do
      square("bytes->bits(cstring)", Translate.bytesToBits, cp, ce, cw.map(BytesAsBits.encode))
      val names = BytesAsSymbols()
      square("bytes->symbols(cstring)", Translate(names), cp, ce, cw.map(names.encode))
    for (ip, ie, iw) <- ids do
      square("bytes->bits(interned4)", Translate.bytesToBits, ip, ie, iw.map(BytesAsBits.encode))

  /** the last unexpected exception on this thread, for the record an `error-` verdict writes */
  private val lastError = ThreadLocal.withInitial[String](() => "")

  /** a value, or the verdict that stands in for it.  Budget, stack and out-of-table are expected
   *  outcomes; anything else is an `error-` verdict and is recorded like a failing square. */
  private def attempt[A](body: => A): Either[String, A] =
    try Right(body)
    catch
      case _: WEval.OutOfBudget => Left("budget")
      case _: StackOverflowError => Left("stack")
      case e: NoSuchElementException if e.getMessage != null && e.getMessage.contains("symbol table") => Left("out-of-table")
      case _: Translate.Unordered => Left("unordered")
      case _: NoCodeword => Left("no-codeword")
      case t: Throwable =>
        lastError.set(s"exception: ${t.getClass.getName}: ${t.getMessage}")
        Left(s"error-${t.getClass.getSimpleName}")

  private def fail(st: Stats, square: String, s: Space, e: WEnv[PathValue], p: WProgram[PathValue],
                   want: Set[String], got: Set[String]): Unit = dir.foreach { d =>
    val n = failures.incrementAndGet()
    def few(v: Set[String]) = v.toVector.sorted.take(40).mkString("{", ", ", if v.size > 40 then s", … ${v.size} in all}" else "}")
    val w = PrintWriter(File(d, s"fail-$pid-$n.txt"), "UTF-8")
    try
      w.println(s"suite\t${suite()}\nsquare\t$square")
      w.println(s"program\t${s.show}")
      for r <- p.routines.values do w.println(s"routine\t${Symbols.toRoutine(r).show.replace('\n', ' ')}")
      for (k, v) <- e.paths do w.println(s"path\t${k.s}\t${v.show}")
      for (k, v) <- e.spaces do w.println(s"space\t${k.s}\t${few(v.map(_.show))}")
      w.println(s"want\t${few(want)}\ngot\t${few(got)}\nmissing\t${few(want -- got)}\nextra\t${few(got -- want)}")
    finally w.close()
    try
      val o = ObjectOutputStream(FileOutputStream(File(d, s"fail-$pid-$n.ser")))
      try o.writeObject((s, e.paths, e.spaces.map((k, v) => k -> SpaceValue(v)), p.routines.values.map(Symbols.toRoutine).toVector))
      finally o.close()
    catch case _: Throwable => st.note("unserializable-failure")
  }
