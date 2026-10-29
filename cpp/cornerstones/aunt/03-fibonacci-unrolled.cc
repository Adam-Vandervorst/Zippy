// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target fibonacci-unrolled (bits dialect), transpiled from 03-fibonacci-unrolled.zippy; program key 07116c97d6148cc4d630
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "000011"
//   c.consts[2] = "0"
//   c.consts[3] = "1"
//   c.consts[4] = "1011"
//   c.consts[5] = "100011"
//   c.consts[6] = "10011"
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; zf::S m0; };
struct E4 { const zf::P* p0; zf::S m0; };
struct E5 { const zf::P* p0; zf::S m0; };
struct E6 { const zf::P* p0; zf::S m0; };
struct E7 { const zf::P* p0; zf::S m0; };
struct E8 { const zf::P* p0; zf::S m0; };
struct E9 { const zf::P* p0; zf::S m0; };
struct E10 { const zf::P* p0; zf::S m0; };
struct E11 { const zf::P* p0; zf::S m0; };
struct E12 { const zf::P* p0; zf::S m0; };
struct E13 { const zf::P* p0; zf::S m0; };
struct E14 { const zf::P* p0; zf::S m0; };
struct E15 { };
struct E16 { };
struct E17 { const zf::P* p0; zf::S m0; };
struct E18 { const zf::P* p0; zf::S m0; };
struct E19 { const zf::P* p0; zf::S m0; };
struct E20 { const zf::P* p0; zf::S m0; };
struct E21 { };
struct E22 { };
struct E23 { };
struct E24 { };
struct E25 { const zf::P* p0; zf::S m0; };
struct E26 { const zf::P* p0; zf::S m0; };
struct E27 { };
struct E28 { };
struct E29 { };
struct E30 { };
struct E31 { const zf::P* p0; zf::S m0; };
struct E32 { };
struct E33 { };
struct E34 { };
struct E35 { };
struct E36 { };
struct E37 { };
struct E38 { };
struct E39 { };
struct E40 { };
struct E41 { };
struct E42 { };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Ctx& c, zf::S b0);
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r11(zf::Ctx& c, zf::S b0);
static zf::S r12(zf::Ctx& c, zf::S b0);
static zf::S r13(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r14(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r15(zf::Ctx& c, zf::S b0);
static zf::S r16(zf::Ctx& c, zf::S b0);
static zf::S r17(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r18(zf::Ctx& c, zf::S b0);
static zf::S r19(zf::Ctx& c, zf::S b0);
static zf::S r20(zf::Ctx& c, zf::S b0);
static zf::S r21(zf::Ctx& c, zf::S b0);
static zf::S r22(zf::Ctx& c, zf::S b0);
static zf::S r23(zf::Ctx& c, zf::S b0);
static zf::S r24(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h22, zf::S t23);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h39, zf::S t40);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h47, zf::S t48);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h56, zf::S t57);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h64, zf::S t65);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h73, zf::S t74);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h81, zf::S t82);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h102, zf::S t103);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h110, zf::S t111);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h119, zf::S t120);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h151, zf::S t152);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h159, zf::S t160);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h168, zf::S t169);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h176, zf::S t177);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h185, zf::S t186);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h192, zf::S t193);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h200, zf::S t201);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h207, zf::S t208);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h214, zf::S t215);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h222, zf::S t223);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h230, zf::S t231);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h237, zf::S t238);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h245, zf::S t246);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h252, zf::S t253);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h259, zf::S t260);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h267, zf::S t268);
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h274, zf::S t275);
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h282, zf::S t283);
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h289, zf::S t290);
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h296, zf::S t297);
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h303, zf::S t304);
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h311, zf::S t312);
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h318, zf::S t319);
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h325, zf::S t326);
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h332, zf::S t333);
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h338, zf::S t339);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6) {
  zf::P p7 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s8 = r1(c, p7, t6, e.m0);
  return s8;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14) {
  zf::P p15 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s16 = r2(c, p15, t14, e.m0);
  return s16;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h22, zf::S t23) {
  zf::P p24 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s25 = r3(c, p24, t23, e.m0);
  return s25;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h30, zf::S t31) {
  zf::P p32 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s33 = r4(c, p32, t31, e.m0);
  return s33;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h39, zf::S t40) {
  zf::P p41 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s42 = r3(c, p41, t40, e.m0);
  return s42;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h47, zf::S t48) {
  zf::P p49 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s50 = r5(c, p49, t48, e.m0);
  return s50;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h56, zf::S t57) {
  zf::P p58 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s59 = r6(c, p58, t57, e.m0);
  return s59;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h64, zf::S t65) {
  zf::P p66 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s67 = r7(c, p66, t65, e.m0);
  return s67;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h73, zf::S t74) {
  zf::P p75 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s76 = r6(c, p75, t74, e.m0);
  return s76;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h81, zf::S t82) {
  zf::P p83 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s84 = r5(c, p83, t82, e.m0);
  return s84;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h102, zf::S t103) {
  zf::P p104 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s105 = r9(c, p104, t103, e.m0);
  return s105;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h110, zf::S t111) {
  zf::P p112 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s113 = r10(c, p112, t111, e.m0);
  return s113;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h119, zf::S t120) {
  zf::P p121 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s122 = r9(c, p121, t120, e.m0);
  return s122;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128) {
  zf::P p129 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s130 = r5(c, p129, t128, e.m0);
  return s130;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137) {
  zf::S s138 = r11(c, t137);
  return s138;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144) {
  zf::S s145 = r12(c, t144);
  return s145;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h151, zf::S t152) {
  zf::P p153 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s154 = r13(c, p153, t152, e.m0);
  return s154;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h159, zf::S t160) {
  zf::P p161 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s162 = r14(c, p161, t160, e.m0);
  return s162;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h168, zf::S t169) {
  zf::P p170 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s171 = r13(c, p170, t169, e.m0);
  return s171;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h176, zf::S t177) {
  zf::P p178 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s179 = r5(c, p178, t177, e.m0);
  return s179;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h185, zf::S t186) {
  zf::S s187 = r15(c, t186);
  return s187;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h192, zf::S t193) {
  zf::S s194 = r16(c, t193);
  return s194;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h200, zf::S t201) {
  zf::S s202 = r15(c, t201);
  return s202;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h207, zf::S t208) {
  return t208;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h214, zf::S t215) {
  zf::P p216 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s217 = r17(c, p216, t215, e.m0);
  return s217;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h222, zf::S t223) {
  zf::P p224 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s225 = r5(c, p224, t223, e.m0);
  return s225;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h230, zf::S t231) {
  zf::S s232 = r18(c, t231);
  return s232;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h237, zf::S t238) {
  zf::S s239 = r19(c, t238);
  return s239;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h245, zf::S t246) {
  zf::S s247 = r18(c, t246);
  return s247;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h252, zf::S t253) {
  return t253;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h259, zf::S t260) {
  zf::P p261 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s262 = r5(c, p261, t260, e.m0);
  return s262;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h267, zf::S t268) {
  zf::S s269 = r20(c, t268);
  return s269;
}
static zf::S f33(zf::Ctx& c, const E33& e, const zf::P& h274, zf::S t275) {
  zf::S s276 = r21(c, t275);
  return s276;
}
static zf::S f34(zf::Ctx& c, const E34& e, const zf::P& h282, zf::S t283) {
  zf::S s284 = r20(c, t283);
  return s284;
}
static zf::S f35(zf::Ctx& c, const E35& e, const zf::P& h289, zf::S t290) {
  return t290;
}
static zf::S f36(zf::Ctx& c, const E36& e, const zf::P& h296, zf::S t297) {
  zf::S s298 = r22(c, t297);
  return s298;
}
static zf::S f37(zf::Ctx& c, const E37& e, const zf::P& h303, zf::S t304) {
  zf::S s305 = r23(c, t304);
  return s305;
}
static zf::S f38(zf::Ctx& c, const E38& e, const zf::P& h311, zf::S t312) {
  zf::S s313 = r22(c, t312);
  return s313;
}
static zf::S f39(zf::Ctx& c, const E39& e, const zf::P& h318, zf::S t319) {
  return t319;
}
static zf::S f40(zf::Ctx& c, const E40& e, const zf::P& h325, zf::S t326) {
  zf::S s327 = r24(c, t326);
  return s327;
}
static zf::S f41(zf::Ctx& c, const E41& e, const zf::P& h332, zf::S t333) {
  return t333;
}
static zf::S f42(zf::Ctx& c, const E42& e, const zf::P& h338, zf::S t339) {
  return t339;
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
  zf::S s37 = c.single(c.consts[2]);
  zf::S s38 = c.restrict_(b0, s37);
  const E5 e43 = E5{&a0, b1};
  zf::S s44 = c.iter_m(8, s38, {b1}, {&a0}, [&](const zf::P& h39, zf::S t40) -> zf::S { return f5(c, e43, h39, t40); });
  zf::S s45 = c.single(c.consts[3]);
  zf::S s46 = c.restrict_(b0, s45);
  const E6 e51 = E6{&a0, b1};
  zf::S s52 = c.iter_m(9, s46, {b1}, {&a0}, [&](const zf::P& h47, zf::S t48) -> zf::S { return f6(c, e51, h47, t48); });
  zf::S s53 = c.uni(s44, s52);
  return c.keep(s53);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(10, {b0, b1}, {&a0}, m)) return m;
  zf::S s54 = c.single(c.consts[2]);
  zf::S s55 = c.restrict_(b0, s54);
  const E7 e60 = E7{&a0, b1};
  zf::S s61 = c.iter_m(11, s55, {b1}, {&a0}, [&](const zf::P& h56, zf::S t57) -> zf::S { return f7(c, e60, h56, t57); });
  zf::S s62 = c.single(c.consts[3]);
  zf::S s63 = c.restrict_(b0, s62);
  const E8 e68 = E8{&a0, b1};
  zf::S s69 = c.iter_m(12, s63, {b1}, {&a0}, [&](const zf::P& h64, zf::S t65) -> zf::S { return f8(c, e68, h64, t65); });
  zf::S s70 = c.uni(s61, s69);
  return c.keep(s70);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0, b1}, {&a0}, m)) return m;
  zf::S s71 = c.single(c.consts[2]);
  zf::S s72 = c.restrict_(b0, s71);
  const E9 e77 = E9{&a0, b1};
  zf::S s78 = c.iter_m(14, s72, {b1}, {&a0}, [&](const zf::P& h73, zf::S t74) -> zf::S { return f9(c, e77, h73, t74); });
  zf::S s79 = c.single(c.consts[3]);
  zf::S s80 = c.restrict_(b0, s79);
  const E10 e85 = E10{&a0, b1};
  zf::S s86 = c.iter_m(15, s80, {b1}, {&a0}, [&](const zf::P& h81, zf::S t82) -> zf::S { return f10(c, e85, h81, t82); });
  zf::S s87 = c.uni(s78, s86);
  return c.keep(s87);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0, b1}, {&a0}, m)) return m;
  zf::S s88 = c.unwrap(b1, c.consts[4]);
  zf::S s89 = c.unwrap(b1, c.consts[5]);
  zf::P p90 = zf::Ctx::cat(c.consts[5], a0);
  zf::S s91 = c.unwrap(b1, p90);
  zf::S s92 = c.restrict_(s89, s91);
  zf::S s93 = r8(c, s92);
  zf::S s94 = c.restrict_(s88, s93);
  zf::S s95 = r8(c, s94);
  zf::S s96 = c.sub(s95, s91);
  zf::S s97 = c.unwrap(b1, c.consts[6]);
  zf::S s98 = c.inter(s96, s97);
  zf::S s99 = c.wrap(s98, a0);
  return c.keep(s99);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0, b1}, {&a0}, m)) return m;
  zf::S s100 = c.single(c.consts[2]);
  zf::S s101 = c.restrict_(b0, s100);
  const E11 e106 = E11{&a0, b1};
  zf::S s107 = c.iter_m(18, s101, {b1}, {&a0}, [&](const zf::P& h102, zf::S t103) -> zf::S { return f11(c, e106, h102, t103); });
  zf::S s108 = c.single(c.consts[3]);
  zf::S s109 = c.restrict_(b0, s108);
  const E12 e114 = E12{&a0, b1};
  zf::S s115 = c.iter_m(19, s109, {b1}, {&a0}, [&](const zf::P& h110, zf::S t111) -> zf::S { return f12(c, e114, h110, t111); });
  zf::S s116 = c.uni(s107, s115);
  return c.keep(s116);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0, b1}, {&a0}, m)) return m;
  zf::S s117 = c.single(c.consts[2]);
  zf::S s118 = c.restrict_(b0, s117);
  const E13 e123 = E13{&a0, b1};
  zf::S s124 = c.iter_m(21, s118, {b1}, {&a0}, [&](const zf::P& h119, zf::S t120) -> zf::S { return f13(c, e123, h119, t120); });
  zf::S s125 = c.single(c.consts[3]);
  zf::S s126 = c.restrict_(b0, s125);
  const E14 e131 = E14{&a0, b1};
  zf::S s132 = c.iter_m(22, s126, {b1}, {&a0}, [&](const zf::P& h127, zf::S t128) -> zf::S { return f14(c, e131, h127, t128); });
  zf::S s133 = c.uni(s124, s132);
  return c.keep(s133);
}
static zf::S r8(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0}, {}, m)) return m;
  zf::S s134 = c.single(c.consts[2]);
  zf::S s135 = c.restrict_(b0, s134);
  const E15 e139 = E15{};
  zf::S s140 = c.iter_m(24, s135, {}, {}, [&](const zf::P& h136, zf::S t137) -> zf::S { return f15(c, e139, h136, t137); });
  zf::S s141 = c.single(c.consts[3]);
  zf::S s142 = c.restrict_(b0, s141);
  const E16 e146 = E16{};
  zf::S s147 = c.iter_m(25, s142, {}, {}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f16(c, e146, h143, t144); });
  zf::S s148 = c.uni(s140, s147);
  return c.keep(s148);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0, b1}, {&a0}, m)) return m;
  zf::S s149 = c.single(c.consts[2]);
  zf::S s150 = c.restrict_(b0, s149);
  const E17 e155 = E17{&a0, b1};
  zf::S s156 = c.iter_m(27, s150, {b1}, {&a0}, [&](const zf::P& h151, zf::S t152) -> zf::S { return f17(c, e155, h151, t152); });
  zf::S s157 = c.single(c.consts[3]);
  zf::S s158 = c.restrict_(b0, s157);
  const E18 e163 = E18{&a0, b1};
  zf::S s164 = c.iter_m(28, s158, {b1}, {&a0}, [&](const zf::P& h159, zf::S t160) -> zf::S { return f18(c, e163, h159, t160); });
  zf::S s165 = c.uni(s156, s164);
  return c.keep(s165);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0, b1}, {&a0}, m)) return m;
  zf::S s166 = c.single(c.consts[2]);
  zf::S s167 = c.restrict_(b0, s166);
  const E19 e172 = E19{&a0, b1};
  zf::S s173 = c.iter_m(30, s167, {b1}, {&a0}, [&](const zf::P& h168, zf::S t169) -> zf::S { return f19(c, e172, h168, t169); });
  zf::S s174 = c.single(c.consts[3]);
  zf::S s175 = c.restrict_(b0, s174);
  const E20 e180 = E20{&a0, b1};
  zf::S s181 = c.iter_m(31, s175, {b1}, {&a0}, [&](const zf::P& h176, zf::S t177) -> zf::S { return f20(c, e180, h176, t177); });
  zf::S s182 = c.uni(s173, s181);
  return c.keep(s182);
}
static zf::S r11(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {}, m)) return m;
  zf::S s183 = c.single(c.consts[2]);
  zf::S s184 = c.restrict_(b0, s183);
  const E21 e188 = E21{};
  zf::S s189 = c.iter_m(33, s184, {}, {}, [&](const zf::P& h185, zf::S t186) -> zf::S { return f21(c, e188, h185, t186); });
  zf::S s190 = c.single(c.consts[3]);
  zf::S s191 = c.restrict_(b0, s190);
  const E22 e195 = E22{};
  zf::S s196 = c.iter_m(34, s191, {}, {}, [&](const zf::P& h192, zf::S t193) -> zf::S { return f22(c, e195, h192, t193); });
  zf::S s197 = c.uni(s189, s196);
  return c.keep(s197);
}
static zf::S r12(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0}, {}, m)) return m;
  zf::S s198 = c.single(c.consts[2]);
  zf::S s199 = c.restrict_(b0, s198);
  const E23 e203 = E23{};
  zf::S s204 = c.iter_m(36, s199, {}, {}, [&](const zf::P& h200, zf::S t201) -> zf::S { return f23(c, e203, h200, t201); });
  zf::S s205 = c.single(c.consts[3]);
  zf::S s206 = c.restrict_(b0, s205);
  const E24 e209 = E24{};
  zf::S s210 = c.iter_m(37, s206, {}, {}, [&](const zf::P& h207, zf::S t208) -> zf::S { return f24(c, e209, h207, t208); });
  zf::S s211 = c.uni(s204, s210);
  return c.keep(s211);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(38, {b0, b1}, {&a0}, m)) return m;
  zf::S s212 = c.single(c.consts[3]);
  zf::S s213 = c.restrict_(b0, s212);
  const E25 e218 = E25{&a0, b1};
  zf::S s219 = c.iter_m(39, s213, {b1}, {&a0}, [&](const zf::P& h214, zf::S t215) -> zf::S { return f25(c, e218, h214, t215); });
  return c.keep(s219);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(40, {b0, b1}, {&a0}, m)) return m;
  zf::S s220 = c.single(c.consts[3]);
  zf::S s221 = c.restrict_(b0, s220);
  const E26 e226 = E26{&a0, b1};
  zf::S s227 = c.iter_m(41, s221, {b1}, {&a0}, [&](const zf::P& h222, zf::S t223) -> zf::S { return f26(c, e226, h222, t223); });
  return c.keep(s227);
}
static zf::S r15(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0}, {}, m)) return m;
  zf::S s228 = c.single(c.consts[2]);
  zf::S s229 = c.restrict_(b0, s228);
  const E27 e233 = E27{};
  zf::S s234 = c.iter_m(43, s229, {}, {}, [&](const zf::P& h230, zf::S t231) -> zf::S { return f27(c, e233, h230, t231); });
  zf::S s235 = c.single(c.consts[3]);
  zf::S s236 = c.restrict_(b0, s235);
  const E28 e240 = E28{};
  zf::S s241 = c.iter_m(44, s236, {}, {}, [&](const zf::P& h237, zf::S t238) -> zf::S { return f28(c, e240, h237, t238); });
  zf::S s242 = c.uni(s234, s241);
  return c.keep(s242);
}
static zf::S r16(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0}, {}, m)) return m;
  zf::S s243 = c.single(c.consts[2]);
  zf::S s244 = c.restrict_(b0, s243);
  const E29 e248 = E29{};
  zf::S s249 = c.iter_m(46, s244, {}, {}, [&](const zf::P& h245, zf::S t246) -> zf::S { return f29(c, e248, h245, t246); });
  zf::S s250 = c.single(c.consts[3]);
  zf::S s251 = c.restrict_(b0, s250);
  const E30 e254 = E30{};
  zf::S s255 = c.iter_m(47, s251, {}, {}, [&](const zf::P& h252, zf::S t253) -> zf::S { return f30(c, e254, h252, t253); });
  zf::S s256 = c.uni(s249, s255);
  return c.keep(s256);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(48, {b0, b1}, {&a0}, m)) return m;
  zf::S s257 = c.single(c.consts[3]);
  zf::S s258 = c.restrict_(b0, s257);
  const E31 e263 = E31{&a0, b1};
  zf::S s264 = c.iter_m(49, s258, {b1}, {&a0}, [&](const zf::P& h259, zf::S t260) -> zf::S { return f31(c, e263, h259, t260); });
  return c.keep(s264);
}
static zf::S r18(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(50, {b0}, {}, m)) return m;
  zf::S s265 = c.single(c.consts[2]);
  zf::S s266 = c.restrict_(b0, s265);
  const E32 e270 = E32{};
  zf::S s271 = c.iter_m(51, s266, {}, {}, [&](const zf::P& h267, zf::S t268) -> zf::S { return f32(c, e270, h267, t268); });
  zf::S s272 = c.single(c.consts[3]);
  zf::S s273 = c.restrict_(b0, s272);
  const E33 e277 = E33{};
  zf::S s278 = c.iter_m(52, s273, {}, {}, [&](const zf::P& h274, zf::S t275) -> zf::S { return f33(c, e277, h274, t275); });
  zf::S s279 = c.uni(s271, s278);
  return c.keep(s279);
}
static zf::S r19(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(53, {b0}, {}, m)) return m;
  zf::S s280 = c.single(c.consts[2]);
  zf::S s281 = c.restrict_(b0, s280);
  const E34 e285 = E34{};
  zf::S s286 = c.iter_m(54, s281, {}, {}, [&](const zf::P& h282, zf::S t283) -> zf::S { return f34(c, e285, h282, t283); });
  zf::S s287 = c.single(c.consts[3]);
  zf::S s288 = c.restrict_(b0, s287);
  const E35 e291 = E35{};
  zf::S s292 = c.iter_m(55, s288, {}, {}, [&](const zf::P& h289, zf::S t290) -> zf::S { return f35(c, e291, h289, t290); });
  zf::S s293 = c.uni(s286, s292);
  return c.keep(s293);
}
static zf::S r20(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(56, {b0}, {}, m)) return m;
  zf::S s294 = c.single(c.consts[2]);
  zf::S s295 = c.restrict_(b0, s294);
  const E36 e299 = E36{};
  zf::S s300 = c.iter_m(57, s295, {}, {}, [&](const zf::P& h296, zf::S t297) -> zf::S { return f36(c, e299, h296, t297); });
  zf::S s301 = c.single(c.consts[3]);
  zf::S s302 = c.restrict_(b0, s301);
  const E37 e306 = E37{};
  zf::S s307 = c.iter_m(58, s302, {}, {}, [&](const zf::P& h303, zf::S t304) -> zf::S { return f37(c, e306, h303, t304); });
  zf::S s308 = c.uni(s300, s307);
  return c.keep(s308);
}
static zf::S r21(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(59, {b0}, {}, m)) return m;
  zf::S s309 = c.single(c.consts[2]);
  zf::S s310 = c.restrict_(b0, s309);
  const E38 e314 = E38{};
  zf::S s315 = c.iter_m(60, s310, {}, {}, [&](const zf::P& h311, zf::S t312) -> zf::S { return f38(c, e314, h311, t312); });
  zf::S s316 = c.single(c.consts[3]);
  zf::S s317 = c.restrict_(b0, s316);
  const E39 e320 = E39{};
  zf::S s321 = c.iter_m(61, s317, {}, {}, [&](const zf::P& h318, zf::S t319) -> zf::S { return f39(c, e320, h318, t319); });
  zf::S s322 = c.uni(s315, s321);
  return c.keep(s322);
}
static zf::S r22(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(62, {b0}, {}, m)) return m;
  zf::S s323 = c.single(c.consts[3]);
  zf::S s324 = c.restrict_(b0, s323);
  const E40 e328 = E40{};
  zf::S s329 = c.iter_m(63, s324, {}, {}, [&](const zf::P& h325, zf::S t326) -> zf::S { return f40(c, e328, h325, t326); });
  return c.keep(s329);
}
static zf::S r23(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(64, {b0}, {}, m)) return m;
  zf::S s330 = c.single(c.consts[3]);
  zf::S s331 = c.restrict_(b0, s330);
  const E41 e334 = E41{};
  zf::S s335 = c.iter_m(65, s331, {}, {}, [&](const zf::P& h332, zf::S t333) -> zf::S { return f41(c, e334, h332, t333); });
  return c.keep(s335);
}
static zf::S r24(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(66, {b0}, {}, m)) return m;
  zf::S s336 = c.single(c.consts[3]);
  zf::S s337 = c.restrict_(b0, s336);
  const E42 e340 = E42{};
  zf::S s341 = c.iter_m(67, s337, {}, {}, [&](const zf::P& h338, zf::S t339) -> zf::S { return f42(c, e340, h338, t339); });
  return c.keep(s341);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.consts[0], c.mens[1], c.mens[0]);
  zf::S s2 = c.wrap(s1, c.consts[1]);
  return s2;
}
}

static const zf::Program programs[] = {
  {"07116c97d6148cc4d630", &p0::run, 7, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
