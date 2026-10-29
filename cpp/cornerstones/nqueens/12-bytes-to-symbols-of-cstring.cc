// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(cstring) (symbols dialect), transpiled from 12-bytes-to-symbols-of-cstring.zippy; program key 41c012d8b5754c2e5afa
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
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
// build: c++ -std=c++17 -O0 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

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
struct E9 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E10 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E11 { const zf::P* p0; const zf::P* p1; };
struct E12 { const zf::P* p0; const zf::P* p1; };
struct E13 { const zf::P* p0; const zf::P* p1; };
struct E14 { const zf::P* p0; const zf::P* p1; };
struct E15 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E17 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E18 { const zf::P* p0; const zf::P* p1; const zf::P* p2; zf::S m0; };
struct E19 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E20 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E21 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
struct E22 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; zf::S m0; };
static zf::S r0(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r8(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2);
static zf::S r9(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1);
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0);
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h58, zf::S t59);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h65, zf::S t66);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h88, zf::S t89);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h95, zf::S t96);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h104, zf::S t105);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h111, zf::S t112);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h120, zf::S t121);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h182, zf::S t183);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h189, zf::S t190);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h198, zf::S t199);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h205, zf::S t206);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h223, zf::S t224);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h230, zf::S t231);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s13 = r4(c, p12, t11);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18) {
  zf::P p19 = zf::Ctx::cat((*e.p0), h17);
  zf::S s20 = r0(c, p19, t18);
  return s20;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27) {
  zf::P p28 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s29 = r5(c, p28, t27);
  return s29;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), h33);
  zf::S s36 = r1(c, p35, t34);
  return s36;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43) {
  zf::P p44 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s45 = r6(c, p44, t43);
  return s45;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50) {
  zf::P p51 = zf::Ctx::cat((*e.p0), h49);
  zf::S s52 = r2(c, p51, t50);
  return s52;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h58, zf::S t59) {
  zf::P p60 = zf::Ctx::cat((*e.p0), c.consts[3]);
  zf::S s61 = r7(c, p60, t59);
  return s61;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h65, zf::S t66) {
  zf::P p67 = zf::Ctx::cat((*e.p0), h65);
  zf::S s68 = r3(c, p67, t66);
  return s68;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h88, zf::S t89) {
  zf::P p90 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s91 = r13(c, p90, (*e.p0), t89, e.m0);
  return s91;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h95, zf::S t96) {
  zf::P p97 = zf::Ctx::cat((*e.p1), h95);
  zf::S s98 = r9(c, p97, (*e.p0), t96, e.m0);
  return s98;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h104, zf::S t105) {
  zf::P p106 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s107 = r14(c, p106, (*e.p0), t105);
  return s107;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h111, zf::S t112) {
  zf::P p113 = zf::Ctx::cat((*e.p1), h111);
  zf::S s114 = r10(c, p113, (*e.p0), t112);
  return s114;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h120, zf::S t121) {
  zf::P p122 = zf::Ctx::cat((*e.p1), c.consts[3]);
  zf::S s123 = r15(c, p122, (*e.p0), t121);
  return s123;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h127, zf::S t128) {
  zf::P p129 = zf::Ctx::cat((*e.p1), h127);
  zf::S s130 = r11(c, p129, (*e.p0), t128);
  return s130;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h136, zf::S t137) {
  zf::P p138 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s139 = r16(c, p138, (*e.p0), (*e.p1), t137);
  return s139;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h143, zf::S t144) {
  zf::P p145 = zf::Ctx::cat((*e.p2), h143);
  zf::S s146 = r12(c, p145, (*e.p0), (*e.p1), t144);
  return s146;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h182, zf::S t183) {
  zf::P p184 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s185 = r19(c, p184, (*e.p0), (*e.p1), t183, e.m0);
  return s185;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h189, zf::S t190) {
  zf::P p191 = zf::Ctx::cat((*e.p2), h189);
  zf::S s192 = r17(c, p191, (*e.p0), (*e.p1), t190, e.m0);
  return s192;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h198, zf::S t199) {
  zf::P p200 = zf::Ctx::cat((*e.p2), c.consts[3]);
  zf::S s201 = r20(c, p200, (*e.p0), (*e.p1), t199);
  return s201;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h205, zf::S t206) {
  zf::P p207 = zf::Ctx::cat((*e.p2), h205);
  zf::S s208 = r18(c, p207, (*e.p0), (*e.p1), t206);
  return s208;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h223, zf::S t224) {
  zf::P p225 = zf::Ctx::cat((*e.p3), c.consts[3]);
  zf::S s226 = r22(c, p225, (*e.p0), (*e.p1), (*e.p2), t224, e.m0);
  return s226;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h230, zf::S t231) {
  zf::P p232 = zf::Ctx::cat((*e.p3), h230);
  zf::S s233 = r21(c, p232, (*e.p0), (*e.p1), (*e.p2), t231, e.m0);
  return s233;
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
  zf::S s72 = r8(c, a0, c.consts[2], c.consts[1]);
  zf::S s73 = c.uni(s72, zf::kEmpty);
  zf::S s74 = c.wrap(s73, c.consts[0]);
  zf::S s75 = c.wrap(s74, a0);
  return c.keep(s75);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0}, {&a0}, m)) return m;
  zf::S s76 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s77 = c.unwrap(b0, c.consts[4]);
  zf::S s78 = c.sub(s76, s77);
  zf::S s79 = r9(c, c.consts[0], a0, s78, b0);
  return c.keep(s79);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(15, {b0}, {&a0}, m)) return m;
  zf::S s80 = r10(c, c.consts[0], a0, b0);
  return c.keep(s80);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0}, {&a0}, m)) return m;
  zf::S s81 = r11(c, c.consts[0], a0, b0);
  return c.keep(s81);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {}, {&a0, &a1, &a2}, m)) return m;
  zf::S s82 = c.unwrap(c.lits[0], a2);
  zf::S s83 = r12(c, c.consts[0], a1, a0, s82);
  zf::S s84 = c.comp(s82, s82);
  zf::S s85 = c.inter(s83, s84);
  return c.keep(s85);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(18, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s86 = c.single(c.consts[3]);
  zf::S s87 = c.restrict_(b0, s86);
  const E9 e92 = E9{&a1, &a0, b1};
  zf::S s93 = c.iter_m(19, s87, {b1}, {&a0, &a1}, [&](const zf::P& h88, zf::S t89) -> zf::S { return f9(c, e92, h88, t89); });
  zf::S s94 = c.raff(b0, c.lits[1]);
  const E10 e99 = E10{&a1, &a0, b1};
  zf::S s100 = c.iter_m(20, s94, {b1}, {&a0, &a1}, [&](const zf::P& h95, zf::S t96) -> zf::S { return f10(c, e99, h95, t96); });
  zf::S s101 = c.uni(s93, s100);
  return c.keep(s101);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(21, {b0}, {&a0, &a1}, m)) return m;
  zf::S s102 = c.single(c.consts[3]);
  zf::S s103 = c.restrict_(b0, s102);
  const E11 e108 = E11{&a1, &a0};
  zf::S s109 = c.iter_m(22, s103, {}, {&a0, &a1}, [&](const zf::P& h104, zf::S t105) -> zf::S { return f11(c, e108, h104, t105); });
  zf::S s110 = c.raff(b0, c.lits[1]);
  const E12 e115 = E12{&a1, &a0};
  zf::S s116 = c.iter_m(23, s110, {}, {&a0, &a1}, [&](const zf::P& h111, zf::S t112) -> zf::S { return f12(c, e115, h111, t112); });
  zf::S s117 = c.uni(s109, s116);
  return c.keep(s117);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(24, {b0}, {&a0, &a1}, m)) return m;
  zf::S s118 = c.single(c.consts[3]);
  zf::S s119 = c.restrict_(b0, s118);
  const E13 e124 = E13{&a1, &a0};
  zf::S s125 = c.iter_m(25, s119, {}, {&a0, &a1}, [&](const zf::P& h120, zf::S t121) -> zf::S { return f13(c, e124, h120, t121); });
  zf::S s126 = c.raff(b0, c.lits[1]);
  const E14 e131 = E14{&a1, &a0};
  zf::S s132 = c.iter_m(26, s126, {}, {&a0, &a1}, [&](const zf::P& h127, zf::S t128) -> zf::S { return f14(c, e131, h127, t128); });
  zf::S s133 = c.uni(s125, s132);
  return c.keep(s133);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(27, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s134 = c.single(c.consts[3]);
  zf::S s135 = c.restrict_(b0, s134);
  const E15 e140 = E15{&a1, &a2, &a0};
  zf::S s141 = c.iter_m(28, s135, {}, {&a0, &a1, &a2}, [&](const zf::P& h136, zf::S t137) -> zf::S { return f15(c, e140, h136, t137); });
  zf::S s142 = c.raff(b0, c.lits[1]);
  const E16 e147 = E16{&a1, &a2, &a0};
  zf::S s148 = c.iter_m(29, s142, {}, {&a0, &a1, &a2}, [&](const zf::P& h143, zf::S t144) -> zf::S { return f16(c, e147, h143, t144); });
  zf::S s149 = c.uni(s141, s148);
  return c.keep(s149);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(30, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s150 = r8(c, a0, c.consts[4], c.consts[1]);
  zf::S s151 = c.uni(s150, b1);
  zf::S s152 = c.wrap(s151, a1);
  zf::S s153 = c.wrap(s152, a0);
  return c.keep(s153);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(31, {b0}, {&a0, &a1}, m)) return m;
  zf::S s154 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s155 = c.unwrap(b0, c.consts[5]);
  zf::S s156 = c.sub(s154, s155);
  zf::S s157 = r17(c, c.consts[0], a1, a0, s156, b0);
  return c.keep(s157);
}
static zf::S r15(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {&a0, &a1}, m)) return m;
  zf::S s158 = r18(c, c.consts[0], a1, a0, b0);
  return c.keep(s158);
}
static zf::S r16(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(33, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s159 = c.single(a0);
  zf::S s160 = c.wrap(s159, a1);
  zf::S s161 = c.single(a2);
  zf::S s162 = c.wrap(s161, a0);
  zf::S s163 = c.uni(s160, s162);
  zf::S s164 = c.unwrap(c.lits[2], a1);
  zf::S s165 = c.unwrap(s164, a0);
  zf::S s166 = c.unwrap(c.lits[2], a2);
  zf::S s167 = c.unwrap(s166, a0);
  zf::S s168 = c.comp(s165, s167);
  zf::S s169 = c.uni(s163, s168);
  zf::S s170 = c.unwrap(c.lits[3], a2);
  zf::S s171 = c.unwrap(s170, a0);
  zf::S s172 = c.comp(s165, s171);
  zf::S s173 = c.uni(s169, s172);
  zf::S s174 = c.unwrap(c.lits[3], a1);
  zf::S s175 = c.unwrap(s174, a0);
  zf::S s176 = c.comp(s175, s167);
  zf::S s177 = c.uni(s173, s176);
  zf::S s178 = c.comp(s175, s171);
  zf::S s179 = c.uni(s177, s178);
  return c.keep(s179);
}
static zf::S r17(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(34, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s180 = c.single(c.consts[3]);
  zf::S s181 = c.restrict_(b0, s180);
  const E17 e186 = E17{&a1, &a2, &a0, b1};
  zf::S s187 = c.iter_m(35, s181, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h182, zf::S t183) -> zf::S { return f17(c, e186, h182, t183); });
  zf::S s188 = c.raff(b0, c.lits[1]);
  const E18 e193 = E18{&a1, &a2, &a0, b1};
  zf::S s194 = c.iter_m(36, s188, {b1}, {&a0, &a1, &a2}, [&](const zf::P& h189, zf::S t190) -> zf::S { return f18(c, e193, h189, t190); });
  zf::S s195 = c.uni(s187, s194);
  return c.keep(s195);
}
static zf::S r18(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(37, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s196 = c.single(c.consts[3]);
  zf::S s197 = c.restrict_(b0, s196);
  const E19 e202 = E19{&a1, &a2, &a0};
  zf::S s203 = c.iter_m(38, s197, {}, {&a0, &a1, &a2}, [&](const zf::P& h198, zf::S t199) -> zf::S { return f19(c, e202, h198, t199); });
  zf::S s204 = c.raff(b0, c.lits[1]);
  const E20 e209 = E20{&a1, &a2, &a0};
  zf::S s210 = c.iter_m(39, s204, {}, {&a0, &a1, &a2}, [&](const zf::P& h205, zf::S t206) -> zf::S { return f20(c, e209, h205, t206); });
  zf::S s211 = c.uni(s203, s210);
  return c.keep(s211);
}
static zf::S r19(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(40, {b0, b1}, {&a0, &a1, &a2}, m)) return m;
  zf::S s212 = r8(c, a0, c.consts[5], c.consts[1]);
  zf::S s213 = c.uni(s212, b1);
  zf::P p214 = zf::Ctx::cat(a1, a2);
  zf::S s215 = c.wrap(s213, p214);
  zf::S s216 = c.wrap(s215, a0);
  return c.keep(s216);
}
static zf::S r20(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(41, {b0}, {&a0, &a1, &a2}, m)) return m;
  zf::S s217 = c.unwrap(c.lits[0], c.consts[1]);
  zf::S s218 = c.unwrap(b0, c.consts[1]);
  zf::S s219 = c.sub(s217, s218);
  zf::S s220 = r21(c, c.consts[0], a1, a2, a0, s219, b0);
  return c.keep(s220);
}
static zf::S r21(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(42, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s221 = c.single(c.consts[3]);
  zf::S s222 = c.restrict_(b0, s221);
  const E21 e227 = E21{&a1, &a2, &a3, &a0, b1};
  zf::S s228 = c.iter_m(43, s222, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h223, zf::S t224) -> zf::S { return f21(c, e227, h223, t224); });
  zf::S s229 = c.raff(b0, c.lits[1]);
  const E22 e234 = E22{&a1, &a2, &a3, &a0, b1};
  zf::S s235 = c.iter_m(44, s229, {b1}, {&a0, &a1, &a2, &a3}, [&](const zf::P& h230, zf::S t231) -> zf::S { return f22(c, e234, h230, t231); });
  zf::S s236 = c.uni(s228, s235);
  return c.keep(s236);
}
static zf::S r22(zf::Ctx& c, const zf::P& a0, const zf::P& a1, const zf::P& a2, const zf::P& a3, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(45, {b0, b1}, {&a0, &a1, &a2, &a3}, m)) return m;
  zf::S s237 = r8(c, a0, c.consts[1], c.consts[1]);
  zf::S s238 = c.uni(s237, b1);
  zf::P p239 = zf::Ctx::cat(a1, a2);
  zf::P p240 = zf::Ctx::cat(p239, a3);
  zf::S s241 = c.wrap(s238, p240);
  zf::S s242 = c.wrap(s241, a0);
  return c.keep(s242);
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
  {"41c012d8b5754c2e5afa", &p0::run, 6, 4, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
