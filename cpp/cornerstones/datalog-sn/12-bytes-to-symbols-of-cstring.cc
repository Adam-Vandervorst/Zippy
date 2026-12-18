// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 8d00d22c753b68dcd63a
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2 = r1(rt, K0, b2, b0);
  const zf::S s3 = zf::mat(st, zf::sub(zf::base(s2), zf::base(b1)));
  const zf::S s4 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))) == b1 && s3 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))), s3);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s4)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s5;
  {
    zf::Acc acc9(st);
    for (zf::Arcs it6(st, b0); it6.next();) {
      if (!(it6.label == 1)) continue;
      rt.tick();
      const zf::Label h7 = it6.label;
      const zf::S t8 = it6.target;
      const zf::S s11 = r2(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(t8))));
      const zf::Path p12 = zf::Path::cat(a0, K1);
      const zf::S r10 = zf::mat(st, zf::wrap(zf::base(s11), p12));
      acc9.add(r10);
    }
    s5 = acc9.done();
  }
  zf::S s13;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, b0); it14.next();) {
      if (it14.label == 1) continue;
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::Path hp19 = zf::Path::one(h15);
      const zf::Path p20 = zf::Path::cat(a0, hp19);
      const zf::S s21 = r1(rt, p20, t16, b1);
      const zf::S r18 = s21;
      acc17.add(r18);
    }
    s13 = acc17.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s13)));
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s22;
  {
    zf::Acc acc26(st);
    for (zf::Arcs it23(st, b0); it23.next();) {
      if (!(it23.label == 1)) continue;
      rt.tick();
      const zf::Label h24 = it23.label;
      const zf::S t25 = it23.target;
      const zf::S r27 = t25;
      acc26.add(r27);
    }
    s22 = acc26.done();
  }
  zf::S s28;
  {
    zf::Acc acc32(st);
    for (zf::Arcs it29(st, b0); it29.next();) {
      if (it29.label == 1) continue;
      rt.tick();
      const zf::Label h30 = it29.label;
      const zf::S t31 = it29.target;
      const zf::S s34 = r2(rt, t31);
      const zf::S r33 = s34;
      acc32.add(r33);
    }
    s28 = acc32.done();
  }
  return zf::mat(st, zf::uni(zf::base(s22), zf::base(s28)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"8d00d22c753b68dcd63a", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
