// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned4 (bytes dialect), transpiled from 06-interned4.zippy; program key 68b7f86c1f896608e64b
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "00.00.00.07"
//   c.lits[0]   = a literal, 6 paths
//   c.lits[1]   = a literal, 7 paths
//   c.lits[2]   = a literal, 6 paths
//   c.mens[0]   = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E4 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E5 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E6 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; zf::S m0; };
struct E7 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; zf::S m0; };
struct E8 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; zf::S m0; };
struct E9 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E10 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E11 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E12 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E13 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E14 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E15 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E17 { };
struct E18 { const zf::P* p0; };
struct E19 { const zf::P* p0; const zf::P* p1; };
struct E20 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E21 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E22 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; };
struct E23 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; };
struct E24 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; };
struct E25 { zf::S m0; };
struct E26 { const zf::P* p0; zf::S m0; };
struct E27 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E28 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E29 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E30 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; zf::S m0; };
struct E31 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; zf::S m0; };
struct E32 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; zf::S m0; };
struct E33 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E34 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E35 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E36 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E37 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E38 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E39 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E40 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
static zf::S r0(zf::Ctx& c, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, const zf::P& a1);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h35, zf::S t36);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h33, zf::S t34);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h31, zf::S t32);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h29, zf::S t30);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h62, zf::S t63);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h60, zf::S t61);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h58, zf::S t59);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h56, zf::S t57);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h17, zf::S t18);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h15, zf::S t16);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h13, zf::S t14);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h11, zf::S t12);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h9, zf::S t10);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h7, zf::S t8);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h5, zf::S t6);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h3, zf::S t4);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h111, zf::S t112);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h109, zf::S t110);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h107, zf::S t108);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h105, zf::S t106);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h103, zf::S t104);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h101, zf::S t102);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h99, zf::S t100);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h97, zf::S t98);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h168, zf::S t169);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h166, zf::S t167);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h164, zf::S t165);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h162, zf::S t163);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h195, zf::S t196);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h193, zf::S t194);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h191, zf::S t192);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h189, zf::S t190);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h150, zf::S t151);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h148, zf::S t149);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h146, zf::S t147);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h144, zf::S t145);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h142, zf::S t143);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h140, zf::S t141);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h138, zf::S t139);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h136, zf::S t137);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h35, zf::S t36) {
  zf::P p37 = zf::Ctx::cat((*e.p4), (*e.p5));
  zf::P p38 = zf::Ctx::cat(p37, (*e.p6));
  zf::P p39 = zf::Ctx::cat(p38, (*e.p7));
  zf::P p40 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p41 = zf::Ctx::cat(p40, (*e.p2));
  zf::P p42 = zf::Ctx::cat(p41, (*e.p3));
  zf::P p43 = zf::Ctx::cat(p39, p42);
  zf::S s44 = c.single(p43);
  return s44;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h33, zf::S t34) {
  const E12 e45 = E12{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s46 = c.iter_m(13, t34, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f12(c, e45, h35, t36); });
  return s46;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h31, zf::S t32) {
  const E11 e47 = E11{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s48 = c.iter_m(12, t32, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f11(c, e47, h33, t34); });
  return s48;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h29, zf::S t30) {
  const E10 e49 = E10{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s50 = c.iter_m(11, t30, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h31, zf::S t32) -> zf::S { return f10(c, e49, h31, t32); });
  return s50;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h62, zf::S t63) {
  zf::P p64 = zf::Ctx::cat((*e.p4), (*e.p5));
  zf::P p65 = zf::Ctx::cat(p64, (*e.p6));
  zf::P p66 = zf::Ctx::cat(p65, (*e.p7));
  zf::P p67 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p68 = zf::Ctx::cat(p67, (*e.p2));
  zf::P p69 = zf::Ctx::cat(p68, (*e.p3));
  zf::P p70 = zf::Ctx::cat(p66, p69);
  zf::S s71 = c.single(p70);
  return s71;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h60, zf::S t61) {
  const E16 e72 = E16{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s73 = c.iter_m(17, t61, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h62, zf::S t63) -> zf::S { return f16(c, e72, h62, t63); });
  return s73;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h58, zf::S t59) {
  const E15 e74 = E15{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s75 = c.iter_m(16, t59, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h60, zf::S t61) -> zf::S { return f15(c, e74, h60, t61); });
  return s75;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h56, zf::S t57) {
  const E14 e76 = E14{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s77 = c.iter_m(15, t57, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h58, zf::S t59) -> zf::S { return f14(c, e76, h58, t59); });
  return s77;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h17, zf::S t18) {
  zf::P p19 = zf::Ctx::cat((*e.p3), (*e.p4));
  zf::P p20 = zf::Ctx::cat(p19, (*e.p5));
  zf::P p21 = zf::Ctx::cat(p20, (*e.p6));
  zf::P p22 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p23 = zf::Ctx::cat(p22, (*e.p2));
  zf::P p24 = zf::Ctx::cat(p23, h17);
  zf::S s25 = r1(c, p21, p24);
  zf::S s26 = c.unwrap(e.m0, c.consts[0]);
  zf::S s27 = c.inter(s25, s26);
  zf::S s28 = c.range(s27, 2, 3);
  const E9 e51 = E9{&(*e.p0), &(*e.p1), &(*e.p2), &h17, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6)};
  zf::S s52 = c.iter_m(10, s28, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h17}, [&](const zf::P& h29, zf::S t30) -> zf::S { return f9(c, e51, h29, t30); });
  zf::S s53 = r1(c, p21, p24);
  zf::S s54 = c.inter(s53, s26);
  zf::S s55 = c.range(s54, 3, 4);
  const E13 e78 = E13{&(*e.p0), &(*e.p1), &(*e.p2), &h17, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6)};
  zf::S s79 = c.iter_m(14, s55, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h17}, [&](const zf::P& h56, zf::S t57) -> zf::S { return f13(c, e78, h56, t57); });
  zf::S s80 = c.sub(s52, s79);
  return s80;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h15, zf::S t16) {
  const E8 e81 = E8{&(*e.p0), &(*e.p1), &h15, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), e.m0};
  zf::S s82 = c.iter_m(9, t16, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h15}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f8(c, e81, h17, t18); });
  return s82;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h13, zf::S t14) {
  const E7 e83 = E7{&(*e.p0), &h13, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), e.m0};
  zf::S s84 = c.iter_m(8, t14, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h13}, [&](const zf::P& h15, zf::S t16) -> zf::S { return f7(c, e83, h15, t16); });
  return s84;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h11, zf::S t12) {
  const E6 e85 = E6{&h11, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), e.m0};
  zf::S s86 = c.iter_m(7, t12, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h11}, [&](const zf::P& h13, zf::S t14) -> zf::S { return f6(c, e85, h13, t14); });
  return s86;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h9, zf::S t10) {
  const E5 e87 = E5{&(*e.p0), &(*e.p1), &(*e.p2), &h9, e.m0};
  zf::S s88 = c.iter_m(6, t10, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &h9}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f5(c, e87, h11, t12); });
  return s88;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h7, zf::S t8) {
  const E4 e89 = E4{&(*e.p0), &(*e.p1), &h7, e.m0};
  zf::S s90 = c.iter_m(5, t8, {e.m0}, {&(*e.p0), &(*e.p1), &h7}, [&](const zf::P& h9, zf::S t10) -> zf::S { return f4(c, e89, h9, t10); });
  return s90;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h5, zf::S t6) {
  const E3 e91 = E3{&(*e.p0), &h5, e.m0};
  zf::S s92 = c.iter_m(4, t6, {e.m0}, {&(*e.p0), &h5}, [&](const zf::P& h7, zf::S t8) -> zf::S { return f3(c, e91, h7, t8); });
  return s92;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h3, zf::S t4) {
  const E2 e93 = E2{&h3, e.m0};
  zf::S s94 = c.iter_m(3, t4, {e.m0}, {&h3}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f2(c, e93, h5, t6); });
  return s94;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h111, zf::S t112) {
  zf::P p113 = zf::Ctx::cat((*e.p1), (*e.p2));
  zf::P p114 = zf::Ctx::cat(p113, (*e.p3));
  zf::P p115 = zf::Ctx::cat(p114, (*e.p4));
  zf::P p116 = zf::Ctx::cat((*e.p5), (*e.p6));
  zf::P p117 = zf::Ctx::cat(p116, (*e.p0));
  zf::P p118 = zf::Ctx::cat(p117, h111);
  zf::S s119 = r1(c, p115, p118);
  return s119;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h109, zf::S t110) {
  const E24 e120 = E24{&h109, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5)};
  zf::S s121 = c.iter_m(25, t110, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h109}, [&](const zf::P& h111, zf::S t112) -> zf::S { return f24(c, e120, h111, t112); });
  return s121;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h107, zf::S t108) {
  const E23 e122 = E23{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h107};
  zf::S s123 = c.iter_m(24, t108, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h107}, [&](const zf::P& h109, zf::S t110) -> zf::S { return f23(c, e122, h109, t110); });
  return s123;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h105, zf::S t106) {
  const E22 e124 = E22{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h105};
  zf::S s125 = c.iter_m(23, t106, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h105}, [&](const zf::P& h107, zf::S t108) -> zf::S { return f22(c, e124, h107, t108); });
  return s125;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h103, zf::S t104) {
  const E21 e126 = E21{&(*e.p0), &(*e.p1), &(*e.p2), &h103};
  zf::S s127 = c.iter_m(22, t104, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &h103}, [&](const zf::P& h105, zf::S t106) -> zf::S { return f21(c, e126, h105, t106); });
  return s127;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h101, zf::S t102) {
  const E20 e128 = E20{&(*e.p0), &(*e.p1), &h101};
  zf::S s129 = c.iter_m(21, t102, {}, {&(*e.p0), &(*e.p1), &h101}, [&](const zf::P& h103, zf::S t104) -> zf::S { return f20(c, e128, h103, t104); });
  return s129;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h99, zf::S t100) {
  const E19 e130 = E19{&(*e.p0), &h99};
  zf::S s131 = c.iter_m(20, t100, {}, {&(*e.p0), &h99}, [&](const zf::P& h101, zf::S t102) -> zf::S { return f19(c, e130, h101, t102); });
  return s131;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h97, zf::S t98) {
  const E18 e132 = E18{&h97};
  zf::S s133 = c.iter_m(19, t98, {}, {&h97}, [&](const zf::P& h99, zf::S t100) -> zf::S { return f18(c, e132, h99, t100); });
  return s133;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h168, zf::S t169) {
  zf::P p170 = zf::Ctx::cat((*e.p4), (*e.p5));
  zf::P p171 = zf::Ctx::cat(p170, (*e.p6));
  zf::P p172 = zf::Ctx::cat(p171, (*e.p7));
  zf::P p173 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p174 = zf::Ctx::cat(p173, (*e.p2));
  zf::P p175 = zf::Ctx::cat(p174, (*e.p3));
  zf::P p176 = zf::Ctx::cat(p172, p175);
  zf::S s177 = c.single(p176);
  return s177;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h166, zf::S t167) {
  const E36 e178 = E36{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s179 = c.iter_m(37, t167, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h168, zf::S t169) -> zf::S { return f36(c, e178, h168, t169); });
  return s179;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h164, zf::S t165) {
  const E35 e180 = E35{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s181 = c.iter_m(36, t165, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h166, zf::S t167) -> zf::S { return f35(c, e180, h166, t167); });
  return s181;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h162, zf::S t163) {
  const E34 e182 = E34{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s183 = c.iter_m(35, t163, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h164, zf::S t165) -> zf::S { return f34(c, e182, h164, t165); });
  return s183;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h195, zf::S t196) {
  zf::P p197 = zf::Ctx::cat((*e.p4), (*e.p5));
  zf::P p198 = zf::Ctx::cat(p197, (*e.p6));
  zf::P p199 = zf::Ctx::cat(p198, (*e.p7));
  zf::P p200 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p201 = zf::Ctx::cat(p200, (*e.p2));
  zf::P p202 = zf::Ctx::cat(p201, (*e.p3));
  zf::P p203 = zf::Ctx::cat(p199, p202);
  zf::S s204 = c.single(p203);
  return s204;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h193, zf::S t194) {
  const E40 e205 = E40{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s206 = c.iter_m(41, t194, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h195, zf::S t196) -> zf::S { return f40(c, e205, h195, t196); });
  return s206;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h191, zf::S t192) {
  const E39 e207 = E39{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s208 = c.iter_m(40, t192, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h193, zf::S t194) -> zf::S { return f39(c, e207, h193, t194); });
  return s208;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h189, zf::S t190) {
  const E38 e209 = E38{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s210 = c.iter_m(39, t190, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)}, [&](const zf::P& h191, zf::S t192) -> zf::S { return f38(c, e209, h191, t192); });
  return s210;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h150, zf::S t151) {
  zf::P p152 = zf::Ctx::cat((*e.p3), (*e.p4));
  zf::P p153 = zf::Ctx::cat(p152, (*e.p5));
  zf::P p154 = zf::Ctx::cat(p153, (*e.p6));
  zf::P p155 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p156 = zf::Ctx::cat(p155, (*e.p2));
  zf::P p157 = zf::Ctx::cat(p156, h150);
  zf::S s158 = r1(c, p154, p157);
  zf::S s159 = c.unwrap(e.m0, c.consts[0]);
  zf::S s160 = c.inter(s158, s159);
  zf::S s161 = c.range(s160, 3, 4);
  const E33 e184 = E33{&(*e.p0), &(*e.p1), &(*e.p2), &h150, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6)};
  zf::S s185 = c.iter_m(34, s161, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h150}, [&](const zf::P& h162, zf::S t163) -> zf::S { return f33(c, e184, h162, t163); });
  zf::S s186 = r1(c, p154, p157);
  zf::S s187 = c.inter(s186, s159);
  zf::S s188 = c.range(s187, 4, 5);
  const E37 e211 = E37{&(*e.p0), &(*e.p1), &(*e.p2), &h150, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6)};
  zf::S s212 = c.iter_m(38, s188, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h150}, [&](const zf::P& h189, zf::S t190) -> zf::S { return f37(c, e211, h189, t190); });
  zf::S s213 = c.sub(s185, s212);
  return s213;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h148, zf::S t149) {
  const E32 e214 = E32{&(*e.p0), &(*e.p1), &h148, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), e.m0};
  zf::S s215 = c.iter_m(33, t149, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h148}, [&](const zf::P& h150, zf::S t151) -> zf::S { return f32(c, e214, h150, t151); });
  return s215;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h146, zf::S t147) {
  const E31 e216 = E31{&(*e.p0), &h146, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), e.m0};
  zf::S s217 = c.iter_m(32, t147, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h146}, [&](const zf::P& h148, zf::S t149) -> zf::S { return f31(c, e216, h148, t149); });
  return s217;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h144, zf::S t145) {
  const E30 e218 = E30{&h144, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), e.m0};
  zf::S s219 = c.iter_m(31, t145, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h144}, [&](const zf::P& h146, zf::S t147) -> zf::S { return f30(c, e218, h146, t147); });
  return s219;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h142, zf::S t143) {
  const E29 e220 = E29{&(*e.p0), &(*e.p1), &(*e.p2), &h142, e.m0};
  zf::S s221 = c.iter_m(30, t143, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &h142}, [&](const zf::P& h144, zf::S t145) -> zf::S { return f29(c, e220, h144, t145); });
  return s221;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h140, zf::S t141) {
  const E28 e222 = E28{&(*e.p0), &(*e.p1), &h140, e.m0};
  zf::S s223 = c.iter_m(29, t141, {e.m0}, {&(*e.p0), &(*e.p1), &h140}, [&](const zf::P& h142, zf::S t143) -> zf::S { return f28(c, e222, h142, t143); });
  return s223;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h138, zf::S t139) {
  const E27 e224 = E27{&(*e.p0), &h138, e.m0};
  zf::S s225 = c.iter_m(28, t139, {e.m0}, {&(*e.p0), &h138}, [&](const zf::P& h140, zf::S t141) -> zf::S { return f27(c, e224, h140, t141); });
  return s225;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h136, zf::S t137) {
  const E26 e226 = E26{&h136, e.m0};
  zf::S s227 = c.iter_m(27, t137, {e.m0}, {&h136}, [&](const zf::P& h138, zf::S t139) -> zf::S { return f26(c, e226, h138, t139); });
  return s227;
}
static zf::S r0(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {}, m)) return m;
  zf::S s2 = c.unwrap(b0, c.consts[0]);
  const E1 e95 = E1{b0};
  zf::S s96 = c.iter_m(2, s2, {b0}, {}, [&](const zf::P& h3, zf::S t4) -> zf::S { return f1(c, e95, h3, t4); });
  const E17 e134 = E17{};
  zf::S s135 = c.iter_m(18, s2, {}, {}, [&](const zf::P& h97, zf::S t98) -> zf::S { return f17(c, e134, h97, t98); });
  const E25 e228 = E25{b0};
  zf::S s229 = c.iter_m(26, s135, {b0}, {}, [&](const zf::P& h136, zf::S t137) -> zf::S { return f25(c, e228, h136, t137); });
  zf::S s230 = c.uni(s96, s229);
  zf::S s231 = c.wrap(s230, c.consts[0]);
  return c.keep(s231);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, const zf::P& a1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {}, {&a0, &a1}, m)) return m;
  zf::S s232 = c.unwrap(c.lits[0], a0);
  zf::S s233 = c.unwrap(c.lits[0], a1);
  zf::S s234 = c.comp(s232, s233);
  zf::S s235 = c.unwrap(c.lits[1], a1);
  zf::S s236 = c.comp(s232, s235);
  zf::S s237 = c.uni(s234, s236);
  zf::S s238 = c.unwrap(c.lits[2], a1);
  zf::S s239 = c.comp(s232, s238);
  zf::S s240 = c.uni(s237, s239);
  zf::S s241 = c.unwrap(c.lits[1], a0);
  zf::S s242 = c.comp(s241, s233);
  zf::S s243 = c.uni(s240, s242);
  zf::S s244 = c.comp(s241, s235);
  zf::S s245 = c.uni(s243, s244);
  zf::S s246 = c.comp(s241, s238);
  zf::S s247 = c.uni(s245, s246);
  zf::S s248 = c.unwrap(c.lits[2], a0);
  zf::S s249 = c.comp(s248, s233);
  zf::S s250 = c.uni(s247, s249);
  zf::S s251 = c.comp(s248, s235);
  zf::S s252 = c.uni(s250, s251);
  zf::S s253 = c.comp(s248, s238);
  zf::S s254 = c.uni(s252, s253);
  zf::S s255 = c.single(a0);
  zf::S s256 = c.single(a1);
  zf::S s257 = c.comp(s255, s256);
  zf::S s258 = c.sub(s254, s257);
  return c.keep(s258);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"68b7f86c1f896608e64b", &p0::run, 1, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
