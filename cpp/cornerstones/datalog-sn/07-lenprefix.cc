// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 8079ab09ff1a3211ab69
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-lenprefix.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{2};
static const zf::Path K1{1};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, b2); it3.next();) {
      if (!(it3.label == 1)) continue;
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::S s8 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(t5)));
      const zf::S s9 = st.unwrap(s8, K0);
      const zf::S s10 = st.unwrap(s8, K1);
      const zf::S s11 = zf::mat(st, zf::uni(zf::tails_union(st, zf::base(s9)), zf::base(s10)));
      const zf::S r7 = zf::mat(st, zf::wrap(zf::base(s11), K1));
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  zf::S s12;
  {
    zf::Acc acc16(st);
    for (zf::Arcs it13(st, b2); it13.next();) {
      if (!(it13.label == 2)) continue;
      rt.tick();
      const zf::Label h14 = it13.label;
      const zf::S t15 = it13.target;
      zf::S s18;
      {
        zf::Acc acc22(st);
        for (zf::Arcs it19(st, t15); it19.next();) {
          rt.tick();
          const zf::Label h20 = it19.label;
          const zf::S t21 = it19.target;
          const zf::S s24 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(t21)));
          const zf::S s25 = st.unwrap(s24, K0);
          const zf::S s26 = st.unwrap(s24, K1);
          const zf::S s27 = zf::mat(st, zf::uni(zf::tails_union(st, zf::base(s25)), zf::base(s26)));
          const zf::Path hp28 = zf::Path::one(h20);
          const zf::Path p29 = zf::Path::cat(K0, hp28);
          const zf::S r23 = zf::mat(st, zf::wrap(zf::base(s27), p29));
          acc22.add(r23);
        }
        s18 = acc22.done();
      }
      const zf::S r17 = s18;
      acc16.add(r17);
    }
    s12 = acc16.done();
  }
  const zf::S s30 = zf::mat(st, zf::sub(zf::uni(zf::base(s2), zf::base(s12)), zf::base(b1)));
  const zf::S s31 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s30))) == b1 && s30 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s30))), s30);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s31)));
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
  {"8079ab09ff1a3211ab69", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
