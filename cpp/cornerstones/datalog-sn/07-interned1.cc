// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key ed94e4645fa3a120a53d
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(b0);
  k2.add(b1);
  k2.add(b2);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, b2); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      zf::Key k10(1031978758);
      k10.add(-1718799529);
      k10.add(h6);
      k10.add(t7);
      k10.add(b0);
      zf::S r9;
      if (!rt.look(k10, r9)) {
        r9 = zf::mat(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t7))));
        rt.keep(k10, r9);
      }
      acc8.arc(h6, r9);
    }
    s4 = acc8.done();
  }
  const zf::S s11 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s12 = r1s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s11))), s11);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s12)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k13(-2);
  k13.add(b0);
  k13.add(b1);
  k13.add(b2);
  zf::S res14;
  if (rt.look(k13, res14)) return res14;
  bool same15 = true;
  if (same15) {
    zf::S s16;
    {
      zf::Acc acc20(st);
      for (zf::Arcs it17(st, b2); it17.next();) {
        rt.tick();
        const zf::Label h18 = it17.label;
        const zf::S t19 = it17.target;
        zf::Key k22(1031978758);
        k22.add(-1718799529);
        k22.add(h18);
        k22.add(t19);
        k22.add(b0);
        zf::S r21;
        if (!rt.look(k22, r21)) {
          r21 = zf::mat(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t19))));
          rt.keep(k22, r21);
        }
        acc20.arc(h18, r21);
      }
      s16 = acc20.done();
    }
    same15 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s16), zf::base(b1)))) == b1;
  }
  if (same15) {
    zf::S s23;
    {
      zf::Acc acc27(st);
      for (zf::Arcs it24(st, b2); it24.next();) {
        rt.tick();
        const zf::Label h25 = it24.label;
        const zf::S t26 = it24.target;
        zf::Key k29(1031978758);
        k29.add(-1718799529);
        k29.add(h25);
        k29.add(t26);
        k29.add(b0);
        zf::S r28;
        if (!rt.look(k29, r28)) {
          r28 = zf::mat(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::base(t26))));
          rt.keep(k29, r28);
        }
        acc27.arc(h25, r28);
      }
      s23 = acc27.done();
    }
    same15 = zf::mat(st, zf::sub(zf::base(s23), zf::base(b1))) == b2;
  }
  if (same15) {
    res14 = b1;
  } else {
    res14 = r0(rt, b0, b1, b2);
  }
  rt.keep(k13, res14);
  return res14;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"ed94e4645fa3a120a53d", &p0::run, 0, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
