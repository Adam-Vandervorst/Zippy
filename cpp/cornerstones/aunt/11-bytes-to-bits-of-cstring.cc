// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(cstring) (bits dialect), transpiled from 11-bytes-to-bits-of-cstring.zippy; program key 6f863e81e2c09efc4482
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "0100000101110101011011100111010000000000"
//   c.consts[2] = "00000000"
//   c.consts[3] = "01110000011000010111001001100101011011100111010000000000"
//   c.consts[4] = "011000110110100001101001011011000110010000000000"
//   c.consts[5] = "01100110011001010110110101100001011011000110010100000000"
//   c.lits[0]   = a literal, 1 paths
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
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
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, zf::S b0);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h19, zf::S t20);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h17, zf::S t18);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h15, zf::S t16);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h13, zf::S t14);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h11, zf::S t12);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h9, zf::S t10);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h7, zf::S t8);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h54, zf::S t55);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h52, zf::S t53);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h50, zf::S t51);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h48, zf::S t49);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h46, zf::S t47);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h44, zf::S t45);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h42, zf::S t43);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h40, zf::S t41);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h110, zf::S t111);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h108, zf::S t109);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h106, zf::S t107);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h104, zf::S t105);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h102, zf::S t103);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h100, zf::S t101);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h98, zf::S t99);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h96, zf::S t97);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h143, zf::S t144);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h141, zf::S t142);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h139, zf::S t140);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h137, zf::S t138);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h135, zf::S t136);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h133, zf::S t134);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h131, zf::S t132);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h129, zf::S t130);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h19, zf::S t20) {
  zf::P p21 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s22 = r1(c, p21, t20, e.m0);
  return s22;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h17, zf::S t18) {
  const E8 e23 = E8{&(*e.p0), e.m0};
  zf::S s24 = c.iter_m(9, t18, {e.m0}, {&(*e.p0)}, [&](const zf::P& h19, zf::S t20) -> zf::S { return f8(c, e23, h19, t20); });
  return s24;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h15, zf::S t16) {
  const E7 e25 = E7{&(*e.p0), e.m0};
  zf::S s26 = c.iter_m(8, t16, {e.m0}, {&(*e.p0)}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f7(c, e25, h17, t18); });
  return s26;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h13, zf::S t14) {
  const E6 e27 = E6{&(*e.p0), e.m0};
  zf::S s28 = c.iter_m(7, t14, {e.m0}, {&(*e.p0)}, [&](const zf::P& h15, zf::S t16) -> zf::S { return f6(c, e27, h15, t16); });
  return s28;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h11, zf::S t12) {
  const E5 e29 = E5{&(*e.p0), e.m0};
  zf::S s30 = c.iter_m(6, t12, {e.m0}, {&(*e.p0)}, [&](const zf::P& h13, zf::S t14) -> zf::S { return f5(c, e29, h13, t14); });
  return s30;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h9, zf::S t10) {
  const E4 e31 = E4{&(*e.p0), e.m0};
  zf::S s32 = c.iter_m(5, t10, {e.m0}, {&(*e.p0)}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f4(c, e31, h11, t12); });
  return s32;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h7, zf::S t8) {
  const E3 e33 = E3{&(*e.p0), e.m0};
  zf::S s34 = c.iter_m(4, t8, {e.m0}, {&(*e.p0)}, [&](const zf::P& h9, zf::S t10) -> zf::S { return f3(c, e33, h9, t10); });
  return s34;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6) {
  const E2 e35 = E2{&(*e.p0), e.m0};
  zf::S s36 = c.iter_m(3, t6, {e.m0}, {&(*e.p0)}, [&](const zf::P& h7, zf::S t8) -> zf::S { return f2(c, e35, h7, t8); });
  return s36;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h54, zf::S t55) {
  zf::P p56 = zf::Ctx::cat((*e.p1), (*e.p2));
  zf::P p57 = zf::Ctx::cat(p56, (*e.p3));
  zf::P p58 = zf::Ctx::cat(p57, (*e.p4));
  zf::P p59 = zf::Ctx::cat(p58, (*e.p5));
  zf::P p60 = zf::Ctx::cat(p59, (*e.p6));
  zf::P p61 = zf::Ctx::cat(p60, (*e.p7));
  zf::P p62 = zf::Ctx::cat(p61, h54);
  zf::P p63 = zf::Ctx::cat((*e.p0), p62);
  zf::S s64 = r0(c, p63, t55, e.m0);
  return s64;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h52, zf::S t53) {
  const E16 e65 = E16{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h52, e.m0};
  zf::S s66 = c.iter_m(17, t53, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h52}, [&](const zf::P& h54, zf::S t55) -> zf::S { return f16(c, e65, h54, t55); });
  return s66;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h50, zf::S t51) {
  const E15 e67 = E15{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h50, e.m0};
  zf::S s68 = c.iter_m(16, t51, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h50}, [&](const zf::P& h52, zf::S t53) -> zf::S { return f15(c, e67, h52, t53); });
  return s68;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h48, zf::S t49) {
  const E14 e69 = E14{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h48, e.m0};
  zf::S s70 = c.iter_m(15, t49, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h48}, [&](const zf::P& h50, zf::S t51) -> zf::S { return f14(c, e69, h50, t51); });
  return s70;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h46, zf::S t47) {
  const E13 e71 = E13{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h46, e.m0};
  zf::S s72 = c.iter_m(14, t47, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h46}, [&](const zf::P& h48, zf::S t49) -> zf::S { return f13(c, e71, h48, t49); });
  return s72;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h44, zf::S t45) {
  const E12 e73 = E12{&(*e.p0), &(*e.p1), &(*e.p2), &h44, e.m0};
  zf::S s74 = c.iter_m(13, t45, {e.m0}, {&(*e.p0), &(*e.p1), &(*e.p2), &h44}, [&](const zf::P& h46, zf::S t47) -> zf::S { return f12(c, e73, h46, t47); });
  return s74;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h42, zf::S t43) {
  const E11 e75 = E11{&(*e.p0), &(*e.p1), &h42, e.m0};
  zf::S s76 = c.iter_m(12, t43, {e.m0}, {&(*e.p0), &(*e.p1), &h42}, [&](const zf::P& h44, zf::S t45) -> zf::S { return f11(c, e75, h44, t45); });
  return s76;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h40, zf::S t41) {
  const E10 e77 = E10{&(*e.p0), &h40, e.m0};
  zf::S s78 = c.iter_m(11, t41, {e.m0}, {&(*e.p0), &h40}, [&](const zf::P& h42, zf::S t43) -> zf::S { return f10(c, e77, h42, t43); });
  return s78;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h110, zf::S t111) {
  return t111;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h108, zf::S t109) {
  const E24 e112 = E24{};
  zf::S s113 = c.iter_m(27, t109, {}, {}, [&](const zf::P& h110, zf::S t111) -> zf::S { return f24(c, e112, h110, t111); });
  return s113;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h106, zf::S t107) {
  const E23 e114 = E23{};
  zf::S s115 = c.iter_m(26, t107, {}, {}, [&](const zf::P& h108, zf::S t109) -> zf::S { return f23(c, e114, h108, t109); });
  return s115;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h104, zf::S t105) {
  const E22 e116 = E22{};
  zf::S s117 = c.iter_m(25, t105, {}, {}, [&](const zf::P& h106, zf::S t107) -> zf::S { return f22(c, e116, h106, t107); });
  return s117;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h102, zf::S t103) {
  const E21 e118 = E21{};
  zf::S s119 = c.iter_m(24, t103, {}, {}, [&](const zf::P& h104, zf::S t105) -> zf::S { return f21(c, e118, h104, t105); });
  return s119;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h100, zf::S t101) {
  const E20 e120 = E20{};
  zf::S s121 = c.iter_m(23, t101, {}, {}, [&](const zf::P& h102, zf::S t103) -> zf::S { return f20(c, e120, h102, t103); });
  return s121;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h98, zf::S t99) {
  const E19 e122 = E19{};
  zf::S s123 = c.iter_m(22, t99, {}, {}, [&](const zf::P& h100, zf::S t101) -> zf::S { return f19(c, e122, h100, t101); });
  return s123;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h96, zf::S t97) {
  const E18 e124 = E18{};
  zf::S s125 = c.iter_m(21, t97, {}, {}, [&](const zf::P& h98, zf::S t99) -> zf::S { return f18(c, e124, h98, t99); });
  return s125;
}
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h143, zf::S t144) {
  zf::S s145 = r2(c, t144);
  return s145;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h141, zf::S t142) {
  const E32 e146 = E32{};
  zf::S s147 = c.iter_m(35, t142, {}, {}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f32(c, e146, h143, t144); });
  return s147;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h139, zf::S t140) {
  const E31 e148 = E31{};
  zf::S s149 = c.iter_m(34, t140, {}, {}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f31(c, e148, h141, t142); });
  return s149;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h137, zf::S t138) {
  const E30 e150 = E30{};
  zf::S s151 = c.iter_m(33, t138, {}, {}, [&](const zf::P& h139, zf::S t140) -> zf::S { return f30(c, e150, h139, t140); });
  return s151;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h135, zf::S t136) {
  const E29 e152 = E29{};
  zf::S s153 = c.iter_m(32, t136, {}, {}, [&](const zf::P& h137, zf::S t138) -> zf::S { return f29(c, e152, h137, t138); });
  return s153;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h133, zf::S t134) {
  const E28 e154 = E28{};
  zf::S s155 = c.iter_m(31, t134, {}, {}, [&](const zf::P& h135, zf::S t136) -> zf::S { return f28(c, e154, h135, t136); });
  return s155;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h131, zf::S t132) {
  const E27 e156 = E27{};
  zf::S s157 = c.iter_m(30, t132, {}, {}, [&](const zf::P& h133, zf::S t134) -> zf::S { return f27(c, e156, h133, t134); });
  return s157;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h129, zf::S t130) {
  const E26 e158 = E26{};
  zf::S s159 = c.iter_m(29, t130, {}, {}, [&](const zf::P& h131, zf::S t132) -> zf::S { return f26(c, e158, h131, t132); });
  return s159;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1}, {&a0}, m)) return m;
  zf::S s3 = c.single(c.consts[2]);
  zf::S s4 = c.restrict_(b0, s3);
  const E1 e37 = E1{&a0, b1};
  zf::S s38 = c.iter_m(2, s4, {b1}, {&a0}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f1(c, e37, h5, t6); });
  zf::S s39 = c.raff(b0, c.lits[0]);
  const E9 e79 = E9{&a0, b1};
  zf::S s80 = c.iter_m(10, s39, {b1}, {&a0}, [&](const zf::P& h40, zf::S t41) -> zf::S { return f9(c, e79, h40, t41); });
  zf::S s81 = c.uni(s38, s80);
  return c.keep(s81);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(18, {b0, b1}, {&a0}, m)) return m;
  zf::S s82 = c.unwrap(b1, c.consts[3]);
  zf::S s83 = c.unwrap(b1, c.consts[4]);
  zf::P p84 = zf::Ctx::cat(c.consts[4], a0);
  zf::S s85 = c.unwrap(b1, p84);
  zf::S s86 = c.restrict_(s83, s85);
  zf::S s87 = r2(c, s86);
  zf::S s88 = c.restrict_(s82, s87);
  zf::S s89 = r2(c, s88);
  zf::S s90 = c.sub(s89, s85);
  zf::S s91 = c.unwrap(b1, c.consts[5]);
  zf::S s92 = c.inter(s90, s91);
  zf::S s93 = c.wrap(s92, a0);
  return c.keep(s93);
}
static zf::S r2(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0}, {}, m)) return m;
  zf::S s94 = c.single(c.consts[2]);
  zf::S s95 = c.restrict_(b0, s94);
  const E17 e126 = E17{};
  zf::S s127 = c.iter_m(20, s95, {}, {}, [&](const zf::P& h96, zf::S t97) -> zf::S { return f17(c, e126, h96, t97); });
  zf::S s128 = c.raff(b0, c.lits[0]);
  const E25 e160 = E25{};
  zf::S s161 = c.iter_m(28, s128, {}, {}, [&](const zf::P& h129, zf::S t130) -> zf::S { return f25(c, e160, h129, t130); });
  zf::S s162 = c.uni(s127, s161);
  return c.keep(s162);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.consts[0], c.mens[1], c.mens[0]);
  zf::S s2 = c.wrap(s1, c.consts[1]);
  return s2;
}
}

static const zf::Program programs[] = {
  {"6f863e81e2c09efc4482", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
