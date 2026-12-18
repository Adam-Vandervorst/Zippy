// cornerstone temperature: a spatial range query: two prefix restrictions of a bit-coded world, unioned
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 700977609371d5260f2e
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"world", 16 paths
// value: 9 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Label L0d[] = {1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 1, 2, 2};
static const uint32_t L0e[] = {10, 29};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 2, 2, 1, 1, 2, 2};
static const uint32_t L1e[] = {8};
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
  {"700977609371d5260f2e", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
