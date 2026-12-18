// cornerstone temperature: a spatial range query: two prefix restrictions of a bit-coded world, unioned
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 85e1c35160a0612609cd
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"world", 16 paths
// value: 9 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-lenprefix.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Label L0d[] = {2, 49, 2, 49, 2, 49, 2, 50, 2, 49, 2, 49};
static const uint32_t L0e[] = {4, 12};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {2, 50, 2, 50};
static const uint32_t L1e[] = {4};
static zf::S L1 = zf::kEmpty;
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 2);
  L1 = rt.st.lit(L1d, L1e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  return zf::mat(st, zf::uni(zf::res(st, zf::base(M[0]), zf::base(L0)), zf::res(st, zf::base(M[0]), zf::base(L1))));
}
}

static const zf::Program programs[] = {
  {"85e1c35160a0612609cd", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
