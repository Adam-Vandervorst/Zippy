// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key b36c510bf76233631a16
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{2, 1, 2, 2};
static const zf::Path K2{2, 1, 1, 1, 2, 2};
static const zf::Path K3{2, 1, 1, 2, 2};
static const zf::Path K4{1, 1, 1, 1, 2, 2};
static const zf::Path K5{1};
static const zf::Path K6{2};
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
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
      const zf::Path p11 = zf::Path::cat(a0, K5);
      const zf::S s12 = r0(rt, p11, t8, b1, b2, b3, b4);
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
      const zf::Path p19 = zf::Path::cat(a0, K6);
      const zf::S s20 = r1(rt, p19, t16, b1, b2, b3, b4);
      const zf::S r18 = s20;
      acc17.add(r18);
    }
    s13 = acc17.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s13)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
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
      const zf::Path p27 = zf::Path::cat(a0, K5);
      const zf::S s28 = r0(rt, p27, t24, b1, b2, b3, b4);
      const zf::S r26 = s28;
      acc25.add(r26);
    }
    s21 = acc25.done();
  }
  zf::S s29 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {2}, true)) {
    const zf::Path p30 = zf::Path::cat(a0, K6);
    const zf::Path p31 = zf::Path::cat(K2, p30);
    const zf::S s32 = st.unwrap(b1, p31);
    const zf::S s33 = r2(rt, zf::mat(st, zf::res(st, zf::base(b3), zf::base(s32))));
    const zf::S s34 = r2(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::base(s33))));
    const zf::S s35 = zf::mat(st, zf::inter(zf::sub(zf::base(s34), zf::base(s32)), zf::base(b4)));
    s29 = zf::mat(st, zf::wrap(zf::base(s35), p30));
  }
  return zf::mat(st, zf::uni(zf::base(s21), zf::base(s29)));
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s36;
  {
    zf::Acc acc40(st);
    for (zf::Arcs it37(st, b0); it37.next();) {
      if (!(it37.label == 1)) continue;
      rt.tick();
      const zf::Label h38 = it37.label;
      const zf::S t39 = it37.target;
      const zf::S s42 = r2(rt, t39);
      const zf::S r41 = s42;
      acc40.add(r41);
    }
    s36 = acc40.done();
  }
  zf::S s43;
  {
    zf::Acc acc47(st);
    for (zf::Arcs it44(st, b0); it44.next();) {
      if (!(it44.label == 2)) continue;
      rt.tick();
      const zf::Label h45 = it44.label;
      const zf::S t46 = it44.target;
      const zf::S s49 = r3(rt, t46);
      const zf::S r48 = s49;
      acc47.add(r48);
    }
    s43 = acc47.done();
  }
  return zf::mat(st, zf::uni(zf::base(s36), zf::base(s43)));
}
static zf::S r3(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s50;
  {
    zf::Acc acc54(st);
    for (zf::Arcs it51(st, b0); it51.next();) {
      if (!(it51.label == 1)) continue;
      rt.tick();
      const zf::Label h52 = it51.label;
      const zf::S t53 = it51.target;
      const zf::S s56 = r2(rt, t53);
      const zf::S r55 = s56;
      acc54.add(r55);
    }
    s50 = acc54.done();
  }
  zf::S s57;
  {
    zf::Acc acc61(st);
    for (zf::Arcs it58(st, b0); it58.next();) {
      if (!(it58.label == 2)) continue;
      rt.tick();
      const zf::Label h59 = it58.label;
      const zf::S t60 = it58.target;
      const zf::S r62 = t60;
      acc61.add(r62);
    }
    s57 = acc61.done();
  }
  return zf::mat(st, zf::uni(zf::base(s50), zf::base(s57)));
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[1], K1);
  const zf::S s2 = st.unwrap(M[1], K2);
  const zf::S s3 = st.unwrap(M[1], K3);
  const zf::S s4 = r0(rt, K0, M[0], M[1], s1, s2, s3);
  return zf::mat(st, zf::wrap(zf::base(s4), K4));
}
}

static const zf::Program programs[] = {
  {"b36c510bf76233631a16", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
