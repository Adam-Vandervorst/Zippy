# The C++ back-end over OpenFst

Zippy programs in all three dialects — Zippy_symbols (`Space`), Zippy_bits and Zippy_bytes (docs/WORDS.md)
— can be compiled to C++ and run on [OpenFst](https://github.com/google-research/openfst). This back-end
replaces the trie with a finite-state automaton.
- **What it compiles.** The program's plan (`Plan.scala`): the optimized operation graphs `execT`
  interprets, after the front end both compiled back-ends share (docs/PATHMAP.md §2).
- **What it emits.** Binders become loops. The set algebra between two stored values becomes one
  lazily composed automaton, walked once.
- **Where values live.** Stored values are states of one hash-consed OpenFst `VectorFst`.

| file | what it is |
| --- | --- |
| [`cpp/zippy_fst.h`](../cpp/zippy_fst.h) | what compiled programs are written against: the store's inline reads, the lazy views, `mat`, loops (no OpenFst in it) |
| [`cpp/zippy_fst.cc`](../cpp/zippy_fst.cc) | the store and its memoised operations, OpenFst's algorithms as a second implementation, the batch runner |
| [`cpp/CMakeLists.txt`](../cpp/CMakeLists.txt) | builds `libzippy_fst`, with OpenFst (and the Abseil it fetches) as a sub-project |
| [`src/main/scala/Plan.scala`](../src/main/scala/Plan.scala) | the front end this back-end, the Rust one and `execT` share |
| [`src/main/scala/FstBackend.scala`](../src/main/scala/FstBackend.scala) | the compiler (a plan to C++), the dialects' labels, batches (compile, run, decode) |
| [`src/main/scala/FstRun.scala`](../src/main/scala/FstRun.scala) | replays a captured test run on the back-end, in thirteen targets (`--backend pm` replays it on the Rust back-end, [docs/PATHMAP.md](PATHMAP.md)) |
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

## 2. Compilation

`FstBackend.transpile(p, env, labels)` compiles from the artifact the operation-graph executor (`execT`)
runs, not from the expression tree:

1. **One front end for the three dialects.** Bits and bytes are read as symbols, item for item
   (`BitsAsSymbols`, `BytesAsSymbols`). The program is unchanged, and the dialect only decides the
   labels.
2. **One plan for the compiled back-ends and `execT`** (`FstBackend.plan`, Plan.scala; docs/PATHMAP.md
   §2 describes each step):
   - lowering, with bounded inlining by simultaneous substitution;
   - tabling as a trie;
   - the stationary-argument rule;
   - static-argument hoisting;
   - `simplify` (the identities of ∅ and ε, constant folding over literals and constant paths, path
     fusion, loop-invariant code motion, distributivity of concatenation over union), then `transpile`
     and `optimize`. A value no loop around it
     reads ends up outside them all, as `T · v`: `T` is the loops over the guard, a test (`Plan.test`).
     It compiles to `zf::has_groups(st, x) ? v : ∅`, or to `zf::has_depth`, a search that stops at the
     first path deep enough. Over `x <| Y` or `x \| Y` (one-label `Y`) it is `zf::has_depth_in`, over
     `x`'s own arcs, so the restriction is not computed (timings and replays: docs/PATHMAP.md §7 step 7);
   - delta Fixpoints, with the additivity of the plan's routines.
   - Inlining every acyclic routine, as `lowerCalls` does by default, is exponential in the
     translated programs. Their Iterations are chains of decoder routines, each calling the next
     once per item, and puzzle15 in `fibonacci-unrolled` came to 915 MB of C++.
   - A call is inlined by one simultaneous, capture-avoiding substitution (`Subst.apply`), binding
     parameters as `eval`'s `Call` does. MORKL's `Lower.inline` substituted one parameter at a time.
     An argument that names a later parameter was then substituted twice: for `f(q; s0, s1) = s0`, the
     call `f("a.b"; S"s1", X)` became `X` instead of `S"s1"`. The replay of SpatialSoundnessHunt's
     random programs found this (§6.1), and `Lower.inline` now substitutes simultaneously. A routine
     whose body has free names of its own is not inlined, since `eval` leaves those unbound in a callee.
3. **Each graph is emitted as C++**, a node's code written where the node is first needed, so a
   node nothing reads costs nothing:
   - **Loops.** An `Iteration` or `Fold` scope is a `for` over the arcs of its source. A `Fixpoint`
     is a `for (;;)` until the state id stops changing; a `DeltaFixpoint` loops until the round adds
     nothing, its step reading only the last round's new paths. Binders are plain locals: the head is
     the arc's label and the group's rest is the arc's target, so binding it is free.
   - **Filtered sources.** A loop over `x <| Y` or `x \| Y`, for a constant set `Y` of one-item paths,
     runs over `x`'s arcs and skips the labels outside (or inside) `Y`. Neither operation is computed.
   - **Results built from arcs.** A loop whose body wraps its result in its own head (`Wrap(X, h)`,
     `h x X`) adds one arc per group. Heads arrive in order, so those arcs already form the result
     state; nothing is merged.
   - **One lazy automaton per materialization.** The set algebra between two materializations is a
     single view, described in §3.
   - **Materialization only where it must happen:** a value used twice or inside a loop, a scope's
     result, a routine argument, `Range`'s operand, the right operand of a `Composition`, a loop's
     source.
   - **Routines are C++ functions.** A stationary self-call is `(<arguments equal parameters>) ?
     kEmpty : rN(…)`, an O(1) test per argument, since equal stored spaces are one state.
   - **Deep nests are outlined.** When loops nest 20 deep in one function, the next loop becomes a
     function of its own. Its parameters are exactly the outer values it reads. A C++ compiler's
     time grows with the depth of a function's nested scopes. The bytes→bits(interned4) translation
     of the 15-puzzle nests about a thousand loops, and as one function it took GCC 5 minutes at
     `-O0` and over 40 at `-O2`. Outlined, it takes 81 s at `-O2`.

**No tables.** The first versions tabled Iteration groups, whole nested loops and routine calls by what
they read. The plan now saves that work in the front end: old paths through delta Fixpoints, a head's
repeated work through tabling as a trie, a recursion's invariant work through static-argument
hoisting. The store keeps its own memos of operations on stored states: a hash-consed store's
computed table, not a cache of the program's results.

**What the compiler knows is in the code.** Path constants are `static const zf::Path` definitions.
Literal spaces are states of the evaluation's store, so they are built per evaluation, by the program's
`init`, before the clock starts. A constant's singleton is a literal. `Range`'s bounds are normalized
where they alone decide it (the operand, ∅, or `st.take(x, from, until)`). The only run-time inputs are
main's free refs and mentions (`R`, `M`). An unbound name, or an undefined routine, throws where
evaluation reaches it, as in `eval`.

`FstBackend.Batch` compiles many programs into one binary, at `-O2`, and runs their cases from a
data file. The binary links `libzippy_fst`, which contains OpenFst and Abseil statically.
- Each case is evaluated in a fresh store, with its inputs built before the clock starts, on a thread
  with a 4 GB stack.
- A step and wall-clock budget, a store-size budget and a routine-depth bound turn a runaway case
  into a verdict.
- A binary that dies anyway is resumed after the case it died on.

## 3. Lazy automata

A **view** is a value describing an automaton built from other automata. It is one C++ type per
fused expression, such as `Int<Sub<UnionN<Res<Base, UnionN<Res<Base, Base>>>>, Base>, Base>` for aunt's
loop body, and
its **state** is the tuple of its operands' states:

| view | constructor | state |
| --- | --- | --- |
| `Base` | a stored space | its state id |
| `Uni`, `Int`, `Sub` | `\/`, `/\`, `\` | both operands' states |
| `UnionN<Base>` | a union of three or more operands | their stored states, merged k ways with a heap |
| `Res` | restriction | both, and a flag once the prefix side has accepted (then the left side is kept whole) |
| `Raf` | raffination | both; a state whose right side accepts is dead |
| `Cat` | `x`, the right side stored | (left state, B, the union of the B-states reached past each point where the left accepted). The union is one stored state, so a state is three ints however deep compositions nest |
| `Wrap` | `Wrap`, `Singleton`, `h x X` | the path still to come, then the operand |
| `UnionN` | `TailsUnion` | the root's children; `TailsUnion` of a `UnionN` is one flat `UnionN` again |
| `IntN` | `TailsIntersection` | the stored operand's children |

`Unwrap` is not a view: it is the operand's **derivative**, one `step` per path item.

Each view knows:
- `final`, whether it accepts ε;
- `dead`, whether it is empty by its structure;
- `base(s)`, whether a state is exactly one stored state. Then it is taken by id and never walked, as
  the zipper executor takes a `Lit` by pointer.
- its children, in label order, as an iterator whose child states are of the same type.

`zf::mat` walks a view once and builds each result state bottom-up through the store's unique
table, memoised so that a DAG is walked as a DAG. There are three cases:
- **A view of exactly two stored states** (`Uni<Base, Base>`, `Cat<Base>`, `UnionN<Base>`, …) is handed
  to the store's own memoised operation.
- **Any other view built from stored states alone** is memoised for the whole evaluation, one table
  per view type. Like the computed table of a BDD package, it is shared across materializations:
  the next round of a fixpoint and the next group of a loop meet most of their states again.
- **A view holding a path** (`Wrap`, whose state points into a path the generated code holds) is
  memoised per walk, since the same pointer can later hold another path.

A `Fixpoint` round stores its step, one fused walk, and unions it with `cur` through the store, so
that union's memo also outlives the round.

Deadness is only structural: `x /\ y` can be live in structure and empty in fact. Every walk is
correct regardless, since an empty child materializes to nothing. `TailsIntersection` is the
exception, because its *set of groups* matters: an empty group would empty the intersection. It
therefore stores its operand and intersects the groups that are really there. A random program in
FstBackendCheck caught the version that did not.

**Where the time went.** `perf` on the cornerstones and the benchmarks settled these choices:

| change | effect |
| --- | --- |
| bounded inlining | puzzle15 `fibonacci-unrolled`: 915 MB of C++ to 7.0 MB |
| routines called in loops stay tabled functions, nested loops are tabled whole | n-queens n=8: 29.6 ms to 6.6 ms (`aoe(q, k, n)` is computed once per `q`) |
| a `Cat` state is three ints (its B-tails one stored union) | gol on a 16×16 soup: 1.79 to 0.76 ms; puzzle15 layer 8: 225 to 106 ms |
| a union of three or more operands is one k-way merge of their stored values, not a binary tree of views | puzzle15 in `fibonacci`: 15.0 to 3.7 ms (its `superpose` is a union of sixteen alternatives) |
| views of stored states memoised for the whole evaluation, and a fixpoint's union with `cur` done by the store | the transitive closures of GraphBench and SCOptBench: 12.9 to 6.8 ms and 11.2 to 5.3 ms |
| nested `TailsUnion`s stay one flat union | aunt at 1,000 people in bytes→bits(interned4): 15.5 s to about 60 ms (a symbol's `TailsUnion` there is 32 bit-level ones) |
| loops nested 20 deep are outlined | the deepest translated program: over 40 minutes of `-O2` compilation to 81 s |

In what remains of those profiles, `Store::make` (hash-consing into `VectorFst`, OpenFst's arc
bookkeeping included) is the largest single cost, 9–15%.

## 4. OpenFst's algorithms: the second implementation

Every materialization can also be computed by OpenFst's own algorithms, on standalone copies of the
stored operands. Each view describes itself as the composition of algorithms it denotes:

| view | OpenFst |
| --- | --- |
| `Uni`, `UnionN` | `Union` → `RmEpsilon` → `Determinize` → `Minimize` |
| `Int`, `IntN` | `Intersect` → `Connect` |
| `Sub` | `Difference` → `Connect` |
| `Cat`, `Wrap` | `Concat` → `RmEpsilon` → `Determinize` → `Minimize` |
| `Res` | `Intersect` with `Determinize(Concat(y, Σ*))` |
| `Raf` | `Difference` with `Determinize(Concat(y, Σ*))` |

- `--crosscheck` computes both and requires `Equivalent` to hold, at every materialization and at
  every loop's union of group results.
- `--lib` evaluates with OpenFst's results, interned back into the store. It is the "OpenFst
  algorithms" column of the benchmarks, which measures what the native walk buys.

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

The translations take the case's program after the plan's `simplify` has run on it at the symbol
level (`Plan.simplifyProgram`). That is where a loop's head is one item, and a `TailsUnion` drops one
(docs/PATHMAP.md §2). A loop whose body reads neither its head nor its rest, such as `simplify`'s guard,
translates to one over the target's first items.
`-Dzippy.translate.simplify=false` translates the program as captured.

Options select targets, suites, executors and a sample of cases:
- `--reps` repeats evaluations for timing; the best, first, mean and standard deviation are reported.
- `--jvm` times `eval`, `evalI` and `execZ` on the same cases.
- `--opt` sets the generated code's optimization level (`-O2`).
- `--runner` passes `--crosscheck` or `--lib` to the runners.
- `--backend plan` interprets each job's plan with `execT` instead of compiling it.
- The cornerstones' code and timing cases come from `Test/runMain morkl.CornerstoneFst <dir>` (§6.3).

## 6. Results

All runs below are from `cpu-h4d-xlarge` compute nodes, on 2026-10-29:

- 2 × AMD EPYC 9B45 (192 cores), 1.4 TiB RAM, Ubuntu 24.04.5;
- GCC 13.3.0, CMake 3.28.3, OpenJDK 21.0.12. Generated code is compiled at `-O2` for every timing and
  at `-O1` for the correctness replays; the runtime is at `-O2`.
- OpenFst `5c887c63` (2026-10-26) with the Abseil it fetches (20260817.0);
- the tree's own toolchain: sbt 2.0.8, z3 5.1.0, Vampire 5.1.0, egglog 3.0.0.

**"Before"** in the tables is this back-end's first version, measured the same way on the same
workloads. It transpiled the expression tree: one memoised store operation per node, every binder
body a function closed over an environment struct, and every Iteration body and call tabled.

### 6.0 Without tables (2026-10-30)

The back-end now compiles the shared plan (§2) and keeps no tables. These runs are from 2026-10-30, on the
same node type and toolchains, with 5 repetitions per timing: the best, mean and standard deviation are
recorded. §6.1–6.3 below are the tabled build of 2026-10-29, which the tables here compare with.
docs/PATHMAP.md §6 has the same runs from the Rust back-end's side, and §7 the steps from one build to
the other.

**Every test and benchmark** (new captures of this tree), each case's value compared, encoded, with
`eval`'s in every target, on the final build:

| run | cases | evaluations | pass |
| --- | ---: | ---: | ---: |
| tests (`eval`), thirteen targets | 226,719 | 2,881,562 | 2,881,562 |
| tests first seen by `evalI` or `execZ`, four targets | 334,006 | 1,336,024 | 1,336,024 |
| benchmarks, thirteen targets | 533 | 6,921 | 6,921 |

No evaluation failed. `lenprefix` refuses the cases that use `Range` or `Fold` (65,785 tests and 8
benchmarks). The replays found five bugs in the plan and the code generators, each fixed with a test
(docs/PATHMAP.md §6.1). One was here: literal spaces written into the code as one braced list of
`zf::Path` objects took GCC 75 GB per batch. They are now plain label arrays (`LNd`, `LNe`), built by
`init`.

**The cornerstones**, every target, timed on an idle node: 18,818 ms in all thirteen targets. In the
twelve targets the tabled build had (`lenprefix` replaced `interned1`), it is 18,418 ms, against 25,088
ms with tables (1.36×). Per stone and target, the tabled time over today's:

| stone | symbols | fibonacci | cstring | interned4 | fibonacci-unrolled | cstring-unrolled | bytes→bits(cstring) | bytes→bits(interned4) | all twelve |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aunt | 1.0× | 1.8× | 1.6× | 0.98× | 1.5× | 1.5× | 1.4× | 0.92× | 1.4× |
| datalog-sn | 1.2× | 1.4× | 1.3× | 1.1× | 1.1× | 1.2× | 1.5× | 1.3× | 1.3× |
| gol | 0.80× | 1.1× | 0.94× | 0.77× | 0.95× | 0.93× | 1.5× | 1.0× | 1.1× |
| puzzle15 | 1.1× | 2.0× | 0.72× | 1.2× | 1.7× | 2.1× | 1.2× | 1.3× | 1.4× |
| temperature | 0.88× | 0.92× | 0.88× | 0.84× | 0.92× | 0.88× | 0.89× | 0.89× | 0.90× |
| nqueens | 1.0× | 0.63× | 0.44× | 1.3× | 0.25× | 0.81× | 0.83× | 2.3× | 0.89× |
| puzzle3-full | 0.92× | 0.86× | 0.39× | 1.2× | 0.78× | 0.94× | 0.73× | 2.3× | 1.2× |
| scc | 1.8× | 2.0× | 1.9× | 1.8× | 1.6× | 1.7× | 2.3× | 2.1× | 2.0× |

The tables' repeated work is now the front end's: delta Fixpoints, trie tables and static-argument
hoisting, out of recursions and up chains of routines. scc and datalog-sn are faster without tables,
which mostly cost their keys. The bit-level and unrolled translations gain too. n-queens and
puzzle3-full lose where a head is decoded by routines (`cstring`, `fibonacci-unrolled`): tabling as a
trie cannot see the head there (docs/PATHMAP.md §8).

**The benchmarks** (docs/PATHMAP.md §6.2 has every suite), timed on an idle node, best of 5, in ms:

| target | C++ | C++, tables | Rust | Rust, tables |
| --- | ---: | ---: | ---: | ---: |
| symbols (526 workloads) | 117.9 | 114.0 | 97.8 | 86.4 |
| interned4 (533) | 405.1 | 383.5 | 147.6 | 152.4 |
| cstring (533) | 222.0 | 180.9 | 353.0 | 288.6 |
| lenprefix (525) | 639.0 | — | 220.1 | — |
| small suites, symbols (17,176) | 16.2 | 18.1 | 20.5 | 24.0 |
| small suites, cstring (17,176) | 37.1 | 63.2 | 59.6 | 133.1 |

Without tables the large suites are 5–20% slower, most in TrieBench, GraphBench and SCOptBench
(not yet profiled). The microsecond workloads are faster without the cost of keys.

**PathMap's OEIS benchmark** (docs/PATHMAP.md §6.4 has the programs and both back-ends). All its
evaluations agree with `eval` in the four targets run. Best of 5, in ms:

| stage | symbols | lenprefix | interned4 | cstring |
| --- | ---: | ---: | ---: | ---: |
| inputs (the sequences, built through the store) | 3,265 | 11,697 | 15,605 | 19,824 |
| drophead | 802 | 17,923 | 2,437 | 6,582 |
| query | 0.110 | 0.108 | 0.190 | 0.139 |

In symbols, a number is one label, and the drophead (0.80 s) is faster than PathMap's own oeis.rs
(1.14 s). In the byte targets each `TailsUnion` of the translation's chain is a materialization
through the store, and it is the slowest of the measured implementations.

### 6.1 Every test on the back-end

The full suite ran with every top-level evaluation of `eval`, `evalI` and `execZ` captured:
`-Dzippy.words.capture`, with `maxPaths` raised to 5,000,000.

- **The suite itself:** in 54:33. Six tests fail, the same six as in the previous capture:
  - five already failed at `5afad8a`, before this work (docs/WORDS.md §5);
  - ZipperScaleBench's "`x \ x` is instant" assertion fails because the observation runs inside its
    timed call.
- **Evaluations:** 30,946,863 top-level evaluations were observed, the same number as before, and
  560,725 of them are distinct (program, inputs) pairs:
  - 226,719 were first met by `eval`;
  - 334,006 were first met by `evalI` or `execZ` (ProgramExpressivity alone accounts for 324,988).

  The rest are repeats, evaluations of programs with grounded functions (refused, §2), or have an
  unbound free variable.

A test sees the back-end only through the values of its evaluations. Evaluation is deterministic, so
if every distinct evaluation of a run gives the same value on the back-end as on `eval`, every
assertion over those values holds on the back-end as well.

**Thirteen targets.** Every case first met by `eval` ran in every target of §5: 2,947,340 C++
evaluations from 9,299 binaries, in 35 minutes on the node. That time includes translating,
compiling and running. **Every evaluation agrees with `eval`.** `interned1` has 7 fewer cases,
because they have more than 256 symbols and no one-byte code. The replay ran twice, with the same
outcome both times:
- on the final runtime;
- on the one before the evaluation-wide memo and the fixpoint's store union (§3).

| target | dialect | cases | pass |
| --- | --- | ---: | ---: |
| symbols | symbols | 226,719 | 226,719 |
| fibonacci | bits | 226,719 | 226,719 |
| fibonacci-unrolled | bits | 226,719 | 226,719 |
| cstring | bytes | 226,719 | 226,719 |
| cstring-unrolled | bytes | 226,719 | 226,719 |
| interned4 | bytes | 226,719 | 226,719 |
| interned1 | bytes | 226,712 | 226,712 |
| bits->bytes(fibonacci) | bytes | 226,719 | 226,719 |
| bits->symbols(fibonacci) | symbols | 226,719 | 226,719 |
| bytes->symbols(bits->bytes(fibonacci)) | symbols | 226,719 | 226,719 |
| bytes->bits(cstring) | bits | 226,719 | 226,719 |
| bytes->symbols(cstring) | symbols | 226,719 | 226,719 |
| bytes->bits(interned4) | bits | 226,719 | 226,719 |

That replay is also how the inlining bug in §2 was found. An earlier run of it inlined routines
through `Lower.inline`, and 2–3 random programs of SpatialSoundnessHunt per target came out wrong.
Each had a routine parameter named like one of the caller's own free mentions.

**The cases first met by `evalI` or `execZ`** ran in four targets, one per code: symbols,
`fibonacci`, `cstring` and `interned4`. That is 1,336,024 evaluations, **all equal to the recorded
values**.

**What each code costs.** These are single runs of the generated code at `-O1`, summed over the
226,712 cases every target ran:

| target | dialect | C++ evaluation, total | × symbols |
| --- | --- | ---: | ---: |
| symbols | symbols | 546 ms | 1.00 |
| interned1 | bytes | 305 ms | 0.56 |
| bytes->symbols(cstring) | symbols | 746 ms | 1.37 |
| cstring | bytes | 1,136 ms | 2.08 |
| cstring-unrolled | bytes | 1,212 ms | 2.22 |
| bits->symbols(fibonacci) | symbols | 1,449 ms | 2.66 |
| bytes->symbols(bits->bytes(fibonacci)) | symbols | 1,462 ms | 2.68 |
| bits->bytes(fibonacci) | bytes | 1,529 ms | 2.80 |
| interned4 | bytes | 1,570 ms | 2.88 |
| fibonacci | bits | 2,053 ms | 3.76 |
| fibonacci-unrolled | bits | 2,142 ms | 3.93 |
| bytes->bits(cstring) | bits | 8,692 ms | 15.93 |
| bytes->bits(interned4) | bits | 14,508 ms | 26.59 |

- **The one-byte interned code is faster than symbols.** It translates node for node, and its
  alphabet never exceeds 256 labels.
- **The bit targets pay for one loop per bit.** One-to-eight from bytes turns each byte loop into
  eight nested bit loops, and decodes a 4-byte interned id in 32 steps. Compiled, that costs 16× and
  27× the symbols time, against 19× and 46× before.

**Compilation** is the price of compiling, not interpreting:

| run | binaries | distinct programs | evaluations | C++ generated | compile (CPU) | slowest binary | run (CPU) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tests (`eval`), thirteen targets | 9,299 | 588,154 | 2,947,340 | 18.3 GB | 59.3 h | 93 s | 337 s |
| tests (`evalI`/`execZ`), four targets | 1,874 | 463,849 | 1,336,024 | 3.5 GB | 22.9 h | 51 s | 54 s |

Programs that differ only in their constants share one compiled function, and a batch compiles each
distinct program once. On 176 cores that is 35 and 15 minutes of wall clock.

**Cross-check.** `--crosscheck` recomputes every materialization of a case with OpenFst's algorithms
(§4) and compares the two with `Equivalent`. It ran over every case first met by `eval` in four
targets, one per code and dialect: 906,876 evaluations. **All of them agree.** This also ran twice,
on the final runtime and on the one before it.

| target | dialect | cases | pass |
| --- | --- | ---: | ---: |
| symbols | symbols | 226,719 | 226,719 |
| fibonacci | bits | 226,719 | 226,719 |
| cstring | bytes | 226,719 | 226,719 |
| interned4 | bytes | 226,719 | 226,719 |

### 6.2 Every benchmark on the back-end

The benchmark suites ran once more with every top-level evaluation of `eval`, `evalI` and `execZ`
captured, and with no per-program cap, so that every scale of every workload was kept. The suites were
TrieBench, GraphBench, SubgraphHoistBench, SCOptBench, AblationStages, ZipperScaleBench,
RecursionLoweringBench, ExecutorOverheadBench and CorpusRuntimes.

- **Captured:** 2,669,679 evaluations were observed and 859,316 of them are distinct, the same as before.
- **One failure:** ZipperScaleBench's "`x \ x` is instant" assertion trips in capture mode, because the
  observation runs inside the timed call. It passes without the hook.

**Correctness.** The 533 workloads of the seven benchmark suites with large inputs ran in all
thirteen targets: 6,922 evaluations, **all equal to the recorded values**. `interned1` ran 526,
since seven workloads have more than 256 symbols.
CorpusRuntimes and ExecutorOverheadBench are left out here because §6.1 already covers their small
programs.

**Timings.** Each workload was timed best-of-5:
- **On the JVM:** `eval`, `evalI` and `execZ`, after a warm-up, with inputs resident.
- **On the back-end:** a fresh store per repetition, with inputs built before the clock starts.
  Generated code is compiled at `-O2`.

The columns:
- **bits / bytes:** the same workload in the Fibonacci, NUL-terminated and interned codes.
- **untabled:** tabling off.
- **OpenFst algorithms:** every materialization by OpenFst's own algorithms, best-of-3.

Times are summed per suite, in milliseconds. "Before → now" is the previous back-end against this
one; `eval`, `evalI` and `execZ` are this run's.

| suite | workloads | `eval` | `evalI` | `execZ` | C++ symbols before → now | C++ bits before → now | C++ bytes (cstring) before → now | C++ bytes (interned4) before → now | untabled before → now | OpenFst algorithms before → now |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AblationStages | 446 | 40.8 | 4.6 | 4.8 | 1.6 → 1.2 | 11.8 → 8.9 | 4.8 → 3.1 | 7.0 → 4.5 | 1.8 → 1.4 | 134.6 → 120.1 |
| GraphBench | 11 | 743.7 | 29.9 | 27.6 | 9.3 → 6.7 | 38.3 → 31.4 | 16.3 → 11.3 | 25.0 → 24.5 | 9.9 → 8.0 | 1,190.6 → 513.8 |
| RecursionLoweringBench | 11 | 184.5 | 3.4 | 5.9 | 2.1 → 4.2 | 8.1 → 10.0 | 3.8 → 4.8 | 5.1 → 9.6 | 2.1 → 4.3 | 337.4 → 219.3 |
| SCOptBench | 6 | 453.5 | 17.0 | 16.9 | 6.0 → 5.2 | 24.8 → 20.0 | 10.7 → 7.5 | 16.3 → 18.8 | 6.7 → 6.2 | 530.1 → 398.1 |
| SubgraphHoistBench | 4 | 39.4 | 3.6 | 3.6 | 1.1 → 0.6 | 7.9 → 5.9 | 3.3 → 2.0 | 4.7 → 2.2 | 1.3 → 0.8 | 151.3 → 86.1 |
| TrieBench | 19 | 6,232.7 | 148.4 | 149.6 | 39.4 → 40.5 | 203.3 → 173.6 | 81.5 → 57.9 | 134.2 → 104.0 | 50.3 → 48.9 | 11,747.3 → 2,079.3 |
| ZipperScaleBench | 36 | 1,499.5 | 206.7 | 134.8 | 99.9 → 59.2 | 425.4 → 191.7 | 205.1 → 94.7 | 385.5 → 227.8 | 100.0 → 59.0 | 4,390.3 → 2,585.4 |
| **all** | **533** | **9,194.1** | **413.6** | **343.2** | **159.3 → 117.6** | **719.7 → 441.5** | **325.6 → 181.3** | **577.8 → 391.4** | **172.3 → 128.6** | **18,481.6 → 6,002.0** |

What the table shows:
- **Zippy_symbols against the JVM.** In total the back-end is 3.5× faster than `evalI`, 2.9× faster
  than `execZ` and 78× faster than `eval`. Per workload it beats `evalI` in every suite but
  RecursionLoweringBench, where the geometric mean of C++ / `evalI` is 1.22. Elsewhere that mean
  runs from 0.93 on AblationStages, whose 446 workloads take a few microseconds each, to 0.10 on
  SubgraphHoistBench.
- **Against the previous back-end:** 1.35× faster in total. It is faster on five suites, level on
  TrieBench, and 2× slower on RecursionLoweringBench. In the RecursionLoweringBench workload
  profiled, the fixpoint's step holds a path, so its walk cannot use the evaluation-wide memo. The
  previous back-end memoised every operation.
- **The bit and byte codes:** 1.5–1.8× faster than before.
- **Fusion:** ZipperScaleBench goes from 99.9 to 59.2 ms. That suite holds the workloads where
  `execZ`'s fused zipper was 90–110× faster than the previous back-end.
- **Tabling** is worth 9% overall.
- **OpenFst's own algorithms** (`--lib`) are now 51× slower than the native walk, against 116×
  before. A fused region's operands are copied out of the store and its result interned back once,
  not once per operation, but every operator is still an OpenFst algorithm followed by
  determinization and minimization.

The largest workloads, by the slower of `evalI` and C++ symbols:

| suite | paths | eval ms | evalI ms | execZ ms | C++ ms | evalI / C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ZipperScaleBench | 300 | 33.83 | 43.34 | 0.14 | 0.02 | 2,277.7x |
| ZipperScaleBench | 400 | 74.31 | 40.26 | 0.25 | 0.23 | 177.2x |
| TrieBench | 31 | 111.49 | 33.09 | 33.07 | 0.62 | 53.5x |
| TrieBench | 5,888 | 686.48 | 32.07 | 32.07 | 5.57 | 5.8x |
| TrieBench | 8,256 | 2,449.36 | 29.22 | 30.27 | 19.29 | 1.5x |
| TrieBench | 321 | 198.86 | 16.80 | 16.80 | 3.59 | 4.7x |
| ZipperScaleBench | 30,000 | 8.59 | 13.30 | 13.79 | 2.82 | 4.7x |
| GraphBench | 3,852 | 489.77 | 12.16 | 11.89 | 3.17 | 3.8x |
| ZipperScaleBench | 30,000 | 8.67 | 10.25 | 9.43 | 3.10 | 3.3x |
| ZipperScaleBench | 4,560 | 623.88 | 9.56 | 9.48 | 8.70 | 1.1x |
| TrieBench | 151 | 73.79 | 9.35 | 9.27 | 1.99 | 4.7x |
| TrieBench | 12 | 22.94 | 8.52 | 8.49 | 0.08 | 103.7x |
| ZipperScaleBench | 3,000 | 6.13 | 7.52 | 9.44 | 1.50 | 5.0x |
| SCOptBench | 3,852 | 336.56 | 7.47 | 7.38 | 3.17 | 2.4x |
| GraphBench | 1,960 | 108.14 | 7.33 | 7.36 | 1.54 | 4.7x |

The first two rows are the fusion cases. A 300- and a 400-path result met from large operands now
take 0.02 and 0.23 ms, against 10.0 and 20.9 ms before, and 0.14 and 0.25 ms for `execZ`.

CorpusRuntimes and ExecutorOverheadBench have many small programs: 748,648 and 110,135 distinct cases.
Every 50th case was timed the same way:

| suite | workloads | eval | evalI | execZ | C++ symbols | C++ bits | C++ bytes (cstring) | C++ bytes (interned4) | C++/evalI (geo. mean) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CorpusRuntimes | 14,973 | 214.8 | 36.5 | 43.1 | 15.7 | 97.2 | 55.4 | 60.6 | 0.758 |
| ExecutorOverheadBench | 2,203 | 34.7 | 7.1 | 9.5 | 2.2 | 13.4 | 7.8 | 8.5 | 0.538 |
| **all** | 17,176 | 249.5 | 43.6 | 52.6 | 18.0 | 110.6 | 63.1 | 69.1 | |

All 68,704 of these evaluations pass. The back-end is 2.4× faster than `evalI` in total. Before, it
was 1.5× faster and level per workload.

Compilation is a one-off cost, separate from the timings above:

| run | binaries | distinct programs | jobs | C++ generated | compile (CPU s) | slowest compile (s) | run (CPU s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| benchmark timings, four targets | 6 | 150 | 2,132 | 6.4 MB | 100 | 32.1 | 52 |
| sampled small programs, four targets | 23 | 3,939 | 68,704 | 28.3 MB | 961 | 50.7 | 3 |

### 6.3 The cornerstones

[cpp/cornerstones/](../cpp/cornerstones/README.md) holds the compiled C++ of EquivPipelineTest's seven
cornerstones, generated by `Test/runMain morkl.CornerstoneFst`:
- **One directory per stone,** with each of the thirteen targets as four files: the program in the
  target's dialect (`.zippy`), the optimized graph it is compiled from (`.graph`), a standalone
  translation unit (`.cc`) and its inputs (`.dat`).
- **All 91 build and run on their own,** and each value has the size of `eval`'s.

Each stone was timed at the pipeline's size and on larger inputs: 22 workloads, 285 evaluations in
thirteen targets, all equal to `eval`'s value. Cross-checked against OpenFst's algorithms at every
materialization, none disagrees:
- 283 agree on the runtime before the evaluation-wide memo, with a 10-minute budget;
- 276 agree on the final runtime, with a 2-minute budget.

The rest are puzzle15's larger sizes, and n-queens n=8, at bit and byte level, which ran past the
budget.

Over the 22 workloads, in symbols:
- **Totals:** C++ 113 ms, against 3,387 ms for `evalI`, 3,371 ms for `execZ` and 15,655 ms for `eval`.
- **Per workload** (geometric mean): 5.5× faster than `evalI`, and 16× faster at the pipeline's own
  sizes.
- **Against the previous back-end:** faster on every stone and size, 1.1× to 3.1×. The exceptions
  are three sub-microsecond temperature cases, at 0.85–1.0×.
- **Across targets:** 1.4× to 2.0× faster, and 4.7× in bytes→bits(interned4), except
  bytes→bits(cstring), which is level.

The README there has every table: per stone and size, per target, untabled, with OpenFst's
algorithms, and the code sizes.

## 7. Limits

- **Grounded functions** (`GroundedPS`/`GroundedSS`/`GroundedPP`/`GroundedSP`) are refused.
- **Labels are `int32`.** A symbol table can have up to 2³¹ − 2 symbols.
- **Path counts** saturate at 2⁶², and `Range` reads a size above 2³¹ − 1 as 2³¹ − 1. That is
  `eval`'s own `Int` size.
- **Stores are per evaluation.** Nothing is shared between evaluations, so a test that evaluates
  related programs pays for each in full.
- **Timings are of evaluation only.** Inputs are built into the store before the clock starts,
  matching the JVM benchmarks' resident inputs. Compilation is reported separately, and it is
  substantial: tens of CPU-hours for a whole test run's programs.
- **The graph optimizer is budgeted.** `optimize` stops after 3 s per graph, and `lowerCalls`'
  inlining after 3 s per program (`-Dzippy.plan.optimizeMillis`). A program that reaches the budget,
  such as the 15-puzzle in bytes→bits(interned4), can come out slightly differently between runs.
  Every version is correct, since each pass preserves meaning.
- **Hoisting can evaluate more than `eval` does.** The plan's trie tables and static-argument
  hoisting move work out of loops and recursions, so it runs once even when the loop's source is
  empty. A hoisted subterm that errors, or never terminates, then does so where `eval` would not have
  reached it. What the optimizer hoists out of loops that read it only behind a selective guard (a loop
  that runs at most once, a test of `x <| Y`) is lazy (`Plan.lazyNodes`, PATHMAP.md §2 step 5):
  computed the first time it is needed, by a lambda into a `zf::kUnset` memo.
- **bytes→bits(cstring) did not get faster.** It is level with the previous back-end in total, and
  0.64–0.92× of it on the cornerstones gol, n-queens and puzzle3-full.
- **Tables over decoded heads.** Where a translation decodes a head with routines (`cstring`, and
  `fibonacci-unrolled`'s shared decoders), tabling as a trie cannot see the head, and n-queens'
  `aoe` is computed per placement: 2–4× slower than with the old tables (§6.0).
- **Coverage of a test run** is that of the capture: every evaluation by `eval`, `evalI` and `execZ`,
  except those of programs with grounded functions. The op-graph executors (`exec`, `execT`) run a
  compiled graph, not a `Space`, and are not hooked; the suites compare them with `eval` on the same
  programs.
