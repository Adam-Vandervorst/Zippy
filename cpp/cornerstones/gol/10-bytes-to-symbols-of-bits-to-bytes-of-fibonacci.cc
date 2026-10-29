// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), transpiled from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.zippy; program key 37c4006340b4bc027489
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "01.01"
//   c.consts[2] = "00"
//   c.consts[3] = "01"
//   c.lits[0]   = a literal, 6 paths
//   c.lits[1]   = a literal, 7 paths
//   c.lits[2]   = a literal, 6 paths
//   c.mens[0]   = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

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
struct E15 { const zf::P* p0; const zf::P* p1; };
struct E16 { const zf::P* p0; const zf::P* p1; };
struct E17 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E18 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E19 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E20 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E21 { const zf::P* p0; const zf::P* p1; };
struct E22 { const zf::P* p0; const zf::P* p1; };
struct E23 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E24 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E25 { const zf::P* p0; const zf::P* p1; };
struct E26 { const zf::P* p0; const zf::P* p1; };
struct E27 { const zf::P* p0; const zf::P* p1; };
struct E28 { const zf::P* p0; const zf::P* p1; };
static zf::S r0(zf::Ctx& c, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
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
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h115, zf::S t116);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h123, zf::S t124);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h132, zf::S t133);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h140, zf::S t141);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h149, zf::S t150);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h157, zf::S t158);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h166, zf::S t167);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h174, zf::S t175);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h183, zf::S t184);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h191, zf::S t192);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h200, zf::S t201);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h208, zf::S t209);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h265, zf::S t266);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h272, zf::S t273);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h280, zf::S t281);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h287, zf::S t288);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s13 = r1(c, p12, t11, e.m0);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h18, zf::S t19) {
  zf::P p20 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s21 = r4(c, p20, t19, e.m0);
  return s21;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h27, zf::S t28) {
  zf::P p29 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s30 = r2(c, p29, t28);
  return s30;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h35, zf::S t36) {
  zf::P p37 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s38 = r5(c, p37, t36);
  return s38;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h44, zf::S t45) {
  zf::P p46 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s47 = r3(c, p46, t45, e.m0);
  return s47;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h52, zf::S t53) {
  zf::P p54 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s55 = r6(c, p54, t53, e.m0);
  return s55;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h61, zf::S t62) {
  zf::P p63 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s64 = r1(c, p63, t62, e.m0);
  return s64;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h69, zf::S t70) {
  zf::P p71 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s72 = r7(c, p71, t70, e.m0);
  return s72;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h78, zf::S t79) {
  zf::P p80 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s81 = r2(c, p80, t79);
  return s81;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h86, zf::S t87) {
  zf::P p88 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s89 = r8(c, p88, t87);
  return s89;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h95, zf::S t96) {
  zf::P p97 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s98 = r3(c, p97, t96, e.m0);
  return s98;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h103, zf::S t104) {
  zf::P p105 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s106 = r9(c, p105, t104, e.m0);
  return s106;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h115, zf::S t116) {
  zf::P p117 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s118 = r10(c, p117, (*e.p0), t116, e.m0);
  return s118;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h123, zf::S t124) {
  zf::P p125 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s126 = r13(c, p125, (*e.p0), t124, e.m0);
  return s126;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h132, zf::S t133) {
  zf::P p134 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s135 = r11(c, p134, (*e.p0), t133);
  return s135;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h140, zf::S t141) {
  zf::P p142 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s143 = r14(c, p142, (*e.p0), t141);
  return s143;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h149, zf::S t150) {
  zf::P p151 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s152 = r12(c, p151, (*e.p0), t150, e.m0);
  return s152;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h157, zf::S t158) {
  zf::P p159 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s160 = r15(c, p159, (*e.p0), t158, e.m0);
  return s160;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h166, zf::S t167) {
  zf::P p168 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s169 = r10(c, p168, (*e.p0), t167, e.m0);
  return s169;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h174, zf::S t175) {
  zf::P p176 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s177 = r16(c, p176, (*e.p0), t175, e.m0);
  return s177;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h183, zf::S t184) {
  zf::P p185 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s186 = r11(c, p185, (*e.p0), t184);
  return s186;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h191, zf::S t192) {
  zf::P p193 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s194 = r17(c, p193, (*e.p0), t192);
  return s194;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h200, zf::S t201) {
  zf::P p202 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s203 = r12(c, p202, (*e.p0), t201, e.m0);
  return s203;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h208, zf::S t209) {
  zf::P p210 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s211 = r18(c, p210, (*e.p0), t209, e.m0);
  return s211;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h265, zf::S t266) {
  zf::S s267 = r20(c, (*e.p0), (*e.p1), t266);
  return s267;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h272, zf::S t273) {
  zf::S s274 = r21(c, (*e.p0), (*e.p1), t273);
  return s274;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h280, zf::S t281) {
  zf::S s282 = r20(c, (*e.p0), (*e.p1), t281);
  return s282;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h287, zf::S t288) {
  zf::P p289 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s290 = c.single(p289);
  return s290;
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
  zf::S s16 = c.single(c.consts[3]);
  zf::S s17 = c.restrict_(b0, s16);
  const E2 e22 = E2{&a0, b1};
  zf::S s23 = c.iter_m(4, s17, {b1}, {&a0}, [&](const zf::P& h18, zf::S t19) -> zf::S { return f2(c, e22, h18, t19); });
  zf::S s24 = c.uni(s15, s23);
  return c.keep(s24);
}
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0}, {&a0}, m)) return m;
  zf::S s25 = c.single(c.consts[2]);
  zf::S s26 = c.restrict_(b0, s25);
  const E3 e31 = E3{&a0};
  zf::S s32 = c.iter_m(6, s26, {}, {&a0}, [&](const zf::P& h27, zf::S t28) -> zf::S { return f3(c, e31, h27, t28); });
  zf::S s33 = c.single(c.consts[3]);
  zf::S s34 = c.restrict_(b0, s33);
  const E4 e39 = E4{&a0};
  zf::S s40 = c.iter_m(7, s34, {}, {&a0}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f4(c, e39, h35, t36); });
  zf::S s41 = c.uni(s32, s40);
  return c.keep(s41);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(8, {b0, b1}, {&a0}, m)) return m;
  zf::S s42 = c.single(c.consts[2]);
  zf::S s43 = c.restrict_(b0, s42);
  const E5 e48 = E5{&a0, b1};
  zf::S s49 = c.iter_m(9, s43, {b1}, {&a0}, [&](const zf::P& h44, zf::S t45) -> zf::S { return f5(c, e48, h44, t45); });
  zf::S s50 = c.single(c.consts[3]);
  zf::S s51 = c.restrict_(b0, s50);
  const E6 e56 = E6{&a0, b1};
  zf::S s57 = c.iter_m(10, s51, {b1}, {&a0}, [&](const zf::P& h52, zf::S t53) -> zf::S { return f6(c, e56, h52, t53); });
  zf::S s58 = c.uni(s49, s57);
  return c.keep(s58);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(11, {b0, b1}, {&a0}, m)) return m;
  zf::S s59 = c.single(c.consts[2]);
  zf::S s60 = c.restrict_(b0, s59);
  const E7 e65 = E7{&a0, b1};
  zf::S s66 = c.iter_m(12, s60, {b1}, {&a0}, [&](const zf::P& h61, zf::S t62) -> zf::S { return f7(c, e65, h61, t62); });
  zf::S s67 = c.single(c.consts[3]);
  zf::S s68 = c.restrict_(b0, s67);
  const E8 e73 = E8{&a0, b1};
  zf::S s74 = c.iter_m(13, s68, {b1}, {&a0}, [&](const zf::P& h69, zf::S t70) -> zf::S { return f8(c, e73, h69, t70); });
  zf::S s75 = c.uni(s66, s74);
  return c.keep(s75);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0}, {&a0}, m)) return m;
  zf::S s76 = c.single(c.consts[2]);
  zf::S s77 = c.restrict_(b0, s76);
  const E9 e82 = E9{&a0};
  zf::S s83 = c.iter_m(15, s77, {}, {&a0}, [&](const zf::P& h78, zf::S t79) -> zf::S { return f9(c, e82, h78, t79); });
  zf::S s84 = c.single(c.consts[3]);
  zf::S s85 = c.restrict_(b0, s84);
  const E10 e90 = E10{&a0};
  zf::S s91 = c.iter_m(16, s85, {}, {&a0}, [&](const zf::P& h86, zf::S t87) -> zf::S { return f10(c, e90, h86, t87); });
  zf::S s92 = c.uni(s83, s91);
  return c.keep(s92);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0, b1}, {&a0}, m)) return m;
  zf::S s93 = c.single(c.consts[2]);
  zf::S s94 = c.restrict_(b0, s93);
  const E11 e99 = E11{&a0, b1};
  zf::S s100 = c.iter_m(18, s94, {b1}, {&a0}, [&](const zf::P& h95, zf::S t96) -> zf::S { return f11(c, e99, h95, t96); });
  zf::S s101 = c.single(c.consts[3]);
  zf::S s102 = c.restrict_(b0, s101);
  const E12 e107 = E12{&a0, b1};
  zf::S s108 = c.iter_m(19, s102, {b1}, {&a0}, [&](const zf::P& h103, zf::S t104) -> zf::S { return f12(c, e107, h103, t104); });
  zf::S s109 = c.uni(s100, s108);
  return c.keep(s109);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0, b1}, {&a0}, m)) return m;
  zf::S s110 = r10(c, c.consts[0], a0, b0, b1);
  return c.keep(s110);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(21, {b0}, {&a0}, m)) return m;
  zf::S s111 = r11(c, c.consts[0], a0, b0);
  return c.keep(s111);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(22, {b0, b1}, {&a0}, m)) return m;
  zf::S s112 = r12(c, c.consts[0], a0, b0, b1);
  return c.keep(s112);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s113 = c.single(c.consts[2]);
  zf::S s114 = c.restrict_(b0, s113);
  const E13 e119 = E13{&a1, &a0, b1};
  zf::S s120 = c.iter_m(24, s114, {b1}, {&a0, &a1}, [&](const zf::P& h115, zf::S t116) -> zf::S { return f13(c, e119, h115, t116); });
  zf::S s121 = c.single(c.consts[3]);
  zf::S s122 = c.restrict_(b0, s121);
  const E14 e127 = E14{&a1, &a0, b1};
  zf::S s128 = c.iter_m(25, s122, {b1}, {&a0, &a1}, [&](const zf::P& h123, zf::S t124) -> zf::S { return f14(c, e127, h123, t124); });
  zf::S s129 = c.uni(s120, s128);
  return c.keep(s129);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {b0}, {&a0, &a1}, m)) return m;
  zf::S s130 = c.single(c.consts[2]);
  zf::S s131 = c.restrict_(b0, s130);
  const E15 e136 = E15{&a1, &a0};
  zf::S s137 = c.iter_m(27, s131, {}, {&a0, &a1}, [&](const zf::P& h132, zf::S t133) -> zf::S { return f15(c, e136, h132, t133); });
  zf::S s138 = c.single(c.consts[3]);
  zf::S s139 = c.restrict_(b0, s138);
  const E16 e144 = E16{&a1, &a0};
  zf::S s145 = c.iter_m(28, s139, {}, {&a0, &a1}, [&](const zf::P& h140, zf::S t141) -> zf::S { return f16(c, e144, h140, t141); });
  zf::S s146 = c.uni(s137, s145);
  return c.keep(s146);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(29, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s147 = c.single(c.consts[2]);
  zf::S s148 = c.restrict_(b0, s147);
  const E17 e153 = E17{&a1, &a0, b1};
  zf::S s154 = c.iter_m(30, s148, {b1}, {&a0, &a1}, [&](const zf::P& h149, zf::S t150) -> zf::S { return f17(c, e153, h149, t150); });
  zf::S s155 = c.single(c.consts[3]);
  zf::S s156 = c.restrict_(b0, s155);
  const E18 e161 = E18{&a1, &a0, b1};
  zf::S s162 = c.iter_m(31, s156, {b1}, {&a0, &a1}, [&](const zf::P& h157, zf::S t158) -> zf::S { return f18(c, e161, h157, t158); });
  zf::S s163 = c.uni(s154, s162);
  return c.keep(s163);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s164 = c.single(c.consts[2]);
  zf::S s165 = c.restrict_(b0, s164);
  const E19 e170 = E19{&a1, &a0, b1};
  zf::S s171 = c.iter_m(33, s165, {b1}, {&a0, &a1}, [&](const zf::P& h166, zf::S t167) -> zf::S { return f19(c, e170, h166, t167); });
  zf::S s172 = c.single(c.consts[3]);
  zf::S s173 = c.restrict_(b0, s172);
  const E20 e178 = E20{&a1, &a0, b1};
  zf::S s179 = c.iter_m(34, s173, {b1}, {&a0, &a1}, [&](const zf::P& h174, zf::S t175) -> zf::S { return f20(c, e178, h174, t175); });
  zf::S s180 = c.uni(s171, s179);
  return c.keep(s180);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(35, {b0}, {&a0, &a1}, m)) return m;
  zf::S s181 = c.single(c.consts[2]);
  zf::S s182 = c.restrict_(b0, s181);
  const E21 e187 = E21{&a1, &a0};
  zf::S s188 = c.iter_m(36, s182, {}, {&a0, &a1}, [&](const zf::P& h183, zf::S t184) -> zf::S { return f21(c, e187, h183, t184); });
  zf::S s189 = c.single(c.consts[3]);
  zf::S s190 = c.restrict_(b0, s189);
  const E22 e195 = E22{&a1, &a0};
  zf::S s196 = c.iter_m(37, s190, {}, {&a0, &a1}, [&](const zf::P& h191, zf::S t192) -> zf::S { return f22(c, e195, h191, t192); });
  zf::S s197 = c.uni(s188, s196);
  return c.keep(s197);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(38, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s198 = c.single(c.consts[2]);
  zf::S s199 = c.restrict_(b0, s198);
  const E23 e204 = E23{&a1, &a0, b1};
  zf::S s205 = c.iter_m(39, s199, {b1}, {&a0, &a1}, [&](const zf::P& h200, zf::S t201) -> zf::S { return f23(c, e204, h200, t201); });
  zf::S s206 = c.single(c.consts[3]);
  zf::S s207 = c.restrict_(b0, s206);
  const E24 e212 = E24{&a1, &a0, b1};
  zf::S s213 = c.iter_m(40, s207, {b1}, {&a0, &a1}, [&](const zf::P& h208, zf::S t209) -> zf::S { return f24(c, e212, h208, t209); });
  zf::S s214 = c.uni(s205, s213);
  return c.keep(s214);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s215 = r19(c, a1, a0);
  zf::S s216 = c.unwrap(b1, c.consts[1]);
  zf::S s217 = c.inter(s215, s216);
  zf::S s218 = c.range(s217, 2, 3);
  zf::S s219 = r20(c, a1, a0, s218);
  zf::S s220 = r19(c, a1, a0);
  zf::S s221 = c.inter(s220, s216);
  zf::S s222 = c.range(s221, 3, 4);
  zf::S s223 = r20(c, a1, a0, s222);
  zf::S s224 = c.sub(s219, s223);
  return c.keep(s224);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0}, {&a0, &a1}, m)) return m;
  zf::S s225 = r19(c, a1, a0);
  return c.keep(s225);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(43, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s226 = r19(c, a1, a0);
  zf::S s227 = c.unwrap(b1, c.consts[1]);
  zf::S s228 = c.inter(s226, s227);
  zf::S s229 = c.range(s228, 3, 4);
  zf::S s230 = r20(c, a1, a0, s229);
  zf::S s231 = r19(c, a1, a0);
  zf::S s232 = c.inter(s231, s227);
  zf::S s233 = c.range(s232, 4, 5);
  zf::S s234 = r20(c, a1, a0, s233);
  zf::S s235 = c.sub(s230, s234);
  return c.keep(s235);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(44, {}, {&a0, &a1}, m)) return m;
  zf::S s236 = c.unwrap(c.lits[0], a0);
  zf::S s237 = c.unwrap(c.lits[0], a1);
  zf::S s238 = c.comp(s236, s237);
  zf::S s239 = c.unwrap(c.lits[1], a1);
  zf::S s240 = c.comp(s236, s239);
  zf::S s241 = c.uni(s238, s240);
  zf::S s242 = c.unwrap(c.lits[2], a1);
  zf::S s243 = c.comp(s236, s242);
  zf::S s244 = c.uni(s241, s243);
  zf::S s245 = c.unwrap(c.lits[1], a0);
  zf::S s246 = c.comp(s245, s237);
  zf::S s247 = c.uni(s244, s246);
  zf::S s248 = c.comp(s245, s239);
  zf::S s249 = c.uni(s247, s248);
  zf::S s250 = c.comp(s245, s242);
  zf::S s251 = c.uni(s249, s250);
  zf::S s252 = c.unwrap(c.lits[2], a0);
  zf::S s253 = c.comp(s252, s237);
  zf::S s254 = c.uni(s251, s253);
  zf::S s255 = c.comp(s252, s239);
  zf::S s256 = c.uni(s254, s255);
  zf::S s257 = c.comp(s252, s242);
  zf::S s258 = c.uni(s256, s257);
  zf::S s259 = c.single(a0);
  zf::S s260 = c.single(a1);
  zf::S s261 = c.comp(s259, s260);
  zf::S s262 = c.sub(s258, s261);
  return c.keep(s262);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0}, {&a0, &a1}, m)) return m;
  zf::S s263 = c.single(c.consts[2]);
  zf::S s264 = c.restrict_(b0, s263);
  const E25 e268 = E25{&a0, &a1};
  zf::S s269 = c.iter_m(46, s264, {}, {&a0, &a1}, [&](const zf::P& h265, zf::S t266) -> zf::S { return f25(c, e268, h265, t266); });
  zf::S s270 = c.single(c.consts[3]);
  zf::S s271 = c.restrict_(b0, s270);
  const E26 e275 = E26{&a0, &a1};
  zf::S s276 = c.iter_m(47, s271, {}, {&a0, &a1}, [&](const zf::P& h272, zf::S t273) -> zf::S { return f26(c, e275, h272, t273); });
  zf::S s277 = c.uni(s269, s276);
  return c.keep(s277);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(48, {b0}, {&a0, &a1}, m)) return m;
  zf::S s278 = c.single(c.consts[2]);
  zf::S s279 = c.restrict_(b0, s278);
  const E27 e283 = E27{&a0, &a1};
  zf::S s284 = c.iter_m(49, s279, {}, {&a0, &a1}, [&](const zf::P& h280, zf::S t281) -> zf::S { return f27(c, e283, h280, t281); });
  zf::S s285 = c.single(c.consts[3]);
  zf::S s286 = c.restrict_(b0, s285);
  const E28 e291 = E28{&a0, &a1};
  zf::S s292 = c.iter_m(50, s286, {}, {&a0, &a1}, [&](const zf::P& h287, zf::S t288) -> zf::S { return f28(c, e291, h287, t288); });
  zf::S s293 = c.uni(s284, s292);
  return c.keep(s293);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"37c4006340b4bc027489", &p0::run, 4, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
