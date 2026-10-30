// The store of the C++ back-end and what compiled programs call out of line (see zippy_fst.h).
//
// The store is one OpenFst `VectorFst<StdArc>`, kept minimal by hash-consing: `make` is the only way a
// state comes to exist, and it returns the existing state with the same (finality, arcs) if there is
// one.  Generated code reads the arcs in place.  The operations here are the ones a view of stored
// states reduces to — union, intersection, subtraction, restriction, raffination, composition, the
// n-ary union of an Iteration's results — each a memoised product walk whose memo table plays the role
// of a BDD package's computed table, so work shared between materializations (the rounds of a
// fixpoint, the calls of a routine) is done once.
//
// OpenFst's own algorithms are the second implementation (`Lib`): with `--crosscheck` every
// materialization is also computed by Union/Intersect/Difference/Concat (+ RmEpsilon, Determinize,
// Minimize) on extracted copies and compared with `Equivalent`; with `--lib` those results are what
// evaluation uses.
#include "zippy_fst.h"

#include <pthread.h>

#include <chrono>
#include <cstdio>
#include <cstdlib>

#include "absl/container/flat_hash_map.h"
#include "openfst/lib/arcsort.h"
#include "openfst/lib/concat.h"
#include "openfst/lib/connect.h"
#include "openfst/lib/determinize.h"
#include "openfst/lib/difference.h"
#include "openfst/lib/equivalent.h"
#include "openfst/lib/intersect.h"
#include "openfst/lib/minimize.h"
#include "openfst/lib/rmepsilon.h"
#include "openfst/lib/union.h"
#include "openfst/lib/vector-fst.h"

namespace zf {

using FArc = fst::StdArc;
using Weight = FArc::Weight;
using VFst = fst::VectorFst<FArc>;

// generated code reads OpenFst's arcs through zf::Arc
static_assert(sizeof(Arc) == sizeof(FArc), "zf::Arc must be laid out as fst::StdArc");
static_assert(offsetof(Arc, ilabel) == offsetof(FArc, ilabel), "zf::Arc must be laid out as fst::StdArc");
static_assert(offsetof(Arc, nextstate) == offsetof(FArc, nextstate), "zf::Arc must be laid out as fst::StdArc");

Config cfg;

namespace {

int64_t now_ns() {
  return std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count();
}

inline uint64_t key2(S a, S b) { return (uint64_t(uint32_t(a)) << 32) | uint32_t(b); }

struct VecHash {
  size_t operator()(const std::vector<S>& v) const {
    uint64_t h = v.size();
    for (S s : v) h = mix(h ^ uint32_t(s)) + 0x9e3779b97f4a7c15ULL;
    return h;
  }
};

enum Op { kUnion, kInter, kSub, kRestrict, kRaff, kComp, kOps };

using Buf = std::vector<Edge>;

}  // namespace

struct Store::Impl {
  VFst f;                                // every space is a state of f
  absl::flat_hash_map<uint64_t, S> memo[kOps];
  absl::flat_hash_map<std::vector<S>, S, VecHash> many_memo;
};

Store::Store() : slots_(1 << 10, kEmpty), impl_(new Impl) { eps_ = make(true, nullptr, 0); }
Store::~Store() { delete impl_; }

void Store::check() {
  if (work_ > cfg.steps) throw Error{"budget", "steps"};
  if (now_ns() > deadline_) throw Error{"budget", "time"};
}

namespace {
uint64_t sig(bool final, const Edge* e, size_t n) {
  uint64_t h = final ? 0x51ed27 : 0x2545f491;
  for (size_t i = 0; i < n; ++i) h = mix(h ^ (uint64_t(uint32_t(e[i].l)) << 32 | uint32_t(e[i].t))) + i;
  return h;
}
}  // namespace

S Store::make(bool final, const Edge* e, size_t n) {
  if (!final && n == 0) return kEmpty;
  uint64_t h = sig(final, e, n);
  size_t mask = slots_.size() - 1;
  for (size_t i = h & mask;; i = (i + 1) & mask) {
    S s = slots_[i];
    if (s == kEmpty) break;
    if (hash_[s] != h || bool(fin_[s]) != final || narc_[s] != n) continue;
    const Arc* a = arcp_[s];
    size_t j = 0;
    while (j < n && a[j].ilabel == e[j].l && a[j].nextstate == e[j].t) ++j;
    if (j == n) return s;
  }
  if (int64_t(fin_.size()) >= cfg.max_states) throw Error{"budget", "store exceeds max states"};
  VFst& f = impl_->f;
  S s = f.AddState();
  if (final) f.SetFinal(s, Weight::One());
  if (n) f.ReserveArcs(s, n);
  for (size_t i = 0; i < n; ++i) f.AddArc(s, FArc(e[i].l, e[i].l, Weight::One(), e[i].t));
  fin_.push_back(final);
  {
    fst::ArcIteratorData<FArc> d;
    f.InitArcIterator(s, &d);
    arcp_.push_back(reinterpret_cast<const Arc*>(d.arcs));
    narc_.push_back(uint32_t(d.narcs));
  }
  hash_.push_back(h);
  cnt_.push_back(~uint64_t(0));
  if (2 * (++used_) > slots_.size()) rehash();
  else insert(s);
  return s;
}

void Store::insert(S s) {
  size_t mask = slots_.size() - 1;
  size_t i = hash_[s] & mask;
  while (slots_[i] != kEmpty) i = (i + 1) & mask;
  slots_[i] = s;
}

void Store::rehash() {
  slots_.assign(slots_.size() * 2, kEmpty);
  for (S s = 0; s < S(fin_.size()); ++s) insert(s);
}

// ---- memoised operations on stored states --------------------------------------------------------

S Store::uni(S a, S b) {
  if (a == b || b == kEmpty) return a;
  if (a == kEmpty) return b;
  if (a > b) std::swap(a, b);
  auto& m = impl_->memo[kUnion];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a); const Arc* y = arcs(b);
  size_t nx = narcs(a), ny = narcs(b);
  Buf out;
  out.reserve(nx + ny);
  size_t i = 0, j = 0;
  while (i < nx && j < ny) {
    Label lx = x[i].ilabel, ly = y[j].ilabel;
    if (lx < ly) out.push_back({lx, x[i++].nextstate});
    else if (ly < lx) out.push_back({ly, y[j++].nextstate});
    else { S t = uni(x[i].nextstate, y[j].nextstate); out.push_back({lx, t}); ++i; ++j; }
  }
  for (; i < nx; ++i) out.push_back({x[i].ilabel, x[i].nextstate});
  for (; j < ny; ++j) out.push_back({y[j].ilabel, y[j].nextstate});
  S r = make(fin(a) || fin(b), out.data(), out.size());
  m.emplace(k, r);
  return r;
}

S Store::inter(S a, S b) {
  if (a == b) return a;
  if (a == kEmpty || b == kEmpty) return kEmpty;
  if (a > b) std::swap(a, b);
  auto& m = impl_->memo[kInter];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a); const Arc* y = arcs(b);
  size_t nx = narcs(a), ny = narcs(b);
  Buf out;
  size_t i = 0, j = 0;
  while (i < nx && j < ny) {
    Label lx = x[i].ilabel, ly = y[j].ilabel;
    if (lx < ly) ++i;
    else if (ly < lx) ++j;
    else {
      S t = inter(x[i].nextstate, y[j].nextstate);
      if (t != kEmpty) out.push_back({lx, t});
      ++i; ++j;
    }
  }
  S r = make(fin(a) && fin(b), out.data(), out.size());
  m.emplace(k, r);
  return r;
}

S Store::sub(S a, S b) {
  if (a == b || a == kEmpty) return kEmpty;
  if (b == kEmpty) return a;
  auto& m = impl_->memo[kSub];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a); const Arc* y = arcs(b);
  size_t nx = narcs(a), ny = narcs(b);
  Buf out;
  out.reserve(nx);
  size_t j = 0;
  for (size_t i = 0; i < nx; ++i) {
    Label l = x[i].ilabel;
    while (j < ny && y[j].ilabel < l) ++j;
    if (j < ny && y[j].ilabel == l) {
      S t = sub(x[i].nextstate, y[j].nextstate);
      if (t != kEmpty) out.push_back({l, t});
    } else {
      out.push_back({l, x[i].nextstate});
    }
  }
  S r = make(fin(a) && !fin(b), out.data(), out.size());
  m.emplace(k, r);
  return r;
}

S Store::restrict_(S a, S b) {
  if (a == kEmpty || b == kEmpty) return kEmpty;
  if (fin(b)) return a;
  auto& m = impl_->memo[kRestrict];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a); const Arc* y = arcs(b);
  size_t nx = narcs(a), ny = narcs(b);
  Buf out;
  size_t i = 0, j = 0;
  while (i < nx && j < ny) {
    Label lx = x[i].ilabel, ly = y[j].ilabel;
    if (lx < ly) ++i;
    else if (ly < lx) ++j;
    else {
      S t = restrict_(x[i].nextstate, y[j].nextstate);
      if (t != kEmpty) out.push_back({lx, t});
      ++i; ++j;
    }
  }
  S r = make(false, out.data(), out.size());
  m.emplace(k, r);
  return r;
}

S Store::raff(S a, S b) {
  if (a == kEmpty) return kEmpty;
  if (b == kEmpty) return a;
  if (fin(b)) return kEmpty;
  auto& m = impl_->memo[kRaff];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a); const Arc* y = arcs(b);
  size_t nx = narcs(a), ny = narcs(b);
  Buf out;
  out.reserve(nx);
  size_t j = 0;
  for (size_t i = 0; i < nx; ++i) {
    Label l = x[i].ilabel;
    while (j < ny && y[j].ilabel < l) ++j;
    if (j < ny && y[j].ilabel == l) {
      S t = raff(x[i].nextstate, y[j].nextstate);
      if (t != kEmpty) out.push_back({l, t});
    } else {
      out.push_back({l, x[i].nextstate});
    }
  }
  S r = make(fin(a), out.data(), out.size());
  m.emplace(k, r);
  return r;
}

S Store::comp(S a, S b) {
  if (a == kEmpty || b == kEmpty) return kEmpty;
  if (b == eps_) return a;
  if (a == eps_) return b;
  auto& m = impl_->memo[kComp];
  uint64_t k = key2(a, b);
  if (auto it = m.find(k); it != m.end()) return it->second;
  tick();
  const Arc* x = arcs(a);
  size_t nx = narcs(a);
  Buf out;
  out.reserve(nx);
  for (size_t i = 0; i < nx; ++i) out.push_back({x[i].ilabel, x[i].nextstate});
  for (auto& e : out) e.t = comp(e.t, b);
  S core = make(false, out.data(), out.size());
  S r = fin(a) ? uni(core, b) : core;
  m.emplace(k, r);
  return r;
}

S Store::many(std::vector<S> v) {
  v.erase(std::remove(v.begin(), v.end(), kEmpty), v.end());
  // a few operands: canonical (sorted, distinct) and memoised; many — an Iteration's groups — are
  // merged as they come, since sorting and hashing the operand list would cost more than it saves
  bool small = v.size() <= 16;
  if (small) {
    std::sort(v.begin(), v.end());
    v.erase(std::unique(v.begin(), v.end()), v.end());
  }
  if (v.empty()) return kEmpty;
  if (v.size() == 1) return v[0];
  if (v.size() == 2) return uni(v[0], v[1]);
  if (small)
    if (auto it = impl_->many_memo.find(v); it != impl_->many_memo.end()) return it->second;
  tick();
  std::vector<Edge> all;
  size_t total = 0;
  for (S s : v) total += narcs(s);
  all.reserve(total);
  bool final = false;
  for (S s : v) {
    final |= fin(s);
    const Arc* x = arcs(s);
    for (size_t i = 0, n = narcs(s); i < n; ++i) all.push_back({x[i].ilabel, x[i].nextstate});
  }
  // group the edges by label: often sorted already (an Iteration's results begin with their own
  // heads, in order); otherwise labels are small dense ints and a counting sort keeps it linear
  auto by_label = [](const Edge& p, const Edge& q) { return p.l < q.l; };
  if (!std::is_sorted(all.begin(), all.end(), by_label)) {
    Label hi = 0;
    for (const Edge& e : all) hi = std::max(hi, e.l);
    if (size_t(hi) <= 4 * all.size() + 1024) {
      std::vector<uint32_t> at(size_t(hi) + 2, 0);
      for (const Edge& e : all) ++at[size_t(e.l) + 1];
      for (size_t l = 1; l < at.size(); ++l) at[l] += at[l - 1];
      std::vector<Edge> sorted(all.size());
      for (const Edge& e : all) sorted[at[size_t(e.l)]++] = e;
      all.swap(sorted);
    } else {
      std::stable_sort(all.begin(), all.end(), by_label);
    }
  }
  Buf out;
  for (size_t i = 0; i < all.size();) {
    size_t j = i + 1;
    while (j < all.size() && all[j].l == all[i].l) ++j;
    if (j == i + 1) {
      out.push_back(all[i]);
    } else {
      std::vector<S> ts;
      ts.reserve(j - i);
      for (size_t q = i; q < j; ++q) ts.push_back(all[q].t);
      out.push_back({all[i].l, many(std::move(ts))});
    }
    i = j;
  }
  S r = make(final, out.data(), out.size());
  if (small) impl_->many_memo.emplace(std::move(v), r);
  return r;
}

S Store::inter_all(const S* v, size_t n) {
  if (n == 0) return kEmpty;
  S r = v[0];
  for (size_t i = 1; i < n && r != kEmpty; ++i) r = inter(r, v[i]);
  return r;
}

S Store::wrap(S a, const Label* p, size_t n) {
  if (a == kEmpty) return kEmpty;
  for (size_t i = n; i-- > 0;) {
    Edge e{p[i], a};
    a = make(false, &e, 1);
  }
  return a;
}

S Store::build(const std::vector<Path>& ps, size_t lo, size_t hi, size_t d) {
  if (lo >= hi) return kEmpty;
  bool final = false;
  if (ps[lo].size() == d) { final = true; ++lo; }
  Buf out;
  while (lo < hi) {
    Label l = ps[lo][d];
    size_t j = lo + 1;
    while (j < hi && ps[j][d] == l) ++j;
    out.push_back({l, build(ps, lo, j, d + 1)});
    lo = j;
  }
  return make(final, out.data(), out.size());
}

uint64_t Store::count(S s) {
  if (s == kEmpty) return 0;
  if (cnt_[s] != ~uint64_t(0)) return cnt_[s];
  uint64_t c = fin(s);
  const Arc* x = arcs(s);
  for (size_t i = 0, n = narcs(s); i < n; ++i) c = std::min<uint64_t>(c + count(x[i].nextstate), uint64_t(1) << 62);
  return cnt_[s] = c;
}

// the paths of s whose canonical rank is in [from, until), 0 <= from < until <= count(s)
S Store::slice(S s, uint64_t from, uint64_t until) {
  if (from == 0 && until == count(s)) return s;
  tick();
  bool final = fin(s) && from == 0;
  uint64_t off = fin(s);
  const Arc* x = arcs(s);
  Buf out;
  for (size_t i = 0, n = narcs(s); i < n && off < until; ++i) {
    uint64_t c = count(x[i].nextstate);
    uint64_t lo = std::max(from, off), hi = std::min(until, off + c);
    if (lo < hi) out.push_back({x[i].ilabel, slice(x[i].nextstate, lo - off, hi - off)});
    off += c;
  }
  return make(final, out.data(), out.size());
}

S Store::range(S a, int lo, int hi) {
  tick();
  // RangeBounds.normalize, MORKL.scala, with the space's size as an Int (as `v.size` is there)
  int64_t size = int64_t(std::min<uint64_t>(count(a), INT32_MAX));
  auto lower = [&](int64_t b) { return b == 0 ? 0 : b > 0 ? b - 1 : size + b; };
  auto upper = [&](int64_t b) { return b == 0 ? size : (lo == 0 && b > 0) ? b : b > 0 ? b - 1 : size + b; };
  int64_t from = std::min(std::max<int64_t>(lower(lo), 0), size);
  int64_t until = std::min(std::max<int64_t>(upper(hi), 0), size);
  if (until <= from) return kEmpty;
  if (from == 0 && until == size) return a;
  return slice(a, uint64_t(from), uint64_t(until));
}

// ---- OpenFst's algorithms: the second implementation ---------------------------------------------

struct Lib::Impl {
  std::vector<VFst> fs;
  int put(VFst g) { fs.push_back(std::move(g)); return int(fs.size()) - 1; }
};

Lib::Lib(Store& st) : st_(st), impl_(new Impl) {}
Lib::~Lib() { delete impl_; }

namespace {

// a standalone copy of the automaton under `root`
VFst extract(const Store& st, S root) {
  VFst g;
  if (root == kEmpty) { g.SetStart(g.AddState()); return g; }
  absl::flat_hash_map<S, int> id;
  std::vector<S> order{root};
  id[root] = g.AddState();
  for (size_t q = 0; q < order.size(); ++q) {
    const Arc* x = st.arcs(order[q]);
    for (size_t i = 0, n = st.narcs(order[q]); i < n; ++i)
      if (id.emplace(x[i].nextstate, 0).second) { id[x[i].nextstate] = g.AddState(); order.push_back(x[i].nextstate); }
  }
  for (S s : order) {
    int gs = id[s];
    if (st.fin(s)) g.SetFinal(gs, Weight::One());
    const Arc* x = st.arcs(s);
    for (size_t i = 0, n = st.narcs(s); i < n; ++i) g.AddArc(gs, FArc(x[i].ilabel, x[i].ilabel, Weight::One(), id[x[i].nextstate]));
  }
  g.SetStart(0);
  fst::ArcSort(&g, fst::ILabelCompare<FArc>());
  return g;
}

VFst dfa(VFst g) {
  fst::RmEpsilon(&g);
  VFst d;
  fst::Determinize(g, &d);
  fst::Minimize(&d);
  fst::ArcSort(&d, fst::ILabelCompare<FArc>());
  return d;
}

// Σ*: one final state looping on every label the operand uses
VFst sigma_star(const VFst& like) {
  std::vector<Label> ls;
  for (fst::StateIterator<VFst> si(like); !si.Done(); si.Next())
    for (fst::ArcIterator<VFst> it(like, si.Value()); !it.Done(); it.Next()) ls.push_back(it.Value().ilabel);
  std::sort(ls.begin(), ls.end());
  ls.erase(std::unique(ls.begin(), ls.end()), ls.end());
  VFst g;
  g.SetStart(g.AddState());
  g.SetFinal(0, Weight::One());
  for (Label l : ls) g.AddArc(0, FArc(l, l, Weight::One(), 0));
  return g;
}

VFst connected(VFst g) { fst::Connect(&g); fst::ArcSort(&g, fst::ILabelCompare<FArc>()); return g; }

}  // namespace

int Lib::base(S s) { return impl_->put(extract(st_, s)); }
int Lib::none() { VFst g; g.SetStart(g.AddState()); return impl_->put(std::move(g)); }
int Lib::uni(int a, int b) { VFst A = impl_->fs[a]; fst::Union(&A, impl_->fs[b]); return impl_->put(dfa(std::move(A))); }
int Lib::inter(int a, int b) { VFst C; fst::Intersect(impl_->fs[a], impl_->fs[b], &C); return impl_->put(connected(std::move(C))); }
int Lib::sub(int a, int b) { VFst C; fst::Difference(impl_->fs[a], impl_->fs[b], &C); return impl_->put(connected(std::move(C))); }
int Lib::concat(int a, int b) { VFst A = impl_->fs[a]; fst::Concat(&A, impl_->fs[b]); return impl_->put(dfa(std::move(A))); }
int Lib::restrict_(int a, int b) {
  const VFst& A = impl_->fs[a];
  VFst Bs = impl_->fs[b];
  fst::Concat(&Bs, sigma_star(A));
  VFst C;
  fst::Intersect(A, dfa(std::move(Bs)), &C);
  return impl_->put(connected(std::move(C)));
}
int Lib::raff(int a, int b) {
  const VFst& A = impl_->fs[a];
  VFst Bs = impl_->fs[b];
  fst::Concat(&Bs, sigma_star(A));
  VFst C;
  fst::Difference(A, dfa(std::move(Bs)), &C);
  return impl_->put(connected(std::move(C)));
}
int Lib::prefix(const Label* p, size_t n, int a) {
  VFst P;
  P.SetStart(P.AddState());
  for (size_t i = 0; i < n; ++i) { int s = P.AddState(); P.AddArc(s - 1, FArc(p[i], p[i], Weight::One(), s)); }
  P.SetFinal(P.NumStates() - 1, Weight::One());
  fst::Concat(&P, impl_->fs[a]);
  return impl_->put(dfa(std::move(P)));
}

// a deterministic, epsilon-free acceptor interned into the store
S Lib::intern(int h) {
  const VFst& g = impl_->fs[h];
  if (g.Start() == fst::kNoStateId) return kEmpty;
  std::vector<S> done(g.NumStates(), -2);
  std::vector<uint8_t> on(g.NumStates(), 0);
  auto rec = [&](auto&& self, int s) -> S {
    if (done[s] != -2) return done[s];
    if (on[s]) throw Error{"crosscheck", "OpenFst result is cyclic"};
    on[s] = 1;
    std::vector<Edge> es;
    for (fst::ArcIterator<VFst> it(g, s); !it.Done(); it.Next()) {
      const FArc& a = it.Value();
      if (a.ilabel == 0 || a.ilabel != a.olabel) throw Error{"crosscheck", "OpenFst result is not an epsilon-free acceptor"};
      S t = self(self, a.nextstate);
      if (t != kEmpty) es.push_back({a.ilabel, t});
    }
    std::sort(es.begin(), es.end(), [](const Edge& p, const Edge& q) { return p.l < q.l; });
    for (size_t i = 1; i < es.size(); ++i)
      if (es[i].l == es[i - 1].l) throw Error{"crosscheck", "OpenFst result is not deterministic"};
    on[s] = 0;
    return done[s] = st_.make(g.Final(s) != Weight::Zero(), es.data(), es.size());
  };
  return rec(rec, g.Start());
}

bool Lib::same(int h, S s) {
  bool err = false;
  bool eq = fst::Equivalent(dfa(impl_->fs[h]), extract(st_, s), fst::kDelta, &err);
  return eq && !err;
}

S mat_lib(Store& st, Lib& L, int h) { (void)st; return L.intern(h); }

void mat_check(Store& st, Lib& L, int h, S got) {
  (void)st;
  if (!L.same(h, got)) throw Error{"crosscheck", "a materialization disagrees with OpenFst's algorithms"};
}

S Acc::done() {
  if (!arcs_.empty()) parts_.push_back(st_.make(false, arcs_.data(), arcs_.size()));
  if (cfg.lib || cfg.crosscheck) {
    Lib L(st_);
    int h = L.none();
    for (S s : parts_) h = L.uni(h, L.base(s));
    if (cfg.lib) return L.intern(h);
    S got = st_.many(parts_);
    mat_check(st_, L, h, got);
    return got;
  }
  return st_.many(std::move(parts_));
}

// ---- one evaluation ------------------------------------------------------------------------------

// The table of tabled Iteration bodies and routine calls: keys of any length stored back to back in
// one arena, open addressing over (hash, offset, length) — no allocation per entry.
struct Rt::Table {
  struct Slot { uint64_t h; uint32_t off, len; S r; };
  std::vector<int32_t> arena;
  std::vector<Slot> slots = std::vector<Slot>(1 << 10, Slot{0, 0, 0, kEmpty});
  size_t used = 0;

  static uint64_t hash(const Key& k) {
    uint64_t h = 0x9e3779b97f4a7c15ULL ^ k.size();
    for (uint32_t i = 0; i < k.size(); ++i) h = mix(h ^ uint32_t(k[i])) + i;
    return h | 1;                                        // 0 marks a free slot
  }
  void place(const Slot& e) {
    size_t mask = slots.size() - 1;
    size_t i = e.h & mask;
    while (slots[i].h != 0) i = (i + 1) & mask;
    slots[i] = e;
  }
  bool find(const Key& k, uint64_t h, S& out) const {
    size_t mask = slots.size() - 1;
    for (size_t i = h & mask; slots[i].h != 0; i = (i + 1) & mask) {
      const Slot& e = slots[i];
      if (e.h == h && e.len == k.size() && std::equal(k.begin(), k.end(), arena.begin() + e.off)) { out = e.r; return true; }
    }
    return false;
  }
  void put(const Key& k, uint64_t h, S r) {
    Slot e{h, uint32_t(arena.size()), uint32_t(k.size()), r};
    arena.insert(arena.end(), k.begin(), k.end());
    if (2 * (++used) > slots.size()) {
      std::vector<Slot> old(slots.size() * 2, Slot{0, 0, 0, kEmpty});
      old.swap(slots);
      for (const Slot& o : old) if (o.h != 0) place(o);
    }
    place(e);
  }
};

Rt::Rt() : table(new Table) {}
Rt::~Rt() { delete table; }

bool Rt::look(const Key& k, S& out) { return cfg.memo && table->find(k, Table::hash(k), out); }
void Rt::keep(const Key& k, S r) { if (cfg.memo) table->put(k, Table::hash(k), r); }

Frame::Frame(Rt& r) : rt(r) {
  if (++rt.depth > cfg.max_depth) { --rt.depth; throw Error{"stack", "routine call depth"}; }
  rt.tick();
}

const Path& unbound_path(const char* name) { throw Error{"unbound", std::string("path ref ") + name + " not resolved"}; }
S unbound_space(const char* name) { throw Error{"unbound", std::string("space mention ") + name + " not resolved"}; }
S no_routine(const char* name) { throw Error{"routine", std::string("routine ") + name + " not defined"}; }

// ---- the batch runner ----------------------------------------------------------------------------
//
// `<binary> <data> [--crosscheck] [--lib] [--no-memo] [--millis N] [--steps N] [--states N] [--depth N]
//                  [--after ID] [--counts]`
//
// The data file is a sequence of cases:
//   C <id> <program> <reps>
//   K <n> <labels…>          one per path constant, in order
//   L <m>                    one per literal space, followed by m lines `<n> <labels…>` in canonical order
//   R <n> <labels…>          one per free path ref of main
//   M <m>                    one per free space mention of main, followed by m path lines
//   E
// For each case the runner prints `S <id>` (flushed) before evaluating, then either
//   C <id> ok <paths> <best ns> <first ns> <states>   followed by the paths, one per line (unless --counts)
//   C <id> err <kind> <message>
// Each repetition evaluates in a fresh store; inputs are built before the clock starts.

namespace {

struct Reader {
  const char* p;
  const char* end;
  void ws() { while (p < end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')) ++p; }
  bool done() { ws(); return p >= end; }
  char tag() { ws(); if (p >= end) throw Error{"input", "truncated data"}; return *p++; }
  int64_t num() {
    ws();
    bool neg = false;
    if (p < end && *p == '-') { neg = true; ++p; }
    if (p >= end || *p < '0' || *p > '9') throw Error{"input", "number expected"};
    int64_t v = 0;
    while (p < end && *p >= '0' && *p <= '9') v = v * 10 + (*p++ - '0');
    return neg ? -v : v;
  }
  Path path() {
    int64_t n = num();
    Path r;
    r.reserve(uint32_t(n));
    for (int64_t i = 0; i < n; ++i) r.push_back(Label(num()));
    return r;
  }
  std::vector<Path> paths() {
    int64_t m = num();
    std::vector<Path> r;
    r.reserve(size_t(m));
    for (int64_t i = 0; i < m; ++i) r.push_back(path());
    return r;
  }
};

struct CaseIn {
  int64_t id = 0, prog = 0, reps = 1;
  std::vector<Path> consts, refs;
  std::vector<std::vector<Path>> lits, mens;
};

struct Args {
  int argc;
  char** argv;
  const Program* programs;
  int n;
  int rc = 0;
};

void* run_all(void* vp) {
  Args& a = *static_cast<Args*>(vp);
  std::string data_path;
  int64_t after = -1;
  bool counts = false;
  for (int i = 1; i < a.argc; ++i) {
    std::string o = a.argv[i];
    auto val = [&]() -> int64_t { return std::atoll(a.argv[++i]); };
    if (o == "--crosscheck") cfg.crosscheck = true;
    else if (o == "--lib") cfg.lib = true;
    else if (o == "--no-memo") cfg.memo = false;
    else if (o == "--millis") cfg.millis = val();
    else if (o == "--steps") cfg.steps = val();
    else if (o == "--states") cfg.max_states = val();
    else if (o == "--depth") cfg.max_depth = int(val());
    else if (o == "--after") after = val();
    else if (o == "--counts") counts = true;
    else data_path = o;
  }
  FILE* in = std::fopen(data_path.c_str(), "rb");
  if (!in) { std::fprintf(stderr, "cannot open %s\n", data_path.c_str()); a.rc = 2; return nullptr; }
  std::string buf;
  {
    char chunk[1 << 16];
    size_t k;
    while ((k = std::fread(chunk, 1, sizeof chunk, in)) > 0) buf.append(chunk, k);
    std::fclose(in);
  }
  Reader r{buf.data(), buf.data() + buf.size()};
  std::string out;
  out.reserve(1 << 20);
  auto flush = [&]() { std::fwrite(out.data(), 1, out.size(), stdout); std::fflush(stdout); out.clear(); };
  while (!r.done()) {
    CaseIn c;
    try {
      if (r.tag() != 'C') throw Error{"input", "case expected"};
      c.id = r.num(); c.prog = r.num(); c.reps = std::max<int64_t>(1, r.num());
      for (char t; (t = r.tag()) != 'E';) {
        if (t == 'K') c.consts.push_back(r.path());
        else if (t == 'R') c.refs.push_back(r.path());
        else if (t == 'L') c.lits.push_back(r.paths());
        else if (t == 'M') c.mens.push_back(r.paths());
        else throw Error{"input", std::string("unknown tag ") + t};
      }
    } catch (const Error& e) {
      std::fprintf(stderr, "bad data: %s\n", e.what.c_str());
      a.rc = 2;
      return nullptr;
    }
    if (c.id <= after) continue;
    out += "S " + std::to_string(c.id) + "\n";
    flush();
    try {
      if (c.prog < 0 || c.prog >= a.n) throw Error{"input", "no such program"};
      const Program& pg = a.programs[c.prog];
      if (int(c.consts.size()) != pg.nconsts || int(c.lits.size()) != pg.nlits ||
          int(c.refs.size()) != pg.nrefs || int(c.mens.size()) != pg.nmens)
        throw Error{"input", "inputs do not match the program"};
      int64_t best = INT64_MAX, first = 0;
      std::unique_ptr<Rt> rt;
      S res = kEmpty;
      for (int64_t rep = 0; rep < c.reps; ++rep) {
        rt = std::make_unique<Rt>();
        rt->consts = c.consts;
        rt->refs = c.refs;
        for (auto& ps : c.lits) rt->lits.push_back(rt->st.build(ps, 0, ps.size(), 0));
        for (auto& ps : c.mens) rt->mens.push_back(rt->st.build(ps, 0, ps.size(), 0));
        int64_t t0 = now_ns();
        rt->st.start(t0 + cfg.millis * 1'000'000);
        res = pg.run(*rt);
        int64_t dt = now_ns() - t0;
        if (rep == 0) first = dt;
        best = std::min(best, dt);
      }
      uint64_t n = rt->st.count(res);
      out += "C " + std::to_string(c.id) + " ok " + std::to_string(n) + " " + std::to_string(best) + " " +
             std::to_string(first) + " " + std::to_string(rt->st.size()) + "\n";
      if (!counts) {
        rt->st.paths(res, [&](const Path& p) {
          out += std::to_string(p.size());
          for (Label l : p) { out += ' '; out += std::to_string(l); }
          out += '\n';
          if (out.size() > (1 << 22)) flush();
        });
      }
    } catch (const Error& e) {
      std::string w = e.what;
      std::replace(w.begin(), w.end(), '\n', ' ');
      out += "C " + std::to_string(c.id) + " err " + e.kind + " " + w + "\n";
    } catch (const std::bad_alloc&) {
      out += "C " + std::to_string(c.id) + " err budget memory\n";
    }
    flush();
  }
  flush();
  return nullptr;
}

}  // namespace

int run_main(int argc, char** argv, const Program* programs, int n) {
  // evaluation runs on a thread with a large stack: routines recurse natively, and materialization
  // recurses once per path item
  Args a{argc, argv, programs, n};
  pthread_attr_t attr;
  pthread_attr_init(&attr);
  pthread_attr_setstacksize(&attr, size_t(4) << 30);
  pthread_t t;
  if (pthread_create(&t, &attr, run_all, &a) != 0) { run_all(&a); return a.rc; }
  pthread_join(t, nullptr);
  return a.rc;
}

}  // namespace zf
