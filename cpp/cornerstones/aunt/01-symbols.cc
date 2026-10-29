// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target symbols (symbols dialect), transpiled from 01-symbols.zippy; program key 505cfb570c79c74a2850
// inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "parent"
//   c.consts[1] = "child"
//   c.consts[2] = "female"
//   c.consts[3] = "Aunt"
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2) {
  zf::S s3 = c.unwrap(c.mens[0], c.consts[0]);
  zf::S s4 = c.unwrap(c.mens[0], c.consts[1]);
  zf::P p5 = zf::Ctx::cat(c.consts[1], h1);
  zf::S s6 = c.unwrap(c.mens[0], p5);
  zf::S s7 = c.restrict_(s4, s6);
  zf::S s8 = c.tails_union(s7);
  zf::S s9 = c.restrict_(s3, s8);
  zf::S s10 = c.tails_union(s9);
  zf::S s11 = c.sub(s10, s6);
  zf::S s12 = c.unwrap(c.mens[0], c.consts[2]);
  zf::S s13 = c.inter(s11, s12);
  zf::S s14 = c.wrap(s13, h1);
  return s14;
}
zf::S run(zf::Ctx& c) {
  const E1 e15 = E1{};
  zf::S s16 = c.iter_m(1, c.mens[1], {c.mens[0]}, {}, [&](const zf::P& h1, zf::S t2) -> zf::S { return f1(c, e15, h1, t2); });
  zf::S s17 = c.wrap(s16, c.consts[3]);
  return s17;
}
}

static const zf::Program programs[] = {
  {"505cfb570c79c74a2850", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
