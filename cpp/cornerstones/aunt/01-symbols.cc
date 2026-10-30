// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 6ba2233cbb1aafcf9f10
// inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "parent"
//   K[1] = "child"
//   K[2] = "female"
//   K[3] = "Aunt"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s7 = st.unwrap(M[1], K[0]);
  const zf::S s8 = st.unwrap(M[1], K[1]);
  const zf::S s12 = st.unwrap(M[1], K[2]);
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp9 = zf::Path::one(h3);
      const zf::Path p10 = zf::Path::cat(K[1], hp9);
      const zf::S s11 = st.unwrap(M[1], p10);
      const zf::S r6 = zf::mat(st, zf::inter(zf::sub(zf::tails_union(st, zf::res(st, zf::base(s7), zf::tails_union(st, zf::res(st, zf::base(s8), zf::base(s11))))), zf::base(s11)), zf::base(s12)));
      acc5.arc(h3, r6);
    }
    s1 = acc5.done();
  }
  return zf::mat(st, zf::wrap(zf::base(s1), K[3]));
}
}

static const zf::Program programs[] = {
  {"6ba2233cbb1aafcf9f10", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
