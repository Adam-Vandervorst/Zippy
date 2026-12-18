# The Rust back-end over PathMap

Zippy programs whose path items fit in a byte — Zippy_bytes, Zippy_bits, and Zippy_symbols with at most
256 symbols (docs/WORDS.md) — can be compiled to Rust and run on
[PathMap](https://github.com/Adam-Vandervorst/PathMap), a byte trie with structural sharing and
algebraic operations.
- **What it compiles.** The program's **plan** (`Plan.scala`): the operation graphs `execT` interprets,
  after one front end that both compiled back-ends share — lowering, inlining, tabling as a trie,
  loop-invariant code motion for recursion, delta fixpoints.
- **What it emits.** Each graph node for node as `execT` runs it: a loop moves a read zipper over its
  source's child mask and leaves it where it found it, so nested loops, loops over a path below a rest,
  and routines iterating over a space move that same zipper; a loop's value, and what it is made of,
  is written by one write zipper; the set algebra is PathMap's own operations.
- **Where values live.** A space is a `PathMap<()>`, at PathMap#163 (`focus_value_consistency`), the
  branch PathMap#171 proves Zippy's set algebra on, with PathMap#172's `restrict` on top.

| file | what it is |
| --- | --- |
| [`src/main/scala/Plan.scala`](../src/main/scala/Plan.scala) | the front end both compiled back-ends and `execT` share (§2) |
| [`rust/src/lib.rs`](../rust/src/lib.rs) | the runtime compiled programs are written against: PathMap's operators, the budget, the batch runner |
| [`rust/Cargo.toml`](../rust/Cargo.toml) | the runtime crate, `zippy_pm`, with PathMap pinned to #163's head |
| [`src/main/scala/PathMapBackend.scala`](../src/main/scala/PathMapBackend.scala) | the compiler (a plan to Rust), batches as one crate, the toolchain |
| [`src/main/scala/FstRun.scala`](../src/main/scala/FstRun.scala) | replays a captured test run on a compiled back-end (`--backend pm`), or the plan on `execT` (`--backend plan`), in thirteen targets |
| [`src/test/scala/PathMapBackendCheck.scala`](../src/test/scala/PathMapBackendCheck.scala) | native programs of each dialect, routines and the stationary rule, outlining, the no-dangling-path check |
| [`src/test/scala/CornerstoneFst.scala`](../src/test/scala/CornerstoneFst.scala) | the cornerstones' code in every target (`--backend pm` for Rust), scc included, and their cases at larger sizes |
| [`rust/cornerstones/`](../rust/cornerstones/README.md) | that Rust, one standalone crate per stone and target, with its program and inputs |

## 1. Representation

A space is a **`PathMap<()>`**: a set of byte strings, a path's membership one unit value, the empty path
the root value. PathMap stores it as a trie of nodes of several kinds — dense byte nodes for wide
branching, line-list nodes holding up to two key fragments — behind reference-counted pointers, so:

- **a clone is a reference count**, and values are persistent: an operation copies only the nodes it
  changes and shares the rest with its operands;
- **a group's rest is a zipper's focus**: the child below a head byte, which a loop nested in it reads
  by moving the same zipper on. Taken out as a space of its own (`make_map`) it costs a reference count
  when the child starts a node, and one small node when it starts inside one — so it is taken out only
  where something reads it as a value;
- the algebra is node-level: `join`, `meet`, `subtract` and `restrict` work on whole nodes and bitmasks,
  and recognize a shared subtrie by its pointer.

Unlike the C++ store, equal spaces are not one object, so **equality is not free**. Only the stationary
rule needs it (§2): `zp::equal` takes the same root node as equal, and otherwise walks both tries in
order. `Fixpoint` needs none: PathMap's `join_into` reports whether it changed anything, and a delta
Fixpoint stops when its delta is empty.

The three dialects share the runtime and the C++ back-end's labels (a byte, a bit or a symbol's rank,
plus one): the runner takes one off to get the byte. So a dialect fits when it has at most 256 labels:
bytes and bits always, symbols when the program and its inputs have at most 256 distinct symbols. A
program with more is refused (`Unsupported`), as are grounded functions; its byte translations
(`cstring`, `interned4`, `lenprefix`) run.

## 2. Compilation

`PathMapBackend.transpile` reads the program as symbols (`FstBackend.asSymbols`) and takes its **plan**,
`FstBackend.plan`. The plan is the whole front end, shared with the C++ back-end and with `execT`, which
interprets it (`Plan.run`); no step of it knows which of the three it is for:

1. **Lowering** (`lowerCalls`): a union-saturating self-recursion, or a mutually recursive SCC, becomes a
   `Fixpoint`; an acyclic routine is inlined by one simultaneous substitution per call
   (`Lower.inline`) when it is called once, or its body with its inlined callees is at most 64 nodes
   (`Inlining.Bounded`); the rest stay routines.
2. **Tabling as a trie** (`TrieTable`): in a loop nested in another, a costly subterm that reads only
   the inner loop's head, where the heads come from a space `U` fixed for the outer loops, is computed
   once per head of `U` — as the trie `U.iter(h, _, {h} · E)` — and read back with `Unwrap(T, h)`. The
   graph optimizer then hoists `T` out of the outer loops. n-queens' `aoe(q, k, n)` is the example. A
   head may be spread over a chain of Iterations over rests, as a symbol is in `interned4`, or over
   rests filtered by fixed sets, as in the unrolled decoders.
3. **The stationary rule.** In a recursive routine `r = l ∪ r(args)` (either way round, or `r(args)`
   alone, which is `∅ ∪ r(args)`), the self-call is marked `r#s` and evaluates to ∅ when its arguments
   equal the routine's parameters. This is `eval`'s Call rule, applied at the call instead of in the
   callee.
4. **Loop-invariant code motion for recursion** (`StaticArguments`): in a recursive routine, a
   subterm that reads only *static* parameters (the ones every recursive call passes on unchanged)
   has the same value at every depth. It becomes an extra parameter, computed at the calls from
   outside the recursion. This is `optimize`'s hoisting, carried to where a translation has a routine
   instead of a loop: WordTranslate decodes a symbol-level Iteration with a recursive routine per byte
   or bit of the head, passing the outer heads on unchanged. From a routine that is not recursive, two
   kinds of term are hoisted:
   - its tables (2): the routine may be called once per group of a loop around the call, and the table
     belongs where its set is fixed;
   - its costly terms over parameters that every call passes on from the caller's own. These climb a
     chain of routines to where those values are bound, as along a chain of decoders that count down
     (the unrolled ones, and the length-prefix code's).
5. **`simplify`, `transpile` and `optimize`.** `Plan.simplify` is the generic algebra, before any back-end
   sees the term, so `execT` checks it on every replay:
   - the identities of ∅ and of the empty path: `Unwrap(∅, p)` is ∅, `"" · x` is `x`;
   - **constant folding**: a concatenation of constant paths is one constant; the set operations, `Wrap`
     and `Unwrap` by a constant, `TailsUnion` and a constant's singleton, over literals, are one literal;
   - **path fusion**: `Wrap(Wrap(x, p), q)` is `Wrap(x, q · p)`, `Unwrap(Unwrap(x, p), q)` is
     `Unwrap(x, p · q)`, and `Wrap({p}, q)` is `{q · p}`. A rule applies only when the outer path reads no
     name the inner term does not, so the fused term hoists as far as the inner one did;
   - `{p} · x` is `Wrap(x, p)`;
   - **the consumer moved into its producer** (`Lower.consumeTails`, `Lower.consumeUnwrap`; the
     supercompiler's `tailsu-consume` and `unwrap-consume`). `TailsUnion` and `Unwrap(_, q)` preserve
     unions, the empty one included. So they move through a union's operands and into a loop's body,
     which the loop unions over its groups (`Unwrap` only when `q` reads neither of the loop's
     binders). There they cancel the prefix a producer put in front:
     - `Unwrap(Wrap(A, p · r), p)` is `Wrap(A, r)`, and `Unwrap(Wrap(A, p), p · r)` is `Unwrap(A, r)`;
     - `TailsUnion(Wrap(A, x · r))` is `Wrap(A, r)` when `x` is exactly one item: a constant's first
       item, or a loop's head. A head is one item of the program's own alphabet, and `TailsUnion` drops
       one such item, so after a translation it is one byte or bit, as the head is.

     The move is guided: it is made only where it reaches a wrap it cancels, since moving a consumer
     into every loop and union operand for nothing multiplies it. A loop over a union of sources is
     not split: a head both share merges their groups (`law_iter_set`'s N05);
   - **before a translation**: FstRun runs `simplify` on a case's symbol program
     (`Plan.simplifyProgram`, main and routines) before translating it to bits or bytes. A translation
     lowers a symbol to several bytes or bits and a consumer to decoder loops, so `TailsUnion` is no
     longer one operation there, and a head no longer one item. The pass runs on every program, in
     every target. `-Dzippy.translate.simplify=false` turns it off;
   - **a guard asks no order**: `headed(src)` is `src.iter(_, _, {ε})`, `{ε}` iff the source has a
     group. `Lower.headedGuard`'s `Range(src, -1, 0)`, the last path in the canonical order (headed iff
     any path is), asks for an order. lenprefix cannot keep it, and after any other translation it is
     an ordered slice of the encoded source, materialized and walked. A translation turns a loop
     whose body reads neither binder into one over the target's first items, decoding nothing,
     since a codeword is never empty. So a guard is one test in every target (§7 step 9);
   - **the identity iteration**: `A.iter(h, t, p · h · t)`, `p` reading neither binder, is
     `Wrap(A \ {ε}, p)`. Until 2026-11-16 `Lower.Iter_Ident` returned `A` itself, which is wrong when
     `A` holds the empty path. The coverage census had it proved but never exercised;
   - **loop-invariant code motion**, with `Lower`'s laws: the operands of an Iteration's body that read
     neither its head nor its rest are one value, `headed(src) · (their union)`, beside the loop over
     the others (`IterUnion_Indep` for all of them at once, `IterInvariant_Drop` when there are no
     others); and a factor of a composition body that reads neither binder is outside the loop
     (`IterComposition_Indep`). The guard `headed(src)` reads the rest of any loop around it, so that
     loop's body is a composition with an invariant factor, which leaves it too. A value under `k`
     loops that read nothing else ends up `T · v`, where `T` is the `k` loops over the guard: a
     **test**, `{ε}` if the outer source has a path of `k` items or more (`Plan.test`);
   - **distributivity**, last, once per union tree: `g · a ∪ g · b` is `g · (a ∪ b)` and `a · g ∪ b · g`
     is `(a ∪ b) · g`. Loops side by side with invariant bodies over one source then test it once. A
     product of unions that an inliner wrote out as a union of products is a product again. gol's
     neighbourhood, nine `xᵢ · yⱼ`, becomes `(x₁ ∪ x₂ ∪ x₃) · (y₁ ∪ y₂ ∪ y₃)`, and n-queens' four
     become one: one concatenation of two unions instead of nine or four, and no unions of their
     results.

   Before, `optimize` hoisted these values one union operand at a time. It left the loop with one
   operand as an invariant body and gave the other push_out's guard, so the two were the same test
   twice. And no rule moved the value out of the loops around, which every compiled program then
   walked. At bytes→bits, the cstring decoder's terminator branch walked the eight bit levels of the
   NUL byte, then tested twice and joined two values at its last bit. Now it tests once whether the
   symbol ends there, and builds one value.

   Then `transpile` and `optimize` build each routine's operation graph, hoist loop invariants, share
   common subexpressions, and sink what only loops that run at most once read back into them. A value
   that stays hoisted out of loops, and that they read only behind a selective guard (in a loop that
   runs at most once, or under a test of a filtered source `x <| Y`), is **lazy** (`Plan.lazyNodes`):
   both emitters compute it the first time it is needed, C++ into a memo and Rust into a `OnceCell`,
   each set by one lambda or closure. So it is computed at most once per run of its scope, and only if
   needed. One that a loop's body reads on every group, or behind a guard that only asks whether a rest
   has a group, which nearly always holds, stays before the loop (§7 step 9).
6. **Delta fixpoints.** A `Fixpoint` whose step distributes over unions of its variable
   (`Plan.additive`) becomes a `DeltaFixpoint`, run semi-naively: each round applies the step to the
   last round's new paths only (DeltaIR.scala's delta schedule, without mixed terms). A call is additive
   in an argument when its routine is. `Plan.additivity` finds which routines are as a greatest
   fixpoint over the whole plan.

The memo tables of the first version are gone, from the runtime and from the generated code (§4).

Code is generated on demand from each graph, scope by scope. A node's `let` is written into its own
scope's block when something first needs it, which is before any loop that reads it.

- **Values.** Every space node is a `let sN: Space`, read as `&sN`. A value nothing else reads is moved,
  not cloned, so the trie that receives it is uniquely owned and grows in place.
- **Loops move zippers; they do not build spaces.** An Iteration or Fold is a `for` over a read
  zipper's child mask: `for h in rz.child_mask().iter()`, `rz.descend_to_byte(h)`, the body,
  `rz.ascend_byte()`. The loop is *adiabatic*: it leaves the zipper where it found it, having dived
  below it and come back. So:
  - a group's rest is the zipper's focus. Nothing is copied out of the trie unless the rest is read as a
    value of its own (`rz.make_map()`, written where it is read), and the zipper descends at all only if
    the body reads the rest;
  - a loop over a rest, or over `Unwrap(rest, p)`, moves the zipper that is already there
    (`rz.descend_to(p)`, the loop, `rz.ascend(|p|)`) instead of opening one on a new space. Such a zipper
    is a **cursor**; code reads it at the focus of the innermost loop around the code that moves it;
  - a space from an outer scope that a loop reads through a zipper — as its source, or below a path,
    `Unwrap(x, p)` — has one zipper standing in its own scope, opened once. Code inside descends from it
    and ascends back, instead of opening a zipper (and building an `unwrap`) on every pass;
  - a path that is a stretch of a cursor's path — a loop's head, nested heads concatenated, a constant
    a head filter fixes — is a slice of the zipper's own path (`&rz.path()[i..j]`). When it holds heads
    the zipper did not descend to, it is a stack array (`[0x01, h]`); only a path the compiler cannot
    spell is a `cat_path`.
- **Writing in place.** A loop's value is written through a write zipper: each group's result joined at
  the focus, or below the head byte when it is `Wrap(X, h)` (`wz.descend_to_byte(h)`, `X`,
  `wz.ascend_byte()`). What a group's result is made of is written by that same zipper, not built and
  joined:
  - a union operand by operand;
  - `Wrap(x, p)` as `wz.descend_to(p)`, `x`, `wz.ascend(|p|)`, and a singleton as `descend_to`, `set_val`,
    `ascend`;
  - a nested loop group by group, into the same `wz`;
  - a rest, or an `Unwrap` of one, as `wz.join_into(&rz)` from the read zipper;
  - `x · y` through `zp::cat_into`.

  A union's operands are written in this order: in place first, then values of their own (moved in),
  then shared values and a cursor's subtries. PathMap's write zipper copies every shared node it
  descends through, and joining a shared value first would put shared nodes on later paths.
- **Tests.** `Plan.test` is shared by both compiled back-ends. A loop whose value at each group is
  `{ε}` is a test of depth 1. An example is the guard `Range(x, -1, 0).iter(_, _, {ε})`, which is `{ε}`
  iff `x`'s last path has a group, that is iff `x` has one. A loop whose value at each group is a test
  of its rest is a test one deeper. A test of depth `k` holds if its source has a path of `k` items or
  more. `Plan.minLength` bounds the length of the source's paths from below, through restrictions by,
  concatenations with and wraps in constants. When every path is at least `k` long, the test is depth
  1. In Rust, depth 1 is `!(rz.child_mask() & mask).is_empty_mask()`. Deeper is `zp::has_depth`, which
  calls PathMap's `descend_first_k_path`: a search that stops at the first such path and leaves the
  zipper where it was. `test · y` and `y · test` are `y` under the test. Every node that only the test
  reads is computed under it, so a decoder called once per byte computes its symbol-complete branch
  once per symbol, not at every byte. (A loop whose body reads neither head nor rest, which `optimize`
  can still leave, is the same test of depth 1.) In C++ it is `has_groups(x) ? y : ∅`, or
  `zf::has_depth`, with `y`'s view inside the branch taken. Over a filtered source it is
  `zf::has_depth_in`, which scans `x`'s own arcs as a loop over the filter does. The first C++ build
  materialized `x <| Y` to test it, and the hottest decoder of every cstring program did that once per
  byte: the cornerstones in C++ came out 1.18× slower, against 1.26× faster in Rust, where the test
  reads the filter as a child mask.
- **Filtered sources.** A loop over `x <| Y` or `x \| Y`, where `Y` is a constant set of one-item paths,
  runs over `x`'s child mask ANDed with `Y`'s mask (or its complement). The mask is written as a
  constant, so neither operation is computed, and a mask of one byte makes the head that constant. Every
  step of every decoder of the translated targets is one of these: `(s <| "00").iter(…) \/ (s \| "00").iter(…)`.
- **Fixpoint** is a `loop` whose round computes the step in a block of its own (so its borrows of the
  current value end) and stops when `zp::grow` — `join_into` — reports that nothing changed. In a
  `DeltaFixpoint` the step reads `delta`, the initial value in the first round (an additive step can
  add to ∅: `Empty.fix(r, r \/ s)` is `s`) and the last round's new paths after that:
  `delta = step \ cur`, stopping when it is empty, else `cur ∪= delta`.
- **Routines** are Rust functions, `fn rN(rt, a0: &[u8]…, b0: &zp::Space…)`.
  - **Zipper parameters.** A space parameter the routine iterates over (through head filters and
    `Unwrap`s), or passes on to such a parameter, is a read zipper lent by the caller, `b0: &mut zp::Rz`:
    at the argument's focus when the argument is a cursor's, and opened on it otherwise. A decoder
    recursing once per byte therefore moves one zipper down the trie, and both of its filtered loops
    read that zipper.
  - **Depth parameters.** A path parameter that is such a zipper's path from some depth is passed as
    that depth (`n0: usize`) and read as a slice of the zipper's path. That is the shape of a decoder's
    head so far, `r(head · b, rest)`. Each call is checked against that law. Where one does not keep it,
    the parameter is a path again and the program is emitted anew.
  - **The stationary rule.** A stationary self-call is `if <arguments equal parameters> { ∅ } else
    { rN(…) }`, testing only the arguments that are not the parameter itself.
- **What the compiler knows stays in the code.** Path constants are byte-string literals (`b"\x0b"`), a
  concatenation of constants one literal. Literal spaces are statics (`static L0: LazyLock<Space>`),
  built by the program's `init` before the clock starts. A constant's singleton is a literal. `Range`'s
  bounds are normalized (`RangeBounds.normalize` where the bounds alone decide it): the operand, ∅, or
  `zp::take(x, from, until)`, with `zp::range` only for bounds counted from the end. An n-ary union of
  values is one owned trie grown in place (`zp::grow`). An operation on an empty operand, or a wrap by
  the empty path, is folded away. The only run-time inputs are main's free names, `&i.r[n]` and `&i.m[n]`.
- **Distribution.** An intersection or restriction of a union that nothing else reads is distributed
  over the union's operands — `(a ∪ b) ∩ c` as `(a ∩ c) ∪ (b ∩ c)` — so the union is never built and a
  small `c` bounds the work.
- **Outlining.** Loops nested 20 deep, or met after a function's 2,500th line, become a function of
  their own. Its parameters are the outer values the loop reads, and those it reads through: a filter's
  operand, an `Unwrap`'s source and path, a test's source. Cursors do not cross into it: it reads values.

The aunt query, in the symbols target (rust/cornerstones/aunt/01-symbols.rs), is one loop. The family
is read through one zipper standing outside the loop; the loop moves it to each person's parents and
back. The people's zipper never descends, since nothing reads a person's rest. Each person's aunts are
joined below the person by the loop's own write zipper:

```rust
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s5 = zp::unwrap(&i.m[1], b"\x0b");          // family("parent")
    let s6 = zp::unwrap(&i.m[1], b"\x08");          // family("child")
    let mut z7 = i.m[1].read_zipper();              // the family, read from inside the loop
    z7.descend_to(b"\x09");
    let s16 = z7.make_map();                        // family("female")
    z7.ascend(1);
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask()).iter() {     // each person
          rt.tick();
          wz2.descend_to_byte(h4);                 // their aunts go below them
          let p9 = [0x08, h4];
          z7.descend_to(&p9);
          let s10 = z7.make_map();                 // their parents
          z7.ascend(2);
          let s11 = zp::res(&s6, &s10);
          let s12 = zp::tails_union(&s11);         // their grandparents
          let s13 = zp::res(&s5, &s12);
          let s14 = zp::tails_union(&s13);         // those grandparents' children
          let s15 = zp::sub(&s14, &s10);
          let s17 = zp::inter(&s15, &s16);
          wz2.join_map_into(s17);
          wz2.ascend_byte();
        }
      }
    }
    let s18 = zp::wrap(&s1, b"\x01");               // "Aunt"
    s18
}
```

A cstring decoder (n-queens, rust/cornerstones/nqueens/04-cstring.rs) reads a symbol's bytes up to its
NUL. It recurses once per byte with its zipper, `b0`, lent at the byte's rest, and with no path at all:
the symbol so far is `b0.path()[n0..]`:

```rust
fn r4(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, …) -> zp::Space {
    …
      for h71 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {    // the NUL
        rt.tick();
        b0.descend_to_byte(h71);
        let s74 = r8(rt, d72 + 1, a1, &p73, &mut *b0, &mut *b1, …);               // the next symbol
        wz70.join_map_into(s74);
        b0.ascend_byte();
      }
      for h75 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, …])).iter() { // another byte
        rt.tick();
        b0.descend_to_byte(h75);
        let s77 = r4(rt, n0, a1, &mut *b0, &mut *b1, …);
        wz70.join_map_into(s77);
        b0.ascend_byte();
      }
    …
}
```

## 3. The operators

Each is PathMap's own, as PathMap#171 (`lean/PrunedModel/Zippy.lean`) defines Zippy's operators by
zipper programs on #163 — where a subtrie includes the value at its root, so that `join_into`,
`restrict`, `insert_prefix` and the k-path collapses agree with Zippy at the focus value:

| Zippy | `rust/src/lib.rs` | PathMap |
| --- | --- | --- |
| `x \/ y`, `x /\ y`, `x \ y` | `union`, `inter`, `sub`; `grow` in place | `join`, `meet`, `subtract`; `join_into` |
| `x <| y` | `res` | `restrict` (with #172) |
| `x \| y` | `raf` | `x \ (x <| y)` |
| `Wrap(x, p)` | `wrap` | `descend_to(p)` in an empty map, `graft_map(x)` |
| `Unwrap(x, p)` | `unwrap`, or a zipper descended and ascended again | `descend_to(p)`, `make_map` |
| `x · y` | `cat`, `cat_into` | `join_map_into(y)` at each value of `x`; a single path is a `wrap` |
| `TailsUnion(x)`, `TailsIntersection(x)` | `tails_union`, `tails_inter` | `join_k_path_into(1)`, `meet_k_path_into(1)` |
| `Range(x, lo, hi)` | `take`, `range` | `to_next_val` from `from` to `until` |
| `Head(x)`, a test for a group | the generated loop | the focus's `child_mask` |

**Restriction.** At #163, `PathMap::restrict` visited every child of a dense node of its left operand,
and looked each up in the right one. Restricting a large relation by a small set (a person's parents
against the whole child relation, a frontier against all edges) then cost the whole relation, per call.
The first version of this runtime walked both tries itself, falling back to `restrict` where both were
broad. PathMap#172 makes `restrict` intersect the left node's mask with the right one's branches and
visit only the overlap. On #163 with #172 cherry-picked (§5), the runtime's `res` is `restrict`. Kept
as an A/B on the cornerstones, the old walk is 1.04× slower in total and 1.75× slower on aunt.

**No dangling paths.** No operator may leave a path that leads to no value (a group would appear with
an empty rest). The runner's `--check` fails any value with one, and every test and benchmark replay
runs with it.

## 4. No tables

The first version tabled results by what they read: a recursive routine's calls, a loop nested in a
loop, a loop's groups inside a Fixpoint. Keys were built from path streams and root-node tokens. That
cost a third of its code and most of its profiles. What the tables saved was work the front end now
saves (§2), measured on the cornerstones in every target (§7):

- **A Fixpoint's old paths**, which a naive round meets again. Delta Fixpoints apply the step to the new
  paths only. This includes Fixpoints whose step calls routines, through the additivity of the plan's
  routines: puzzle3-full in cstring takes 44 ms, against 3,106 ms untabled with naive rounds and 22.7 ms
  tabled.
- **A head's repeated work** in nested loops. Tabling as a trie computes it once per head, as a trie:
  n-queens n=8 in interned4 takes 6.5 ms, against 37.3 ms without it and 12.6 ms tabled.
- **A recursion's invariant work.** Static-argument hoisting does it once per call from outside:
  puzzle15 layer 8 in cstring takes 725 ms, against 4,919 ms without it and 504 ms tabled. Up a chain
  of routines, over the parameters every call passes on, it is done once per decoded loop: puzzle15
  layer 8 in cstring-unrolled takes 297 ms (547 ms tabled).
- **Nothing else, mostly.** The other tables mostly cost their keys: scc runs 1.6–3.2× faster without
  them, datalog-sn 1.8×, and the small benchmark suites 1.2–2.2×. The exceptions are the large
  Fixpoint-heavy benchmark suites, 5–20% slower without tables (§6.2), and tables over heads that a
  translation decodes with routines (§8).

## 5. Building and running

The runtime builds against PathMap#163's head with PathMap#172's commit on top. Until one branch has
both, cherry-pick it, and point cargo at the checkout with a `[patch]` in a cargo config file (here
`~/.cargo/config.toml`, so that `rust/Cargo.toml` keeps its pin):

```bash
git clone https://github.com/Adam-Vandervorst/PathMap pm172 && git -C pm172 checkout 864a2b8345cd1f5c6223362e3d15bd3b78857455
```

```bash
git -C pm172 fetch origin pull/172/head && git -C pm172 cherry-pick 4a399a3a038bccc8aa53b9c1613f9dbf4ed94ff1
```

```toml
[patch."https://github.com/Adam-Vandervorst/PathMap"]
pathmap = { path = "/path/to/pm172" }
```

```bash
cargo build --release --manifest-path rust/Cargo.toml
```

This builds `rust/target/release/libzippy_pm.rlib` and its dependencies (PathMap, smallvec; jemalloc as
the allocator). Set `$ZIPPY_PM` to `rust/target/release`. A batch is one `rustc` invocation against it,
at `-C target-cpu=native`, with the same `rustc` that built the crate (the `rustc` tool in
`toolchain.conf`).

```bash
sbt "testOnly morkl.PathMapBackendCheck morkl.FstBackendCheck"
```

```bash
sbt "Test/runMain morkl.FstRun <capture dir> <work dir> --backend pm"
```

```bash
sbt "Test/runMain morkl.CornerstoneFst <out dir> 60 --backend pm"
```

`FstRun --backend pm` takes FstRun's options (`--targets`, `--suites`, `--reps`, `--jvm`, `--opt -On` for
rustc's opt-level n); `--backend plan` interprets each job's plan with `execT` instead, which checks the
shared front end on its own. The runner (`<binary> <data> [--millis N] [--steps N] [--depth N]
[--counts] [--check]`) reads the C++ runner's data files and speaks its protocol, so FstRun drives both
back-ends alike. It reports, per case, the best, first, mean and standard deviation of the repetitions'
times (`C <id> ok <paths> <best ns> <first ns> <steps> <mean ns> <sd ns>`).

## 6. Results

Everything ran on one `cpu-h4d-xlarge` compute node (2 × AMD EPYC 9B45, 192 cores, 1.4 TiB), on
2026-11-02, with rustc 1.99.1, PathMap at #163's head with #172 on top (§5), and the C++ back-end built
from this tree, on the same plans. Timings are 5 repetitions per case: the best is reported, and the
standard deviation over the mean ("sd") shows how stable it is. Microsecond cases vary by tens of
percent, cases above a millisecond by a few. "Before" is the previous build of this back-end
(2026-10-30: loops opened a zipper and built a space of their own at every level), timed on the same
node and cases, one build after the other on the node's second socket while the replays ran on the
first.

### 6.1 Every test and benchmark on the back-end

The captures are new, from this tree: `testOnly morkl.*` with `-Dzippy.words.capture`, and the benchmark
suites with no per-program cap. Each case's value from `eval` is compared, encoded, with the
back-end's in each of FstRun's thirteen targets. The Rust runs use `--check` (no value may have a path
to no value) on every evaluation. The same cases also ran on the C++ back-end, and as the plan
interpreted by `execT` (`--backend plan`), which checks the front end — `Plan.simplify` included — on
its own. On the final build:

| run | cases | Rust | C++ | plan (`execT`) |
| --- | ---: | ---: | ---: | ---: |
| tests (`eval`), thirteen targets | 448,293 | 5,698,179 of 5,698,179 pass | 5,698,193 of 5,698,193 pass | 5,698,189 of 5,698,193 pass |
| tests first seen by `evalI` or `execZ`, four targets | 668,005 | 2,672,004 of 2,672,004 pass | 2,672,020 of 2,672,020 pass | 2,672,020 of 2,672,020 pass |
| benchmarks, thirteen targets | 586 | 7,601 of 7,601 pass | 7,609 of 7,609 pass | — |

No evaluation gave a wrong value. The plan's other four ran past `execT`'s 120 s. Not counted above:
- the symbols cases with more than 256 symbols, which Rust refuses (14, 16 and 8 in the three runs);
- the cases `lenprefix` refuses because they use `Range` or `Fold` (129,616 tests and 9 benchmarks, in
  every run).

The replays of the first zipper build found six bugs in it, each fixed before the runs above:
- a value written into a union twice, once through a node that only passes it on (`Range(x, 0, 0)` is
  `x`), was moved there the first time;
- a node read only under a test was taken for one read once, and written in place by each of its three
  readers;
- a test descended a shared zipper to its source's groups and left it there while its body ran;
- a zipper standing below a path (`Unwrap(x, "path")`) has that path on its own path, which its slices
  did not count;
- a depth parameter's stretch of one zipper's path, descended by another, was counted as one byte;
- a value computed and then not read named an input the code never reads, so two programs with the same
  code read inputs of different numbers (the code now states how many it reads).

Two more were caught earlier, by the cornerstone replays and a fuzz of PathMap's write zipper: a value
moved into a write zipper and then read again, because two nodes shared one set operation, and
PathMap's `set_val_at` losing paths below the root (§8).

### 6.2 The benchmarks

The benchmark suites in the four targets that matter most for a byte trie: symbols, interned4, cstring
and lenprefix. Times are the best of 5, in ms, summed ("base" is before, "final" this build). 8 of the
586 workloads have more than 256 symbols and are left out of the symbols rows; `lenprefix` refuses the
9 that use `Range` or `Fold`.

| target | workloads | base | final | base / final (total) | (geo. mean) | faster on |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| symbols | 578 | 154.4 | 142.9 | 1.1× | 2.00× | 403 of 578 |
| cstring | 586 | 476.8 | 333.9 | 1.4× | 2.21× | 420 of 586 |
| interned4 | 586 | 226.4 | 197.1 | 1.1× | 2.11× | 407 of 586 |
| lenprefix | 577 | 314.8 | 275.0 | 1.1× | 2.11× | 407 of 577 |
| **all** | 2327 | 1,172 | 948.8 | 1.2× | 2.11× | |

Per suite:

| suite | target | workloads | base | final | base / final |
| --- | --- | ---: | ---: | ---: | ---: |
| morkl.AblationStages | cstring | 446 | 7.471 | 3.869 | 1.9× |
| morkl.AblationStages | interned4 | 446 | 3.098 | 2.150 | 1.4× |
| morkl.AblationStages | lenprefix | 444 | 3.850 | 2.498 | 1.5× |
| morkl.AblationStages | symbols | 446 | 1.939 | 1.350 | 1.4× |
| morkl.GraphBench | cstring | 11 | 39.5 | 23.1 | 1.7× |
| morkl.GraphBench | interned4 | 11 | 9.125 | 6.836 | 1.3× |
| morkl.GraphBench | lenprefix | 9 | 17.6 | 13.9 | 1.3× |
| morkl.GraphBench | symbols | 9 | 5.392 | 4.082 | 1.3× |
| morkl.RecursionLoweringBench | cstring | 22 | 13.6 | 6.096 | 2.2× |
| morkl.RecursionLoweringBench | interned4 | 22 | 7.543 | 3.427 | 2.2× |
| morkl.RecursionLoweringBench | lenprefix | 22 | 8.054 | 4.158 | 1.9× |
| morkl.RecursionLoweringBench | symbols | 22 | 4.445 | 1.779 | 2.5× |
| morkl.SCOptBench | cstring | 12 | 64.2 | 37.7 | 1.7× |
| morkl.SCOptBench | interned4 | 12 | 11.6 | 8.911 | 1.3× |
| morkl.SCOptBench | lenprefix | 10 | 28.0 | 22.2 | 1.3× |
| morkl.SCOptBench | symbols | 12 | 7.734 | 5.825 | 1.3× |
| morkl.SubgraphHoistBench | cstring | 4 | 5.400 | 2.305 | 2.3× |
| morkl.SubgraphHoistBench | interned4 | 4 | 1.114 | 0.479 | 2.3× |
| morkl.SubgraphHoistBench | lenprefix | 4 | 2.106 | 1.230 | 1.7× |
| morkl.SubgraphHoistBench | symbols | 3 | 0.607 | 0.284 | 2.1× |
| morkl.TrieBench | cstring | 19 | 174.7 | 102.1 | 1.7× |
| morkl.TrieBench | interned4 | 19 | 53.0 | 41.1 | 1.3× |
| morkl.TrieBench | lenprefix | 16 | 102.1 | 80.5 | 1.3× |
| morkl.TrieBench | symbols | 16 | 30.1 | 24.6 | 1.2× |
| morkl.ZipperScaleBench | cstring | 72 | 172.0 | 158.8 | 1.1× |
| morkl.ZipperScaleBench | interned4 | 72 | 140.9 | 134.2 | 1.1× |
| morkl.ZipperScaleBench | lenprefix | 72 | 153.1 | 150.5 | 1.0× |
| morkl.ZipperScaleBench | symbols | 70 | 104.1 | 105.0 | 0.99× |

The geometric mean (2.1×) is far above the total (1.2×): most workloads are small, and constant folding
(§2) computes many of them, or most of their algebra, before the clock. The large ones gain where they
iterate — TrieBench, GraphBench and SCOptBench by 1.2–1.7×, which before were slower than with the old
tables — and not where they are one PathMap operation over two large tries (ZipperScaleBench).

The small suites (CorpusRuntimes and ExecutorOverheadBench, every 50th of their 858,783 cases, most of
them microseconds), summed:

| target | workloads | base | final | base / final (total) | (geo. mean) | faster on |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| symbols | 17183 | 20.3 | 16.0 | 1.3× | 1.26× | 13209 of 17183 |
| cstring | 17183 | 59.3 | 39.9 | 1.5× | 1.55× | 16808 of 17183 |
| interned4 | 17183 | 54.1 | 37.1 | 1.5× | 1.47× | 15650 of 17183 |
| lenprefix | 10620 | 30.2 | 21.5 | 1.4× | 1.47× | 10012 of 10620 |
| **all** | 62169 | 163.9 | 114.5 | 1.4× | 1.43× | |

### 6.3 The cornerstones

The seven cornerstones and scc, at their own sizes and larger ([rust/cornerstones/](../rust/cornerstones/README.md)
has the code and the per-stone tables), 26 workloads in thirteen targets. All 329 Rust evaluations and
all 330 C++ ones pass. Aunt at 1,000 people has 1,001 symbols, so the Rust symbols target refuses it.
`lenprefix` refuses gol (it counts neighbours with `Range`) and scc (it picks a pivot with `Range`).

**Every target**, summed over the workloads all three pass:

| target | workloads | C++ | Rust before | Rust | before / now | C++ / Rust (total) | C++ / Rust (per workload) | Rust faster on |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| symbols | 25 | 105.9 | 135.1 | 74.8 | 1.8× | 1.4× | 1.19× | 16 of 25 |
| fibonacci | 26 | 904.9 | 822.9 | 435.4 | 1.9× | 2.1× | 1.66× | 22 of 26 |
| fibonacci-unrolled | 26 | 919.3 | 1,281 | 689.4 | 1.9× | 1.3× | 1.51× | 21 of 26 |
| cstring | 26 | 594.2 | 907.6 | 336.7 | 2.7× | 1.8× | 1.22× | 16 of 26 |
| cstring-unrolled | 26 | 226.5 | 376.1 | 195.5 | 1.9× | 1.2× | 1.18× | 16 of 26 |
| interned4 | 26 | 412.4 | 285.9 | 152.1 | 1.9× | 2.7× | 2.48× | 26 of 26 |
| lenprefix | 18 | 377.0 | 395.8 | 228.8 | 1.7× | 1.6× | 1.90× | 16 of 18 |
| bits→bytes(fibonacci) | 26 | 901.9 | 822.6 | 434.7 | 1.9× | 2.1× | 1.66× | 21 of 26 |
| bits→symbols(fibonacci) | 26 | 898.8 | 823.6 | 434.4 | 1.9× | 2.1× | 1.65× | 20 of 26 |
| bytes→symbols(bits→bytes(fibonacci)) | 26 | 895.6 | 824.1 | 434.8 | 1.9× | 2.1× | 1.65× | 21 of 26 |
| bytes→bits(cstring) | 26 | 5,743 | 3,288 | 2,243 | 1.5× | 2.6× | 3.29× | 26 of 26 |
| bytes→symbols(cstring) | 26 | 630.5 | 934.9 | 336.8 | 2.8× | 1.9× | 1.23× | 15 of 26 |
| bytes→bits(interned4) | 26 | 5,066 | 1,800 | 1,017 | 1.8× | 5.0× | 5.85× | 26 of 26 |
| **all thirteen** | | 17,676 | 12,698 | 7,013 | 1.8× | 2.5× | | |

Rust is 1.8× faster than before in total (1.5× per workload), and now faster than C++ in every target:
2.5× over all thirteen, where before it was 1.5×, and slower in symbols, cstring and the unrolled ones.
The decoding targets gain most (cstring 2.7×): a decoder recurses with its zipper lent and no path, both
of its loops read that zipper, and its symbol-complete branch runs once per symbol (§2).

In the symbols target:

| stone | size | value paths | C++ | sd | Rust before | Rust | sd | before / now | C++ / Rust |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aunt | pipeline | 3 | 0.0019 | 91% | 0.0029 | 0.0025 | 63% | 1.2× | 0.78× |
| aunt | 200 people | 772 | 0.314 | 8% | 0.200 | 0.181 | 11% | 1.1× | 1.7× |
| datalog-sn | pipeline | 6 | 0.0017 | 127% | 0.0032 | 0.0031 | 58% | 1.0× | 0.54× |
| datalog-sn | chain 32 | 496 | 0.295 | 3% | 0.297 | 0.288 | 3% | 1.0× | 1.0× |
| datalog-sn | random 64/96 | 998 | 0.279 | 5% | 0.252 | 0.260 | 7% | 0.97× | 1.1× |
| gol | pipeline | 3 | 0.0322 | 11% | 0.0530 | 0.0499 | 12% | 1.1× | 0.65× |
| gol | glider | 5 | 0.0547 | 5% | 0.0844 | 0.0789 | 3% | 1.1× | 0.69× |
| gol | soup 8x8 | 23 | 0.232 | 5% | 0.359 | 0.335 | 3% | 1.1× | 0.69× |
| gol | soup 16x16 | 92 | 0.925 | 2% | 1.233 | 1.163 | 1% | 1.1× | 0.79× |
| puzzle15 | pipeline | 2 | 0.220 | 26% | 0.273 | 0.150 | 22% | 1.8× | 1.5× |
| puzzle15 | layer 4 | 64 | 4.424 | 7% | 5.963 | 3.239 | 0% | 1.8× | 1.4× |
| puzzle15 | layer 8 | 1,158 | 87.9 | 6% | 109.1 | 59.8 | 0% | 1.8× | 1.5× |
| temperature | pipeline | 9 | 0.0004 | 88% | 0.0004 | 0.0004 | 38% | 1.0× | 1.0× |
| temperature | 256 cells | 129 | 0.0010 | 23% | 0.0007 | 0.0007 | 51% | 0.96× | 1.4× |
| temperature | 4096 cells | 2,049 | 0.0015 | 34% | 0.0009 | 0.0010 | 93% | 0.93× | 1.5× |
| temperature | NOAA slice | 1,152 | 0.0003 | 70% | 0.0001 | 0.0001 | 59% | 1.0× | 2.0× |
| nqueens | pipeline | 32 | 0.0733 | 13% | 0.108 | 0.0552 | 31% | 2.0× | 1.3× |
| nqueens | n=6 | 144 | 0.448 | 5% | 0.531 | 0.249 | 11% | 2.1× | 1.8× |
| nqueens | n=8 | 5,888 | 5.497 | 0% | 5.053 | 2.405 | 7% | 2.1× | 2.3× |
| puzzle3-full | pipeline | 12 | 0.0811 | 12% | 0.173 | 0.0981 | 14% | 1.8× | 0.83× |
| puzzle3-full | 2x3 | 360 | 4.155 | 2% | 10.4 | 5.900 | 1% | 1.8× | 0.70× |
| scc | g3 | 6 | 0.0158 | 42% | 0.0172 | 0.0131 | 30% | 1.3× | 1.2× |
| scc | cycles 8x8 | 56 | 0.238 | 4% | 0.161 | 0.122 | 5% | 1.3× | 2.0× |
| scc | random 64/128 | 41 | 0.118 | 11% | 0.103 | 0.0550 | 26% | 1.9× | 2.1× |
| scc | random 256/384 | 88 | 0.651 | 3% | 0.677 | 0.341 | 6% | 2.0× | 1.9× |

What remains slower than C++ is the microsecond pipelines, gol and puzzle3-full in symbols, and the
cstring decoders on n-queens and datalog-sn: many small operations, which C++'s lazy views fuse.

### 6.4 PathMap's OEIS benchmark

PathMap's `benches/oeis.rs` reads OEIS's stripped file (375,842 integer sequences). It spells a number
as a length byte and then its two's-complement big-endian bytes, and a sequence as its numbers'
spellings in a row. Three stages are timed:

- **build_map:** every sequence is inserted under the offset byte 0.
- **drophead:** for offsets 1 to 10, the previous offset's sequences, with their first number dropped.
  Below each length byte `n` it calls `join_k_path_into(n)`, then `join_k_path_into(1)`.
- **query:** every offset's sequences that start 1, 2, 3, 5, 8, 13 (a `restrict`).

[OeisBench.scala](../src/test/scala/OeisBench.scala) writes the same thing in Zippy. A sequence is a
path of numbers (symbols, in decimal), and `S` is the set of them:

```text
drophead   D = Wrap(S, "0") \/ Wrap(TailsUnion(S), "1") \/ … \/ Wrap(TailsUnion¹⁰(S), "10")
query      Q = D <| {"0" 1 2 3 5 8 13, …, "10" 1 2 3 5 8 13}          (D an input)
```

build_map is the runners' input construction: they insert every path of `S` before the clock starts,
and report how long that took. Its cases go through FstRun like any captured test, checked against
`eval`'s values. That is 373,311 distinct sequences; D has 3,996,625 paths, from 373,311 at offset 0
down to 344,524 at offset 10, as in oeis.rs's `count_contents`; Q has 222.

Under the length-prefix code with integer spellings (`--lenprefix-spelling integer`), the numbers
are spelled exactly as oeis.rs spells them. The translated programs build and read the same tries;
only the offset is spelled `[1][i]` instead of `[i]`. The longest number is 119 bytes, so the code has
120 decoder states. The translated `TailsUnion` is oeis.rs's `drop_symbol_head_byte`: one target
`TailsUnion` per number length, below the length bytes. Times are in ms, the best of 5 (Zippy) or 3
(divan, oeis.rs's own setting). oeis.rs and the Rust lenprefix and cstring columns are from this node
(2026-11-02); the other columns are the previous build's, on the same node type (2026-10-30):

| stage | oeis.rs, jemalloc | oeis.rs, default | Rust, lenprefix | Rust, interned4 | Rust, cstring | C++, symbols | C++, lenprefix | C++, interned4 | C++, cstring |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| build_map (inputs) | 182 | 204 | 80 | 108 | 97 | 3,265 | 11,697 | 15,605 | 19,824 |
| drophead | 1,135 | 1,341 | 1,651 | 2,044 | 2,587 | 802 | 17,923 | 2,437 | 6,582 |
| query | 0.029 | 0.032 | 0.0076 | 0.0122 | 0.0083 | 0.110 | 0.108 | 0.190 | 0.139 |

The JVM executors run the symbols program (best of 1, after a warm-up): drophead takes 37,977 ms in
`eval`, 11,733 in `evalI` and 9,432 in `execZ`. The plan interpreted by `execT` takes 14,153 ms in
symbols and 25,280 in lenprefix. Standard deviations over the mean are 3–8% for drophead. For query
they are 100% or more: the first repetition is several times the rest.

Zipper reuse leaves drophead where it was — 1.65 s now against 1.60 s before, within the 8% standard
deviation — since it is a chain of whole-trie `TailsUnion`s, with no loop to move a zipper in; cstring's
goes from 3.18 to 2.59 s. In oeis.rs's own byte layout, Zippy's Rust drophead takes 1.65 s (mean 1.94 ± 0.15 s),
against oeis.rs's 1.135 s with jemalloc, the runtime's allocator: 1.45× the hand-written zipper code. The
translation is generic. Each dropped number is a chain of 119 `TailsUnion`s over the subtries below
the length bytes, unioned whole, where oeis.rs grafts a layer and collapses it in place under one
zipper head. Building the input takes 80 ms against oeis.rs's 182 ms, but the runners insert the
paths in canonical (sorted) order, as their data files list them, and oeis.rs in file order. The query
is a literal the program builds before the clock, so its 7.6 µs is the `restrict` alone; oeis.rs
builds its query map inside the timed closure.

The C++ back-end's fastest drophead is in symbols (0.80 s, faster than oeis.rs): a number is one label
there, and dropping it is one level of the automaton. In bytes it is slower than the trie. Each
level of the `TailsUnion` chain is materialized through the hash-consed store, and building an input
of 373,311 paths through the store takes 3–20 s.

## 7. From tables to the front end

The tables went in one step and the front end grew in several, each timed on the cornerstones in every
target (5 repetitions, best). The table sums the 301 workloads (stone, size, target) that every step
passes. Puzzle15's unrolled targets are left out, since the first steps could not compile Rust for
them, and so are `interned1` and `lenprefix`, which only some steps had. The columns group targets:
symbols; interned4 and bytes→bits(interned4); the four fibonacci codes; cstring,
bytes→symbols(cstring) and bytes→bits(cstring); the two unrolled ones. Times are in ms.

| step | Rust symbols | Rust interned4 | Rust fibonacci | Rust cstring | Rust unrolled | Rust all | C++ all |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tables (the first version) | 126 | 4,818 | 5,133 | 4,861 | 131 | 15,068 | 22,914 |
| the plan, no tables: trie tables of one-item heads, the stationary rule, delta Fixpoints, filtered sources, PathMap#172 | 132 | 2,187 | 25,360 | 50,975 | 2,458 | 81,113 | 58,166 |
| + static-argument hoisting, routines' additivity | 133 | 2,200 | 3,289 | 5,133 | 317 | 11,071 | 17,224 |
| + trie tables of heads spread over a chain of rests; literals built before the clock | 135 | 2,080 | 3,378 | 5,154 | 319 | 11,065 | 17,051 |
| + chains over filtered rests | 133 | 2,151 | 3,348 | 5,181 | 316 | 11,129 | 17,012 |
| + tables hoisted out of non-recursive routines | 131 | 2,077 | 3,253 | 5,182 | 316 | 10,959 | 17,164 |
| + costly terms over passed-on parameters hoisted out of non-recursive routines | 134 | 2,083 | 3,286 | 5,121 | 125 | 10,749 | 17,023 |

1. **The plan without tables** was level with the tables on the symbols-level targets and faster on
   interned4, but 5–10× slower on the decoding targets. A translated Iteration is a recursive routine
   per item of its head. Two things went wrong at that routine boundary. A Fixpoint whose step called
   a decoder was not recognized as additive, so its rounds were naive: puzzle3-full in cstring took
   3,106 ms against 22.7 tabled. And `optimize` cannot hoist out of a routine, so the decoders'
   leaves recomputed what depends only on the outer heads: puzzle15 layer 8 in cstring took 4,919 ms.
   The tables had been absorbing both.
2. **Static-argument hoisting and the routines' additivity** fix both, generically: one is
   loop-invariant code motion for recursion, the other an interprocedural analysis. That took puzzle3-full
   in cstring to 45 ms and puzzle15 to 718 ms, and all thirteen targets from 81 s to 11 s.
3. **Trie tables over chains of rests** brought n-queens n=8 in interned4 from 37 ms to 6.5 ms (12.6 ms
   tabled): there a symbol's head is four bytes, iterated by four nested loops.
4. **Chains over filtered rests** extend that to the unrolled decoders. Their first build left some
   tables inside non-recursive routines that are called once per decoded head, where the table was
   rebuilt per call. That made n-queens n=8 in cstring-unrolled 619 ms. **Hoisting tables out of
   non-recursive routines** puts each where its set is fixed: 81 ms.
5. **Hoisting costly terms over passed-on parameters out of non-recursive routines** does for a
   chain of decoders what static-argument hoisting does for a recursive one. The unrolled decoders and
   the length-prefix code's decoders count down through acyclic routines, passing the outer heads on
   unchanged, so the body's work on the outer heads was done at every leaf. Hoisted up the chain, it is
   done once per decoded loop. In all thirteen targets, including puzzle15's unrolled ones, Rust went
   from 18.6 s to 12.6 s:
   - fibonacci-unrolled from 4,105 to 1,250 ms (1,568 tabled);
   - cstring-unrolled from 1,976 to 373 ms (650 tabled);
   - lenprefix from 1,725 to 392 ms.

6. **Loops move zippers, values are written in place** (2026-11-02, §2), with the generic
   simplifications of `Plan.simplify` (constant folding, path fusion). Timed on the same 305
   cornerstone workloads, one build after the other on one node:

   | build | Rust symbols | Rust interned4 | Rust fibonacci | Rust cstring | Rust unrolled | Rust all |
   | --- | ---: | ---: | ---: | ---: | ---: | ---: |
   | before | 135 | 2,086 | 3,293 | 5,131 | 427 | 11,072 |
   | zippers moved, values written in place | 75 | 1,169 | 1,739 | 2,916 | 290 | 6,189 |

   The profiles say where it came from (`perf`, each program's share of its own time, summed over the
   102 programs): dropping nodes — the reference counts and frees of spaces built only to be joined —
   fell from 908% to 372%, `make_map` from 74% to 2%, `make_map` at a key inside a node from 155% to
   61%, and `cat_path` (240%) is inlined where it is left; `unwrap` (63%) is unchanged. The decoders' paths became depths into their zipper, their
   rests the zipper's focus, their symbol-complete branches computed under a test. What PathMap does
   now dominates: copying shared nodes on a write zipper's descent (`make_unique`) and merging list
   nodes (§8).

7. **The generic pass moves loop invariants, makes tests, and distributes** (2026-11-11, §2 step 5):
   `Plan.simplify`'s loop-invariant code motion and distributivity, `Plan.test` in both emitters.
   Every repeated test in the Rust is gone: 355 in 17 programs, an invariant-body loop and push_out's
   guard testing the same thing. So are 409 of the Rust's loops and 1,743 of the C++'s. Timed on the 26 cornerstone
   workloads in every target, one build after the other on one node (best of 5, in ms):

   | target | Rust before | Rust now | before / now | C++ before | C++ now | before / now |
   | --- | ---: | ---: | ---: | ---: | ---: | ---: |
   | symbols | 74.7 | 73.5 | 1.02× | 107.7 | 100.2 | 1.08× |
   | fibonacci | 434.1 | 434.4 | 1.00× | 893.5 | 892.6 | 1.00× |
   | fibonacci-unrolled | 688.0 | 699.8 | 0.98× | 897.6 | 815.5 | 1.1× |
   | cstring | 336.3 | 335.0 | 1.00× | 589.0 | 315.5 | 1.9× |
   | cstring-unrolled | 194.5 | 174.9 | 1.1× | 220.5 | 209.9 | 1.05× |
   | interned4 | 150.7 | 150.2 | 1.00× | 410.6 | 413.1 | 0.99× |
   | lenprefix | 226.1 | 180.3 | 1.3× | 375.8 | 296.7 | 1.3× |
   | bits→bytes(fibonacci) | 433.3 | 434.0 | 1.00× | 888.0 | 884.8 | 1.00× |
   | bits→symbols(fibonacci) | 432.6 | 433.8 | 1.00× | 887.1 | 889.7 | 1.00× |
   | bytes→symbols(bits→bytes(fibonacci)) | 433.1 | 433.9 | 1.00× | 890.7 | 888.5 | 1.00× |
   | bytes→bits(cstring) | 2,233 | 877.9 | 2.5× | 5,779 | 3,026 | 1.9× |
   | bytes→symbols(cstring) | 336.2 | 326.2 | 1.03× | 628.5 | 324.6 | 1.9× |
   | bytes→bits(interned4) | 1,014 | 1,016 | 1.00× | 5,075 | 4,814 | 1.05× |
   | **all** | 6,987 | 5,569 | 1.3× | 17,643 | 13,871 | 1.3× |

   | stone | Rust before | Rust now | before / now | C++ before | C++ now | before / now |
   | --- | ---: | ---: | ---: | ---: | ---: | ---: |
   | aunt | 123.5 | 123.2 | 1.00× | 296.1 | 332.1 | 0.89× |
   | datalog-sn | 25.8 | 26.1 | 0.99× | 40.9 | 41.2 | 0.99× |
   | gol | 35.2 | 23.6 | 1.5× | 95.1 | 53.5 | 1.8× |
   | puzzle15 | 5,760 | 4,502 | 1.3× | 15,734 | 12,193 | 1.3× |
   | temperature | 0.0361 | 0.0360 | 1.00× | 0.294 | 0.298 | 0.99× |
   | nqueens | 658.1 | 547.8 | 1.2× | 874.1 | 741.8 | 1.2× |
   | puzzle3-full | 345.7 | 307.5 | 1.1× | 523.9 | 429.4 | 1.2× |
   | scc | 38.5 | 38.6 | 1.00× | 78.4 | 80.5 | 0.97× |
   | **all** | 6,987 | 5,569 | 1.3× | 17,643 | 13,871 | 1.3× |

   In total Rust is 1.25× faster (6,987 to 5,569 ms) and C++ 1.27× (17,643 to 13,871 ms); per workload,
   the geometric means are 1.10× and 1.09×. bytes→bits(cstring) gains most, 2.5× in Rust: its
   terminator branch is one test now. gol gains 1.5× and 1.8× from distributivity. Two things
   are slower:
   - aunt in C++ (0.89×) is partly noise: its symbols and interned4 code are byte-identical in both
     builds, and one binary times the same with either runtime library. Its fibonacci is 12% slower
     for real. `test · y` is now a branch, and the emitter builds `y = Wrap(x ∩ … \ …, p)` there as
     one fused view (`Mat<Wrap<Int<Sub>>>`). Before, the intersection was stored first and wrapped
     after, which is cheaper (§8);
   - Rust's fibonacci-unrolled is 2% slower, from the eager hoisted values of §8.

   New captures from this tree (the suite took 43:42) were replayed on all three back-ends: Rust with
   `--check`, C++, and the plan under `execT`. No evaluation gave a wrong value:

   | run | cases | Rust | C++ | plan (`execT`) |
   | --- | ---: | ---: | ---: | ---: |
   | tests (`eval`), thirteen targets | 226,713 | 2,881,479 of 2,881,479 pass | 2,881,486 of 2,881,486 pass | 2,881,485 of 2,881,486 pass |
   | tests first seen by `evalI` or `execZ`, four targets | 334,006 | 1,336,016 of 1,336,016 pass | 1,336,024 of 1,336,024 pass | 1,336,024 of 1,336,024 pass |
   | benchmarks, thirteen targets | 533 | 6,914 of 6,914 pass | 6,921 of 6,921 pass | 6,921 of 6,921 pass |

   The plan's other case ran past `execT`'s time budget. Rust refuses the symbols cases with more than
   256 symbols (7, 8 and 7), and `lenprefix` refuses 65,783 tests and 8 benchmarks, as before.

   The first C++ replay of this build found a bug in it. The C++ emitter outlines loops nested deep
   into functions of their own, which are passed the outer values the loop reads. A `test · y` inside
   such a function, whose test loop is outside it, reads the test's source too, and the source was
   not passed. That failed 522 of the first 100,000 cases in bytes→bits(interned4) at translation.
   Every source a passed test reads is passed now, as the Rust emitter already did.

   The C++ emitter needed three changes for the new shape before it gained:
   - a test over a filtered source scans the source's own arcs (`zf::has_depth_in`), instead of
     materializing `x <| Y` to test it;
   - `test · y` computes `y` in the branch where the test holds;
   - a value that the hoisting took out of loops, and that only a test inside them reads, is computed
     on first use and kept (`zf::kUnset`; since step 9 that is the plan's, `Plan.lazyNodes`, for both
     emitters).

   Before these, the hottest cstring decoder materialized a restriction at every byte. It also called
   a routine and built a wrapped union that the loop it came out of had only built when the loop ran.
   The first C++ build took 1.18× as long as before; Rust, whose emitter already placed what
   a test reads under it, was 1.26× faster from the start. The Rust emitter still computes such a
   hoisted outer value eagerly, which costs a few percent on some unrolled-decoder workloads (§8).

8. **The consumer moved into its producer** (2026-11-16, §2 step 5): `Lower.consumeTails` and
   `consumeUnwrap` in `Plan.simplify` and as the supercompiler's laws `tailsu-consume` and
   `unwrap-consume` (certificates `law_consume_iter`, `law_consume_wrap`, with the mined
   `law_tailsu_push` and `law_unwrap_push`), the identity iteration corrected (`law_iter_ident`), and
   the pass before a translation. src/test/scala/MissingLawsCheck.scala checks each law against
   `eval` on random spaces, ε included, and shows the example:

   ```text
   TailsUnion(A.iter(x, aTail, B.iter(y, bTail, x·y·bTail)))
     = Range(A, -1, 0).iter(_, _, {ε}) · (B \ {ε})        (Plan.simplify)
     = A.iter(x, aTail, B \ {ε})                          (SC.reduce)
   ```

   For `n` one-item heads in each of A and B, the evidence holds `n²` paths. At n = 400, `eval` takes
   492 ms on the original and 3 ms on the simplified term. Compiled, the example is one test of A and
   `B \ {ε}`. Timed at n = 1000 in every target (best of 5), with the pass before translation off
   and on:

   | target | Rust, off | Rust, on | C++, off | C++, on |
   | --- | ---: | ---: | ---: | ---: |
   | fibonacci | 360 ms | 18 µs | 1,900 ms | 2 µs |
   | fibonacci-unrolled | 430 ms | 19 µs | 1,888 ms | 2 µs |
   | cstring | 359 ms | 17 µs | 752 ms | 1 µs |
   | cstring-unrolled | 185 ms | 17 µs | 727 ms | 1 µs |
   | bytes→bits(cstring) | 926 ms | 17 µs | 12,600 ms | 4 µs |
   | lenprefix | 137 ms | 0.25 µs | 1,140 ms | 0.29 µs |

   With the pass off, a translated target's decoders build the `n²` evidence and drop its first symbol
   byte by byte. The symbols target simplifies either way (about 5 µs).

   The cornerstones do not change. With the pass off, their code is byte-identical to step 7's in both
   back-ends: no consumer law fires on them. Run on every program, the pass was neutral in total (Rust
   5,558 → 5,588 ms; C++ 13,797 → 13,914 ms, 1.05× per workload) and made puzzle15 layer 8 in C++
   fibonacci-unrolled 1.2× slower (609 → 730 ms), so this step ran it only where a consumer law
   applied. Step 9 found the cause, guards that ask for an order, and removed that gate.

   The full suite has the baseline's failures and one more, a stale `proofs/pipeline/COVERAGE.tsv`,
   regenerated: the census rows of the two new laws, proved and not exercised by the pipeline's
   corpus. New captures, replayed on all three back-ends; no evaluation gave a wrong value:

   | run | cases | Rust | C++ | plan (`execT`) |
   | --- | ---: | ---: | ---: | ---: |
   | tests (`eval`), thirteen targets | 226,825 | 2,883,238 of 2,883,238 pass | 2,883,246 of 2,883,246 pass | 2,883,245 of 2,883,246 pass |
   | tests first seen by `evalI` or `execZ`, four targets | 334,012 | 1,336,040 of 1,336,040 pass | 1,336,048 of 1,336,048 pass | 1,336,048 of 1,336,048 pass |
   | benchmarks, thirteen targets | 533 | 6,914 of 6,914 pass | 6,921 of 6,921 pass | 6,921 of 6,921 pass |

   The plan's other case ran past `execT`'s time budget. Rust refuses the symbols cases with more than
   256 symbols (8, 8 and 7), and `lenprefix` refuses 65,479 tests and 8 benchmarks. The new
   certificates are proved: `law_consume_iter` by z3 and vampire, `law_consume_wrap` and
   `law_iter_ident` by vampire.

9. **Guards that ask no order, and hoisted values where they are needed** (2026-11-16, §2 step 5):
   the pass before a translation without a gate, push_out's `sinkInto`, `Plan.lazyNodes` in both
   emitters, and C++'s stored wrap operand.
   - **The gate's cause was an order.** The pass guarded a hoisted value with `Lower.headedGuard`'s
     `Range(src, -1, 0)`, the source's last path in the canonical order, which exists iff the source
     has a path. A translation encodes the source, and the range becomes an ordered slice of it that
     C++ materialized (`st.range`) on every pass; `lenprefix`, whose code keeps no order, refused it.
     A guard is now `src.iter(_, _, {ε})`, which only asks whether the source has a group, and a
     translation turns a loop whose body reads neither binder into one loop over the target's first
     items (`WordTranslate.iteration`: a codeword is never empty). The pass runs on every program in
     every target.
   - **Hoist, share, then sink** (§8): sharing needs hoisting's fixpoint, and what only loops that run
     at most once read goes back into them afterwards.
   - **Lazy nodes** (`Plan.lazyNodes`): a value that stays hoisted, and that the loops read only behind
     a selective guard, is computed the first time it is needed: C++ into a `zf::kUnset` memo, Rust
     into a `std::cell::OnceCell`, each set by one lambda or closure declared beside it. C++ had such a
     memo of its own for a value that only a test reads; it is the plan's now. Rust's closure reads no
     cursor (a loop between may have moved it): a path that is a slice of a cursor's path is copied
     out before it, and a value that needs a loop's rest stays eager. Writing the computation at each
     place that may first read it instead grew the code by 8%. Deferring a value behind a guard that
     nearly always holds (a rest has a group) cost puzzle15 in interned4 7% with no work saved, so
     only a guard on a filtered source (`x <| Y`) or a loop that runs at most once defers.
   - **A wrap's composite operand is stored first** in C++ (§8): aunt in fibonacci, 20.4 → 15.9 ms.

   puzzle15 at layer 8 in C++, each program alone in its runner (best of 9, ms):

   | build | fibonacci-unrolled | interned4 | symbols |
   | --- | ---: | ---: | ---: |
   | step 8 (the pass gated off for it) | 607 | 364 | 86.5 |
   | the pass on, order-free guards, sinking | 625 | 364 | 87.1 |
   | and lazy nodes behind any guard | 589 | 389 | 87.0 |
   | and lazy nodes behind selective guards only | 589 | 369 | 87.1 |

   With the pass off, sinking without C++'s memo took fibonacci-unrolled 614 ms and the memo without
   sinking 602: the two are complementary, sinking for a value one branch reads, laziness for one
   several share.

   The cornerstones, best of 5 on an idle node, step 8's code ("before") and this step's, one after
   the other on the same cases (ms):

   | target | Rust before | Rust now | before / now | C++ before | C++ now | before / now |
   | --- | ---: | ---: | ---: | ---: | ---: | ---: |
   | symbols | 73.6 | 73.8 | 1.00× | 101.1 | 104.9 | 0.96× |
   | fibonacci | 435.0 | 382.5 | 1.1× | 883.3 | 694.5 | 1.3× |
   | fibonacci-unrolled | 699.2 | 446.9 | 1.6× | 817.6 | 716.8 | 1.1× |
   | cstring | 334.6 | 255.7 | 1.3× | 317.8 | 214.0 | 1.5× |
   | cstring-unrolled | 173.8 | 172.3 | 1.01× | 211.1 | 195.9 | 1.08× |
   | interned4 | 151.0 | 149.2 | 1.01× | 411.1 | 415.6 | 0.99× |
   | lenprefix | 178.5 | 179.9 | 0.99× | 297.7 | 265.2 | 1.1× |
   | bits→bytes(fibonacci) | 433.1 | 382.7 | 1.1× | 880.4 | 678.1 | 1.3× |
   | bits→symbols(fibonacci) | 434.0 | 382.2 | 1.1× | 882.2 | 681.4 | 1.3× |
   | bytes→symbols(bits→bytes(fibonacci)) | 433.3 | 382.3 | 1.1× | 884.5 | 679.7 | 1.3× |
   | bytes→bits(cstring) | 877.9 | 778.0 | 1.1× | 3,002 | 2,269 | 1.3× |
   | bytes→symbols(cstring) | 327.6 | 257.2 | 1.3× | 326.1 | 229.9 | 1.4× |
   | bytes→bits(interned4) | 1,011 | 998.0 | 1.01× | 4,814 | 4,653 | 1.03× |
   | **all** | 5,562 | 4,841 | 1.1× | 13,828 | 11,799 | 1.2× |

   | stone | Rust before | Rust now | before / now | C++ before | C++ now | before / now |
   | --- | ---: | ---: | ---: | ---: | ---: | ---: |
   | aunt | 123.2 | 122.8 | 1.00× | 333.7 | 243.1 | 1.4× |
   | datalog-sn | 25.9 | 26.0 | 1.00× | 41.3 | 35.4 | 1.2× |
   | gol | 23.6 | 21.4 | 1.1× | 53.9 | 34.6 | 1.6× |
   | puzzle15 | 4,497 | 3,926 | 1.1× | 12,150 | 10,709 | 1.1× |
   | temperature | 0.0361 | 0.0363 | 0.99× | 0.295 | 0.288 | 1.02× |
   | nqueens | 549.1 | 425.6 | 1.3× | 739.7 | 343.2 | 2.2× |
   | puzzle3-full | 305.4 | 281.0 | 1.09× | 429.1 | 357.6 | 1.2× |
   | scc | 38.6 | 38.1 | 1.01× | 80.4 | 75.1 | 1.07× |
   | **all** | 5,562 | 4,841 | 1.1× | 13,828 | 11,799 | 1.2× |

   In total Rust is 1.15× faster (5,562 to 4,841 ms) and C++ 1.17× (13,828 to 11,799 ms); per workload,
   the geometric means are 1.05× and 1.28×. All 329 Rust and 330 C++ evaluations pass.
   - Rust's fibonacci-unrolled is 1.56× faster (699 to 447 ms), C++'s aunt in fibonacci 1.29× (20.4
     to 15.9 ms). n-queens gains most in C++ (2.2×) and the decoder-heavy targets most in both
     (cstring 1.3× and 1.5×, fibonacci 1.1× and 1.3×): the pass's tests and moved invariants reach
     their translations now, and what a decoder's branches share is computed when one needs it.
   - puzzle15 in C++ is 1.13× faster in all; fibonacci-unrolled is level in this run (641 to 636 ms)
     and 3% faster alone (607 to 589 ms at layer 8).
   - Slower: puzzle3-full at 2x3 in C++ `lenprefix` (7.8 to 8.5 ms alone) and `cstring-unrolled` (7.4
     to 7.7 ms alone). The pass now runs on them, and their simplified programs build 10% and 8.5%
     more states, as puzzle15's fibonacci-unrolled builds 2.7% more (repaid there by the lazy values).
     The other rows that read slower in the run above (C++ symbols and interned4 in puzzle15, datalog-sn
     in bytes→bits(cstring)) time the same as before alone.

   FstRun packs a target's programs into runner processes by code size, so a workload's time depends
   on what shares its process: interned4 at puzzle15 layer 8 took 349 ms beside fibonacci-unrolled
   and 364 ms alone, in either build. The rows above that differ by a few percent were timed alone.

   The captures of step 8 (the test programs are unchanged) were replayed on all three back-ends: Rust
   with `--check`, C++, and the plan under `execT`. Every evaluation passes:

   | run | cases | Rust | C++ | plan (`execT`) |
   | --- | ---: | ---: | ---: | ---: |
   | tests (`eval`), thirteen targets | 226,825 | 2,892,357 of 2,892,357 pass | 2,892,365 of 2,892,365 pass | 2,892,365 of 2,892,365 pass |
   | tests first seen by `evalI` or `execZ`, four targets | 334,012 | 1,336,040 of 1,336,040 pass | 1,336,048 of 1,336,048 pass | 1,336,048 of 1,336,048 pass |
   | benchmarks, thirteen targets | 533 | 6,914 of 6,914 pass | 6,921 of 6,921 pass | 6,921 of 6,921 pass |

   Rust refuses the symbols cases with more than 256 symbols (8, 8 and 7). `lenprefix` refuses 56,360
   tests and 8 benchmarks, 9,119 tests fewer than step 8: a guard no longer asks for an order, so only
   a program's own `Range` and `Fold` do.

   The first replay of this build found a bug the gate had hidden. `simplify` turns
   `g(m) = TailsUnion({ε}) ∪ g(TailsUnion(m))` into `g(m) = g(TailsUnion(m))`, a self-call alone, which
   the stationary rule did not mark (§2 step 3). Compiled, it recursed to the runner's depth limit once
   `m` was ∅: 126 SpatialRecursionCheck cases, in each of the twelve translated targets, on both
   back-ends. A self-call alone is `∅ ∪ r(args)` now, marked like the others (a test in both back-ends'
   suites); the cornerstones' code is the same either way.

Along the way, the replays found two bugs in the front end, both fixed and now covered by tests. A
delta Fixpoint must run its first round on the whole initial value, since an additive step can add to
∅: `Empty.fix(r, r \/ s)` is `s`, and the first delta schedule returned ∅ (two DeltaIRCheck cases, in
every target). And a stationary self-call with no arguments needs no test: it is ∅.

**What did not help.** A larger inlining bound (512 or 4,096 nodes instead of 64) left the totals
within 1% and made some unrolled batches too large to compile in time.

## 8. Limits

- **Alphabets beyond a byte.** Symbols programs with more than 256 symbols are refused, as is aunt at
  1,000 people in the symbols targets. Interning them as several bytes is the `interned4` target.
- **Little fusion of operations.** A loop's value and what it is made of are written in place (§2), but
  an operation between two values (`∩`, `\`, `<|`, `TailsUnion`) still materializes its trie. The C++
  back-end's lazy views walk a chain of operations once, with no intermediate value, and stay faster on
  the cstring decoders of n-queens and datalog-sn and on microsecond pipelines (§6.3). Lazy zippers over
  PathMap (`OverlayZipper`, `SubtractZipper`, `ProductZipper`) could fuse a chain, if they could be
  materialized in one walk.
- **Tables over decoded heads.** Tabling as a trie needs the head's loops to be loops. Where a
  translation decodes a head with routines, n-queens' `aoe(q, k, n)` is computed per placement again:
  in `cstring`, and in `fibonacci-unrolled`, whose decoder routines are called from several places.
  n-queens n=8 in `cstring` takes 33.6 ms (76.0 before zipper reuse), still slower than C++'s 27 ms. A
  larger inlining bound does not help: at 512 or 4,096 nodes the totals do not move, and some batches
  no longer compile in time.
- **Co-moving zippers.** `Unwrap(x, p)` with `p` a loop's head path is read from a zipper standing at
  `x`, descended by `p` and ascended again on every pass. A zipper on `x` that descends with the loop,
  one byte per level, would make it one step.
- **Eager invariants.** An invariant hoisted by tabling as a trie or by static-argument hoisting is
  computed even when the loop or recursion it came from would not have run. Zippy is pure, so this
  changes only the work, and the work is that of one iteration. Since step 9, what `optimize` hoists
  and the loops read only behind a selective guard is computed on first use (`Plan.lazyNodes`); what a
  loop reads on every group, or behind a guard that nearly always holds, is still computed before it,
  even if the loop turns out empty. The Rust emitter keeps one eager when it reads a value only a cursor holds (a
  loop's rest), since a loop between may have moved it.
- **Hoisting where it saves work** (resolved 2026-11-16, §7 step 9). push_out hoisted a value as far
  as its inputs allowed. That took it out of loops that run at most once (a decoder's `x <| {a}`),
  saving nothing, so a decoder computed the value of a branch it then did not take, on every call.
  Not hoisting out of such loops at all keeps the copies of a subterm apart, so sharing cannot merge
  them: n-queens' cstring-unrolled decoder then built the same tables in each branch and took 2.3×
  as long. So `optimize` now hoists and shares to its fixpoint as before, then sinks: each node moves
  down toward its readers' common scope, through run-at-most-once loops only (push_out's
  `sinkInto`). A value one branch reads goes into that branch; a table several branches read stays
  above them. What stays hoisted, read only on some paths, is computed on first use
  (`Plan.lazyNodes`). Both are the plan's
  decisions for both back-ends: C++'s memo, which it kept for a value only a test inside reads, is
  now the plan's lazy node, and Rust has one too.
- **C++ wraps a stored operand** (resolved 2026-11-16). A view read once was materialized where it
  was read, so `Wrap(x ∩ y \ z, p)` was materialized as one `Mat<Wrap<Int<Sub>>>`, whose memo is
  keyed by the whole view at every state. A `Wrap` now stores a composite operand first and wraps
  the stored state (aunt in fibonacci was 12% slower without it, and is 1.29× faster with it than
  step 8).
- **Placement under a test is still the Rust emitter's.** Tests are now made in the generic pass
  (`Plan.simplify`'s loop-invariant code motion) and recognized there (`Plan.test`), for both compiled
  back-ends. Two things are still done per emitter:
  - computing what only a test reads under that test. Rust places every such node under its test, and
    C++ only the value the test guards (in its branch). As a scope kind of the graph, both and `execT`
    would get it alike;
  - a filter that admits one byte. As a test with `head = b` and `rest = Unwrap(x, b)`, it would be a
    direct arc lookup in C++, where it scans every arc today.

  A test over `x <| {p}` could be a descent: whether `x` has `p` is `x` descended by `p`, with no
  restriction computed.
- **PathMap's `set_val_at` below the root loses paths.** A differential fuzz of the write-zipper
  sequences the emitter uses, against a `BTreeSet`, finds that `WriteZipper::set_val_at(path)`, with a
  non-empty path at a focus below the root, can drop paths written before it and miscount `val_count`.
  The joins, `join_into`, `descend_to`/`ascend` and `set_val` are clean (no failure in 400,000
  sequences). Two minimal cases, on #163 with #172:
  - `descend_to([1,2])`, then `set_val_at` of `[3,2]`, `[3,0,3]`, `[3,2]` and `[2]` leaves
    `{[1,2,2], [1,2,3,2]}`: `[1,2,3,0,3]` is lost;
  - `set_val_at([3,1,2])`, `descend_to([3])`, `set_val_at([1,0])`, `set_val_at([1,2])` holds the two
    paths but reports `val_count` 3.

  The emitter writes a singleton as `descend_to`, `set_val`, `ascend` instead.
- **PathMap's write zipper copies on descent.** `descend_to` makes every node on its way unique, copying
  the shared ones, before anything is written. A value joined in whole is shared with its source, so a
  later write below it copies its nodes. The emitter orders a union's writes to avoid it (§2). Copying
  on first write instead would make the order irrelevant. It is now PathMap's largest cost in the
  profiles (`make_unique`), ahead of list-node merges.
- **Grounded functions** have no Rust counterpart; scc's `sample` is replaced by the least node
  ([rust/cornerstones/](../rust/cornerstones/README.md)).
