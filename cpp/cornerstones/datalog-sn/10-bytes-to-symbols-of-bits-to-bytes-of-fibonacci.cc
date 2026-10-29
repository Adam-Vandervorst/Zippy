// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), transpiled from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.zippy; program key 0790cc9d74838eca9906
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "00"
//   c.consts[2] = "01"
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; zf::S m0; };
struct E4 { const zf::P* p0; zf::S m0; };
struct E5 { };
struct E6 { };
struct E7 { };
struct E8 { };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, zf::S b0);
static zf::S r6(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h19, zf::S t20);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h41, zf::S t42);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h53, zf::S t54);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h60, zf::S t61);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h68, zf::S t69);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h75, zf::S t76);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12) {
  zf::P p13 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s14 = r1(c, p13, t12, e.m0);
  return s14;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h19, zf::S t20) {
  zf::P p21 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s22 = r3(c, p21, t20, e.m0);
  return s22;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s36 = r1(c, p35, t34, e.m0);
  return s36;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h41, zf::S t42) {
  zf::P p43 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s44 = r4(c, p43, t42, e.m0);
  return s44;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h53, zf::S t54) {
  zf::S s55 = r5(c, t54);
  return s55;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h60, zf::S t61) {
  zf::S s62 = r6(c, t61);
  return s62;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h68, zf::S t69) {
  zf::S s70 = r5(c, t69);
  return s70;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h75, zf::S t76) {
  return t76;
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
  zf::S s17 = c.single(c.consts[2]);
  zf::S s18 = c.restrict_(b0, s17);
  const E2 e23 = E2{&a0, b1};
  zf::S s24 = c.iter_m(4, s18, {b1}, {&a0}, [&](const zf::P& h19, zf::S t20) -> zf::S { return f2(c, e23, h19, t20); });
  zf::S s25 = c.uni(s16, s24);
  return c.keep(s25);
}
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  zf::S s26 = r1(c, c.consts[0], b2, b0);
  zf::S s27 = c.sub(s26, b1);
  zf::S s28 = c.uni(b1, s27);
  if (!c.eq(s28, b1)) return c.keep(r0(c, b0, b1, b2));
  zf::S s29 = r1(c, c.consts[0], b2, b0);
  zf::S s30 = c.sub(s29, b1);
  if (!c.eq(s30, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(6, {b0, b1}, {&a0}, m)) return m;
  zf::S s31 = c.single(c.consts[1]);
  zf::S s32 = c.restrict_(b0, s31);
  const E3 e37 = E3{&a0, b1};
  zf::S s38 = c.iter_m(7, s32, {b1}, {&a0}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f3(c, e37, h33, t34); });
  zf::S s39 = c.single(c.consts[2]);
  zf::S s40 = c.restrict_(b0, s39);
  const E4 e45 = E4{&a0, b1};
  zf::S s46 = c.iter_m(8, s40, {b1}, {&a0}, [&](const zf::P& h41, zf::S t42) -> zf::S { return f4(c, e45, h41, t42); });
  zf::S s47 = c.uni(s38, s46);
  return c.keep(s47);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(9, {b0, b1}, {&a0}, m)) return m;
  zf::S s48 = c.restrict_(b1, b0);
  zf::S s49 = r5(c, s48);
  zf::S s50 = c.wrap(s49, a0);
  return c.keep(s50);
}
static zf::S r5(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(10, {b0}, {}, m)) return m;
  zf::S s51 = c.single(c.consts[1]);
  zf::S s52 = c.restrict_(b0, s51);
  const E5 e56 = E5{};
  zf::S s57 = c.iter_m(11, s52, {}, {}, [&](const zf::P& h53, zf::S t54) -> zf::S { return f5(c, e56, h53, t54); });
  zf::S s58 = c.single(c.consts[2]);
  zf::S s59 = c.restrict_(b0, s58);
  const E6 e63 = E6{};
  zf::S s64 = c.iter_m(12, s59, {}, {}, [&](const zf::P& h60, zf::S t61) -> zf::S { return f6(c, e63, h60, t61); });
  zf::S s65 = c.uni(s57, s64);
  return c.keep(s65);
}
static zf::S r6(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0}, {}, m)) return m;
  zf::S s66 = c.single(c.consts[1]);
  zf::S s67 = c.restrict_(b0, s66);
  const E7 e71 = E7{};
  zf::S s72 = c.iter_m(14, s67, {}, {}, [&](const zf::P& h68, zf::S t69) -> zf::S { return f7(c, e71, h68, t69); });
  zf::S s73 = c.single(c.consts[2]);
  zf::S s74 = c.restrict_(b0, s73);
  const E8 e77 = E8{};
  zf::S s78 = c.iter_m(15, s74, {}, {}, [&](const zf::P& h75, zf::S t76) -> zf::S { return f8(c, e77, h75, t76); });
  zf::S s79 = c.uni(s72, s78);
  return c.keep(s79);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"0790cc9d74838eca9906", &p0::run, 3, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
