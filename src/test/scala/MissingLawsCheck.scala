package morkl

import munit.FunSuite
import scala.util.Random
import Space.*

/** THE CONSUMER MOVED INTO ITS PRODUCER (Lower.consumeTails / consumeUnwrap, Lower.Iter_Ident): the
 *  laws `TailsUnion` and `Unwrap` obey through unions and loop bodies, the prefixes they then cancel,
 *  and the identity iteration — in the generic pass (`Plan.simplify`, which every back-end compiles
 *  from) and as the supercompiler's laws.  Each is checked against `eval`, and the evidence-elimination
 *  example end to end: two nested loops that build `x·y` evidence for a consumer that keeps only `y`
 *  become one test of `A` and `B` itself, on `eval`, `execT` and both compiled back-ends. */
class MissingLawsCheck extends FunSuite:
  private val (a, b, c) = (SpaceMention("A"), SpaceMention("B"), SpaceMention("C"))
  private val (x, y, h) = (PathRef("x"), PathRef("y"), PathRef("h"))
  private val (aTail, bTail, t) = (SpaceMention("aTail"), SpaceMention("bTail"), SpaceMention("t"))
  private def pv(s: String) = if s.isEmpty then PathValue(Nil) else PathValue(s.split('.').toList)
  private def sv(ps: String*) = SpaceValue(ps.map(pv).toSet)
  private def const(s: String): Path = Path.Constant(pv(s))
  private val epsilon = Literal(SpaceValue(Set(PathValue(Nil))))
  private def ev(s: Space, env: (SpaceMention, SpaceValue)*): SpaceValue = eval(s)(using sc = SpaceContextMap(env.toMap))
  private def loopsOver(s: Space, m: SpaceMention): Boolean =
    collect(s)({ case it @ Iteration(Mention(`m`), _, _, _) => it })._1.nonEmpty

  /** §5: `x·y` evidence over every `x` of A and `y` of B, of which the consumer keeps `y` (and its rest) */
  val example: Space =
    TailsUnion(Iteration(Mention(a), x, aTail,
      Iteration(Mention(b), y, bTail,
        Wrap(Mention(bTail), Path.Concat(Path.Deref(x), Path.Deref(y))))))

  /** spaces of one-item paths, and of mixed ones (ε and longer paths included) */
  private def heads(n: Int, tag: String) = SpaceValue((0 until n).map(i => PathValue(List(s"$tag$i"))).toSet)
  private def random(r: Random): SpaceValue =
    SpaceValue((0 until r.nextInt(6)).map(_ => PathValue(List.fill(r.nextInt(4))(s"${"abc"(r.nextInt(3))}"))).toSet)

  test("the evidence-elimination example: the nested loops become one test, and B itself") {
    val simplified = Plan.simplify(example)
    System.out.println(s"MISSING-LAWS: before ${example.show}\nMISSING-LAWS: after  ${simplified.show}")
    assertEquals(simplified, Composition(Iteration(Mention(a), PathRef("_"), SpaceMention("_"), epsilon), Subtraction(Mention(b), epsilon)))
    assert(!loopsOver(simplified, b), "a loop over B is left")
    val cases = Seq((heads(3, "a"), heads(4, "b")), (SpaceValue(Set.empty), heads(4, "b")), (heads(2, "a"), SpaceValue(Set.empty)),
                    (sv("", "a1"), sv("", "b1.z", "b2")), (sv(""), sv("b1")), (sv("a1.q.r"), sv("b1", "b2.s")))
    for (as, bs) <- cases do
      assertEquals(ev(simplified, a -> as, b -> bs), ev(example, a -> as, b -> bs), s"A = ${as.pretty}, B = ${bs.pretty}")
    // with one-item heads the value is B when A has a head, and nothing otherwise
    assertEquals(ev(simplified, a -> heads(3, "a"), b -> heads(4, "b")), heads(4, "b"))
    assertEquals(ev(simplified, a -> SpaceValue(Set.empty), b -> heads(4, "b")), SpaceValue(Set.empty))
  }

  test("the supercompiler's laws take the example to B under a guard too") {
    val reduced = SC.reduce(example)
    System.out.println(s"MISSING-LAWS: SC.reduce ${reduced.show}")
    assert(!loopsOver(reduced, b), s"the supercompiler left a loop over B:\n${reduced.show}")
    for (as, bs) <- Seq((heads(3, "a"), heads(4, "b")), (SpaceValue(Set.empty), heads(2, "b")), (sv("", "a1"), sv("", "b1.z"))) do
      assertEquals(ev(reduced, a -> as, b -> bs), ev(example, a -> as, b -> bs))
  }

  test("the work: n² inner bodies before, one guard and B after") {
    val n = 400
    val (as, bs) = (heads(n, "a"), heads(n, "b"))
    def time(s: Space): (SpaceValue, Double) =
      val t0 = System.nanoTime(); val v = ev(s, a -> as, b -> bs); (v, (System.nanoTime() - t0) / 1e6)
    val (v0, ms0) = time(example)
    val simplified = Plan.simplify(example)
    val (v1, ms1) = time(simplified)
    assertEquals(v1, v0)
    val evidence = ev(Iteration(Mention(a), x, aTail, Iteration(Mention(b), y, bTail,
      Wrap(Mention(bTail), Path.Concat(Path.Deref(x), Path.Deref(y))))), a -> as, b -> bs).paths.size
    System.out.println(f"MISSING-LAWS: n = $n: the evidence has $evidence%,d paths; eval takes $ms0%.1f ms before and $ms1%.2f ms after")
    assertEquals(evidence, n * n)
    assertEquals(collect(simplified)({ case it: Iteration => it })._1.size, 1)   // the guard: a test of A, no order asked
  }

  test("each law against eval, on random spaces") {
    val r = new Random(7)
    val laws: Seq[(String, Space)] = Seq(
      // TailsUnion into a loop's body, past a one-item head
      "tails into a loop" -> TailsUnion(Iteration(Mention(a), h, t, Wrap(Mention(t), Path.Concat(Path.Deref(h), const("k"))))),
      // ... and into one operand of a union only
      "tails through a union" -> TailsUnion(Union(Iteration(Mention(a), h, t, Wrap(Mention(b), Path.Deref(h))), Mention(c))),
      // a one-item constant prefix, and a two-item one (one item stays)
      "tails past one item" -> TailsUnion(Wrap(Mention(a), const("k"))),
      "tails past one of two items" -> TailsUnion(Wrap(Mention(a), const("k.l"))),
      // Unwrap into a loop's body and through a union, an equal and a longer prefix
      "unwrap into a loop" -> Unwrap(Iteration(Mention(a), h, t, Wrap(Mention(t), Path.Concat(const("k"), Path.Deref(h)))), const("k")),
      "unwrap a longer prefix" -> Unwrap(Iteration(Mention(a), h, t, Wrap(Mention(b), const("k"))), const("k.a")),
      "unwrap through a union" -> Unwrap(Union(Wrap(Mention(a), Path.Concat(const("k"), Path.Deref(x))), Mention(b)), const("k")),
      // the identity iteration, over a source that may hold ε (the old rule returned A, ε included)
      "identity iteration" -> Iteration(Mention(a), h, t, Wrap(Mention(t), Path.Deref(h))),
      "identity iteration under a prefix" -> Iteration(Mention(a), h, t, Wrap(Mention(t), Path.Concat(const("k"), Path.Deref(h)))),
      // §6: a loop over a union of sources is NOT the union of the loops (a shared head merges the groups)
      "a loop over a union" -> Iteration(Union(Mention(a), Mention(b)), h, t,
        Composition(Intersection(Mention(t), Singleton(const("b"))), Intersection(Mention(t), Singleton(const("c"))))))
    for (name, law) <- laws do
      val viaPlan = Plan.simplify(law)
      val viaLaws = SC.reduce(law)
      val viaLower = Lower.Iter_Ident(Lower.Unwrap_Consume(Lower.TailsUnion_Consume(law)))
      for _ <- 0 until 200 do
        val env = Seq(a -> random(r), b -> random(r), c -> random(r))
        val xs = PathValue(List.fill(r.nextInt(3))("a"))
        def at(s: Space) = eval(s)(using pc = PathContextMap(Map(x -> xs)), sc = SpaceContextMap(env.toMap))
        assertEquals(at(viaPlan), at(law), s"$name, Plan.simplify: ${viaPlan.show} on ${env.map(_._2.pretty)}")
        assertEquals(at(viaLaws), at(law), s"$name, SC.reduce: ${viaLaws.show} on ${env.map(_._2.pretty)}")
        assertEquals(at(viaLower), at(law), s"$name, Lower: ${viaLower.show} on ${env.map(_._2.pretty)}")
    // the §6 counterexample: A = {a.b}, B = {a.c}; the loop over the union emits b.c, the split loops nothing
    val split = laws.last._2
    assertEquals(ev(split, a -> sv("a.b"), b -> sv("a.c")), sv("b.c"))
    assertEquals(ev(Plan.simplify(split), a -> sv("a.b"), b -> sv("a.c")), sv("b.c"))
  }

  test("what the laws must not do") {
    // a free path ref may be any length: TailsUnion does not drop it
    val free = TailsUnion(Wrap(Mention(a), Path.Concat(Path.Deref(x), const("k"))))
    assertEquals(Plan.simplify(free), free)
    // an unwrapped prefix that reads the loop's own head cannot move into the loop
    val capture = Unwrap(Iteration(Mention(a), x, t, Wrap(Mention(t), Path.Concat(Path.Deref(x), Path.Deref(x)))), Path.Deref(x))
    assert(collect(Plan.simplify(capture))({ case u @ Unwrap(Iteration(_, _, _, _), _) => u })._1.nonEmpty)
    // nothing to cancel, nothing moved: the consumer stays outside the loop
    val nothing = TailsUnion(Iteration(Mention(a), h, t, Mention(b)))
    assert(Plan.simplify(nothing).isInstanceOf[TailsUnion], s"moved for nothing: ${Plan.simplify(nothing).show}")
  }

  test("the compiled back-ends and execT agree on the example, and compile no loop over B") {
    val p = WProgram(Symbols.fromSpace(example))
    val env = WEnv[PathValue](Map.empty, Map(a -> heads(3, "a").paths, b -> sv("", "b1", "b2.z").paths))
    val want = ev(example, a -> heads(3, "a"), b -> sv("", "b1", "b2.z")).paths
    assertEquals(Plan.run(FstBackend.plan(p), env).paths, want)
    PathMapBackend.Runtime.locate() match
      case Left(why) => System.out.println(s"MISSING-LAWS: Rust skipped: $why")
      case Right(_) =>
        assertEquals(PathMapBackend.evaluate(p, env)(using Symbols.alphabet), Right(want))
        val code = PathMapBackend.transpile(p, env, FstBackend.Labels.symbolsFor(p, env)).code
        System.out.println(s"MISSING-LAWS: Rust\n${code.linesIterator.filter(l => l.startsWith("    ") && !l.trim.startsWith("//")).take(40).mkString("\n")}")
        assert(!code.contains("for h"), s"the Rust still loops:\n$code")
    FstBackend.Runtime.locate() match
      case Left(why) => System.out.println(s"MISSING-LAWS: C++ skipped: $why")
      case Right(_) => assertEquals(FstBackend.evaluate(p, env)(using Symbols.alphabet), Right(want))
  }

  test("the example in every target: each compiled value is eval's, and where the laws apply after a translation") {
    val (as, bs) = (heads(5, "a"), sv("", "b1", "b2.z", "b3"))
    val env = WEnv[PathValue](Map.empty, Map(a -> as.paths, b -> bs.paths))
    val want = ev(example, a -> as, b -> bs).paths
    val c = WordsOracle.Case("missing-laws/example", WProgram(Symbols.fromSpace(example)), env, want, 0L)
    for backend <- Seq(FstRun.Backend.pm, FstRun.Backend.fst) do backend.locate() match
      case Left(why) => System.out.println(s"MISSING-LAWS: ${backend.name} skipped: $why")
      case Right(tc) =>
        var id = 0L
        val (jobs, refused) = FstRun.plan(c, 0L, FstRun.allTargets.toSet, 1, () => { id += 1; id }, backend)
        System.out.println(s"MISSING-LAWS: ${backend.name}: ${jobs.size} targets, refused ${refused.mkString(", ")}")
        val work = java.nio.file.Files.createTempDirectory("missing-laws").toFile
        val got = FstBackend.runJobs(work, s"laws_${backend.name}", jobs.map(_.job), tc).fold(e => fail(s"does not compile:\n${e.take(3000)}"), identity)
        for j <- jobs do
          val v = FstBackend.decode(got(j.job.id), j.job.labels.asInstanceOf[FstBackend.Labels[Any]])
          assertEquals[Any, Any](v, Right(j.want.toSet[Any]), s"${backend.name} ${j.target}")
          val loops = "for h".r.findAllIn(j.job.t.code).size + "zf::Arcs".r.findAllIn(j.job.t.code).size
          System.out.println(f"MISSING-LAWS: ${backend.name}%-4s ${j.target}%-40s ${loops}%3d loops")
  }


/** `Test/runMain morkl.MissingLawsCases <dir>`: the evidence-elimination example with `n` one-item heads in
 *  each of `A` and `B` (n = 10, 100, 1000), as captured cases for FstRun to time in every target */
object MissingLawsCases:
  def main(args: Array[String]): Unit =
    val dir = java.io.File(args(0)); dir.mkdirs()
    val out = java.io.ObjectOutputStream(java.io.BufferedOutputStream(java.io.FileOutputStream(java.io.File(dir, "cases-example.bin"))))
    val example = new MissingLawsCheck().example
    for n <- Seq(10, 100, 1000) do
      def heads(tag: String) = SpaceValue((0 until n).map(i => PathValue(List(s"$tag$i"))).toSet)
      val sc = SpaceContextMap(Map(SpaceMention("A") -> heads("a"), SpaceMention("B") -> heads("b")))
      WordsOracle.caseOf(s"missing-laws/n=$n", example, PathContextMap(Map.empty), sc, PartialFunction.empty) match
        case Right(c) => out.writeObject(c); out.reset(); System.out.println(s"n = $n: ${c.out.size} paths, eval ${c.evalNanos / 1e6} ms")
        case Left(why) => System.out.println(s"n = $n: $why")
    out.close()
