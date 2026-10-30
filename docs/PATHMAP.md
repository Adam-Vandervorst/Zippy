# The Rust back-end over PathMap

Zippy programs whose path items fit in a byte — Zippy_bytes, Zippy_bits, and Zippy_symbols with at most
256 symbols (docs/WORDS.md) — can be compiled to Rust and run on
[PathMap](https://github.com/Adam-Vandervorst/PathMap), a byte trie with structural sharing and
algebraic operations.
- **What it compiles.** The same artifact the C++ back-end compiles (docs/FST.md §2): the program read
  as symbols, `lower`ed, and each routine's operation graph `optimize`d.
- **What it emits.** Binders become loops over a trie's children; the set algebra becomes PathMap's
  own operations, each node of the graph one owned, structurally shared trie.
- **Where values live.** A space is a `PathMap<()>`, at PathMap#163 (`focus_value_consistency`), the
  branch PathMap#171 proves Zippy's set algebra on.

| file | what it is |
| --- | --- |
| [`rust/src/lib.rs`](../rust/src/lib.rs) | the runtime compiled programs are written against: the operators over PathMap, loops, tables, the batch runner |
| [`rust/Cargo.toml`](../rust/Cargo.toml) | the runtime crate, `zippy_pm`, with PathMap pinned to #163's head |
| [`src/main/scala/PathMapBackend.scala`](../src/main/scala/PathMapBackend.scala) | the compiler (optimized operation graph to Rust), batches as one crate, the toolchain |
| [`src/main/scala/FstRun.scala`](../src/main/scala/FstRun.scala) | replays a captured test run on either compiled back-end (`--backend pm`), in thirteen targets |
| [`src/test/scala/PathMapBackendCheck.scala`](../src/test/scala/PathMapBackendCheck.scala) | native programs of each dialect, routines and the short-cut, and the no-dangling-path check |
| [`src/test/scala/CornerstoneFst.scala`](../src/test/scala/CornerstoneFst.scala) | the cornerstones' code in every target (`--backend pm` for Rust), scc included, and their cases at larger sizes |
| [`rust/cornerstones/`](../rust/cornerstones/README.md) | that Rust, one standalone crate per stone and target, with its program and inputs |

## 1. Representation

A space is a **`PathMap<()>`**: a set of byte strings, a path's membership one unit value, the empty path
the root value. PathMap stores it as a trie of nodes of several kinds — dense byte nodes for wide
branching, line-list nodes holding up to two key fragments — behind reference-counted pointers, so:

- **a clone is a reference count**, and values are persistent: an operation copies only the nodes it
  changes and shares the rest with its operands;
- **a group's rest is a node pointer**: the child below a head byte, taken with `make_map`, costs a
  reference count when the child starts a node, and one small node when it starts inside one;
- the algebra is node-level: `join`, `meet`, `subtract` and `restrict` work on whole nodes and bitmasks,
  and recognize a shared subtrie by its pointer.

Unlike the C++ store, equal spaces are not one object, so **equality is not free**. `Fixpoint` needs no
equality test (PathMap's `join_into` reports whether it changed anything); the self-call short-cut and
the tables do (§4).

The three dialects share the runtime and the C++ back-end's labels (a byte, a bit or a symbol's rank,
plus one): the runner takes one off to get the byte. So a dialect fits when it has at most 256 labels:
bytes and bits always, symbols when the program and its inputs have at most 256 distinct symbols (what
`interned1` translates to). A program with more is refused (`Unsupported`), as are grounded functions.

## 2. Compilation

`PathMapBackend.transpile` reads the program as symbols and lowers it with the C++ back-end's front end
(`FstBackend.asSymbols`, `lower`: bounded inlining by simultaneous substitution, union-saturating
recursion as `Fixpoint`), so both back-ends compile the same graphs. Code is generated on demand from
the graph, scope by scope: a node's `let` is written into its own scope's block when something first
needs it, which is before any loop that reads it. Generated code holds no data — path constants,
literals and main's inputs are bound by position from the runner's `In`.

- **Values.** Every space node is a `let sN: Space`, read as `&sN`. A loop's or routine's value is moved
  out of its block rather than cloned, so the trie that receives it is uniquely owned and grows in place.
- **Iteration and Fold** are a `for (h, t) in zp::groups(src)`: the root's child mask in byte order, the
  rest of each group the child's `make_map`. The groups' results are unioned into a `zp::Acc` with
  `join_into` — or, when every result is under its group's head (`Wrap(X, h)`, `{h} · X`), grafted at
  the heads with one `graft_child_maps`, with no join at all. `S.iter(h, _, {h})` is `zp::head`,
  `S.iter(_, t, t)` is `zp::tails_union`, and a body that reads neither head nor rest is evaluated
  once, if `src` has a group.
- **Fixpoint** is a `loop` whose round computes the step in a block of its own (so its borrows of the
  current value end) and stops when `zp::grow` — `join_into` — reports that nothing changed.
- **Routines** that stay routines (recursive ones, and acyclic ones called inside a loop) are Rust
  functions, and the self-call short-cut is a variant of its own, as on the C++ back-end.
- **Constants.** A singleton of a constant is a literal, built with the inputs; operations on an empty
  operand left by the optimizer are folded away.
- **Distribution.** An intersection or restriction of a union that nothing else reads is distributed
  over the union's operands — `(a ∪ b) ∩ c` as `(a ∩ c) ∪ (b ∩ c)` — so the union is never built and a
  small `c` bounds the work (ZipperScaleBench intersects the union of two 160,000-path spaces with 400
  paths: 24 ms built, 0.2 ms distributed).
- **Outlining.** Loops nested 20 deep become a function of their own, as on the C++ back-end.

The aunt query, in the symbols target (rust/cornerstones/aunt/01-symbols.rs), is one loop:

```rust
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s6 = zp::unwrap(&i.m[1], &i.k[0]);      // family("parent")
    let s7 = zp::unwrap(&i.m[1], &i.k[1]);      // family("child")
    let s16 = zp::unwrap(&i.m[1], &i.k[2]);     // family("female")
    let s1 = {
      let mut acc4 = zp::Acc::new();
      for (h2, t3) in zp::groups(&i.m[0]) {     // each person
        rt.tick();
        let hp8 = [h2];
        let p9 = zp::cat_path(&i.k[1], &hp8);
        let s10 = zp::unwrap(&i.m[1], &p9);     // their parents
        let s11 = zp::res(&s7, &s10);
        let s12 = zp::tails_union(&s11);        // their grandparents
        let s13 = zp::res(&s6, &s12);
        let s14 = zp::tails_union(&s13);        // those grandparents' children
        let s15 = zp::sub(&s14, &s10);
        let s17 = zp::inter(&s15, &s16);
        acc4.arc(h2, s17);                      // grafted under the person
      }
      acc4.done()
    };
    let s18 = zp::wrap(&s1, &i.k[3]);           // "Aunt"
    s18
}
```

## 3. The operators

Each is PathMap's own, as PathMap#171 (`lean/PrunedModel/Zippy.lean`) defines Zippy's operators by
zipper programs on #163 — where a subtrie includes the value at its root, so that `join_into`,
`restrict`, `insert_prefix` and the k-path collapses agree with Zippy at the focus value:

| Zippy | `rust/src/lib.rs` | PathMap |
| --- | --- | --- |
| `x \/ y`, `x /\ y`, `x \ y` | `union`, `inter`, `sub`; `union_all`, `Acc` | `join`, `meet`, `subtract`; `join_into` |
| `x <| y` | `res` | `restrict`, or a walk of both tries (below) |
| `x \| y` | `raf` | `x \ (x <| y)` |
| `Wrap(x, p)` | `wrap` | `descend_to(p)` in an empty map, `graft_map(x)` |
| `Unwrap(x, p)` | `unwrap` | `descend_to(p)`, `make_map` |
| `x · y` | `cat` | `join_map_into(y)` at each value of `x`; a single path is a `wrap` |
| `TailsUnion(x)`, `TailsIntersection(x)` | `tails_union`, `tails_inter` | `join_k_path_into(1)`, `meet_k_path_into(1)` |
| `Range(x, lo, hi)` | `range` | `val_count`, then `to_next_val` from `lo` to `hi` |
| `Head(x)` | `head` | the root's `child_mask` |

**Restriction.** `PathMap::restrict` visits every child of the left operand's nodes and looks each up in
the right one. Where the right operand is small — a person's parents against the whole child relation,
a reachability frontier against all edges — that makes it linear in the left operand per call, and the
aunt query quadratic in the family. `zp::res` instead walks both tries together over the bytes both
have, grafting the left subtrie whole wherever the right one has a path's end, so its cost is the shape
the two share. It does so while the right side is much narrower (at most an eighth of the children at a
node); where both are broad it hands that subtrie to `PathMap::restrict`, whose node-level operation is
then faster. Restricting by a single path is an `unwrap` and a `wrap`.

**No dangling paths.** No operator may leave a path that leads to no value (a group would appear with
an empty rest). The runner's `--check` fails any value with one, and every test and benchmark replay
runs with it.

## 4. Tables

Results are tabled by what they read, as on the C++ back-end: a recursive routine's calls, a loop
nested in a loop, and a loop's groups inside a Fixpoint or a recursive routine. A key is a tag (the
routine, or the loop's structural hash), then the paths and spaces read. What changes here is the price
of a space in a key, and so what is worth tabling:

- **Tokens.** A space with at most 16 paths enters a key as gxhash's 128 bits of its paths in canonical
  order; a larger one as its root node, pinned for the evaluation so that no other node can take its id
  (`Rt::token`). The token of a node is exact (a pinned node never changes) and costs nothing, where
  hashing a group's rest of thousands of boards cost as much as the loop it keyed.
- **Hashed where bound.** An outer value a key reads is tokenized once, in the block that binds it, not
  once per group.
- **Never keyed by a Fixpoint's own value.** A table whose key includes the Fixpoint's current value
  can never hit (the value grows every round), so such loops are not tabled.
- **Only bodies worth a lookup.** A group is tabled only when its body has a loop or a call in it; a
  non-recursive routine's call, when its body has a loop, a call, or four or more operations.
- **Tables that do not pay switch off.** A table that answers fewer than one in a hundred of its
  first 1,024 lookups or more stops building keys (`Rt::key`); `--no-adapt` keeps every table on.
- **Equality** for the self-call short-cut is decided by the root node (the same one: equal), the root
  values, child masks and path counts (any different: unequal), and otherwise by 128-bit hashes of the
  paths, each space's remembered by its root node when it has more than 16 paths. (PathMap's `pjoin`
  reports `Identity` only where the operands' nodes agree, not wherever their contents do, so it cannot
  decide equality: the short-cut built on it missed, and datalog-sn recursed until it hit the depth
  limit.)

## 5. Building and running

```bash
cargo build --release --manifest-path rust/Cargo.toml
```

This builds `rust/target/release/libzippy_pm.rlib` and its dependencies (PathMap at #163, gxhash,
smallvec, rustc-hash; jemalloc as the allocator). Set `$ZIPPY_PM` to `rust/target/release`. A batch is
one `rustc` invocation against it, at `-C target-cpu=native` (gxhash needs AES), with the same `rustc`
that built the crate (the `rustc` tool in `toolchain.conf`).

```bash
sbt "testOnly morkl.PathMapBackendCheck"
```

```bash
sbt "Test/runMain morkl.FstRun <capture dir> <work dir> --backend pm"
```

```bash
sbt "Test/runMain morkl.CornerstoneFst <out dir> 60 --backend pm"
```

`FstRun --backend pm` takes FstRun's options (`--targets`, `--suites`, `--reps`, `--jvm`, `--opt -On` for
rustc's opt-level n). The runner (`<binary> <data> [--no-memo] [--no-adapt] [--millis N] [--steps N]
[--depth N] [--counts] [--check]`) reads the C++ runner's data files and speaks its protocol, so FstRun drives both
back-ends alike.

## 6. Results

Everything ran on one `cpu-h4d-xlarge` compute node (192 cores), with rustc 1.99.1, PathMap at
`864a2b8` (#163's head), and the C++ back-end built from this tree for the comparisons.

### 6.1 Every test and benchmark on the back-end

The captures are those of docs/FST.md §6.1: `testOnly morkl.*` with `-Dzippy.words.capture`, and the
benchmark suites with no per-program cap. Each case's value from `eval` is compared, encoded, with the
Rust back-end's in each of FstRun's thirteen targets, with `--check` (no value may have a path to no
value) on every evaluation:

| run | cases | evaluations | pass | refused | wall clock |
| --- | ---: | ---: | ---: | ---: | ---: |
| tests (`eval`), thirteen targets | 226,719 | 2,947,333 | 2,947,326 | 7 | 41 min |
| tests first seen by `evalI` or `execZ`, four targets | 334,006 | 1,336,016 | 1,336,008 | 8 | 8 min |
| benchmarks, thirteen targets | 533 | 6,915 | 6,908 | 7 | 6 min |

No evaluation gave a wrong value, failed, crashed or ran out of budget. The refused ones are symbols
cases with more than 256 symbols, in the `symbols` target (and so absent from `interned1`, which needs
the same). In all, 4,290,242 evaluations agree with the reference.

The tests' compiled code is 20 GB of Rust in 10,078 batches. Compiling it at `-O1` took 64.4 CPU-hours
(the C++ back-end's: 18 GB, 59 CPU-hours); the slowest batch took 137 s, after loops past a function's
2,500th line became functions of their own (a 44,249-line `run` had taken 468 s). Running all of it
took 6 minutes.

The whole replay also passed, the same way, on the build before the last (without §2's distribution).
An earlier replay of the tests computed no wrong value, but found two bugs, both fixed. Programs batched
as one by equal code could read different numbers of inputs (a constant demanded only to be left out of
a key had an index but no text), so the input counts are now part of the code. And the short-lived
`pjoin` equality (§7) missed short-cuts until the stack overflowed.

### 6.2 The benchmarks

The benchmark suites of docs/FST.md §6.2, timed in the four targets that matter most for a byte trie:
symbols, interned1 (the same code), interned4 and cstring. Times are the best of 5, in ms, summed over
each suite, for the Rust back-end and the C++ one on the same cases; the JVM executors run the symbols
program, best of 5 after a warm-up. 7 of the 533 workloads have more than 256 symbols and are left
out of the symbols rows.

In the symbols target:

| suite | workloads | `evalI` | `execZ` | C++ | Rust | C++ / Rust (total) | C++ / Rust (per workload) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AblationStages | 446 | 4.960 | 5.118 | 1.177 | 1.451 | 0.81× | 1.07× |
| GraphBench | 9 | 29.4 | 28.1 | 6.524 | 5.339 | 1.2× | 1.07× |
| RecursionLoweringBench | 11 | 3.599 | 5.727 | 4.254 | 3.098 | 1.4× | 1.16× |
| SCOptBench | 6 | 17.9 | 18.2 | 5.250 | 3.905 | 1.3× | 0.95× |
| SubgraphHoistBench | 3 | 3.060 | 3.052 | 0.550 | 0.675 | 0.81× | 1.05× |
| TrieBench | 16 | 156.2 | 157.5 | 37.4 | 23.3 | 1.6× | 1.22× |
| ZipperScaleBench | 35 | 223.4 | 144.7 | 58.9 | 48.6 | 1.2× | 1.05× |
| **total** | 526 | 438.5 | 362.3 | 114.0 | 86.4 | 1.3× | 1.07× |

In total Rust takes 86.4 ms, C++ 114.0 ms, `evalI` 438.5 ms, `execZ` 362.3 ms and `eval` 5,460 ms:
Rust is 1.3× faster than C++, 5.1× faster than `evalI` and 4.2× faster than `execZ` (per workload,
1.07×, 1.36× and 4.3×). Without §2's distribution the symbols total was level with C++ (117.9 ms); the
one `(x ∪ y) ∩ z` workload had been 19.5 ms against C++'s 0.23.

In interned4 (each symbol a four-byte id), Rust is 2.5× faster than C++:

| suite | workloads | `evalI` | `execZ` | C++ | Rust | C++ / Rust (total) | C++ / Rust (per workload) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AblationStages | 446 | 4.960 | 5.118 | 4.417 | 3.145 | 1.4× | 1.73× |
| GraphBench | 11 | 30.2 | 28.9 | 24.2 | 11.5 | 2.1× | 2.20× |
| RecursionLoweringBench | 11 | 3.599 | 5.727 | 9.497 | 4.638 | 2.0× | 1.86× |
| SCOptBench | 6 | 17.9 | 18.2 | 18.6 | 7.973 | 2.3× | 2.00× |
| SubgraphHoistBench | 4 | 3.382 | 3.371 | 2.096 | 1.708 | 1.2× | 1.03× |
| TrieBench | 19 | 158.7 | 160.0 | 102.9 | 53.3 | 1.9× | 2.13× |
| ZipperScaleBench | 36 | 224.4 | 145.7 | 221.9 | 70.1 | 3.2× | 2.69× |
| **total** | 533 | 443.2 | 367.0 | 383.5 | 152.4 | 2.5× | 1.80× |

In cstring (each symbol its bytes and a NUL), it is 0.63× in total, though faster per workload:

| suite | workloads | `evalI` | `execZ` | C++ | Rust | C++ / Rust (total) | C++ / Rust (per workload) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AblationStages | 446 | 4.960 | 5.118 | 3.067 | 4.776 | 0.64× | 1.26× |
| GraphBench | 11 | 30.2 | 28.9 | 11.1 | 32.1 | 0.35× | 0.70× |
| RecursionLoweringBench | 11 | 3.599 | 5.727 | 4.722 | 9.110 | 0.52× | 0.97× |
| SCOptBench | 6 | 17.9 | 18.2 | 7.306 | 26.4 | 0.28× | 0.58× |
| SubgraphHoistBench | 4 | 3.382 | 3.371 | 1.925 | 3.014 | 0.64× | 0.62× |
| TrieBench | 19 | 158.7 | 160.0 | 57.4 | 114.3 | 0.50× | 0.72× |
| ZipperScaleBench | 36 | 224.4 | 145.7 | 95.4 | 98.8 | 0.97× | 1.08× |
| **total** | 533 | 443.2 | 367.0 | 180.9 | 288.6 | 0.63× | 1.19× |

The slowest cstring workloads are Fixpoints that decode every path of a growing space byte by byte,
each round, through recursive routines that union the rests of each group: TrieBench's largest takes
36.8 ms against C++'s 3.3. Two thirds of that is `join_into`, much of it copying shared nodes on
write, which the C++ store's hash-consed, lazily composed states avoid (§7).

The small suites (CorpusRuntimes and ExecutorOverheadBench, every 50th of their 858,783 cases, most of
them microseconds), summed:

| target | workloads | `evalI` | `execZ` | C++ | Rust | C++ / Rust (total) | C++ / Rust (per workload) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| symbols | 17,176 | 43.2 | 52.5 | 18.1 | 24.0 | 0.75× | 0.75× |
| cstring | 17,176 | 43.2 | 52.5 | 63.2 | 133.1 | 0.47× | 0.51× |
| interned4 | 17,176 | 43.2 | 52.5 | 69.3 | 77.7 | 0.89× | 0.84× |
| interned1 | 17,176 | 43.2 | 52.5 | 17.7 | 23.5 | 0.75× | 0.75× |

### 6.3 The cornerstones

The seven cornerstones and scc, at their own sizes and larger ([rust/cornerstones/](../rust/cornerstones/README.md)
has the code and every table), 26 workloads in thirteen targets: all 336 Rust evaluations pass (aunt at
1,000 people has 1,001 symbols, so neither symbols target runs it). Times are the best of 20, in ms, for
Rust, the C++ back-end (same node, same cases) and the JVM executors (best of 20 after a warm-up).

In the symbols target:

| stone | size | value paths | `evalI` | `execZ` | C++ | Rust | Rust untabled | C++ / Rust | `evalI` / Rust |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aunt | pipeline | 3 | 0.151 | 0.0843 | 0.0016 | 0.0035 | 0.0035 | 0.46× | 43.4× |
| aunt | 200 people | 772 | 0.889 | 0.555 | 0.278 | 0.325 | 0.333 | 0.85× | 2.7× |
| datalog-sn | pipeline | 6 | 0.0691 | 0.0520 | 0.0020 | 0.0062 | 0.0043 | 0.33× | 11.1× |
| datalog-sn | chain 32 | 496 | 0.567 | 0.569 | 0.384 | 0.477 | 0.457 | 0.81× | 1.2× |
| datalog-sn | random 64/96 | 998 | 0.634 | 0.609 | 0.317 | 0.463 | 0.458 | 0.68× | 1.4× |
| gol | pipeline | 3 | 0.478 | 0.217 | 0.0286 | 0.0467 | 0.0553 | 0.61× | 10.2× |
| gol | glider | 5 | 0.164 | 0.159 | 0.0430 | 0.0737 | 0.0879 | 0.58× | 2.2× |
| gol | soup 8x8 | 23 | 0.596 | 0.594 | 0.185 | 0.304 | 0.373 | 0.61× | 2.0× |
| gol | soup 16x16 | 92 | 2.146 | 2.141 | 0.681 | 1.029 | 1.296 | 0.66× | 2.1× |
| puzzle15 | pipeline | 2 | 6.021 | 4.588 | 0.244 | 0.300 | 0.235 | 0.81× | 20.1× |
| puzzle15 | layer 4 | 64 | 117.8 | 118.6 | 4.525 | 5.315 | 4.642 | 0.85× | 22.2× |
| puzzle15 | layer 8 | 1,158 | 2,218 | 2,218 | 93.5 | 101.3 | 84.2 | 0.92× | 21.9× |
| temperature | pipeline | 9 | 0.0006 | 0.0157 | 0.0004 | 0.0005 | 0.0005 | 0.79× | 1.1× |
| temperature | 256 cells | 129 | 0.0001 | 0.0089 | 0.0010 | 0.0008 | 0.0008 | 1.2× | 0.17× |
| temperature | 4096 cells | 2,049 | 0.0002 | 0.0032 | 0.0013 | 0.0010 | 0.0010 | 1.2× | 0.15× |
| temperature | NOAA slice | 1,152 | 0.0012 | 0.0024 | 0.0003 | 0.0002 | 0.0003 | 1.1× | 5.0× |
| nqueens | pipeline | 32 | 0.673 | 0.561 | 0.0700 | 0.104 | 0.106 | 0.67× | 6.5× |
| nqueens | n=6 | 144 | 1.766 | 1.760 | 0.452 | 0.568 | 1.451 | 0.80× | 3.1× |
| nqueens | n=8 | 5,888 | 33.9 | 33.9 | 5.946 | 5.206 | 25.7 | 1.1× | 6.5× |
| puzzle3-full | pipeline | 12 | 7.810 | 7.802 | 0.104 | 0.186 | 0.616 | 0.56× | 42.0× |
| puzzle3-full | 2x3 | 360 | 1,450 | 1,444 | 4.244 | 8.150 | 88.9 | 0.52× | 177.9× |
| scc | g3 | 6 | 0.272 | 0.221 | 0.0175 | 0.0427 | 0.0223 | 0.41× | 6.4× |
| scc | cycles 8x8 | 56 | 5.268 | 5.328 | 0.523 | 0.515 | 0.498 | 1.0× | 10.2× |
| scc | random 64/128 | 41 | 1.052 | 1.043 | 0.141 | 0.161 | 0.132 | 0.88× | 6.5× |
| scc | random 256/384 | 88 | 9.793 | 9.869 | 1.130 | 1.111 | 0.914 | 1.0× | 8.8× |

Over these 25 workloads Rust takes 125.7 ms, C++ 112.8 ms, `evalI` 3,858 ms and `execZ` 3,851 ms: Rust
is 31× faster than either JVM executor in total, and per workload (geometric means) 5.3× faster than
`evalI` and 7.3× faster than `execZ`, while C++ is 1.35× faster than Rust. Rust is ahead on n-queens
n=8 and the larger temperature worlds, and level on scc's larger graphs; C++ leads most where a workload is
microseconds of small operations. Tables make n-queens 5× and puzzle3-full 11× faster; puzzle15 and
scc run faster untabled (84.2 against 101.3 ms on layer 8).

**Every target**, summed over the workloads both back-ends pass:

| target | C++ (ms) | Rust (ms) | C++ / Rust (total) | C++ / Rust (per workload) | Rust faster on |
| --- | ---: | ---: | ---: | ---: | ---: |
| symbols | 112.8 | 125.7 | 0.90× | 0.74× | 6 of 25 |
| fibonacci | 1,663 | 1,285 | 1.3× | 0.98× | 9 of 26 |
| fibonacci-unrolled | 1,772 | 1,568 | 1.1× | 0.95× | 7 of 26 |
| cstring | 451.9 | 610.2 | 0.74× | 0.68× | 4 of 26 |
| cstring-unrolled | 490.5 | 649.8 | 0.75× | 0.69× | 4 of 26 |
| interned4 | 527.7 | 442.7 | 1.2× | 1.37× | 20 of 26 |
| interned1 | 113.1 | 124.2 | 0.91× | 0.74× | 6 of 25 |
| bits→bytes(fibonacci) | 1,681 | 1,284 | 1.3× | 0.98× | 9 of 26 |
| bits→symbols(fibonacci) | 1,685 | 1,282 | 1.3× | 0.98× | 9 of 26 |
| bytes→symbols(bits→bytes(fibonacci)) | 1,681 | 1,282 | 1.3× | 0.98× | 9 of 26 |
| bytes→bits(cstring) | 7,416 | 3,641 | 2.0× | 2.04× | 21 of 26 |
| bytes→symbols(cstring) | 450.5 | 609.3 | 0.74× | 0.67× | 4 of 26 |
| bytes→bits(interned4) | 7,153 | 4,375 | 1.6× | 3.24× | 26 of 26 |
| **all thirteen** | 25,199 | 17,280 | 1.5× | | |

The bit-level targets are where the trie wins: their programs are thousands of loops over two-way
branching, and each group's rest is a pointer into its source, passed on and unioned back without
being rebuilt, where the C++ store builds each new state through its unique table. The byte targets split: `interned4` (four-byte symbol ids) is 1.2× faster, `cstring` (a byte per
character, NUL-terminated) 0.74×, its decoders being chains of small operations (§7).

## 7. Studying the translation

The runtime and the code generator were profiled with `perf` on the cornerstones, one change at a time.
Times are in ms, in the symbols target, the best of 20, on the same h4d node as the C++ column. The
first five rows were measured while the test capture ran on the node, the rest on an idle node.

| change | total (25 workloads) | puzzle15 layer 8 | n-queens n=8 | puzzle3-full 2×3 | datalog-sn chain 32 | aunt 200 | gol soup 16×16 | scc random 256/384 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| first build | 241.7 | 190.2 | 20.5 | 13.2 | 1.185 | 0.512 | 1.102 | 1.626 |
| gxhash of the path stream | 141.1 | 102.9 | 11.2 | 14.2 | 1.144 | 0.514 | 1.028 | 1.484 |
| outer values hashed once; no tables on a Fixpoint's value | 132.6 | 101.4 | 10.8 | 8.676 | 0.631 | 0.517 | 1.022 | 1.405 |
| restriction as a two-trie walk | 135.0 | 104.0 | 10.5 | 8.634 | 0.578 | 0.306 | 1.027 | 1.314 |
| hybrid restriction | 132.3 | 101.5 | 10.7 | 8.716 | 0.598 | 0.305 | 1.019 | 1.123 |
| tokens: large spaces by their root node | 126.9 | 101.5 | 5.132 | 8.950 | 0.610 | 0.306 | 1.045 | 1.120 |
| single-path `cat`, `head`, invariant bodies; groups tabled only with a loop or a call | 123.1 | 98.4 | 5.151 | 8.472 | 0.605 | 0.305 | 1.017 | 1.106 |
| constant singletons as literals, empty folding, routine tables by cost | 120.6 | 96.3 | 5.162 | 8.045 | 0.622 | 0.331 | 1.026 | 1.118 |
| cheap equality tests in the short-cut | 125.9 | 101.5 | 5.156 | 8.240 | 0.477 | 0.333 | 1.020 | 1.129 |
| final build (§6.3): distribution over unions, `tails_union` loops | 125.7 | 101.3 | 5.206 | 8.150 | 0.477 | 0.325 | 1.029 | 1.111 |
| **C++ back-end** | 113.3 | 94.2 | 5.753 | 4.243 | 0.393 | 0.277 | 0.673 | 1.136 |

What the profiles showed, in the order they were fixed:

1. **Hashing table keys was most of the time.** The first build keyed tables by
   `Catamorphism::hash`, PathMap's own logical hash. It allocates a cache and a child stack per call,
   and it took 76% of n-queens and 46% of puzzle15. One gxhash over the canonical path stream, in a
   reused buffer, halved the total.
2. **Most keys re-hash what has not changed.** puzzle3-full's group keys read 13 loop-invariant spaces,
   hashed per group. They are now named once, where they are bound. A whole-loop table inside a
   Fixpoint was keyed by the Fixpoint's own value, which grows every round, so it never hit; those
   tables are gone.
3. **`PathMap::restrict` is linear in its left operand.** For each child of a node of the left
   operand, it looks the byte up in the right one. Restricting a large relation by a small set — a
   person's parents against all children, a frontier against all edges — then costs the whole
   relation, per call: 66% of aunt, and quadratic. The two-trie walk fixes that, but loses where both
   operands are broad (temperature's prefix restriction ran 2× slower), hence the hybrid.
4. **A large space's key costs as much as the loop it keys.** n-queens tables loops by the rest of
   each group (thousands of boards). Naming a large space by its pinned root node makes those keys
   O(1), and halved n-queens.
5. **Equality needs no hash most of the time.** The short-cut's arguments are passed on unchanged
   (the same root node) or grown (different path counts). Only otherwise are they hashed.
6. **A union only read by an intersection need not be built.** The benchmarks' worst case was
   `(x ∪ y) ∩ z` with two 160,000-path operands and a small `z`: 84× slower than the C++ view, which
   walks the intersection driven by `z`. Distributing the intersection made the symbols benchmarks
   1.3× faster than C++ in total, from level (§6.2).

What did not work, kept out:
- **Equality by `pjoin`.** `pjoin` returns `Identity` only where the nodes agree, so equal spaces
  with different layouts compared unequal. The short-cut then missed, and datalog-sn recursed until
  it hit the depth limit (and in the first replay, overflowed the stack).
- **Tabling by a cost estimate.** Tabling every group whose body has a few operations made n-queens
  5× slower: the keys outweigh the bodies. Not tabling forwarding routines made the cstring decoders
  up to 10× slower: their tables spare the chain below. Groups are tabled when the body has a loop or
  a call. A routine call is tabled when the routine is recursive, has a loop or a call, or has four
  or more operations.
- **Adaptive tables** (a table that answers under 1% of its first 1,024 lookups switches itself off) made
  no difference on the cornerstones; they stay as a guard (`--no-adapt` turns them off).

Where the C++ back-end stays ahead, it is by **fusion**. Its lazy views walk a chain of operations once,
with no intermediate value. Here each operation builds its result trie, so a body of six operations on
small spaces (aunt per person, gol's `neigh`, the cstring decoders) allocates six tries. Where values are
large and shared, PathMap's structural sharing wins instead: the bit- and byte-level targets of the
bigger workloads (§6.3).

## 8. Limits

- **Alphabets beyond a byte.** Symbols programs with more than 256 symbols are refused (7 of the tests'
  226,719 cases, and aunt at 1,000 people). Interning them as several bytes is the `interned4` target.
- **No fusion.** Every operation materializes its trie (§7). Lazy zippers over PathMap
  (`OverlayZipper`, `SubtractZipper`, `ProductZipper`) could fuse a chain, if they could be materialized
  in one walk.
- **Equality is a hash.** The short-cut compares 128-bit hashes when its cheap tests cannot decide, as
  the tables do for small spaces. That is a probabilistic equality, unlike the C++ store's ids.
- **The `recursive` set.** The front end's set of recursive routines (`lower`'s, shared with the C++
  back-end, which uses it only to table groups) did not include some self-calling decoders of the
  translated targets (seen in puzzle15's cstring code). The cost rule tables their calls anyway, but
  their loops' groups are untabled. Why they are missing is not yet understood.
- **Grounded functions** have no Rust counterpart; scc's `sample` is replaced by the least node (§6.3).
