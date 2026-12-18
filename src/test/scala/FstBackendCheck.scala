package morkl

import munit.FunSuite
import scala.util.Random
import scala.concurrent.duration.Duration
import java.nio.file.Files
import FstBackend.*

/** The C++ back-end (FstBackend.scala, cpp/) against the reference evaluator, in all three dialects.
 *
 *  Needs the runtime built (`$ZIPPY_FST`, see cpp/CMakeLists.txt) and a C++ compiler; without them
 *  every test is skipped by `assume`, saying which is missing.  The whole-suite run — every `eval` of
 *  every test, in thirteen targets — is FstRun.scala's; this suite checks native programs of each
 *  dialect (which the captured run reaches only through translations), the routine programs with the
 *  self-call short-cut, and the native materialization against OpenFst's own algorithms. */
class FstBackendCheck extends FunSuite:
  override val munitTimeout = Duration(60, "min")
  import WSpace.*
  import WordGen.*

  private lazy val runtime: Either[String, Runtime] = Runtime.locate()
  private def rt(): Runtime =
    assume(runtime.isRight, runtime.left.getOrElse(""))
    runtime.toOption.get
  private lazy val work = Files.createTempDirectory("zippy-fst").toFile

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
    val got = runJobs(work, label.replaceAll("[^A-Za-z0-9]+", "_"), jobs.map(_._1), rt(), options)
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
    System.out.println(s"FST: $label: ${jobs.size} programs agree, $inhabited inhabited")
    assert(inhabited >= jobs.size * 4 / 10, s"$label: only $inhabited of ${jobs.size} results are inhabited")

  private def everyDialect(n: Int): Seq[(Job[?], Set[?])] =
    random(n, 1, symTerm, 4, Labels.symbolsFor, 0)(using Symbols.alphabet) ++
      random(n, 2, bitTerm, 4, (_, _) => Labels.bits, n)(using Bits.alphabet) ++
      random(n, 3, byteTerm, 3, (_, _) => Labels.bytes, 2 * n)(using Bytes.alphabet)

  test("random programs of every dialect: the C++ back-end agrees with WEval") {
    check("random programs", everyDialect(300))
  }

  test("every materialization agrees with OpenFst's own algorithms (--crosscheck)") {
    check("crosscheck", everyDialect(120), Seq("--crosscheck"))
  }

  test("materializing with OpenFst's algorithms instead of the native walk (--lib) gives the same values") {
    check("openfst-lib", everyDialect(120), Seq("--lib"))
  }

  test("the plan both back-ends compile, interpreted by execT, agrees with WEval in every dialect") {
    def same[W](what: String, p: WProgram[W], e: WEnv[W], l: Labels[W])(using A: Alphabet[W]): Unit =
      val (sp, se, label) = asSymbols(p, e, l)
      val got = Plan.run(plan(sp), se).paths.map(_.items.map(label).toVector)
      val want = WEval.run(p, e).map(w => l.encode(w).toVector)
      assertEquals(got, want, what)
    def randoms[W](n: Int, seed: Long, word: Random => W, depth: Int, labels: (WProgram[W], WEnv[W]) => Labels[W])(using A: Alphabet[W]): Unit =
      val r = new Random(seed)
      for i <- 0 until n do
        val p = WProgram(randProg(depth, Vector("x", "y"), Vector("p"), word, r))
        val e = randEnv(p, word, r)
        same(s"random program $i of seed $seed", p, e, labels(p, e))
    randoms(300, 1, symTerm, 4, Labels.symbolsFor)(using Symbols.alphabet)
    randoms(300, 2, bitTerm, 4, (_, _) => Labels.bits)(using Bits.alphabet)
    randoms(300, 3, byteTerm, 3, (_, _) => Labels.bytes)(using Bytes.alphabet)
    for (what, p, e) <- handWritten.filterNot(_._1.startsWith("grounded")) do
      same(what, p, e, Labels.symbolsFor(p, e))(using Symbols.alphabet)
    // an additive step that adds to ∅: a delta Fixpoint's first round reads the whole initial value
    val (r, s0) = (SpaceMention("r"), SpaceMention("s0"))
    val fromEmpty = WProgram(Fixpoint(Empty[Bits](), r, Union(Mention[Bits](r), Mention[Bits](s0))))
    val env0 = WEnv[Bits](Map.empty, Map(s0 -> Set(Bits.parse("01"), Bits.parse("1"))))
    same("Empty.fix(r, r \\/ s0)", fromEmpty, env0, Labels.bits)(using Bits.alphabet)
    rt()
    check("a Fixpoint from Empty", Seq((Job(1, transpile(fromEmpty, env0, Labels.bits), env0, Labels.bits), WEval.run(fromEmpty, env0)(using Bits.alphabet))))
  }

  test("routines, the self-call short-cut, folds and Fixpoint, in all thirteen targets") {
    var id = 0L
    val programs = handWritten.filterNot(_._1.startsWith("grounded"))
    val planned = for (what, p, e) <- programs yield
      FstRun.plan(WordsOracle.Case(what, p, e, WEval.run(p, e)(using Symbols.alphabet), 0), 0, FstRun.allTargets.toSet, 1, () => { id += 1; id })
    val jobs = planned.flatMap(_._1).map(pl => (pl.job, pl.want))
    // every target runs every program, but for the length-prefix code's refusals of the ones that order
    // their paths (a Fold), which it cannot translate
    val refused = planned.flatMap(_._2)
    assert(refused.forall(_ == ("lenprefix", "translate-unordered")), refused)
    assertEquals(jobs.size + refused.size, programs.size * 13)
    check("hand-written", jobs)
    check("hand-written, cross-checked", jobs, Seq("--crosscheck"))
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
    assert(code.contains("zf::kUnset"), s"the hoisted value is computed before the loops:\n$code")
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

  test("FstBackend.evaluate: one program, any dialect") {
    rt()
    val (_, p, e) = handWritten.find(_._1 == "tc (routine)").get
    assertEquals(evaluate(p, e)(using Symbols.alphabet), Right(WEval.run(p, e)(using Symbols.alphabet)))
    val b = WProgram(WSpaces.Head(Mention[Bits](SpaceMention("x"))))
    val be = WEnv[Bits](Map.empty, Map(SpaceMention("x") -> Set(Bits.parse("01"), Bits.parse("11"), Bits.parse("1"))))
    assertEquals(evaluate(b, be)(using Bits.alphabet), Right(Set(Bits.parse("0"), Bits.parse("1"))))
  }

  test("grounded functions are refused, not approximated") {
    val (_, p, e) = handWritten.find(_._1.startsWith("grounded")).get
    intercept[Unsupported](transpile(p, e, Labels.symbolsFor(p, e)))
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
