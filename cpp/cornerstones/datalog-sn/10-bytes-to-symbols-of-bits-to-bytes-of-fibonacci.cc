// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key ecc0ec0cf832bf3427b4
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   K[2] = "01"
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, zf::S b0);
static zf::S r6(zf::Rt& rt, zf::S b0);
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
  const zf::S s4 = r1(rt, K[0], b2, b0);
  const zf::S s5 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s6 = r2s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s5))), s5);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s6)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k7(-2);
  k7.add(a0);
  k7.add(b0);
  k7.add(b1);
  zf::S res8;
  if (rt.look(k7, res8)) return res8;
  const zf::S s10 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p16 = zf::Path::cat(a0, K[1]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      const zf::S s17 = r1(rt, p16, t13, b1);
      const zf::S r15 = s17;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s19 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p25 = zf::Path::cat(a0, K[2]);
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      const zf::S s26 = r3(rt, p25, t22, b1);
      const zf::S r24 = s26;
      acc23.add(r24);
    }
    s18 = acc23.done();
  }
  res8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s18)));
  rt.keep(k7, res8);
  return res8;
}
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k27(-3);
  k27.add(b0);
  k27.add(b1);
  k27.add(b2);
  zf::S res28;
  if (rt.look(k27, res28)) return res28;
  bool same29 = true;
  if (same29) {
    const zf::S s30 = r1(rt, K[0], b2, b0);
    same29 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s30), zf::base(b1)))) == b1;
  }
  if (same29) {
    const zf::S s31 = r1(rt, K[0], b2, b0);
    same29 = zf::mat(st, zf::sub(zf::base(s31), zf::base(b1))) == b2;
  }
  if (same29) {
    res28 = b1;
  } else {
    res28 = r0(rt, b0, b1, b2);
  }
  rt.keep(k27, res28);
  return res28;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k32(-4);
  k32.add(a0);
  k32.add(b0);
  k32.add(b1);
  zf::S res33;
  if (rt.look(k32, res33)) return res33;
  const zf::S s35 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p41 = zf::Path::cat(a0, K[1]);
  zf::S s34;
  {
    zf::Acc acc39(st);
    for (zf::Arcs it36(st, s35); it36.next();) {
      rt.tick();
      const zf::Label h37 = it36.label;
      const zf::S t38 = it36.target;
      const zf::S s42 = r1(rt, p41, t38, b1);
      const zf::S r40 = s42;
      acc39.add(r40);
    }
    s34 = acc39.done();
  }
  const zf::S s44 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p50 = zf::Path::cat(a0, K[2]);
  zf::S s43;
  {
    zf::Acc acc48(st);
    for (zf::Arcs it45(st, s44); it45.next();) {
      rt.tick();
      const zf::Label h46 = it45.label;
      const zf::S t47 = it45.target;
      const zf::S s51 = r4(rt, p50, t47, b1);
      const zf::S r49 = s51;
      acc48.add(r49);
    }
    s43 = acc48.done();
  }
  res33 = zf::mat(st, zf::uni(zf::base(s34), zf::base(s43)));
  rt.keep(k32, res33);
  return res33;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k52(-5);
  k52.add(a0);
  k52.add(b0);
  k52.add(b1);
  zf::S res53;
  if (rt.look(k52, res53)) return res53;
  const zf::S s54 = r5(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(b0))));
  res53 = zf::mat(st, zf::wrap(zf::base(s54), a0));
  rt.keep(k52, res53);
  return res53;
}
static zf::S r5(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k55(-6);
  k55.add(b0);
  zf::S res56;
  if (rt.look(k55, res56)) return res56;
  const zf::S s58 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s57;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, s58); it59.next();) {
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      const zf::S s64 = r5(rt, t61);
      const zf::S r63 = s64;
      acc62.add(r63);
    }
    s57 = acc62.done();
  }
  const zf::S s66 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s65;
  {
    zf::Acc acc70(st);
    for (zf::Arcs it67(st, s66); it67.next();) {
      rt.tick();
      const zf::Label h68 = it67.label;
      const zf::S t69 = it67.target;
      const zf::S s72 = r6(rt, t69);
      const zf::S r71 = s72;
      acc70.add(r71);
    }
    s65 = acc70.done();
  }
  res56 = zf::mat(st, zf::uni(zf::base(s57), zf::base(s65)));
  rt.keep(k55, res56);
  return res56;
}
static zf::S r6(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k73(-7);
  k73.add(b0);
  zf::S res74;
  if (rt.look(k73, res74)) return res74;
  const zf::S s76 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s75;
  {
    zf::Acc acc80(st);
    for (zf::Arcs it77(st, s76); it77.next();) {
      rt.tick();
      const zf::Label h78 = it77.label;
      const zf::S t79 = it77.target;
      const zf::S s82 = r5(rt, t79);
      const zf::S r81 = s82;
      acc80.add(r81);
    }
    s75 = acc80.done();
  }
  const zf::S s84 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s83;
  {
    zf::Acc acc88(st);
    for (zf::Arcs it85(st, s84); it85.next();) {
      rt.tick();
      const zf::Label h86 = it85.label;
      const zf::S t87 = it85.target;
      const zf::S r89 = t87;
      acc88.add(r89);
    }
    s83 = acc88.done();
  }
  res74 = zf::mat(st, zf::uni(zf::base(s75), zf::base(s83)));
  rt.keep(k73, res74);
  return res74;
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
  {"ecc0ec0cf832bf3427b4", &p0::run, 3, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
