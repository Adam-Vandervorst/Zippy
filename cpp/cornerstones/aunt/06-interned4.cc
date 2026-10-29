// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target interned4 (bytes dialect), transpiled from 06-interned4.zippy; program key 7d6211f2e27b79d02e53
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "00.00.00.0b"
//   c.consts[1] = "00.00.00.08"
//   c.consts[2] = "00.00.00.09"
//   c.consts[3] = "00.00.00.01"
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { const zf::P* p0; };
struct E3 { const zf::P* p0; const zf::P* p1; };
struct E4 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8) {
  zf::S s9 = c.unwrap(c.mens[0], c.consts[0]);
  zf::S s10 = c.unwrap(c.mens[0], c.consts[1]);
  zf::P p11 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p12 = zf::Ctx::cat(p11, (*e.p2));
  zf::P p13 = zf::Ctx::cat(p12, h7);
  zf::P p14 = zf::Ctx::cat(c.consts[1], p13);
  zf::S s15 = c.unwrap(c.mens[0], p14);
  zf::S s16 = c.restrict_(s10, s15);
  zf::S s17 = c.tails_union(s16);
  zf::S s18 = c.tails_union(s17);
  zf::S s19 = c.tails_union(s18);
  zf::S s20 = c.tails_union(s19);
  zf::S s21 = c.restrict_(s9, s20);
  zf::S s22 = c.tails_union(s21);
  zf::S s23 = c.tails_union(s22);
  zf::S s24 = c.tails_union(s23);
  zf::S s25 = c.tails_union(s24);
  zf::S s26 = c.sub(s25, s15);
  zf::S s27 = c.unwrap(c.mens[0], c.consts[2]);
  zf::S s28 = c.inter(s26, s27);
  zf::S s29 = c.wrap(s28, p13);
  return s29;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6) {
  const E4 e30 = E4{&(*e.p0), &(*e.p1), &h5};
  zf::S s31 = c.iter_m(4, t6, {c.mens[0]}, {&(*e.p0), &(*e.p1), &h5}, [&](const zf::P& h7, zf::S t8) -> zf::S { return f4(c, e30, h7, t8); });
  return s31;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4) {
  const E3 e32 = E3{&(*e.p0), &h3};
  zf::S s33 = c.iter_m(3, t4, {c.mens[0]}, {&(*e.p0), &h3}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f3(c, e32, h5, t6); });
  return s33;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2) {
  const E2 e34 = E2{&h1};
  zf::S s35 = c.iter_m(2, t2, {c.mens[0]}, {&h1}, [&](const zf::P& h3, zf::S t4) -> zf::S { return f2(c, e34, h3, t4); });
  return s35;
}
zf::S run(zf::Ctx& c) {
  const E1 e36 = E1{};
  zf::S s37 = c.iter_m(1, c.mens[1], {c.mens[0]}, {}, [&](const zf::P& h1, zf::S t2) -> zf::S { return f1(c, e36, h1, t2); });
  zf::S s38 = c.wrap(s37, c.consts[3]);
  return s38;
}
}

static const zf::Program programs[] = {
  {"7d6211f2e27b79d02e53", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
