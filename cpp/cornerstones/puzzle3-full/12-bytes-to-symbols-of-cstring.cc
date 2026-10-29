// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(cstring) (symbols dialect), transpiled from 12-bytes-to-symbols-of-cstring.zippy; program key 068977263c99e84e2c8f
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "63.30.00.31.00.32.00.33.00"
//   c.consts[1] = ""
//   c.consts[2] = "00"
//   c.consts[3] = "63.30.00"
//   c.consts[4] = "63.31.00"
//   c.consts[5] = "63.32.00"
//   c.consts[6] = "63.33.00"
//   c.consts[7] = "63.30.00.63.32.00"
//   c.consts[8] = "63.30.00.63.31.00"
//   c.consts[9] = "63.31.00.63.33.00"
//   c.consts[10] = "63.31.00.63.30.00"
//   c.consts[11] = "63.32.00.63.30.00"
//   c.consts[12] = "63.32.00.63.33.00"
//   c.consts[13] = "63.33.00.63.31.00"
//   c.consts[14] = "63.33.00.63.32.00"
//   c.consts[15] = "63.30.00.5f.00"
//   c.consts[16] = "63.31.00.5f.00"
//   c.consts[17] = "63.32.00.5f.00"
//   c.consts[18] = "63.33.00.5f.00"
//   c.lits[0]   = a literal, 1 paths
//   c.lits[1]   = a literal, 2 paths
//   c.lits[2]   = a literal, 2 paths
//   c.lits[3]   = a literal, 2 paths
//   c.lits[4]   = a literal, 2 paths
//   c.lits[5]   = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { const zf::P* p0; };
struct E3 { const zf::P* p0; };
struct E4 { const zf::P* p0; const zf::P* p1; };
struct E5 { const zf::P* p0; const zf::P* p1; };
struct E6 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E7 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E8 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E9 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E10 { };
struct E11 { };
struct E12 { const zf::P* p0; };
struct E13 { const zf::P* p0; };
struct E14 { const zf::P* p0; };
struct E15 { const zf::P* p0; };
struct E16 { const zf::P* p0; };
struct E17 { const zf::P* p0; };
struct E18 { const zf::P* p0; };
struct E19 { const zf::P* p0; };
struct E20 { const zf::P* p0; const zf::P* p1; };
struct E21 { const zf::P* p0; const zf::P* p1; };
struct E22 { const zf::P* p0; const zf::P* p1; };
struct E23 { const zf::P* p0; const zf::P* p1; };
struct E24 { const zf::P* p0; const zf::P* p1; };
struct E25 { const zf::P* p0; const zf::P* p1; };
struct E26 { const zf::P* p0; const zf::P* p1; };
struct E27 { const zf::P* p0; const zf::P* p1; };
struct E28 { const zf::P* p0; const zf::P* p1; };
struct E29 { const zf::P* p0; const zf::P* p1; };
struct E30 { const zf::P* p0; const zf::P* p1; };
struct E31 { const zf::P* p0; const zf::P* p1; };
struct E32 { const zf::P* p0; };
struct E33 { const zf::P* p0; };
struct E34 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E35 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E36 { const zf::P* p0; zf::S m0; };
struct E37 { const zf::P* p0; zf::S m0; };
struct E38 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E39 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E40 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E41 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E42 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E43 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E44 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E45 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E46 { const zf::P* p0; const zf::P* p1; };
struct E47 { const zf::P* p0; const zf::P* p1; };
struct E48 { const zf::P* p0; };
struct E49 { const zf::P* p0; };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r2(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r4(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r5(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0);
static zf::S r7(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0);
static zf::S r8(zf::Ctx& c, zf::S b0);
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r15(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r16(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r17(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r18(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r25(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r32(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r34(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r35(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r36(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r37(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r38(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r39(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r40(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r41(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r42(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r43(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r44(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r45(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r46(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, zf::S x2);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h9, zf::S t10);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h16, zf::S t17);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h26, zf::S t27);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h33, zf::S t34);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h43, zf::S t44);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h50, zf::S t51);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h60, zf::S t61);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h67, zf::S t68);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h105, zf::S t106);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h110, zf::S t111);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h118, zf::S t119);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h125, zf::S t126);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h134, zf::S t135);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h141, zf::S t142);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h150, zf::S t151);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h157, zf::S t158);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h166, zf::S t167);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h173, zf::S t174);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h182, zf::S t183);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h189, zf::S t190);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h198, zf::S t199);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h205, zf::S t206);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h272, zf::S t273);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h279, zf::S t280);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h288, zf::S t289);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h295, zf::S t296);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h304, zf::S t305);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h311, zf::S t312);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h320, zf::S t321);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h327, zf::S t328);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h336, zf::S t337);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h343, zf::S t344);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h352, zf::S t353);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h359, zf::S t360);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h368, zf::S t369);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h375, zf::S t376);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h419, zf::S t420);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h426, zf::S t427);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h435, zf::S t436);
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h442, zf::S t443);
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h451, zf::S t452);
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h458, zf::S t459);
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h467, zf::S t468);
static zf::S f45(zf::Ctx& c, const E45& e, const zf::P& h474, zf::S t475);
static zf::S f46(zf::Ctx& c, const E46& e, const zf::P& h483, zf::S t484);
static zf::S f47(zf::Ctx& c, const E47& e, const zf::P& h490, zf::S t491);
static zf::S f48(zf::Ctx& c, const E48& e, const zf::P& h544, zf::S t545);
static zf::S f49(zf::Ctx& c, const E49& e, const zf::P& h551, zf::S t552);
static zf::S f1(zf::Ctx& c, const E1& e, zf::S x2) {
  zf::S s3 = r0(c, c.consts[1], x2);
  zf::S s4 = c.uni(x2, s3);
  return s4;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h9, zf::S t10) {
  zf::P p11 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s12 = r1(c, p11, t10);
  return s12;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h16, zf::S t17) {
  zf::P p18 = zf::Ctx::cat((*e.p0), h16);
  zf::S s19 = r0(c, p18, t17);
  return s19;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h26, zf::S t27) {
  zf::P p28 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s29 = r3(c, p28, (*e.p0), t27);
  return s29;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p1), h33);
  zf::S s36 = r2(c, p35, (*e.p0), t34);
  return s36;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h43, zf::S t44) {
  zf::P p45 = zf::Ctx::cat((*e.p2), c.consts[2]);
  zf::S s46 = r5(c, p45, (*e.p0), (*e.p1), t44);
  return s46;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h50, zf::S t51) {
  zf::P p52 = zf::Ctx::cat((*e.p2), h50);
  zf::S s53 = r4(c, p52, (*e.p0), (*e.p1), t51);
  return s53;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h60, zf::S t61) {
  zf::P p62 = zf::Ctx::cat((*e.p3), c.consts[2]);
  zf::S s63 = r7(c, p62, (*e.p0), (*e.p1), (*e.p2), t61);
  return s63;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h67, zf::S t68) {
  zf::P p69 = zf::Ctx::cat((*e.p3), h67);
  zf::S s70 = r6(c, p69, (*e.p0), (*e.p1), (*e.p2), t68);
  return s70;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h105, zf::S t106) {
  return t106;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h110, zf::S t111) {
  zf::S s112 = r8(c, t111);
  return s112;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h118, zf::S t119) {
  zf::P p120 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s121 = r15(c, p120, t119);
  return s121;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h125, zf::S t126) {
  zf::P p127 = zf::Ctx::cat((*e.p0), h125);
  zf::S s128 = r9(c, p127, t126);
  return s128;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h134, zf::S t135) {
  zf::P p136 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s137 = r16(c, p136, t135);
  return s137;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h141, zf::S t142) {
  zf::P p143 = zf::Ctx::cat((*e.p0), h141);
  zf::S s144 = r10(c, p143, t142);
  return s144;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h150, zf::S t151) {
  zf::P p152 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s153 = r17(c, p152, t151);
  return s153;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h157, zf::S t158) {
  zf::P p159 = zf::Ctx::cat((*e.p0), h157);
  zf::S s160 = r11(c, p159, t158);
  return s160;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h166, zf::S t167) {
  zf::P p168 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s169 = r18(c, p168, t167);
  return s169;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h173, zf::S t174) {
  zf::P p175 = zf::Ctx::cat((*e.p0), h173);
  zf::S s176 = r12(c, p175, t174);
  return s176;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h182, zf::S t183) {
  zf::P p184 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s185 = r19(c, p184, (*e.p0), t183);
  return s185;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h189, zf::S t190) {
  zf::P p191 = zf::Ctx::cat((*e.p1), h189);
  zf::S s192 = r13(c, p191, (*e.p0), t190);
  return s192;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h198, zf::S t199) {
  zf::P p200 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s201 = r20(c, p200, (*e.p0), t199);
  return s201;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h205, zf::S t206) {
  zf::P p207 = zf::Ctx::cat((*e.p1), h205);
  zf::S s208 = r14(c, p207, (*e.p0), t206);
  return s208;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h272, zf::S t273) {
  zf::P p274 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s275 = r28(c, p274, (*e.p0), t273);
  return s275;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h279, zf::S t280) {
  zf::P p281 = zf::Ctx::cat((*e.p1), h279);
  zf::S s282 = r21(c, p281, (*e.p0), t280);
  return s282;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h288, zf::S t289) {
  zf::P p290 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s291 = r29(c, p290, (*e.p0), t289);
  return s291;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h295, zf::S t296) {
  zf::P p297 = zf::Ctx::cat((*e.p1), h295);
  zf::S s298 = r22(c, p297, (*e.p0), t296);
  return s298;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h304, zf::S t305) {
  zf::P p306 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s307 = r30(c, p306, (*e.p0), t305);
  return s307;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h311, zf::S t312) {
  zf::P p313 = zf::Ctx::cat((*e.p1), h311);
  zf::S s314 = r23(c, p313, (*e.p0), t312);
  return s314;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h320, zf::S t321) {
  zf::P p322 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s323 = r31(c, p322, (*e.p0), t321);
  return s323;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h327, zf::S t328) {
  zf::P p329 = zf::Ctx::cat((*e.p1), h327);
  zf::S s330 = r24(c, p329, (*e.p0), t328);
  return s330;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h336, zf::S t337) {
  zf::P p338 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s339 = r32(c, p338, t337);
  return s339;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h343, zf::S t344) {
  zf::P p345 = zf::Ctx::cat((*e.p0), h343);
  zf::S s346 = r25(c, p345, t344);
  return s346;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h352, zf::S t353) {
  zf::P p354 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s355 = r33(c, p354, (*e.p0), t353, e.m0);
  return s355;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h359, zf::S t360) {
  zf::P p361 = zf::Ctx::cat((*e.p1), h359);
  zf::S s362 = r26(c, p361, (*e.p0), t360, e.m0);
  return s362;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h368, zf::S t369) {
  zf::P p370 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s371 = r34(c, p370, t369, e.m0);
  return s371;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h375, zf::S t376) {
  zf::P p377 = zf::Ctx::cat((*e.p0), h375);
  zf::S s378 = r27(c, p377, t376, e.m0);
  return s378;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h419, zf::S t420) {
  zf::P p421 = zf::Ctx::cat((*e.p2), c.consts[2]);
  zf::S s422 = r40(c, p421, (*e.p0), (*e.p1), t420);
  return s422;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h426, zf::S t427) {
  zf::P p428 = zf::Ctx::cat((*e.p2), h426);
  zf::S s429 = r35(c, p428, (*e.p0), (*e.p1), t427);
  return s429;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h435, zf::S t436) {
  zf::P p437 = zf::Ctx::cat((*e.p2), c.consts[2]);
  zf::S s438 = r41(c, p437, (*e.p0), (*e.p1), t436);
  return s438;
}
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h442, zf::S t443) {
  zf::P p444 = zf::Ctx::cat((*e.p2), h442);
  zf::S s445 = r36(c, p444, (*e.p0), (*e.p1), t443);
  return s445;
}
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h451, zf::S t452) {
  zf::P p453 = zf::Ctx::cat((*e.p2), c.consts[2]);
  zf::S s454 = r42(c, p453, (*e.p0), (*e.p1), t452);
  return s454;
}
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h458, zf::S t459) {
  zf::P p460 = zf::Ctx::cat((*e.p2), h458);
  zf::S s461 = r37(c, p460, (*e.p0), (*e.p1), t459);
  return s461;
}
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h467, zf::S t468) {
  zf::P p469 = zf::Ctx::cat((*e.p2), c.consts[2]);
  zf::S s470 = r43(c, p469, (*e.p0), (*e.p1), t468);
  return s470;
}
static zf::S f45(zf::Ctx& c, const E45& e, const zf::P& h474, zf::S t475) {
  zf::P p476 = zf::Ctx::cat((*e.p2), h474);
  zf::S s477 = r38(c, p476, (*e.p0), (*e.p1), t475);
  return s477;
}
static zf::S f46(zf::Ctx& c, const E46& e, const zf::P& h483, zf::S t484) {
  zf::P p485 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s486 = r44(c, p485, (*e.p0), t484);
  return s486;
}
static zf::S f47(zf::Ctx& c, const E47& e, const zf::P& h490, zf::S t491) {
  zf::P p492 = zf::Ctx::cat((*e.p1), h490);
  zf::S s493 = r39(c, p492, (*e.p0), t491);
  return s493;
}
static zf::S f48(zf::Ctx& c, const E48& e, const zf::P& h544, zf::S t545) {
  zf::P p546 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s547 = r46(c, p546, t545);
  return s547;
}
static zf::S f49(zf::Ctx& c, const E49& e, const zf::P& h551, zf::S t552) {
  zf::P p553 = zf::Ctx::cat((*e.p0), h551);
  zf::S s554 = r45(c, p553, t552);
  return s554;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {&a0}, m)) return m;
  zf::S s7 = c.single(c.consts[2]);
  zf::S s8 = c.restrict_(b0, s7);
  const E2 e13 = E2{&a0};
  zf::S s14 = c.iter_m(2, s8, {}, {&a0}, [&](const zf::P& h9, zf::S t10) -> zf::S { return f2(c, e13, h9, t10); });
  zf::S s15 = c.raff(b0, c.lits[0]);
  const E3 e20 = E3{&a0};
  zf::S s21 = c.iter_m(3, s15, {}, {&a0}, [&](const zf::P& h16, zf::S t17) -> zf::S { return f3(c, e20, h16, t17); });
  zf::S s22 = c.uni(s14, s21);
  return c.keep(s22);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0}, {&a0}, m)) return m;
  zf::S s23 = r2(c, c.consts[1], a0, b0);
  return c.keep(s23);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0}, {&a0, &a1}, m)) return m;
  zf::S s24 = c.single(c.consts[2]);
  zf::S s25 = c.restrict_(b0, s24);
  const E4 e30 = E4{&a1, &a0};
  zf::S s31 = c.iter_m(6, s25, {}, {&a0, &a1}, [&](const zf::P& h26, zf::S t27) -> zf::S { return f4(c, e30, h26, t27); });
  zf::S s32 = c.raff(b0, c.lits[0]);
  const E5 e37 = E5{&a1, &a0};
  zf::S s38 = c.iter_m(7, s32, {}, {&a0, &a1}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f5(c, e37, h33, t34); });
  zf::S s39 = c.uni(s31, s38);
  return c.keep(s39);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(8, {b0}, {&a0, &a1}, m)) return m;
  zf::S s40 = r4(c, c.consts[1], a0, a1, b0);
  return c.keep(s40);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(9, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s41 = c.single(c.consts[2]);
  zf::S s42 = c.restrict_(b0, s41);
  const E6 e47 = E6{&a1, &a2, &a0};
  zf::S s48 = c.iter_m(10, s42, {}, {&a0, &a1, &a2}, [&](const zf::P& h43, zf::S t44) -> zf::S { return f6(c, e47, h43, t44); });
  zf::S s49 = c.raff(b0, c.lits[0]);
  const E7 e54 = E7{&a1, &a2, &a0};
  zf::S s55 = c.iter_m(11, s49, {}, {&a0, &a1, &a2}, [&](const zf::P& h50, zf::S t51) -> zf::S { return f7(c, e54, h50, t51); });
  zf::S s56 = c.uni(s48, s55);
  return c.keep(s56);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s57 = r6(c, c.consts[1], a1, a0, a2, b0);
  return c.keep(s57);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s58 = c.single(c.consts[2]);
  zf::S s59 = c.restrict_(b0, s58);
  const E8 e64 = E8{&a1, &a2, &a3, &a0};
  zf::S s65 = c.iter_m(14, s59, {}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h60, zf::S t61) -> zf::S { return f8(c, e64, h60, t61); });
  zf::S s66 = c.raff(b0, c.lits[0]);
  const E9 e71 = E9{&a1, &a2, &a3, &a0};
  zf::S s72 = c.iter_m(15, s66, {}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h67, zf::S t68) -> zf::S { return f9(c, e71, h67, t68); });
  zf::S s73 = c.uni(s65, s72);
  return c.keep(s73);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s74 = c.single(a3);
  zf::S s75 = c.single(c.consts[3]);
  zf::S s76 = c.inter(s74, s75);
  zf::S s77 = r8(c, s76);
  zf::P p78 = zf::Ctx::cat(a1, a2);
  zf::P p79 = zf::Ctx::cat(p78, a0);
  zf::S s80 = c.single(p79);
  zf::S s81 = r9(c, c.consts[1], s80);
  zf::S s82 = c.comp(s77, s81);
  zf::S s83 = c.single(c.consts[4]);
  zf::S s84 = c.inter(s74, s83);
  zf::S s85 = r8(c, s84);
  zf::S s86 = r10(c, c.consts[1], s80);
  zf::S s87 = c.comp(s85, s86);
  zf::S s88 = c.uni(s82, s87);
  zf::S s89 = c.single(c.consts[5]);
  zf::S s90 = c.inter(s74, s89);
  zf::S s91 = r8(c, s90);
  zf::S s92 = r11(c, c.consts[1], s80);
  zf::S s93 = c.comp(s91, s92);
  zf::S s94 = c.uni(s88, s93);
  zf::S s95 = c.single(c.consts[6]);
  zf::S s96 = c.inter(s74, s95);
  zf::S s97 = r8(c, s96);
  zf::S s98 = r12(c, c.consts[1], s80);
  zf::S s99 = c.comp(s97, s98);
  zf::S s100 = c.uni(s94, s99);
  zf::S s101 = r13(c, c.consts[1], a3, s100);
  zf::S s102 = r14(c, c.consts[1], a3, s101);
  return c.keep(s102);
}
static zf::S r8(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0}, {}, m)) return m;
  zf::S s103 = c.single(c.consts[2]);
  zf::S s104 = c.restrict_(b0, s103);
  const E10 e107 = E10{};
  zf::S s108 = c.iter_m(18, s104, {}, {}, [&](const zf::P& h105, zf::S t106) -> zf::S { return f10(c, e107, h105, t106); });
  zf::S s109 = c.raff(b0, c.lits[0]);
  const E11 e113 = E11{};
  zf::S s114 = c.iter_m(19, s109, {}, {}, [&](const zf::P& h110, zf::S t111) -> zf::S { return f11(c, e113, h110, t111); });
  zf::S s115 = c.uni(s108, s114);
  return c.keep(s115);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0}, {&a0}, m)) return m;
  zf::S s116 = c.single(c.consts[2]);
  zf::S s117 = c.restrict_(b0, s116);
  const E12 e122 = E12{&a0};
  zf::S s123 = c.iter_m(21, s117, {}, {&a0}, [&](const zf::P& h118, zf::S t119) -> zf::S { return f12(c, e122, h118, t119); });
  zf::S s124 = c.raff(b0, c.lits[0]);
  const E13 e129 = E13{&a0};
  zf::S s130 = c.iter_m(22, s124, {}, {&a0}, [&](const zf::P& h125, zf::S t126) -> zf::S { return f13(c, e129, h125, t126); });
  zf::S s131 = c.uni(s123, s130);
  return c.keep(s131);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0}, {&a0}, m)) return m;
  zf::S s132 = c.single(c.consts[2]);
  zf::S s133 = c.restrict_(b0, s132);
  const E14 e138 = E14{&a0};
  zf::S s139 = c.iter_m(24, s133, {}, {&a0}, [&](const zf::P& h134, zf::S t135) -> zf::S { return f14(c, e138, h134, t135); });
  zf::S s140 = c.raff(b0, c.lits[0]);
  const E15 e145 = E15{&a0};
  zf::S s146 = c.iter_m(25, s140, {}, {&a0}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f15(c, e145, h141, t142); });
  zf::S s147 = c.uni(s139, s146);
  return c.keep(s147);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0}, {&a0}, m)) return m;
  zf::S s148 = c.single(c.consts[2]);
  zf::S s149 = c.restrict_(b0, s148);
  const E16 e154 = E16{&a0};
  zf::S s155 = c.iter_m(27, s149, {}, {&a0}, [&](const zf::P& h150, zf::S t151) -> zf::S { return f16(c, e154, h150, t151); });
  zf::S s156 = c.raff(b0, c.lits[0]);
  const E17 e161 = E17{&a0};
  zf::S s162 = c.iter_m(28, s156, {}, {&a0}, [&](const zf::P& h157, zf::S t158) -> zf::S { return f17(c, e161, h157, t158); });
  zf::S s163 = c.uni(s155, s162);
  return c.keep(s163);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0}, {&a0}, m)) return m;
  zf::S s164 = c.single(c.consts[2]);
  zf::S s165 = c.restrict_(b0, s164);
  const E18 e170 = E18{&a0};
  zf::S s171 = c.iter_m(30, s165, {}, {&a0}, [&](const zf::P& h166, zf::S t167) -> zf::S { return f18(c, e170, h166, t167); });
  zf::S s172 = c.raff(b0, c.lits[0]);
  const E19 e177 = E19{&a0};
  zf::S s178 = c.iter_m(31, s172, {}, {&a0}, [&](const zf::P& h173, zf::S t174) -> zf::S { return f19(c, e177, h173, t174); });
  zf::S s179 = c.uni(s171, s178);
  return c.keep(s179);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {&a0, &a1}, m)) return m;
  zf::S s180 = c.single(c.consts[2]);
  zf::S s181 = c.restrict_(b0, s180);
  const E20 e186 = E20{&a1, &a0};
  zf::S s187 = c.iter_m(33, s181, {}, {&a0, &a1}, [&](const zf::P& h182, zf::S t183) -> zf::S { return f20(c, e186, h182, t183); });
  zf::S s188 = c.raff(b0, c.lits[0]);
  const E21 e193 = E21{&a1, &a0};
  zf::S s194 = c.iter_m(34, s188, {}, {&a0, &a1}, [&](const zf::P& h189, zf::S t190) -> zf::S { return f21(c, e193, h189, t190); });
  zf::S s195 = c.uni(s187, s194);
  return c.keep(s195);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0}, {&a0, &a1}, m)) return m;
  zf::S s196 = c.single(c.consts[2]);
  zf::S s197 = c.restrict_(b0, s196);
  const E22 e202 = E22{&a1, &a0};
  zf::S s203 = c.iter_m(36, s197, {}, {&a0, &a1}, [&](const zf::P& h198, zf::S t199) -> zf::S { return f22(c, e202, h198, t199); });
  zf::S s204 = c.raff(b0, c.lits[0]);
  const E23 e209 = E23{&a1, &a0};
  zf::S s210 = c.iter_m(37, s204, {}, {&a0, &a1}, [&](const zf::P& h205, zf::S t206) -> zf::S { return f23(c, e209, h205, t206); });
  zf::S s211 = c.uni(s203, s210);
  return c.keep(s211);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(38, {b0}, {&a0}, m)) return m;
  zf::S s212 = r21(c, c.consts[1], a0, b0);
  return c.keep(s212);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(39, {b0}, {&a0}, m)) return m;
  zf::S s213 = r22(c, c.consts[1], a0, b0);
  return c.keep(s213);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(40, {b0}, {&a0}, m)) return m;
  zf::S s214 = r23(c, c.consts[1], a0, b0);
  return c.keep(s214);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {b0}, {&a0}, m)) return m;
  zf::S s215 = r24(c, c.consts[1], a0, b0);
  return c.keep(s215);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0}, {&a0, &a1}, m)) return m;
  zf::S s216 = c.single(c.consts[7]);
  zf::S s217 = c.comp(s216, c.lits[1]);
  zf::S s218 = c.single(c.consts[8]);
  zf::S s219 = c.comp(s218, c.lits[2]);
  zf::S s220 = c.uni(s217, s219);
  zf::S s221 = c.single(c.consts[9]);
  zf::S s222 = c.comp(s221, c.lits[3]);
  zf::S s223 = c.uni(s220, s222);
  zf::S s224 = c.single(c.consts[10]);
  zf::S s225 = c.comp(s224, c.lits[2]);
  zf::S s226 = c.uni(s223, s225);
  zf::S s227 = c.single(c.consts[11]);
  zf::S s228 = c.comp(s227, c.lits[1]);
  zf::S s229 = c.uni(s226, s228);
  zf::S s230 = c.single(c.consts[12]);
  zf::S s231 = c.comp(s230, c.lits[4]);
  zf::S s232 = c.uni(s229, s231);
  zf::S s233 = c.single(c.consts[13]);
  zf::S s234 = c.comp(s233, c.lits[3]);
  zf::S s235 = c.uni(s232, s234);
  zf::S s236 = c.single(c.consts[14]);
  zf::S s237 = c.comp(s236, c.lits[4]);
  zf::S s238 = c.uni(s235, s237);
  zf::S s239 = r25(c, c.consts[1], s238);
  zf::S s240 = c.unwrap(s239, a1);
  zf::S s241 = r26(c, c.consts[1], a0, s240, b0);
  return c.keep(s241);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(43, {b0}, {&a0, &a1}, m)) return m;
  zf::S s242 = c.single(c.consts[7]);
  zf::S s243 = c.comp(s242, c.lits[1]);
  zf::S s244 = c.single(c.consts[8]);
  zf::S s245 = c.comp(s244, c.lits[2]);
  zf::S s246 = c.uni(s243, s245);
  zf::S s247 = c.single(c.consts[9]);
  zf::S s248 = c.comp(s247, c.lits[3]);
  zf::S s249 = c.uni(s246, s248);
  zf::S s250 = c.single(c.consts[10]);
  zf::S s251 = c.comp(s250, c.lits[2]);
  zf::S s252 = c.uni(s249, s251);
  zf::S s253 = c.single(c.consts[11]);
  zf::S s254 = c.comp(s253, c.lits[1]);
  zf::S s255 = c.uni(s252, s254);
  zf::S s256 = c.single(c.consts[12]);
  zf::S s257 = c.comp(s256, c.lits[4]);
  zf::S s258 = c.uni(s255, s257);
  zf::S s259 = c.single(c.consts[13]);
  zf::S s260 = c.comp(s259, c.lits[3]);
  zf::S s261 = c.uni(s258, s260);
  zf::S s262 = c.single(c.consts[14]);
  zf::S s263 = c.comp(s262, c.lits[4]);
  zf::S s264 = c.uni(s261, s263);
  zf::S s265 = r25(c, c.consts[1], s264);
  zf::P p266 = zf::Ctx::cat(a1, a0);
  zf::P p267 = zf::Ctx::cat(p266, a1);
  zf::S s268 = c.unwrap(s265, p267);
  zf::S s269 = r27(c, c.consts[1], s268, b0);
  return c.keep(s269);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(44, {b0}, {&a0, &a1}, m)) return m;
  zf::S s270 = c.single(c.consts[2]);
  zf::S s271 = c.restrict_(b0, s270);
  const E24 e276 = E24{&a1, &a0};
  zf::S s277 = c.iter_m(45, s271, {}, {&a0, &a1}, [&](const zf::P& h272, zf::S t273) -> zf::S { return f24(c, e276, h272, t273); });
  zf::S s278 = c.raff(b0, c.lits[0]);
  const E25 e283 = E25{&a1, &a0};
  zf::S s284 = c.iter_m(46, s278, {}, {&a0, &a1}, [&](const zf::P& h279, zf::S t280) -> zf::S { return f25(c, e283, h279, t280); });
  zf::S s285 = c.uni(s277, s284);
  return c.keep(s285);
}
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(47, {b0}, {&a0, &a1}, m)) return m;
  zf::S s286 = c.single(c.consts[2]);
  zf::S s287 = c.restrict_(b0, s286);
  const E26 e292 = E26{&a1, &a0};
  zf::S s293 = c.iter_m(48, s287, {}, {&a0, &a1}, [&](const zf::P& h288, zf::S t289) -> zf::S { return f26(c, e292, h288, t289); });
  zf::S s294 = c.raff(b0, c.lits[0]);
  const E27 e299 = E27{&a1, &a0};
  zf::S s300 = c.iter_m(49, s294, {}, {&a0, &a1}, [&](const zf::P& h295, zf::S t296) -> zf::S { return f27(c, e299, h295, t296); });
  zf::S s301 = c.uni(s293, s300);
  return c.keep(s301);
}
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(50, {b0}, {&a0, &a1}, m)) return m;
  zf::S s302 = c.single(c.consts[2]);
  zf::S s303 = c.restrict_(b0, s302);
  const E28 e308 = E28{&a1, &a0};
  zf::S s309 = c.iter_m(51, s303, {}, {&a0, &a1}, [&](const zf::P& h304, zf::S t305) -> zf::S { return f28(c, e308, h304, t305); });
  zf::S s310 = c.raff(b0, c.lits[0]);
  const E29 e315 = E29{&a1, &a0};
  zf::S s316 = c.iter_m(52, s310, {}, {&a0, &a1}, [&](const zf::P& h311, zf::S t312) -> zf::S { return f29(c, e315, h311, t312); });
  zf::S s317 = c.uni(s309, s316);
  return c.keep(s317);
}
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(53, {b0}, {&a0, &a1}, m)) return m;
  zf::S s318 = c.single(c.consts[2]);
  zf::S s319 = c.restrict_(b0, s318);
  const E30 e324 = E30{&a1, &a0};
  zf::S s325 = c.iter_m(54, s319, {}, {&a0, &a1}, [&](const zf::P& h320, zf::S t321) -> zf::S { return f30(c, e324, h320, t321); });
  zf::S s326 = c.raff(b0, c.lits[0]);
  const E31 e331 = E31{&a1, &a0};
  zf::S s332 = c.iter_m(55, s326, {}, {&a0, &a1}, [&](const zf::P& h327, zf::S t328) -> zf::S { return f31(c, e331, h327, t328); });
  zf::S s333 = c.uni(s325, s332);
  return c.keep(s333);
}
static zf::S r25(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(56, {b0}, {&a0}, m)) return m;
  zf::S s334 = c.single(c.consts[2]);
  zf::S s335 = c.restrict_(b0, s334);
  const E32 e340 = E32{&a0};
  zf::S s341 = c.iter_m(57, s335, {}, {&a0}, [&](const zf::P& h336, zf::S t337) -> zf::S { return f32(c, e340, h336, t337); });
  zf::S s342 = c.raff(b0, c.lits[0]);
  const E33 e347 = E33{&a0};
  zf::S s348 = c.iter_m(58, s342, {}, {&a0}, [&](const zf::P& h343, zf::S t344) -> zf::S { return f33(c, e347, h343, t344); });
  zf::S s349 = c.uni(s341, s348);
  return c.keep(s349);
}
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(59, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s350 = c.single(c.consts[2]);
  zf::S s351 = c.restrict_(b0, s350);
  const E34 e356 = E34{&a1, &a0, b1};
  zf::S s357 = c.iter_m(60, s351, {b1}, {&a0, &a1}, [&](const zf::P& h352, zf::S t353) -> zf::S { return f34(c, e356, h352, t353); });
  zf::S s358 = c.raff(b0, c.lits[0]);
  const E35 e363 = E35{&a1, &a0, b1};
  zf::S s364 = c.iter_m(61, s358, {b1}, {&a0, &a1}, [&](const zf::P& h359, zf::S t360) -> zf::S { return f35(c, e363, h359, t360); });
  zf::S s365 = c.uni(s357, s364);
  return c.keep(s365);
}
static zf::S r27(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(62, {b0, b1}, {&a0}, m)) return m;
  zf::S s366 = c.single(c.consts[2]);
  zf::S s367 = c.restrict_(b0, s366);
  const E36 e372 = E36{&a0, b1};
  zf::S s373 = c.iter_m(63, s367, {b1}, {&a0}, [&](const zf::P& h368, zf::S t369) -> zf::S { return f36(c, e372, h368, t369); });
  zf::S s374 = c.raff(b0, c.lits[0]);
  const E37 e379 = E37{&a0, b1};
  zf::S s380 = c.iter_m(64, s374, {b1}, {&a0}, [&](const zf::P& h375, zf::S t376) -> zf::S { return f37(c, e379, h375, t376); });
  zf::S s381 = c.uni(s373, s380);
  return c.keep(s381);
}
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(65, {b0}, {&a0, &a1}, m)) return m;
  zf::S s382 = r35(c, c.consts[1], a1, a0, b0);
  return c.keep(s382);
}
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(66, {b0}, {&a0, &a1}, m)) return m;
  zf::S s383 = r36(c, c.consts[1], a1, a0, b0);
  return c.keep(s383);
}
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(67, {b0}, {&a0, &a1}, m)) return m;
  zf::S s384 = r37(c, c.consts[1], a1, a0, b0);
  return c.keep(s384);
}
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(68, {b0}, {&a0, &a1}, m)) return m;
  zf::S s385 = r38(c, c.consts[1], a0, a1, b0);
  return c.keep(s385);
}
static zf::S r32(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(69, {b0}, {&a0}, m)) return m;
  zf::S s386 = r39(c, c.consts[1], a0, b0);
  return c.keep(s386);
}
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(70, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s387 = c.unwrap(b0, a1);
  zf::S s388 = c.wrap(s387, a0);
  zf::S s389 = c.comp(s388, b1);
  return c.keep(s389);
}
static zf::S r34(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(71, {b0, b1}, {&a0}, m)) return m;
  zf::S s390 = c.single(a0);
  zf::S s391 = c.single(c.consts[3]);
  zf::S s392 = c.inter(s390, s391);
  zf::S s393 = c.unwrap(b1, c.consts[4]);
  zf::S s394 = c.unwrap(b1, c.consts[5]);
  zf::S s395 = c.comp(s393, s394);
  zf::S s396 = c.unwrap(b1, c.consts[6]);
  zf::S s397 = c.comp(s395, s396);
  zf::S s398 = c.comp(s392, s397);
  zf::S s399 = c.single(c.consts[4]);
  zf::S s400 = c.inter(s390, s399);
  zf::S s401 = c.unwrap(b1, c.consts[3]);
  zf::S s402 = c.comp(s401, s394);
  zf::S s403 = c.comp(s402, s396);
  zf::S s404 = c.comp(s400, s403);
  zf::S s405 = c.uni(s398, s404);
  zf::S s406 = c.single(c.consts[5]);
  zf::S s407 = c.inter(s390, s406);
  zf::S s408 = c.comp(s401, s393);
  zf::S s409 = c.comp(s408, s396);
  zf::S s410 = c.comp(s407, s409);
  zf::S s411 = c.uni(s405, s410);
  zf::S s412 = c.single(c.consts[6]);
  zf::S s413 = c.inter(s390, s412);
  zf::S s414 = c.comp(s408, s394);
  zf::S s415 = c.comp(s413, s414);
  zf::S s416 = c.uni(s411, s415);
  return c.keep(s416);
}
static zf::S r35(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(72, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s417 = c.single(c.consts[2]);
  zf::S s418 = c.restrict_(b0, s417);
  const E38 e423 = E38{&a1, &a2, &a0};
  zf::S s424 = c.iter_m(73, s418, {}, {&a0, &a1, &a2}, [&](const zf::P& h419, zf::S t420) -> zf::S { return f38(c, e423, h419, t420); });
  zf::S s425 = c.raff(b0, c.lits[0]);
  const E39 e430 = E39{&a1, &a2, &a0};
  zf::S s431 = c.iter_m(74, s425, {}, {&a0, &a1, &a2}, [&](const zf::P& h426, zf::S t427) -> zf::S { return f39(c, e430, h426, t427); });
  zf::S s432 = c.uni(s424, s431);
  return c.keep(s432);
}
static zf::S r36(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(75, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s433 = c.single(c.consts[2]);
  zf::S s434 = c.restrict_(b0, s433);
  const E40 e439 = E40{&a1, &a2, &a0};
  zf::S s440 = c.iter_m(76, s434, {}, {&a0, &a1, &a2}, [&](const zf::P& h435, zf::S t436) -> zf::S { return f40(c, e439, h435, t436); });
  zf::S s441 = c.raff(b0, c.lits[0]);
  const E41 e446 = E41{&a1, &a2, &a0};
  zf::S s447 = c.iter_m(77, s441, {}, {&a0, &a1, &a2}, [&](const zf::P& h442, zf::S t443) -> zf::S { return f41(c, e446, h442, t443); });
  zf::S s448 = c.uni(s440, s447);
  return c.keep(s448);
}
static zf::S r37(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(78, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s449 = c.single(c.consts[2]);
  zf::S s450 = c.restrict_(b0, s449);
  const E42 e455 = E42{&a1, &a2, &a0};
  zf::S s456 = c.iter_m(79, s450, {}, {&a0, &a1, &a2}, [&](const zf::P& h451, zf::S t452) -> zf::S { return f42(c, e455, h451, t452); });
  zf::S s457 = c.raff(b0, c.lits[0]);
  const E43 e462 = E43{&a1, &a2, &a0};
  zf::S s463 = c.iter_m(80, s457, {}, {&a0, &a1, &a2}, [&](const zf::P& h458, zf::S t459) -> zf::S { return f43(c, e462, h458, t459); });
  zf::S s464 = c.uni(s456, s463);
  return c.keep(s464);
}
static zf::S r38(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(81, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s465 = c.single(c.consts[2]);
  zf::S s466 = c.restrict_(b0, s465);
  const E44 e471 = E44{&a1, &a2, &a0};
  zf::S s472 = c.iter_m(82, s466, {}, {&a0, &a1, &a2}, [&](const zf::P& h467, zf::S t468) -> zf::S { return f44(c, e471, h467, t468); });
  zf::S s473 = c.raff(b0, c.lits[0]);
  const E45 e478 = E45{&a1, &a2, &a0};
  zf::S s479 = c.iter_m(83, s473, {}, {&a0, &a1, &a2}, [&](const zf::P& h474, zf::S t475) -> zf::S { return f45(c, e478, h474, t475); });
  zf::S s480 = c.uni(s472, s479);
  return c.keep(s480);
}
static zf::S r39(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(84, {b0}, {&a0, &a1}, m)) return m;
  zf::S s481 = c.single(c.consts[2]);
  zf::S s482 = c.restrict_(b0, s481);
  const E46 e487 = E46{&a1, &a0};
  zf::S s488 = c.iter_m(85, s482, {}, {&a0, &a1}, [&](const zf::P& h483, zf::S t484) -> zf::S { return f46(c, e487, h483, t484); });
  zf::S s489 = c.raff(b0, c.lits[0]);
  const E47 e494 = E47{&a1, &a0};
  zf::S s495 = c.iter_m(86, s489, {}, {&a0, &a1}, [&](const zf::P& h490, zf::S t491) -> zf::S { return f47(c, e494, h490, t491); });
  zf::S s496 = c.uni(s488, s495);
  return c.keep(s496);
}
static zf::S r40(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(87, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s497 = c.single(c.consts[15]);
  zf::S s498 = c.single(a1);
  zf::S s499 = c.wrap(s498, c.consts[4]);
  zf::S s500 = c.uni(s497, s499);
  zf::S s501 = c.single(a2);
  zf::S s502 = c.wrap(s501, c.consts[5]);
  zf::S s503 = c.uni(s500, s502);
  zf::S s504 = c.single(a0);
  zf::S s505 = c.wrap(s504, c.consts[6]);
  zf::S s506 = c.uni(s503, s505);
  return c.keep(s506);
}
static zf::S r41(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(88, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s507 = c.single(c.consts[16]);
  zf::S s508 = c.single(a1);
  zf::S s509 = c.wrap(s508, c.consts[3]);
  zf::S s510 = c.uni(s507, s509);
  zf::S s511 = c.single(a2);
  zf::S s512 = c.wrap(s511, c.consts[5]);
  zf::S s513 = c.uni(s510, s512);
  zf::S s514 = c.single(a0);
  zf::S s515 = c.wrap(s514, c.consts[6]);
  zf::S s516 = c.uni(s513, s515);
  return c.keep(s516);
}
static zf::S r42(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(89, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s517 = c.single(c.consts[17]);
  zf::S s518 = c.single(a1);
  zf::S s519 = c.wrap(s518, c.consts[3]);
  zf::S s520 = c.uni(s517, s519);
  zf::S s521 = c.single(a2);
  zf::S s522 = c.wrap(s521, c.consts[4]);
  zf::S s523 = c.uni(s520, s522);
  zf::S s524 = c.single(a0);
  zf::S s525 = c.wrap(s524, c.consts[6]);
  zf::S s526 = c.uni(s523, s525);
  return c.keep(s526);
}
static zf::S r43(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(90, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s527 = c.single(c.consts[18]);
  zf::S s528 = c.single(a2);
  zf::S s529 = c.wrap(s528, c.consts[3]);
  zf::S s530 = c.uni(s527, s529);
  zf::S s531 = c.single(a1);
  zf::S s532 = c.wrap(s531, c.consts[4]);
  zf::S s533 = c.uni(s530, s532);
  zf::S s534 = c.single(a0);
  zf::S s535 = c.wrap(s534, c.consts[5]);
  zf::S s536 = c.uni(s533, s535);
  return c.keep(s536);
}
static zf::S r44(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(91, {b0}, {&a0, &a1}, m)) return m;
  zf::S s537 = r45(c, c.consts[1], b0);
  zf::S s538 = c.raff(c.lits[5], s537);
  zf::S s539 = c.uni(s538, b0);
  zf::P p540 = zf::Ctx::cat(a1, a0);
  zf::S s541 = c.wrap(s539, p540);
  return c.keep(s541);
}
static zf::S r45(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(92, {b0}, {&a0}, m)) return m;
  zf::S s542 = c.single(c.consts[2]);
  zf::S s543 = c.restrict_(b0, s542);
  const E48 e548 = E48{&a0};
  zf::S s549 = c.iter_m(93, s543, {}, {&a0}, [&](const zf::P& h544, zf::S t545) -> zf::S { return f48(c, e548, h544, t545); });
  zf::S s550 = c.raff(b0, c.lits[0]);
  const E49 e555 = E49{&a0};
  zf::S s556 = c.iter_m(94, s550, {}, {&a0}, [&](const zf::P& h551, zf::S t552) -> zf::S { return f49(c, e555, h551, t552); });
  zf::S s557 = c.uni(s549, s556);
  return c.keep(s557);
}
static zf::S r46(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(95, {b0}, {&a0}, m)) return m;
  zf::S s558 = c.single(a0);
  return c.keep(s558);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.single(c.consts[0]);
  const E1 e5 = E1{};
  zf::S s6 = c.fix(s1, [&](zf::S x2) -> zf::S { return f1(c, e5, x2); });
  return s6;
}
}

static const zf::Program programs[] = {
  {"068977263c99e84e2c8f", &p0::run, 19, 6, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
