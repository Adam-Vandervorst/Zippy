// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key f004b2a790d6cde5c967
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "41.75.6e.74.00"
//   K[2] = "00"
//   K[3] = "70.61.72.65.6e.74.00"
//   K[4] = "63.68.69.6c.64.00"
//   K[5] = "66.65.6d.61.6c.65.00"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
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
      zf::Key k11(-2062960480);
      k11.add(-1061797152);
      k11.add(h7);
      k11.add(t8);
      k11.add(p12);
      k11.add(b1);
      zf::S r10;
      if (!rt.look(k11, r10)) {
        const zf::S s13 = r1(rt, p12, t8, b1);
        r10 = s13;
        rt.keep(k11, r10);
      }
      acc9.add(r10);
    }
    s4 = acc9.done();
  }
  const zf::S s15 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s14;
  {
    zf::Acc acc19(st);
    for (zf::Arcs it16(st, s15); it16.next();) {
      rt.tick();
      const zf::Label h17 = it16.label;
      const zf::S t18 = it16.target;
      zf::Key k21(1398465586);
      k21.add(-729956868);
      k21.add(h17);
      k21.add(t18);
      k21.add(a0);
      k21.add(b1);
      zf::S r20;
      if (!rt.look(k21, r20)) {
        const zf::Path hp22 = zf::Path::one(h17);
        const zf::Path p23 = zf::Path::cat(a0, hp22);
        const zf::S s24 = r0(rt, p23, t18, b1);
        r20 = s24;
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
  zf::Key k25(-2);
  k25.add(a0);
  k25.add(b0);
  k25.add(b1);
  zf::S res26;
  if (rt.look(k25, res26)) return res26;
  const zf::S s27 = st.unwrap(b1, K[3]);
  const zf::S s28 = st.unwrap(b1, K[4]);
  const zf::Path p29 = zf::Path::cat(K[4], a0);
  const zf::S s30 = st.unwrap(b1, p29);
  const zf::S s31 = r2(rt, zf::mat(st, zf::res(st, zf::base(s28), zf::base(s30))));
  const zf::S s32 = r2(rt, zf::mat(st, zf::res(st, zf::base(s27), zf::base(s31))));
  const zf::S s33 = st.unwrap(b1, K[5]);
  res26 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::base(s32), zf::base(s30)), zf::base(s33)), a0));
  rt.keep(k25, res26);
  return res26;
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k34(-3);
  k34.add(b0);
  zf::S res35;
  if (rt.look(k34, res35)) return res35;
  const zf::S s37 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s36;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, s37); it38.next();) {
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      zf::Key k43(-2010592734);
      k43.add(-369325894);
      k43.add(h39);
      k43.add(t40);
      zf::S r42;
      if (!rt.look(k43, r42)) {
        r42 = t40;
        rt.keep(k43, r42);
      }
      acc41.add(r42);
    }
    s36 = acc41.done();
  }
  const zf::S s45 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s44;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, s45); it46.next();) {
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      zf::Key k51(-308150264);
      k51.add(325670229);
      k51.add(h47);
      k51.add(t48);
      zf::S r50;
      if (!rt.look(k51, r50)) {
        const zf::S s52 = r2(rt, t48);
        r50 = s52;
        rt.keep(k51, r50);
      }
      acc49.add(r50);
    }
    s44 = acc49.done();
  }
  res35 = zf::mat(st, zf::uni(zf::base(s36), zf::base(s44)));
  rt.keep(k34, res35);
  return res35;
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
  {"f004b2a790d6cde5c967", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
