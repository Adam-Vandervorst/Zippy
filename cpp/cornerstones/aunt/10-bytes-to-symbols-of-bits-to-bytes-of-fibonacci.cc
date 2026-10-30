// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key e1d14b8444e3c740b81a
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00.00.00.00.01.01"
//   K[2] = "00"
//   K[3] = "01"
//   K[4] = "01.00.01.01"
//   K[5] = "01.00.00.00.01.01"
//   K[6] = "01.00.00.01.01"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, zf::S b0);
static zf::S r4(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(a0);
  k2.add(b0);
  k2.add(b1);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  const zf::S s5 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p12 = zf::Path::cat(a0, K[2]);
  zf::S s4;
  {
    zf::Acc acc9(st);
    for (zf::Arcs it6(st, s5); it6.next();) {
      rt.tick();
      const zf::Label h7 = it6.label;
      const zf::S t8 = it6.target;
      zf::Key k11(1259791169);
      k11.add(1243299235);
      k11.add(h7);
      k11.add(t8);
      k11.add(p12);
      k11.add(b1);
      zf::S r10;
      if (!rt.look(k11, r10)) {
        const zf::S s13 = r0(rt, p12, t8, b1);
        r10 = s13;
        rt.keep(k11, r10);
      }
      acc9.add(r10);
    }
    s4 = acc9.done();
  }
  const zf::S s15 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p22 = zf::Path::cat(a0, K[3]);
  zf::S s14;
  {
    zf::Acc acc19(st);
    for (zf::Arcs it16(st, s15); it16.next();) {
      rt.tick();
      const zf::Label h17 = it16.label;
      const zf::S t18 = it16.target;
      zf::Key k21(-1216369007);
      k21.add(1452184041);
      k21.add(h17);
      k21.add(t18);
      k21.add(p22);
      k21.add(b1);
      zf::S r20;
      if (!rt.look(k21, r20)) {
        const zf::S s23 = r1(rt, p22, t18, b1);
        r20 = s23;
        rt.keep(k21, r20);
      }
      acc19.add(r20);
    }
    s14 = acc19.done();
  }
  res3 = zf::mat(st, zf::uni(zf::base(s4), zf::base(s14)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k24(-2);
  k24.add(a0);
  k24.add(b0);
  k24.add(b1);
  zf::S res25;
  if (rt.look(k24, res25)) return res25;
  const zf::S s27 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p34 = zf::Path::cat(a0, K[2]);
  zf::S s26;
  {
    zf::Acc acc31(st);
    for (zf::Arcs it28(st, s27); it28.next();) {
      rt.tick();
      const zf::Label h29 = it28.label;
      const zf::S t30 = it28.target;
      zf::Key k33(-386599688);
      k33.add(-160024631);
      k33.add(h29);
      k33.add(t30);
      k33.add(p34);
      k33.add(b1);
      zf::S r32;
      if (!rt.look(k33, r32)) {
        const zf::S s35 = r0(rt, p34, t30, b1);
        r32 = s35;
        rt.keep(k33, r32);
      }
      acc31.add(r32);
    }
    s26 = acc31.done();
  }
  const zf::S s37 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p44 = zf::Path::cat(a0, K[3]);
  zf::S s36;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, s37); it38.next();) {
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      zf::Key k43(418081441);
      k43.add(943713233);
      k43.add(h39);
      k43.add(t40);
      k43.add(p44);
      k43.add(b1);
      zf::S r42;
      if (!rt.look(k43, r42)) {
        const zf::S s45 = r2(rt, p44, t40, b1);
        r42 = s45;
        rt.keep(k43, r42);
      }
      acc41.add(r42);
    }
    s36 = acc41.done();
  }
  res25 = zf::mat(st, zf::uni(zf::base(s26), zf::base(s36)));
  rt.keep(k24, res25);
  return res25;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k46(-3);
  k46.add(a0);
  k46.add(b0);
  k46.add(b1);
  zf::S res47;
  if (rt.look(k46, res47)) return res47;
  const zf::S s48 = st.unwrap(b1, K[4]);
  const zf::S s49 = st.unwrap(b1, K[5]);
  const zf::Path p50 = zf::Path::cat(K[5], a0);
  const zf::S s51 = st.unwrap(b1, p50);
  const zf::S s52 = r3(rt, zf::mat(st, zf::res(st, zf::base(s49), zf::base(s51))));
  const zf::S s53 = r3(rt, zf::mat(st, zf::res(st, zf::base(s48), zf::base(s52))));
  const zf::S s54 = st.unwrap(b1, K[6]);
  res47 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::base(s53), zf::base(s51)), zf::base(s54)), a0));
  rt.keep(k46, res47);
  return res47;
}
static zf::S r3(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k55(-4);
  k55.add(b0);
  zf::S res56;
  if (rt.look(k55, res56)) return res56;
  const zf::S s58 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s57;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, s58); it59.next();) {
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      zf::Key k64(-365300961);
      k64.add(-1273816105);
      k64.add(h60);
      k64.add(t61);
      zf::S r63;
      if (!rt.look(k64, r63)) {
        const zf::S s65 = r3(rt, t61);
        r63 = s65;
        rt.keep(k64, r63);
      }
      acc62.add(r63);
    }
    s57 = acc62.done();
  }
  const zf::S s67 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s66;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, s67); it68.next();) {
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      zf::Key k73(-1605660945);
      k73.add(1387111279);
      k73.add(h69);
      k73.add(t70);
      zf::S r72;
      if (!rt.look(k73, r72)) {
        const zf::S s74 = r4(rt, t70);
        r72 = s74;
        rt.keep(k73, r72);
      }
      acc71.add(r72);
    }
    s66 = acc71.done();
  }
  res56 = zf::mat(st, zf::uni(zf::base(s57), zf::base(s66)));
  rt.keep(k55, res56);
  return res56;
}
static zf::S r4(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k75(-5);
  k75.add(b0);
  zf::S res76;
  if (rt.look(k75, res76)) return res76;
  const zf::S s78 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s77;
  {
    zf::Acc acc82(st);
    for (zf::Arcs it79(st, s78); it79.next();) {
      rt.tick();
      const zf::Label h80 = it79.label;
      const zf::S t81 = it79.target;
      zf::Key k84(1327368779);
      k84.add(416132637);
      k84.add(h80);
      k84.add(t81);
      zf::S r83;
      if (!rt.look(k84, r83)) {
        const zf::S s85 = r3(rt, t81);
        r83 = s85;
        rt.keep(k84, r83);
      }
      acc82.add(r83);
    }
    s77 = acc82.done();
  }
  const zf::S s87 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s86;
  {
    zf::Acc acc91(st);
    for (zf::Arcs it88(st, s87); it88.next();) {
      rt.tick();
      const zf::Label h89 = it88.label;
      const zf::S t90 = it88.target;
      zf::Key k93(276588836);
      k93.add(-1944531903);
      k93.add(h89);
      k93.add(t90);
      zf::S r92;
      if (!rt.look(k93, r92)) {
        r92 = t90;
        rt.keep(k93, r92);
      }
      acc91.add(r92);
    }
    s86 = acc91.done();
  }
  res76 = zf::mat(st, zf::uni(zf::base(s77), zf::base(s86)));
  rt.keep(k75, res76);
  return res76;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, K[0], M[0], M[1]);
  return zf::mat(st, zf::wrap(zf::base(s1), K[1]));
}
}

static const zf::Program programs[] = {
  {"e1d14b8444e3c740b81a", &p0::run, 7, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
