// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 7e8a12fd1e0459c0358a
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k33(-1);
  k33.add(b0);
  k33.add(b1);
  k33.add(b2);
  zf::S res34;
  if (rt.look(k33, res34)) return res34;
  const zf::S s36 = st.range(b2, 1, 2);
  zf::S s35;
  {
    zf::Acc acc40(st);
    for (zf::Arcs it37(st, s36); it37.next();) {
      rt.tick();
      const zf::Label h38 = it37.label;
      const zf::S t39 = it37.target;
      zf::Key k42(525837347);
      k42.add(1325735109);
      k42.add(h38);
      k42.add(t39);
      k42.add(b0);
      k42.add(b2);
      k42.add(b1);
      zf::S r41;
      if (!rt.look(k42, r41)) {
        const zf::Path hp43 = zf::Path::one(h38);
        const zf::S s44 = zf::mat(st, zf::single(st, hp43));
        const zf::S s45 = r1(rt, b0, b2, s44);
        const zf::S s46 = r1(rt, b1, b2, s44);
        const zf::S s47 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s45), zf::base(s46))));
        const zf::S s48 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s46), zf::base(s45))));
        const zf::S s49 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b2), zf::base(s45)), zf::base(s46))));
        r41 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s45), zf::base(s46)), zf::base(s44)), hp43)), s47, s48, s49}));
        rt.keep(k42, r41);
      }
      acc40.add(r41);
    }
    s35 = acc40.done();
  }
  res34 = s35;
  rt.keep(k33, res34);
  return res34;
}
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k50(-2);
  k50.add(b0);
  k50.add(b1);
  k50.add(b2);
  zf::S res51;
  if (rt.look(k50, res51)) return res51;
  zf::S s52;
  {
    zf::S cur53 = b2;
    for (;;) {
      rt.tick();
      const zf::S nx54 = st.uni(cur53, zf::mat(st, zf::inter(zf::uni(zf::base(cur53), zf::tails_union(st, zf::res(st, zf::base(b0), zf::inter(zf::base(cur53), zf::base(b1))))), zf::base(b1))));
      if (nx54 == cur53) break;
      cur53 = nx54;
    }
    s52 = cur53;
  }
  res51 = s52;
  rt.keep(k50, res51);
  return res51;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[0]);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s1); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp15 = zf::Path::one(h4);
      zf::S s8;
      zf::Key k17(1007205825);
      k17.add(-411124716);
      k17.add(t5);
      k17.add(hp15);
      if (!rt.look(k17, s8)) {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp14 = zf::Path::one(h10);
          const zf::Path p16 = zf::Path::cat(hp14, hp15);
          const zf::S r13 = zf::mat(st, zf::single(st, p16));
          acc12.add(r13);
        }
        s8 = acc12.done();
        rt.keep(k17, s8);
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  zf::S s18;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s1); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      const zf::Path hp24 = zf::Path::one(h20);
      const zf::S r23 = zf::mat(st, zf::single(st, hp24));
      acc22.add(r23);
    }
    s18 = acc22.done();
  }
  zf::S s25;
  {
    zf::Acc acc29(st);
    for (zf::Arcs it26(st, s2); it26.next();) {
      rt.tick();
      const zf::Label h27 = it26.label;
      const zf::S t28 = it26.target;
      const zf::Path hp31 = zf::Path::one(h27);
      const zf::S r30 = zf::mat(st, zf::single(st, hp31));
      acc29.add(r30);
    }
    s25 = acc29.done();
  }
  const zf::S s32 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s18), zf::base(s25))));
  return s32;
}
}

static const zf::Program programs[] = {
  {"7e8a12fd1e0459c0358a", &p0::run, 1, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
