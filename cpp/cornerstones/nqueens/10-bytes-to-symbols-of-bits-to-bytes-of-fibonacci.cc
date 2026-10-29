// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), transpiled from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.zippy; program key 23d84f6e199efac0528c
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "00.01.01"
//   c.consts[2] = "00.00.00.01.01"
//   c.consts[3] = "00"
//   c.consts[4] = "01"
//   c.consts[5] = "00.00.01.01"
//   c.consts[6] = "00.01.00.01.01"
//   c.lits[0]   = a literal, 10 paths
//   c.lits[1]   = a literal, 16 paths
//   c.lits[2]   = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; };
struct E2 { const zf::P* p0; };
struct E3 { const zf::P* p0; };
struct E4 { const zf::P* p0; };
struct E5 { const zf::P* p0; };
struct E6 { const zf::P* p0; };
struct E7 { const zf::P* p0; };
struct E8 { const zf::P* p0; };
struct E9 { const zf::P* p0; };
struct E10 { const zf::P* p0; };
struct E11 { const zf::P* p0; };
struct E12 { const zf::P* p0; };
struct E13 { const zf::P* p0; };
struct E14 { const zf::P* p0; };
struct E15 { const zf::P* p0; };
struct E16 { const zf::P* p0; };
struct E17 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E18 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E19 { const zf::P* p0; const zf::P* p1; };
struct E20 { const zf::P* p0; const zf::P* p1; };
struct E21 { const zf::P* p0; const zf::P* p1; };
struct E22 { const zf::P* p0; const zf::P* p1; };
struct E23 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E24 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E25 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E26 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E27 { const zf::P* p0; const zf::P* p1; };
struct E28 { const zf::P* p0; const zf::P* p1; };
struct E29 { const zf::P* p0; const zf::P* p1; };
struct E30 { const zf::P* p0; const zf::P* p1; };
struct E31 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E32 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E33 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E34 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E35 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E36 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E37 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E38 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E39 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E40 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E41 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E42 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E43 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E44 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2);
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S r32(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h18, zf::S t19);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h27, zf::S t28);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h35, zf::S t36);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h44, zf::S t45);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h52, zf::S t53);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h61, zf::S t62);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h69, zf::S t70);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h86, zf::S t87);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h95, zf::S t96);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h103, zf::S t104);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h112, zf::S t113);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h120, zf::S t121);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h129, zf::S t130);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h137, zf::S t138);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h160, zf::S t161);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h168, zf::S t169);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h177, zf::S t178);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h185, zf::S t186);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h194, zf::S t195);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h202, zf::S t203);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h211, zf::S t212);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h219, zf::S t220);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h228, zf::S t229);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h236, zf::S t237);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h245, zf::S t246);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h253, zf::S t254);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h262, zf::S t263);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h270, zf::S t271);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h279, zf::S t280);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h287, zf::S t288);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h326, zf::S t327);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h334, zf::S t335);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h343, zf::S t344);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h351, zf::S t352);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h360, zf::S t361);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h368, zf::S t369);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h377, zf::S t378);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h385, zf::S t386);
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h403, zf::S t404);
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h411, zf::S t412);
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h420, zf::S t421);
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h428, zf::S t429);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s13 = r0(c, p12, t11);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h18, zf::S t19) {
  zf::P p20 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s21 = r4(c, p20, t19);
  return s21;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h27, zf::S t28) {
  zf::P p29 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s30 = r1(c, p29, t28);
  return s30;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h35, zf::S t36) {
  zf::P p37 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s38 = r5(c, p37, t36);
  return s38;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h44, zf::S t45) {
  zf::P p46 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s47 = r2(c, p46, t45);
  return s47;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h52, zf::S t53) {
  zf::P p54 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s55 = r6(c, p54, t53);
  return s55;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h61, zf::S t62) {
  zf::P p63 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s64 = r3(c, p63, t62);
  return s64;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h69, zf::S t70) {
  zf::P p71 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s72 = r7(c, p71, t70);
  return s72;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79) {
  zf::P p80 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s81 = r0(c, p80, t79);
  return s81;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h86, zf::S t87) {
  zf::P p88 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s89 = r8(c, p88, t87);
  return s89;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h95, zf::S t96) {
  zf::P p97 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s98 = r1(c, p97, t96);
  return s98;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h103, zf::S t104) {
  zf::P p105 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s106 = r9(c, p105, t104);
  return s106;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h112, zf::S t113) {
  zf::P p114 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s115 = r2(c, p114, t113);
  return s115;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h120, zf::S t121) {
  zf::P p122 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s123 = r10(c, p122, t121);
  return s123;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h129, zf::S t130) {
  zf::P p131 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s132 = r3(c, p131, t130);
  return s132;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h137, zf::S t138) {
  zf::P p139 = zf::Ctx::cat((*e.p0), c.consts[4]);
  zf::S s140 = r11(c, p139, t138);
  return s140;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h160, zf::S t161) {
  zf::P p162 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s163 = r13(c, p162, (*e.p0), t161, e.m0);
  return s163;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h168, zf::S t169) {
  zf::P p170 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s171 = r17(c, p170, (*e.p0), t169, e.m0);
  return s171;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h177, zf::S t178) {
  zf::P p179 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s180 = r14(c, p179, (*e.p0), t178);
  return s180;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h185, zf::S t186) {
  zf::P p187 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s188 = r18(c, p187, (*e.p0), t186);
  return s188;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h194, zf::S t195) {
  zf::P p196 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s197 = r15(c, p196, (*e.p0), t195);
  return s197;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h202, zf::S t203) {
  zf::P p204 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s205 = r19(c, p204, (*e.p0), t203);
  return s205;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h211, zf::S t212) {
  zf::P p213 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s214 = r16(c, p213, (*e.p0), (*e.p1), t212);
  return s214;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h219, zf::S t220) {
  zf::P p221 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s222 = r20(c, p221, (*e.p0), (*e.p1), t220);
  return s222;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h228, zf::S t229) {
  zf::P p230 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s231 = r13(c, p230, (*e.p0), t229, e.m0);
  return s231;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h236, zf::S t237) {
  zf::P p238 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s239 = r21(c, p238, (*e.p0), t237, e.m0);
  return s239;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h245, zf::S t246) {
  zf::P p247 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s248 = r14(c, p247, (*e.p0), t246);
  return s248;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h253, zf::S t254) {
  zf::P p255 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s256 = r22(c, p255, (*e.p0), t254);
  return s256;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h262, zf::S t263) {
  zf::P p264 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s265 = r15(c, p264, (*e.p0), t263);
  return s265;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h270, zf::S t271) {
  zf::P p272 = zf::Ctx::cat((*e.p1), c.consts[4]);
  zf::S s273 = r23(c, p272, (*e.p0), t271);
  return s273;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h279, zf::S t280) {
  zf::P p281 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s282 = r16(c, p281, (*e.p0), (*e.p1), t280);
  return s282;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h287, zf::S t288) {
  zf::P p289 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s290 = r24(c, p289, (*e.p0), (*e.p1), t288);
  return s290;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h326, zf::S t327) {
  zf::P p328 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s329 = r25(c, p328, (*e.p0), (*e.p1), t327, e.m0);
  return s329;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h334, zf::S t335) {
  zf::P p336 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s337 = r27(c, p336, (*e.p0), (*e.p1), t335, e.m0);
  return s337;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h343, zf::S t344) {
  zf::P p345 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s346 = r26(c, p345, (*e.p0), (*e.p1), t344);
  return s346;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h351, zf::S t352) {
  zf::P p353 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s354 = r28(c, p353, (*e.p0), (*e.p1), t352);
  return s354;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h360, zf::S t361) {
  zf::P p362 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s363 = r25(c, p362, (*e.p0), (*e.p1), t361, e.m0);
  return s363;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h368, zf::S t369) {
  zf::P p370 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s371 = r29(c, p370, (*e.p0), (*e.p1), t369, e.m0);
  return s371;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h377, zf::S t378) {
  zf::P p379 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s380 = r26(c, p379, (*e.p0), (*e.p1), t378);
  return s380;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h385, zf::S t386) {
  zf::P p387 = zf::Ctx::cat((*e.p2), c.consts[4]);
  zf::S s388 = r30(c, p387, (*e.p0), (*e.p1), t386);
  return s388;
}
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h403, zf::S t404) {
  zf::P p405 = zf::Ctx::cat((*e.p3), c.consts[3]);
  zf::S s406 = r31(c, p405, (*e.p0), (*e.p1), (*e.p2), t404, e.m0);
  return s406;
}
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h411, zf::S t412) {
  zf::P p413 = zf::Ctx::cat((*e.p3), c.consts[4]);
  zf::S s414 = r32(c, p413, (*e.p0), (*e.p1), (*e.p2), t412, e.m0);
  return s414;
}
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h420, zf::S t421) {
  zf::P p422 = zf::Ctx::cat((*e.p3), c.consts[3]);
  zf::S s423 = r31(c, p422, (*e.p0), (*e.p1), (*e.p2), t421, e.m0);
  return s423;
}
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h428, zf::S t429) {
  zf::P p430 = zf::Ctx::cat((*e.p3), c.consts[4]);
  zf::S s431 = r33(c, p430, (*e.p0), (*e.p1), (*e.p2), t429, e.m0);
  return s431;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {&a0}, m)) return m;
  zf::S s8 = c.single(c.consts[3]);
  zf::S s9 = c.restrict_(b0, s8);
  const E1 e14 = E1{&a0};
  zf::S s15 = c.iter_m(2, s9, {}, {&a0}, [&](const zf::P& h10, zf::S t11) -> zf::S { return f1(c, e14, h10, t11); });
  zf::S s16 = c.single(c.consts[4]);
  zf::S s17 = c.restrict_(b0, s16);
  const E2 e22 = E2{&a0};
  zf::S s23 = c.iter_m(3, s17, {}, {&a0}, [&](const zf::P& h18, zf::S t19) -> zf::S { return f2(c, e22, h18, t19); });
  zf::S s24 = c.uni(s15, s23);
  return c.keep(s24);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0}, {&a0}, m)) return m;
  zf::S s25 = c.single(c.consts[3]);
  zf::S s26 = c.restrict_(b0, s25);
  const E3 e31 = E3{&a0};
  zf::S s32 = c.iter_m(5, s26, {}, {&a0}, [&](const zf::P& h27, zf::S t28) -> zf::S { return f3(c, e31, h27, t28); });
  zf::S s33 = c.single(c.consts[4]);
  zf::S s34 = c.restrict_(b0, s33);
  const E4 e39 = E4{&a0};
  zf::S s40 = c.iter_m(6, s34, {}, {&a0}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f4(c, e39, h35, t36); });
  zf::S s41 = c.uni(s32, s40);
  return c.keep(s41);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(7, {b0}, {&a0}, m)) return m;
  zf::S s42 = c.single(c.consts[3]);
  zf::S s43 = c.restrict_(b0, s42);
  const E5 e48 = E5{&a0};
  zf::S s49 = c.iter_m(8, s43, {}, {&a0}, [&](const zf::P& h44, zf::S t45) -> zf::S { return f5(c, e48, h44, t45); });
  zf::S s50 = c.single(c.consts[4]);
  zf::S s51 = c.restrict_(b0, s50);
  const E6 e56 = E6{&a0};
  zf::S s57 = c.iter_m(9, s51, {}, {&a0}, [&](const zf::P& h52, zf::S t53) -> zf::S { return f6(c, e56, h52, t53); });
  zf::S s58 = c.uni(s49, s57);
  return c.keep(s58);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(10, {b0}, {&a0}, m)) return m;
  zf::S s59 = c.single(c.consts[3]);
  zf::S s60 = c.restrict_(b0, s59);
  const E7 e65 = E7{&a0};
  zf::S s66 = c.iter_m(11, s60, {}, {&a0}, [&](const zf::P& h61, zf::S t62) -> zf::S { return f7(c, e65, h61, t62); });
  zf::S s67 = c.single(c.consts[4]);
  zf::S s68 = c.restrict_(b0, s67);
  const E8 e73 = E8{&a0};
  zf::S s74 = c.iter_m(12, s68, {}, {&a0}, [&](const zf::P& h69, zf::S t70) -> zf::S { return f8(c, e73, h69, t70); });
  zf::S s75 = c.uni(s66, s74);
  return c.keep(s75);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0}, {&a0}, m)) return m;
  zf::S s76 = c.single(c.consts[3]);
  zf::S s77 = c.restrict_(b0, s76);
  const E9 e82 = E9{&a0};
  zf::S s83 = c.iter_m(14, s77, {}, {&a0}, [&](const zf::P& h78, zf::S t79) -> zf::S { return f9(c, e82, h78, t79); });
  zf::S s84 = c.single(c.consts[4]);
  zf::S s85 = c.restrict_(b0, s84);
  const E10 e90 = E10{&a0};
  zf::S s91 = c.iter_m(15, s85, {}, {&a0}, [&](const zf::P& h86, zf::S t87) -> zf::S { return f10(c, e90, h86, t87); });
  zf::S s92 = c.uni(s83, s91);
  return c.keep(s92);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0}, {&a0}, m)) return m;
  zf::S s93 = c.single(c.consts[3]);
  zf::S s94 = c.restrict_(b0, s93);
  const E11 e99 = E11{&a0};
  zf::S s100 = c.iter_m(17, s94, {}, {&a0}, [&](const zf::P& h95, zf::S t96) -> zf::S { return f11(c, e99, h95, t96); });
  zf::S s101 = c.single(c.consts[4]);
  zf::S s102 = c.restrict_(b0, s101);
  const E12 e107 = E12{&a0};
  zf::S s108 = c.iter_m(18, s102, {}, {&a0}, [&](const zf::P& h103, zf::S t104) -> zf::S { return f12(c, e107, h103, t104); });
  zf::S s109 = c.uni(s100, s108);
  return c.keep(s109);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0}, {&a0}, m)) return m;
  zf::S s110 = c.single(c.consts[3]);
  zf::S s111 = c.restrict_(b0, s110);
  const E13 e116 = E13{&a0};
  zf::S s117 = c.iter_m(20, s111, {}, {&a0}, [&](const zf::P& h112, zf::S t113) -> zf::S { return f13(c, e116, h112, t113); });
  zf::S s118 = c.single(c.consts[4]);
  zf::S s119 = c.restrict_(b0, s118);
  const E14 e124 = E14{&a0};
  zf::S s125 = c.iter_m(21, s119, {}, {&a0}, [&](const zf::P& h120, zf::S t121) -> zf::S { return f14(c, e124, h120, t121); });
  zf::S s126 = c.uni(s117, s125);
  return c.keep(s126);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(22, {b0}, {&a0}, m)) return m;
  zf::S s127 = c.single(c.consts[3]);
  zf::S s128 = c.restrict_(b0, s127);
  const E15 e133 = E15{&a0};
  zf::S s134 = c.iter_m(23, s128, {}, {&a0}, [&](const zf::P& h129, zf::S t130) -> zf::S { return f15(c, e133, h129, t130); });
  zf::S s135 = c.single(c.consts[4]);
  zf::S s136 = c.restrict_(b0, s135);
  const E16 e141 = E16{&a0};
  zf::S s142 = c.iter_m(24, s136, {}, {&a0}, [&](const zf::P& h137, zf::S t138) -> zf::S { return f16(c, e141, h137, t138); });
  zf::S s143 = c.uni(s134, s142);
  return c.keep(s143);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(25, {b0}, {&a0}, m)) return m;
  zf::S s144 = r12(c, a0, c.consts[2], c.consts[1]);
  zf::S s145 = c.uni(s144, zf::kEmpty);
  zf::S s146 = c.wrap(s145, c.consts[0]);
  zf::S s147 = c.wrap(s146, a0);
  return c.keep(s147);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0}, {&a0}, m)) return m;
  zf::S s148 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s149 = c.unwrap(b0, c.consts[5]);
  zf::S s150 = c.sub(s148, s149);
  zf::S s151 = r13(c, c.consts[0], a0, s150, b0);
  return c.keep(s151);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(27, {b0}, {&a0}, m)) return m;
  zf::S s152 = r14(c, c.consts[0], a0, b0);
  return c.keep(s152);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(28, {b0}, {&a0}, m)) return m;
  zf::S s153 = r15(c, c.consts[0], a0, b0);
  return c.keep(s153);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {}, {&a0, &a1, &a2}, m)) return m;
  zf::S s154 = c.unwrap(c.lits[0], a2);
  zf::S s155 = r16(c, c.consts[0], a1, a0, s154);
  zf::S s156 = c.comp(s154, s154);
  zf::S s157 = c.inter(s155, s156);
  return c.keep(s157);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(30, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s158 = c.single(c.consts[3]);
  zf::S s159 = c.restrict_(b0, s158);
  const E17 e164 = E17{&a1, &a0, b1};
  zf::S s165 = c.iter_m(31, s159, {b1}, {&a0, &a1}, [&](const zf::P& h160, zf::S t161) -> zf::S { return f17(c, e164, h160, t161); });
  zf::S s166 = c.single(c.consts[4]);
  zf::S s167 = c.restrict_(b0, s166);
  const E18 e172 = E18{&a1, &a0, b1};
  zf::S s173 = c.iter_m(32, s167, {b1}, {&a0, &a1}, [&](const zf::P& h168, zf::S t169) -> zf::S { return f18(c, e172, h168, t169); });
  zf::S s174 = c.uni(s165, s173);
  return c.keep(s174);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(33, {b0}, {&a0, &a1}, m)) return m;
  zf::S s175 = c.single(c.consts[3]);
  zf::S s176 = c.restrict_(b0, s175);
  const E19 e181 = E19{&a1, &a0};
  zf::S s182 = c.iter_m(34, s176, {}, {&a0, &a1}, [&](const zf::P& h177, zf::S t178) -> zf::S { return f19(c, e181, h177, t178); });
  zf::S s183 = c.single(c.consts[4]);
  zf::S s184 = c.restrict_(b0, s183);
  const E20 e189 = E20{&a1, &a0};
  zf::S s190 = c.iter_m(35, s184, {}, {&a0, &a1}, [&](const zf::P& h185, zf::S t186) -> zf::S { return f20(c, e189, h185, t186); });
  zf::S s191 = c.uni(s182, s190);
  return c.keep(s191);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(36, {b0}, {&a0, &a1}, m)) return m;
  zf::S s192 = c.single(c.consts[3]);
  zf::S s193 = c.restrict_(b0, s192);
  const E21 e198 = E21{&a1, &a0};
  zf::S s199 = c.iter_m(37, s193, {}, {&a0, &a1}, [&](const zf::P& h194, zf::S t195) -> zf::S { return f21(c, e198, h194, t195); });
  zf::S s200 = c.single(c.consts[4]);
  zf::S s201 = c.restrict_(b0, s200);
  const E22 e206 = E22{&a1, &a0};
  zf::S s207 = c.iter_m(38, s201, {}, {&a0, &a1}, [&](const zf::P& h202, zf::S t203) -> zf::S { return f22(c, e206, h202, t203); });
  zf::S s208 = c.uni(s199, s207);
  return c.keep(s208);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(39, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s209 = c.single(c.consts[3]);
  zf::S s210 = c.restrict_(b0, s209);
  const E23 e215 = E23{&a1, &a2, &a0};
  zf::S s216 = c.iter_m(40, s210, {}, {&a0, &a1, &a2}, [&](const zf::P& h211, zf::S t212) -> zf::S { return f23(c, e215, h211, t212); });
  zf::S s217 = c.single(c.consts[4]);
  zf::S s218 = c.restrict_(b0, s217);
  const E24 e223 = E24{&a1, &a2, &a0};
  zf::S s224 = c.iter_m(41, s218, {}, {&a0, &a1, &a2}, [&](const zf::P& h219, zf::S t220) -> zf::S { return f24(c, e223, h219, t220); });
  zf::S s225 = c.uni(s216, s224);
  return c.keep(s225);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s226 = c.single(c.consts[3]);
  zf::S s227 = c.restrict_(b0, s226);
  const E25 e232 = E25{&a1, &a0, b1};
  zf::S s233 = c.iter_m(43, s227, {b1}, {&a0, &a1}, [&](const zf::P& h228, zf::S t229) -> zf::S { return f25(c, e232, h228, t229); });
  zf::S s234 = c.single(c.consts[4]);
  zf::S s235 = c.restrict_(b0, s234);
  const E26 e240 = E26{&a1, &a0, b1};
  zf::S s241 = c.iter_m(44, s235, {b1}, {&a0, &a1}, [&](const zf::P& h236, zf::S t237) -> zf::S { return f26(c, e240, h236, t237); });
  zf::S s242 = c.uni(s233, s241);
  return c.keep(s242);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0}, {&a0, &a1}, m)) return m;
  zf::S s243 = c.single(c.consts[3]);
  zf::S s244 = c.restrict_(b0, s243);
  const E27 e249 = E27{&a1, &a0};
  zf::S s250 = c.iter_m(46, s244, {}, {&a0, &a1}, [&](const zf::P& h245, zf::S t246) -> zf::S { return f27(c, e249, h245, t246); });
  zf::S s251 = c.single(c.consts[4]);
  zf::S s252 = c.restrict_(b0, s251);
  const E28 e257 = E28{&a1, &a0};
  zf::S s258 = c.iter_m(47, s252, {}, {&a0, &a1}, [&](const zf::P& h253, zf::S t254) -> zf::S { return f28(c, e257, h253, t254); });
  zf::S s259 = c.uni(s250, s258);
  return c.keep(s259);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(48, {b0}, {&a0, &a1}, m)) return m;
  zf::S s260 = c.single(c.consts[3]);
  zf::S s261 = c.restrict_(b0, s260);
  const E29 e266 = E29{&a1, &a0};
  zf::S s267 = c.iter_m(49, s261, {}, {&a0, &a1}, [&](const zf::P& h262, zf::S t263) -> zf::S { return f29(c, e266, h262, t263); });
  zf::S s268 = c.single(c.consts[4]);
  zf::S s269 = c.restrict_(b0, s268);
  const E30 e274 = E30{&a1, &a0};
  zf::S s275 = c.iter_m(50, s269, {}, {&a0, &a1}, [&](const zf::P& h270, zf::S t271) -> zf::S { return f30(c, e274, h270, t271); });
  zf::S s276 = c.uni(s267, s275);
  return c.keep(s276);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(51, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s277 = c.single(c.consts[3]);
  zf::S s278 = c.restrict_(b0, s277);
  const E31 e283 = E31{&a1, &a2, &a0};
  zf::S s284 = c.iter_m(52, s278, {}, {&a0, &a1, &a2}, [&](const zf::P& h279, zf::S t280) -> zf::S { return f31(c, e283, h279, t280); });
  zf::S s285 = c.single(c.consts[4]);
  zf::S s286 = c.restrict_(b0, s285);
  const E32 e291 = E32{&a1, &a2, &a0};
  zf::S s292 = c.iter_m(53, s286, {}, {&a0, &a1, &a2}, [&](const zf::P& h287, zf::S t288) -> zf::S { return f32(c, e291, h287, t288); });
  zf::S s293 = c.uni(s284, s292);
  return c.keep(s293);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(54, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s294 = r12(c, a0, c.consts[5], c.consts[1]);
  zf::S s295 = c.uni(s294, b1);
  zf::S s296 = c.wrap(s295, a1);
  zf::S s297 = c.wrap(s296, a0);
  return c.keep(s297);
}
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(55, {b0}, {&a0, &a1}, m)) return m;
  zf::S s298 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s299 = c.unwrap(b0, c.consts[6]);
  zf::S s300 = c.sub(s298, s299);
  zf::S s301 = r25(c, c.consts[0], a1, a0, s300, b0);
  return c.keep(s301);
}
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(56, {b0}, {&a0, &a1}, m)) return m;
  zf::S s302 = r26(c, c.consts[0], a1, a0, b0);
  return c.keep(s302);
}
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(57, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s303 = c.single(a0);
  zf::S s304 = c.wrap(s303, a1);
  zf::S s305 = c.single(a2);
  zf::S s306 = c.wrap(s305, a0);
  zf::S s307 = c.uni(s304, s306);
  zf::S s308 = c.unwrap(c.lits[1], a1);
  zf::S s309 = c.unwrap(s308, a0);
  zf::S s310 = c.unwrap(c.lits[1], a2);
  zf::S s311 = c.unwrap(s310, a0);
  zf::S s312 = c.comp(s309, s311);
  zf::S s313 = c.uni(s307, s312);
  zf::S s314 = c.unwrap(c.lits[2], a2);
  zf::S s315 = c.unwrap(s314, a0);
  zf::S s316 = c.comp(s309, s315);
  zf::S s317 = c.uni(s313, s316);
  zf::S s318 = c.unwrap(c.lits[2], a1);
  zf::S s319 = c.unwrap(s318, a0);
  zf::S s320 = c.comp(s319, s311);
  zf::S s321 = c.uni(s317, s320);
  zf::S s322 = c.comp(s319, s315);
  zf::S s323 = c.uni(s321, s322);
  return c.keep(s323);
}
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(58, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s324 = c.single(c.consts[3]);
  zf::S s325 = c.restrict_(b0, s324);
  const E33 e330 = E33{&a1, &a2, &a0, b1};
  zf::S s331 = c.iter_m(59, s325, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h326, zf::S t327) -> zf::S { return f33(c, e330, h326, t327); });
  zf::S s332 = c.single(c.consts[4]);
  zf::S s333 = c.restrict_(b0, s332);
  const E34 e338 = E34{&a1, &a2, &a0, b1};
  zf::S s339 = c.iter_m(60, s333, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h334, zf::S t335) -> zf::S { return f34(c, e338, h334, t335); });
  zf::S s340 = c.uni(s331, s339);
  return c.keep(s340);
}
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(61, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s341 = c.single(c.consts[3]);
  zf::S s342 = c.restrict_(b0, s341);
  const E35 e347 = E35{&a1, &a2, &a0};
  zf::S s348 = c.iter_m(62, s342, {}, {&a0, &a1, &a2}, [&](const zf::P& h343, zf::S t344) -> zf::S { return f35(c, e347, h343, t344); });
  zf::S s349 = c.single(c.consts[4]);
  zf::S s350 = c.restrict_(b0, s349);
  const E36 e355 = E36{&a1, &a2, &a0};
  zf::S s356 = c.iter_m(63, s350, {}, {&a0, &a1, &a2}, [&](const zf::P& h351, zf::S t352) -> zf::S { return f36(c, e355, h351, t352); });
  zf::S s357 = c.uni(s348, s356);
  return c.keep(s357);
}
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(64, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s358 = c.single(c.consts[3]);
  zf::S s359 = c.restrict_(b0, s358);
  const E37 e364 = E37{&a1, &a2, &a0, b1};
  zf::S s365 = c.iter_m(65, s359, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h360, zf::S t361) -> zf::S { return f37(c, e364, h360, t361); });
  zf::S s366 = c.single(c.consts[4]);
  zf::S s367 = c.restrict_(b0, s366);
  const E38 e372 = E38{&a1, &a2, &a0, b1};
  zf::S s373 = c.iter_m(66, s367, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h368, zf::S t369) -> zf::S { return f38(c, e372, h368, t369); });
  zf::S s374 = c.uni(s365, s373);
  return c.keep(s374);
}
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(67, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s375 = c.single(c.consts[3]);
  zf::S s376 = c.restrict_(b0, s375);
  const E39 e381 = E39{&a1, &a2, &a0};
  zf::S s382 = c.iter_m(68, s376, {}, {&a0, &a1, &a2}, [&](const zf::P& h377, zf::S t378) -> zf::S { return f39(c, e381, h377, t378); });
  zf::S s383 = c.single(c.consts[4]);
  zf::S s384 = c.restrict_(b0, s383);
  const E40 e389 = E40{&a1, &a2, &a0};
  zf::S s390 = c.iter_m(69, s384, {}, {&a0, &a1, &a2}, [&](const zf::P& h385, zf::S t386) -> zf::S { return f40(c, e389, h385, t386); });
  zf::S s391 = c.uni(s382, s390);
  return c.keep(s391);
}
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(70, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s392 = r12(c, a0, c.consts[6], c.consts[1]);
  zf::S s393 = c.uni(s392, b1);
  zf::P p394 = zf::Ctx::cat(a1, a2);
  zf::S s395 = c.wrap(s393, p394);
  zf::S s396 = c.wrap(s395, a0);
  return c.keep(s396);
}
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(71, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s397 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s398 = c.unwrap(b0, c.consts[1]);
  zf::S s399 = c.sub(s397, s398);
  zf::S s400 = r31(c, c.consts[0], a1, a2, a0, s399, b0);
  return c.keep(s400);
}
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(72, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s401 = c.single(c.consts[3]);
  zf::S s402 = c.restrict_(b0, s401);
  const E41 e407 = E41{&a1, &a2, &a3, &a0, b1};
  zf::S s408 = c.iter_m(73, s402, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h403, zf::S t404) -> zf::S { return f41(c, e407, h403, t404); });
  zf::S s409 = c.single(c.consts[4]);
  zf::S s410 = c.restrict_(b0, s409);
  const E42 e415 = E42{&a1, &a2, &a3, &a0, b1};
  zf::S s416 = c.iter_m(74, s410, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h411, zf::S t412) -> zf::S { return f42(c, e415, h411, t412); });
  zf::S s417 = c.uni(s408, s416);
  return c.keep(s417);
}
static zf::S r32(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(75, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s418 = c.single(c.consts[3]);
  zf::S s419 = c.restrict_(b0, s418);
  const E43 e424 = E43{&a1, &a2, &a3, &a0, b1};
  zf::S s425 = c.iter_m(76, s419, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h420, zf::S t421) -> zf::S { return f43(c, e424, h420, t421); });
  zf::S s426 = c.single(c.consts[4]);
  zf::S s427 = c.restrict_(b0, s426);
  const E44 e432 = E44{&a1, &a2, &a3, &a0, b1};
  zf::S s433 = c.iter_m(77, s427, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h428, zf::S t429) -> zf::S { return f44(c, e432, h428, t429); });
  zf::S s434 = c.uni(s425, s433);
  return c.keep(s434);
}
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(78, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s435 = r12(c, a0, c.consts[1], c.consts[1]);
  zf::S s436 = c.uni(s435, b1);
  zf::P p437 = zf::Ctx::cat(a1, a2);
  zf::P p438 = zf::Ctx::cat(p437, a3);
  zf::S s439 = c.wrap(s436, p438);
  zf::S s440 = c.wrap(s439, a0);
  return c.keep(s440);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s2 = c.unwrap(zf::kEmpty, c.consts[2]);
  zf::S s3 = c.sub(s1, s2);
  zf::S s4 = r0(c, c.consts[0], s3);
  zf::S s5 = r1(c, c.consts[0], s4);
  zf::S s6 = r2(c, c.consts[0], s5);
  zf::S s7 = r3(c, c.consts[0], s6);
  return s7;
}
}

static const zf::Program programs[] = {
  {"23d84f6e199efac0528c", &p0::run, 7, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
