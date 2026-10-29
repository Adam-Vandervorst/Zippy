// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned4 (bytes dialect), transpiled from 06-interned4.zippy; program key 1b1b20dc97b8db85e1a8
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "00.00.00.04"
//   c.consts[1] = "00.00.00.01"
//   c.consts[2] = "ε"
//   c.consts[3] = "00.00.00.02"
//   c.consts[4] = "00.00.00.03"
//   c.lits[0]   = a literal, 10 paths
//   c.lits[1]   = a literal, 16 paths
//   c.lits[2]   = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { const zf::P* p0; };
struct E3 { const zf::P* p0; const zf::P* p1; };
struct E4 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E5 { };
struct E6 { const zf::P* p0; };
struct E7 { const zf::P* p0; const zf::P* p1; };
struct E8 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E9 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E10 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; zf::S m0; };
struct E11 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; zf::S m0; };
struct E12 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; zf::S m0; };
struct E13 { };
struct E14 { const zf::P* p0; };
struct E15 { const zf::P* p0; const zf::P* p1; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E17 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E18 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; };
struct E19 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; };
struct E20 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; };
struct E21 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; zf::S m0; };
struct E22 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; zf::S m0; };
struct E23 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; zf::S m0; };
struct E24 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; zf::S m0; };
struct E25 { };
struct E26 { const zf::P* p0; };
struct E27 { const zf::P* p0; const zf::P* p1; };
struct E28 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E29 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E30 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; };
struct E31 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; };
struct E32 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; };
struct E33 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E34 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; };
struct E35 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; };
struct E36 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; };
struct E37 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; zf::S m0; };
struct E38 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; zf::S m0; };
struct E39 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; zf::S m0; };
struct E40 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; zf::S m0; };
struct E41 { const zf::P* p0; const zf::P* p1; };
struct E42 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E43 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E44 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; };
static zf::S r0(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h10, zf::S t11);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h8, zf::S t9);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h6, zf::S t7);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h4, zf::S t5);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h44, zf::S t45);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h42, zf::S t43);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h40, zf::S t41);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h38, zf::S t39);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h33, zf::S t34);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h31, zf::S t32);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h29, zf::S t30);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h27, zf::S t28);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h97, zf::S t98);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h95, zf::S t96);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h93, zf::S t94);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h91, zf::S t92);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h86, zf::S t87);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h84, zf::S t85);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h82, zf::S t83);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h80, zf::S t81);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h78, zf::S t79);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h76, zf::S t77);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h74, zf::S t75);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h72, zf::S t73);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h170, zf::S t171);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h168, zf::S t169);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h166, zf::S t167);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h164, zf::S t165);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h159, zf::S t160);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h157, zf::S t158);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h155, zf::S t156);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h153, zf::S t154);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h151, zf::S t152);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h149, zf::S t150);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h147, zf::S t148);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h145, zf::S t146);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h143, zf::S t144);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h141, zf::S t142);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h139, zf::S t140);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h137, zf::S t138);
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h229, zf::S t230);
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h227, zf::S t228);
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h225, zf::S t226);
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h223, zf::S t224);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p13 = zf::Ctx::cat(p12, (*e.p2));
  zf::P p14 = zf::Ctx::cat(p13, h10);
  zf::S s15 = r0(c, p14, c.consts[1], c.consts[0]);
  zf::S s16 = c.uni(s15, zf::kEmpty);
  zf::S s17 = c.wrap(s16, c.consts[2]);
  zf::S s18 = c.wrap(s17, p14);
  return s18;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h8, zf::S t9) {
  const E4 e19 = E4{&(*e.p0), &(*e.p1), &h8};
  zf::S s20 = c.iter_m(4, t9, {}, {&(*e.p0), &(*e.p1), &h8}, [&](const zf::P& h10, zf::S t11) -> zf::S { return f4(c, e19, h10, t11); });
  return s20;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h6, zf::S t7) {
  const E3 e21 = E3{&(*e.p0), &h6};
  zf::S s22 = c.iter_m(3, t7, {}, {&(*e.p0), &h6}, [&](const zf::P& h8, zf::S t9) -> zf::S { return f3(c, e21, h8, t9); });
  return s22;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h4, zf::S t5) {
  const E2 e23 = E2{&h4};
  zf::S s24 = c.iter_m(2, t5, {}, {&h4}, [&](const zf::P& h6, zf::S t7) -> zf::S { return f2(c, e23, h6, t7); });
  return s24;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h44, zf::S t45) {
  zf::P p46 = zf::Ctx::cat((*e.p5), (*e.p6));
  zf::P p47 = zf::Ctx::cat(p46, (*e.p0));
  zf::P p48 = zf::Ctx::cat(p47, h44);
  zf::S s49 = r0(c, p48, c.consts[3], c.consts[0]);
  zf::S s50 = c.uni(s49, e.m0);
  zf::P p51 = zf::Ctx::cat((*e.p1), (*e.p2));
  zf::P p52 = zf::Ctx::cat(p51, (*e.p3));
  zf::P p53 = zf::Ctx::cat(p52, (*e.p4));
  zf::S s54 = c.wrap(s50, p53);
  zf::S s55 = c.wrap(s54, p48);
  return s55;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h42, zf::S t43) {
  const E12 e56 = E12{&h42, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), e.m0};
  zf::S s57 = c.iter_m(12, t43, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h42}, [&](const zf::P& h44, zf::S t45) -> zf::S { return f12(c, e56, h44, t45); });
  return s57;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h40, zf::S t41) {
  const E11 e58 = E11{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h40, e.m0};
  zf::S s59 = c.iter_m(11, t41, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h40}, [&](const zf::P& h42, zf::S t43) -> zf::S { return f11(c, e58, h42, t43); });
  return s59;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h38, zf::S t39) {
  const E10 e60 = E10{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h38, e.m0};
  zf::S s61 = c.iter_m(10, t39, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h38}, [&](const zf::P& h40, zf::S t41) -> zf::S { return f10(c, e60, h40, t41); });
  return s61;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h33, zf::S t34) {
  zf::S s35 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s36 = c.unwrap(t34, c.consts[3]);
  zf::S s37 = c.sub(s35, s36);
  const E9 e62 = E9{&(*e.p0), &(*e.p1), &(*e.p2), &h33, t34};
  zf::S s63 = c.iter_m(9, s37, {t34}, {&(*e.p0), &(*e.p1), &(*e.p2), &h33}, [&](const zf::P& h38, zf::S t39) -> zf::S { return f9(c, e62, h38, t39); });
  return s63;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h31, zf::S t32) {
  const E8 e64 = E8{&(*e.p0), &(*e.p1), &h31};
  zf::S s65 = c.iter_m(8, t32, {}, {&(*e.p0), &(*e.p1), &h31}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f8(c, e64, h33, t34); });
  return s65;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h29, zf::S t30) {
  const E7 e66 = E7{&(*e.p0), &h29};
  zf::S s67 = c.iter_m(7, t30, {}, {&(*e.p0), &h29}, [&](const zf::P& h31, zf::S t32) -> zf::S { return f7(c, e66, h31, t32); });
  return s67;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h27, zf::S t28) {
  const E6 e68 = E6{&h27};
  zf::S s69 = c.iter_m(6, t28, {}, {&h27}, [&](const zf::P& h29, zf::S t30) -> zf::S { return f6(c, e68, h29, t30); });
  return s69;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h97, zf::S t98) {
  zf::P p99 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p100 = zf::Ctx::cat(p99, (*e.p2));
  zf::P p101 = zf::Ctx::cat(p100, h97);
  zf::S s102 = r0(c, p101, c.consts[4], c.consts[0]);
  zf::S s103 = c.uni(s102, e.m0);
  zf::P p104 = zf::Ctx::cat((*e.p7), (*e.p8));
  zf::P p105 = zf::Ctx::cat(p104, (*e.p9));
  zf::P p106 = zf::Ctx::cat(p105, (*e.p10));
  zf::P p107 = zf::Ctx::cat((*e.p3), (*e.p4));
  zf::P p108 = zf::Ctx::cat(p107, (*e.p5));
  zf::P p109 = zf::Ctx::cat(p108, (*e.p6));
  zf::P p110 = zf::Ctx::cat(p106, p109);
  zf::S s111 = c.wrap(s103, p110);
  zf::S s112 = c.wrap(s111, p101);
  return s112;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h95, zf::S t96) {
  const E24 e113 = E24{&(*e.p0), &(*e.p1), &h95, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), e.m0};
  zf::S s114 = c.iter_m(24, t96, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h95}, [&](const zf::P& h97, zf::S t98) -> zf::S { return f24(c, e113, h97, t98); });
  return s114;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h93, zf::S t94) {
  const E23 e115 = E23{&(*e.p0), &h93, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), e.m0};
  zf::S s116 = c.iter_m(23, t94, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &h93}, [&](const zf::P& h95, zf::S t96) -> zf::S { return f23(c, e115, h95, t96); });
  return s116;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h91, zf::S t92) {
  const E22 e117 = E22{&h91, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), e.m0};
  zf::S s118 = c.iter_m(22, t92, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &h91}, [&](const zf::P& h93, zf::S t94) -> zf::S { return f22(c, e117, h93, t94); });
  return s118;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h86, zf::S t87) {
  zf::S s88 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s89 = c.unwrap(t87, c.consts[4]);
  zf::S s90 = c.sub(s88, s89);
  const E21 e119 = E21{&(*e.p0), &(*e.p1), &(*e.p2), &h86, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), t87};
  zf::S s120 = c.iter_m(21, s90, {t87}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h86}, [&](const zf::P& h91, zf::S t92) -> zf::S { return f21(c, e119, h91, t92); });
  return s120;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h84, zf::S t85) {
  const E20 e121 = E20{&(*e.p0), &(*e.p1), &h84, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5)};
  zf::S s122 = c.iter_m(20, t85, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h84}, [&](const zf::P& h86, zf::S t87) -> zf::S { return f20(c, e121, h86, t87); });
  return s122;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h82, zf::S t83) {
  const E19 e123 = E19{&(*e.p0), &h82, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4)};
  zf::S s124 = c.iter_m(19, t83, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h82}, [&](const zf::P& h84, zf::S t85) -> zf::S { return f19(c, e123, h84, t85); });
  return s124;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h80, zf::S t81) {
  const E18 e125 = E18{&h80, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3)};
  zf::S s126 = c.iter_m(18, t81, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h80}, [&](const zf::P& h82, zf::S t83) -> zf::S { return f18(c, e125, h82, t83); });
  return s126;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h78, zf::S t79) {
  const E17 e127 = E17{&(*e.p0), &(*e.p1), &(*e.p2), &h78};
  zf::S s128 = c.iter_m(17, t79, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &h78}, [&](const zf::P& h80, zf::S t81) -> zf::S { return f17(c, e127, h80, t81); });
  return s128;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h76, zf::S t77) {
  const E16 e129 = E16{&(*e.p0), &(*e.p1), &h76};
  zf::S s130 = c.iter_m(16, t77, {}, {&(*e.p0), &(*e.p1), &h76}, [&](const zf::P& h78, zf::S t79) -> zf::S { return f16(c, e129, h78, t79); });
  return s130;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h74, zf::S t75) {
  const E15 e131 = E15{&(*e.p0), &h74};
  zf::S s132 = c.iter_m(15, t75, {}, {&(*e.p0), &h74}, [&](const zf::P& h76, zf::S t77) -> zf::S { return f15(c, e131, h76, t77); });
  return s132;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h72, zf::S t73) {
  const E14 e133 = E14{&h72};
  zf::S s134 = c.iter_m(14, t73, {}, {&h72}, [&](const zf::P& h74, zf::S t75) -> zf::S { return f14(c, e133, h74, t75); });
  return s134;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h170, zf::S t171) {
  zf::P p172 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p173 = zf::Ctx::cat(p172, (*e.p2));
  zf::P p174 = zf::Ctx::cat(p173, h170);
  zf::S s175 = r0(c, p174, c.consts[0], c.consts[0]);
  zf::S s176 = c.uni(s175, e.m0);
  zf::P p177 = zf::Ctx::cat((*e.p11), (*e.p12));
  zf::P p178 = zf::Ctx::cat(p177, (*e.p13));
  zf::P p179 = zf::Ctx::cat(p178, (*e.p14));
  zf::P p180 = zf::Ctx::cat((*e.p7), (*e.p8));
  zf::P p181 = zf::Ctx::cat(p180, (*e.p9));
  zf::P p182 = zf::Ctx::cat(p181, (*e.p10));
  zf::P p183 = zf::Ctx::cat(p179, p182);
  zf::P p184 = zf::Ctx::cat((*e.p3), (*e.p4));
  zf::P p185 = zf::Ctx::cat(p184, (*e.p5));
  zf::P p186 = zf::Ctx::cat(p185, (*e.p6));
  zf::P p187 = zf::Ctx::cat(p183, p186);
  zf::S s188 = c.wrap(s176, p187);
  zf::S s189 = c.wrap(s188, p174);
  return s189;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h168, zf::S t169) {
  const E40 e190 = E40{&(*e.p0), &(*e.p1), &h168, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), e.m0};
  zf::S s191 = c.iter_m(40, t169, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h168}, [&](const zf::P& h170, zf::S t171) -> zf::S { return f40(c, e190, h170, t171); });
  return s191;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h166, zf::S t167) {
  const E39 e192 = E39{&(*e.p0), &h166, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), e.m0};
  zf::S s193 = c.iter_m(39, t167, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h166}, [&](const zf::P& h168, zf::S t169) -> zf::S { return f39(c, e192, h168, t169); });
  return s193;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h164, zf::S t165) {
  const E38 e194 = E38{&h164, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), e.m0};
  zf::S s195 = c.iter_m(38, t165, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h164}, [&](const zf::P& h166, zf::S t167) -> zf::S { return f38(c, e194, h166, t167); });
  return s195;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h159, zf::S t160) {
  zf::S s161 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s162 = c.unwrap(t160, c.consts[0]);
  zf::S s163 = c.sub(s161, s162);
  const E37 e196 = E37{&(*e.p0), &(*e.p1), &(*e.p2), &h159, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), t160};
  zf::S s197 = c.iter_m(37, s163, {t160}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h159}, [&](const zf::P& h164, zf::S t165) -> zf::S { return f37(c, e196, h164, t165); });
  return s197;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h157, zf::S t158) {
  const E36 e198 = E36{&(*e.p0), &(*e.p1), &h157, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9)};
  zf::S s199 = c.iter_m(36, t158, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h157}, [&](const zf::P& h159, zf::S t160) -> zf::S { return f36(c, e198, h159, t160); });
  return s199;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h155, zf::S t156) {
  const E35 e200 = E35{&(*e.p0), &h155, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8)};
  zf::S s201 = c.iter_m(35, t156, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &h155}, [&](const zf::P& h157, zf::S t158) -> zf::S { return f35(c, e200, h157, t158); });
  return s201;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h153, zf::S t154) {
  const E34 e202 = E34{&h153, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s203 = c.iter_m(34, t154, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &h153}, [&](const zf::P& h155, zf::S t156) -> zf::S { return f34(c, e202, h155, t156); });
  return s203;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h151, zf::S t152) {
  const E33 e204 = E33{&(*e.p0), &(*e.p1), &(*e.p2), &h151, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6)};
  zf::S s205 = c.iter_m(33, t152, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h151}, [&](const zf::P& h153, zf::S t154) -> zf::S { return f33(c, e204, h153, t154); });
  return s205;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h149, zf::S t150) {
  const E32 e206 = E32{&(*e.p0), &(*e.p1), &h149, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5)};
  zf::S s207 = c.iter_m(32, t150, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h149}, [&](const zf::P& h151, zf::S t152) -> zf::S { return f32(c, e206, h151, t152); });
  return s207;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h147, zf::S t148) {
  const E31 e208 = E31{&(*e.p0), &h147, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4)};
  zf::S s209 = c.iter_m(31, t148, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h147}, [&](const zf::P& h149, zf::S t150) -> zf::S { return f31(c, e208, h149, t150); });
  return s209;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h145, zf::S t146) {
  const E30 e210 = E30{&h145, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3)};
  zf::S s211 = c.iter_m(30, t146, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h145}, [&](const zf::P& h147, zf::S t148) -> zf::S { return f30(c, e210, h147, t148); });
  return s211;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h143, zf::S t144) {
  const E29 e212 = E29{&(*e.p0), &(*e.p1), &(*e.p2), &h143};
  zf::S s213 = c.iter_m(29, t144, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &h143}, [&](const zf::P& h145, zf::S t146) -> zf::S { return f29(c, e212, h145, t146); });
  return s213;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h141, zf::S t142) {
  const E28 e214 = E28{&(*e.p0), &(*e.p1), &h141};
  zf::S s215 = c.iter_m(28, t142, {}, {&(*e.p0), &(*e.p1), &h141}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f28(c, e214, h143, t144); });
  return s215;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h139, zf::S t140) {
  const E27 e216 = E27{&(*e.p0), &h139};
  zf::S s217 = c.iter_m(27, t140, {}, {&(*e.p0), &h139}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f27(c, e216, h141, t142); });
  return s217;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h137, zf::S t138) {
  const E26 e218 = E26{&h137};
  zf::S s219 = c.iter_m(26, t138, {}, {&h137}, [&](const zf::P& h139, zf::S t140) -> zf::S { return f26(c, e218, h139, t140); });
  return s219;
}
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h229, zf::S t230) {
  zf::P p231 = zf::Ctx::cat((*e.p2), (*e.p3));
  zf::P p232 = zf::Ctx::cat(p231, (*e.p4));
  zf::P p233 = zf::Ctx::cat(p232, h229);
  zf::S s234 = c.single(p233);
  zf::S s235 = c.wrap(s234, (*e.p0));
  zf::S s236 = c.single((*e.p1));
  zf::S s237 = c.wrap(s236, p233);
  zf::S s238 = c.uni(s235, s237);
  zf::S s239 = c.unwrap(c.lits[1], (*e.p0));
  zf::S s240 = c.unwrap(s239, p233);
  zf::S s241 = c.unwrap(c.lits[1], (*e.p1));
  zf::S s242 = c.unwrap(s241, p233);
  zf::S s243 = c.comp(s240, s242);
  zf::S s244 = c.uni(s238, s243);
  zf::S s245 = c.unwrap(c.lits[2], (*e.p1));
  zf::S s246 = c.unwrap(s245, p233);
  zf::S s247 = c.comp(s240, s246);
  zf::S s248 = c.uni(s244, s247);
  zf::S s249 = c.unwrap(c.lits[2], (*e.p0));
  zf::S s250 = c.unwrap(s249, p233);
  zf::S s251 = c.comp(s250, s242);
  zf::S s252 = c.uni(s248, s251);
  zf::S s253 = c.comp(s250, s246);
  zf::S s254 = c.uni(s252, s253);
  return s254;
}
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h227, zf::S t228) {
  const E44 e255 = E44{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h227};
  zf::S s256 = c.iter_m(45, t228, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h227}, [&](const zf::P& h229, zf::S t230) -> zf::S { return f44(c, e255, h229, t230); });
  return s256;
}
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h225, zf::S t226) {
  const E43 e257 = E43{&(*e.p0), &(*e.p1), &(*e.p2), &h225};
  zf::S s258 = c.iter_m(44, t226, {}, {&(*e.p0), &(*e.p1), &(*e.p2), &h225}, [&](const zf::P& h227, zf::S t228) -> zf::S { return f43(c, e257, h227, t228); });
  return s258;
}
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h223, zf::S t224) {
  const E42 e259 = E42{&(*e.p0), &(*e.p1), &h223};
  zf::S s260 = c.iter_m(43, t224, {}, {&(*e.p0), &(*e.p1), &h223}, [&](const zf::P& h225, zf::S t226) -> zf::S { return f42(c, e259, h225, t226); });
  return s260;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {}, {&a0, &a1, &a2}, m)) return m;
  zf::S s222 = c.unwrap(c.lits[0], a2);
  const E41 e261 = E41{&a1, &a0};
  zf::S s262 = c.iter_m(42, s222, {}, {&a0, &a1}, [&](const zf::P& h223, zf::S t224) -> zf::S { return f41(c, e261, h223, t224); });
  zf::S s263 = c.comp(s222, s222);
  zf::S s264 = c.inter(s262, s263);
  return c.keep(s264);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.unwrap(c.lits[0], c.consts[0]);
  zf::S s2 = c.unwrap(zf::kEmpty, c.consts[1]);
  zf::S s3 = c.sub(s1, s2);
  const E1 e25 = E1{};
  zf::S s26 = c.iter_m(1, s3, {}, {}, [&](const zf::P& h4, zf::S t5) -> zf::S { return f1(c, e25, h4, t5); });
  const E5 e70 = E5{};
  zf::S s71 = c.iter_m(5, s26, {}, {}, [&](const zf::P& h27, zf::S t28) -> zf::S { return f5(c, e70, h27, t28); });
  const E13 e135 = E13{};
  zf::S s136 = c.iter_m(13, s71, {}, {}, [&](const zf::P& h72, zf::S t73) -> zf::S { return f13(c, e135, h72, t73); });
  const E25 e220 = E25{};
  zf::S s221 = c.iter_m(25, s136, {}, {}, [&](const zf::P& h137, zf::S t138) -> zf::S { return f25(c, e220, h137, t138); });
  return s221;
}
}

static const zf::Program programs[] = {
  {"1b1b20dc97b8db85e1a8", &p0::run, 5, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
