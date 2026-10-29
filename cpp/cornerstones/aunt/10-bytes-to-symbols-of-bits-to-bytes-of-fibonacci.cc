// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), transpiled from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.zippy; program key 96006a249dc42b9b89dd
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "00.00.00.00.01.01"
//   c.consts[2] = "00"
//   c.consts[3] = "01"
//   c.consts[4] = "01.00.01.01"
//   c.consts[5] = "01.00.00.00.01.01"
//   c.consts[6] = "01.00.00.01.01"
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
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
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Ctx& c, zf::S b0);
static zf::S r4(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h22, zf::S t23);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h51, zf::S t52);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h58, zf::S t59);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h66, zf::S t67);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h73, zf::S t74);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6) {
  zf::P p7 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s8 = r0(c, p7, t6, e.m0);
  return s8;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14) {
  zf::P p15 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s16 = r1(c, p15, t14, e.m0);
  return s16;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h22, zf::S t23) {
  zf::P p24 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s25 = r0(c, p24, t23, e.m0);
  return s25;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31) {
  zf::P p32 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s33 = r2(c, p32, t31, e.m0);
  return s33;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h51, zf::S t52) {
  zf::S s53 = r3(c, t52);
  return s53;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h58, zf::S t59) {
  zf::S s60 = r4(c, t59);
  return s60;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h66, zf::S t67) {
  zf::S s68 = r3(c, t67);
  return s68;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h73, zf::S t74) {
  return t74;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1}, {&a0}, m)) return m;
  zf::S s3 = c.single(c.consts[2]);
  zf::S s4 = c.restrict_(b0, s3);
  const E1 e9 = E1{&a0, b1};
  zf::S s10 = c.iter_m(2, s4, {b1}, {&a0}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f1(c, e9, h5, t6); });
  zf::S s11 = c.single(c.consts[3]);
  zf::S s12 = c.restrict_(b0, s11);
  const E2 e17 = E2{&a0, b1};
  zf::S s18 = c.iter_m(3, s12, {b1}, {&a0}, [&](const zf::P& h13, zf::S t14) -> zf::S { return f2(c, e17, h13, t14); });
  zf::S s19 = c.uni(s10, s18);
  return c.keep(s19);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0, b1}, {&a0}, m)) return m;
  zf::S s20 = c.single(c.consts[2]);
  zf::S s21 = c.restrict_(b0, s20);
  const E3 e26 = E3{&a0, b1};
  zf::S s27 = c.iter_m(5, s21, {b1}, {&a0}, [&](const zf::P& h22, zf::S t23) -> zf::S { return f3(c, e26, h22, t23); });
  zf::S s28 = c.single(c.consts[3]);
  zf::S s29 = c.restrict_(b0, s28);
  const E4 e34 = E4{&a0, b1};
  zf::S s35 = c.iter_m(6, s29, {b1}, {&a0}, [&](const zf::P& h30, zf::S t31) -> zf::S { return f4(c, e34, h30, t31); });
  zf::S s36 = c.uni(s27, s35);
  return c.keep(s36);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(7, {b0, b1}, {&a0}, m)) return m;
  zf::S s37 = c.unwrap(b1, c.consts[4]);
  zf::S s38 = c.unwrap(b1, c.consts[5]);
  zf::P p39 = zf::Ctx::cat(c.consts[5], a0);
  zf::S s40 = c.unwrap(b1, p39);
  zf::S s41 = c.restrict_(s38, s40);
  zf::S s42 = r3(c, s41);
  zf::S s43 = c.restrict_(s37, s42);
  zf::S s44 = r3(c, s43);
  zf::S s45 = c.sub(s44, s40);
  zf::S s46 = c.unwrap(b1, c.consts[6]);
  zf::S s47 = c.inter(s45, s46);
  zf::S s48 = c.wrap(s47, a0);
  return c.keep(s48);
}
static zf::S r3(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(8, {b0}, {}, m)) return m;
  zf::S s49 = c.single(c.consts[2]);
  zf::S s50 = c.restrict_(b0, s49);
  const E5 e54 = E5{};
  zf::S s55 = c.iter_m(9, s50, {}, {}, [&](const zf::P& h51, zf::S t52) -> zf::S { return f5(c, e54, h51, t52); });
  zf::S s56 = c.single(c.consts[3]);
  zf::S s57 = c.restrict_(b0, s56);
  const E6 e61 = E6{};
  zf::S s62 = c.iter_m(10, s57, {}, {}, [&](const zf::P& h58, zf::S t59) -> zf::S { return f6(c, e61, h58, t59); });
  zf::S s63 = c.uni(s55, s62);
  return c.keep(s63);
}
static zf::S r4(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(11, {b0}, {}, m)) return m;
  zf::S s64 = c.single(c.consts[2]);
  zf::S s65 = c.restrict_(b0, s64);
  const E7 e69 = E7{};
  zf::S s70 = c.iter_m(12, s65, {}, {}, [&](const zf::P& h66, zf::S t67) -> zf::S { return f7(c, e69, h66, t67); });
  zf::S s71 = c.single(c.consts[3]);
  zf::S s72 = c.restrict_(b0, s71);
  const E8 e75 = E8{};
  zf::S s76 = c.iter_m(13, s72, {}, {}, [&](const zf::P& h73, zf::S t74) -> zf::S { return f8(c, e75, h73, t74); });
  zf::S s77 = c.uni(s70, s76);
  return c.keep(s77);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.consts[0], c.mens[1], c.mens[0]);
  zf::S s2 = c.wrap(s1, c.consts[1]);
  return s2;
}
}

static const zf::Program programs[] = {
  {"96006a249dc42b9b89dd", &p0::run, 7, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
