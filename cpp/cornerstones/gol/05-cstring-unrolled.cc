// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target cstring-unrolled (bytes dialect), transpiled from 05-cstring-unrolled.zippy; program key becc7153711340f79856
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "43.65.6c.6c.00"
//   c.consts[2] = "00"
//   c.lits[0]   = a literal, 1 paths
//   c.lits[1]   = a literal, 6 paths
//   c.lits[2]   = a literal, 7 paths
//   c.lits[3]   = a literal, 6 paths
//   c.mens[0]   = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; };
struct E4 { const zf::P* p0; };
struct E5 { const zf::P* p0; zf::S m0; };
struct E6 { const zf::P* p0; zf::S m0; };
struct E7 { const zf::P* p0; zf::S m0; };
struct E8 { const zf::P* p0; zf::S m0; };
struct E9 { const zf::P* p0; };
struct E10 { const zf::P* p0; };
struct E11 { const zf::P* p0; zf::S m0; };
struct E12 { const zf::P* p0; zf::S m0; };
struct E13 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E14 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E15 { const zf::P* p0; zf::S m0; };
struct E16 { const zf::P* p0; zf::S m0; };
struct E17 { const zf::P* p0; const zf::P* p1; };
struct E18 { const zf::P* p0; const zf::P* p1; };
struct E19 { const zf::P* p0; };
struct E20 { const zf::P* p0; };
struct E21 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E22 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E23 { const zf::P* p0; zf::S m0; };
struct E24 { const zf::P* p0; zf::S m0; };
struct E25 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E26 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E27 { const zf::P* p0; zf::S m0; };
struct E28 { const zf::P* p0; zf::S m0; };
struct E29 { const zf::P* p0; const zf::P* p1; };
struct E30 { const zf::P* p0; const zf::P* p1; };
struct E31 { const zf::P* p0; };
struct E32 { const zf::P* p0; };
struct E33 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E34 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E35 { const zf::P* p0; zf::S m0; };
struct E36 { const zf::P* p0; zf::S m0; };
struct E37 { const zf::P* p0; const zf::P* p1; };
struct E38 { const zf::P* p0; const zf::P* p1; };
struct E39 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E40 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E41 { const zf::P* p0; zf::S m0; };
struct E42 { const zf::P* p0; const zf::P* p1; };
struct E43 { const zf::P* p0; const zf::P* p1; };
struct E44 { const zf::P* p0; };
struct E45 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E46 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E47 { const zf::P* p0; zf::S m0; };
struct E48 { const zf::P* p0; const zf::P* p1; };
struct E49 { const zf::P* p0; const zf::P* p1; };
struct E50 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E51 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E52 { const zf::P* p0; const zf::P* p1; };
struct E53 { const zf::P* p0; const zf::P* p1; };
struct E54 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E55 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E56 { const zf::P* p0; const zf::P* p1; };
struct E57 { const zf::P* p0; const zf::P* p1; };
struct E58 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E59 { const zf::P* p0; const zf::P* p1; };
struct E60 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E61 { const zf::P* p0; const zf::P* p1; };
struct E62 { const zf::P* p0; const zf::P* p1; };
struct E63 { const zf::P* p0; const zf::P* p1; };
static zf::S r0(zf::Ctx& c, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r13(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r15(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r18(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r24(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1);
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r28(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r30(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r32(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r34(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r35(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r36(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r37(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r38(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r39(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r40(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r41(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r42(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r43(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h59, zf::S t60);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h66, zf::S t67);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h76, zf::S t77);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h83, zf::S t84);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h93, zf::S t94);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h100, zf::S t101);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h109, zf::S t110);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h116, zf::S t117);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h125, zf::S t126);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h132, zf::S t133);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h141, zf::S t142);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h148, zf::S t149);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h157, zf::S t158);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h164, zf::S t165);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h173, zf::S t174);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h180, zf::S t181);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h189, zf::S t190);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h196, zf::S t197);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h215, zf::S t216);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h222, zf::S t223);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h231, zf::S t232);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h238, zf::S t239);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h248, zf::S t249);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h255, zf::S t256);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h264, zf::S t265);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h271, zf::S t272);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h290, zf::S t291);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h297, zf::S t298);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h306, zf::S t307);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h313, zf::S t314);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h349, zf::S t350);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h355, zf::S t356);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h363, zf::S t364);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h370, zf::S t371);
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h379, zf::S t380);
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h387, zf::S t388);
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h394, zf::S t395);
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h403, zf::S t404);
static zf::S f45(zf::Ctx& c, const E45& e, const zf::P& h411, zf::S t412);
static zf::S f46(zf::Ctx& c, const E46& e, const zf::P& h418, zf::S t419);
static zf::S f47(zf::Ctx& c, const E47& e, const zf::P& h427, zf::S t428);
static zf::S f48(zf::Ctx& c, const E48& e, const zf::P& h437, zf::S t438);
static zf::S f49(zf::Ctx& c, const E49& e, const zf::P& h443, zf::S t444);
static zf::S f50(zf::Ctx& c, const E50& e, const zf::P& h451, zf::S t452);
static zf::S f51(zf::Ctx& c, const E51& e, const zf::P& h458, zf::S t459);
static zf::S f52(zf::Ctx& c, const E52& e, const zf::P& h467, zf::S t468);
static zf::S f53(zf::Ctx& c, const E53& e, const zf::P& h474, zf::S t475);
static zf::S f54(zf::Ctx& c, const E54& e, const zf::P& h483, zf::S t484);
static zf::S f55(zf::Ctx& c, const E55& e, const zf::P& h490, zf::S t491);
static zf::S f56(zf::Ctx& c, const E56& e, const zf::P& h499, zf::S t500);
static zf::S f57(zf::Ctx& c, const E57& e, const zf::P& h505, zf::S t506);
static zf::S f58(zf::Ctx& c, const E58& e, const zf::P& h513, zf::S t514);
static zf::S f59(zf::Ctx& c, const E59& e, const zf::P& h521, zf::S t522);
static zf::S f60(zf::Ctx& c, const E60& e, const zf::P& h529, zf::S t530);
static zf::S f61(zf::Ctx& c, const E61& e, const zf::P& h537, zf::S t538);
static zf::S f62(zf::Ctx& c, const E62& e, const zf::P& h543, zf::S t544);
static zf::S f63(zf::Ctx& c, const E63& e, const zf::P& h551, zf::S t552);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s13 = r4(c, p12, t11, e.m0);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18) {
  zf::P p19 = zf::Ctx::cat((*e.p0), h17);
  zf::S s20 = r5(c, p19, t18, e.m0);
  return s20;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27) {
  zf::P p28 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s29 = r6(c, p28, t27);
  return s29;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), h33);
  zf::S s36 = r7(c, p35, t34);
  return s36;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43) {
  zf::P p44 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s45 = r8(c, p44, t43, e.m0);
  return s45;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50) {
  zf::P p51 = zf::Ctx::cat((*e.p0), h49);
  zf::S s52 = r9(c, p51, t50, e.m0);
  return s52;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h59, zf::S t60) {
  zf::P p61 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s62 = r4(c, p61, t60, e.m0);
  return s62;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h66, zf::S t67) {
  zf::P p68 = zf::Ctx::cat((*e.p0), h66);
  zf::S s69 = r11(c, p68, t67, e.m0);
  return s69;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h76, zf::S t77) {
  zf::P p78 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s79 = r6(c, p78, t77);
  return s79;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h83, zf::S t84) {
  zf::P p85 = zf::Ctx::cat((*e.p0), h83);
  zf::S s86 = r13(c, p85, t84);
  return s86;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h93, zf::S t94) {
  zf::P p95 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s96 = r8(c, p95, t94, e.m0);
  return s96;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h100, zf::S t101) {
  zf::P p102 = zf::Ctx::cat((*e.p0), h100);
  zf::S s103 = r15(c, p102, t101, e.m0);
  return s103;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h109, zf::S t110) {
  zf::P p111 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s112 = r16(c, p111, (*e.p0), t110, e.m0);
  return s112;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h116, zf::S t117) {
  zf::P p118 = zf::Ctx::cat((*e.p1), h116);
  zf::S s119 = r17(c, p118, (*e.p0), t117, e.m0);
  return s119;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h125, zf::S t126) {
  zf::P p127 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s128 = r4(c, p127, t126, e.m0);
  return s128;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h132, zf::S t133) {
  zf::P p134 = zf::Ctx::cat((*e.p0), h132);
  zf::S s135 = r18(c, p134, t133, e.m0);
  return s135;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h141, zf::S t142) {
  zf::P p143 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s144 = r19(c, p143, (*e.p0), t142);
  return s144;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h148, zf::S t149) {
  zf::P p150 = zf::Ctx::cat((*e.p1), h148);
  zf::S s151 = r20(c, p150, (*e.p0), t149);
  return s151;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h157, zf::S t158) {
  zf::P p159 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s160 = r6(c, p159, t158);
  return s160;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h164, zf::S t165) {
  zf::P p166 = zf::Ctx::cat((*e.p0), h164);
  zf::S s167 = r21(c, p166, t165);
  return s167;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h173, zf::S t174) {
  zf::P p175 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s176 = r22(c, p175, (*e.p0), t174, e.m0);
  return s176;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h180, zf::S t181) {
  zf::P p182 = zf::Ctx::cat((*e.p1), h180);
  zf::S s183 = r23(c, p182, (*e.p0), t181, e.m0);
  return s183;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h189, zf::S t190) {
  zf::P p191 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s192 = r8(c, p191, t190, e.m0);
  return s192;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h196, zf::S t197) {
  zf::P p198 = zf::Ctx::cat((*e.p0), h196);
  zf::S s199 = r24(c, p198, t197, e.m0);
  return s199;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h215, zf::S t216) {
  zf::P p217 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s218 = r16(c, p217, (*e.p0), t216, e.m0);
  return s218;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h222, zf::S t223) {
  zf::P p224 = zf::Ctx::cat((*e.p1), h222);
  zf::S s225 = r27(c, p224, (*e.p0), t223, e.m0);
  return s225;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h231, zf::S t232) {
  zf::P p233 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s234 = r4(c, p233, t232, e.m0);
  return s234;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h238, zf::S t239) {
  zf::P p240 = zf::Ctx::cat((*e.p0), h238);
  zf::S s241 = r28(c, p240, t239, e.m0);
  return s241;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h248, zf::S t249) {
  zf::P p250 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s251 = r19(c, p250, (*e.p0), t249);
  return s251;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h255, zf::S t256) {
  zf::P p257 = zf::Ctx::cat((*e.p1), h255);
  zf::S s258 = r29(c, p257, (*e.p0), t256);
  return s258;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h264, zf::S t265) {
  zf::P p266 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s267 = r6(c, p266, t265);
  return s267;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h271, zf::S t272) {
  zf::P p273 = zf::Ctx::cat((*e.p0), h271);
  zf::S s274 = r30(c, p273, t272);
  return s274;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h290, zf::S t291) {
  zf::P p292 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s293 = r22(c, p292, (*e.p0), t291, e.m0);
  return s293;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h297, zf::S t298) {
  zf::P p299 = zf::Ctx::cat((*e.p1), h297);
  zf::S s300 = r31(c, p299, (*e.p0), t298, e.m0);
  return s300;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h306, zf::S t307) {
  zf::P p308 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s309 = r8(c, p308, t307, e.m0);
  return s309;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h313, zf::S t314) {
  zf::P p315 = zf::Ctx::cat((*e.p0), h313);
  zf::S s316 = r32(c, p315, t314, e.m0);
  return s316;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h349, zf::S t350) {
  zf::S s351 = r33(c, (*e.p0), (*e.p1), t350);
  return s351;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h355, zf::S t356) {
  zf::S s357 = r34(c, (*e.p0), (*e.p1), t356);
  return s357;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h363, zf::S t364) {
  zf::P p365 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s366 = r16(c, p365, (*e.p0), t364, e.m0);
  return s366;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h370, zf::S t371) {
  zf::P p372 = zf::Ctx::cat((*e.p1), h370);
  zf::S s373 = r35(c, p372, (*e.p0), t371, e.m0);
  return s373;
}
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h379, zf::S t380) {
  zf::P p381 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s382 = r4(c, p381, t380, e.m0);
  return s382;
}
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h387, zf::S t388) {
  zf::P p389 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s390 = r19(c, p389, (*e.p0), t388);
  return s390;
}
static zf::S f43(zf::Ctx& c, const E43& e, const zf::P& h394, zf::S t395) {
  zf::P p396 = zf::Ctx::cat((*e.p1), h394);
  zf::S s397 = r36(c, p396, (*e.p0), t395);
  return s397;
}
static zf::S f44(zf::Ctx& c, const E44& e, const zf::P& h403, zf::S t404) {
  zf::P p405 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s406 = r6(c, p405, t404);
  return s406;
}
static zf::S f45(zf::Ctx& c, const E45& e, const zf::P& h411, zf::S t412) {
  zf::P p413 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s414 = r22(c, p413, (*e.p0), t412, e.m0);
  return s414;
}
static zf::S f46(zf::Ctx& c, const E46& e, const zf::P& h418, zf::S t419) {
  zf::P p420 = zf::Ctx::cat((*e.p1), h418);
  zf::S s421 = r37(c, p420, (*e.p0), t419, e.m0);
  return s421;
}
static zf::S f47(zf::Ctx& c, const E47& e, const zf::P& h427, zf::S t428) {
  zf::P p429 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s430 = r8(c, p429, t428, e.m0);
  return s430;
}
static zf::S f48(zf::Ctx& c, const E48& e, const zf::P& h437, zf::S t438) {
  zf::S s439 = r33(c, (*e.p0), (*e.p1), t438);
  return s439;
}
static zf::S f49(zf::Ctx& c, const E49& e, const zf::P& h443, zf::S t444) {
  zf::S s445 = r38(c, (*e.p0), (*e.p1), t444);
  return s445;
}
static zf::S f50(zf::Ctx& c, const E50& e, const zf::P& h451, zf::S t452) {
  zf::P p453 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s454 = r16(c, p453, (*e.p0), t452, e.m0);
  return s454;
}
static zf::S f51(zf::Ctx& c, const E51& e, const zf::P& h458, zf::S t459) {
  zf::P p460 = zf::Ctx::cat((*e.p1), h458);
  zf::S s461 = r39(c, p460, (*e.p0), t459, e.m0);
  return s461;
}
static zf::S f52(zf::Ctx& c, const E52& e, const zf::P& h467, zf::S t468) {
  zf::P p469 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s470 = r19(c, p469, (*e.p0), t468);
  return s470;
}
static zf::S f53(zf::Ctx& c, const E53& e, const zf::P& h474, zf::S t475) {
  zf::P p476 = zf::Ctx::cat((*e.p1), h474);
  zf::S s477 = r40(c, p476, (*e.p0), t475);
  return s477;
}
static zf::S f54(zf::Ctx& c, const E54& e, const zf::P& h483, zf::S t484) {
  zf::P p485 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s486 = r22(c, p485, (*e.p0), t484, e.m0);
  return s486;
}
static zf::S f55(zf::Ctx& c, const E55& e, const zf::P& h490, zf::S t491) {
  zf::P p492 = zf::Ctx::cat((*e.p1), h490);
  zf::S s493 = r41(c, p492, (*e.p0), t491, e.m0);
  return s493;
}
static zf::S f56(zf::Ctx& c, const E56& e, const zf::P& h499, zf::S t500) {
  zf::S s501 = r33(c, (*e.p0), (*e.p1), t500);
  return s501;
}
static zf::S f57(zf::Ctx& c, const E57& e, const zf::P& h505, zf::S t506) {
  zf::S s507 = r42(c, (*e.p0), (*e.p1), t506);
  return s507;
}
static zf::S f58(zf::Ctx& c, const E58& e, const zf::P& h513, zf::S t514) {
  zf::P p515 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s516 = r16(c, p515, (*e.p0), t514, e.m0);
  return s516;
}
static zf::S f59(zf::Ctx& c, const E59& e, const zf::P& h521, zf::S t522) {
  zf::P p523 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s524 = r19(c, p523, (*e.p0), t522);
  return s524;
}
static zf::S f60(zf::Ctx& c, const E60& e, const zf::P& h529, zf::S t530) {
  zf::P p531 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s532 = r22(c, p531, (*e.p0), t530, e.m0);
  return s532;
}
static zf::S f61(zf::Ctx& c, const E61& e, const zf::P& h537, zf::S t538) {
  zf::S s539 = r33(c, (*e.p0), (*e.p1), t538);
  return s539;
}
static zf::S f62(zf::Ctx& c, const E62& e, const zf::P& h543, zf::S t544) {
  zf::S s545 = r43(c, (*e.p0), (*e.p1), t544);
  return s545;
}
static zf::S f63(zf::Ctx& c, const E63& e, const zf::P& h551, zf::S t552) {
  zf::S s553 = r33(c, (*e.p0), (*e.p1), t552);
  return s553;
}
static zf::S r0(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {}, m)) return m;
  zf::S s2 = c.unwrap(b0, c.consts[1]);
  zf::S s3 = r1(c, c.consts[0], s2, b0);
  zf::S s4 = r2(c, c.consts[0], s2);
  zf::S s5 = r3(c, c.consts[0], s4, b0);
  zf::S s6 = c.uni(s3, s5);
  zf::S s7 = c.wrap(s6, c.consts[1]);
  return c.keep(s7);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(2, {b0, b1}, {&a0}, m)) return m;
  zf::S s8 = c.single(c.consts[2]);
  zf::S s9 = c.restrict_(b0, s8);
  const E1 e14 = E1{&a0, b1};
  zf::S s15 = c.iter_m(3, s9, {b1}, {&a0}, [&](const zf::P& h10, zf::S t11) -> zf::S { return f1(c, e14, h10, t11); });
  zf::S s16 = c.raff(b0, c.lits[0]);
  const E2 e21 = E2{&a0, b1};
  zf::S s22 = c.iter_m(4, s16, {b1}, {&a0}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f2(c, e21, h17, t18); });
  zf::S s23 = c.uni(s15, s22);
  return c.keep(s23);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0}, {&a0}, m)) return m;
  zf::S s24 = c.single(c.consts[2]);
  zf::S s25 = c.restrict_(b0, s24);
  const E3 e30 = E3{&a0};
  zf::S s31 = c.iter_m(6, s25, {}, {&a0}, [&](const zf::P& h26, zf::S t27) -> zf::S { return f3(c, e30, h26, t27); });
  zf::S s32 = c.raff(b0, c.lits[0]);
  const E4 e37 = E4{&a0};
  zf::S s38 = c.iter_m(7, s32, {}, {&a0}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f4(c, e37, h33, t34); });
  zf::S s39 = c.uni(s31, s38);
  return c.keep(s39);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(8, {b0, b1}, {&a0}, m)) return m;
  zf::S s40 = c.single(c.consts[2]);
  zf::S s41 = c.restrict_(b0, s40);
  const E5 e46 = E5{&a0, b1};
  zf::S s47 = c.iter_m(9, s41, {b1}, {&a0}, [&](const zf::P& h42, zf::S t43) -> zf::S { return f5(c, e46, h42, t43); });
  zf::S s48 = c.raff(b0, c.lits[0]);
  const E6 e53 = E6{&a0, b1};
  zf::S s54 = c.iter_m(10, s48, {b1}, {&a0}, [&](const zf::P& h49, zf::S t50) -> zf::S { return f6(c, e53, h49, t50); });
  zf::S s55 = c.uni(s47, s54);
  return c.keep(s55);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(11, {b0, b1}, {&a0}, m)) return m;
  zf::S s56 = r10(c, c.consts[0], a0, b0, b1);
  return c.keep(s56);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {b0, b1}, {&a0}, m)) return m;
  zf::S s57 = c.single(c.consts[2]);
  zf::S s58 = c.restrict_(b0, s57);
  const E7 e63 = E7{&a0, b1};
  zf::S s64 = c.iter_m(13, s58, {b1}, {&a0}, [&](const zf::P& h59, zf::S t60) -> zf::S { return f7(c, e63, h59, t60); });
  zf::S s65 = c.raff(b0, c.lits[0]);
  const E8 e70 = E8{&a0, b1};
  zf::S s71 = c.iter_m(14, s65, {b1}, {&a0}, [&](const zf::P& h66, zf::S t67) -> zf::S { return f8(c, e70, h66, t67); });
  zf::S s72 = c.uni(s64, s71);
  return c.keep(s72);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(15, {b0}, {&a0}, m)) return m;
  zf::S s73 = r12(c, c.consts[0], a0, b0);
  return c.keep(s73);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0}, {&a0}, m)) return m;
  zf::S s74 = c.single(c.consts[2]);
  zf::S s75 = c.restrict_(b0, s74);
  const E9 e80 = E9{&a0};
  zf::S s81 = c.iter_m(17, s75, {}, {&a0}, [&](const zf::P& h76, zf::S t77) -> zf::S { return f9(c, e80, h76, t77); });
  zf::S s82 = c.raff(b0, c.lits[0]);
  const E10 e87 = E10{&a0};
  zf::S s88 = c.iter_m(18, s82, {}, {&a0}, [&](const zf::P& h83, zf::S t84) -> zf::S { return f10(c, e87, h83, t84); });
  zf::S s89 = c.uni(s81, s88);
  return c.keep(s89);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0, b1}, {&a0}, m)) return m;
  zf::S s90 = r14(c, c.consts[0], a0, b0, b1);
  return c.keep(s90);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0, b1}, {&a0}, m)) return m;
  zf::S s91 = c.single(c.consts[2]);
  zf::S s92 = c.restrict_(b0, s91);
  const E11 e97 = E11{&a0, b1};
  zf::S s98 = c.iter_m(21, s92, {b1}, {&a0}, [&](const zf::P& h93, zf::S t94) -> zf::S { return f11(c, e97, h93, t94); });
  zf::S s99 = c.raff(b0, c.lits[0]);
  const E12 e104 = E12{&a0, b1};
  zf::S s105 = c.iter_m(22, s99, {b1}, {&a0}, [&](const zf::P& h100, zf::S t101) -> zf::S { return f12(c, e104, h100, t101); });
  zf::S s106 = c.uni(s98, s105);
  return c.keep(s106);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s107 = c.single(c.consts[2]);
  zf::S s108 = c.restrict_(b0, s107);
  const E13 e113 = E13{&a1, &a0, b1};
  zf::S s114 = c.iter_m(24, s108, {b1}, {&a0, &a1}, [&](const zf::P& h109, zf::S t110) -> zf::S { return f13(c, e113, h109, t110); });
  zf::S s115 = c.raff(b0, c.lits[0]);
  const E14 e120 = E14{&a1, &a0, b1};
  zf::S s121 = c.iter_m(25, s115, {b1}, {&a0, &a1}, [&](const zf::P& h116, zf::S t117) -> zf::S { return f14(c, e120, h116, t117); });
  zf::S s122 = c.uni(s114, s121);
  return c.keep(s122);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0, b1}, {&a0}, m)) return m;
  zf::S s123 = c.single(c.consts[2]);
  zf::S s124 = c.restrict_(b0, s123);
  const E15 e129 = E15{&a0, b1};
  zf::S s130 = c.iter_m(27, s124, {b1}, {&a0}, [&](const zf::P& h125, zf::S t126) -> zf::S { return f15(c, e129, h125, t126); });
  zf::S s131 = c.raff(b0, c.lits[0]);
  const E16 e136 = E16{&a0, b1};
  zf::S s137 = c.iter_m(28, s131, {b1}, {&a0}, [&](const zf::P& h132, zf::S t133) -> zf::S { return f16(c, e136, h132, t133); });
  zf::S s138 = c.uni(s130, s137);
  return c.keep(s138);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0}, {&a0, &a1}, m)) return m;
  zf::S s139 = c.single(c.consts[2]);
  zf::S s140 = c.restrict_(b0, s139);
  const E17 e145 = E17{&a1, &a0};
  zf::S s146 = c.iter_m(30, s140, {}, {&a0, &a1}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f17(c, e145, h141, t142); });
  zf::S s147 = c.raff(b0, c.lits[0]);
  const E18 e152 = E18{&a1, &a0};
  zf::S s153 = c.iter_m(31, s147, {}, {&a0, &a1}, [&](const zf::P& h148, zf::S t149) -> zf::S { return f18(c, e152, h148, t149); });
  zf::S s154 = c.uni(s146, s153);
  return c.keep(s154);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {&a0}, m)) return m;
  zf::S s155 = c.single(c.consts[2]);
  zf::S s156 = c.restrict_(b0, s155);
  const E19 e161 = E19{&a0};
  zf::S s162 = c.iter_m(33, s156, {}, {&a0}, [&](const zf::P& h157, zf::S t158) -> zf::S { return f19(c, e161, h157, t158); });
  zf::S s163 = c.raff(b0, c.lits[0]);
  const E20 e168 = E20{&a0};
  zf::S s169 = c.iter_m(34, s163, {}, {&a0}, [&](const zf::P& h164, zf::S t165) -> zf::S { return f20(c, e168, h164, t165); });
  zf::S s170 = c.uni(s162, s169);
  return c.keep(s170);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s171 = c.single(c.consts[2]);
  zf::S s172 = c.restrict_(b0, s171);
  const E21 e177 = E21{&a1, &a0, b1};
  zf::S s178 = c.iter_m(36, s172, {b1}, {&a0, &a1}, [&](const zf::P& h173, zf::S t174) -> zf::S { return f21(c, e177, h173, t174); });
  zf::S s179 = c.raff(b0, c.lits[0]);
  const E22 e184 = E22{&a1, &a0, b1};
  zf::S s185 = c.iter_m(37, s179, {b1}, {&a0, &a1}, [&](const zf::P& h180, zf::S t181) -> zf::S { return f22(c, e184, h180, t181); });
  zf::S s186 = c.uni(s178, s185);
  return c.keep(s186);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(38, {b0, b1}, {&a0}, m)) return m;
  zf::S s187 = c.single(c.consts[2]);
  zf::S s188 = c.restrict_(b0, s187);
  const E23 e193 = E23{&a0, b1};
  zf::S s194 = c.iter_m(39, s188, {b1}, {&a0}, [&](const zf::P& h189, zf::S t190) -> zf::S { return f23(c, e193, h189, t190); });
  zf::S s195 = c.raff(b0, c.lits[0]);
  const E24 e200 = E24{&a0, b1};
  zf::S s201 = c.iter_m(40, s195, {b1}, {&a0}, [&](const zf::P& h196, zf::S t197) -> zf::S { return f24(c, e200, h196, t197); });
  zf::S s202 = c.uni(s194, s201);
  return c.keep(s202);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s203 = r25(c, a1, a0);
  zf::S s204 = c.unwrap(b1, c.consts[1]);
  zf::S s205 = c.inter(s203, s204);
  zf::S s206 = c.range(s205, 2, 3);
  zf::S s207 = r26(c, a1, a0, s206);
  zf::S s208 = r25(c, a1, a0);
  zf::S s209 = c.inter(s208, s204);
  zf::S s210 = c.range(s209, 3, 4);
  zf::S s211 = r26(c, a1, a0, s210);
  zf::S s212 = c.sub(s207, s211);
  return c.keep(s212);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s213 = c.single(c.consts[2]);
  zf::S s214 = c.restrict_(b0, s213);
  const E25 e219 = E25{&a1, &a0, b1};
  zf::S s220 = c.iter_m(43, s214, {b1}, {&a0, &a1}, [&](const zf::P& h215, zf::S t216) -> zf::S { return f25(c, e219, h215, t216); });
  zf::S s221 = c.raff(b0, c.lits[0]);
  const E26 e226 = E26{&a1, &a0, b1};
  zf::S s227 = c.iter_m(44, s221, {b1}, {&a0, &a1}, [&](const zf::P& h222, zf::S t223) -> zf::S { return f26(c, e226, h222, t223); });
  zf::S s228 = c.uni(s220, s227);
  return c.keep(s228);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0, b1}, {&a0}, m)) return m;
  zf::S s229 = c.single(c.consts[2]);
  zf::S s230 = c.restrict_(b0, s229);
  const E27 e235 = E27{&a0, b1};
  zf::S s236 = c.iter_m(46, s230, {b1}, {&a0}, [&](const zf::P& h231, zf::S t232) -> zf::S { return f27(c, e235, h231, t232); });
  zf::S s237 = c.raff(b0, c.lits[0]);
  const E28 e242 = E28{&a0, b1};
  zf::S s243 = c.iter_m(47, s237, {b1}, {&a0}, [&](const zf::P& h238, zf::S t239) -> zf::S { return f28(c, e242, h238, t239); });
  zf::S s244 = c.uni(s236, s243);
  return c.keep(s244);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(48, {b0}, {&a0, &a1}, m)) return m;
  zf::S s245 = r25(c, a1, a0);
  return c.keep(s245);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(49, {b0}, {&a0, &a1}, m)) return m;
  zf::S s246 = c.single(c.consts[2]);
  zf::S s247 = c.restrict_(b0, s246);
  const E29 e252 = E29{&a1, &a0};
  zf::S s253 = c.iter_m(50, s247, {}, {&a0, &a1}, [&](const zf::P& h248, zf::S t249) -> zf::S { return f29(c, e252, h248, t249); });
  zf::S s254 = c.raff(b0, c.lits[0]);
  const E30 e259 = E30{&a1, &a0};
  zf::S s260 = c.iter_m(51, s254, {}, {&a0, &a1}, [&](const zf::P& h255, zf::S t256) -> zf::S { return f30(c, e259, h255, t256); });
  zf::S s261 = c.uni(s253, s260);
  return c.keep(s261);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(52, {b0}, {&a0}, m)) return m;
  zf::S s262 = c.single(c.consts[2]);
  zf::S s263 = c.restrict_(b0, s262);
  const E31 e268 = E31{&a0};
  zf::S s269 = c.iter_m(53, s263, {}, {&a0}, [&](const zf::P& h264, zf::S t265) -> zf::S { return f31(c, e268, h264, t265); });
  zf::S s270 = c.raff(b0, c.lits[0]);
  const E32 e275 = E32{&a0};
  zf::S s276 = c.iter_m(54, s270, {}, {&a0}, [&](const zf::P& h271, zf::S t272) -> zf::S { return f32(c, e275, h271, t272); });
  zf::S s277 = c.uni(s269, s276);
  return c.keep(s277);
}
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(55, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s278 = r25(c, a1, a0);
  zf::S s279 = c.unwrap(b1, c.consts[1]);
  zf::S s280 = c.inter(s278, s279);
  zf::S s281 = c.range(s280, 3, 4);
  zf::S s282 = r26(c, a1, a0, s281);
  zf::S s283 = r25(c, a1, a0);
  zf::S s284 = c.inter(s283, s279);
  zf::S s285 = c.range(s284, 4, 5);
  zf::S s286 = r26(c, a1, a0, s285);
  zf::S s287 = c.sub(s282, s286);
  return c.keep(s287);
}
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(56, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s288 = c.single(c.consts[2]);
  zf::S s289 = c.restrict_(b0, s288);
  const E33 e294 = E33{&a1, &a0, b1};
  zf::S s295 = c.iter_m(57, s289, {b1}, {&a0, &a1}, [&](const zf::P& h290, zf::S t291) -> zf::S { return f33(c, e294, h290, t291); });
  zf::S s296 = c.raff(b0, c.lits[0]);
  const E34 e301 = E34{&a1, &a0, b1};
  zf::S s302 = c.iter_m(58, s296, {b1}, {&a0, &a1}, [&](const zf::P& h297, zf::S t298) -> zf::S { return f34(c, e301, h297, t298); });
  zf::S s303 = c.uni(s295, s302);
  return c.keep(s303);
}
static zf::S r24(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(59, {b0, b1}, {&a0}, m)) return m;
  zf::S s304 = c.single(c.consts[2]);
  zf::S s305 = c.restrict_(b0, s304);
  const E35 e310 = E35{&a0, b1};
  zf::S s311 = c.iter_m(60, s305, {b1}, {&a0}, [&](const zf::P& h306, zf::S t307) -> zf::S { return f35(c, e310, h306, t307); });
  zf::S s312 = c.raff(b0, c.lits[0]);
  const E36 e317 = E36{&a0, b1};
  zf::S s318 = c.iter_m(61, s312, {b1}, {&a0}, [&](const zf::P& h313, zf::S t314) -> zf::S { return f36(c, e317, h313, t314); });
  zf::S s319 = c.uni(s311, s318);
  return c.keep(s319);
}
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(62, {}, {&a0, &a1}, m)) return m;
  zf::S s320 = c.unwrap(c.lits[1], a0);
  zf::S s321 = c.unwrap(c.lits[1], a1);
  zf::S s322 = c.comp(s320, s321);
  zf::S s323 = c.unwrap(c.lits[2], a1);
  zf::S s324 = c.comp(s320, s323);
  zf::S s325 = c.uni(s322, s324);
  zf::S s326 = c.unwrap(c.lits[3], a1);
  zf::S s327 = c.comp(s320, s326);
  zf::S s328 = c.uni(s325, s327);
  zf::S s329 = c.unwrap(c.lits[2], a0);
  zf::S s330 = c.comp(s329, s321);
  zf::S s331 = c.uni(s328, s330);
  zf::S s332 = c.comp(s329, s323);
  zf::S s333 = c.uni(s331, s332);
  zf::S s334 = c.comp(s329, s326);
  zf::S s335 = c.uni(s333, s334);
  zf::S s336 = c.unwrap(c.lits[3], a0);
  zf::S s337 = c.comp(s336, s321);
  zf::S s338 = c.uni(s335, s337);
  zf::S s339 = c.comp(s336, s323);
  zf::S s340 = c.uni(s338, s339);
  zf::S s341 = c.comp(s336, s326);
  zf::S s342 = c.uni(s340, s341);
  zf::S s343 = c.single(a0);
  zf::S s344 = c.single(a1);
  zf::S s345 = c.comp(s343, s344);
  zf::S s346 = c.sub(s342, s345);
  return c.keep(s346);
}
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(63, {b0}, {&a0, &a1}, m)) return m;
  zf::S s347 = c.single(c.consts[2]);
  zf::S s348 = c.restrict_(b0, s347);
  const E37 e352 = E37{&a0, &a1};
  zf::S s353 = c.iter_m(64, s348, {}, {&a0, &a1}, [&](const zf::P& h349, zf::S t350) -> zf::S { return f37(c, e352, h349, t350); });
  zf::S s354 = c.raff(b0, c.lits[0]);
  const E38 e358 = E38{&a0, &a1};
  zf::S s359 = c.iter_m(65, s354, {}, {&a0, &a1}, [&](const zf::P& h355, zf::S t356) -> zf::S { return f38(c, e358, h355, t356); });
  zf::S s360 = c.uni(s353, s359);
  return c.keep(s360);
}
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(66, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s361 = c.single(c.consts[2]);
  zf::S s362 = c.restrict_(b0, s361);
  const E39 e367 = E39{&a1, &a0, b1};
  zf::S s368 = c.iter_m(67, s362, {b1}, {&a0, &a1}, [&](const zf::P& h363, zf::S t364) -> zf::S { return f39(c, e367, h363, t364); });
  zf::S s369 = c.raff(b0, c.lits[0]);
  const E40 e374 = E40{&a1, &a0, b1};
  zf::S s375 = c.iter_m(68, s369, {b1}, {&a0, &a1}, [&](const zf::P& h370, zf::S t371) -> zf::S { return f40(c, e374, h370, t371); });
  zf::S s376 = c.uni(s368, s375);
  return c.keep(s376);
}
static zf::S r28(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(69, {b0, b1}, {&a0}, m)) return m;
  zf::S s377 = c.single(c.consts[2]);
  zf::S s378 = c.restrict_(b0, s377);
  const E41 e383 = E41{&a0, b1};
  zf::S s384 = c.iter_m(70, s378, {b1}, {&a0}, [&](const zf::P& h379, zf::S t380) -> zf::S { return f41(c, e383, h379, t380); });
  return c.keep(s384);
}
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(71, {b0}, {&a0, &a1}, m)) return m;
  zf::S s385 = c.single(c.consts[2]);
  zf::S s386 = c.restrict_(b0, s385);
  const E42 e391 = E42{&a1, &a0};
  zf::S s392 = c.iter_m(72, s386, {}, {&a0, &a1}, [&](const zf::P& h387, zf::S t388) -> zf::S { return f42(c, e391, h387, t388); });
  zf::S s393 = c.raff(b0, c.lits[0]);
  const E43 e398 = E43{&a1, &a0};
  zf::S s399 = c.iter_m(73, s393, {}, {&a0, &a1}, [&](const zf::P& h394, zf::S t395) -> zf::S { return f43(c, e398, h394, t395); });
  zf::S s400 = c.uni(s392, s399);
  return c.keep(s400);
}
static zf::S r30(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(74, {b0}, {&a0}, m)) return m;
  zf::S s401 = c.single(c.consts[2]);
  zf::S s402 = c.restrict_(b0, s401);
  const E44 e407 = E44{&a0};
  zf::S s408 = c.iter_m(75, s402, {}, {&a0}, [&](const zf::P& h403, zf::S t404) -> zf::S { return f44(c, e407, h403, t404); });
  return c.keep(s408);
}
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(76, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s409 = c.single(c.consts[2]);
  zf::S s410 = c.restrict_(b0, s409);
  const E45 e415 = E45{&a1, &a0, b1};
  zf::S s416 = c.iter_m(77, s410, {b1}, {&a0, &a1}, [&](const zf::P& h411, zf::S t412) -> zf::S { return f45(c, e415, h411, t412); });
  zf::S s417 = c.raff(b0, c.lits[0]);
  const E46 e422 = E46{&a1, &a0, b1};
  zf::S s423 = c.iter_m(78, s417, {b1}, {&a0, &a1}, [&](const zf::P& h418, zf::S t419) -> zf::S { return f46(c, e422, h418, t419); });
  zf::S s424 = c.uni(s416, s423);
  return c.keep(s424);
}
static zf::S r32(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(79, {b0, b1}, {&a0}, m)) return m;
  zf::S s425 = c.single(c.consts[2]);
  zf::S s426 = c.restrict_(b0, s425);
  const E47 e431 = E47{&a0, b1};
  zf::S s432 = c.iter_m(80, s426, {b1}, {&a0}, [&](const zf::P& h427, zf::S t428) -> zf::S { return f47(c, e431, h427, t428); });
  return c.keep(s432);
}
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(81, {b0}, {&a0, &a1}, m)) return m;
  zf::P p433 = zf::Ctx::cat(a0, a1);
  zf::S s434 = c.single(p433);
  return c.keep(s434);
}
static zf::S r34(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(82, {b0}, {&a0, &a1}, m)) return m;
  zf::S s435 = c.single(c.consts[2]);
  zf::S s436 = c.restrict_(b0, s435);
  const E48 e440 = E48{&a0, &a1};
  zf::S s441 = c.iter_m(83, s436, {}, {&a0, &a1}, [&](const zf::P& h437, zf::S t438) -> zf::S { return f48(c, e440, h437, t438); });
  zf::S s442 = c.raff(b0, c.lits[0]);
  const E49 e446 = E49{&a0, &a1};
  zf::S s447 = c.iter_m(84, s442, {}, {&a0, &a1}, [&](const zf::P& h443, zf::S t444) -> zf::S { return f49(c, e446, h443, t444); });
  zf::S s448 = c.uni(s441, s447);
  return c.keep(s448);
}
static zf::S r35(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(85, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s449 = c.single(c.consts[2]);
  zf::S s450 = c.restrict_(b0, s449);
  const E50 e455 = E50{&a1, &a0, b1};
  zf::S s456 = c.iter_m(86, s450, {b1}, {&a0, &a1}, [&](const zf::P& h451, zf::S t452) -> zf::S { return f50(c, e455, h451, t452); });
  zf::S s457 = c.raff(b0, c.lits[0]);
  const E51 e462 = E51{&a1, &a0, b1};
  zf::S s463 = c.iter_m(87, s457, {b1}, {&a0, &a1}, [&](const zf::P& h458, zf::S t459) -> zf::S { return f51(c, e462, h458, t459); });
  zf::S s464 = c.uni(s456, s463);
  return c.keep(s464);
}
static zf::S r36(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(88, {b0}, {&a0, &a1}, m)) return m;
  zf::S s465 = c.single(c.consts[2]);
  zf::S s466 = c.restrict_(b0, s465);
  const E52 e471 = E52{&a1, &a0};
  zf::S s472 = c.iter_m(89, s466, {}, {&a0, &a1}, [&](const zf::P& h467, zf::S t468) -> zf::S { return f52(c, e471, h467, t468); });
  zf::S s473 = c.raff(b0, c.lits[0]);
  const E53 e478 = E53{&a1, &a0};
  zf::S s479 = c.iter_m(90, s473, {}, {&a0, &a1}, [&](const zf::P& h474, zf::S t475) -> zf::S { return f53(c, e478, h474, t475); });
  zf::S s480 = c.uni(s472, s479);
  return c.keep(s480);
}
static zf::S r37(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(91, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s481 = c.single(c.consts[2]);
  zf::S s482 = c.restrict_(b0, s481);
  const E54 e487 = E54{&a1, &a0, b1};
  zf::S s488 = c.iter_m(92, s482, {b1}, {&a0, &a1}, [&](const zf::P& h483, zf::S t484) -> zf::S { return f54(c, e487, h483, t484); });
  zf::S s489 = c.raff(b0, c.lits[0]);
  const E55 e494 = E55{&a1, &a0, b1};
  zf::S s495 = c.iter_m(93, s489, {b1}, {&a0, &a1}, [&](const zf::P& h490, zf::S t491) -> zf::S { return f55(c, e494, h490, t491); });
  zf::S s496 = c.uni(s488, s495);
  return c.keep(s496);
}
static zf::S r38(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(94, {b0}, {&a0, &a1}, m)) return m;
  zf::S s497 = c.single(c.consts[2]);
  zf::S s498 = c.restrict_(b0, s497);
  const E56 e502 = E56{&a0, &a1};
  zf::S s503 = c.iter_m(95, s498, {}, {&a0, &a1}, [&](const zf::P& h499, zf::S t500) -> zf::S { return f56(c, e502, h499, t500); });
  zf::S s504 = c.raff(b0, c.lits[0]);
  const E57 e508 = E57{&a0, &a1};
  zf::S s509 = c.iter_m(96, s504, {}, {&a0, &a1}, [&](const zf::P& h505, zf::S t506) -> zf::S { return f57(c, e508, h505, t506); });
  zf::S s510 = c.uni(s503, s509);
  return c.keep(s510);
}
static zf::S r39(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(97, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s511 = c.single(c.consts[2]);
  zf::S s512 = c.restrict_(b0, s511);
  const E58 e517 = E58{&a1, &a0, b1};
  zf::S s518 = c.iter_m(98, s512, {b1}, {&a0, &a1}, [&](const zf::P& h513, zf::S t514) -> zf::S { return f58(c, e517, h513, t514); });
  return c.keep(s518);
}
static zf::S r40(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(99, {b0}, {&a0, &a1}, m)) return m;
  zf::S s519 = c.single(c.consts[2]);
  zf::S s520 = c.restrict_(b0, s519);
  const E59 e525 = E59{&a1, &a0};
  zf::S s526 = c.iter_m(100, s520, {}, {&a0, &a1}, [&](const zf::P& h521, zf::S t522) -> zf::S { return f59(c, e525, h521, t522); });
  return c.keep(s526);
}
static zf::S r41(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(101, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s527 = c.single(c.consts[2]);
  zf::S s528 = c.restrict_(b0, s527);
  const E60 e533 = E60{&a1, &a0, b1};
  zf::S s534 = c.iter_m(102, s528, {b1}, {&a0, &a1}, [&](const zf::P& h529, zf::S t530) -> zf::S { return f60(c, e533, h529, t530); });
  return c.keep(s534);
}
static zf::S r42(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(103, {b0}, {&a0, &a1}, m)) return m;
  zf::S s535 = c.single(c.consts[2]);
  zf::S s536 = c.restrict_(b0, s535);
  const E61 e540 = E61{&a0, &a1};
  zf::S s541 = c.iter_m(104, s536, {}, {&a0, &a1}, [&](const zf::P& h537, zf::S t538) -> zf::S { return f61(c, e540, h537, t538); });
  zf::S s542 = c.raff(b0, c.lits[0]);
  const E62 e546 = E62{&a0, &a1};
  zf::S s547 = c.iter_m(105, s542, {}, {&a0, &a1}, [&](const zf::P& h543, zf::S t544) -> zf::S { return f62(c, e546, h543, t544); });
  zf::S s548 = c.uni(s541, s547);
  return c.keep(s548);
}
static zf::S r43(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(106, {b0}, {&a0, &a1}, m)) return m;
  zf::S s549 = c.single(c.consts[2]);
  zf::S s550 = c.restrict_(b0, s549);
  const E63 e554 = E63{&a0, &a1};
  zf::S s555 = c.iter_m(107, s550, {}, {&a0, &a1}, [&](const zf::P& h551, zf::S t552) -> zf::S { return f63(c, e554, h551, t552); });
  return c.keep(s555);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"becc7153711340f79856", &p0::run, 3, 4, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
