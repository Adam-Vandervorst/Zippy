// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key c04fad9df8d98e5848bd
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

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
      const zf::S s17 = r3(rt, p16, t13, b1);
      const zf::S r15 = s17;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s19 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      const zf::Path hp25 = zf::Path::one(h21);
      const zf::Path p26 = zf::Path::cat(a0, hp25);
      const zf::S s27 = r4(rt, p26, t22, b1);
      const zf::S r24 = s27;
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
  zf::Key k28(-3);
  k28.add(b0);
  k28.add(b1);
  k28.add(b2);
  zf::S res29;
  if (rt.look(k28, res29)) return res29;
  bool same30 = true;
  if (same30) {
    const zf::S s31 = r1(rt, K[0], b2, b0);
    same30 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s31), zf::base(b1)))) == b1;
  }
  if (same30) {
    const zf::S s32 = r1(rt, K[0], b2, b0);
    same30 = zf::mat(st, zf::sub(zf::base(s32), zf::base(b1))) == b2;
  }
  if (same30) {
    res29 = b1;
  } else {
    res29 = r0(rt, b0, b1, b2);
  }
  rt.keep(k28, res29);
  return res29;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k33(-4);
  k33.add(a0);
  k33.add(b0);
  k33.add(b1);
  zf::S res34;
  if (rt.look(k33, res34)) return res34;
  const zf::S s35 = r5(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(b0))));
  res34 = zf::mat(st, zf::wrap(zf::base(s35), a0));
  rt.keep(k33, res34);
  return res34;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k36(-5);
  k36.add(a0);
  k36.add(b0);
  k36.add(b1);
  zf::S res37;
  if (rt.look(k36, res37)) return res37;
  const zf::S s39 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p45 = zf::Path::cat(a0, K[1]);
  zf::S s38;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, s39); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::S s46 = r3(rt, p45, t42, b1);
      const zf::S r44 = s46;
      acc43.add(r44);
    }
    s38 = acc43.done();
  }
  res37 = s38;
  rt.keep(k36, res37);
  return res37;
}
static zf::S r5(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k47(-6);
  k47.add(b0);
  zf::S res48;
  if (rt.look(k47, res48)) return res48;
  const zf::S s50 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s49;
  {
    zf::Acc acc54(st);
    for (zf::Arcs it51(st, s50); it51.next();) {
      rt.tick();
      const zf::Label h52 = it51.label;
      const zf::S t53 = it51.target;
      const zf::S r55 = t53;
      acc54.add(r55);
    }
    s49 = acc54.done();
  }
  const zf::S s57 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s56;
  {
    zf::Acc acc61(st);
    for (zf::Arcs it58(st, s57); it58.next();) {
      rt.tick();
      const zf::Label h59 = it58.label;
      const zf::S t60 = it58.target;
      const zf::S s63 = r6(rt, t60);
      const zf::S r62 = s63;
      acc61.add(r62);
    }
    s56 = acc61.done();
  }
  res48 = zf::mat(st, zf::uni(zf::base(s49), zf::base(s56)));
  rt.keep(k47, res48);
  return res48;
}
static zf::S r6(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k64(-7);
  k64.add(b0);
  zf::S res65;
  if (rt.look(k64, res65)) return res65;
  const zf::S s67 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s66;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, s67); it68.next();) {
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      const zf::S r72 = t70;
      acc71.add(r72);
    }
    s66 = acc71.done();
  }
  res65 = s66;
  rt.keep(k64, res65);
  return res65;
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
  {"c04fad9df8d98e5848bd", &p0::run, 2, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
