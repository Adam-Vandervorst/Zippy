// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned1 (bytes dialect), transpiled from 07-interned1.zippy; program key 086dde7df5e168331dce
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "07"
//   c.lits[0]   = a literal, 6 paths
//   c.lits[1]   = a literal, 7 paths
//   c.lits[2]   = a literal, 6 paths
//   c.mens[0]   = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; const zf::P* p1; };
struct E4 { const zf::P* p0; const zf::P* p1; };
struct E5 { };
struct E6 { const zf::P* p0; };
struct E7 { zf::S m0; };
struct E8 { const zf::P* p0; zf::S m0; };
struct E9 { const zf::P* p0; const zf::P* p1; };
struct E10 { const zf::P* p0; const zf::P* p1; };
static zf::S r0(zf::Ctx& c, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, const zf::P& a1);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h11, zf::S t12);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h20, zf::S t21);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h5, zf::S t6);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h3, zf::S t4);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h33, zf::S t34);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h31, zf::S t32);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h48, zf::S t49);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h57, zf::S t58);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h42, zf::S t43);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h40, zf::S t41);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h11, zf::S t12) {
  zf::P p13 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s14 = c.single(p13);
  return s14;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h20, zf::S t21) {
  zf::P p22 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s23 = c.single(p22);
  return s23;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h5, zf::S t6) {
  zf::S s7 = r1(c, (*e.p0), h5);
  zf::S s8 = c.unwrap(e.m0, c.consts[0]);
  zf::S s9 = c.inter(s7, s8);
  zf::S s10 = c.range(s9, 2, 3);
  const E3 e15 = E3{&(*e.p0), &h5};
  zf::S s16 = c.iter_m(4, s10, {}, {&(*e.p0), &h5}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f3(c, e15, h11, t12); });
  zf::S s17 = r1(c, (*e.p0), h5);
  zf::S s18 = c.inter(s17, s8);
  zf::S s19 = c.range(s18, 3, 4);
  const E4 e24 = E4{&(*e.p0), &h5};
  zf::S s25 = c.iter_m(5, s19, {}, {&(*e.p0), &h5}, [&](const zf::P& h20, zf::S t21) -> zf::S { return f4(c, e24, h20, t21); });
  zf::S s26 = c.sub(s16, s25);
  return s26;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h3, zf::S t4) {
  const E2 e27 = E2{&h3, e.m0};
  zf::S s28 = c.iter_m(3, t4, {e.m0}, {&h3}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f2(c, e27, h5, t6); });
  return s28;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h33, zf::S t34) {
  zf::S s35 = r1(c, (*e.p0), h33);
  return s35;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h31, zf::S t32) {
  const E6 e36 = E6{&h31};
  zf::S s37 = c.iter_m(7, t32, {}, {&h31}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f6(c, e36, h33, t34); });
  return s37;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h48, zf::S t49) {
  zf::P p50 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s51 = c.single(p50);
  return s51;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h57, zf::S t58) {
  zf::P p59 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s60 = c.single(p59);
  return s60;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h42, zf::S t43) {
  zf::S s44 = r1(c, (*e.p0), h42);
  zf::S s45 = c.unwrap(e.m0, c.consts[0]);
  zf::S s46 = c.inter(s44, s45);
  zf::S s47 = c.range(s46, 3, 4);
  const E9 e52 = E9{&(*e.p0), &h42};
  zf::S s53 = c.iter_m(10, s47, {}, {&(*e.p0), &h42}, [&](const zf::P& h48, zf::S t49) -> zf::S { return f9(c, e52, h48, t49); });
  zf::S s54 = r1(c, (*e.p0), h42);
  zf::S s55 = c.inter(s54, s45);
  zf::S s56 = c.range(s55, 4, 5);
  const E10 e61 = E10{&(*e.p0), &h42};
  zf::S s62 = c.iter_m(11, s56, {}, {&(*e.p0), &h42}, [&](const zf::P& h57, zf::S t58) -> zf::S { return f10(c, e61, h57, t58); });
  zf::S s63 = c.sub(s53, s62);
  return s63;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h40, zf::S t41) {
  const E8 e64 = E8{&h40, e.m0};
  zf::S s65 = c.iter_m(9, t41, {e.m0}, {&h40}, [&](const zf::P& h42, zf::S t43) -> zf::S { return f8(c, e64, h42, t43); });
  return s65;
}
static zf::S r0(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {}, m)) return m;
  zf::S s2 = c.unwrap(b0, c.consts[0]);
  const E1 e29 = E1{b0};
  zf::S s30 = c.iter_m(2, s2, {b0}, {}, [&](const zf::P& h3, zf::S t4) -> zf::S { return f1(c, e29, h3, t4); });
  const E5 e38 = E5{};
  zf::S s39 = c.iter_m(6, s2, {}, {}, [&](const zf::P& h31, zf::S t32) -> zf::S { return f5(c, e38, h31, t32); });
  const E7 e66 = E7{b0};
  zf::S s67 = c.iter_m(8, s39, {b0}, {}, [&](const zf::P& h40, zf::S t41) -> zf::S { return f7(c, e66, h40, t41); });
  zf::S s68 = c.uni(s30, s67);
  zf::S s69 = c.wrap(s68, c.consts[0]);
  return c.keep(s69);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, const zf::P& a1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {}, {&a0, &a1}, m)) return m;
  zf::S s70 = c.unwrap(c.lits[0], a0);
  zf::S s71 = c.unwrap(c.lits[0], a1);
  zf::S s72 = c.comp(s70, s71);
  zf::S s73 = c.unwrap(c.lits[1], a1);
  zf::S s74 = c.comp(s70, s73);
  zf::S s75 = c.uni(s72, s74);
  zf::S s76 = c.unwrap(c.lits[2], a1);
  zf::S s77 = c.comp(s70, s76);
  zf::S s78 = c.uni(s75, s77);
  zf::S s79 = c.unwrap(c.lits[1], a0);
  zf::S s80 = c.comp(s79, s71);
  zf::S s81 = c.uni(s78, s80);
  zf::S s82 = c.comp(s79, s73);
  zf::S s83 = c.uni(s81, s82);
  zf::S s84 = c.comp(s79, s76);
  zf::S s85 = c.uni(s83, s84);
  zf::S s86 = c.unwrap(c.lits[2], a0);
  zf::S s87 = c.comp(s86, s71);
  zf::S s88 = c.uni(s85, s87);
  zf::S s89 = c.comp(s86, s73);
  zf::S s90 = c.uni(s88, s89);
  zf::S s91 = c.comp(s86, s76);
  zf::S s92 = c.uni(s90, s91);
  zf::S s93 = c.single(a0);
  zf::S s94 = c.single(a1);
  zf::S s95 = c.comp(s93, s94);
  zf::S s96 = c.sub(s92, s95);
  return c.keep(s96);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"086dde7df5e168331dce", &p0::run, 1, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
