# The C++ back-end over OpenFst

Zippy programs in all three dialects — Zippy_symbols (`Space`), Zippy_bits and Zippy_bytes (docs/WORDS.md)
— can be transpiled to C++ and run on [OpenFst](https://github.com/google-research/openfst). This back-end
replaces the trie with a finite-state automaton.

| file | what it is |
| --- | --- |
| [`cpp/zippy_fst.h`](../cpp/zippy_fst.h) | the API transpiled programs are written against (no OpenFst in it) |
| [`cpp/zippy_fst.cc`](../cpp/zippy_fst.cc) | the store, every operation, OpenFst's algorithms as a second implementation, the batch runner |
| [`cpp/CMakeLists.txt`](../cpp/CMakeLists.txt) | builds `libzippy_fst`, with OpenFst (and the Abseil it fetches) as a sub-project |
| [`src/main/scala/FstBackend.scala`](../src/main/scala/FstBackend.scala) | the transpiler, the dialects' labels, batches (compile, run, decode) |
| [`src/main/scala/FstRun.scala`](../src/main/scala/FstRun.scala) | replays a captured test run on the back-end, in thirteen targets |
| [`src/test/scala/FstBackendCheck.scala`](../src/test/scala/FstBackendCheck.scala) | native programs of each dialect, routines, and the two implementations against each other |
| [`src/test/scala/CornerstoneFst.scala`](../src/test/scala/CornerstoneFst.scala) | the seven cornerstones' C++ in every target, and their cases at larger sizes for timing (§6.3) |
| [`cpp/cornerstones/`](../cpp/cornerstones/README.md) | that C++, one standalone file per stone and target, with its program and inputs |

## 1. Representation

A space is a **state of one OpenFst `VectorFst<StdArc>`** shared by every value of an evaluation: the
set of label sequences that state accepts. The automaton is acyclic and deterministic, its arcs are
sorted by label, and its states are **unique by signature** (finality and the sorted list of
`(label, target)` arcs). A unique table enforces this: `make` is the only way a state comes into
being, and it returns the existing state when one with the same signature is there. By induction
from the leaves, two states accept the same set iff they are the same state. So the store is a
minimal DAWG at all times, and:

- a space is one `int32_t`, and `kEmpty = -1` is the empty space;
- **equality is id equality**. `Fixpoint` stops when the state id stops changing, and `eval`'s
  self-call short-cut compares arguments in O(1);
- the paths under a first item are the target of that item's arc, so **binding an `Iteration`
  group's rest is free**: no copy, no re-minimisation;
- shared sub-spaces are stored once. A space and its tails, its unions and its restrictions share
  every state whose set of continuations is the same.

The three dialects share this runtime and differ only in their **labels**. OpenFst reserves label 0 for
epsilon, so each label is shifted by one:

| dialect | label of an item |
| --- | --- |
| Zippy_symbols | the symbol's rank in the program's sorted symbol table, plus one |
| Zippy_bits | the bit, plus one |
| Zippy_bytes | the byte, plus one |

In each dialect label order is item order. The sorted arcs therefore give the canonical path order:
ε first, then by first item. This is the order `Range` slices by and `Fold` visits groups in, so
neither has to sort.

## 2. Operations

Every constructor is a native operation on the automaton. None of them enumerates paths.

| constructor | operation |
| --- | --- |
| `Union`, `Intersection`, `Subtraction` | product walk: merge the two sorted arc lists, recurse on matching labels, `make` the result bottom-up |
| `Restriction` (`x ◁ y`) | the ∩ walk against `y·Σ*`: at a final state of `y`, return `x`'s state whole |
| `Raffination` | the \ walk against `y·Σ*`: at a final state of `y`, return ∅ |
| `Composition` | hang `y` below each final state of `x` (`x·y`, a union with `y` where `x` is final) |
| `Wrap`, `Singleton` | a chain of `make`s above the space (above `{ε}`) |
| `Unwrap` | descend along the path: one binary search per item |
| `Iteration`, `Fold` | one body call per arc of the root, in label order; the n bodies' results are joined by one n-ary merge |
| `TailsUnion` | the n-ary merge of the root's targets |
| `TailsIntersection` | ∩ folded over the root's targets |
| `Fixpoint` | rounds of `cur ∪ body(cur)` until the id repeats |
| `Range` | per-state path counts, then a descent that keeps only the ranks in `[from, until)`: O(depth × branching) |
| `Call` | a C++ function per routine (and per argument count actually used), with `eval`'s self-call short-cut decided by the same syntactic test |

Each binary operation is **memoised** per pair of states, like the computed table of a BDD package.
Work shared between sub-spaces, or between the rounds of a fixpoint, is done once.

**Tabling.** Evaluation is pure: grounded functions are refused, see §3. So two more results are
tabled by what they actually depend on:

- an `Iteration` body, keyed by (site, head, rest state, the body's free variables);
- a routine call, keyed by (variant, arguments).

A group met again costs a hash lookup. That happens in the next round of a fixpoint, or in the next
call of a recursive routine, whenever the group's rest is the same state. Hash-consing is what makes
that "same" frequent. A call still in progress is never in its table. `--no-memo` turns tabling off.

**Where the time went.** Profiling (`perf`) on the benchmark workloads led to three changes:

- **The n-ary merge.** It used to sort every operand's arcs. Now it checks first whether they are
  already in order: an Iteration whose bodies begin with their own head produces them in order.
  Otherwise it counting-sorts them, since labels are small dense integers. This halved a
  transitive-closure workload, from 24.9 to 13.9 ms.
- **Arc access.** Arcs are read through pointers cached when a state is made, not through OpenFst's
  iterator. Taken with the merge change, the 19 TrieBench workloads went from 58 to 42 ms.
- **The table.** Tabled bodies and calls are keyed in one arena with open addressing, not in a map
  with vector keys. Lookups were 31% of a bit-dialect profile, and the bit-dialect TrieBench
  workloads went from 237 to 205 ms.

Two other changes were tried and dropped:

- OpenFst's `PoolAllocator` for the store's states made no difference.
- Bypassing `VectorFst`'s per-arc property bookkeeping needs its private implementation.

## 3. Transpilation

`FstBackend.transpile(p, env)` turns a `WProgram[W]` into a C++ function `zf::S run(zf::Ctx&)` plus a
function per routine variant:

- **straight-line, flat code.** Every node becomes one statement that binds a local. Every binder
  body (`Iteration`, `Fold`, `Fixpoint`) becomes a top-level function, closed over a struct of the
  locals it uses. Two earlier versions were impossible to compile:
  - nested expressions gave one benchmark program a 2.6 MB single expression;
  - nested lambdas gave a bytes→bits translation, nesting about 480 binders, a 40 MB function.

  GCC could not compile either in minutes.
- **common subexpressions** within a block are bound once. The block's bindings do not change and
  evaluation is pure.
- **no data in the code.** Path constants, literals and main's free refs and mentions are bound by
  position at run time (`K`, `L`, `R`, `M` in the data file). Programs that differ only in their
  constants share one compiled function, and a batch compiles each distinct program once.
- **scoping exactly as `eval`'s.** `_` is never bound by a binder, routine parameters are bound
  wholesale (later duplicates win, missing arguments stay unbound), and an unbound name throws when
  evaluation reaches it.
- **grounded functions are refused** (`Unsupported`). They are host closures with no C++
  counterpart.

`FstBackend.Batch` compiles many programs into one binary. That binary links `libzippy_fst`, which
contains OpenFst and Abseil statically, and runs its cases from a data file. Each case is evaluated
in a fresh store, its inputs built before the clock starts, on a thread with a 4 GB stack. A per-case
step and wall-clock budget, a store-size budget and a routine-depth bound turn runaway cases into
verdicts instead of crashes. A binary that dies anyway is resumed after the case it died on.

## 4. OpenFst's algorithms: the second implementation

Every binary operation can also be computed by OpenFst's own algorithms, on standalone copies of the
operands:

| constructor | OpenFst |
| --- | --- |
| `Union` | `Union` → `RmEpsilon` → `Determinize` → `Minimize` |
| `Intersection` | `Intersect` → `Connect` |
| `Subtraction` | `Difference` → `Connect` |
| `Composition` | `Concat` → `RmEpsilon` → `Determinize` → `Minimize` |
| `Restriction` | `Intersect` with `Determinize(Concat(y, Σ*))` |
| `Raffination` | `Difference` with `Determinize(Concat(y, Σ*))` |

- `--crosscheck` computes both and requires `Equivalent` to hold.
- `--lib` evaluates with OpenFst's results, interned back into the store. It is the `openfst-lib`
  column of the benchmark, which measures what the native operations buy.

## 5. Building and running

```bash
git clone https://github.com/google-research/openfst <openfst> && git -C <openfst> checkout 5c887c63a882d608ec3010dba60ab25d57684b02
cmake -S cpp -B <build> -G Ninja -DOPENFST_SOURCE_DIR=<openfst> && cmake --build <build> -j
export ZIPPY_FST=<build>                 # FstBackend finds libzippy_fst here; the compiler is the `cxx` tool
sbt 'testOnly morkl.FstBackendCheck'     # skipped, saying why, when the runtime or a compiler is missing
```

Every evaluation of a test run on the back-end:

```bash
sbt 'set Test / javaOptions ++= Seq("-Dzippy.words.capture=<cases>", "-Dzippy.words.oracle.maxPaths=5000000")' 'testOnly morkl.*'
sbt exportTestRuntime
java -Xss512M -cp "$(cat target/test-runtime/classpath.txt)" morkl.FstRun <cases> <work>
```

`-Dzippy.words.capture` (WordsOracle.scala) records every distinct top-level evaluation of `eval`,
`evalI` and `execZ` that passes the oracle's filters: program, inputs, value and time.
`FstRun` replays them in thirteen **targets**, each compared with the recorded value, encoded:

- Zippy_symbols directly;
- the twelve translations of the words oracle: Fibonacci bits (recursive and unrolled), NUL-terminated
  bytes (recursive and unrolled), interned 4- and 1-byte ids, then bits→bytes, bits→symbols,
  bytes→bits and bytes→symbols on translated programs.

Options select targets, suites, executors and a sample of cases. `--reps` repeats evaluations for
timing, `--jvm` times `eval`, `evalI` and `execZ` on the same cases, and `--runner` passes
`--crosscheck`, `--lib` or `--no-memo` to the runners.

## 6. Results

All runs below are from one `cpu-h4d-xlarge` compute node, on 2026-10-29:

- 2 × AMD EPYC 9B45 (192 cores), 1.4 TiB RAM, Ubuntu 24.04.5;
- GCC 13.3.0 (generated code at `-O0`, the runtime at `-O2`), CMake 3.28.3, OpenJDK 21.0.12;
- OpenFst `5c887c63` (2026-10-26) with the Abseil it fetches (20260817.0);
- the tree's own toolchain: sbt 2.0.8, z3 5.1.0, Vampire 5.1.0, egglog 3.0.0.

### 6.1 Every test on the back-end

The full suite ran once with every top-level evaluation captured: `-Dzippy.words.capture`, with
`maxPaths` raised to 5,000,000.

- **The suite itself:** 779 tests, in 31:14. The same five tests fail as without the hook, and all
  five already failed at `5afad8a`, before this work (docs/WORDS.md §5).
- **Evaluations:** 91 suites made 3,086,925 top-level evaluations. 226,772 of them are distinct
  (program, inputs) pairs and were captured. The rest are:
  - 2,819,260 repeats of a captured pair;
  - 40,693 evaluations of programs with grounded functions, which are refused (§3);
  - 200 evaluations with an unbound free variable.

  None was too large.

A test sees the back-end only through the values of its evaluations. Evaluation is deterministic, so
if every distinct evaluation of a run gives the same value on the back-end as on `eval`, every
assertion over those values holds on the back-end as well.

**Thirteen targets.** Every captured case ran on the back-end in every target of §5: 2,948,029 C++
evaluations from 6,067 binaries, in 29:05 on the node. That time includes translating,
transpiling and compiling. **Every evaluation agrees with `eval`.** `interned1` has 7 fewer cases
because they have more than 256 symbols and no one-byte code.

| target | dialect | cases | pass |
| --- | --- | ---: | ---: |
| symbols | symbols | 226,772 | 226,772 |
| fibonacci | bits | 226,772 | 226,772 |
| fibonacci-unrolled | bits | 226,772 | 226,772 |
| cstring | bytes | 226,772 | 226,772 |
| cstring-unrolled | bytes | 226,772 | 226,772 |
| interned4 | bytes | 226,772 | 226,772 |
| interned1 | bytes | 226,765 | 226,765 |
| bits->bytes(fibonacci) | bytes | 226,772 | 226,772 |
| bits->symbols(fibonacci) | symbols | 226,772 | 226,772 |
| bytes->symbols(bits->bytes(fibonacci)) | symbols | 226,772 | 226,772 |
| bytes->bits(cstring) | bits | 226,772 | 226,772 |
| bytes->symbols(cstring) | symbols | 226,772 | 226,772 |
| bytes->bits(interned4) | bits | 226,772 | 226,772 |

Summed over the 226,765 cases every target ran, the evaluation times show what each code costs at
run time compared with Zippy_symbols itself.

| target | dialect | C++ evaluation, total | × symbols |
| --- | --- | ---: | ---: |
| symbols | symbols | 505 ms | 1.00 |
| interned1 | bytes | 362 ms | 0.72 |
| bytes->symbols(cstring) | symbols | 1,272 ms | 2.52 |
| cstring-unrolled | bytes | 1,611 ms | 3.19 |
| cstring | bytes | 1,642 ms | 3.25 |
| interned4 | bytes | 1,891 ms | 3.74 |
| bits->symbols(fibonacci) | symbols | 2,229 ms | 4.41 |
| bytes->symbols(bits->bytes(fibonacci)) | symbols | 2,318 ms | 4.59 |
| bits->bytes(fibonacci) | bytes | 2,355 ms | 4.66 |
| fibonacci | bits | 2,857 ms | 5.66 |
| fibonacci-unrolled | bits | 3,038 ms | 6.02 |
| bytes->bits(cstring) | bits | 9,691 ms | 19.19 |
| bytes->bits(interned4) | bits | 23,280 ms | 46.09 |

Two readings of this table:

- **The one-byte interned code is faster than symbols.** It translates node for node, and its alphabet
  never exceeds 256 labels.
- **The bit targets pay for one binder per bit.** One-to-eight from bytes turns each byte binder into
  eight nested bit binders, and decodes a 4-byte interned id in 32 steps.

For scale: the same 226,772 evaluations took 19.6 s in `eval` when the test run recorded them. That is
a single, partly cold run on the JVM, against 0.51 s for the first C++ run in symbols. §6.2 has
like-for-like, best-of-N timings.

**`evalI` and `execZ` too.** A second full run also hooked the top of `evalI` and `execZ`.

- **The suite itself:** 787 tests, now including FstBackendCheck, in 43:24. The five failures above
  recur, plus ZipperScaleBench's "`x \ x` is instant" assertion, because the observation runs inside
  its timed call.
- **Evaluations:** 30,946,863 top-level evaluations observed, 560,725 distinct. Of those, 334,006
  were first met by `evalI` (333,951) or `execZ` (55) rather than `eval`, across 19 suites;
  ProgramExpressivity alone accounts for 324,988.
- **On the back-end:** those 334,006 ran in four targets, symbols, `fibonacci`, `cstring` and
  `interned4`. That is 1,336,024 evaluations, **all equal to the recorded values**.

**Cross-check.** `--crosscheck` recomputes every native binary operation of a case with OpenFst's
algorithms (§4) and compares the two with `Equivalent`. It was run over every captured case in four
targets, one per code and dialect: 907,088 evaluations. All of them agree.

| target | dialect | cases | pass |
| --- | --- | ---: | ---: |
| symbols | symbols | 226,772 | 226,772 |
| fibonacci | bits | 226,772 | 226,772 |
| cstring | bytes | 226,772 | 226,772 |
| interned4 | bytes | 226,772 | 226,772 |

### 6.2 Every benchmark on the back-end

The benchmark suites ran once more with every top-level evaluation of `eval`, `evalI` and `execZ`
captured, and with no per-program cap, so that every scale of every workload was kept. The suites were
TrieBench, GraphBench, SubgraphHoistBench, SCOptBench, AblationStages, ZipperScaleBench,
RecursionLoweringBench, ExecutorOverheadBench and CorpusRuntimes.

- **Captured:** 2,669,679 evaluations were observed and 859,316 of them are distinct.
- **One failure:** ZipperScaleBench's "`x \ x` is instant" assertion trips in capture mode, because the
  observation runs inside the timed call. It passes without the hook.

**Correctness.** The 533 workloads of the seven benchmark suites with large inputs (all but
CorpusRuntimes and ExecutorOverheadBench, whose small programs §6.1 already covers) ran in all
thirteen targets:

| target | dialect | workloads | pass | C++ total | × symbols |
| --- | --- | ---: | ---: | ---: | ---: |
| symbols | symbols | 533 | 533 | 176 ms | 1.00 |
| fibonacci | bits | 533 | 533 | 756 ms | 4.30 |
| fibonacci-unrolled | bits | 533 | 533 | 751 ms | 4.28 |
| cstring | bytes | 533 | 533 | 346 ms | 1.97 |
| cstring-unrolled | bytes | 533 | 533 | 363 ms | 2.07 |
| interned4 | bytes | 533 | 533 | 680 ms | 3.87 |
| interned1 | bytes | 526 | 526 | 167 ms | 0.95 |
| bits->bytes(fibonacci) | bytes | 533 | 533 | 767 ms | 4.37 |
| bits->symbols(fibonacci) | symbols | 533 | 533 | 767 ms | 4.37 |
| bytes->symbols(bits->bytes(fibonacci)) | symbols | 533 | 533 | 759 ms | 4.32 |
| bytes->bits(cstring) | bits | 533 | 533 | 3,053 ms | 17.39 |
| bytes->symbols(cstring) | symbols | 533 | 533 | 359 ms | 2.04 |
| bytes->bits(interned4) | bits | 533 | 533 | 7,967 ms | 45.38 |

That is 6,922 evaluations, **all equal to the recorded values**. The "C++ total" column is single runs,
summed over the 526 workloads every target ran.

**Timings.** Each workload was timed best-of-5:

- **On the JVM:** `eval`, `evalI` and `execZ`, after a warm-up, with inputs resident.
- **On the back-end:** a fresh store per repetition, inputs built before the clock starts.

The columns:

- **C++ no-memo:** tabling off.
- **C++ openfst-lib:** every binary operation by OpenFst's own algorithms, best-of-3.
- **bits / bytes:** the same workload in the Fibonacci, NUL-terminated and interned codes.

Times are summed per suite, in milliseconds. The last column is the geometric mean, over a suite's
workloads, of C++ time / `evalI` time: below 1 means C++ is faster.

| suite | workloads | `eval` | `evalI` | `execZ` | C++ symbols | C++ no-memo | C++ openfst-lib | C++ bits | C++ bytes (cstring) | C++ bytes (interned4) | C++ / `evalI` (geo. mean) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AblationStages | 446 | 37.8 | 4.9 | 4.9 | 1.6 | 1.8 | 134.6 | 11.8 | 4.8 | 7.0 | 1.16 |
| GraphBench | 11 | 632.6 | 32.1 | 25.8 | 9.3 | 9.9 | 1,190.6 | 38.3 | 16.3 | 25.0 | 0.82 |
| RecursionLoweringBench | 11 | 168.7 | 2.5 | 5.2 | 2.1 | 2.1 | 337.4 | 8.1 | 3.8 | 5.1 | 0.85 |
| SCOptBench | 6 | 392.5 | 19.8 | 19.6 | 6.0 | 6.7 | 530.1 | 24.8 | 10.7 | 16.3 | 0.31 |
| SubgraphHoistBench | 4 | 41.2 | 3.4 | 3.4 | 1.1 | 1.3 | 151.3 | 7.9 | 3.3 | 4.7 | 0.46 |
| TrieBench | 19 | 5,545.2 | 149.5 | 148.4 | 39.4 | 50.3 | 11,747.3 | 203.3 | 81.5 | 134.2 | 0.60 |
| ZipperScaleBench | 36 | 1,298.4 | 200.6 | 143.9 | 99.9 | 100.0 | 4,390.3 | 425.4 | 205.1 | 385.5 | 0.54 |
| **all** | **533** | **8,116.4** | **412.8** | **351.2** | **159.3** | **172.3** | **18,481.6** | **719.7** | **325.6** | **577.8** | |

What the table shows:

- **Zippy_symbols on the back-end against the JVM.** In total it is 2.6× faster than `evalI`, 2.2× faster
  than `execZ` and 51× faster than `eval`. Per workload it beats `evalI` in every suite but
  AblationStages, whose 446 workloads are mostly tiny: there both take a few microseconds and C++ is
  16% slower on the geometric mean.
- **The bit and byte dialects.** Run natively on the same workloads, they cost 2× (NUL-terminated
  bytes), 3.6× (interned bytes) and 4.5× (Fibonacci bits) the symbols time. They are still faster
  than `eval` throughout, and NUL-terminated bytes still beat `evalI` in total.
- **Tabling** is worth 8% overall, and 22% on TrieBench (50.3 → 39.4 ms).
- **OpenFst's own algorithms** (`--lib`) are 116× slower than the native operations. Each operation
  copies its operands out of the store, builds the result through epsilon removal, determinisation
  and minimisation, and interns it back. They are the right second implementation for checking, and
  the wrong one for running.

The largest workloads, by the slower of `evalI` and C++ symbols:

| suite | result paths | `eval` ms | `evalI` ms | `execZ` ms | C++ ms | `evalI` / C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ZipperScaleBench | 300 | 33.60 | 41.07 | 0.09 | 9.98 | 4.1× |
| TrieBench | 31 | 118.00 | 36.06 | 35.84 | 1.89 | 19.1× |
| TrieBench | 5,888 | 756.99 | 35.92 | 34.68 | 7.14 | 5.0× |
| ZipperScaleBench | 400 | 74.78 | 32.47 | 0.23 | 20.91 | 1.6× |
| GraphBench | 3,852 | 421.41 | 18.92 | 12.59 | 4.58 | 4.1× |
| TrieBench | 321 | 184.68 | 16.92 | 16.91 | 5.59 | 3.0× |
| TrieBench | 12 | 40.64 | 15.65 | 15.92 | 0.93 | 16.8× |
| TrieBench | 8,256 | 1,986.53 | 15.39 | 15.69 | 11.14 | 1.4× |
| ZipperScaleBench | 30,000 | 9.21 | 12.62 | 14.06 | 2.63 | 4.8× |
| ZipperScaleBench | 30,000 | 8.49 | 10.78 | 11.03 | 5.44 | 2.0× |
| TrieBench | 151 | 68.53 | 9.86 | 9.56 | 3.18 | 3.1× |
| SCOptBench | 1,960 | 101.58 | 8.01 | 7.90 | 1.93 | 4.1× |
| TrieBench | 1,960 | 118.33 | 7.87 | 7.91 | 1.93 | 4.1× |
| SCOptBench | 3,852 | 277.92 | 7.82 | 7.94 | 3.19 | 2.5× |
| ZipperScaleBench | 27,000 | 3.85 | 7.75 | 9.07 | 1.14 | 6.8× |

Two ZipperScaleBench rows show where fusion wins: a 300- and a 400-path result met from large operands.
`execZ` never builds the intermediate space there. It is 90–110× faster than the back-end on them,
and faster still than `evalI` (§7).

CorpusRuntimes and ExecutorOverheadBench have many small programs: 748,648 and 110,135 distinct cases.
Every 50th case was timed the same way:

| suite | sampled workloads | `eval` | `evalI` | `execZ` | C++ symbols | C++ bits | C++ bytes (cstring) | C++ bytes (interned4) | C++ / `evalI` (geo. mean) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CorpusRuntimes | 14,973 | 228.5 | 45.6 | 53.8 | 29.6 | 201.3 | 113.6 | 129.0 | 0.98 |
| ExecutorOverheadBench | 2,203 | 27.0 | 4.9 | 5.8 | 4.0 | 27.4 | 15.6 | 17.6 | 1.09 |
| **all** | **17,176** | **255.5** | **50.5** | **59.6** | **33.6** | **228.7** | **129.2** | **146.6** | |

All 68,704 evaluations pass. The programs average a few microseconds on every executor, and the back-end
is 1.5× faster than `evalI` in total and level with it per workload.

Compilation is a one-off cost, separate from the timings above:

| run | binaries | distinct programs | evaluations | C++ generated | compile (CPU s) | slowest binary (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| benchmark workloads, thirteen targets | 33 | 285 | 6,922 | 126.5 MB | 299 | 72.7 |
| benchmark timings, four targets | 5 | 141 | 2,132 | 6.3 MB | 24 | 10.0 |
| sampled small programs, four targets | 23 | 3,933 | 68,704 | 24.4 MB | 122 | 8.3 |

Programs that differ only in their constants share one compiled function. So 533 benchmark workloads
in four targets are 141 programs, and 17,176 corpus cases in four targets are 3,933.

### 6.3 The cornerstones

[cpp/cornerstones/](../cpp/cornerstones/README.md) holds the C++ of EquivPipelineTest's seven
cornerstones, generated by `Test/runMain morkl.CornerstoneFst`:
- **One directory per stone,** with every one of the thirteen targets as three files: the program in
  the target's dialect (`.zippy`), a standalone translation unit (`.cc`) and its inputs (`.dat`).
- **All 91 build and run on their own,** and each value has the size of `eval`'s.

Each stone was timed at the pipeline's size and on larger inputs. All 285 evaluations (22 workloads in
thirteen targets) equal `eval`'s value. Cross-checked against OpenFst's algorithms operation by
operation, 283 agree throughout; the other two (puzzle15's layer 8 at bit level) ran past the 10-minute
budget. Times are best of 20, in milliseconds:

| stone | size | input paths | value paths | `eval` | `evalI` | `execZ` | C++ | C++ untabled | C++ OpenFst algorithms | `evalI` / C++ | `execZ` / C++ |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aunt | pipeline | 33 | 3 | 0.223 | 0.142 | 0.0888 | 0.0051 | 0.0045 | 0.337 | 28.0× | 17.5× |
| aunt | 200 people | 1,384 | 772 | 55.4 | 0.663 | 0.520 | 0.453 | 0.453 | 121.0 | 1.5× | 1.1× |
| aunt | 1000 people | 6,984 | 3,857 | 1,685 | 2.552 | 2.569 | 3.129 | 3.166 | 2,964 | 0.82× | 0.82× |
| datalog-sn | pipeline | 3 | 6 | 0.153 | 0.0828 | 0.0387 | 0.0047 | 0.0036 | 0.572 | 17.5× | 8.2× |
| datalog-sn | chain 32 | 31 | 496 | 3.935 | 0.570 | 0.566 | 0.534 | 0.460 | 113.6 | 1.1× | 1.1× |
| datalog-sn | random 64/96 | 95 | 998 | 8.785 | 1.079 | 1.081 | 0.410 | 0.371 | 125.0 | 2.6× | 2.6× |
| gol | pipeline | 3 | 3 | 0.692 | 0.425 | 0.268 | 0.0376 | 0.0412 | 3.149 | 11.3× | 7.1× |
| gol | glider | 5 | 5 | 0.769 | 0.180 | 0.171 | 0.0619 | 0.0663 | 4.755 | 2.9× | 2.8× |
| gol | soup 8x8 | 23 | 23 | 2.535 | 0.602 | 0.581 | 0.273 | 0.278 | 20.1 | 2.2× | 2.1× |
| gol | soup 16x16 | 88 | 92 | 15.0 | 2.076 | 2.050 | 0.970 | 1.002 | 69.9 | 2.1× | 2.1× |
| puzzle15 | pipeline | 1 | 2 | 17.6 | 4.482 | 4.466 | 0.463 | 0.855 | 138.8 | 9.7× | 9.7× |
| puzzle15 | layer 4 | 24 | 64 | 459.1 | 116.1 | 117.3 | 7.313 | 20.0 | 1,917 | 15.9× | 16.0× |
| puzzle15 | layer 8 | 446 | 1,158 | 8,557 | 2,189 | 2,193 | 134.8 | 376.4 | 20,916 | 16.2× | 16.3× |
| temperature | pipeline | 16 | 9 | 0.0013 | 0.0006 | 0.0159 | 0.0005 | 0.0005 | 0.0778 | 1.2× | 33.1× |
| temperature | 256 cells | 256 | 129 | 0.0150 | 0.0001 | 0.0088 | 0.0008 | 0.0008 | 0.300 | 0.17× | 11.3× |
| temperature | 4096 cells | 4,096 | 2,049 | 0.437 | 0.0002 | 0.0027 | 0.0011 | 0.0011 | 2.378 | 0.15× | 2.5× |
| temperature | NOAA slice | 2,592 | 1,152 | 0.175 | 0.0012 | 0.0024 | 0.0003 | 0.0003 | 0.927 | 4.4× | 9.1× |
| nqueens | pipeline | 0 | 32 | 0.947 | 0.257 | 0.231 | 0.0860 | 0.0798 | 7.414 | 3.0× | 2.7× |
| nqueens | n=6 | 0 | 144 | 21.3 | 1.741 | 1.734 | 0.589 | 0.689 | 41.3 | 3.0× | 2.9× |
| nqueens | n=8 | 0 | 5,888 | 785.7 | 34.3 | 34.1 | 6.943 | 9.309 | 443.9 | 4.9× | 4.9× |
| puzzle3-full | pipeline | 0 | 12 | 21.0 | 7.751 | 7.699 | 0.193 | 1.981 | 35.1 | 40.1× | 39.9× |
| puzzle3-full | 2x3 | 0 | 360 | 4,515 | 1,447 | 1,447 | 5.450 | 302.9 | 1,219 | 265.6× | 265.6× |

Over the 22 workloads C++ totals 162 ms, against 3,809 ms for `evalI`, 3,814 ms for `execZ` and
16,151 ms for `eval`. Per workload it is 4.1× faster than `evalI` (geometric mean), and 9.6× at the
pipeline's sizes.

- **The iteration table** does most of the work on puzzle3-full, whose Fixpoint re-expands every board
  each round.
- **aunt at 1,000 people** is the one workload where `evalI` is faster.

The README there also has the times in every target and the code sizes. One file, puzzle15's
bytes→bits(interned4), is 84 MB: binder environments grow with the square of the nesting depth.

## 7. Limits

- **Grounded functions** (`GroundedPS`/`GroundedSS`/`GroundedPP`/`GroundedSP`) are refused.
- **Labels are `int32`.** A symbol table can have up to 2³¹ − 2 symbols.
- **Path counts** saturate at 2⁶², and `Range` reads a size above 2³¹ − 1 as 2³¹ − 1. That is
  `eval`'s own `Int` size.
- **Stores are per evaluation.** Nothing is shared between evaluations, so a test that evaluates
  related programs pays for each in full.
- **Timings are of evaluation only.** Inputs are built into the store before the clock starts,
  matching the JVM benchmarks' resident inputs. Compilation is reported separately.
- **No fusion.** `(A ∪ B) ∩ C` builds `A ∪ B` before meeting it with `C`, as `evalI` does. `execZ`'s
  fused zipper never builds it, and beats both when the result is much smaller than the operands.
- **Coverage of a test run** is that of the capture: every evaluation by `eval`, `evalI` and `execZ`,
  except those of programs with grounded functions (40,693 in the full suite). The op-graph
  executors (`exec`, `execT`) run a compiled graph, not a `Space`, and are not hooked; the suites
  compare them with `eval` on the same programs.
