// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target fibonacci-unrolled (bits dialect), transpiled from 03-fibonacci-unrolled.zippy; program key ca935ba311cf05acbf9b
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "ε"
//   c.consts[1] = "0"
//   c.consts[2] = "1"
//   c.mens[0]   = S"edges", 3 paths
// value: 6 paths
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
struct E10 { };
struct E11 { };
struct E12 { };
struct E13 { };
struct E14 { };
struct E15 { };
struct E16 { };
struct E17 { };
struct E18 { };
static zf::S r0(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1);
static zf::S r9(zf::Ctx& c, zf::S b0);
static zf::S r10(zf::Ctx& c, zf::S b0);
static zf::S r11(zf::Ctx& c, zf::S b0);
static zf::S r12(zf::Ctx& c, zf::S b0);
static zf::S r13(zf::Ctx& c, zf::S b0);
static zf::S r14(zf::Ctx& c, zf::S b0);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h19, zf::S t20);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h41, zf::S t42);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h50, zf::S t51);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h58, zf::S t59);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h67, zf::S t68);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h75, zf::S t76);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h86, zf::S t87);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h94, zf::S t95);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h101, zf::S t102);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h109, zf::S t110);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h116, zf::S t117);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h124, zf::S t125);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h131, zf::S t132);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h138, zf::S t139);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h145, zf::S t146);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h151, zf::S t152);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h11, zf::S t12) {
  zf::P p13 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s14 = r3(c, p13, t12, e.m0);
  return s14;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h19, zf::S t20) {
  zf::P p21 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s22 = r4(c, p21, t20, e.m0);
  return s22;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h33, zf::S t34) {
  zf::P p35 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s36 = r5(c, p35, t34, e.m0);
  return s36;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h41, zf::S t42) {
  zf::P p43 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s44 = r6(c, p43, t42, e.m0);
  return s44;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h50, zf::S t51) {
  zf::P p52 = zf::Ctx::cat((*e.p0), c.consts[1]);
  zf::S s53 = r5(c, p52, t51, e.m0);
  return s53;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h58, zf::S t59) {
  zf::P p60 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s61 = r7(c, p60, t59, e.m0);
  return s61;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h67, zf::S t68) {
  zf::P p69 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s70 = r8(c, p69, t68, e.m0);
  return s70;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h75, zf::S t76) {
  zf::P p77 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s78 = r7(c, p77, t76, e.m0);
  return s78;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h86, zf::S t87) {
  zf::P p88 = zf::Ctx::cat((*e.p0), c.consts[2]);
  zf::S s89 = r7(c, p88, t87, e.m0);
  return s89;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h94, zf::S t95) {
  zf::S s96 = r10(c, t95);
  return s96;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h101, zf::S t102) {
  zf::S s103 = r11(c, t102);
  return s103;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h109, zf::S t110) {
  zf::S s111 = r12(c, t110);
  return s111;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h116, zf::S t117) {
  zf::S s118 = r13(c, t117);
  return s118;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h124, zf::S t125) {
  zf::S s126 = r12(c, t125);
  return s126;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h131, zf::S t132) {
  return t132;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h138, zf::S t139) {
  zf::S s140 = r14(c, t139);
  return s140;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h145, zf::S t146) {
  return t146;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h151, zf::S t152) {
  return t152;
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
  const E1 e15 = E1{&a0, b1};
  zf::S s16 = c.iter_m(3, s10, {b1}, {&a0}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f1(c, e15, h11, t12); });
  zf::S s17 = c.single(c.consts[2]);
  zf::S s18 = c.restrict_(b0, s17);
  const E2 e23 = E2{&a0, b1};
  zf::S s24 = c.iter_m(4, s18, {b1}, {&a0}, [&](const zf::P& h19, zf::S t20) -> zf::S { return f2(c, e23, h19, t20); });
  zf::S s25 = c.uni(s16, s24);
  return c.keep(s25);
}
static zf::S r2s(zf::Ctx& c, zf::S b0, zf::S b1, zf::S b2) {
  zf::Frame fr(c);
  zf::S m; if (c.look(5, {b0, b1, b2}, {}, m)) return m;
  if (!c.eq(b0, b0)) return c.keep(r0(c, b0, b1, b2));
  zf::S s26 = r1(c, c.consts[0], b2, b0);
  zf::S s27 = c.sub(s26, b1);
  zf::S s28 = c.uni(b1, s27);
  if (!c.eq(s28, b1)) return c.keep(r0(c, b0, b1, b2));
  zf::S s29 = r1(c, c.consts[0], b2, b0);
  zf::S s30 = c.sub(s29, b1);
  if (!c.eq(s30, b2)) return c.keep(r0(c, b0, b1, b2));
  return c.keep(b1);
}
static zf::S r3(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(6, {b0, b1}, {&a0}, m)) return m;
  zf::S s31 = c.single(c.consts[1]);
  zf::S s32 = c.restrict_(b0, s31);
  const E3 e37 = E3{&a0, b1};
  zf::S s38 = c.iter_m(7, s32, {b1}, {&a0}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f3(c, e37, h33, t34); });
  zf::S s39 = c.single(c.consts[2]);
  zf::S s40 = c.restrict_(b0, s39);
  const E4 e45 = E4{&a0, b1};
  zf::S s46 = c.iter_m(8, s40, {b1}, {&a0}, [&](const zf::P& h41, zf::S t42) -> zf::S { return f4(c, e45, h41, t42); });
  zf::S s47 = c.uni(s38, s46);
  return c.keep(s47);
}
static zf::S r4(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(9, {b0, b1}, {&a0}, m)) return m;
  zf::S s48 = c.single(c.consts[1]);
  zf::S s49 = c.restrict_(b0, s48);
  const E5 e54 = E5{&a0, b1};
  zf::S s55 = c.iter_m(10, s49, {b1}, {&a0}, [&](const zf::P& h50, zf::S t51) -> zf::S { return f5(c, e54, h50, t51); });
  zf::S s56 = c.single(c.consts[2]);
  zf::S s57 = c.restrict_(b0, s56);
  const E6 e62 = E6{&a0, b1};
  zf::S s63 = c.iter_m(11, s57, {b1}, {&a0}, [&](const zf::P& h58, zf::S t59) -> zf::S { return f6(c, e62, h58, t59); });
  zf::S s64 = c.uni(s55, s63);
  return c.keep(s64);
}
static zf::S r5(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(12, {b0, b1}, {&a0}, m)) return m;
  zf::S s65 = c.single(c.consts[2]);
  zf::S s66 = c.restrict_(b0, s65);
  const E7 e71 = E7{&a0, b1};
  zf::S s72 = c.iter_m(13, s66, {b1}, {&a0}, [&](const zf::P& h67, zf::S t68) -> zf::S { return f7(c, e71, h67, t68); });
  return c.keep(s72);
}
static zf::S r6(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(14, {b0, b1}, {&a0}, m)) return m;
  zf::S s73 = c.single(c.consts[2]);
  zf::S s74 = c.restrict_(b0, s73);
  const E8 e79 = E8{&a0, b1};
  zf::S s80 = c.iter_m(15, s74, {b1}, {&a0}, [&](const zf::P& h75, zf::S t76) -> zf::S { return f8(c, e79, h75, t76); });
  return c.keep(s80);
}
static zf::S r7(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(16, {b0, b1}, {&a0}, m)) return m;
  zf::S s81 = c.restrict_(b1, b0);
  zf::S s82 = r9(c, s81);
  zf::S s83 = c.wrap(s82, a0);
  return c.keep(s83);
}
static zf::S r8(zf::Ctx& c, const zf::P& a0, zf::S b0, zf::S b1) {
  zf::Frame fr(c);
  zf::S m; if (c.look(17, {b0, b1}, {&a0}, m)) return m;
  zf::S s84 = c.single(c.consts[2]);
  zf::S s85 = c.restrict_(b0, s84);
  const E9 e90 = E9{&a0, b1};
  zf::S s91 = c.iter_m(18, s85, {b1}, {&a0}, [&](const zf::P& h86, zf::S t87) -> zf::S { return f9(c, e90, h86, t87); });
  return c.keep(s91);
}
static zf::S r9(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(19, {b0}, {}, m)) return m;
  zf::S s92 = c.single(c.consts[1]);
  zf::S s93 = c.restrict_(b0, s92);
  const E10 e97 = E10{};
  zf::S s98 = c.iter_m(20, s93, {}, {}, [&](const zf::P& h94, zf::S t95) -> zf::S { return f10(c, e97, h94, t95); });
  zf::S s99 = c.single(c.consts[2]);
  zf::S s100 = c.restrict_(b0, s99);
  const E11 e104 = E11{};
  zf::S s105 = c.iter_m(21, s100, {}, {}, [&](const zf::P& h101, zf::S t102) -> zf::S { return f11(c, e104, h101, t102); });
  zf::S s106 = c.uni(s98, s105);
  return c.keep(s106);
}
static zf::S r10(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(22, {b0}, {}, m)) return m;
  zf::S s107 = c.single(c.consts[1]);
  zf::S s108 = c.restrict_(b0, s107);
  const E12 e112 = E12{};
  zf::S s113 = c.iter_m(23, s108, {}, {}, [&](const zf::P& h109, zf::S t110) -> zf::S { return f12(c, e112, h109, t110); });
  zf::S s114 = c.single(c.consts[2]);
  zf::S s115 = c.restrict_(b0, s114);
  const E13 e119 = E13{};
  zf::S s120 = c.iter_m(24, s115, {}, {}, [&](const zf::P& h116, zf::S t117) -> zf::S { return f13(c, e119, h116, t117); });
  zf::S s121 = c.uni(s113, s120);
  return c.keep(s121);
}
static zf::S r11(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(25, {b0}, {}, m)) return m;
  zf::S s122 = c.single(c.consts[1]);
  zf::S s123 = c.restrict_(b0, s122);
  const E14 e127 = E14{};
  zf::S s128 = c.iter_m(26, s123, {}, {}, [&](const zf::P& h124, zf::S t125) -> zf::S { return f14(c, e127, h124, t125); });
  zf::S s129 = c.single(c.consts[2]);
  zf::S s130 = c.restrict_(b0, s129);
  const E15 e133 = E15{};
  zf::S s134 = c.iter_m(27, s130, {}, {}, [&](const zf::P& h131, zf::S t132) -> zf::S { return f15(c, e133, h131, t132); });
  zf::S s135 = c.uni(s128, s134);
  return c.keep(s135);
}
static zf::S r12(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(28, {b0}, {}, m)) return m;
  zf::S s136 = c.single(c.consts[2]);
  zf::S s137 = c.restrict_(b0, s136);
  const E16 e141 = E16{};
  zf::S s142 = c.iter_m(29, s137, {}, {}, [&](const zf::P& h138, zf::S t139) -> zf::S { return f16(c, e141, h138, t139); });
  return c.keep(s142);
}
static zf::S r13(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(30, {b0}, {}, m)) return m;
  zf::S s143 = c.single(c.consts[2]);
  zf::S s144 = c.restrict_(b0, s143);
  const E17 e147 = E17{};
  zf::S s148 = c.iter_m(31, s144, {}, {}, [&](const zf::P& h145, zf::S t146) -> zf::S { return f17(c, e147, h145, t146); });
  return c.keep(s148);
}
static zf::S r14(zf::Ctx& c, zf::S b0) {
  zf::Frame fr(c);
  zf::S m; if (c.look(32, {b0}, {}, m)) return m;
  zf::S s149 = c.single(c.consts[2]);
  zf::S s150 = c.restrict_(b0, s149);
  const E18 e153 = E18{};
  zf::S s154 = c.iter_m(33, s150, {}, {}, [&](const zf::P& h151, zf::S t152) -> zf::S { return f18(c, e153, h151, t152); });
  return c.keep(s154);
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = r0(c, c.mens[0], c.mens[0], c.mens[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"ca935ba311cf05acbf9b", &p0::run, 3, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
