// The C++ back-end of Zippy: what transpiled programs (FstBackend.scala) are written against.
//
// A SPACE is a state of one shared, hash-consed OpenFst `VectorFst<StdArc>` (the store, zippy_fst.cc):
// the set of label sequences that state accepts.  The store is a minimal acyclic deterministic
// acceptor whose states are unique by (finality, sorted arcs), so a space is one `int32_t`, two
// spaces are equal iff their ids are, and the paths under a first item are the arc's target — O(1).
// Every Zippy constructor is a native operation on that automaton.
//
// The three dialects share this runtime and differ in their labels (OpenFst reserves 0 for epsilon):
//   symbols  a symbol's rank in the program's sorted symbol table, plus one
//   bits     bit + 1   (so 0 -> 1, 1 -> 2)
//   bytes    byte + 1  (so 0x00 -> 1 … 0xff -> 256)
// In each, label order is the dialect's item order, so the canonical path order Range slices by and
// Fold visits in is the order of the store's sorted arcs.
//
// This header does not include OpenFst: generated translation units compile against it alone and
// link the shared runtime, which carries OpenFst and Abseil.
#pragma once

#include <cstdint>
#include <initializer_list>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>

namespace zf {

using Label = int32_t;
using S = int32_t;                      // a space: a state of the store
constexpr S kEmpty = -1;                // the empty space has no state
using P = std::vector<Label>;           // a path

// A non-owning reference to a callable, so binder bodies (lambdas) cost no allocation.
template <class Sig> class Fn;
template <class R, class... A> class Fn<R(A...)> {
  void* obj_;
  R (*call_)(void*, A...);
 public:
  template <class F, class = std::enable_if_t<!std::is_same_v<std::decay_t<F>, Fn>>>
  Fn(F&& f) : obj_(const_cast<void*>(static_cast<const void*>(&f))),
              call_([](void* o, A... a) -> R { return (*static_cast<std::remove_reference_t<F>*>(o))(std::forward<A>(a)...); }) {}
  R operator()(A... a) const { return call_(obj_, std::forward<A>(a)...); }
};

// What an evaluation can end in besides a value.  `kind` is one of budget, stack, unbound, routine,
// crosscheck, input.
struct Error {
  std::string kind, what;
};

class Store;

// One evaluation: the store, the program's inputs and the operations generated code calls.
struct Ctx {
  Store* st;
  std::vector<P> consts;                // path constants K(i)
  std::vector<S> lits;                  // literal spaces L(i), built before the clock starts
  std::vector<P> refs;                  // main's free path refs, in the program's order
  std::vector<S> mens;                  // main's free space mentions, in the program's order
  int depth = 0;

  S empty() const { return kEmpty; }
  S single(const P& p);
  S uni(S a, S b);
  S inter(S a, S b);
  S sub(S a, S b);
  S restrict_(S a, S b);
  S raff(S a, S b);
  S comp(S a, S b);
  S wrap(S a, const P& p);
  S unwrap(S a, const P& p);
  S tails_union(S a);
  S tails_inter(S a);
  S range(S a, int lo, int hi);
  S iter(S src, Fn<S(const P&, S)> body);
  // `iter` with each group's body tabled by (site, head, rest, the body's free variables): evaluation
  // is pure, so a group met again — in the next round of a fixpoint, the next call of a routine —
  // costs a lookup.  `fs`/`fp` are the body's free spaces and paths.
  S iter_m(int site, S src, std::initializer_list<S> fs, std::initializer_list<const P*> fp, Fn<S(const P&, S)> body);
  // a routine call's table: `look` finds an earlier result for the same (site, arguments), `keep`
  // records one.  A recursive call still in progress is never in the table.
  bool look(int site, std::initializer_list<S> fs, std::initializer_list<const P*> fp, S& out);
  S keep(S r);
  S fold(S src, const P& init, Fn<S(const P&, const P&, S, P&)> body);
  S fix(S init, Fn<S(S)> body);
  bool eq(S a, S b) const { return a == b; }
  static P cat(const P& a, const P& b) {
    P r;
    r.reserve(a.size() + b.size());
    r.insert(r.end(), a.begin(), a.end());
    r.insert(r.end(), b.begin(), b.end());
    return r;
  }
  [[noreturn]] P unbound_p(const char* name);
  [[noreturn]] S unbound_s(const char* name);
  [[noreturn]] S no_routine(const char* name);
};

// Entered by every routine call: bounds the depth of the generated code's recursion.
struct Frame {
  Ctx& c;
  explicit Frame(Ctx& c);
  ~Frame() { --c.depth; }
};

// One transpiled program; its inputs are bound by position (`K`, `L`, `R`, `M` in the data file).
struct Program {
  const char* key;
  S (*run)(Ctx&);
  int nconsts, nlits, nrefs, nmens;
};

// The batch runner: `<binary> <data file> [options]`, see zippy_main.cc.
int run_main(int argc, char** argv, const Program* programs, int n);

}  // namespace zf
