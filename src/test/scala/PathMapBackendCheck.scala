package morkl

import munit.FunSuite
import scala.util.Random
import scala.concurrent.duration.Duration
import java.nio.file.Files
import FstBackend.{Job, Labels, Outcome, Unsupported, decode, runJobs}
import PathMapBackend.*

/** The PathMap back-end (PathMapBackend.scala, rust/) against the reference evaluator, in all three
 *  dialects.
 *
 *  Needs the runtime built (`$ZIPPY_PM`, see rust/Cargo.toml) and `rustc`; without them every test is
 *  skipped by `assume`, saying which is missing.  The whole-suite run — every `eval` of every test,
 *  in every target that fits in a byte — is FstRun.scala's (`--backend pm`); this suite checks native
 *  programs of each dialect, the routine programs with the self-call short-cut, and that no value
 *  has a path to no value (the runner's `--check`). */
class PathMapBackendCheck extends FunSuite:
  override val munitTimeout = Duration(60, "min")
  import WSpace.*
  import WordGen.*

  private lazy val runtime: Either[String, Runtime] = Runtime.locate()
  private def rt(): Runtime =
    assume(runtime.isRight, runtime.left.getOrElse(""))
    runtime.toOption.get
  private lazy val work = Files.createTempDirectory("zippy-pm").toFile

  /** one dialect's random programs as jobs, with the value WEval gives each */
  private def random[W](n: Int, seed: Long, word: Random => W, depth: Int, labels: (WProgram[W], WEnv[W]) => Labels[W],
                        first: Long)(using A: Alphabet[W]): Vector[(Job[W], Set[W])] =
    val r = new Random(seed)
    Vector.tabulate(n) { i =>
      val p = WProgram(randProg(depth, Vector("x", "y"), Vector("p"), word, r))
      val e = randEnv(p, word, r)
      val l = labels(p, e)
      (Job(first + i, transpile(p, e, l), e, l), WEval.run(p, e))
    }

  private def check(label: String, jobs: Seq[(Job[?], Set[?])], options: Seq[String] = Nil): Unit =
    val got = runJobs(work, label.replaceAll("[^A-Za-z0-9]+", "_"), jobs.map(_._1), rt(), "--check" +: options)
      .fold(err => fail(s"$label: the batch does not compile:\n${err.take(4000)}"), identity)
    var inhabited = 0
    for (j, want) <- jobs do
      val v = decode(got.getOrElse(j.id, Outcome.Failed("missing", "")), j.labels.asInstanceOf[Labels[Any]])
      v match
        case Left(why) => fail(s"$label: job ${j.id} failed: $why\n${j.t.code}")
        case Right(have) =>
          if have != want then
            fail(s"$label: job ${j.id} disagrees\n  want ${want.take(20)}\n  got  ${have.take(20)}\n${j.t.code}")
          if have.nonEmpty then inhabited += 1
    System.out.println(s"PM: $label: ${jobs.size} programs agree, $inhabited inhabited")
    assert(inhabited >= jobs.size * 4 / 10, s"$label: only $inhabited of ${jobs.size} results are inhabited")

  private def everyDialect(n: Int): Seq[(Job[?], Set[?])] =
    random(n, 1, symTerm, 4, Labels.symbolsFor, 0)(using Symbols.alphabet) ++
      random(n, 2, bitTerm, 4, (_, _) => Labels.bits, n)(using Bits.alphabet) ++
      random(n, 3, byteTerm, 3, (_, _) => Labels.bytes, 2 * n)(using Bytes.alphabet)

  test("random programs of every dialect: the PathMap back-end agrees with WEval") {
    check("random programs", everyDialect(300))
  }

  test("deeper random byte programs agree too") {
    check("deeper bytes", random(300, 4, byteTerm, 4, (_, _) => Labels.bytes, 0)(using Bytes.alphabet))
  }

  test("without tabling (--no-memo) the values are the same: tabling is an optimisation, not semantics") {
    check("no-memo", everyDialect(120), Seq("--no-memo"))
  }

  test("routines, the self-call short-cut, folds and Fixpoint, in every target that fits in a byte") {
    var id = 0L
    val programs = handWritten.filterNot(_._1.startsWith("grounded"))
    val jobs = for
      (what, p, e) <- programs
      out = WEval.run(p, e)(using Symbols.alphabet)
      pl <- FstRun.plan(WordsOracle.Case(what, p, e, out, 0), 0, FstRun.allTargets.toSet, 1, () => { id += 1; id },
                        FstRun.Backend.pm)._1
    yield (pl.job, pl.want)
    assert(jobs.size >= programs.size * 12, s"${jobs.size} jobs for ${programs.size} programs")
    check("hand-written", jobs)
    check("hand-written, untabled", jobs, Seq("--no-memo"))
  }

  test("loops outlined into functions of their own (here: every loop past a function's 40th line) give the same values") {
    val before = outlineLines
    outlineLines = 40
    try
      var id = 0L
      val jobs = for
        (what, p, e) <- handWritten.filterNot(_._1.startsWith("grounded"))
        out = WEval.run(p, e)(using Symbols.alphabet)
        pl <- FstRun.plan(WordsOracle.Case(what, p, e, out, 0), 0, Set("symbols", "cstring", "bytes->bits(cstring)"), 1,
                          () => { id += 1; id }, FstRun.Backend.pm)._1
      yield (pl.job, pl.want)
      assert(jobs.exists(_._1.t.code.contains("fn f")), "nothing was outlined")
      check("outlined", jobs ++ random(120, 5, byteTerm, 4, (_, _) => Labels.bytes, 10_000)(using Bytes.alphabet))
    finally outlineLines = before
  }

  test("PathMapBackend.evaluate: one program, any dialect") {
    rt()
    val (_, p, e) = handWritten.find(_._1 == "tc (routine)").get
    assertEquals(evaluate(p, e)(using Symbols.alphabet), Right(WEval.run(p, e)(using Symbols.alphabet)))
    val b = WProgram(WSpaces.Head(Mention[Bits](SpaceMention("x"))))
    val be = WEnv[Bits](Map.empty, Map(SpaceMention("x") -> Set(Bits.parse("01"), Bits.parse("11"), Bits.parse("1"))))
    assertEquals(evaluate(b, be)(using Bits.alphabet), Right(Set(Bits.parse("0"), Bits.parse("1"))))
  }

  test("grounded functions and alphabets beyond a byte are refused, not approximated") {
    val (_, p, e) = handWritten.find(_._1.startsWith("grounded")).get
    intercept[Unsupported](transpile(p, e, Labels.symbolsFor(p, e)))
    val wide = WProgram(Literal(Set.tabulate(300)(i => PathValue(List(s"s$i")))))
    intercept[Unsupported](transpile(wide, WEnv.empty[PathValue], Labels.symbolsFor(wide, WEnv.empty[PathValue])))
  }

  test("programs that differ only in their constants share one compiled function") {
    val a = WProgram(Union(Literal(Set(Bits.parse("01"))), Wrap(Mention[Bits](SpaceMention("x")), WPath.Constant(Bits.parse("1")))))
    val b = WProgram(Union(Literal(Set(Bits.parse("1110"), Bits.empty)), Wrap(Mention[Bits](SpaceMention("x")), WPath.Constant(Bits.parse("00")))))
    val e = WEnv[Bits](Map.empty, Map(SpaceMention("x") -> Set(Bits.parse("0"))))
    assertEquals(transpile(a, e, Labels.bits).code, transpile(b, e, Labels.bits).code)
    assertNotEquals(transpile(a, e, Labels.bits).consts, transpile(b, e, Labels.bits).consts)
  }
