// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(cstring) (symbols dialect), transpiled from 12-bytes-to-symbols-of-cstring.zippy; program key ebd70a319c5ccb829a24
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = ""
//   c.consts[1] = "43.65.6c.6c.00"
//   c.consts[2] = "00"
//   c.lits[0]   = a literal, 1 paths
//   c.lits[1]   = a literal, 6 paths
//   c.lits[2]   = a literal, 7 paths
//   c.lits[3]   = a literal, 6 paths
//   c.mens[0]   = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { const zf::P* p0; zf::S m0; };
struct E2 { const zf::P* p0; zf::S m0; };
struct E3 { const zf::P* p0; };
struct E4 { const zf::P* p0; };
struct E5 { const zf::P* p0; zf::S m0; };
struct E6 { const zf::P* p0; zf::S m0; };
struct E7 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E8 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E9 { const zf::P* p0; const zf::P* p1; };
struct E10 { const zf::P* p0; const zf::P* p1; };
struct E11 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E12 { const zf::P* p0; const zf::P* p1; zf::S m0; };
struct E13 { const zf::P* p0; const zf::P* p1; };
struct E14 { const zf::P* p0; const zf::P* p1; };
static zf::S r0(zf::Ctx& c, zf::S b0);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r8(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r9(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1);
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1);
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h61, zf::S t62);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h68, zf::S t69);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h77, zf::S t78);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h84, zf::S t85);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h93, zf::S t94);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h100, zf::S t101);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h157, zf::S t158);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h164, zf::S t165);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h10, zf::S t11) {
  zf::P p12 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s13 = r4(c, p12, t11, e.m0);
  return s13;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h17, zf::S t18) {
  zf::P p19 = zf::Ctx::cat((*e.p0), h17);
  zf::S s20 = r1(c, p19, t18, e.m0);
  return s20;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h26, zf::S t27) {
  zf::P p28 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s29 = r5(c, p28, t27);
  return s29;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), h33);
  zf::S s36 = r2(c, p35, t34);
  return s36;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h42, zf::S t43) {
  zf::P p44 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s45 = r6(c, p44, t43, e.m0);
  return s45;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h49, zf::S t50) {
  zf::P p51 = zf::Ctx::cat((*e.p0), h49);
  zf::S s52 = r3(c, p51, t50, e.m0);
  return s52;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h61, zf::S t62) {
  zf::P p63 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s64 = r10(c, p63, (*e.p0), t62, e.m0);
  return s64;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h68, zf::S t69) {
  zf::P p70 = zf::Ctx::cat((*e.p1), h68);
  zf::S s71 = r7(c, p70, (*e.p0), t69, e.m0);
  return s71;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h77, zf::S t78) {
  zf::P p79 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s80 = r11(c, p79, (*e.p0), t78);
  return s80;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h84, zf::S t85) {
  zf::P p86 = zf::Ctx::cat((*e.p1), h84);
  zf::S s87 = r8(c, p86, (*e.p0), t85);
  return s87;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h93, zf::S t94) {
  zf::P p95 = zf::Ctx::cat((*e.p1), c.consts[2]);
  zf::S s96 = r12(c, p95, (*e.p0), t94, e.m0);
  return s96;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h100, zf::S t101) {
  zf::P p102 = zf::Ctx::cat((*e.p1), h100);
  zf::S s103 = r9(c, p102, (*e.p0), t101, e.m0);
  return s103;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h157, zf::S t158) {
  zf::P p159 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::S s160 = c.single(p159);
  return s160;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h164, zf::S t165) {
  zf::S s166 = r14(c, (*e.p0), (*e.p1), t165);
  return s166;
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
  zf::S s56 = r7(c, c.consts[0], a0, b0, b1);
  return c.keep(s56);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {b0}, {&a0}, m)) return m;
  zf::S s57 = r8(c, c.consts[0], a0, b0);
  return c.keep(s57);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(13, {b0, b1}, {&a0}, m)) return m;
  zf::S s58 = r9(c, c.consts[0], a0, b0, b1);
  return c.keep(s58);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s59 = c.single(c.consts[2]);
  zf::S s60 = c.restrict_(b0, s59);
  const E7 e65 = E7{&a1, &a0, b1};
  zf::S s66 = c.iter_m(15, s60, {b1}, {&a0, &a1}, [&](const zf::P& h61, zf::S t62) -> zf::S { return f7(c, e65, h61, t62); });
  zf::S s67 = c.raff(b0, c.lits[0]);
  const E8 e72 = E8{&a1, &a0, b1};
  zf::S s73 = c.iter_m(16, s67, {b1}, {&a0, &a1}, [&](const zf::P& h68, zf::S t69) -> zf::S { return f8(c, e72, h68, t69); });
  zf::S s74 = c.uni(s66, s73);
  return c.keep(s74);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0}, {&a0, &a1}, m)) return m;
  zf::S s75 = c.single(c.consts[2]);
  zf::S s76 = c.restrict_(b0, s75);
  const E9 e81 = E9{&a1, &a0};
  zf::S s82 = c.iter_m(18, s76, {}, {&a0, &a1}, [&](const zf::P& h77, zf::S t78) -> zf::S { return f9(c, e81, h77, t78); });
  zf::S s83 = c.raff(b0, c.lits[0]);
  const E10 e88 = E10{&a1, &a0};
  zf::S s89 = c.iter_m(19, s83, {}, {&a0, &a1}, [&](const zf::P& h84, zf::S t85) -> zf::S { return f10(c, e88, h84, t85); });
  zf::S s90 = c.uni(s82, s89);
  return c.keep(s90);
}
static zf::S r9(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(20, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s91 = c.single(c.consts[2]);
  zf::S s92 = c.restrict_(b0, s91);
  const E11 e97 = E11{&a1, &a0, b1};
  zf::S s98 = c.iter_m(21, s92, {b1}, {&a0, &a1}, [&](const zf::P& h93, zf::S t94) -> zf::S { return f11(c, e97, h93, t94); });
  zf::S s99 = c.raff(b0, c.lits[0]);
  const E12 e104 = E12{&a1, &a0, b1};
  zf::S s105 = c.iter_m(22, s99, {b1}, {&a0, &a1}, [&](const zf::P& h100, zf::S t101) -> zf::S { return f12(c, e104, h100, t101); });
  zf::S s106 = c.uni(s98, s105);
  return c.keep(s106);
}
static zf::S r10(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(23, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s107 = r13(c, a1, a0);
  zf::S s108 = c.unwrap(b1, c.consts[1]);
  zf::S s109 = c.inter(s107, s108);
  zf::S s110 = c.range(s109, 2, 3);
  zf::S s111 = r14(c, a1, a0, s110);
  zf::S s112 = r13(c, a1, a0);
  zf::S s113 = c.inter(s112, s108);
  zf::S s114 = c.range(s113, 3, 4);
  zf::S s115 = r14(c, a1, a0, s114);
  zf::S s116 = c.sub(s111, s115);
  return c.keep(s116);
}
static zf::S r11(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(24, {b0}, {&a0, &a1}, m)) return m;
  zf::S s117 = r13(c, a1, a0);
  return c.keep(s117);
}
static zf::S r12(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(25, {b0, b1}, {&a0, &a1}, m)) return m;
  zf::S s118 = r13(c, a1, a0);
  zf::S s119 = c.unwrap(b1, c.consts[1]);
  zf::S s120 = c.inter(s118, s119);
  zf::S s121 = c.range(s120, 3, 4);
  zf::S s122 = r14(c, a1, a0, s121);
  zf::S s123 = r13(c, a1, a0);
  zf::S s124 = c.inter(s123, s119);
  zf::S s125 = c.range(s124, 4, 5);
  zf::S s126 = r14(c, a1, a0, s125);
  zf::S s127 = c.sub(s122, s126);
  return c.keep(s127);
}
static zf::S r13(zf::Ctx& c, const zf::P& a0, const zf::P& a1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(26, {}, {&a0, &a1}, m)) return m;
  zf::S s128 = c.unwrap(c.lits[1], a0);
  zf::S s129 = c.unwrap(c.lits[1], a1);
  zf::S s130 = c.comp(s128, s129);
  zf::S s131 = c.unwrap(c.lits[2], a1);
  zf::S s132 = c.comp(s128, s131);
  zf::S s133 = c.uni(s130, s132);
  zf::S s134 = c.unwrap(c.lits[3], a1);
  zf::S s135 = c.comp(s128, s134);
  zf::S s136 = c.uni(s133, s135);
  zf::S s137 = c.unwrap(c.lits[2], a0);
  zf::S s138 = c.comp(s137, s129);
  zf::S s139 = c.uni(s136, s138);
  zf::S s140 = c.comp(s137, s131);
  zf::S s141 = c.uni(s139, s140);
  zf::S s142 = c.comp(s137, s134);
  zf::S s143 = c.uni(s141, s142);
  zf::S s144 = c.unwrap(c.lits[3], a0);
  zf::S s145 = c.comp(s144, s129);
  zf::S s146 = c.uni(s143, s145);
  zf::S s147 = c.comp(s144, s131);
  zf::S s148 = c.uni(s146, s147);
  zf::S s149 = c.comp(s144, s134);
  zf::S s150 = c.uni(s148, s149);
  zf::S s151 = c.single(a0);
  zf::S s152 = c.single(a1);
  zf::S s153 = c.comp(s151, s152);
  zf::S s154 = c.sub(s150, s153);
  return c.keep(s154);
}
static zf::S r14(zf::Ctx& c, const zf::P& a0, const zf::P& a1, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(27, {b0}, {&a0, &a1}, m)) return m;
  zf::S s155 = c.single(c.consts[2]);
  zf::S s156 = c.restrict_(b0, s155);
  const E13 e161 = E13{&a0, &a1};
  zf::S s162 = c.iter_m(28, s156, {}, {&a0, &a1}, [&](const zf::P& h157, zf::S t158) -> zf::S { return f13(c, e161, h157, t158); });
  zf::S s163 = c.raff(b0, c.lits[0]);
  const E14 e167 = E14{&a0, &a1};
  zf::S s168 = c.iter_m(29, s163, {}, {&a0, &a1}, [&](const zf::P& h164, zf::S t165) -> zf::S { return f14(c, e167, h164, t165); });
  zf::S s169 = c.uni(s162, s168);
  return c.keep(s169);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"ebd70a319c5ccb829a24", &p0::run, 3, 4, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
