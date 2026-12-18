# Zippy over bits and bytes

Zippy (`Space`, [MORKL.scala](../src/main/scala/MORKL.scala)) works on tries over **symbols**: a path
item is an arbitrary string, implicitly interned to an int, and a trie node can branch any number of
ways. Flattening each symbol with a prefix code turns that trie into a plain binary or radix-256 trie,
and the operations follow. This note covers the two languages that falls out of, **Zippy_bits** and
**Zippy_bytes**, and the seven translations between them and Zippy_symbols.

| file | contents |
|---|---|
| [WordLanguages.scala](../src/main/scala/WordLanguages.scala) | `WSpace[W]`/`WPath[W]` (the AST, one constructor per `Space` constructor), the `Alphabet` instances `Bits`, `Bytes` and `Symbols`, and `WEval`, the reference evaluator |
| [WordCodes.scala](../src/main/scala/WordCodes.scala) | `Code`, `Peel` (the decoder automaton), `SymbolTable`, and the seven codes |
| [WordTranslate.scala](../src/main/scala/WordTranslate.scala) | `Translate`: one translator for every pair of languages, driven by a code |
| [WordLanguagesCheck.scala](../src/test/scala/WordLanguagesCheck.scala) | the commuting squares, the code laws, `WEval` against `eval` |
| [WordsOracle.scala](../src/main/scala/WordsOracle.scala) | an opt-in hook in `eval` that checks every top-level evaluation of any run through all the translations (§5) |

## 1. The languages

Zippy_bits and Zippy_bytes have **exactly** the constructors of `Space`: they are one generic AST,
`WSpace[W]`, whose only parameter is the word type. Nothing is added and nothing is removed. Every
constructor means what it means in `Space`, with "path item" read as "bit" or "byte".

| | Zippy_symbols | Zippy_bits | Zippy_bytes |
|---|---|---|---|
| word `W` | `PathValue` (a list of strings) | `Bits`: one `BigInt`, binary `1 b1 … bn` | `Bytes`: a byte array |
| reference backend | `Set[PathValue]` | `Set[Bits]`, i.e. a set of big ints | `Set[Bytes]`, i.e. a set of byte arrays |
| C++ back-end ([FST.md](FST.md)) | an OpenFst automaton, symbol ranks as labels | the same, labels 1 and 2 | the same, labels 1…256 |
| what `Iteration` binds `symbol` to | one symbol | one bit | one byte |
| `Head(x)` | at most `\|x\|` paths | one of `{}`, `{0}`, `{1}`, `{0,1}` | at most 256 paths, i.e. a 256-bit mask |
| canonical order (`Range`, `Fold`) | `String` order per item, prefix first | `0 < 1`, prefix first | unsigned bytes, prefix first |

The leading 1 of a `Bits` value is a sentinel that keeps leading zeros apart: `ε` is 1, `0` is 2, `1`
is 3 and `00` is 4. This is the heap numbering of the infinite binary trie. Numeric order on these
codes is shortlex, not the canonical order, so `Bits.alphabet.compare` aligns the two codes at the
shorter length before comparing.

`WEval` is the one reference evaluator for all three alphabets. It is `eval` transcribed case for case,
including the self-call short-cut in `Call` that makes the `fixpoint` routine idiom terminate. On
`WSpace[PathValue]` it agrees with `eval` (tested on random programs and on the 1000-program corpus),
and `Symbols.fromSpace`/`toSpace` are inverse on grounded-free terms.

## 2. Codes

A translation is determined by a **code**: one codeword in the target alphabet for each source item,
extended to words by concatenation. Every code here is:

1. **Prefix-free.** `encode` is then an injective monoid homomorphism. For words in its image,
   `encode(w)` starts with `encode(p)` exactly when `w` starts with `p`: a common prefix of two
   concatenations of codewords is a run of whole codewords, because the first codewords of both are
   prefixes of one word and so must be equal. No lengths or boundaries need to be stored anywhere.
2. **Order-preserving.** The first differing codewords of two encoded words are not prefixes of each
   other, so the first differing bit or byte falls inside both. If codewords are ordered like their
   items, encoded words are therefore ordered like the source words. This is why the interned codes
   use a **sorted, frozen** `SymbolTable` rather than the process-wide first-seen `Interner`. The one
   code without this property is the length-prefix code (a one-byte symbol spells below a two-byte
   one, whatever their text), so `Range` and `Fold` have no translation under it.
3. **Decodable by a small automaton** (`Peel`). This is either a fixed `Width(n)`, or an `Automaton`
   whose states, edges and `Accept`s spell one codeword. `depthBound` is the longest codeword when
   the code is finite.

| translation | code | codeword of an item | `Peel` |
|---|---|---|---|
| symbols → bits | `FibonacciCode(table)` | the Fibonacci codeword of its interned id (ends in the first `11`) | 2 states, bound `maxBits` |
| symbols → bytes | `CStringCode` | its text in CESU-8, then `00` | 1 state, unbounded (or bounded by a table) |
| symbols → bytes | `InternedBytesCode(table)` | its rank as 4 big-endian bytes | `Width(4)` |
| symbols → bytes | `LengthPrefixCode(maxBytes, spelling)` | a byte holding its spelling's length, then the spelling: its text in CESU-8, or (`Spelling.Integer`) the integer's two's-complement big-endian bytes | `LengthPrefixed(maxBytes)`: `maxBytes + 1` states, counting down |
| bits → bytes | `BitsAsBytes` | `0 → 00`, `1 → 01` | `Width(1)` |
| bytes → bits | `BytesAsBits` | its 8 bits, most significant first | `Width(8)` |
| bits → symbols | `BitsAsSymbols` | `0 → "0"`, `1 → "1"` (the only symbols in the program) | `Width(1)` |
| bytes → symbols | `BytesAsSymbols` | `b → "00"…"ff"` (the only symbols in the program) | `Width(1)` |

Three choices need explaining:

- **Fibonacci assignment.** The table's `N` symbols get the first `N` Fibonacci codewords, assigned
  in *lexicographic* order of the codewords, so the code is order-preserving. A symbol's interned id
  (`FibonacciCode.id`) is the Fibonacci index of its codeword. `maxBits`, the longest of those
  codewords, is a real bound: no decoder can be more than `maxBits` bits into a symbol.
- **CESU-8.** Each UTF-16 unit is encoded as its own 1–3 byte UTF-8 sequence. This is the UTF-8
  variant whose unsigned byte order is `String.compareTo` order. Plain UTF-8 puts U+1D11E after
  U+FFFD, while UTF-16 (and therefore `PathValue` order) puts it before; the test suite pins this
  example. The `00` terminator sorts below every other byte, so a symbol sorts before its
  extensions, as required. A symbol containing U+0000 has no codeword.
- **Length prefixes.** A length byte bounds a spelling to 255 bytes, and `maxBytes` (1–255) bounds it
  further. It is the size of the code: the decoder has a state per number of bytes still to read, so
  each translated `Iteration` is `maxBytes + 1` small routines. `LengthPrefixCode.bounded(table, cap)`
  takes the least bound the table's symbols need, at most `cap`. A longer symbol has no codeword
  (`NoCodeword`). The integer spelling is how PathMap's OEIS benchmark spells numbers
  (`BigInt::to_signed_bytes_be`), and only canonical decimal integers have one.
- **Frozen tables.** `SymbolTable.collect(program, inputs…)` gathers every symbol in the program's
  constants and its inputs. A symbol produced at run time by a grounded function that is not in the
  table has no interned codeword, and encoding it fails with a message naming the symbol. The
  table-free `CStringCode` has no such limit.

## 3. Translations

`Translate(code).program(p)` produces a program in the target language such that, for every input
environment `e` in the code's domain,

```text
WEval.run(t.program(p), t.env(e)) == WEval.run(p, e).map(code.encode)
```

It uses only the target language's own constructors and routines.

### Structural constructors

Constructors that only build, compare or prefix-test whole words commute with a prefix-free,
order-preserving homomorphism and are translated node for node:

| constructor | why it commutes |
|---|---|
| `∪ ∩ \`, `Literal`, `Mention`, `Fixpoint` | `encode` is injective, so set operations and the stationarity test are preserved |
| `·`, `Wrap`, `Singleton`, `Concat`, `Constant` | `encode` is a homomorphism |
| `<|`, `\|`, `Unwrap` | prefixes are reflected (property 1); `Unwrap` drops `encode(p)`, which is a run of whole codewords |
| `Range` | order is preserved (property 2), so the slice picks the images of the same paths; under the length-prefix code it is refused (`Translate.Unordered`) |
| `Call`, routines | arguments are translated; generated names never collide (see below) |
| grounded functions | conjugated with the code: `f ↦ encode ∘ f ∘ decode` |

### First-item constructors

`Iteration`, `TailsUnion`, `TailsIntersection` and `Fold` look at one source item, which is a whole
codeword of target items. How they translate depends on the code's `Peel`:

- **`Width(1)`** (the letter-to-letter injections): they translate to themselves. A translated program
  has the same shape node for node, and this is tested.
- **`Width(n)`** (bytes → bits with n = 8, interned bytes with n = 4): one source `Iteration` becomes n
  nested one-item `Iteration`s, and the source `symbol` is replaced by the concatenation of the n
  bound items. `TailsUnion` becomes n `TailsUnion`s. Each byte operation is an 8-deep bit operation,
  with no routines.
- **`LengthPrefixed`** (the length-prefix code): `Iteration` and `TailsIntersection` as for an
  `Automaton` whose state is the number of bytes still to read. The states only count down, so no
  decoder routine recurses. `TailsUnion` drops a length byte `n` and the `n` bytes after it,
  `⋃ₙ TUⁿ(x / [n])`. It is one routine, a chain from the longest length down,
  `TU(… TU(TU(x / [m]) ∪ x / [m−1]) …) ∪ x / [0]`, with one target `TailsUnion` per length (it
  distributes over `∪`). That is PathMap's `join_k_path_into(n)` below each length byte.
- **`Automaton`** (Fibonacci, NUL-terminated): a family of decoder routines, one per automaton state.
  Each routine dispatches on the next target item with an ordinary one-item `Iteration` over
  `s <| {item}` and calls the next state's routine, accumulating the codeword in a path parameter,
  until the codeword is accepted. The source body then runs as a routine of its own, with the
  accumulated codeword bound to `symbol` and the remaining subtrie bound to `rest`. Free variables are
  passed as parameters (closure conversion), because routines are closed.

Under the Fibonacci code, `Head(x)` becomes (binders abbreviated):

```text
§iter0.q0(P"§acc0"; S"§s0") = (S"§s0" <| "0").iter(_, r, §iter0.q0(§acc0 x "0"; r))
                           \/ (S"§s0" <| "1").iter(_, r, §iter0.q1(§acc0 x "1"; r))
§iter0.q1(P"§acc0"; S"§s0") = (S"§s0" <| "0").iter(_, r, §iter0.q0(§acc0 x "0"; r))
                           \/ (S"§s0" <| "1").iter(_, r, §iter0.body(§acc0 x "1"; r))
§iter0.body(P"h"; S"§r0")   = Singleton(P"h")
main = §iter0.q0("ε"; S"x")
```

**Why this is `Iteration`.** A source group is a distinct first symbol `h` with tail set
`{t | h·t ∈ x}`. In the image of `encode`, every path below the root of the code trie continues to a
complete codeword, so the decoder's leaves are exactly the distinct first codewords. The `rest` bound
at a leaf is exactly `encode` of that group's tails. Each leaf is reached once, and only when its
subtrie is nonempty: the dispatch is an `Iteration`, which runs its body once per present group and
never on an empty space. That is the base case that makes the recursion terminate. ε has no head and
is skipped by every dispatch, as `Iteration` skips it.

**The depth bound and unrolling.** Each decoder call consumes one item, and a codeword is accepted
within the longest codeword, so the recursion depth inside one symbol is at most `maxBits` (Fibonacci)
or the longest symbol plus one (`CStringCode.bounded`). With `unroll = true` the family is one routine
per (state, depth) that can still reach an accept within that bound, so the decoders contain no
recursion at all. A state at depth `d` that needs `k` more items is generated only if
`d + k ≤ maxBits`; for example state 0 at depth `maxBits − 1` is never generated. The accumulator's
length annotation in the unrolled routine at depth `d` is exact: `PathRef.known(d)`.

**`TailsUnion`** is `Iteration(x, _, r, r)`, with one shared, closed decoder family.

**`TailsIntersection`** has to intersect across the groups at every level, but a group whose own
intersection is empty must not disappear from the level above, or the outer intersection would skip
it. So each group is tagged as `item·t0 ∪ item·t1·(its intersection)`. One target
`TailsIntersection` followed by `Unwrap(t1)` then yields `⋂ (its intersection)` over every present
group, empty ones included. Here `t0` and `t1` are `Alphabet.tag(0)` and `tag(1)`. The same scheme
nests n deep for `Width(n)`. Applying bitwise `TailsIntersection` n times is wrong: `{00r, 11r}` has
`r` in common but `TI(TI(·)) = ∅`. The mutation run below plants exactly this bug and confirms the
suite catches it.

**`Fold`** threads an accumulator through the groups *in order*, which no union of decoder branches can
do. It is rewritten in the source language first, as a routine that takes the least remaining head,
runs the body on that group, and recurses on the rest with the updated accumulator:

```text
§fold(acc, fr…; S, fm…) = (S <| Range(Head(S), 1, 2)).iter(h, rest,
                            body \/ §fold(update, fr…; S \| {h}, fm…))
```

That routine is then translated like any other. `Range(Head(S), 1, 2)` is the least head in canonical
order, and the code preserves that order, so the fold visits groups in the same order as the source.
Each step removes one group, so the routine terminates. Its cost is quadratic in the number of groups.
Width-1 codes keep `Fold` as `Fold`.

### Names, memoization and composition

Generated names start with `§` (`§iter3.q1.d4`, `§fold0`, `§tails∩0.q0`, `§b7`, `§r12`). A name's
*stem* (the part before the first `.`) never repeats any stem already in use, so a family's derived
names cannot collide, even when the source program is itself the output of an earlier translation.
Translations therefore compose: the test suite checks symbols → bits → bytes → symbols, among others.
The first-item nodes are memoized, so equal source terms translate to *equal* target terms.
`eval`'s self-call short-cut compares argument terms, so fresh binder names must not make two copies
of one argument differ.

## 4. What is checked

`sbt 'testOnly morkl.WordLanguagesCheck'`. The suite itself takes about 6 s.

- **Word algebras.** `Bits` and `Bytes` against a list model of the free monoid: concat, head, tail,
  startsWith, drop, order (unsigned for bytes) and parse/show round trips.
- **Code laws.** For every code: decode∘encode = id, homomorphism, order preservation (hence
  injectivity), prefix reflection, and codewords within the declared bound. Also the Fibonacci
  codewords by hand and the CESU-8 vs UTF-8 order example.
- **`WEval` is `eval`** on 600 random symbol programs and on all 1000 corpus programs.
- **Commuting squares.** Every translation, recursive and unrolled, including the bit/byte
  translations applied to translated programs:
  - 24 000 squares over the corpus;
  - 4 800 over random programs native to each language (every constructor but `Call` and the grounded
    ones);
  - 144 over hand-written programs: transitive closure as a self-recursive routine (the `fixpoint`
    idiom), as `Fixpoint`, and with a path parameter; order-sensitive folds, including shadowing and a
    fold inside an iteration; grounded functions; and a routine filed under a key that is not its name.

  Each sweep asserts that enough of its squares have a nonempty result, so programs that all
  evaluate to ∅ cannot pass vacuously.
- **Shape.** Unrolled families are acyclic, lie within `maxBits`, and carry exact accumulator
  annotations. Letter-to-letter translations preserve the term's shape. One byte `Iteration` is 8
  nested bit `Iteration`s.
- **Mutations.** Each of the following planted bugs makes at least two tests fail:
  - untagged `TailsIntersection`;
  - `Fold` taking the largest head first;
  - Fibonacci codewords in numeric order;
  - an off-by-one unroll bound;
  - a fixed-width `TailsUnion` one level short;
  - plain UTF-8 instead of CESU-8.

## 5. Every test as a check

`WordsOracle` turns the whole test suite into a source of commuting squares. With
`-Dzippy.words.oracle=<dir>` on the test JVM, every top-level `eval` — whatever suite made it — is
re-expressed as a `WProgram` together with the routines it can reach and the bindings of its free
variables. Once `eval` has returned, the oracle checks the mirror (`WEval` gives the same value) and
the twelve squares of `WordLanguagesCheck`'s matrix. Nested evaluations (iteration bodies, routine
calls) are part of their caller and are not checked separately.

```sh
sbt 'set Test / javaOptions += "-Dzippy.words.oracle=target/oracle"' 'testOnly morkl.*'
```

It is built not to change what a test observes:
- It never throws; every outcome is a recorded verdict.
- It never re-runs a grounded function. Several tests count their invocations or make them throw on
  purpose, so a program containing one is skipped.
- It reads bindings only through contexts with a pure lookup. `PathContext.mixed` draws a fresh
  random value per lookup and is skipped.
- None of the code it runs emits effort events, and on a counting thread it runs in a region of its
  own.
- Each translated evaluation has a step and wall-clock budget, and each program is checked with at
  most 3 distinct environments.

Each JVM writes `summary-<pid>.tsv` with verdict counts per suite and translation. Every failing or
erroring square also gets a readable `fail-<pid>-<n>.txt` and a replayable `.ser`.

**Results.** The full suite (`testOnly morkl.*`, 113 suites) was run on a `cpu-h4d-xlarge` compute node
(192 vCPUs) on 2026-10-28, with the README's toolchain (JDK 21, sbt 2.0.8, z3 5.1.0, Vampire 5.1.0,
egglog 3.0.0). It ran twice side by side, without and with the oracle.

| | |
|---|---|
| top-level evaluations observed | 3 086 925, from 91 suites (the other 22 make no top-level `eval` call in a test that runs) |
| checked: a distinct program with its inputs | 226 765 |
| skipped: repeats (an exact repeat, or a 4th environment for a program) | 2 819 152 |
| skipped: the program contains a grounded function | 40 693 |
| skipped: a free variable the evaluation never needed, so nothing bound it | 200 |
| skipped: over 50 000 paths of input, literals and result | 115 |
| mirror (`WEval` = `eval`) | 226 765 of 226 765 |
| each of the 12 squares | all pass |

(These results are from before `interned1`, a one-byte id that could spell at most 256 symbols, was
replaced by the length-prefix code.) Under the default budget, 19 checks in `ExNQueens`, `TrieBench` and `GraphBench`
ran out of steps or time in some squares. Those three suites were rerun with a 250× budget (5·10⁹
steps, 15 minutes per check), and all 331 of their checks passed every square.

The test outcomes are identical with and without the oracle. Five tests fail in both runs, and the
same five fail on a pristine export of 5afad8a, which predates this work:
- `SpatialDemandCheck` CE3 and soundness;
- `MutationGates` "forged coverage links";
- `Lowering` "TailsUnion iter subs";
- `Puzzle15Check` USEFULNESS.

Wall clock was 29:10 without the oracle and 39:39 with it.

The first run found one translator bug. `SpatialPipeline` files a specialised routine under a key
that is not its name (`walk` as `walk$spec`). `eval` resolves calls by key, and `Translate` had
rebuilt the routine table by name. The bug showed up as one `error-RuntimeException` per square on a
single program; the numbers above are from the rerun after the fix, and `WordLanguagesCheck` now
covers the case.

## 6. Limits

- An interned table is frozen. A grounded function that invents a symbol outside it fails loudly (see
  §2), and `CStringCode` has no table to outgrow.
- Translated `Fold` is quadratic in the number of groups, because it recomputes the least head of the
  remaining space at every step. Width-1 codes are unaffected.
- The reference evaluator is a tree walker, so a decoder routine evaluates its arguments at every
  call. The translations are about meaning, not speed. A trie- or zipper-based Zippy_bytes backend
  following the PathMap model (`~/PathMap/lean/PathMapModel`) is the natural next step, and could check
  `Set[Bytes]` against a byte trie: `Head` is the root's child mask there.
