// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(cstring) (bits dialect), transpiled from 11-bytes-to-bits-of-cstring.zippy; program key b57abf4d606ba1278020
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "00000000"
//   c.lits[0]   = a literal, 1 paths
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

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
struct E10 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E11 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E12 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E13 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; zf::S m0; };
struct E14 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; zf::S m0; };
struct E15 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; zf::S m0; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; zf::S m0; };
struct E17 { };
struct E18 { };
struct E19 { };
struct E20 { };
struct E21 { };
struct E22 { };
struct E23 { };
struct E24 { };
struct E25 { };
struct E26 { };
struct E27 { };
struct E28 { };
struct E29 { };
struct E30 { };
struct E31 { };
struct E32 { };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, zf::S b0);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h25, zf::S t26);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h23, zf::S t24);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h21, zf::S t22);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h19, zf::S t20);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h17, zf::S t18);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h15, zf::S t16);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h60, zf::S t61);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h58, zf::S t59);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h56, zf::S t57);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h54, zf::S t55);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h52, zf::S t53);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h50, zf::S t51);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h48, zf::S t49);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h46, zf::S t47);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h112, zf::S t113);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h110, zf::S t111);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h108, zf::S t109);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h106, zf::S t107);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h104, zf::S t105);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h102, zf::S t103);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h100, zf::S t101);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h98, zf::S t99);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h145, zf::S t146);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h143, zf::S t144);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h141, zf::S t142);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h139, zf::S t140);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h137, zf::S t138);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h135, zf::S t136);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h133, zf::S t134);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h131, zf::S t132);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h25, zf::S t26) {
  zf::P p27 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s28 = r3(c, p27, t26, e.m0);
  return s28;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h23, zf::S t24) {
  const E8 e29 = E8{&(*e.p0), e.m0};
  zf::S s30 = c.iter_m(10, t24, {e.m0}, {&(*e.p0)}, [&](const zf::P& h25, zf::S t26) -> zf::S { return f8(c, e29, h25, t26); });
  return s30;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h21, zf::S t22) {
  const E7 e31 = E7{&(*e.p0), e.m0};
  zf::S s32 = c.iter_m(9, t22, {e.m0}, {&(*e.p0)}, [&](const zf::P& h23, zf::S t24) -> zf::S { return f7(c, e31, h23, t24); });
  return s32;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h19, zf::S t20) {
  const E6 e33 = E6{&(*e.p0), e.m0};
  zf::S s34 = c.iter_m(8, t20, {e.m0}, {&(*e.p0)}, [&](const zf::P& h21, zf::S t22) -> zf::S { return f6(c, e33, h21, t22); });
  return s34;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h17, zf::S t18) {
  const E5 e35 = E5{&(*e.p0), e.m0};
  zf::S s36 = c.iter_m(7, t18, {e.m0}, {&(*e.p0)}, [&](const zf::P& h19, zf::S t20) -> zf::S { return f5(c, e35, h19, t20); });
  return s36;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h15, zf::S t16) {
  const E4 e37 = E4{&(*e.p0), e.m0};
  zf::S s38 = c.iter_m(6, t16, {e.m0}, {&(*e.p0)}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f4(c, e37, h17, t18); });
  return s38;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h13, zf::S t14) {
  const E3 e39 = E3{&(*e.p0), e.m0};
  zf::S s40 = c.iter_m(5, t14, {e.m0}, {&(*e.p0)}, [&](const zf::P& h15, zf::S t16) -> zf::S { return f3(c, e39, h15, t16); });
  return s40;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12) {
  const E2 e41 = E2{&(*e.p0), e.m0};
  zf::S s42 = c.iter_m(4, t12, {e.m0}, {&(*e.p0)}, [&](const zf::P& h13, zf::S t14) -> zf::S { return f2(c, e41, h13, t14); });
  return s42;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h60, zf::S t61) {
  zf::P p62 = zf::Ctx::cat((*e.p1), (*e.p2));
  zf::P p63 = zf::Ctx::cat(p62, (*e.p3));
  zf::P p64 = zf::Ctx::cat(p63, (*e.p4));
  zf::P p65 = zf::Ctx::cat(p64, (*e.p5));
  zf::P p66 = zf::Ctx::cat(p65, (*e.p6));
  zf::P p67 = zf::Ctx::cat(p66, (*e.p7));
  zf::P p68 = zf::Ctx::cat(p67, h60);
  zf::P p69 = zf::Ctx::cat((*e.p0), p68);
  zf::S s70 = r1(c, p69, t61, e.m0);
  return s70;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h58, zf::S t59) {
  const E16 e71 = E16{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h58, e.m0};
  zf::S s72 = c.iter_m(18, t59, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h58}, [&](const zf::P& h60, zf::S t61) -> zf::S { return f16(c, e71, h60, t61); });
  return s72;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h56, zf::S t57) {
  const E15 e73 = E15{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h56, e.m0};
  zf::S s74 = c.iter_m(17, t57, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h56}, [&](const zf::P& h58, zf::S t59) -> zf::S { return f15(c, e73, h58, t59); });
  return s74;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h54, zf::S t55) {
  const E14 e75 = E14{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h54, e.m0};
  zf::S s76 = c.iter_m(16, t55, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h54}, [&](const zf::P& h56, zf::S t57) -> zf::S { return f14(c, e75, h56, t57); });
  return s76;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h52, zf::S t53) {
  const E13 e77 = E13{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h52, e.m0};
  zf::S s78 = c.iter_m(15, t53, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h52}, [&](const zf::P& h54, zf::S t55) -> zf::S { return f13(c, e77, h54, t55); });
  return s78;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h50, zf::S t51) {
  const E12 e79 = E12{&(*e.p0), &(*e.p1), &(*e.p2), &h50, e.m0};
  zf::S s80 = c.iter_m(14, t51, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &h50}, [&](const zf::P& h52, zf::S t53) -> zf::S { return f12(c, e79, h52, t53); });
  return s80;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h48, zf::S t49) {
  const E11 e81 = E11{&(*e.p0), &(*e.p1), &h48, e.m0};
  zf::S s82 = c.iter_m(13, t49, {e.m0}, {&(*e.p0), &(*e.p1), &h48}, [&](const zf::P& h50, zf::S t51) -> zf::S { return f11(c, e81, h50, t51); });
  return s82;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h46, zf::S t47) {
  const E10 e83 = E10{&(*e.p0), &h46, e.m0};
  zf::S s84 = c.iter_m(12, t47, {e.m0}, {&(*e.p0), &h46}, [&](const zf::P& h48, zf::S t49) -> zf::S { return f10(c, e83, h48, t49); });
  return s84;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h112, zf::S t113) {
  return t113;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h110, zf::S t111) {
  const E24 e114 = E24{};
  zf::S s115 = c.iter_m(29, t111, {}, {}, [&](const zf::P& h112, zf::S t113) -> zf::S { return f24(c, e114, h112, t113); });
  return s115;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h108, zf::S t109) {
  const E23 e116 = E23{};
  zf::S s117 = c.iter_m(28, t109, {}, {}, [&](const zf::P& h110, zf::S t111) -> zf::S { return f23(c, e116, h110, t111); });
  return s117;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h106, zf::S t107) {
  const E22 e118 = E22{};
  zf::S s119 = c.iter_m(27, t107, {}, {}, [&](const zf::P& h108, zf::S t109) -> zf::S { return f22(c, e118, h108, t109); });
  return s119;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h104, zf::S t105) {
  const E21 e120 = E21{};
  zf::S s121 = c.iter_m(26, t105, {}, {}, [&](const zf::P& h106, zf::S t107) -> zf::S { return f21(c, e120, h106, t107); });
  return s121;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h102, zf::S t103) {
  const E20 e122 = E20{};
  zf::S s123 = c.iter_m(25, t103, {}, {}, [&](const zf::P& h104, zf::S t105) -> zf::S { return f20(c, e122, h104, t105); });
  return s123;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h100, zf::S t101) {
  const E19 e124 = E19{};
  zf::S s125 = c.iter_m(24, t101, {}, {}, [&](const zf::P& h102, zf::S t103) -> zf::S { return f19(c, e124, h102, t103); });
  return s125;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h98, zf::S t99) {
  const E18 e126 = E18{};
  zf::S s127 = c.iter_m(23, t99, {}, {}, [&](const zf::P& h100, zf::S t101) -> zf::S { return f18(c, e126, h100, t101); });
  return s127;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h145, zf::S t146) {
  zf::S s147 = r4(c, t146);
  return s147;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h143, zf::S t144) {
  const E32 e148 = E32{};
  zf::S s149 = c.iter_m(37, t144, {}, {}, [&](const zf::P& h145, zf::S t146) -> zf::S { return f32(c, e148, h145, t146); });
  return s149;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h141, zf::S t142) {
  const E31 e150 = E31{};
  zf::S s151 = c.iter_m(36, t142, {}, {}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f31(c, e150, h143, t144); });
  return s151;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h139, zf::S t140) {
  const E30 e152 = E30{};
  zf::S s153 = c.iter_m(35, t140, {}, {}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f30(c, e152, h141, t142); });
  return s153;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h137, zf::S t138) {
  const E29 e154 = E29{};
  zf::S s155 = c.iter_m(34, t138, {}, {}, [&](const zf::P& h139, zf::S t140) -> zf::S { return f29(c, e154, h139, t140); });
  return s155;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h135, zf::S t136) {
  const E28 e156 = E28{};
  zf::S s157 = c.iter_m(33, t136, {}, {}, [&](const zf::P& h137, zf::S t138) -> zf::S { return f28(c, e156, h137, t138); });
  return s157;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h133, zf::S t134) {
  const E27 e158 = E27{};
  zf::S s159 = c.iter_m(32, t134, {}, {}, [&](const zf::P& h135, zf::S t136) -> zf::S { return f27(c, e158, h135, t136); });
  return s159;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h131, zf::S t132) {
  const E26 e160 = E26{};
  zf::S s161 = c.iter_m(31, t132, {}, {}, [&](const zf::P& h133, zf::S t134) -> zf::S { return f26(c, e160, h133, t134); });
  return s161;
}
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1, b2}, {}, m)) return m;
  zf::S s2 = r1(c, c.consts[0], b2, b0);
  zf::S s3 = c.sub(s2, b1);
  zf::S s4 = c.uni(b1, s3);
  zf::S s5 = r1(c, c.consts[0], b2, b0);
  zf::S s6 = c.sub(s5, b1);
  zf::S s7 = r2s(c, b0, s4, s6);
  zf::S s8 = c.uni(b1, s7);
  return c.keep(s8);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(2, {b0, b1}, {&a0}, m)) return m;
  zf::S s9 = c.single(c.consts[1]);
  zf::S s10 = c.restrict_(b0, s9);
  const E1 e43 = E1{&a0, b1};
  zf::S s44 = c.iter_m(3, s10, {b1}, {&a0}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f1(c, e43, h11, t12); });
  zf::S s45 = c.raff(b0, c.lits[0]);
  const E9 e85 = E9{&a0, b1};
  zf::S s86 = c.iter_m(11, s45, {b1}, {&a0}, [&](const zf::P& h46, zf::S t47) -> zf::S { return f9(c, e85, h46, t47); });
  zf::S s87 = c.uni(s44, s86);
  return c.keep(s87);
}
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  zf::S s88 = r1(c, c.consts[0], b2, b0);
  zf::S s89 = c.sub(s88, b1);
  zf::S s90 = c.uni(b1, s89);
  if (!c.eq(s90, b1)) return c.keep(r0(c, b0, b1, b2));
  zf::S s91 = r1(c, c.consts[0], b2, b0);
  zf::S s92 = c.sub(s91, b1);
  if (!c.eq(s92, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0, b1}, {&a0}, m)) return m;
  zf::S s93 = c.restrict_(b1, b0);
  zf::S s94 = r4(c, s93);
  zf::S s95 = c.wrap(s94, a0);
  return c.keep(s95);
}
static zf::S r4(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(21, {b0}, {}, m)) return m;
  zf::S s96 = c.single(c.consts[1]);
  zf::S s97 = c.restrict_(b0, s96);
  const E17 e128 = E17{};
  zf::S s129 = c.iter_m(22, s97, {}, {}, [&](const zf::P& h98, zf::S t99) -> zf::S { return f17(c, e128, h98, t99); });
  zf::S s130 = c.raff(b0, c.lits[0]);
  const E25 e162 = E25{};
  zf::S s163 = c.iter_m(30, s130, {}, {}, [&](const zf::P& h131, zf::S t132) -> zf::S { return f25(c, e162, h131, t132); });
  zf::S s164 = c.uni(s129, s163);
  return c.keep(s164);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"b57abf4d606ba1278020", &p0::run, 2, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
