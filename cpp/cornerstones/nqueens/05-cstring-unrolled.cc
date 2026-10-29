// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring-unrolled (bytes dialect), transpiled from 05-cstring-unrolled.zippy; program key 4f745a6ceb815698dd70
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "34.00"
//   c.consts[2] = "31.00"
//   c.consts[3] = "00"
//   c.consts[4] = "32.00"
//   c.consts[5] = "33.00"
//   c.lits[0]   = a literal, 10 paths
//   c.lits[1]   = a literal, 1 paths
//   c.lits[2]   = a literal, 16 paths
//   c.lits[3]   = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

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
struct E13 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E14 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E15 { const zf::P* p0; const zf::P* p1; };
struct E16 { const zf::P* p0; const zf::P* p1; };
struct E17 { const zf::P* p0; const zf::P* p1; };
struct E18 { const zf::P* p0; const zf::P* p1; };
struct E19 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E20 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E21 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E22 { const zf::P* p0; const zf::P* p1; };
struct E23 { const zf::P* p0; const zf::P* p1; };
struct E24 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E25 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E26 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E27 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E28 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E29 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E30 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E31 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E32 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E33 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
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
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S r32(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h58, zf::S t59);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h65, zf::S t66);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h90, zf::S t91);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h99, zf::S t100);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h108, zf::S t109);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h120, zf::S t121);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h152, zf::S t153);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h159, zf::S t160);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h168, zf::S t169);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h175, zf::S t176);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h188, zf::S t189);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h200, zf::S t201);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h209, zf::S t210);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h238, zf::S t239);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h246, zf::S t247);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h253, zf::S t254);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h262, zf::S t263);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h269, zf::S t270);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h283, zf::S t284);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h295, zf::S t296);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h303, zf::S t304);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h310, zf::S t311);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h325, zf::S t326);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s13 = r4(c, p12, t11);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18) {
  zf::P p19 = zf::Ctx::cat((*e.p0), h17);
  zf::S s20 = r5(c, p19, t18);
  return s20;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27) {
  zf::P p28 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s29 = r6(c, p28, t27);
  return s29;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), h33);
  zf::S s36 = r7(c, p35, t34);
  return s36;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43) {
  zf::P p44 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s45 = r8(c, p44, t43);
  return s45;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50) {
  zf::P p51 = zf::Ctx::cat((*e.p0), h49);
  zf::S s52 = r9(c, p51, t50);
  return s52;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h58, zf::S t59) {
  zf::P p60 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s61 = r10(c, p60, t59);
  return s61;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h65, zf::S t66) {
  zf::P p67 = zf::Ctx::cat((*e.p0), h65);
  zf::S s68 = r11(c, p67, t66);
  return s68;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79) {
  zf::P p80 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s81 = r4(c, p80, t79);
  return s81;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h90, zf::S t91) {
  zf::P p92 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s93 = r6(c, p92, t91);
  return s93;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h99, zf::S t100) {
  zf::P p101 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s102 = r8(c, p101, t100);
  return s102;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h108, zf::S t109) {
  zf::P p110 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s111 = r10(c, p110, t109);
  return s111;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h120, zf::S t121) {
  zf::P p122 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s123 = r17(c, p122, (*e.p0), t121, e.m0);
  return s123;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128) {
  zf::P p129 = zf::Ctx::cat((*e.p1), h127);
  zf::S s130 = r18(c, p129, (*e.p0), t128, e.m0);
  return s130;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137) {
  zf::P p138 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s139 = r19(c, p138, (*e.p0), t137);
  return s139;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144) {
  zf::P p145 = zf::Ctx::cat((*e.p1), h143);
  zf::S s146 = r20(c, p145, (*e.p0), t144);
  return s146;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h152, zf::S t153) {
  zf::P p154 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s155 = r21(c, p154, (*e.p0), t153);
  return s155;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h159, zf::S t160) {
  zf::P p161 = zf::Ctx::cat((*e.p1), h159);
  zf::S s162 = r22(c, p161, (*e.p0), t160);
  return s162;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h168, zf::S t169) {
  zf::P p170 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s171 = r23(c, p170, (*e.p0), (*e.p1), t169);
  return s171;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h175, zf::S t176) {
  zf::P p177 = zf::Ctx::cat((*e.p2), h175);
  zf::S s178 = r24(c, p177, (*e.p0), (*e.p1), t176);
  return s178;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h188, zf::S t189) {
  zf::P p190 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s191 = r17(c, p190, (*e.p0), t189, e.m0);
  return s191;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h200, zf::S t201) {
  zf::P p202 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s203 = r19(c, p202, (*e.p0), t201);
  return s203;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h209, zf::S t210) {
  zf::P p211 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s212 = r21(c, p211, (*e.p0), t210);
  return s212;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h238, zf::S t239) {
  zf::P p240 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s241 = r23(c, p240, (*e.p0), (*e.p1), t239);
  return s241;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h246, zf::S t247) {
  zf::P p248 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s249 = r27(c, p248, (*e.p0), (*e.p1), t247, e.m0);
  return s249;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h253, zf::S t254) {
  zf::P p255 = zf::Ctx::cat((*e.p2), h253);
  zf::S s256 = r28(c, p255, (*e.p0), (*e.p1), t254, e.m0);
  return s256;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h262, zf::S t263) {
  zf::P p264 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s265 = r29(c, p264, (*e.p0), (*e.p1), t263);
  return s265;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h269, zf::S t270) {
  zf::P p271 = zf::Ctx::cat((*e.p2), h269);
  zf::S s272 = r30(c, p271, (*e.p0), (*e.p1), t270);
  return s272;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h283, zf::S t284) {
  zf::P p285 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s286 = r27(c, p285, (*e.p0), (*e.p1), t284, e.m0);
  return s286;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h295, zf::S t296) {
  zf::P p297 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s298 = r29(c, p297, (*e.p0), (*e.p1), t296);
  return s298;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h303, zf::S t304) {
  zf::P p305 = zf::Ctx::cat((*e.p3), c.consts[3]);
  zf::S s306 = r32(c, p305, (*e.p0), (*e.p1), (*e.p2), t304, e.m0);
  return s306;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h310, zf::S t311) {
  zf::P p312 = zf::Ctx::cat((*e.p3), h310);
  zf::S s313 = r33(c, p312, (*e.p0), (*e.p1), (*e.p2), t311, e.m0);
  return s313;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h325, zf::S t326) {
  zf::P p327 = zf::Ctx::cat((*e.p3), c.consts[3]);
  zf::S s328 = r32(c, p327, (*e.p0), (*e.p1), (*e.p2), t326, e.m0);
  return s328;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0}, {&a0}, m)) return m;
  zf::S s8 = c.single(c.consts[3]);
  zf::S s9 = c.restrict_(b0, s8);
  const E1 e14 = E1{&a0};
  zf::S s15 = c.iter_m(2, s9, {}, {&a0}, [&](const zf::P& h10, zf::S t11) -> zf::S { return f1(c, e14, h10, t11); });
  zf::S s16 = c.raff(b0, c.lits[1]);
  const E2 e21 = E2{&a0};
  zf::S s22 = c.iter_m(3, s16, {}, {&a0}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f2(c, e21, h17, t18); });
  zf::S s23 = c.uni(s15, s22);
  return c.keep(s23);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0}, {&a0}, m)) return m;
  zf::S s24 = c.single(c.consts[3]);
  zf::S s25 = c.restrict_(b0, s24);
  const E3 e30 = E3{&a0};
  zf::S s31 = c.iter_m(5, s25, {}, {&a0}, [&](const zf::P& h26, zf::S t27) -> zf::S { return f3(c, e30, h26, t27); });
  zf::S s32 = c.raff(b0, c.lits[1]);
  const E4 e37 = E4{&a0};
  zf::S s38 = c.iter_m(6, s32, {}, {&a0}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f4(c, e37, h33, t34); });
  zf::S s39 = c.uni(s31, s38);
  return c.keep(s39);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(7, {b0}, {&a0}, m)) return m;
  zf::S s40 = c.single(c.consts[3]);
  zf::S s41 = c.restrict_(b0, s40);
  const E5 e46 = E5{&a0};
  zf::S s47 = c.iter_m(8, s41, {}, {&a0}, [&](const zf::P& h42, zf::S t43) -> zf::S { return f5(c, e46, h42, t43); });
  zf::S s48 = c.raff(b0, c.lits[1]);
  const E6 e53 = E6{&a0};
  zf::S s54 = c.iter_m(9, s48, {}, {&a0}, [&](const zf::P& h49, zf::S t50) -> zf::S { return f6(c, e53, h49, t50); });
  zf::S s55 = c.uni(s47, s54);
  return c.keep(s55);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(10, {b0}, {&a0}, m)) return m;
  zf::S s56 = c.single(c.consts[3]);
  zf::S s57 = c.restrict_(b0, s56);
  const E7 e62 = E7{&a0};
  zf::S s63 = c.iter_m(11, s57, {}, {&a0}, [&](const zf::P& h58, zf::S t59) -> zf::S { return f7(c, e62, h58, t59); });
  zf::S s64 = c.raff(b0, c.lits[1]);
  const E8 e69 = E8{&a0};
  zf::S s70 = c.iter_m(12, s64, {}, {&a0}, [&](const zf::P& h65, zf::S t66) -> zf::S { return f8(c, e69, h65, t66); });
  zf::S s71 = c.uni(s63, s70);
  return c.keep(s71);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0}, {&a0}, m)) return m;
  zf::S s72 = r12(c, a0, c.consts[2], c.consts[1]);
  zf::S s73 = c.uni(s72, zf::kEmpty);
  zf::S s74 = c.wrap(s73, c.consts[0]);
  zf::S s75 = c.wrap(s74, a0);
  return c.keep(s75);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0}, {&a0}, m)) return m;
  zf::S s76 = c.single(c.consts[3]);
  zf::S s77 = c.restrict_(b0, s76);
  const E9 e82 = E9{&a0};
  zf::S s83 = c.iter_m(15, s77, {}, {&a0}, [&](const zf::P& h78, zf::S t79) -> zf::S { return f9(c, e82, h78, t79); });
  return c.keep(s83);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0}, {&a0}, m)) return m;
  zf::S s84 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s85 = c.unwrap(b0, c.consts[4]);
  zf::S s86 = c.sub(s84, s85);
  zf::S s87 = r13(c, c.consts[0], a0, s86, b0);
  return c.keep(s87);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0}, {&a0}, m)) return m;
  zf::S s88 = c.single(c.consts[3]);
  zf::S s89 = c.restrict_(b0, s88);
  const E10 e94 = E10{&a0};
  zf::S s95 = c.iter_m(18, s89, {}, {&a0}, [&](const zf::P& h90, zf::S t91) -> zf::S { return f10(c, e94, h90, t91); });
  return c.keep(s95);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0}, {&a0}, m)) return m;
  zf::S s96 = r14(c, c.consts[0], a0, b0);
  return c.keep(s96);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0}, {&a0}, m)) return m;
  zf::S s97 = c.single(c.consts[3]);
  zf::S s98 = c.restrict_(b0, s97);
  const E11 e103 = E11{&a0};
  zf::S s104 = c.iter_m(21, s98, {}, {&a0}, [&](const zf::P& h99, zf::S t100) -> zf::S { return f11(c, e103, h99, t100); });
  return c.keep(s104);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(22, {b0}, {&a0}, m)) return m;
  zf::S s105 = r15(c, c.consts[0], a0, b0);
  return c.keep(s105);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0}, {&a0}, m)) return m;
  zf::S s106 = c.single(c.consts[3]);
  zf::S s107 = c.restrict_(b0, s106);
  const E12 e112 = E12{&a0};
  zf::S s113 = c.iter_m(24, s107, {}, {&a0}, [&](const zf::P& h108, zf::S t109) -> zf::S { return f12(c, e112, h108, t109); });
  return c.keep(s113);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(25, {}, {&a0, &a1, &a2}, m)) return m;
  zf::S s114 = c.unwrap(c.lits[0], a2);
  zf::S s115 = r16(c, c.consts[0], a1, a0, s114);
  zf::S s116 = c.comp(s114, s114);
  zf::S s117 = c.inter(s115, s116);
  return c.keep(s117);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s118 = c.single(c.consts[3]);
  zf::S s119 = c.restrict_(b0, s118);
  const E13 e124 = E13{&a1, &a0, b1};
  zf::S s125 = c.iter_m(27, s119, {b1}, {&a0, &a1}, [&](const zf::P& h120, zf::S t121) -> zf::S { return f13(c, e124, h120, t121); });
  zf::S s126 = c.raff(b0, c.lits[1]);
  const E14 e131 = E14{&a1, &a0, b1};
  zf::S s132 = c.iter_m(28, s126, {b1}, {&a0, &a1}, [&](const zf::P& h127, zf::S t128) -> zf::S { return f14(c, e131, h127, t128); });
  zf::S s133 = c.uni(s125, s132);
  return c.keep(s133);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0}, {&a0, &a1}, m)) return m;
  zf::S s134 = c.single(c.consts[3]);
  zf::S s135 = c.restrict_(b0, s134);
  const E15 e140 = E15{&a1, &a0};
  zf::S s141 = c.iter_m(30, s135, {}, {&a0, &a1}, [&](const zf::P& h136, zf::S t137) -> zf::S { return f15(c, e140, h136, t137); });
  zf::S s142 = c.raff(b0, c.lits[1]);
  const E16 e147 = E16{&a1, &a0};
  zf::S s148 = c.iter_m(31, s142, {}, {&a0, &a1}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f16(c, e147, h143, t144); });
  zf::S s149 = c.uni(s141, s148);
  return c.keep(s149);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {&a0, &a1}, m)) return m;
  zf::S s150 = c.single(c.consts[3]);
  zf::S s151 = c.restrict_(b0, s150);
  const E17 e156 = E17{&a1, &a0};
  zf::S s157 = c.iter_m(33, s151, {}, {&a0, &a1}, [&](const zf::P& h152, zf::S t153) -> zf::S { return f17(c, e156, h152, t153); });
  zf::S s158 = c.raff(b0, c.lits[1]);
  const E18 e163 = E18{&a1, &a0};
  zf::S s164 = c.iter_m(34, s158, {}, {&a0, &a1}, [&](const zf::P& h159, zf::S t160) -> zf::S { return f18(c, e163, h159, t160); });
  zf::S s165 = c.uni(s157, s164);
  return c.keep(s165);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s166 = c.single(c.consts[3]);
  zf::S s167 = c.restrict_(b0, s166);
  const E19 e172 = E19{&a1, &a2, &a0};
  zf::S s173 = c.iter_m(36, s167, {}, {&a0, &a1, &a2}, [&](const zf::P& h168, zf::S t169) -> zf::S { return f19(c, e172, h168, t169); });
  zf::S s174 = c.raff(b0, c.lits[1]);
  const E20 e179 = E20{&a1, &a2, &a0};
  zf::S s180 = c.iter_m(37, s174, {}, {&a0, &a1, &a2}, [&](const zf::P& h175, zf::S t176) -> zf::S { return f20(c, e179, h175, t176); });
  zf::S s181 = c.uni(s173, s180);
  return c.keep(s181);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(38, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s182 = r12(c, a0, c.consts[4], c.consts[1]);
  zf::S s183 = c.uni(s182, b1);
  zf::S s184 = c.wrap(s183, a1);
  zf::S s185 = c.wrap(s184, a0);
  return c.keep(s185);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(39, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s186 = c.single(c.consts[3]);
  zf::S s187 = c.restrict_(b0, s186);
  const E21 e192 = E21{&a1, &a0, b1};
  zf::S s193 = c.iter_m(40, s187, {b1}, {&a0, &a1}, [&](const zf::P& h188, zf::S t189) -> zf::S { return f21(c, e192, h188, t189); });
  return c.keep(s193);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {b0}, {&a0, &a1}, m)) return m;
  zf::S s194 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s195 = c.unwrap(b0, c.consts[5]);
  zf::S s196 = c.sub(s194, s195);
  zf::S s197 = r25(c, c.consts[0], a1, a0, s196, b0);
  return c.keep(s197);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0}, {&a0, &a1}, m)) return m;
  zf::S s198 = c.single(c.consts[3]);
  zf::S s199 = c.restrict_(b0, s198);
  const E22 e204 = E22{&a1, &a0};
  zf::S s205 = c.iter_m(43, s199, {}, {&a0, &a1}, [&](const zf::P& h200, zf::S t201) -> zf::S { return f22(c, e204, h200, t201); });
  return c.keep(s205);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(44, {b0}, {&a0, &a1}, m)) return m;
  zf::S s206 = r26(c, c.consts[0], a1, a0, b0);
  return c.keep(s206);
}
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0}, {&a0, &a1}, m)) return m;
  zf::S s207 = c.single(c.consts[3]);
  zf::S s208 = c.restrict_(b0, s207);
  const E23 e213 = E23{&a1, &a0};
  zf::S s214 = c.iter_m(46, s208, {}, {&a0, &a1}, [&](const zf::P& h209, zf::S t210) -> zf::S { return f23(c, e213, h209, t210); });
  return c.keep(s214);
}
static zf::S r23(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(47, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s215 = c.single(a0);
  zf::S s216 = c.wrap(s215, a1);
  zf::S s217 = c.single(a2);
  zf::S s218 = c.wrap(s217, a0);
  zf::S s219 = c.uni(s216, s218);
  zf::S s220 = c.unwrap(c.lits[2], a1);
  zf::S s221 = c.unwrap(s220, a0);
  zf::S s222 = c.unwrap(c.lits[2], a2);
  zf::S s223 = c.unwrap(s222, a0);
  zf::S s224 = c.comp(s221, s223);
  zf::S s225 = c.uni(s219, s224);
  zf::S s226 = c.unwrap(c.lits[3], a2);
  zf::S s227 = c.unwrap(s226, a0);
  zf::S s228 = c.comp(s221, s227);
  zf::S s229 = c.uni(s225, s228);
  zf::S s230 = c.unwrap(c.lits[3], a1);
  zf::S s231 = c.unwrap(s230, a0);
  zf::S s232 = c.comp(s231, s223);
  zf::S s233 = c.uni(s229, s232);
  zf::S s234 = c.comp(s231, s227);
  zf::S s235 = c.uni(s233, s234);
  return c.keep(s235);
}
static zf::S r24(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(48, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s236 = c.single(c.consts[3]);
  zf::S s237 = c.restrict_(b0, s236);
  const E24 e242 = E24{&a1, &a2, &a0};
  zf::S s243 = c.iter_m(49, s237, {}, {&a0, &a1, &a2}, [&](const zf::P& h238, zf::S t239) -> zf::S { return f24(c, e242, h238, t239); });
  return c.keep(s243);
}
static zf::S r25(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(50, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s244 = c.single(c.consts[3]);
  zf::S s245 = c.restrict_(b0, s244);
  const E25 e250 = E25{&a1, &a2, &a0, b1};
  zf::S s251 = c.iter_m(51, s245, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h246, zf::S t247) -> zf::S { return f25(c, e250, h246, t247); });
  zf::S s252 = c.raff(b0, c.lits[1]);
  const E26 e257 = E26{&a1, &a2, &a0, b1};
  zf::S s258 = c.iter_m(52, s252, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h253, zf::S t254) -> zf::S { return f26(c, e257, h253, t254); });
  zf::S s259 = c.uni(s251, s258);
  return c.keep(s259);
}
static zf::S r26(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(53, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s260 = c.single(c.consts[3]);
  zf::S s261 = c.restrict_(b0, s260);
  const E27 e266 = E27{&a1, &a2, &a0};
  zf::S s267 = c.iter_m(54, s261, {}, {&a0, &a1, &a2}, [&](const zf::P& h262, zf::S t263) -> zf::S { return f27(c, e266, h262, t263); });
  zf::S s268 = c.raff(b0, c.lits[1]);
  const E28 e273 = E28{&a1, &a2, &a0};
  zf::S s274 = c.iter_m(55, s268, {}, {&a0, &a1, &a2}, [&](const zf::P& h269, zf::S t270) -> zf::S { return f28(c, e273, h269, t270); });
  zf::S s275 = c.uni(s267, s274);
  return c.keep(s275);
}
static zf::S r27(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(56, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s276 = r12(c, a0, c.consts[5], c.consts[1]);
  zf::S s277 = c.uni(s276, b1);
  zf::P p278 = zf::Ctx::cat(a1, a2);
  zf::S s279 = c.wrap(s277, p278);
  zf::S s280 = c.wrap(s279, a0);
  return c.keep(s280);
}
static zf::S r28(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(57, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s281 = c.single(c.consts[3]);
  zf::S s282 = c.restrict_(b0, s281);
  const E29 e287 = E29{&a1, &a2, &a0, b1};
  zf::S s288 = c.iter_m(58, s282, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h283, zf::S t284) -> zf::S { return f29(c, e287, h283, t284); });
  return c.keep(s288);
}
static zf::S r29(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(59, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s289 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s290 = c.unwrap(b0, c.consts[1]);
  zf::S s291 = c.sub(s289, s290);
  zf::S s292 = r31(c, c.consts[0], a1, a2, a0, s291, b0);
  return c.keep(s292);
}
static zf::S r30(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(60, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s293 = c.single(c.consts[3]);
  zf::S s294 = c.restrict_(b0, s293);
  const E30 e299 = E30{&a1, &a2, &a0};
  zf::S s300 = c.iter_m(61, s294, {}, {&a0, &a1, &a2}, [&](const zf::P& h295, zf::S t296) -> zf::S { return f30(c, e299, h295, t296); });
  return c.keep(s300);
}
static zf::S r31(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(62, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s301 = c.single(c.consts[3]);
  zf::S s302 = c.restrict_(b0, s301);
  const E31 e307 = E31{&a1, &a2, &a3, &a0, b1};
  zf::S s308 = c.iter_m(63, s302, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h303, zf::S t304) -> zf::S { return f31(c, e307, h303, t304); });
  zf::S s309 = c.raff(b0, c.lits[1]);
  const E32 e314 = E32{&a1, &a2, &a3, &a0, b1};
  zf::S s315 = c.iter_m(64, s309, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h310, zf::S t311) -> zf::S { return f32(c, e314, h310, t311); });
  zf::S s316 = c.uni(s308, s315);
  return c.keep(s316);
}
static zf::S r32(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(65, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s317 = r12(c, a0, c.consts[1], c.consts[1]);
  zf::S s318 = c.uni(s317, b1);
  zf::P p319 = zf::Ctx::cat(a1, a2);
  zf::P p320 = zf::Ctx::cat(p319, a3);
  zf::S s321 = c.wrap(s318, p320);
  zf::S s322 = c.wrap(s321, a0);
  return c.keep(s322);
}
static zf::S r33(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(66, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s323 = c.single(c.consts[3]);
  zf::S s324 = c.restrict_(b0, s323);
  const E33 e329 = E33{&a1, &a2, &a3, &a0, b1};
  zf::S s330 = c.iter_m(67, s324, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h325, zf::S t326) -> zf::S { return f33(c, e329, h325, t326); });
  return c.keep(s330);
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
  {"4f745a6ceb815698dd70", &p0::run, 6, 4, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
