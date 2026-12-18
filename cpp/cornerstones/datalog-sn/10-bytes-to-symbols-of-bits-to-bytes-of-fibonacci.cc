// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 30daef3886f1caa4e70a
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1};
static const zf::Path K2{2};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, zf::S b0);
static zf::S r4(zf::Rt& rt, zf::S b0);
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
      const zf::Path p11 = zf::Path::cat(a0, K1);
      const zf::S s12 = r1(rt, p11, t8, b1);
      const zf::S r10 = s12;
      acc9.add(r10);
    }
    s5 = acc9.done();
  }
  zf::S s13;
  {
    zf::Acc acc17(st);
    for (zf::Arcs it14(st, b0); it14.next();) {
      if (!(it14.label == 2)) continue;
      rt.tick();
      const zf::Label h15 = it14.label;
      const zf::S t16 = it14.target;
      const zf::Path p19 = zf::Path::cat(a0, K2);
      const zf::S s20 = r2(rt, p19, t16, b1);
      const zf::S r18 = s20;
      acc17.add(r18);
    }
    s13 = acc17.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s13)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s21;
  {
    zf::Acc acc25(st);
    for (zf::Arcs it22(st, b0); it22.next();) {
      if (!(it22.label == 1)) continue;
      rt.tick();
      const zf::Label h23 = it22.label;
      const zf::S t24 = it22.target;
      const zf::Path p27 = zf::Path::cat(a0, K1);
      const zf::S s28 = r1(rt, p27, t24, b1);
      const zf::S r26 = s28;
      acc25.add(r26);
    }
    s21 = acc25.done();
  }
  zf::S s29;
  {
    zf::Acc acc33(st);
    for (zf::Arcs it30(st, b0); it30.next();) {
      if (!(it30.label == 2)) continue;
      rt.tick();
      const zf::Label h31 = it30.label;
      const zf::S t32 = it30.target;
      const zf::S s35 = r3(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(t32))));
      const zf::Path p36 = zf::Path::cat(a0, K2);
      const zf::S r34 = zf::mat(st, zf::wrap(zf::base(s35), p36));
      acc33.add(r34);
    }
    s29 = acc33.done();
  }
  return zf::mat(st, zf::uni(zf::base(s21), zf::base(s29)));
}
static zf::S r3(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s37;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, b0); it38.next();) {
      if (!(it38.label == 1)) continue;
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::S s43 = r3(rt, t40);
      const zf::S r42 = s43;
      acc41.add(r42);
    }
    s37 = acc41.done();
  }
  zf::S s44;
  {
    zf::Acc acc48(st);
    for (zf::Arcs it45(st, b0); it45.next();) {
      if (!(it45.label == 2)) continue;
      rt.tick();
      const zf::Label h46 = it45.label;
      const zf::S t47 = it45.target;
      const zf::S s50 = r4(rt, t47);
      const zf::S r49 = s50;
      acc48.add(r49);
    }
    s44 = acc48.done();
  }
  return zf::mat(st, zf::uni(zf::base(s37), zf::base(s44)));
}
static zf::S r4(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s51;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, b0); it52.next();) {
      if (!(it52.label == 1)) continue;
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::S s57 = r3(rt, t54);
      const zf::S r56 = s57;
      acc55.add(r56);
    }
    s51 = acc55.done();
  }
  zf::S s58;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, b0); it59.next();) {
      if (!(it59.label == 2)) continue;
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      const zf::S r63 = t61;
      acc62.add(r63);
    }
    s58 = acc62.done();
  }
  return zf::mat(st, zf::uni(zf::base(s51), zf::base(s58)));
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
  {"30daef3886f1caa4e70a", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
