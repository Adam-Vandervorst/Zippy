// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned1 (bytes dialect), transpiled from 07-interned1.zippy; program key 56f7b0461442bd18b34a
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { zf::S m0; };
struct E2 { zf::S m0; };
struct E3 { zf::S m0; };
struct E4 { zf::S m0; };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h2, zf::S t3);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h11, zf::S t12);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h21, zf::S t22);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h2, zf::S t3) {
  zf::S s4 = c.restrict_(e.m0, t3);
  zf::S s5 = c.tails_union(s4);
  zf::S s6 = c.wrap(s5, h2);
  return s6;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h11, zf::S t12) {
  zf::S s13 = c.restrict_(e.m0, t12);
  zf::S s14 = c.tails_union(s13);
  zf::S s15 = c.wrap(s14, h11);
  return s15;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h21, zf::S t22) {
  zf::S s23 = c.restrict_(e.m0, t22);
  zf::S s24 = c.tails_union(s23);
  zf::S s25 = c.wrap(s24, h21);
  return s25;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31) {
  zf::S s32 = c.restrict_(e.m0, t31);
  zf::S s33 = c.tails_union(s32);
  zf::S s34 = c.wrap(s33, h30);
  return s34;
}
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1, b2}, {}, m)) return m;
  const E1 e7 = E1{b0};
  zf::S s8 = c.iter_m(2, b2, {b0}, {}, [&](const zf::P& h2, zf::S t3) -> zf::S { return f1(c, e7, h2, t3); });
  zf::S s9 = c.sub(s8, b1);
  zf::S s10 = c.uni(b1, s9);
  const E2 e16 = E2{b0};
  zf::S s17 = c.iter_m(3, b2, {b0}, {}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f2(c, e16, h11, t12); });
  zf::S s18 = c.sub(s17, b1);
  zf::S s19 = r1s(c, b0, s10, s18);
  zf::S s20 = c.uni(b1, s19);
  return c.keep(s20);
}
static zf::S r1s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  const E3 e26 = E3{b0};
  zf::S s27 = c.iter_m(5, b2, {b0}, {}, [&](const zf::P& h21, zf::S t22) -> zf::S { return f3(c, e26, h21, t22); });
  zf::S s28 = c.sub(s27, b1);
  zf::S s29 = c.uni(b1, s28);
  if (!c.eq(s29, b1)) return c.keep(r0(c, b0, b1, b2));
  const E4 e35 = E4{b0};
  zf::S s36 = c.iter_m(6, b2, {b0}, {}, [&](const zf::P& h30, zf::S t31) -> zf::S { return f4(c, e35, h30, t31); });
  zf::S s37 = c.sub(s36, b1);
  if (!c.eq(s37, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"56f7b0461442bd18b34a", &p0::run, 0, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
