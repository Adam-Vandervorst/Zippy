// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target cstring-unrolled (bytes dialect), transpiled from 05-cstring-unrolled.zippy; program key 3e48767f1ff6195394a6
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "00"
//   c.lits[0]   = a literal, 1 paths
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; zf::S m0; };
struct E4 { };
struct E5 { };
struct E6 { };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, zf::S b0);
static zf::S r6(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h18, zf::S t19);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h35, zf::S t36);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h43, zf::S t44);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h48, zf::S t49);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h56, zf::S t57);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12) {
  zf::P p13 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s14 = r3(c, p13, t12, e.m0);
  return s14;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h18, zf::S t19) {
  zf::P p20 = zf::Ctx::cat((*e.p0), h18);
  zf::S s21 = r4(c, p20, t19, e.m0);
  return s21;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h35, zf::S t36) {
  zf::P p37 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s38 = r3(c, p37, t36, e.m0);
  return s38;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h43, zf::S t44) {
  return t44;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h48, zf::S t49) {
  zf::S s50 = r6(c, t49);
  return s50;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h56, zf::S t57) {
  return t57;
}
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1, b2}, {}, m)) return m;
  zf::S s2 = r1(c, c.consts[0], b2, b0);
  zf::S s3 = c.sub(s2, b1);
  zf::S s4 = c.uni(b1, s3);
  zf::S s5 = r1(c, c.consts[0], b2, b0);
  zf::S s6 = c.sub(s5, b1);
  zf::S s7 = r2s(c, b0, s4, s6);
  zf::S s8 = c.uni(b1, s7);
  return c.keep(s8);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(2, {b0, b1}, {&a0}, m)) return m;
  zf::S s9 = c.single(c.consts[1]);
  zf::S s10 = c.restrict_(b0, s9);
  const E1 e15 = E1{&a0, b1};
  zf::S s16 = c.iter_m(3, s10, {b1}, {&a0}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f1(c, e15, h11, t12); });
  zf::S s17 = c.raff(b0, c.lits[0]);
  const E2 e22 = E2{&a0, b1};
  zf::S s23 = c.iter_m(4, s17, {b1}, {&a0}, [&](const zf::P& h18, zf::S t19) -> zf::S { return f2(c, e22, h18, t19); });
  zf::S s24 = c.uni(s16, s23);
  return c.keep(s24);
}
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  zf::S s25 = r1(c, c.consts[0], b2, b0);
  zf::S s26 = c.sub(s25, b1);
  zf::S s27 = c.uni(b1, s26);
  if (!c.eq(s27, b1)) return c.keep(r0(c, b0, b1, b2));
  zf::S s28 = r1(c, c.consts[0], b2, b0);
  zf::S s29 = c.sub(s28, b1);
  if (!c.eq(s29, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(6, {b0, b1}, {&a0}, m)) return m;
  zf::S s30 = c.restrict_(b1, b0);
  zf::S s31 = r5(c, s30);
  zf::S s32 = c.wrap(s31, a0);
  return c.keep(s32);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(7, {b0, b1}, {&a0}, m)) return m;
  zf::S s33 = c.single(c.consts[1]);
  zf::S s34 = c.restrict_(b0, s33);
  const E3 e39 = E3{&a0, b1};
  zf::S s40 = c.iter_m(8, s34, {b1}, {&a0}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f3(c, e39, h35, t36); });
  return c.keep(s40);
}
static zf::S r5(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(9, {b0}, {}, m)) return m;
  zf::S s41 = c.single(c.consts[1]);
  zf::S s42 = c.restrict_(b0, s41);
  const E4 e45 = E4{};
  zf::S s46 = c.iter_m(10, s42, {}, {}, [&](const zf::P& h43, zf::S t44) -> zf::S { return f4(c, e45, h43, t44); });
  zf::S s47 = c.raff(b0, c.lits[0]);
  const E5 e51 = E5{};
  zf::S s52 = c.iter_m(11, s47, {}, {}, [&](const zf::P& h48, zf::S t49) -> zf::S { return f5(c, e51, h48, t49); });
  zf::S s53 = c.uni(s46, s52);
  return c.keep(s53);
}
static zf::S r6(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {b0}, {}, m)) return m;
  zf::S s54 = c.single(c.consts[1]);
  zf::S s55 = c.restrict_(b0, s54);
  const E6 e58 = E6{};
  zf::S s59 = c.iter_m(13, s55, {}, {}, [&](const zf::P& h56, zf::S t57) -> zf::S { return f6(c, e58, h56, t57); });
  return c.keep(s59);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"3e48767f1ff6195394a6", &p0::run, 2, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
