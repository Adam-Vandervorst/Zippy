// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned4 (bytes dialect), transpiled from 06-interned4.zippy; program key 888b741d1f610b866c35
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E4 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E5 { zf::S m0; };
struct E6 { const zf::P* p0; zf::S m0; };
struct E7 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E8 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E9 { zf::S m0; };
struct E10 { const zf::P* p0; zf::S m0; };
struct E11 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E12 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E13 { zf::S m0; };
struct E14 { const zf::P* p0; zf::S m0; };
struct E15 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h8, zf::S t9);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h6, zf::S t7);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h4, zf::S t5);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h2, zf::S t3);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h35, zf::S t36);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h33, zf::S t34);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h31, zf::S t32);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h29, zf::S t30);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h63, zf::S t64);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h61, zf::S t62);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h59, zf::S t60);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h57, zf::S t58);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h90, zf::S t91);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h88, zf::S t89);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h86, zf::S t87);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h84, zf::S t85);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h8, zf::S t9) {
  zf::S s10 = c.restrict_(e.m0, t9);
  zf::S s11 = c.tails_union(s10);
  zf::S s12 = c.tails_union(s11);
  zf::S s13 = c.tails_union(s12);
  zf::S s14 = c.tails_union(s13);
  zf::P p15 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p16 = zf::Ctx::cat(p15, (*e.p2));
  zf::P p17 = zf::Ctx::cat(p16, h8);
  zf::S s18 = c.wrap(s14, p17);
  return s18;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h6, zf::S t7) {
  const E4 e19 = E4{&(*e.p0), &(*e.p1), &h6, e.m0};
  zf::S s20 = c.iter_m(5, t7, {e.m0}, {&(*e.p0), &(*e.p1), &h6}, [&](const zf::P& h8, zf::S t9) -> zf::S { return f4(c, e19, h8, t9); });
  return s20;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h4, zf::S t5) {
  const E3 e21 = E3{&(*e.p0), &h4, e.m0};
  zf::S s22 = c.iter_m(4, t5, {e.m0}, {&(*e.p0), &h4}, [&](const zf::P& h6, zf::S t7) -> zf::S { return f3(c, e21, h6, t7); });
  return s22;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h2, zf::S t3) {
  const E2 e23 = E2{&h2, e.m0};
  zf::S s24 = c.iter_m(3, t3, {e.m0}, {&h2}, [&](const zf::P& h4, zf::S t5) -> zf::S { return f2(c, e23, h4, t5); });
  return s24;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h35, zf::S t36) {
  zf::S s37 = c.restrict_(e.m0, t36);
  zf::S s38 = c.tails_union(s37);
  zf::S s39 = c.tails_union(s38);
  zf::S s40 = c.tails_union(s39);
  zf::S s41 = c.tails_union(s40);
  zf::P p42 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p43 = zf::Ctx::cat(p42, (*e.p2));
  zf::P p44 = zf::Ctx::cat(p43, h35);
  zf::S s45 = c.wrap(s41, p44);
  return s45;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h33, zf::S t34) {
  const E8 e46 = E8{&(*e.p0), &(*e.p1), &h33, e.m0};
  zf::S s47 = c.iter_m(9, t34, {e.m0}, {&(*e.p0), &(*e.p1), &h33}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f8(c, e46, h35, t36); });
  return s47;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h31, zf::S t32) {
  const E7 e48 = E7{&(*e.p0), &h31, e.m0};
  zf::S s49 = c.iter_m(8, t32, {e.m0}, {&(*e.p0), &h31}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f7(c, e48, h33, t34); });
  return s49;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h29, zf::S t30) {
  const E6 e50 = E6{&h29, e.m0};
  zf::S s51 = c.iter_m(7, t30, {e.m0}, {&h29}, [&](const zf::P& h31, zf::S t32) -> zf::S { return f6(c, e50, h31, t32); });
  return s51;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h63, zf::S t64) {
  zf::S s65 = c.restrict_(e.m0, t64);
  zf::S s66 = c.tails_union(s65);
  zf::S s67 = c.tails_union(s66);
  zf::S s68 = c.tails_union(s67);
  zf::S s69 = c.tails_union(s68);
  zf::P p70 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p71 = zf::Ctx::cat(p70, (*e.p2));
  zf::P p72 = zf::Ctx::cat(p71, h63);
  zf::S s73 = c.wrap(s69, p72);
  return s73;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h61, zf::S t62) {
  const E12 e74 = E12{&(*e.p0), &(*e.p1), &h61, e.m0};
  zf::S s75 = c.iter_m(14, t62, {e.m0}, {&(*e.p0), &(*e.p1), &h61}, [&](const zf::P& h63, zf::S t64) -> zf::S { return f12(c, e74, h63, t64); });
  return s75;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h59, zf::S t60) {
  const E11 e76 = E11{&(*e.p0), &h59, e.m0};
  zf::S s77 = c.iter_m(13, t60, {e.m0}, {&(*e.p0), &h59}, [&](const zf::P& h61, zf::S t62) -> zf::S { return f11(c, e76, h61, t62); });
  return s77;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h57, zf::S t58) {
  const E10 e78 = E10{&h57, e.m0};
  zf::S s79 = c.iter_m(12, t58, {e.m0}, {&h57}, [&](const zf::P& h59, zf::S t60) -> zf::S { return f10(c, e78, h59, t60); });
  return s79;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h90, zf::S t91) {
  zf::S s92 = c.restrict_(e.m0, t91);
  zf::S s93 = c.tails_union(s92);
  zf::S s94 = c.tails_union(s93);
  zf::S s95 = c.tails_union(s94);
  zf::S s96 = c.tails_union(s95);
  zf::P p97 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p98 = zf::Ctx::cat(p97, (*e.p2));
  zf::P p99 = zf::Ctx::cat(p98, h90);
  zf::S s100 = c.wrap(s96, p99);
  return s100;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h88, zf::S t89) {
  const E16 e101 = E16{&(*e.p0), &(*e.p1), &h88, e.m0};
  zf::S s102 = c.iter_m(18, t89, {e.m0}, {&(*e.p0), &(*e.p1), &h88}, [&](const zf::P& h90, zf::S t91) -> zf::S { return f16(c, e101, h90, t91); });
  return s102;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h86, zf::S t87) {
  const E15 e103 = E15{&(*e.p0), &h86, e.m0};
  zf::S s104 = c.iter_m(17, t87, {e.m0}, {&(*e.p0), &h86}, [&](const zf::P& h88, zf::S t89) -> zf::S { return f15(c, e103, h88, t89); });
  return s104;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h84, zf::S t85) {
  const E14 e105 = E14{&h84, e.m0};
  zf::S s106 = c.iter_m(16, t85, {e.m0}, {&h84}, [&](const zf::P& h86, zf::S t87) -> zf::S { return f14(c, e105, h86, t87); });
  return s106;
}
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1, b2}, {}, m)) return m;
  const E1 e25 = E1{b0};
  zf::S s26 = c.iter_m(2, b2, {b0}, {}, [&](const zf::P& h2, zf::S t3) -> zf::S { return f1(c, e25, h2, t3); });
  zf::S s27 = c.sub(s26, b1);
  zf::S s28 = c.uni(b1, s27);
  const E5 e52 = E5{b0};
  zf::S s53 = c.iter_m(6, b2, {b0}, {}, [&](const zf::P& h29, zf::S t30) -> zf::S { return f5(c, e52, h29, t30); });
  zf::S s54 = c.sub(s53, b1);
  zf::S s55 = r1s(c, b0, s28, s54);
  zf::S s56 = c.uni(b1, s55);
  return c.keep(s56);
}
static zf::S r1s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(10, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  const E9 e80 = E9{b0};
  zf::S s81 = c.iter_m(11, b2, {b0}, {}, [&](const zf::P& h57, zf::S t58) -> zf::S { return f9(c, e80, h57, t58); });
  zf::S s82 = c.sub(s81, b1);
  zf::S s83 = c.uni(b1, s82);
  if (!c.eq(s83, b1)) return c.keep(r0(c, b0, b1, b2));
  const E13 e107 = E13{b0};
  zf::S s108 = c.iter_m(15, b2, {b0}, {}, [&](const zf::P& h84, zf::S t85) -> zf::S { return f13(c, e107, h84, t85); });
  zf::S s109 = c.sub(s108, b1);
  if (!c.eq(s109, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"888b741d1f610b866c35", &p0::run, 0, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
