// The store and the native operations of the C++ back-end (see zippy_fst.h for the representation).
//
// Every operation is a memoised walk over the minimal automaton that builds its result bottom-up
// through `make`, the store's unique table, so a result is minimal the moment it exists and is never
// re-minimised.  Binary operations merge sorted arc lists, as a product construction on two DFAs
// does; their memo tables play the role of a BDD package's computed table, so work shared between
// sub-spaces — or between the rounds of a fixpoint — is done once.
//
// OpenFst's own algorithms are the second implementation: with `--crosscheck` every binary operation
// is also computed by Union/Intersect/Difference/Concat (+ RmEpsilon, Determinize, Minimize) on
// extracted copies and compared with `Equivalent`; with `--lib` those results are what evaluation
// uses (interned back into the store), which is what the benchmark's `openfst-lib` column measures.
#include "zippy_fst.h"

#include <pthread.h>

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <new>

#include "absl/container/flat_hash_map.h"
#include "absl/container/inlined_vector.h"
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

using Arc = fst::StdArc;
using Weight = Arc::Weight;
using VFst = fst::VectorFst<Arc>;

namespace {

struct Config {
  bool crosscheck = false;
  bool lib = false;
  bool memo = true;                     // table Iteration bodies and routine calls
  int64_t steps = 2'000'000'000;        // operation steps per evaluation
  int64_t millis = 20'000;              // wall clock per evaluation
  int64_t max_states = 400'000'000;     // store size per evaluation
  int max_depth = 1'000'000;            // routine-call depth
};
Config cfg;

int64_t now_ns() {
  return std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count();
}

struct Edge {
  Label l;
  S t;
};
using Buf = absl::InlinedVector<Edge, 8>;

inline uint64_t key2(S a, S b) { return (uint64_t(uint32_t(a)) << 32) | uint32_t(b); }
inline uint64_t mix(uint64_t h) {
  h ^= h >> 33; h *= 0xff51afd7ed558ccdULL; h ^= h >> 33; h *= 0xc4ceb9fe1a85ec53ULL; h ^= h >> 33;
  return h;
}

struct VecHash {
  size_t operator()(const std::vector<S>& v) const {
    uint64_t h = v.size();
    for (S s : v) h = mix(h ^ uint32_t(s)) + 0x9e3779b97f4a7c15ULL;
    return h;
  }
};

enum Op { kUnion, kInter, kSub, kRestrict, kRaff, kComp, kOps };

// The table of tabled Iteration bodies and routine calls: keys of any length stored back to back in
// one arena, open addressing over (hash, offset, length) — no allocation per entry.
class Table {
  struct Slot { uint64_t h; uint32_t off, len; S r; };
  std::vector<S> arena_;
  std::vector<Slot> slots_ = std::vector<Slot>(1 << 10, Slot{0, 0, 0, kEmpty});
  size_t used_ = 0;

  static uint64_t hash(const S* k, size_t n) {
    uint64_t h = 0x9e3779b97f4a7c15ULL ^ n;
    for (size_t i = 0; i < n; ++i) h = mix(h ^ uint32_t(k[i])) + i;
    return h | 1;                                      // 0 marks a free slot
  }
  void place(const Slot& e) {
    size_t mask = slots_.size() - 1;
    size_t i = e.h & mask;
    while (slots_[i].h != 0) i = (i + 1) & mask;
    slots_[i] = e;
  }

 public:
  // the hash of `k`, for a `find` and the `put` that may follow it
  static uint64_t of(const std::vector<S>& k) { return hash(k.data(), k.size()); }
  bool find(const std::vector<S>& k, uint64_t h, S& out) const {
    size_t mask = slots_.size() - 1;
    for (size_t i = h & mask; slots_[i].h != 0; i = (i + 1) & mask) {
      const Slot& e = slots_[i];
      if (e.h == h && e.len == k.size() && std::equal(k.begin(), k.end(), arena_.begin() + e.off)) { out = e.r; return true; }
    }
    return false;
  }
  void put(const std::vector<S>& k, uint64_t h, S r) {
    Slot e{h, uint32_t(arena_.size()), uint32_t(k.size()), r};
    arena_.insert(arena_.end(), k.begin(), k.end());
    if (2 * (++used_) > slots_.size()) {
      std::vector<Slot> old(slots_.size() * 2, Slot{0, 0, 0, kEmpty});
      old.swap(slots_);
      for (const Slot& o : old) if (o.h != 0) place(o);
    }
    place(e);
  }
};
const char* kOpName[] = {"union", "intersection", "subtraction", "restriction", "raffination", "composition"};

}  // namespace

class Store {
 public:
  VFst f;                                // every space is a state of f
  std::vector<uint8_t> fin;              // finality, mirrored for the hot paths
  std::vector<const Arc*> arcp;          // each state's arcs, as OpenFst holds them (never moved: a
  std::vector<uint32_t> narc;            // state's arcs are written once, when it is made)
  std::vector<uint64_t> hash;            // each state's signature hash
  std::vector<uint64_t> cnt;             // number of paths, computed on demand (Range)
  static constexpr uint64_t kUnknown = ~uint64_t(0);
  std::vector<S> slots;                  // the unique table: open addressing over state ids
  size_t used = 0;
  absl::flat_hash_map<uint64_t, S> memo[kOps];
  absl::flat_hash_map<std::vector<S>, S, VecHash> many_memo;
  Table table;                                               // tabled bodies and calls
  std::vector<std::pair<std::vector<S>, uint64_t>> pending;  // keys of the calls in progress
  int64_t work = 0, budget_steps = 0, deadline = 0;
  S eps;                                 // {ε}

  Store() : slots(1 << 10, kEmpty) {
    eps = make(true, nullptr, 0);
  }

  // ---- representation --------------------------------------------------------------------------

  struct Arcs {
    const Arc* a;
    size_t n;
  };
  Arcs arcs(S s) const { return {arcp[s], narc[s]}; }
  S child(S s, Label l) const {
    Arcs x = arcs(s);
    const Arc* lo = std::lower_bound(x.a, x.a + x.n, l, [](const Arc& a, Label v) { return a.ilabel < v; });
    return lo != x.a + x.n && lo->ilabel == l ? lo->nextstate : kEmpty;
  }

  static uint64_t sig(bool final, const Edge* e, size_t n) {
    uint64_t h = final ? 0x51ed27 : 0x2545f491;
    for (size_t i = 0; i < n; ++i) h = mix(h ^ (uint64_t(uint32_t(e[i].l)) << 32 | uint32_t(e[i].t))) + i;
    return h;
  }
  bool same(S s, bool final, const Edge* e, size_t n) const {
    if (bool(fin[s]) != final) return false;
    Arcs x = arcs(s);
    if (x.n != n) return false;
    for (size_t i = 0; i < n; ++i)
      if (x.a[i].ilabel != e[i].l || x.a[i].nextstate != e[i].t) return false;
    return true;
  }

  // THE ONLY WAY A STATE IS MADE: arcs sorted by label, targets non-empty.  Unique by signature, so
  // the store stays minimal and equal spaces are equal ids.
  S make(bool final, const Edge* e, size_t n) {
    if (!final && n == 0) return kEmpty;
    uint64_t h = sig(final, e, n);
    size_t mask = slots.size() - 1;
    for (size_t i = h & mask;; i = (i + 1) & mask) {
      S s = slots[i];
      if (s == kEmpty) break;
      if (hash[s] == h && same(s, final, e, n)) return s;
    }
    if (int64_t(fin.size()) >= cfg.max_states) throw Error{"budget", "store exceeds max states"};
    S s = f.AddState();
    if (final) f.SetFinal(s, Weight::One());
    if (n) f.ReserveArcs(s, n);
    for (size_t i = 0; i < n; ++i) f.AddArc(s, Arc(e[i].l, e[i].l, Weight::One(), e[i].t));
    fin.push_back(final);
    {
      fst::ArcIteratorData<Arc> d;
      f.InitArcIterator(s, &d);
      arcp.push_back(d.arcs);
      narc.push_back(uint32_t(d.narcs));
    }
    hash.push_back(h);
    cnt.push_back(kUnknown);
    if (2 * (++used) > slots.size()) rehash();
    insert(s);
    return s;
  }
  S make(bool final, const Buf& b) { return make(final, b.data(), b.size()); }
  void insert(S s) {
    size_t mask = slots.size() - 1;
    size_t i = hash[s] & mask;
    while (slots[i] != kEmpty) i = (i + 1) & mask;
    slots[i] = s;
  }
  void rehash() {
    slots.assign(slots.size() * 2, kEmpty);
    for (S s = 0; s < S(fin.size()); ++s) insert(s);
  }

  void step() {
    if ((++work & 0xfff) == 0 && (work > budget_steps || now_ns() > deadline))
      throw Error{"budget", work > budget_steps ? "steps" : "time"};
  }

  // ---- binary operations -----------------------------------------------------------------------

  S uni(S a, S b) {
    if (a == b || b == kEmpty) return a;
    if (a == kEmpty) return b;
    if (a > b) std::swap(a, b);
    auto& m = memo[kUnion];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a), y = arcs(b);
    Buf out;
    size_t i = 0, j = 0;
    while (i < x.n && j < y.n) {
      Label lx = x.a[i].ilabel, ly = y.a[j].ilabel;
      if (lx < ly) out.push_back({lx, x.a[i++].nextstate});
      else if (ly < lx) out.push_back({ly, y.a[j++].nextstate});
      else { out.push_back({lx, uni(x.a[i].nextstate, y.a[j].nextstate)}); ++i; ++j; }
    }
    for (; i < x.n; ++i) out.push_back({x.a[i].ilabel, x.a[i].nextstate});
    for (; j < y.n; ++j) out.push_back({y.a[j].ilabel, y.a[j].nextstate});
    S r = make(fin[a] || fin[b], out);
    m.emplace(k, r);
    return r;
  }

  S inter(S a, S b) {
    if (a == b) return a;
    if (a == kEmpty || b == kEmpty) return kEmpty;
    if (a > b) std::swap(a, b);
    auto& m = memo[kInter];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a), y = arcs(b);
    Buf out;
    size_t i = 0, j = 0;
    while (i < x.n && j < y.n) {
      Label lx = x.a[i].ilabel, ly = y.a[j].ilabel;
      if (lx < ly) ++i;
      else if (ly < lx) ++j;
      else {
        S t = inter(x.a[i].nextstate, y.a[j].nextstate);
        if (t != kEmpty) out.push_back({lx, t});
        ++i; ++j;
      }
    }
    S r = make(fin[a] && fin[b], out);
    m.emplace(k, r);
    return r;
  }

  S sub(S a, S b) {
    if (a == b || a == kEmpty) return kEmpty;
    if (b == kEmpty) return a;
    auto& m = memo[kSub];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a), y = arcs(b);
    Buf out;
    size_t j = 0;
    for (size_t i = 0; i < x.n; ++i) {
      Label l = x.a[i].ilabel;
      while (j < y.n && y.a[j].ilabel < l) ++j;
      if (j < y.n && y.a[j].ilabel == l) {
        S t = sub(x.a[i].nextstate, y.a[j].nextstate);
        if (t != kEmpty) out.push_back({l, t});
      } else {
        out.push_back({l, x.a[i].nextstate});
      }
    }
    S r = make(fin[a] && !fin[b], out);
    m.emplace(k, r);
    return r;
  }

  // the paths of a with a prefix in b: a ∩ b·Σ*
  S restrict_(S a, S b) {
    if (a == kEmpty || b == kEmpty) return kEmpty;
    if (fin[b]) return a;
    auto& m = memo[kRestrict];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a), y = arcs(b);
    Buf out;
    size_t i = 0, j = 0;
    while (i < x.n && j < y.n) {
      Label lx = x.a[i].ilabel, ly = y.a[j].ilabel;
      if (lx < ly) ++i;
      else if (ly < lx) ++j;
      else {
        S t = restrict_(x.a[i].nextstate, y.a[j].nextstate);
        if (t != kEmpty) out.push_back({lx, t});
        ++i; ++j;
      }
    }
    S r = make(false, out);
    m.emplace(k, r);
    return r;
  }

  // the paths of a with no prefix in b: a \ b·Σ*
  S raff(S a, S b) {
    if (a == kEmpty) return kEmpty;
    if (b == kEmpty) return a;
    if (fin[b]) return kEmpty;
    auto& m = memo[kRaff];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a), y = arcs(b);
    Buf out;
    size_t j = 0;
    for (size_t i = 0; i < x.n; ++i) {
      Label l = x.a[i].ilabel;
      while (j < y.n && y.a[j].ilabel < l) ++j;
      if (j < y.n && y.a[j].ilabel == l) {
        S t = raff(x.a[i].nextstate, y.a[j].nextstate);
        if (t != kEmpty) out.push_back({l, t});
      } else {
        out.push_back({l, x.a[i].nextstate});
      }
    }
    S r = make(fin[a], out);
    m.emplace(k, r);
    return r;
  }

  // a·b: the arcs of a with b hung below every final state
  S comp(S a, S b) {
    if (a == kEmpty || b == kEmpty) return kEmpty;
    if (b == eps) return a;
    if (a == eps) return b;
    auto& m = memo[kComp];
    uint64_t k = key2(a, b);
    if (auto it = m.find(k); it != m.end()) return it->second;
    step();
    Arcs x = arcs(a);
    Buf out;
    out.reserve(x.n);
    for (size_t i = 0; i < x.n; ++i) out.push_back({x.a[i].ilabel, x.a[i].nextstate});
    for (auto& e : out) e.t = comp(e.t, b);
    S core = make(false, out);
    S r = fin[a] ? uni(core, b) : core;
    m.emplace(k, r);
    return r;
  }

  // ---- n-ary union: one merge over every operand's arcs ----------------------------------------

  S many(std::vector<S> v) {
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
      if (auto it = many_memo.find(v); it != many_memo.end()) return it->second;
    step();
    std::vector<Edge> all;
    size_t total = 0;
    for (S s : v) total += narc[s];
    all.reserve(total);
    bool final = false;
    for (S s : v) {
      final |= bool(fin[s]);
      Arcs x = arcs(s);
      for (size_t i = 0; i < x.n; ++i) all.push_back({x.a[i].ilabel, x.a[i].nextstate});
    }
    // group the edges by label.  An Iteration's results usually begin with their own group's head, in
    // label order, so the edges often arrive sorted; otherwise labels are small dense ints (symbol
    // ranks, two bits, 256 bytes) and a counting sort keeps the merge linear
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
        std::sort(all.begin(), all.end(), by_label);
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
    S r = make(final, out);
    if (small) many_memo.emplace(std::move(v), r);
    return r;
  }

  // ---- paths -----------------------------------------------------------------------------------

  S wrap(S a, const P& p) {
    if (a == kEmpty) return kEmpty;
    for (size_t i = p.size(); i-- > 0;) {
      Edge e{p[i], a};
      a = make(false, &e, 1);
    }
    return a;
  }
  S unwrap(S a, const P& p) {
    for (Label l : p) {
      if (a == kEmpty) return kEmpty;
      a = child(a, l);
    }
    return a;
  }

  // a space from paths sorted in canonical order (inputs and literals)
  S build(const std::vector<P>& ps, size_t lo, size_t hi, size_t d) {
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
    return make(final, out);
  }

  // ---- order -----------------------------------------------------------------------------------

  uint64_t count(S s) {
    if (s == kEmpty) return 0;
    if (cnt[s] != kUnknown) return cnt[s];
    uint64_t c = fin[s];
    Arcs x = arcs(s);
    for (size_t i = 0; i < x.n; ++i) c = std::min<uint64_t>(c + count(x.a[i].nextstate), uint64_t(1) << 62);
    return cnt[s] = c;
  }

  // the paths of s whose canonical rank is in [from, until), 0 <= from < until <= count(s)
  S slice(S s, uint64_t from, uint64_t until) {
    if (from == 0 && until == count(s)) return s;
    step();
    bool final = fin[s] && from == 0;
    uint64_t off = fin[s];
    Arcs x = arcs(s);
    Buf out;
    for (size_t i = 0; i < x.n && off < until; ++i) {
      uint64_t c = count(x.a[i].nextstate);
      uint64_t lo = std::max(from, off), hi = std::min(until, off + c);
      if (lo < hi) out.push_back({x.a[i].ilabel, slice(x.a[i].nextstate, lo - off, hi - off)});
      off += c;
    }
    return make(final, out);
  }

  // every path of s in canonical order: ε first, then by first item
  template <class F> void paths(S s, F&& emit) {
    if (s == kEmpty) return;
    P cur;
    struct Fr { S s; size_t i; };
    std::vector<Fr> stack{{s, 0}};
    if (fin[s]) emit(cur);
    while (!stack.empty()) {
      Fr& fr = stack.back();
      Arcs x = arcs(fr.s);
      if (fr.i == x.n) {
        stack.pop_back();
        if (!cur.empty()) cur.pop_back();
        continue;
      }
      const Arc& a = x.a[fr.i++];
      cur.push_back(a.ilabel);
      if (fin[a.nextstate]) emit(cur);
      stack.push_back({a.nextstate, 0});
    }
  }

  // ---- OpenFst's algorithms: the second implementation -----------------------------------------

  // a standalone copy of the automaton under `root`
  VFst extract(S root) const {
    VFst g;
    if (root == kEmpty) { g.SetStart(g.AddState()); return g; }
    absl::flat_hash_map<S, int> id;
    std::vector<S> order{root};
    id[root] = g.AddState();
    for (size_t q = 0; q < order.size(); ++q) {
      Arcs x = arcs(order[q]);
      for (size_t i = 0; i < x.n; ++i)
        if (id.emplace(x.a[i].nextstate, 0).second) { id[x.a[i].nextstate] = g.AddState(); order.push_back(x.a[i].nextstate); }
    }
    for (S s : order) {
      int gs = id[s];
      if (fin[s]) g.SetFinal(gs, Weight::One());
      Arcs x = arcs(s);
      for (size_t i = 0; i < x.n; ++i) g.AddArc(gs, Arc(x.a[i].ilabel, x.a[i].ilabel, Weight::One(), id[x.a[i].nextstate]));
    }
    g.SetStart(0);
    return g;
  }

  // a deterministic, epsilon-free acceptor interned into the store
  S intern(const VFst& g) {
    if (g.Start() == fst::kNoStateId) return kEmpty;
    std::vector<S> done(g.NumStates(), -2);
    std::vector<uint8_t> on(g.NumStates(), 0);
    auto rec = [&](auto&& self, int s) -> S {
      if (done[s] != -2) return done[s];
      if (on[s]) throw Error{"crosscheck", "OpenFst result is cyclic"};
      on[s] = 1;
      std::vector<Edge> es;
      for (fst::ArcIterator<VFst> it(g, s); !it.Done(); it.Next()) {
        const Arc& a = it.Value();
        if (a.ilabel == 0 || a.ilabel != a.olabel) throw Error{"crosscheck", "OpenFst result is not an epsilon-free acceptor"};
        S t = self(self, a.nextstate);
        if (t != kEmpty) es.push_back({a.ilabel, t});
      }
      std::sort(es.begin(), es.end(), [](const Edge& p, const Edge& q) { return p.l < q.l; });
      for (size_t i = 1; i < es.size(); ++i)
        if (es[i].l == es[i - 1].l) throw Error{"crosscheck", "OpenFst result is not deterministic"};
      on[s] = 0;
      return done[s] = make(g.Final(s) != Weight::Zero(), es.data(), es.size());
    };
    return rec(rec, g.Start());
  }

  // Σ*: one final state looping on every label the operand uses
  VFst sigma_star(const VFst& like) const {
    std::vector<Label> ls;
    for (fst::StateIterator<VFst> si(like); !si.Done(); si.Next())
      for (fst::ArcIterator<VFst> it(like, si.Value()); !it.Done(); it.Next()) ls.push_back(it.Value().ilabel);
    std::sort(ls.begin(), ls.end());
    ls.erase(std::unique(ls.begin(), ls.end()), ls.end());
    VFst g;
    g.SetStart(g.AddState());
    g.SetFinal(0, Weight::One());
    for (Label l : ls) g.AddArc(0, Arc(l, l, Weight::One(), 0));
    return g;
  }
  static VFst dfa(VFst g) {
    fst::RmEpsilon(&g);
    VFst d;
    fst::Determinize(g, &d);
    fst::Minimize(&d);
    fst::ArcSort(&d, fst::ILabelCompare<Arc>());
    return d;
  }
  static VFst sorted(VFst g) {
    fst::ArcSort(&g, fst::ILabelCompare<Arc>());
    return g;
  }

  VFst lib(Op op, S a, S b) const {
    VFst A = sorted(extract(a)), B = sorted(extract(b)), C;
    switch (op) {
      case kUnion: fst::Union(&A, B); return dfa(std::move(A));
      case kInter: fst::Intersect(A, B, &C); fst::Connect(&C); return C;
      case kSub: fst::Difference(A, B, &C); fst::Connect(&C); return C;
      case kComp: fst::Concat(&A, B); return dfa(std::move(A));
      case kRestrict: {
        VFst Bs = B;
        fst::Concat(&Bs, sigma_star(A));
        fst::Intersect(A, dfa(std::move(Bs)), &C);
        fst::Connect(&C);
        return C;
      }
      case kRaff: {
        VFst Bs = B;
        fst::Concat(&Bs, sigma_star(A));
        fst::Difference(A, dfa(std::move(Bs)), &C);
        fst::Connect(&C);
        return C;
      }
      default: throw Error{"crosscheck", "no library operation"};
    }
  }

  S binary(Op op, S a, S b) {
    if (cfg.lib) return intern(lib(op, a, b));
    S r;
    switch (op) {
      case kUnion: r = uni(a, b); break;
      case kInter: r = inter(a, b); break;
      case kSub: r = sub(a, b); break;
      case kRestrict: r = restrict_(a, b); break;
      case kRaff: r = raff(a, b); break;
      default: r = comp(a, b); break;
    }
    if (cfg.crosscheck) {
      bool err = false;
      VFst want = lib(op, a, b);
      if (!fst::Equivalent(want, extract(r), fst::kDelta, &err) || err)
        throw Error{"crosscheck", std::string(kOpName[op]) + " disagrees with OpenFst's algorithm"};
    }
    return r;
  }
};

// ---- Ctx: what generated code calls ------------------------------------------------------------

S Ctx::single(const P& p) { st->step(); return st->wrap(st->eps, p); }
S Ctx::uni(S a, S b) { st->step(); return st->binary(kUnion, a, b); }
S Ctx::inter(S a, S b) { st->step(); return st->binary(kInter, a, b); }
S Ctx::sub(S a, S b) { st->step(); return st->binary(kSub, a, b); }
S Ctx::restrict_(S a, S b) { st->step(); return st->binary(kRestrict, a, b); }
S Ctx::raff(S a, S b) { st->step(); return st->binary(kRaff, a, b); }
S Ctx::comp(S a, S b) { st->step(); return st->binary(kComp, a, b); }
S Ctx::wrap(S a, const P& p) { st->step(); return st->wrap(a, p); }
S Ctx::unwrap(S a, const P& p) { st->step(); return st->unwrap(a, p); }

S Ctx::tails_union(S a) {
  st->step();
  if (a == kEmpty) return kEmpty;
  Store::Arcs x = st->arcs(a);
  std::vector<S> ts;
  ts.reserve(x.n);
  for (size_t i = 0; i < x.n; ++i) ts.push_back(x.a[i].nextstate);
  if (cfg.lib || cfg.crosscheck) {           // a k-ary union: fold it through the checked binary union
    S r = kEmpty;
    for (S t : ts) r = st->binary(kUnion, r, t);
    return r;
  }
  return st->many(std::move(ts));
}

S Ctx::tails_inter(S a) {
  st->step();
  if (a == kEmpty) return kEmpty;
  Store::Arcs x = st->arcs(a);
  if (x.n == 0) return kEmpty;
  std::vector<S> ts;
  for (size_t i = 0; i < x.n; ++i) ts.push_back(x.a[i].nextstate);
  S r = ts[0];
  for (size_t i = 1; i < ts.size() && r != kEmpty; ++i) r = st->binary(kInter, r, ts[i]);
  return r;
}

S Ctx::range(S a, int lo, int hi) {
  st->step();
  // RangeBounds.normalize, MORKL.scala, with the space's size as an Int (as `v.size` is there)
  int64_t size = int64_t(std::min<uint64_t>(st->count(a), INT32_MAX));
  auto lower = [&](int64_t b) { return b == 0 ? 0 : b > 0 ? b - 1 : size + b; };
  auto upper = [&](int64_t b) { return b == 0 ? size : (lo == 0 && b > 0) ? b : b > 0 ? b - 1 : size + b; };
  int64_t from = std::min(std::max<int64_t>(lower(lo), 0), size);
  int64_t until = std::min(std::max<int64_t>(upper(hi), 0), size);
  if (until <= from) return kEmpty;
  if (from == 0 && until == size) return a;
  return st->slice(a, uint64_t(from), uint64_t(until));
}

S Ctx::iter(S src, Fn<S(const P&, S)> body) {
  st->step();
  if (src == kEmpty) return kEmpty;
  Store::Arcs x = st->arcs(src);
  std::vector<Edge> gs;
  gs.reserve(x.n);
  for (size_t i = 0; i < x.n; ++i) gs.push_back({x.a[i].ilabel, x.a[i].nextstate});
  std::vector<S> out;
  out.reserve(gs.size());
  P h(1);
  for (const Edge& g : gs) {
    h[0] = g.l;
    out.push_back(body(h, g.t));
  }
  if (cfg.lib || cfg.crosscheck) {
    S r = kEmpty;
    for (S t : out) r = st->binary(kUnion, r, t);
    return r;
  }
  return st->many(std::move(out));
}

namespace {
void key_of(std::vector<S>& k, int site, std::initializer_list<S> fs, std::initializer_list<const P*> fp) {
  k.clear();
  k.push_back(site);
  k.insert(k.end(), fs.begin(), fs.end());
  for (const P* p : fp) { k.push_back(S(p->size())); k.insert(k.end(), p->begin(), p->end()); }
}
}  // namespace

S Ctx::iter_m(int site, S src, std::initializer_list<S> fs, std::initializer_list<const P*> fp, Fn<S(const P&, S)> body) {
  if (!cfg.memo) return iter(src, body);
  st->step();
  if (src == kEmpty) return kEmpty;
  Store::Arcs x = st->arcs(src);
  std::vector<Edge> gs;
  gs.reserve(x.n);
  for (size_t i = 0; i < x.n; ++i) gs.push_back({x.a[i].ilabel, x.a[i].nextstate});
  std::vector<S> out;
  out.reserve(gs.size());
  std::vector<S> k;
  key_of(k, site, fs, fp);
  size_t base = k.size();
  P h(1);
  for (const Edge& g : gs) {
    k.resize(base);
    k.push_back(g.l);
    k.push_back(g.t);
    uint64_t kh = Table::of(k);
    S r;
    if (st->table.find(k, kh, r)) { out.push_back(r); continue; }
    h[0] = g.l;
    r = body(h, g.t);
    st->table.put(k, kh, r);
    out.push_back(r);
  }
  if (cfg.lib || cfg.crosscheck) {
    S r = kEmpty;
    for (S t : out) r = st->binary(kUnion, r, t);
    return r;
  }
  return st->many(std::move(out));
}

bool Ctx::look(int site, std::initializer_list<S> fs, std::initializer_list<const P*> fp, S& out) {
  std::vector<S> k;
  key_of(k, -1 - site, fs, fp);
  uint64_t kh = Table::of(k);
  if (cfg.memo && st->table.find(k, kh, out)) return true;
  st->pending.emplace_back(std::move(k), kh);
  return false;
}

S Ctx::keep(S r) {
  if (cfg.memo) st->table.put(st->pending.back().first, st->pending.back().second, r);
  st->pending.pop_back();
  return r;
}

S Ctx::fold(S src, const P& init, Fn<S(const P&, const P&, S, P&)> body) {
  st->step();
  if (src == kEmpty) return kEmpty;
  Store::Arcs x = st->arcs(src);
  std::vector<Edge> gs;
  gs.reserve(x.n);
  for (size_t i = 0; i < x.n; ++i) gs.push_back({x.a[i].ilabel, x.a[i].nextstate});
  std::vector<S> out;
  out.reserve(gs.size());
  P acc = init, next, h(1);
  for (const Edge& g : gs) {               // sorted arcs: the canonical order of the groups
    h[0] = g.l;
    out.push_back(body(acc, h, g.t, next));
    acc.swap(next);
  }
  if (cfg.lib || cfg.crosscheck) {
    S r = kEmpty;
    for (S t : out) r = st->binary(kUnion, r, t);
    return r;
  }
  return st->many(std::move(out));
}

S Ctx::fix(S init, Fn<S(S)> body) {
  S cur = init;
  for (;;) {
    st->step();
    S nxt = st->binary(kUnion, cur, body(cur));
    if (nxt == cur) return cur;            // canonical: equal spaces are equal states
    cur = nxt;
  }
}

P Ctx::unbound_p(const char* name) { throw Error{"unbound", std::string("path ref ") + name + " not resolved"}; }
S Ctx::unbound_s(const char* name) { throw Error{"unbound", std::string("space mention ") + name + " not resolved"}; }
S Ctx::no_routine(const char* name) { throw Error{"routine", std::string("routine ") + name + " not defined"}; }

Frame::Frame(Ctx& c) : c(c) {
  if (++c.depth > cfg.max_depth) { --c.depth; throw Error{"stack", "routine call depth"}; }
}

// ---- the batch runner --------------------------------------------------------------------------
//
// `<binary> <data> [--crosscheck] [--lib] [--no-memo] [--millis N] [--steps N] [--states N] [--after ID] [--counts]`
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
  P path() {
    int64_t n = num();
    P r(n);
    for (int64_t i = 0; i < n; ++i) r[i] = Label(num());
    return r;
  }
  std::vector<P> paths() {
    int64_t m = num();
    std::vector<P> r;
    r.reserve(m);
    for (int64_t i = 0; i < m; ++i) r.push_back(path());
    return r;
  }
};

struct CaseIn {
  int64_t id = 0, prog = 0, reps = 1;
  std::vector<P> consts, refs;
  std::vector<std::vector<P>> lits, mens;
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
      std::unique_ptr<Store> st;
      S res = kEmpty;
      for (int64_t rep = 0; rep < c.reps; ++rep) {
        st = std::make_unique<Store>();
        Ctx ctx{st.get()};
        ctx.consts = c.consts;
        ctx.refs = c.refs;
        for (auto& ps : c.lits) ctx.lits.push_back(st->build(ps, 0, ps.size(), 0));
        for (auto& ps : c.mens) ctx.mens.push_back(st->build(ps, 0, ps.size(), 0));
        st->budget_steps = cfg.steps;
        int64_t t0 = now_ns();
        st->deadline = t0 + cfg.millis * 1'000'000;
        st->work = 0;
        res = pg.run(ctx);
        int64_t dt = now_ns() - t0;
        if (rep == 0) first = dt;
        best = std::min(best, dt);
      }
      uint64_t n = st->count(res);
      out += "C " + std::to_string(c.id) + " ok " + std::to_string(n) + " " + std::to_string(best) + " " +
             std::to_string(first) + " " + std::to_string(st->fin.size()) + "\n";
      if (!counts) {
        st->paths(res, [&](const P& p) {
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
  // evaluation runs on a thread with a large stack: routines recurse natively, and the store's
  // walks recurse once per path item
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
