// cornerstone temperature: a spatial range query: two prefix restrictions of a bit-coded world, unioned
// target bytes->symbols(cstring) (symbols dialect), transpiled from 12-bytes-to-symbols-of-cstring.zippy; program key 8c91881ab35defa0b9f9
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.lits[0]   = a literal, 2 paths
//   c.lits[1]   = a literal, 1 paths
//   c.mens[0]   = S"world", 16 paths
// value: 9 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.restrict_(c.mens[0], c.lits[0]);
  zf::S s2 = c.restrict_(c.mens[0], c.lits[1]);
  zf::S s3 = c.uni(s1, s2);
  return s3;
}
}

static const zf::Program programs[] = {
  {"8c91881ab35defa0b9f9", &p0::run, 0, 2, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
