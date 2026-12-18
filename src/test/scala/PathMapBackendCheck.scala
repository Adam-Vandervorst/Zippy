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

  test("a delta Fixpoint's first round reads the whole initial value: an additive step may add to Empty") {
    val (r, s0) = (SpaceMention("r"), SpaceMention("s0"))
    val p = WProgram(Fixpoint(Empty[Bits](), r, Union(Mention[Bits](r), Mention[Bits](s0))))
    val e = WEnv[Bits](Map.empty, Map(s0 -> Set(Bits.parse("01"), Bits.parse("1"))))
    check("a Fixpoint from Empty", Seq((Job(1, transpile(p, e, Labels.bits), e, Labels.bits), WEval.run(p, e)(using Bits.alphabet))))
  }

  test("a value no loop around it reads leaves them all: the loops are one search for a deep enough path") {
    val (x, y, r1, r2, r3) = (SpaceMention("x"), SpaceMention("y"), SpaceMention("r1"), SpaceMention("r2"), SpaceMention("r3"))
    val h = PathRef("_")
    // `y` under three loops over `x`, and `y` wrapped beside a value that reads the loop's rest
    val p = WProgram(Union(
      Iteration(Mention[Bits](x), h, r1, Iteration(Mention[Bits](r1), h, r2, Iteration(Mention[Bits](r2), h, r3, Mention[Bits](y)))),
      Iteration(Mention[Bits](x), h, r1, Union(Mention[Bits](r1), Wrap(Mention[Bits](y), WPath.Constant(Bits.parse("1")))))))
    val jobs = Seq(Set("01", "1"), Set("011", "1"), Set.empty[String], Set("", "111")).zipWithIndex.map { (xs, i) =>
      val e = WEnv[Bits](Map.empty, Map(x -> xs.map(s => if s.isEmpty then Bits.empty else Bits.parse(s)),
                                        y -> Set(Bits.parse("10"), Bits.parse("0"))))
      (Job(i, transpile(p, e, Labels.bits), e, Labels.bits), WEval.run(p, e)(using Bits.alphabet))
    }
    check("a value hoisted out of every loop", jobs)
    val code = jobs.head._1.t.code
    assert(code.contains("zp::has_depth(") && !code.contains("for h"), s"the loops are still walked:\n$code")
  }

  test("a value hoisted out of loops is computed the first time a body that may not run needs it (Plan.lazyNodes)") {
    val (x, y, r1, r2, r3) = (SpaceMention("x"), SpaceMention("y"), SpaceMention("r1"), SpaceMention("r2"), SpaceMention("r3"))
    val h = PathRef("_")
    // `x.iter(_, r1, (r1 <| {1}).iter(_, r2, r2 ∩ y.iter(_, r3, r3)))`: `y`'s TailsUnion leaves both loops, and
    // only the inner one reads it, which runs at most once per group of `x`
    val p = WProgram(Iteration(Mention[Bits](x), h, r1,
      Iteration(Restriction(Mention[Bits](r1), Literal(Set(Bits.parse("1")))), h, r2,
        Intersection(Mention[Bits](r2), Iteration(Mention[Bits](y), h, r3, Mention[Bits](r3))))))
    val jobs = Seq(Set("011", "1"), Set.empty[String], Set("11", "110")).zipWithIndex.map { (xs, i) =>
      val e = WEnv[Bits](Map.empty, Map(x -> xs.map(Bits.parse), y -> Set(Bits.parse("01"), Bits.parse("11"), Bits.parse("0"))))
      (Job(i, transpile(p, e, Labels.bits), e, Labels.bits), WEval.run(p, e)(using Bits.alphabet))
    }
    check("a value computed on first use", jobs)
    val code = jobs.head._1.t.code
    assert(code.contains("OnceCell"), s"the hoisted value is computed before the loops:\n$code")
  }

  test("a routine that is only its self-call is ∅ once its arguments stop changing (Plan.stationary)") {
    val (g, m, x) = (RoutinePtr("g"), SpaceMention("m"), SpaceMention("x"))
    // `g(m) = g(TailsUnion(m))`, which `simplify` makes of `TailsUnion({ε}) ∪ g(TailsUnion(m))`: its least
    // value is ∅, and unmarked the call recursed without end once `m` was ∅ (as `WEval`, which has no
    // stationary rule, does: the value is given)
    val body = Call[Bits](g, Vector.empty, Vector(TailsUnion(Mention[Bits](m))))
    val p = WProgram(Union(Literal(Set(Bits.parse("1"))), Call[Bits](g, Vector.empty, Vector(Mention[Bits](x)))),
                     Map(g -> WRoutine(g, Vector.empty, Vector(m), body)))
    val jobs = Seq(Set("011", "1"), Set.empty[String]).zipWithIndex.map { (xs, i) =>
      val e = WEnv[Bits](Map.empty, Map(x -> xs.map(Bits.parse)))
      (Job(i, transpile(p, e, Labels.bits), e, Labels.bits), Set(Bits.parse("1")))
    }
    check("a bare self-call", jobs)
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

  test("constants and literals are in the code: the only run-time inputs are main's free names") {
    val a = WProgram(Union(Literal(Set(Bits.parse("01"))), Wrap(Mention[Bits](SpaceMention("x")), WPath.Constant(Bits.parse("1")))))
    val b = WProgram(Union(Literal(Set(Bits.parse("1110"), Bits.empty)), Wrap(Mention[Bits](SpaceMention("x")), WPath.Constant(Bits.parse("00")))))
    val e = WEnv[Bits](Map.empty, Map(SpaceMention("x") -> Set(Bits.parse("0"))))
    val (ta, tb) = (transpile(a, e, Labels.bits), transpile(b, e, Labels.bits))
    assertNotEquals(ta.code, tb.code)
    assertEquals((ta.refs, ta.mentions), (Vector.empty, Vector(SpaceMention("x"))))
    assertEquals((tb.refs, tb.mentions), (ta.refs, ta.mentions))
  }
