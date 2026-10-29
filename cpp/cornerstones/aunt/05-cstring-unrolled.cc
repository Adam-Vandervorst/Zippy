// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target cstring-unrolled (bytes dialect), transpiled from 05-cstring-unrolled.zippy; program key 36b94090ce011e5f5955
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "41.75.6e.74.00"
//   c.consts[2] = "00"
//   c.consts[3] = "70.61.72.65.6e.74.00"
//   c.consts[4] = "63.68.69.6c.64.00"
//   c.consts[5] = "66.65.6d.61.6c.65.00"
//   c.lits[0]   = a literal, 1 paths
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; zf::S m0; };
struct E4 { const zf::P* p0; zf::S m0; };
struct E5 { };
struct E6 { };
struct E7 { const zf::P* p0; zf::S m0; };
struct E8 { const zf::P* p0; zf::S m0; };
struct E9 { };
struct E10 { };
struct E11 { const zf::P* p0; zf::S m0; };
struct E12 { const zf::P* p0; zf::S m0; };
struct E13 { };
struct E14 { };
struct E15 { const zf::P* p0; zf::S m0; };
struct E16 { const zf::P* p0; zf::S m0; };
struct E17 { };
struct E18 { };
struct E19 { const zf::P* p0; zf::S m0; };
struct E20 { const zf::P* p0; zf::S m0; };
struct E21 { };
struct E22 { };
struct E23 { const zf::P* p0; zf::S m0; };
struct E24 { };
struct E25 { };
struct E26 { };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Ctx& c, zf::S b0);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Ctx& c, zf::S b0);
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r9(zf::Ctx& c, zf::S b0);
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r11(zf::Ctx& c, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r13(zf::Ctx& c, zf::S b0);
static zf::S r14(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h40, zf::S t41);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h49, zf::S t50);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h54, zf::S t55);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h62, zf::S t63);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h69, zf::S t70);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h83, zf::S t84);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h91, zf::S t92);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h98, zf::S t99);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h107, zf::S t108);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h112, zf::S t113);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h120, zf::S t121);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h127, zf::S t128);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h136, zf::S t137);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h141, zf::S t142);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h149, zf::S t150);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h156, zf::S t157);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h165, zf::S t166);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h170, zf::S t171);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h178, zf::S t179);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h186, zf::S t187);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h191, zf::S t192);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h199, zf::S t200);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h5, zf::S t6) {
  zf::P p7 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s8 = r1(c, p7, t6, e.m0);
  return s8;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h12, zf::S t13) {
  zf::P p14 = zf::Ctx::cat((*e.p0), h12);
  zf::S s15 = r2(c, p14, t13, e.m0);
  return s15;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s36 = r1(c, p35, t34, e.m0);
  return s36;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h40, zf::S t41) {
  zf::P p42 = zf::Ctx::cat((*e.p0), h40);
  zf::S s43 = r4(c, p42, t41, e.m0);
  return s43;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h49, zf::S t50) {
  return t50;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h54, zf::S t55) {
  zf::S s56 = r5(c, t55);
  return s56;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h62, zf::S t63) {
  zf::P p64 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s65 = r1(c, p64, t63, e.m0);
  return s65;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h69, zf::S t70) {
  zf::P p71 = zf::Ctx::cat((*e.p0), h69);
  zf::S s72 = r6(c, p71, t70, e.m0);
  return s72;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79) {
  return t79;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h83, zf::S t84) {
  zf::S s85 = r7(c, t84);
  return s85;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h91, zf::S t92) {
  zf::P p93 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s94 = r1(c, p93, t92, e.m0);
  return s94;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h98, zf::S t99) {
  zf::P p100 = zf::Ctx::cat((*e.p0), h98);
  zf::S s101 = r8(c, p100, t99, e.m0);
  return s101;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h107, zf::S t108) {
  return t108;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h112, zf::S t113) {
  zf::S s114 = r9(c, t113);
  return s114;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h120, zf::S t121) {
  zf::P p122 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s123 = r1(c, p122, t121, e.m0);
  return s123;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h127, zf::S t128) {
  zf::P p129 = zf::Ctx::cat((*e.p0), h127);
  zf::S s130 = r10(c, p129, t128, e.m0);
  return s130;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h136, zf::S t137) {
  return t137;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h141, zf::S t142) {
  zf::S s143 = r11(c, t142);
  return s143;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h149, zf::S t150) {
  zf::P p151 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s152 = r1(c, p151, t150, e.m0);
  return s152;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h156, zf::S t157) {
  zf::P p158 = zf::Ctx::cat((*e.p0), h156);
  zf::S s159 = r12(c, p158, t157, e.m0);
  return s159;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h165, zf::S t166) {
  return t166;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h170, zf::S t171) {
  zf::S s172 = r13(c, t171);
  return s172;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h178, zf::S t179) {
  zf::P p180 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s181 = r1(c, p180, t179, e.m0);
  return s181;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h186, zf::S t187) {
  return t187;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h191, zf::S t192) {
  zf::S s193 = r14(c, t192);
  return s193;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h199, zf::S t200) {
  return t200;
}
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(1, {b0, b1}, {&a0}, m)) return m;
  zf::S s3 = c.single(c.consts[2]);
  zf::S s4 = c.restrict_(b0, s3);
  const E1 e9 = E1{&a0, b1};
  zf::S s10 = c.iter_m(2, s4, {b1}, {&a0}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f1(c, e9, h5, t6); });
  zf::S s11 = c.raff(b0, c.lits[0]);
  const E2 e16 = E2{&a0, b1};
  zf::S s17 = c.iter_m(3, s11, {b1}, {&a0}, [&](const zf::P& h12, zf::S t13) -> zf::S { return f2(c, e16, h12, t13); });
  zf::S s18 = c.uni(s10, s17);
  return c.keep(s18);
}
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(4, {b0, b1}, {&a0}, m)) return m;
  zf::S s19 = c.unwrap(b1, c.consts[3]);
  zf::S s20 = c.unwrap(b1, c.consts[4]);
  zf::P p21 = zf::Ctx::cat(c.consts[4], a0);
  zf::S s22 = c.unwrap(b1, p21);
  zf::S s23 = c.restrict_(s20, s22);
  zf::S s24 = r3(c, s23);
  zf::S s25 = c.restrict_(s19, s24);
  zf::S s26 = r3(c, s25);
  zf::S s27 = c.sub(s26, s22);
  zf::S s28 = c.unwrap(b1, c.consts[5]);
  zf::S s29 = c.inter(s27, s28);
  zf::S s30 = c.wrap(s29, a0);
  return c.keep(s30);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0, b1}, {&a0}, m)) return m;
  zf::S s31 = c.single(c.consts[2]);
  zf::S s32 = c.restrict_(b0, s31);
  const E3 e37 = E3{&a0, b1};
  zf::S s38 = c.iter_m(6, s32, {b1}, {&a0}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f3(c, e37, h33, t34); });
  zf::S s39 = c.raff(b0, c.lits[0]);
  const E4 e44 = E4{&a0, b1};
  zf::S s45 = c.iter_m(7, s39, {b1}, {&a0}, [&](const zf::P& h40, zf::S t41) -> zf::S { return f4(c, e44, h40, t41); });
  zf::S s46 = c.uni(s38, s45);
  return c.keep(s46);
}
static zf::S r3(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(8, {b0}, {}, m)) return m;
  zf::S s47 = c.single(c.consts[2]);
  zf::S s48 = c.restrict_(b0, s47);
  const E5 e51 = E5{};
  zf::S s52 = c.iter_m(9, s48, {}, {}, [&](const zf::P& h49, zf::S t50) -> zf::S { return f5(c, e51, h49, t50); });
  zf::S s53 = c.raff(b0, c.lits[0]);
  const E6 e57 = E6{};
  zf::S s58 = c.iter_m(10, s53, {}, {}, [&](const zf::P& h54, zf::S t55) -> zf::S { return f6(c, e57, h54, t55); });
  zf::S s59 = c.uni(s52, s58);
  return c.keep(s59);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(11, {b0, b1}, {&a0}, m)) return m;
  zf::S s60 = c.single(c.consts[2]);
  zf::S s61 = c.restrict_(b0, s60);
  const E7 e66 = E7{&a0, b1};
  zf::S s67 = c.iter_m(12, s61, {b1}, {&a0}, [&](const zf::P& h62, zf::S t63) -> zf::S { return f7(c, e66, h62, t63); });
  zf::S s68 = c.raff(b0, c.lits[0]);
  const E8 e73 = E8{&a0, b1};
  zf::S s74 = c.iter_m(13, s68, {b1}, {&a0}, [&](const zf::P& h69, zf::S t70) -> zf::S { return f8(c, e73, h69, t70); });
  zf::S s75 = c.uni(s67, s74);
  return c.keep(s75);
}
static zf::S r5(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0}, {}, m)) return m;
  zf::S s76 = c.single(c.consts[2]);
  zf::S s77 = c.restrict_(b0, s76);
  const E9 e80 = E9{};
  zf::S s81 = c.iter_m(15, s77, {}, {}, [&](const zf::P& h78, zf::S t79) -> zf::S { return f9(c, e80, h78, t79); });
  zf::S s82 = c.raff(b0, c.lits[0]);
  const E10 e86 = E10{};
  zf::S s87 = c.iter_m(16, s82, {}, {}, [&](const zf::P& h83, zf::S t84) -> zf::S { return f10(c, e86, h83, t84); });
  zf::S s88 = c.uni(s81, s87);
  return c.keep(s88);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0, b1}, {&a0}, m)) return m;
  zf::S s89 = c.single(c.consts[2]);
  zf::S s90 = c.restrict_(b0, s89);
  const E11 e95 = E11{&a0, b1};
  zf::S s96 = c.iter_m(18, s90, {b1}, {&a0}, [&](const zf::P& h91, zf::S t92) -> zf::S { return f11(c, e95, h91, t92); });
  zf::S s97 = c.raff(b0, c.lits[0]);
  const E12 e102 = E12{&a0, b1};
  zf::S s103 = c.iter_m(19, s97, {b1}, {&a0}, [&](const zf::P& h98, zf::S t99) -> zf::S { return f12(c, e102, h98, t99); });
  zf::S s104 = c.uni(s96, s103);
  return c.keep(s104);
}
static zf::S r7(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0}, {}, m)) return m;
  zf::S s105 = c.single(c.consts[2]);
  zf::S s106 = c.restrict_(b0, s105);
  const E13 e109 = E13{};
  zf::S s110 = c.iter_m(21, s106, {}, {}, [&](const zf::P& h107, zf::S t108) -> zf::S { return f13(c, e109, h107, t108); });
  zf::S s111 = c.raff(b0, c.lits[0]);
  const E14 e115 = E14{};
  zf::S s116 = c.iter_m(22, s111, {}, {}, [&](const zf::P& h112, zf::S t113) -> zf::S { return f14(c, e115, h112, t113); });
  zf::S s117 = c.uni(s110, s116);
  return c.keep(s117);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0, b1}, {&a0}, m)) return m;
  zf::S s118 = c.single(c.consts[2]);
  zf::S s119 = c.restrict_(b0, s118);
  const E15 e124 = E15{&a0, b1};
  zf::S s125 = c.iter_m(24, s119, {b1}, {&a0}, [&](const zf::P& h120, zf::S t121) -> zf::S { return f15(c, e124, h120, t121); });
  zf::S s126 = c.raff(b0, c.lits[0]);
  const E16 e131 = E16{&a0, b1};
  zf::S s132 = c.iter_m(25, s126, {b1}, {&a0}, [&](const zf::P& h127, zf::S t128) -> zf::S { return f16(c, e131, h127, t128); });
  zf::S s133 = c.uni(s125, s132);
  return c.keep(s133);
}
static zf::S r9(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0}, {}, m)) return m;
  zf::S s134 = c.single(c.consts[2]);
  zf::S s135 = c.restrict_(b0, s134);
  const E17 e138 = E17{};
  zf::S s139 = c.iter_m(27, s135, {}, {}, [&](const zf::P& h136, zf::S t137) -> zf::S { return f17(c, e138, h136, t137); });
  zf::S s140 = c.raff(b0, c.lits[0]);
  const E18 e144 = E18{};
  zf::S s145 = c.iter_m(28, s140, {}, {}, [&](const zf::P& h141, zf::S t142) -> zf::S { return f18(c, e144, h141, t142); });
  zf::S s146 = c.uni(s139, s145);
  return c.keep(s146);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0, b1}, {&a0}, m)) return m;
  zf::S s147 = c.single(c.consts[2]);
  zf::S s148 = c.restrict_(b0, s147);
  const E19 e153 = E19{&a0, b1};
  zf::S s154 = c.iter_m(30, s148, {b1}, {&a0}, [&](const zf::P& h149, zf::S t150) -> zf::S { return f19(c, e153, h149, t150); });
  zf::S s155 = c.raff(b0, c.lits[0]);
  const E20 e160 = E20{&a0, b1};
  zf::S s161 = c.iter_m(31, s155, {b1}, {&a0}, [&](const zf::P& h156, zf::S t157) -> zf::S { return f20(c, e160, h156, t157); });
  zf::S s162 = c.uni(s154, s161);
  return c.keep(s162);
}
static zf::S r11(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {}, m)) return m;
  zf::S s163 = c.single(c.consts[2]);
  zf::S s164 = c.restrict_(b0, s163);
  const E21 e167 = E21{};
  zf::S s168 = c.iter_m(33, s164, {}, {}, [&](const zf::P& h165, zf::S t166) -> zf::S { return f21(c, e167, h165, t166); });
  zf::S s169 = c.raff(b0, c.lits[0]);
  const E22 e173 = E22{};
  zf::S s174 = c.iter_m(34, s169, {}, {}, [&](const zf::P& h170, zf::S t171) -> zf::S { return f22(c, e173, h170, t171); });
  zf::S s175 = c.uni(s168, s174);
  return c.keep(s175);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0, b1}, {&a0}, m)) return m;
  zf::S s176 = c.single(c.consts[2]);
  zf::S s177 = c.restrict_(b0, s176);
  const E23 e182 = E23{&a0, b1};
  zf::S s183 = c.iter_m(36, s177, {b1}, {&a0}, [&](const zf::P& h178, zf::S t179) -> zf::S { return f23(c, e182, h178, t179); });
  return c.keep(s183);
}
static zf::S r13(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(37, {b0}, {}, m)) return m;
  zf::S s184 = c.single(c.consts[2]);
  zf::S s185 = c.restrict_(b0, s184);
  const E24 e188 = E24{};
  zf::S s189 = c.iter_m(38, s185, {}, {}, [&](const zf::P& h186, zf::S t187) -> zf::S { return f24(c, e188, h186, t187); });
  zf::S s190 = c.raff(b0, c.lits[0]);
  const E25 e194 = E25{};
  zf::S s195 = c.iter_m(39, s190, {}, {}, [&](const zf::P& h191, zf::S t192) -> zf::S { return f25(c, e194, h191, t192); });
  zf::S s196 = c.uni(s189, s195);
  return c.keep(s196);
}
static zf::S r14(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(40, {b0}, {}, m)) return m;
  zf::S s197 = c.single(c.consts[2]);
  zf::S s198 = c.restrict_(b0, s197);
  const E26 e201 = E26{};
  zf::S s202 = c.iter_m(41, s198, {}, {}, [&](const zf::P& h199, zf::S t200) -> zf::S { return f26(c, e201, h199, t200); });
  return c.keep(s202);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.consts[0], c.mens[1], c.mens[0]);
  zf::S s2 = c.wrap(s1, c.consts[1]);
  return s2;
}
}

static const zf::Program programs[] = {
  {"36b94090ce011e5f5955", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
