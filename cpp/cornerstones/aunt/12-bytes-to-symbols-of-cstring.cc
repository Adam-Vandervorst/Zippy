// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(cstring) (symbols dialect), transpiled from 12-bytes-to-symbols-of-cstring.zippy; program key df48f450493e2bd38737
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "41.75.6e.74.00"
//   c.consts[2] = "00"
//   c.consts[3] = "70.61.72.65.6e.74.00"
//   c.consts[4] = "63.68.69.6c.64.00"
//   c.consts[5] = "66.65.6d.61.6c.65.00"
//   c.lits[0]   = a literal, 1 paths
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { };
struct E4 { };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h38, zf::S t39);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6) {
  zf::P p7 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s8 = r1(c, p7, t6, e.m0);
  return s8;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13) {
  zf::P p14 = zf::Ctx::cat((*e.p0), h12);
  zf::S s15 = r0(c, p14, t13, e.m0);
  return s15;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34) {
  return t34;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h38, zf::S t39) {
  zf::S s40 = r2(c, t39);
  return s40;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1}, {&a0}, m)) return m;
  zf::S s3 = c.single(c.consts[2]);
  zf::S s4 = c.restrict_(b0, s3);
  const E1 e9 = E1{&a0, b1};
  zf::S s10 = c.iter_m(2, s4, {b1}, {&a0}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f1(c, e9, h5, t6); });
  zf::S s11 = c.raff(b0, c.lits[0]);
  const E2 e16 = E2{&a0, b1};
  zf::S s17 = c.iter_m(3, s11, {b1}, {&a0}, [&](const zf::P& h12, zf::S t13) -> zf::S { return f2(c, e16, h12, t13); });
  zf::S s18 = c.uni(s10, s17);
  return c.keep(s18);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0, b1}, {&a0}, m)) return m;
  zf::S s19 = c.unwrap(b1, c.consts[3]);
  zf::S s20 = c.unwrap(b1, c.consts[4]);
  zf::P p21 = zf::Ctx::cat(c.consts[4], a0);
  zf::S s22 = c.unwrap(b1, p21);
  zf::S s23 = c.restrict_(s20, s22);
  zf::S s24 = r2(c, s23);
  zf::S s25 = c.restrict_(s19, s24);
  zf::S s26 = r2(c, s25);
  zf::S s27 = c.sub(s26, s22);
  zf::S s28 = c.unwrap(b1, c.consts[5]);
  zf::S s29 = c.inter(s27, s28);
  zf::S s30 = c.wrap(s29, a0);
  return c.keep(s30);
}
static zf::S r2(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0}, {}, m)) return m;
  zf::S s31 = c.single(c.consts[2]);
  zf::S s32 = c.restrict_(b0, s31);
  const E3 e35 = E3{};
  zf::S s36 = c.iter_m(6, s32, {}, {}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f3(c, e35, h33, t34); });
  zf::S s37 = c.raff(b0, c.lits[0]);
  const E4 e41 = E4{};
  zf::S s42 = c.iter_m(7, s37, {}, {}, [&](const zf::P& h38, zf::S t39) -> zf::S { return f4(c, e41, h38, t39); });
  zf::S s43 = c.uni(s36, s42);
  return c.keep(s43);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.consts[0], c.mens[1], c.mens[0]);
  zf::S s2 = c.wrap(s1, c.consts[1]);
  return s2;
}
}

static const zf::Program programs[] = {
  {"df48f450493e2bd38737", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
