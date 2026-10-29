package morkl

import java.io.{File, PrintWriter}
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import scala.collection.mutable

/** ==THE C++ BACK-END: ZIPPY TRANSPILED TO C++ OVER OPENFST==
 *
 *  One back-end for all three dialects.  A program `WProgram[W]` — Zippy_symbols (`W = PathValue`),
 *  Zippy_bits or Zippy_bytes — is transpiled to a C++ function written against `cpp/zippy_fst.h`, and
 *  runs on `libzippy_fst`, where a space is a state of one hash-consed OpenFst `VectorFst`: a minimal
 *  acyclic DFA shared by every value of the evaluation (see cpp/zippy_fst.cc).  Every constructor
 *  becomes one native operation on that automaton:
 *
 *    `Union`/`Intersection`/`Subtraction`   memoised product walks over sorted arcs
 *    `Restriction`/`Raffination`            the same walks against `y·Σ*`, stopping at y's final states
 *    `Composition`/`Wrap`                   y hung below x's final states / a chain above x
 *    `Unwrap`                               descent along the path
 *    `Iteration`/`Fold`                     one call per arc of the root — the group's rest IS the
 *                                           arc's target, so binding it is free — in label order
 *    `TailsUnion`/`TailsIntersection`       an n-ary merge / a fold of products over the root's arcs
 *    `Fixpoint`                             rounds until the state id stops changing (canonical form)
 *    `Range`                                a rank-guided descent on per-state path counts
 *    `Call`                                 a C++ function per routine, including `eval`'s self-call
 *                                           short-cut, decided by the same syntactic test
 *
 *  The dialects differ only in their LABELS ([[Labels]]): a symbol's rank in the program's sorted
 *  symbol table, a bit, a byte — each plus one, since OpenFst reserves label 0 for epsilon.  Label
 *  order is item order, so the store's sorted arcs ARE the canonical order `Range` and `Fold` use.
 *
 *  Generated code holds no data: path constants, literals and the program's inputs are bound by
 *  position at run time, so programs that differ only in their constants share one compiled
 *  function.  [[FstBackend.Batch]] compiles many programs into one binary and runs their cases from
 *  a data file; FstRun.scala drives a whole captured test run through it.  Grounded functions have no
 *  C++ counterpart and are refused ([[Unsupported]]). */
object FstBackend:

  final class Unsupported(msg: String) extends RuntimeException(msg)

  /** a dialect's labels: positive ints whose order is the alphabet's item order */
  trait Labels[W]:
    def dialect: String
    def encode(w: W): Array[Int]
    def decode(ls: Array[Int]): W

  object Labels:
    val bits: Labels[Bits] = new Labels[Bits]:
      def dialect = "bits"
      def encode(w: Bits) = w.toSeq.iterator.map(b => if b then 2 else 1).toArray
      def decode(ls: Array[Int]) = Bits.fromSeq(ls.iterator.map(_ == 2))
    val bytes: Labels[Bytes] = new Labels[Bytes]:
      def dialect = "bytes"
      def encode(w: Bytes) = Array.tabulate(w.length)(w(_) + 1)
      def decode(ls: Array[Int]) = Bytes.fromInts(ls.iterator.map(_ - 1))
    /** a symbol's rank in `table` (sorted, so rank order is `String` order), plus one */
    def symbols(table: SymbolTable): Labels[PathValue] = new Labels[PathValue]:
      def dialect = "symbols"
      def encode(w: PathValue) = w.items.iterator.map(table.rank(_) + 1).toArray
      def decode(ls: Array[Int]) = PathValue(ls.iterator.map(l => table.symbol(l - 1)).toList)
    def symbolsFor(p: WProgram[PathValue], e: WEnv[PathValue]): Labels[PathValue] = symbols(SymbolTable.collect(p, e))

    /** the labels of a dialect whose alphabet is fixed, by its [[Alphabet]] */
    def fixed[W](using A: Alphabet[W]): Option[Labels[W]] = A.name match
      case "bits" => Some(bits.asInstanceOf[Labels[W]])
      case "bytes" => Some(bytes.asInstanceOf[Labels[W]])
      case _ => None

  /** one program as C++: `code` defines `run` (to be wrapped in a namespace of the caller's choosing),
   *  and its inputs are bound by position — `consts` (K), `lits` (L), then main's free `refs` (R) and
   *  `mentions` (M) that the environment binds.  Equal `code` means interchangeable programs. */
  final case class Transpiled[W](code: String, consts: Vector[W], lits: Vector[Set[W]],
                                 refs: Vector[PathRef], mentions: Vector[SpaceMention]):
    lazy val key: String =
      val d = java.security.MessageDigest.getInstance("SHA-1").digest(code.getBytes(StandardCharsets.UTF_8))
      d.take(10).map(b => f"${b & 0xff}%02x").mkString

  /** transpile `p`; main's free refs and mentions that `env` does not bind stay unbound (an error if
   *  evaluation reaches them, as in `eval`) */
  def transpile[W](p: WProgram[W], env: WEnv[W]): Transpiled[W] = Gen(p, env).result

  private final class Gen[W](p: WProgram[W], env: WEnv[W]):
    import WSpace.*

    private val consts = mutable.LinkedHashMap.empty[W, Int]
    private val lits = mutable.LinkedHashMap.empty[Set[W], Int]
    private var fresh = 0
    private var sites = 0
    private def v(stem: String): String = { fresh += 1; s"$stem$fresh" }

    private case class Scope(refs: Map[String, String], ms: Map[String, String]):
      def bindRef(pr: PathRef, cpp: String): Scope = if pr.s == "_" then this else copy(refs = refs.updated(pr.s, cpp))
      def bindMention(sm: SpaceMention, cpp: String): Scope = if sm.s == "_" then this else copy(ms = ms.updated(sm.s, cpp))

    private def str(s: String): String =
      "\"" + s.flatMap {
        case '"' => "\\\""
        case '\\' => "\\\\"
        case c if c < ' ' || c > '~' => "?"             // names only reach error messages
        case c => c.toString
      } + "\""

    // ---- routines: one C++ function per (key, argument counts, short-cut) actually called ----------

    private case class Variant(rp: RoutinePtr, nr: Int, nm: Int, short: Boolean)
    private val variants = mutable.LinkedHashMap.empty[Variant, String]
    private val pending = mutable.Queue.empty[Variant]
    private def fn(vr: Variant): String = variants.getOrElseUpdate(vr, { pending += vr; s"r${variants.size}" + (if vr.short then "s" else "") })

    private def signature(name: String, vr: Variant): String =
      val as = (0 until vr.nr).map(i => s"const zf::P& a$i") ++ (0 until vr.nm).map(i => s"zf::S b$i")
      s"static zf::S $name(${(Seq("zf::Ctx& c") ++ as).mkString(", ")})"
    private def args(vr: Variant): String = (Seq("c") ++ (0 until vr.nr).map(i => s"a$i") ++ (0 until vr.nm).map(i => s"b$i")).mkString(", ")

    /** the callee's scope: parameters bound wholesale (`_` included), later duplicates winning and
     *  missing arguments unbound — `WEnv(Map.from(r.refs zip refvs), …)` */
    private def calleeScope(r: WRoutine[W], vr: Variant): Scope =
      Scope(Map.from(r.refs.map(_.s) zip (0 until vr.nr).map(i => s"a$i")),
            Map.from(r.mentions.map(_.s) zip (0 until vr.nm).map(i => s"b$i")))

    // a routine's result depends on its arguments alone, so calls are tabled by them (`look`/`keep`)
    private def routine(vr: Variant): String =
      val r = p.routines(vr.rp)
      val sc = calleeScope(r, vr)
      val name = variants(vr)
      val site = { sites += 1; sites }
      val b = Block("  ")
      b.stmt("zf::Frame fr(c);")
      b.stmt(s"zf::S m; if (c.look($site, {${(0 until vr.nm).map(i => s"b$i").mkString(", ")}}, " +
        s"{${(0 until vr.nr).map(i => s"&a$i").mkString(", ")}}, m)) return m;")
      if !vr.short then b.stmt(s"return c.keep(${space(r.body, sc, b)});")
      else
        // the short-cut `eval` takes when the body is `l \/ self(same arguments)` and the arguments
        // are a fixpoint: each re-evaluated in the callee equals what was passed (checked in order,
        // stopping at the first that differs, as `forall` and `&&` do)
        val Union(l, Call(_, refs, ms)) = r.body: @unchecked
        val full = s"return c.keep(${fn(vr.copy(short = false))}(${args(vr)}));"
        for (q, i) <- refs.zipWithIndex do b.stmt(s"if (!(${path(q, sc, b)} == a$i)) $full")
        for (m, i) <- ms.zipWithIndex do b.stmt(s"if (!c.eq(${space(m, sc, b)}, b$i)) $full")
        b.stmt(s"return c.keep(${space(l, sc, b)});")
      s"${signature(name, vr)} {\n${b.sb}}\n"

    // ---- terms ----------------------------------------------------------------------------------
    //
    // Straight-line code: every node is one statement binding a local, and every binder body is a
    // function of its own, so the C++ is flat however deep the term (a compiler copes with long
    // functions far better than with deep expressions or deeply nested lambdas).  Within a block a
    // node already computed — the same operation on the same locals — is reused: the block's
    // bindings do not change, and evaluation is pure.

    private final class Block(val indent: String):
      val sb = new StringBuilder
      private val cse = mutable.HashMap.empty[String, String]
      def stmt(st: String): Unit = { sb ++= indent; sb ++= st; sb += '\n' }
      def let(tpe: String, stem: String, expr: String): String =
        cse.getOrElseUpdate(expr, { val t = v(stem); stmt(s"$tpe $t = $expr;"); t })
      def fresh(tpe: String, stem: String, expr: String): String = { val t = v(stem); stmt(s"$tpe $t = $expr;"); t }

    // Binder bodies are LIFTED to functions of their own, closed over an environment struct of the
    // locals they use: the C++ stays flat however deeply binders nest.  (A lambda per level is what a
    // compiler cannot cope with — a bytes->bits translation nests eight binders per byte binder.)
    private val structs = new StringBuilder
    private val protos = new StringBuilder
    private val defs = new StringBuilder
    private var lifts = 0

    /** `body` as a function of `params`, closed over the locals of `sc` that `fr`/`fm` name; returns
     *  the lambda that forwards a binder's arguments to it, with the environment built in `b` */
    private def lift(b: Block, sc: Scope, fr: Set[PathRef], fm: Set[SpaceMention], params: Seq[String], names: Seq[String],
                     bind: Scope => Scope, body: (Scope, Block) => String, tail: (Scope, Block) => Unit = (_, _) => ()): String =
      lifts += 1
      val n = lifts
      def global(cpp: String) = cpp.startsWith("c.")             // inputs and constants: reachable through `c`
      val ps = fr.toVector.flatMap(r => sc.refs.get(r.s).map(r.s -> _)).filterNot(x => global(x._2)).sortBy(_._1)
      val ms = fm.toVector.flatMap(m => sc.ms.get(m.s).map(m.s -> _)).filterNot(x => global(x._2)).sortBy(_._1)
      structs ++= s"struct E$n { ${ps.indices.map(i => s"const zf::P* p$i; ").mkString}${ms.indices.map(i => s"zf::S m$i; ").mkString}};\n"
      val inner = bind(Scope(
        sc.refs.filter((_, cpp) => global(cpp)) ++ ps.zipWithIndex.map((r, i) => r._1 -> s"(*e.p$i)"),
        sc.ms.filter((_, cpp) => global(cpp)) ++ ms.zipWithIndex.map((m, i) => m._1 -> s"e.m$i")))
      val fb = Block("  ")
      val r = body(inner, fb)
      tail(inner, fb)
      val sig = s"static zf::S f$n(${(Seq("zf::Ctx& c", s"const E$n& e") ++ params).mkString(", ")})"
      protos ++= sig ++= ";\n"
      defs ++= s"$sig {\n${fb.sb}  return $r;\n}\n"
      val env = b.fresh(s"const E$n", "e", s"E$n{${(ps.map(x => s"&${x._2}") ++ ms.map(_._2)).mkString(", ")}}")
      s"[&](${params.mkString(", ")}) -> zf::S { return f$n(${(Seq("c", env) ++ names).mkString(", ")}); }"

    private def path(q: WPath[W], sc: Scope, b: Block): String = q match
      case WPath.Deref(pr) => sc.refs.getOrElse(pr.s, s"c.unbound_p(${str(pr.s)})")
      case WPath.Constant(w) => s"c.consts[${consts.getOrElseUpdate(w, consts.size)}]"
      case WPath.Concat(l, r) =>
        val a = path(l, sc, b); val c2 = path(r, sc, b)
        b.let("zf::P", "p", s"zf::Ctx::cat($a, $c2)")
      case WPath.GroundedPP(_, _) | WPath.GroundedSP(_, _) => throw Unsupported("a grounded path function has no C++ counterpart")

    private def space(x: WSpace[W], sc: Scope, b: Block): String =
      def op(name: String, args: String*): String = b.let("zf::S", "s", s"c.$name(${args.mkString(", ")})")
      x match
        case Empty() => "zf::kEmpty"
        case Mention(m) => sc.ms.getOrElse(m.s, s"c.unbound_s(${str(m.s)})")
        case Literal(ws) => s"c.lits[${lits.getOrElseUpdate(ws, lits.size)}]"
        case Singleton(q) => op("single", path(q, sc, b))
        case Union(a, c2) => val x1 = space(a, sc, b); op("uni", x1, space(c2, sc, b))
        case Intersection(a, c2) => val x1 = space(a, sc, b); op("inter", x1, space(c2, sc, b))
        case Subtraction(a, c2) => val x1 = space(a, sc, b); op("sub", x1, space(c2, sc, b))
        case Restriction(a, c2) => val x1 = space(a, sc, b); op("restrict_", x1, space(c2, sc, b))
        case Raffination(a, c2) => val x1 = space(a, sc, b); op("raff", x1, space(c2, sc, b))
        case Composition(a, c2) => val x1 = space(a, sc, b); op("comp", x1, space(c2, sc, b))
        case Wrap(a, q) => val x1 = space(a, sc, b); op("wrap", x1, path(q, sc, b))
        case Unwrap(a, q) => val x1 = space(a, sc, b); op("unwrap", x1, path(q, sc, b))
        case TailsUnion(a) => op("tails_union", space(a, sc, b))
        case TailsIntersection(a) => op("tails_inter", space(a, sc, b))
        case Range(a, lo, hi) => op("range", space(a, sc, b), lo.toString, hi.toString)
        case Iteration(src, h, rest, body) =>
          val s0 = space(src, sc, b)
          val vh = v("h"); val vr = v("t")
          // the body's table key: its free variables as bound here (the binders are the group itself)
          val (fr0, fm0) = WSpaces.free(body)
          val fr = fr0.filterNot(r => r.s == h.s && h.s != "_"); val fm = fm0.filterNot(m => m.s == rest.s && rest.s != "_")
          val fp = fr.toVector.flatMap(r => sc.refs.get(r.s)).distinct.sorted
          val fs = fm.toVector.flatMap(m => sc.ms.get(m.s)).distinct.sorted
          val site = { sites += 1; sites }
          val lam = lift(b, sc, fr, fm, Seq(s"const zf::P& $vh", s"zf::S $vr"), Seq(vh, vr),
                         _.bindRef(h, vh).bindMention(rest, vr), (in, ib) => space(body, in, ib))
          b.fresh("zf::S", "s", s"c.iter_m($site, $s0, {${fs.mkString(", ")}}, {${fp.map("&" + _).mkString(", ")}}, $lam)")
        case Fixpoint(init, r, body) =>
          val s0 = space(init, sc, b)
          val vr = v("x")
          val (fr, fm0) = WSpaces.free(body)
          val fm = fm0.filterNot(m => m.s == r.s && r.s != "_")
          val lam = lift(b, sc, fr, fm, Seq(s"zf::S $vr"), Seq(vr), _.bindMention(r, vr), (in, ib) => space(body, in, ib))
          b.fresh("zf::S", "s", s"c.fix($s0, $lam)")
        case Fold(src, initial, acc, h, rest, body, update) =>
          val s0 = space(src, sc, b)
          val i0 = path(initial, sc, b)
          val va = v("acc"); val vh = v("h"); val vr = v("t"); val vn = v("n")
          val (fr0, fm0) = WSpaces.free(Seq(body), Seq(update))
          val fr = fr0.filterNot(x => (x.s == acc.s || x.s == h.s) && x.s != "_")
          val fm = fm0.filterNot(m => m.s == rest.s && rest.s != "_")
          val lam = lift(b, sc, fr, fm, Seq(s"const zf::P& $va", s"const zf::P& $vh", s"zf::S $vr", s"zf::P& $vn"), Seq(va, vh, vr, vn),
                         _.bindRef(acc, va).bindRef(h, vh).bindMention(rest, vr), (in, ib) => space(body, in, ib),
                         (in, ib) => ib.stmt(s"$vn = ${path(update, in, ib)};"))
          b.fresh("zf::S", "s", s"c.fold($s0, $i0, $lam)")
        case Call(rp, refs, ms) =>
          // arguments in order, refs then mentions; the callee receives them by position
          val as = refs.map(path(_, sc, b)) ++ ms.map(space(_, sc, b))
          p.routines.get(rp) match
            case None => b.fresh("zf::S", "s", s"c.no_routine(${str(rp.s)})")
            case Some(r) =>
              val short = r.body match
                case Union(_, Call(`rp`, `refs`, `ms`)) => true
                case _ => false
              val vr = Variant(rp, refs.length, ms.length, short)
              b.fresh("zf::S", "s", s"${fn(vr)}(${(Seq("c") ++ as).mkString(", ")})")
        case GroundedPS(_, _) | GroundedSS(_, _) => throw Unsupported("a grounded space function has no C++ counterpart")

    lazy val result: Transpiled[W] =
      val (fr, fm) = WSpaces.free(p.main)
      val refs = fr.toVector.filter(env.paths.contains).sortBy(_.s)
      val ms = fm.toVector.filter(m => env.spaces.contains(m)).sortBy(_.s)
      val top = Scope(refs.zipWithIndex.map((r, i) => r.s -> s"c.refs[$i]").toMap,
                      ms.zipWithIndex.map((m, i) => m.s -> s"c.mens[$i]").toMap)
      val mb = Block("  ")
      mb.stmt(s"return ${space(p.main, top, mb)};")
      val bodies = mutable.ArrayBuffer.empty[String]
      while pending.nonEmpty do bodies += routine(pending.dequeue())
      val code = new StringBuilder
      code ++= structs
      for (vr, name) <- variants do code ++= signature(name, vr) ++= ";\n"
      code ++= protos ++= defs
      bodies.foreach(code ++= _)
      code ++= s"zf::S run(zf::Ctx& c) {\n${mb.sb}}\n"
      Transpiled(code.toString, consts.keys.toVector, lits.keys.toVector, refs, ms)

  // ---- batches ------------------------------------------------------------------------------------

  /** one evaluation for a batch: a transpiled program, its environment and labels */
  final case class Job[W](id: Long, t: Transpiled[W], env: WEnv[W], labels: Labels[W], reps: Int = 1)

  /** what the runner reported for one job */
  enum Outcome:
    case Value(paths: Vector[Array[Int]], bestNanos: Long, firstNanos: Long, states: Long)
    case Failed(kind: String, message: String)

  /** where the runtime lives: `$ZIPPY_FST` is the CMake build directory of `cpp/` (holding
   *  libzippy_fst), `cpp/` itself is found beside `toolchain.conf`, and the compiler is the `cxx` tool */
  final case class Runtime(build: File, include: File, cxx: String)
  object Runtime:
    def locate(): Either[String, Runtime] =
      val build = sys.env.get("ZIPPY_FST").map(_.trim).filter(_.nonEmpty).map(new File(_))
      val root = Iterator.iterate(new File("").getAbsoluteFile)(_.getParentFile).takeWhile(_ != null)
        .find(d => new File(d, "toolchain.conf").exists)
      val cxx = Tools.tool("cxx")
      for
        b <- build.filter(d => new File(d, "libzippy_fst.so").exists || new File(d, "libzippy_fst.dylib").exists)
               .toRight("C++ back-end not built: run `cmake -S cpp -B <dir> -DOPENFST_SOURCE_DIR=<openfst checkout> && cmake --build <dir>` and set $ZIPPY_FST to <dir>")
        r <- root.toRight("toolchain.conf not found above the working directory")
        c <- cxx.path.toRight(cxx.missing)
      yield Runtime(b, new File(r, "cpp"), c)

  /** a batch: distinct programs compiled into one binary, and the jobs that run on them */
  final class Batch(val dir: File, val name: String):
    private val programs = mutable.LinkedHashMap.empty[String, (Int, String, Transpiled[?])]
    // the data file is written as jobs are added: a benchmark's inputs, in thirteen targets, outgrow
    // any one in-memory string
    private var data: java.io.Writer = null
    private var written = 0L
    private val jobIds = mutable.ArrayBuffer.empty[Long]
    def size: Int = jobIds.size
    def programCount: Int = programs.size
    def codeSize: Int = programs.valuesIterator.map(_._2.length).sum
    def dataSize: Long = written
    def ids: Seq[Long] = jobIds.toSeq

    def add[W](j: Job[W]): Unit =
      if data == null then
        dir.mkdirs()
        data = java.io.BufferedWriter(java.io.OutputStreamWriter(java.io.FileOutputStream(dat), StandardCharsets.US_ASCII), 1 << 20)
      val (idx, _, _) = programs.getOrElseUpdate(j.t.code, (programs.size, j.t.code, j.t))
      jobIds += j.id
      val sb = new java.lang.StringBuilder
      def flush(): Unit = { data.append(sb); written += sb.length; sb.setLength(0) }
      def labels(w: Array[Int]): Unit =
        sb.append(w.length); w.foreach(l => { sb.append(' '); sb.append(l) }); sb.append('\n')
        if sb.length > (1 << 20) then flush()
      def paths(tag: Char, v: Set[W]): Unit =
        val enc = v.toVector.map(j.labels.encode).sortWith(lexLess)
        sb.append(tag).append(' ').append(enc.length).append('\n')
        enc.foreach(labels)
      sb.append(s"C ${j.id} $idx ${j.reps}\n")
      j.t.consts.foreach(w => { sb.append("K "); labels(j.labels.encode(w)) })
      j.t.lits.foreach(paths('L', _))
      j.t.refs.foreach(r => { sb.append("R "); labels(j.labels.encode(j.env.paths(r))) })
      j.t.mentions.foreach(m => paths('M', j.env.spaces(m)))
      sb.append("E\n")
      flush()

    def source: String =
      val sb = new StringBuilder("#include \"zippy_fst.h\"\n\n")
      for (code, (i, _, _)) <- programs do sb ++= s"namespace p$i {\n$code}\n\n"
      sb ++= "static const zf::Program programs[] = {\n"
      for (_, (i, _, t)) <- programs do
        sb ++= s"  {\"${t.key}\", &p$i::run, ${t.consts.length}, ${t.lits.length}, ${t.refs.length}, ${t.mentions.length}},\n"
      sb ++= "};\n\nint main(int argc, char** argv) {\n" +
        "  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));\n}\n"
      sb.toString

    def cc: File = new File(dir, s"$name.cc")
    def bin: File = new File(dir, name)
    def dat: File = new File(dir, s"$name.dat")

    def write(): Unit =
      dir.mkdirs()
      Files.writeString(cc.toPath, source)
      if data != null then { data.close(); data = null }

    /** compile and link; `None` on success, else the compiler's complaint */
    // -O0: generated code is glue around library calls, and -O1 doubles the compile time of a large batch
    def compile(rt: Runtime, opt: String = "-O0", compileMinutes: Long = 30): Option[String] =
      val cmd = Seq(rt.cxx, "-std=c++17", opt, "-w", s"-I${rt.include.getPath}", cc.getPath, "-o", bin.getPath,
                    s"-L${rt.build.getPath}", "-lzippy_fst", s"-Wl,-rpath,${rt.build.getAbsolutePath}")
      val log = new File(dir, s"$name.compile.txt")
      val pr = new ProcessBuilder(cmd*).redirectErrorStream(true).redirectOutput(log).start()
      if !pr.waitFor(compileMinutes, java.util.concurrent.TimeUnit.MINUTES) then
        pr.destroyForcibly()
        Some(s"compilation timed out after $compileMinutes minutes")
      else if pr.exitValue == 0 then { log.delete(); None }
      else Some(Files.readString(log.toPath))

    /** run every job; a job the binary died on is `Failed("crash", …)` and the rest are resumed */
    def run(options: Seq[String] = Nil, timeoutSeconds: Long = 3600): Map[Long, Outcome] =
      val got = mutable.LinkedHashMap.empty[Long, Outcome]
      var after = -1L
      var done = false
      while !done do
        val cmd = Seq(bin.getPath, dat.getPath) ++ options ++ (if after >= 0 then Seq("--after", after.toString) else Nil)
        val pr = new ProcessBuilder(cmd*).redirectError(ProcessBuilder.Redirect.DISCARD).start()
        val in = new java.io.BufferedReader(new java.io.InputStreamReader(pr.getInputStream, StandardCharsets.US_ASCII), 1 << 20)
        val killer = new Thread(() => {
          try { Thread.sleep(timeoutSeconds * 1000); pr.destroyForcibly(); () }
          catch case _: InterruptedException => ()
        })
        killer.setDaemon(true); killer.start()
        var started = -1L
        var line = in.readLine()
        while line != null do
          if line.startsWith("S ") then started = line.drop(2).toLong
          else if line.startsWith("C ") then
            val f = line.split(" ", 5)
            val id = f(1).toLong
            if f(2) == "ok" then
              val n = f(3).toInt
              val ps = Vector.fill(n) {
                val l = in.readLine().split(' ')
                Array.tabulate(l(0).toInt)(i => l(i + 1).toInt)
              }
              got(id) = Outcome.Value(ps, f(4).split(' ')(0).toLong, f(4).split(' ')(1).toLong, f(4).split(' ')(2).toLong)
            else got(id) = Outcome.Failed(f(3), if f.length > 4 then f(4) else "")
            started = -1L
          line = in.readLine()
        val rc = pr.waitFor()
        killer.interrupt()
        if started >= 0 then
          got(started) = Outcome.Failed("crash", s"runner exited with $rc")
          after = started
        else done = true
      got.toMap

  private def lexLess(a: Array[Int], b: Array[Int]): Boolean =
    java.util.Arrays.compare(a, b) < 0

  /** compile and run one batch of jobs: the outcome per job id, or the compiler's complaint */
  def runJobs(dir: File, name: String, jobs: Seq[Job[?]], rt: Runtime, options: Seq[String] = Nil): Either[String, Map[Long, Outcome]] =
    val b = Batch(dir, name)
    jobs.foreach(j => b.add(j))
    b.write()
    b.compile(rt) match
      case Some(err) => Left(err)
      case None => Right(b.run(options))

  /** evaluate one program on the C++ back-end — transpile, compile, run — in its dialect's labels:
   *  the value, or why there is none */
  def evaluate[W](p: WProgram[W], env: WEnv[W] = WEnv.empty[W], options: Seq[String] = Nil)(using A: Alphabet[W]): Either[String, Set[W]] =
    val labels = Labels.fixed[W].getOrElse(
      Labels.symbolsFor(p.asInstanceOf[WProgram[PathValue]], env.asInstanceOf[WEnv[PathValue]]).asInstanceOf[Labels[W]])
    for
      rt <- Runtime.locate()
      t <- try Right(transpile(p, env)) catch case u: Unsupported => Left(u.getMessage)
      dir = Files.createTempDirectory("zippy-fst").toFile
      got <- runJobs(dir, "one", Seq(Job(1, t, env, labels)), rt, options)
      v <- decode(got.getOrElse(1L, Outcome.Failed("missing", "no outcome")), labels)
    yield v

  /** the decoded value of an outcome, for comparison with a reference `Set[W]` */
  def decode[W](o: Outcome, labels: Labels[W]): Either[String, Set[W]] = o match
    case Outcome.Value(ps, _, _, _) => Right(ps.iterator.map(labels.decode).toSet)
    case Outcome.Failed(k, m) => Left(s"$k: $m")
