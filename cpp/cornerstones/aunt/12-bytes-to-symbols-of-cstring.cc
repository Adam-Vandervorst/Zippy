// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 0a31a89df950a0c6e5a7
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{20, 8, 21, 12, 18, 23, 1};
static const zf::Path K2{10, 14, 15, 16, 11, 1};
static const zf::Path K3{13, 12, 17, 8, 16, 12, 1};
static const zf::Path K4{2, 24, 18, 23, 1};
static const zf::Path K5{1};
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r1(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s5 = zf::kEmpty;
  if (zf::has_depth_in(st, b0, 1, {1}, true)) {
    const zf::Path p6 = zf::Path::cat(a0, K5);
    const zf::Path p7 = zf::Path::cat(K2, p6);
    const zf::S s8 = st.unwrap(b1, p7);
    const zf::S s9 = r1(rt, zf::mat(st, zf::res(st, zf::base(b3), zf::base(s8))));
    const zf::S s10 = r1(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::base(s9))));
    const zf::S s11 = zf::mat(st, zf::inter(zf::sub(zf::base(s10), zf::base(s8)), zf::base(b4)));
    s5 = zf::mat(st, zf::wrap(zf::base(s11), p6));
  }
  zf::S s12;
  {
    zf::Acc acc16(st);
    for (zf::Arcs it13(st, b0); it13.next();) {
      if (it13.label == 1) continue;
      rt.tick();
      const zf::Label h14 = it13.label;
      const zf::S t15 = it13.target;
      const zf::Path hp18 = zf::Path::one(h14);
      const zf::Path p19 = zf::Path::cat(a0, hp18);
      const zf::S s20 = r0(rt, p19, t15, b1, b2, b3, b4);
      const zf::S r17 = s20;
      acc16.add(r17);
    }
    s12 = acc16.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s12)));
}
static zf::S r1(zf::Rt& rt, zf::S b0) {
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
      const zf::S r26 = t24;
      acc25.add(r26);
    }
    s21 = acc25.done();
  }
  zf::S s27;
  {
    zf::Acc acc31(st);
    for (zf::Arcs it28(st, b0); it28.next();) {
      if (it28.label == 1) continue;
      rt.tick();
      const zf::Label h29 = it28.label;
      const zf::S t30 = it28.target;
      const zf::S s33 = r1(rt, t30);
      const zf::S r32 = s33;
      acc31.add(r32);
    }
    s27 = acc31.done();
  }
  return zf::mat(st, zf::uni(zf::base(s21), zf::base(s27)));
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
  {"0a31a89df950a0c6e5a7", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
