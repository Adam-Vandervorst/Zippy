// The C++ back-end of Zippy: what compiled programs (FstBackend.scala) are written against.
//
// A materialized SPACE is a state of one shared, hash-consed OpenFst `VectorFst<StdArc>` (the store,
// zippy_fst.cc): the set of label sequences that state accepts.  States are unique by (finality, sorted
// arcs), so the store is a minimal acyclic deterministic acceptor, a space is one `int32_t`, and two
// spaces are equal iff their ids are.  Generated code reads the arcs in place, through `Store::arcs`.
//
// Everything between two materializations is LAZY.  A VIEW is a value describing an automaton built
// from other automata — `Uni<Int<Base, Base>, Wrap<Base>>` and so on, one C++ type per fused
// expression — whose state is the tuple of its operands' states.  Each view has
//   dead()          known empty (structurally)
//   final(st)       accepts the empty word
//   base(s)         is exactly one stored state `s` (so it is taken by id, never walked)
//   step(st, l)     the derivative by one label (Unwrap is a sequence of these)
//   It              its children in ascending label order: `while (it.next()) { it.label; it.child; }`
// and `mat(st, v)` walks a view once, building each result state bottom-up through the store's unique
// table (memoised per call, so a DAG is walked as a DAG).  A view of stored states only — `Uni<Base,
// Base>` — is handed to the store's globally memoised operation instead.
//
// The three dialects share this runtime and differ in their labels (OpenFst reserves 0 for epsilon):
//   symbols  a symbol's rank in the program's sorted symbol table, plus one
//   bits     bit + 1
//   bytes    byte + 1
// In each, label order is the dialect's item order, so arcs are in the canonical path order.
#pragma once

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <initializer_list>
#include <memory>
#include <new>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>

namespace zf {

using Label = int32_t;
using S = int32_t;                      // a materialized space: a state of the store
constexpr S kEmpty = -1;                // the empty space has no state
constexpr S kUnset = -2;                // a lazy value not computed yet (Plan.lazyNodes)

// What an evaluation can end in besides a value.  `kind` is one of budget, stack, unbound, routine,
// crosscheck, input.
struct Error {
  std::string kind, what;
};

inline uint64_t mix(uint64_t h) {
  h ^= h >> 33; h *= 0xff51afd7ed558ccdULL; h ^= h >> 33; h *= 0xc4ceb9fe1a85ec53ULL; h ^= h >> 33;
  return h;
}
inline uint64_t mix2(uint64_t a, uint64_t b) { return mix(a ^ (b + 0x9e3779b97f4a7c15ULL + (a << 6) + (a >> 2))); }

// ---- a small vector: N elements in place, the heap beyond --------------------------------------

template <class T, unsigned N>
class SmallVec {
  T* p_;
  uint32_t n_ = 0, cap_ = N;
  alignas(T) unsigned char in_[N * sizeof(T)];
  T* inl() { return reinterpret_cast<T*>(in_); }
  void grow(uint32_t want) {
    uint32_t cap = std::max(want, cap_ * 2);
    T* q = static_cast<T*>(::operator new(sizeof(T) * cap));
    for (uint32_t i = 0; i < n_; ++i) { new (q + i) T(std::move(p_[i])); p_[i].~T(); }
    if (p_ != inl()) ::operator delete(p_);
    p_ = q;
    cap_ = cap;
  }

 public:
  SmallVec() : p_(inl()) {}
  SmallVec(const SmallVec& o) : p_(inl()) {
    reserve(o.n_);
    if constexpr (std::is_trivially_copyable_v<T>) { if (o.n_) std::memcpy(p_, o.p_, sizeof(T) * o.n_); }
    else for (uint32_t i = 0; i < o.n_; ++i) new (p_ + i) T(o.p_[i]);
    n_ = o.n_;
  }
  SmallVec(SmallVec&& o) noexcept : p_(inl()) {
    if (o.p_ != o.inl()) { p_ = o.p_; cap_ = o.cap_; n_ = o.n_; o.p_ = o.inl(); o.cap_ = N; o.n_ = 0; }
    else { for (uint32_t i = 0; i < o.n_; ++i) { new (p_ + i) T(std::move(o.p_[i])); o.p_[i].~T(); } n_ = o.n_; o.n_ = 0; }
  }
  SmallVec& operator=(const SmallVec& o) {
    if (this == &o) return *this;
    if constexpr (std::is_trivially_copyable_v<T>) {
      reserve(o.n_);
      if (o.n_) std::memcpy(p_, o.p_, sizeof(T) * o.n_);
      n_ = o.n_;
    } else {
      SmallVec t(o);
      swap(t);
    }
    return *this;
  }
  SmallVec& operator=(SmallVec&& o) noexcept { if (this != &o) take(o); return *this; }
  ~SmallVec() { clear(); if (p_ != inl()) ::operator delete(p_); }
  void swap(SmallVec& o) {
    SmallVec t;
    t.take(*this); take(o); o.take(t);
  }
  void take(SmallVec& o) {     // *this = move(o), *this assumed empty
    clear();
    if (p_ != inl()) { ::operator delete(p_); p_ = inl(); cap_ = N; }
    if (o.p_ != o.inl()) { p_ = o.p_; cap_ = o.cap_; n_ = o.n_; o.p_ = o.inl(); o.cap_ = N; o.n_ = 0; }
    else { for (uint32_t i = 0; i < o.n_; ++i) { new (p_ + i) T(std::move(o.p_[i])); o.p_[i].~T(); } n_ = o.n_; o.n_ = 0; }
  }
  void reserve(uint32_t n) { if (n > cap_) grow(n); }
  void push_back(T v) { if (n_ == cap_) grow(n_ + 1); new (p_ + n_++) T(std::move(v)); }
  void pop_back() { p_[--n_].~T(); }
  void clear() { for (uint32_t i = 0; i < n_; ++i) p_[i].~T(); n_ = 0; }
  void resize_down(uint32_t n) { while (n_ > n) pop_back(); }
  uint32_t size() const { return n_; }
  bool empty() const { return n_ == 0; }
  T* data() { return p_; }
  const T* data() const { return p_; }
  T& operator[](size_t i) { return p_[i]; }
  const T& operator[](size_t i) const { return p_[i]; }
  T* begin() { return p_; }
  T* end() { return p_ + n_; }
  const T* begin() const { return p_; }
  const T* end() const { return p_ + n_; }
  T& back() { return p_[n_ - 1]; }
  bool operator==(const SmallVec& o) const {
    if (n_ != o.n_) return false;
    for (uint32_t i = 0; i < n_; ++i) if (!(p_[i] == o.p_[i])) return false;
    return true;
  }
};

// ---- paths -----------------------------------------------------------------------------------------

class Path : public SmallVec<Label, 7> {
 public:
  Path() = default;
  Path(const Label* p, size_t n) { reserve(uint32_t(n)); for (size_t i = 0; i < n; ++i) push_back(p[i]); }
  Path(std::initializer_list<Label> ls) { for (Label l : ls) push_back(l); }
  static Path one(Label l) { Path p; p.push_back(l); return p; }
  static Path cat(const Path& a, const Path& b) {
    Path r;
    r.reserve(a.size() + b.size());
    for (Label l : a) r.push_back(l);
    for (Label l : b) r.push_back(l);
    return r;
  }
};

// ---- the store -------------------------------------------------------------------------------------

// The arcs of a state exactly as OpenFst's StdArc lays them out (checked against it in zippy_fst.cc).
struct Arc {
  Label ilabel, olabel;
  float weight;
  S nextstate;
};
struct Edge {
  Label l;
  S t;
};

struct Config {
  bool crosscheck = false;              // check every materialization against OpenFst's algorithms
  bool lib = false;                     // materialize with OpenFst's algorithms instead
  int64_t steps = 2'000'000'000;        // steps per evaluation
  int64_t millis = 20'000;              // wall clock per evaluation
  int64_t max_states = 400'000'000;     // store size per evaluation
  int max_depth = 1'000'000;            // routine-call depth
};
extern Config cfg;

class Lib;
struct MemoBase { virtual ~MemoBase() = default; };
template <class V> class Memo;

class Store {
 public:
  Store();
  ~Store();
  Store(const Store&) = delete;
  Store& operator=(const Store&) = delete;

  // -- reads, inline: generated code walks OpenFst's own arc arrays
  bool fin(S s) const { return fin_[size_t(s)] != 0; }
  const Arc* arcs(S s) const { return arcp_[size_t(s)]; }
  uint32_t narcs(S s) const { return narc_[size_t(s)]; }
  S child(S s, Label l) const {
    const Arc* a = arcs(s);
    uint32_t lo = 0, hi = narcs(s);
    while (lo < hi) { uint32_t m = (lo + hi) >> 1; if (a[m].ilabel < l) lo = m + 1; else hi = m; }
    return lo < narcs(s) && a[lo].ilabel == l ? a[lo].nextstate : kEmpty;
  }
  S eps() const { return eps_; }
  size_t size() const { return fin_.size(); }
  void tick() { if ((++work_ & 0xfff) == 0) check(); }

  // -- the only way a state is made: arcs sorted by label, targets non-empty
  S make(bool final, const Edge* e, size_t n);

  // -- memoised operations on stored states (a view of two stored states is one of these)
  S uni(S a, S b);
  S inter(S a, S b);
  S sub(S a, S b);
  S restrict_(S a, S b);
  S raff(S a, S b);
  S comp(S a, S b);
  S many(std::vector<S> v);                         // n-ary union
  S inter_all(const S* v, size_t n);                // n-ary intersection
  S wrap(S a, const Label* p, size_t n);
  S wrap(S a, const Path& p) { return wrap(a, p.data(), p.size()); }
  S unwrap(S a, const Path& p) const {
    for (Label l : p) { if (a == kEmpty) return kEmpty; a = child(a, l); }
    return a;
  }
  S range(S a, int lo, int hi);                     // Range: the canonical-order slice
  S take(S a, uint64_t from, uint64_t until);       // Range, its bounds normalized: ranks [from, until)
  S heads(S a);                                     // a's heads: one path per arc of its root
  uint64_t count(S s);

  // -- runner support
  S build(const std::vector<Path>& ps, size_t lo, size_t hi, size_t d);
  S lit(const std::vector<Path>& ps) { return build(ps, 0, ps.size(), 0); }   // paths in canonical order
  // the same, from the generated code's arrays: path i is labels [ends[i-1], ends[i]) of `data`
  S lit(const Label* data, const uint32_t* ends, size_t n) {
    std::vector<Path> ps;
    ps.reserve(n);
    for (size_t i = 0; i < n; ++i) ps.emplace_back(data + (i ? ends[i - 1] : 0), (i ? ends[i] - ends[i - 1] : ends[0]));
    return lit(ps);
  }
  template <class F> void paths(S s, F&& emit) const;
  void start(int64_t deadline_ns) { work_ = 0; deadline_ = deadline_ns; }

  struct Impl;
  Impl* impl() { return impl_; }

  // the memo of one view type for this whole evaluation (see `Mat`)
  template <class V> Memo<V>& memo();

 private:
  void check();
  void insert(S s);
  void rehash();
  S slice(S s, uint64_t from, uint64_t until);

  std::vector<uint8_t> fin_;
  std::vector<const Arc*> arcp_;
  std::vector<uint32_t> narc_;
  std::vector<uint64_t> hash_;
  std::vector<uint64_t> cnt_;
  std::vector<S> slots_;
  size_t used_ = 0;
  int64_t work_ = 0, deadline_ = 0;
  S eps_ = kEmpty;
  Impl* impl_;
  std::vector<std::unique_ptr<MemoBase>> memos_;
  friend class Lib;
};

template <class F>
void Store::paths(S s, F&& emit) const {
  if (s == kEmpty) return;
  Path cur;
  struct Fr { S s; uint32_t i; };
  std::vector<Fr> stack{{s, 0}};
  if (fin(s)) emit(cur);
  while (!stack.empty()) {
    Fr& fr = stack.back();
    if (fr.i == narcs(fr.s)) {
      stack.pop_back();
      if (!cur.empty()) cur.pop_back();
      continue;
    }
    const Arc& a = arcs(fr.s)[fr.i++];
    cur.push_back(a.ilabel);
    if (fin(a.nextstate)) emit(cur);
    stack.push_back({a.nextstate, 0});
  }
}

// OpenFst's algorithms over handles, for `--lib` and `--crosscheck`: each view describes itself here
// as the composition of Union/Intersect/Difference/Concat (+ determinize and minimize) it denotes.
class Lib {
 public:
  explicit Lib(Store& st);
  ~Lib();
  int base(S s);
  int uni(int a, int b);
  int inter(int a, int b);
  int sub(int a, int b);
  int restrict_(int a, int b);
  int raff(int a, int b);
  int concat(int a, int b);
  int prefix(const Label* p, size_t n, int a);     // the path p, then a
  int none();
  S intern(int h);                                 // into the store
  bool same(int h, S s);                           // fst::Equivalent

 private:
  struct Impl;
  Store& st_;
  Impl* impl_;
};

// ---- views -----------------------------------------------------------------------------------------

struct Base {
  S s = kEmpty;
  static Base none() { return {kEmpty}; }
  bool dead() const { return s == kEmpty; }
  bool final(Store& st) const { return s != kEmpty && st.fin(s); }
  bool base(S& out) const { out = s; return true; }
  Base step(Store& st, Label l) const { return {s == kEmpty ? kEmpty : st.child(s, l)}; }
  struct It;
  uint64_t hash() const { return mix(uint64_t(uint32_t(s))); }
  bool operator==(const Base& o) const { return s == o.s; }
  int lib(Lib& L) const { return L.base(s); }
};
struct Base::It {
  const Arc* p = nullptr;
  const Arc* e = nullptr;
  Label label = 0;
  Base child;
  It(Store& st, const Base& v) { if (v.s != kEmpty) { p = st.arcs(v.s); e = p + st.narcs(v.s); } }
  bool next() {
    if (p == e) return false;
    label = p->ilabel;
    child.s = p->nextstate;
    ++p;
    return true;
  }
};

template <class A, class B>
struct Uni {
  A a;
  B b;
  static Uni none() { return {A::none(), B::none()}; }
  bool dead() const { return a.dead() && b.dead(); }
  bool final(Store& st) const { return a.final(st) || b.final(st); }
  bool base(S& out) const {
    if (a.dead()) return b.base(out);
    if (b.dead()) return a.base(out);
    S x, y;
    if (a.base(x) && b.base(y) && x == y) { out = x; return true; }
    return false;
  }
  Uni step(Store& st, Label l) const { return {a.step(st, l), b.step(st, l)}; }
  struct It {
    typename A::It ia;
    typename B::It ib;
    bool ha, hb;
    Label label = 0;
    Uni child;
    It(Store& st, const Uni& v) : ia(st, v.a), ib(st, v.b) { ha = ia.next(); hb = ib.next(); }
    bool next() {
      if (ha && (!hb || ia.label < ib.label)) { label = ia.label; child.a = ia.child; child.b = B::none(); ha = ia.next(); return true; }
      if (hb && (!ha || ib.label < ia.label)) { label = ib.label; child.a = A::none(); child.b = ib.child; hb = ib.next(); return true; }
      if (ha && hb) { label = ia.label; child.a = ia.child; child.b = ib.child; ha = ia.next(); hb = ib.next(); return true; }
      return false;
    }
  };
  uint64_t hash() const { return mix2(a.hash(), b.hash() + 1); }
  bool operator==(const Uni& o) const { return a == o.a && b == o.b; }
  int lib(Lib& L) const { return L.uni(a.lib(L), b.lib(L)); }
};

template <class A, class B>
struct Int {
  A a;
  B b;
  static Int none() { return {A::none(), B::none()}; }
  bool dead() const { return a.dead() || b.dead(); }
  bool final(Store& st) const { return a.final(st) && b.final(st); }
  bool base(S& out) const {
    if (dead()) { out = kEmpty; return true; }
    S x, y;
    if (a.base(x) && b.base(y) && x == y) { out = x; return true; }
    return false;
  }
  Int step(Store& st, Label l) const { return {a.step(st, l), b.step(st, l)}; }
  struct It {
    typename A::It ia;
    typename B::It ib;
    bool ha, hb;
    Label label = 0;
    Int child;
    It(Store& st, const Int& v) : ia(st, v.a), ib(st, v.b) {
      bool d = v.dead();
      ha = !d && ia.next();
      hb = !d && ib.next();
    }
    bool next() {
      while (ha && hb) {
        if (ia.label < ib.label) ha = ia.next();
        else if (ib.label < ia.label) hb = ib.next();
        else {
          label = ia.label; child.a = ia.child; child.b = ib.child;
          ha = ia.next(); hb = ib.next();
          return true;
        }
      }
      return false;
    }
  };
  uint64_t hash() const { return mix2(a.hash(), b.hash() + 2); }
  bool operator==(const Int& o) const { return a == o.a && b == o.b; }
  int lib(Lib& L) const { return L.inter(a.lib(L), b.lib(L)); }
};

template <class A, class B>
struct Sub {
  A a;
  B b;
  static Sub none() { return {A::none(), B::none()}; }
  bool dead() const { return a.dead(); }
  bool final(Store& st) const { return a.final(st) && !b.final(st); }
  bool base(S& out) const {
    if (a.dead()) { out = kEmpty; return true; }
    if (b.dead()) return a.base(out);
    S x, y;
    if (a.base(x) && b.base(y) && x == y) { out = kEmpty; return true; }
    return false;
  }
  Sub step(Store& st, Label l) const { return {a.step(st, l), b.step(st, l)}; }
  struct It {
    typename A::It ia;
    typename B::It ib;
    bool ha, hb;
    Label label = 0;
    Sub child;
    It(Store& st, const Sub& v) : ia(st, v.a), ib(st, v.b) { ha = ia.next(); hb = ib.next(); }
    bool next() {
      if (!ha) return false;
      label = ia.label;
      child.a = ia.child;
      while (hb && ib.label < label) hb = ib.next();
      if (hb && ib.label == label) { child.b = ib.child; hb = ib.next(); }
      else child.b = B::none();
      ha = ia.next();
      return true;
    }
  };
  uint64_t hash() const { return mix2(a.hash(), b.hash() + 3); }
  bool operator==(const Sub& o) const { return a == o.a && b == o.b; }
  int lib(Lib& L) const { return L.sub(a.lib(L), b.lib(L)); }
};

// a <| b: the paths of a with a prefix in b.  Once b accepts (`all`), every path of a below is kept.
template <class A, class B>
struct Res {
  A a;
  B b;
  bool all = false;
  static Res none() { return {A::none(), B::none(), false}; }
  static Res make(Store& st, A a, B b) {
    if (b.final(st)) return {std::move(a), B::none(), true};
    return {std::move(a), std::move(b), false};
  }
  bool dead() const { return a.dead() || (!all && b.dead()); }
  bool final(Store& st) const { return all && a.final(st); }
  bool base(S& out) const {
    if (dead()) { out = kEmpty; return true; }
    if (all) return a.base(out);
    return false;
  }
  Res step(Store& st, Label l) const {
    if (all) return {a.step(st, l), B::none(), true};
    return make(st, a.step(st, l), b.step(st, l));
  }
  struct It {
    Store& st;
    typename A::It ia;
    typename B::It ib;
    bool all, ha, hb;
    Label label = 0;
    Res child;
    It(Store& s, const Res& v) : st(s), ia(s, v.a), ib(s, v.b), all(v.all) {
      bool d = v.dead();
      ha = !d && ia.next();
      hb = !d && !all && ib.next();
    }
    bool next() {
      if (all) {
        if (!ha) return false;
        label = ia.label; child = {ia.child, B::none(), true}; ha = ia.next();
        return true;
      }
      while (ha && hb) {
        if (ia.label < ib.label) ha = ia.next();
        else if (ib.label < ia.label) hb = ib.next();
        else {
          label = ia.label; child = make(st, ia.child, ib.child);
          ha = ia.next(); hb = ib.next();
          return true;
        }
      }
      return false;
    }
  };
  uint64_t hash() const { return mix2(a.hash(), b.hash() + (all ? 41 : 4)); }
  bool operator==(const Res& o) const { return all == o.all && a == o.a && b == o.b; }
  int lib(Lib& L) const { return all ? a.lib(L) : L.restrict_(a.lib(L), b.lib(L)); }
};

// a \| b: the paths of a with no prefix in b (a state whose b accepts is dead)
template <class A, class B>
struct Raf {
  A a;
  B b;
  static Raf none() { return {A::none(), B::none()}; }
  static Raf make(Store& st, A a, B b) {
    if (b.final(st)) return none();
    return {std::move(a), std::move(b)};
  }
  bool dead() const { return a.dead(); }
  bool final(Store& st) const { return a.final(st); }
  bool base(S& out) const {
    if (a.dead()) { out = kEmpty; return true; }
    if (b.dead()) return a.base(out);
    return false;
  }
  Raf step(Store& st, Label l) const { return make(st, a.step(st, l), b.step(st, l)); }
  struct It {
    Store& st;
    typename A::It ia;
    typename B::It ib;
    bool ha, hb;
    Label label = 0;
    Raf child;
    It(Store& s, const Raf& v) : st(s), ia(s, v.a), ib(s, v.b) { ha = ia.next(); hb = ib.next(); }
    bool next() {
      while (ha) {
        label = ia.label;
        while (hb && ib.label < label) hb = ib.next();
        if (hb && ib.label == label) {
          child = make(st, ia.child, ib.child);
          hb = ib.next();
        } else {
          child = {ia.child, B::none()};
        }
        ha = ia.next();
        if (!child.dead()) return true;
      }
      return false;
    }
  };
  uint64_t hash() const { return mix2(a.hash(), b.hash() + 5); }
  bool operator==(const Raf& o) const { return a == o.a && b == o.b; }
  int lib(Lib& L) const { return L.raff(a.lib(L), b.lib(L)); }
};

// a·B with B stored: the state is (a, b0, rest), meaning a·B ∪ rest, where `rest` is one stored state —
// the union of the states of B reached past each point at which a accepted — so a state is three ints
// however deep compositions nest, and the unions are the store's, memoised
template <class A>
struct Cat {
  A a;
  S b0 = kEmpty;
  S rest = kEmpty;
  static Cat none() { return {A::none(), kEmpty, kEmpty}; }
  bool dead() const { return (a.dead() || b0 == kEmpty) && rest == kEmpty; }
  bool final(Store& st) const {
    return (b0 != kEmpty && st.fin(b0) && a.final(st)) || (rest != kEmpty && st.fin(rest));
  }
  bool base(S& out) const {
    if (a.dead() || b0 == kEmpty) { out = rest; return true; }
    return false;
  }
  // the B-states active below this one: `rest`, and B itself where a accepts
  S active(Store& st) const { return b0 != kEmpty && a.final(st) ? st.uni(rest, b0) : rest; }
  Cat step(Store& st, Label l) const {
    S act = active(st);
    return {a.step(st, l), b0, act == kEmpty ? kEmpty : st.child(act, l)};
  }
  struct It {
    typename A::It ia;
    bool ha;
    S b0;
    const Arc* p = nullptr;             // the active B-state's arcs
    const Arc* e = nullptr;
    Label label = 0;
    Cat child;
    It(Store& st, const Cat& v) : ia(st, v.a), b0(v.b0) {
      ha = b0 != kEmpty && ia.next();
      S act = v.active(st);
      if (act != kEmpty) { p = st.arcs(act); e = p + st.narcs(act); }
    }
    bool next() {
      bool hb = p != e;
      if (!ha && !hb) return false;
      if (ha && (!hb || ia.label <= p->ilabel)) {
        label = ia.label; child.a = ia.child; ha = ia.next();
      } else {
        label = p->ilabel; child.a = A::none();
      }
      child.b0 = b0;
      if (hb && p->ilabel == label) { child.rest = p->nextstate; ++p; }
      else child.rest = kEmpty;
      return true;
    }
  };
  uint64_t hash() const { return mix2(mix2(a.hash(), uint64_t(uint32_t(b0)) + 6), uint64_t(uint32_t(rest))); }
  bool operator==(const Cat& o) const { return b0 == o.b0 && rest == o.rest && a == o.a; }
  int lib(Lib& L) const {
    int r = (a.dead() || b0 == kEmpty) ? L.none() : L.concat(a.lib(L), L.base(b0));
    return rest == kEmpty ? r : L.uni(r, L.base(rest));
  }
};

// p·a: the path p (held by the generated code, which outlives the view), then a
template <class A>
struct Wrap {
  const Label* p = nullptr;
  uint32_t i = 0, n = 0;                // p[i..n) still to come; i == n == 0 once consumed
  A a;
  static Wrap none() { return {nullptr, 0, 0, A::none()}; }
  static Wrap make(const Label* p, uint32_t i, uint32_t n, A a) {
    if (i == n) return {nullptr, 0, 0, std::move(a)};
    return {p, i, n, std::move(a)};
  }
  bool dead() const { return a.dead(); }
  bool final(Store& st) const { return i == n && a.final(st); }
  bool base(S& out) const {
    if (a.dead()) { out = kEmpty; return true; }
    if (i == n) return a.base(out);
    return false;
  }
  Wrap step(Store& st, Label l) const {
    if (i < n) return p[i] == l ? make(p, i + 1, n, a) : none();
    return {nullptr, 0, 0, a.step(st, l)};
  }
  struct It {
    bool pre, done = false;
    Label first = 0;
    const Label* p;
    uint32_t i, n;
    A a0;
    typename A::It ia;
    Label label = 0;
    Wrap child;
    It(Store& st, const Wrap& v)
        : pre(v.i < v.n), p(v.p), i(v.i), n(v.n), a0(v.a), ia(st, v.i < v.n ? A::none() : v.a) {
      if (pre) first = v.p[v.i];
    }
    bool next() {
      if (pre) {
        if (done || a0.dead()) return false;
        done = true;
        label = first;
        child = make(p, i + 1, n, a0);
        return true;
      }
      if (!ia.next()) return false;
      label = ia.label;
      child = {nullptr, 0, 0, ia.child};
      return true;
    }
  };
  uint64_t hash() const { return mix2(mix2(uint64_t(reinterpret_cast<uintptr_t>(p)), (uint64_t(i) << 32) | n), a.hash() + 7); }
  bool operator==(const Wrap& o) const { return p == o.p && i == o.i && n == o.n && a == o.a; }
  int lib(Lib& L) const { return i == n ? a.lib(L) : L.prefix(p + i, n - i, a.lib(L)); }
};

// ⋃ xs: TailsUnion of a view is this over its children
template <class V>
struct UnionN {
  std::vector<V> xs;                    // live operands (on the heap: in place, nested views would multiply)
  static UnionN none() { return {}; }
  bool dead() const { return xs.empty(); }
  bool final(Store& st) const {
    for (const V& x : xs) if (x.final(st)) return true;
    return false;
  }
  bool base(S& out) const {
    if (xs.empty()) { out = kEmpty; return true; }
    if (xs.size() == 1) return xs[0].base(out);
    return false;
  }
  UnionN step(Store& st, Label l) const {
    UnionN r;
    for (const V& x : xs) { V y = x.step(st, l); if (!y.dead()) r.xs.push_back(std::move(y)); }
    return r;
  }
  // a k-way merge of the operands' children
  struct It {
    std::vector<typename V::It> its;
    std::vector<uint32_t> heap;         // operands with a pending child, least label first
    Label label = 0;
    UnionN child;
    bool less(uint32_t x, uint32_t y) const { return its[x].label > its[y].label; }
    It(Store& st, const UnionN& v) {
      its.reserve(v.xs.size());
      for (const V& x : v.xs) its.emplace_back(st, x);
      for (uint32_t i = 0; i < its.size(); ++i) if (its[i].next()) heap.push_back(i);
      std::make_heap(heap.begin(), heap.end(), [this](uint32_t x, uint32_t y) { return less(x, y); });
    }
    bool next() {
      if (heap.empty()) return false;
      auto cmp = [this](uint32_t x, uint32_t y) { return less(x, y); };
      label = its[heap.front()].label;
      child.xs.clear();
      while (!heap.empty() && its[heap.front()].label == label) {
        std::pop_heap(heap.begin(), heap.end(), cmp);
        uint32_t i = heap.back();
        heap.pop_back();
        if (!its[i].child.dead()) child.xs.push_back(its[i].child);
        if (its[i].next()) { heap.push_back(i); std::push_heap(heap.begin(), heap.end(), cmp); }
      }
      return true;
    }
  };
  uint64_t hash() const {
    uint64_t h = 8 + xs.size();
    for (const V& x : xs) h = mix2(h, x.hash());
    return h;
  }
  bool operator==(const UnionN& o) const { return xs.size() == o.xs.size() && std::equal(xs.begin(), xs.end(), o.xs.begin()); }
  int lib(Lib& L) const {
    int r = L.none();
    for (const V& x : xs) r = L.uni(r, x.lib(L));
    return r;
  }
};

// ⋂ xs: TailsIntersection of a view is this over its children (no children: empty)
template <class V>
struct IntN {
  std::vector<V> xs;                    // empty means dead
  static IntN none() { return {}; }
  bool dead() const {
    if (xs.empty()) return true;
    for (const V& x : xs) if (x.dead()) return true;
    return false;
  }
  bool final(Store& st) const {
    if (xs.empty()) return false;
    for (const V& x : xs) if (!x.final(st)) return false;
    return true;
  }
  bool base(S& out) const {
    if (dead()) { out = kEmpty; return true; }
    if (xs.size() == 1) return xs[0].base(out);
    return false;
  }
  IntN step(Store& st, Label l) const {
    IntN r;
    for (const V& x : xs) {
      V y = x.step(st, l);
      if (y.dead()) return {};
      r.xs.push_back(std::move(y));
    }
    return r;
  }
  // the first operand's children, each kept when every other operand has it too
  struct It {
    Store& st;
    IntN v;                             // a copy: iterators never refer to the view they came from
    typename V::It i0;
    bool live;
    Label label = 0;
    IntN child;
    It(Store& s, const IntN& x) : st(s), v(x), i0(s, x.xs.empty() ? V::none() : x.xs[0]), live(!x.dead()) {}
    bool next() {
      while (live && i0.next()) {
        label = i0.label;
        child.xs.clear();
        child.xs.push_back(i0.child);
        bool ok = !i0.child.dead();
        for (uint32_t j = 1; ok && j < v.xs.size(); ++j) {
          V y = v.xs[j].step(st, label);
          if (y.dead()) ok = false;
          else child.xs.push_back(std::move(y));
        }
        if (ok) return true;
      }
      return false;
    }
  };
  uint64_t hash() const {
    uint64_t h = 9 + xs.size();
    for (const V& x : xs) h = mix2(h, x.hash());
    return h;
  }
  bool operator==(const IntN& o) const { return xs.size() == o.xs.size() && std::equal(xs.begin(), xs.end(), o.xs.begin()); }
  int lib(Lib& L) const {
    if (dead()) return L.none();
    int r = xs[0].lib(L);
    for (uint32_t i = 1; i < xs.size(); ++i) r = L.inter(r, xs[i].lib(L));
    return r;
  }
};

// ---- constructors, for generated code --------------------------------------------------------------

inline Base base(S s) { return {s}; }
template <class A, class B> Uni<A, B> uni(A a, B b) { return {std::move(a), std::move(b)}; }
template <class A, class B> Int<A, B> inter(A a, B b) { return {std::move(a), std::move(b)}; }
template <class A, class B> Sub<A, B> sub(A a, B b) { return {std::move(a), std::move(b)}; }
template <class A, class B> Res<A, B> res(Store& st, A a, B b) { return Res<A, B>::make(st, std::move(a), std::move(b)); }
template <class A, class B> Raf<A, B> raf(Store& st, A a, B b) { return Raf<A, B>::make(st, std::move(a), std::move(b)); }
template <class A> Cat<A> cat(A a, S b) { return {std::move(a), b, kEmpty}; }
template <class A> Wrap<A> wrap(A a, const Path& p) { return Wrap<A>::make(p.data(), 0, p.size(), std::move(a)); }
inline Wrap<Base> single(Store& st, const Path& p) { return wrap(Base{st.eps()}, p); }
// a union of many stored spaces: one k-way merge, not a binary tree of them
inline UnionN<Base> union_of(std::initializer_list<S> ss) {
  UnionN<Base> r;
  for (S s : ss) if (s != kEmpty) r.xs.push_back(Base{s});
  return r;
}
template <class V> V unwrap(Store& st, V v, const Path& p) {
  for (Label l : p) { if (v.dead()) break; v = v.step(st, l); }
  return v;
}
template <class V> UnionN<V> tails_union(Store& st, const V& v) {
  UnionN<V> r;
  for (typename V::It it(st, v); it.next();) if (!it.child.dead()) r.xs.push_back(it.child);
  return r;
}
// TailsUnion of a union is a union again, flat: a symbol's TailsUnion in the translated programs is 4
// (bytes) or 32 (bits) nested TailsUnions, and nested unions would merge heaps of heaps
template <class V> UnionN<V> tails_union(Store& st, const UnionN<V>& u) {
  UnionN<V> r;
  for (const V& x : u.xs)
    for (typename V::It it(st, x); it.next();) if (!it.child.dead()) r.xs.push_back(it.child);
  return r;
}
// TailsIntersection needs the heads that are really present — a view's child can be live in structure
// and empty in fact, and an empty group empties the intersection — so its operand is stored first
template <class V> S mat(Store& st, const V& v);
template <class V> IntN<Base> tails_inter(Store& st, const V& v) {
  S s = mat(st, v);
  IntN<Base> r;
  if (s != kEmpty)
    for (uint32_t i = 0; i < st.narcs(s); ++i) r.xs.push_back(Base{st.arcs(s)[i].nextstate});
  return r;
}

// ---- materialization -------------------------------------------------------------------------------

template <class V> struct IsBase : std::false_type {};
template <> struct IsBase<Base> : std::true_type {};

// a per-call table from view states to the stored states they materialized as
template <class V>
class Memo : public MemoBase {
  struct Slot { uint64_t h = 0; V k; S r = kEmpty; };
  std::vector<Slot> slots_;             // allocated at the first entry: most walks store few states
  size_t used_ = 0;

 public:
  bool find(const V& k, uint64_t h, S& out) const {
    if (slots_.empty()) return false;
    size_t mask = slots_.size() - 1;
    for (size_t i = h & mask; slots_[i].h != 0; i = (i + 1) & mask)
      if (slots_[i].h == h && slots_[i].k == k) { out = slots_[i].r; return true; }
    return false;
  }
  void put(const V& k, uint64_t h, S r) {
    if (2 * (used_ + 1) > slots_.size()) {
      std::vector<Slot> old(slots_.empty() ? 16 : slots_.size() * 2);
      old.swap(slots_);
      for (Slot& o : old) if (o.h != 0) place(std::move(o));
    }
    ++used_;
    place(Slot{h, k, r});
  }

 private:
  void place(Slot&& e) {
    size_t mask = slots_.size() - 1;
    size_t i = e.h & mask;
    while (slots_[i].h != 0) i = (i + 1) & mask;
    slots_[i] = std::move(e);
  }
};

inline int next_memo_id() { static int n = 0; return n++; }
template <class V> int memo_id() { static const int id = next_memo_id(); return id; }
template <class V> Memo<V>& Store::memo() {
  size_t i = size_t(memo_id<V>());
  if (memos_.size() <= i) memos_.resize(i + 1);
  if (!memos_[i]) memos_[i].reset(new Memo<V>);
  return static_cast<Memo<V>&>(*memos_[i]);
}

// A view of stored states only — no `Wrap`, whose state points into a path the generated code holds —
// is memoised for the whole evaluation: a walk met again (the next round of a fixpoint, the next
// group of a loop) is a lookup, as the store's own operations are.  A view holding a path pointer is
// memoised per walk, since the same pointer can later hold another path.
template <class V> struct Pure : std::false_type {};
template <> struct Pure<Base> : std::true_type {};
template <class A, class B> struct Pure<Uni<A, B>> : std::bool_constant<Pure<A>::value && Pure<B>::value> {};
template <class A, class B> struct Pure<Int<A, B>> : std::bool_constant<Pure<A>::value && Pure<B>::value> {};
template <class A, class B> struct Pure<Sub<A, B>> : std::bool_constant<Pure<A>::value && Pure<B>::value> {};
template <class A, class B> struct Pure<Res<A, B>> : std::bool_constant<Pure<A>::value && Pure<B>::value> {};
template <class A, class B> struct Pure<Raf<A, B>> : std::bool_constant<Pure<A>::value && Pure<B>::value> {};
template <class A> struct Pure<Cat<A>> : Pure<A> {};
template <class V> struct Pure<UnionN<V>> : Pure<V> {};
template <class V> struct Pure<IntN<V>> : Pure<V> {};

S mat_lib(Store& st, Lib& L, int h);                  // --lib: intern OpenFst's result
void mat_check(Store& st, Lib& L, int h, S got);      // --crosscheck: compare with OpenFst's result

template <class V>
struct Mat {
  Store& st;
  Memo<V> local;
  Memo<V>& memo;
  std::vector<Edge> buf;                // children of every open state, back to back
  explicit Mat(Store& s) : st(s), memo(Pure<V>::value ? s.memo<V>() : local) {}
  S operator()(const V& v) {
    S b;
    if (v.base(b)) return b;
    if constexpr (std::is_same_v<V, Uni<Base, Base>>) return st.uni(v.a.s, v.b.s);
    else if constexpr (std::is_same_v<V, Int<Base, Base>>) return st.inter(v.a.s, v.b.s);
    else if constexpr (std::is_same_v<V, Sub<Base, Base>>) return st.sub(v.a.s, v.b.s);
    else if constexpr (std::is_same_v<V, Res<Base, Base>>) return st.restrict_(v.a.s, v.b.s);
    else if constexpr (std::is_same_v<V, Raf<Base, Base>>) return st.raff(v.a.s, v.b.s);
    else if constexpr (std::is_same_v<V, Wrap<Base>>) return st.wrap(v.a.s, v.p + v.i, v.n - v.i);
    else if constexpr (std::is_same_v<V, Cat<Base>>) return v.rest == kEmpty ? st.comp(v.a.s, v.b0) : st.uni(st.comp(v.a.s, v.b0), v.rest);
    else if constexpr (std::is_same_v<V, UnionN<Base>>) {
      std::vector<S> xs;
      xs.reserve(v.xs.size());
      for (const Base& x : v.xs) xs.push_back(x.s);
      return st.many(std::move(xs));
    } else if constexpr (std::is_same_v<V, IntN<Base>>) {
      std::vector<S> xs;
      for (const Base& x : v.xs) xs.push_back(x.s);
      return st.inter_all(xs.data(), xs.size());
    } else {
      uint64_t h = v.hash() | 1;
      if (memo.find(v, h, b)) return b;
      st.tick();
      size_t at = buf.size();
      for (typename V::It it(st, v); it.next();) {
        S c = (*this)(it.child);
        if (c != kEmpty) buf.push_back({it.label, c});
      }
      S r = st.make(v.final(st), buf.data() + at, buf.size() - at);
      buf.resize(at);
      memo.put(v, h, r);
      return r;
    }
  }
};

template <class V>
S mat(Store& st, const V& v) {
  if constexpr (IsBase<V>::value) {
    return v.s;
  } else {
    if (cfg.lib || cfg.crosscheck) {
      Lib L(st);
      int h = v.lib(L);
      if (cfg.lib) return mat_lib(st, L, h);
      S got = Mat<V>(st)(v);
      mat_check(st, L, h, got);
      return got;
    }
    return Mat<V>(st)(v);
  }
}

// ---- loops -----------------------------------------------------------------------------------------

// the groups of a stored space: `for (Arcs it(st, s); it.next();) { it.label; it.target; }`
struct Arcs {
  const Arc* p = nullptr;
  const Arc* e = nullptr;
  Label label = 0;
  S target = kEmpty;
  Arcs(Store& st, S s) { if (s != kEmpty) { p = st.arcs(s); e = p + st.narcs(s); } }
  bool next() {
    if (p == e) return false;
    label = p->ilabel;
    target = p->nextstate;
    ++p;
    return true;
  }
};

// the union of an Iteration's (or Fold's) group results; a body that wraps its result in its own head
// contributes one arc instead (heads arrive in ascending order, so those arcs are a state already)
class Acc {
  Store& st_;
  std::vector<S> parts_;
  std::vector<Edge> arcs_;

 public:
  explicit Acc(Store& st) : st_(st) {}
  void add(S s) { if (s != kEmpty) parts_.push_back(s); }
  void arc(Label h, S x) { if (x != kEmpty) arcs_.push_back({h, x}); }
  S done();
};

// whether a stored space has a group: a path of one label or more
inline bool has_groups(const Store& st, S s) { return s != kEmpty && st.narcs(s) > 0; }

// a test (Plan.scala's `test`): whether a stored space has a path of `k` labels or more — a search
// that stops at the first
inline bool has_depth(Store& st, S s, int k) {
  if (k <= 1) return has_groups(st, s);
  for (Arcs it(st, s); it.next();)
    if (has_depth(st, it.target, k - 1)) return true;
  return false;
}

// the same test of `s <| ls` (`keep`) or `s \| ls` for one-label paths `ls`: over `s`'s own arcs, those
// with (or without) a label of `ls`, so neither operation is computed
inline bool has_depth_in(Store& st, S s, int k, std::initializer_list<Label> ls, bool keep) {
  for (Arcs it(st, s); it.next();) {
    bool in = false;
    for (Label l : ls) in = in || l == it.label;
    if (in == keep && (k <= 1 || has_depth(st, it.target, k - 1))) return true;
  }
  return false;
}

// ---- one evaluation --------------------------------------------------------------------------------

struct Rt {
  Store st;
  std::vector<Path> refs;               // main's free path refs, by name
  std::vector<S> mens;                  // main's free space mentions, by name
  int depth = 0;
  void tick() { st.tick(); }
};

// entered by every routine call: bounds the depth of the generated code's recursion
struct Frame {
  Rt& rt;
  explicit Frame(Rt& r);
  ~Frame() { --rt.depth; }
};

// what an unbound name or an undefined routine is: an error when evaluation reaches it, as in `eval`
[[noreturn]] const Path& unbound_path(const char* name);
[[noreturn]] S unbound_space(const char* name);
[[noreturn]] S no_routine(const char* name);

// One compiled program: `init` builds its literal spaces in the evaluation's store (before the clock
// starts), `run` evaluates it; its inputs are bound by position (`R`, `M` in the data file).
struct Program {
  const char* key;
  void (*init)(Rt&);
  S (*run)(Rt&);
  int nrefs, nmens;
};

// The batch runner: `<binary> <data file> [options]`, see zippy_fst.cc.
int run_main(int argc, char** argv, const Program* programs, int n);

}  // namespace zf
