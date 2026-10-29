// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned1 (bytes dialect), transpiled from 07-interned1.zippy; program key 6ac41c5b754998dee7f5
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "04"
//   c.consts[1] = "01"
//   c.consts[2] = "ε"
//   c.consts[3] = "02"
//   c.consts[4] = "03"
//   c.lits[0]   = a literal, 10 paths
//   c.lits[1]   = a literal, 16 paths
//   c.lits[2]   = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { };
struct E3 { const zf::P* p0; zf::S m0; };
struct E4 { };
struct E5 { const zf::P* p0; };
struct E6 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E7 { };
struct E8 { const zf::P* p0; };
struct E9 { const zf::P* p0; const zf::P* p1; };
struct E10 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E11 { const zf::P* p0; const zf::P* p1; };
static zf::S r0(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h4, zf::S t5);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h17, zf::S t18);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h34, zf::S t35);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h29, zf::S t30);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h27, zf::S t28);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h56, zf::S t57);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h51, zf::S t52);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h49, zf::S t50);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h47, zf::S t48);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h73, zf::S t74);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h4, zf::S t5) {
  zf::S s6 = r0(c, h4, c.consts[1], c.consts[0]);
  zf::S s7 = c.uni(s6, zf::kEmpty);
  zf::S s8 = c.wrap(s7, c.consts[2]);
  zf::S s9 = c.wrap(s8, h4);
  return s9;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h17, zf::S t18) {
  zf::S s19 = r0(c, h17, c.consts[3], c.consts[0]);
  zf::S s20 = c.uni(s19, e.m0);
  zf::S s21 = c.wrap(s20, (*e.p0));
  zf::S s22 = c.wrap(s21, h17);
  return s22;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13) {
  zf::S s14 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s15 = c.unwrap(t13, c.consts[3]);
  zf::S s16 = c.sub(s14, s15);
  const E3 e23 = E3{&h12, t13};
  zf::S s24 = c.iter_m(3, s16, {t13}, {&h12}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f3(c, e23, h17, t18); });
  return s24;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h34, zf::S t35) {
  zf::S s36 = r0(c, h34, c.consts[4], c.consts[0]);
  zf::S s37 = c.uni(s36, e.m0);
  zf::P p38 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s39 = c.wrap(s37, p38);
  zf::S s40 = c.wrap(s39, h34);
  return s40;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h29, zf::S t30) {
  zf::S s31 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s32 = c.unwrap(t30, c.consts[4]);
  zf::S s33 = c.sub(s31, s32);
  const E6 e41 = E6{&(*e.p0), &h29, t30};
  zf::S s42 = c.iter_m(6, s33, {t30}, {&(*e.p0), &h29}, [&](const zf::P& h34, zf::S t35) -> zf::S { return f6(c, e41, h34, t35); });
  return s42;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h27, zf::S t28) {
  const E5 e43 = E5{&h27};
  zf::S s44 = c.iter_m(5, t28, {}, {&h27}, [&](const zf::P& h29, zf::S t30) -> zf::S { return f5(c, e43, h29, t30); });
  return s44;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h56, zf::S t57) {
  zf::S s58 = r0(c, h56, c.consts[0], c.consts[0]);
  zf::S s59 = c.uni(s58, e.m0);
  zf::P p60 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p61 = zf::Ctx::cat(p60, (*e.p2));
  zf::S s62 = c.wrap(s59, p61);
  zf::S s63 = c.wrap(s62, h56);
  return s63;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h51, zf::S t52) {
  zf::S s53 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s54 = c.unwrap(t52, c.consts[0]);
  zf::S s55 = c.sub(s53, s54);
  const E10 e64 = E10{&(*e.p0), &(*e.p1), &h51, t52};
  zf::S s65 = c.iter_m(10, s55, {t52}, {&(*e.p0), &(*e.p1), &h51}, [&](const zf::P& h56, zf::S t57) -> zf::S { return f10(c, e64, h56, t57); });
  return s65;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h49, zf::S t50) {
  const E9 e66 = E9{&(*e.p0), &h49};
  zf::S s67 = c.iter_m(9, t50, {}, {&(*e.p0), &h49}, [&](const zf::P& h51, zf::S t52) -> zf::S { return f9(c, e66, h51, t52); });
  return s67;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h47, zf::S t48) {
  const E8 e68 = E8{&h47};
  zf::S s69 = c.iter_m(8, t48, {}, {&h47}, [&](const zf::P& h49, zf::S t50) -> zf::S { return f8(c, e68, h49, t50); });
  return s69;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h73, zf::S t74) {
  zf::S s75 = c.single(h73);
  zf::S s76 = c.wrap(s75, (*e.p0));
  zf::S s77 = c.single((*e.p1));
  zf::S s78 = c.wrap(s77, h73);
  zf::S s79 = c.uni(s76, s78);
  zf::S s80 = c.unwrap(c.lits[1], (*e.p0));
  zf::S s81 = c.unwrap(s80, h73);
  zf::S s82 = c.unwrap(c.lits[1], (*e.p1));
  zf::S s83 = c.unwrap(s82, h73);
  zf::S s84 = c.comp(s81, s83);
  zf::S s85 = c.uni(s79, s84);
  zf::S s86 = c.unwrap(c.lits[2], (*e.p1));
  zf::S s87 = c.unwrap(s86, h73);
  zf::S s88 = c.comp(s81, s87);
  zf::S s89 = c.uni(s85, s88);
  zf::S s90 = c.unwrap(c.lits[2], (*e.p0));
  zf::S s91 = c.unwrap(s90, h73);
  zf::S s92 = c.comp(s91, s83);
  zf::S s93 = c.uni(s89, s92);
  zf::S s94 = c.comp(s91, s87);
  zf::S s95 = c.uni(s93, s94);
  return s95;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(11, {}, {&a0, &a1, &a2}, m)) return m;
  zf::S s72 = c.unwrap(c.lits[0], a2);
  const E11 e96 = E11{&a1, &a0};
  zf::S s97 = c.iter_m(12, s72, {}, {&a0, &a1}, [&](const zf::P& h73, zf::S t74) -> zf::S { return f11(c, e96, h73, t74); });
  zf::S s98 = c.comp(s72, s72);
  zf::S s99 = c.inter(s97, s98);
  return c.keep(s99);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s2 = c.unwrap(zf::kEmpty, c.consts[1]);
  zf::S s3 = c.sub(s1, s2);
  const E1 e10 = E1{};
  zf::S s11 = c.iter_m(1, s3, {}, {}, [&](const zf::P& h4, zf::S t5) -> zf::S { return f1(c, e10, h4, t5); });
  const E2 e25 = E2{};
  zf::S s26 = c.iter_m(2, s11, {}, {}, [&](const zf::P& h12, zf::S t13) -> zf::S { return f2(c, e25, h12, t13); });
  const E4 e45 = E4{};
  zf::S s46 = c.iter_m(4, s26, {}, {}, [&](const zf::P& h27, zf::S t28) -> zf::S { return f4(c, e45, h27, t28); });
  const E7 e70 = E7{};
  zf::S s71 = c.iter_m(7, s46, {}, {}, [&](const zf::P& h47, zf::S t48) -> zf::S { return f7(c, e70, h47, t48); });
  return s71;
}
}

static const zf::Program programs[] = {
  {"6ac41c5b754998dee7f5", &p0::run, 5, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
