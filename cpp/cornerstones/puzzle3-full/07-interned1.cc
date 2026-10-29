// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned1 (bytes dialect), transpiled from 07-interned1.zippy; program key c7de2cae19b866a63cde
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "04.00.01.02"
//   c.consts[1] = "04"
//   c.consts[2] = "04.03"
//   c.consts[3] = "05"
//   c.consts[4] = "06"
//   c.consts[5] = "07"
//   c.consts[6] = "05.03"
//   c.consts[7] = "06.03"
//   c.consts[8] = "07.03"
//   c.consts[9] = "04.06"
//   c.consts[10] = "04.05"
//   c.consts[11] = "05.07"
//   c.consts[12] = "05.04"
//   c.consts[13] = "06.04"
//   c.consts[14] = "06.07"
//   c.consts[15] = "07.05"
//   c.consts[16] = "07.06"
//   c.lits[0]   = a literal, 2 paths
//   c.lits[1]   = a literal, 2 paths
//   c.lits[2]   = a literal, 2 paths
//   c.lits[3]   = a literal, 2 paths
//   c.lits[4]   = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { };
struct E3 { const zf::P* p0; };
struct E4 { const zf::P* p0; const zf::P* p1; };
struct E5 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E6 { };
struct E7 { const zf::P* p0; };
struct E8 { const zf::P* p0; const zf::P* p1; };
struct E9 { };
struct E10 { const zf::P* p0; };
struct E11 { const zf::P* p0; const zf::P* p1; };
struct E12 { };
struct E13 { const zf::P* p0; };
struct E14 { const zf::P* p0; const zf::P* p1; };
struct E15 { };
struct E16 { const zf::P* p0; };
struct E17 { const zf::P* p0; const zf::P* p1; };
struct E18 { const zf::P* p0; };
struct E19 { };
struct E20 { const zf::P* p0; };
struct E21 { };
struct E22 { const zf::P* p0; zf::S m0; };
struct E23 { const zf::P* p0; };
struct E24 { };
struct E25 { const zf::P* p0; };
struct E26 { };
struct E27 { zf::S m0; };
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h22, zf::S t23);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h20, zf::S t21);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h18, zf::S t19);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h48, zf::S t49);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h46, zf::S t47);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h44, zf::S t45);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h75, zf::S t76);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h73, zf::S t74);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h71, zf::S t72);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h102, zf::S t103);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h100, zf::S t101);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h98, zf::S t99);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h151, zf::S t152);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h149, zf::S t150);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h147, zf::S t148);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h165, zf::S t166);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h122, zf::S t123);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h203, zf::S t204);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h201, zf::S t202);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h199, zf::S t200);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h219, zf::S t220);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h174, zf::S t175);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h9, zf::S t10);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4);
static zf::S f1(zf::Ctx& c, const E1& e, zf::S x2);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h22, zf::S t23) {
  zf::S s24 = c.single(c.consts[2]);
  zf::S s25 = c.single((*e.p0));
  zf::S s26 = c.wrap(s25, c.consts[3]);
  zf::S s27 = c.uni(s24, s26);
  zf::S s28 = c.single((*e.p1));
  zf::S s29 = c.wrap(s28, c.consts[4]);
  zf::S s30 = c.uni(s27, s29);
  zf::S s31 = c.single(h22);
  zf::S s32 = c.wrap(s31, c.consts[5]);
  zf::S s33 = c.uni(s30, s32);
  return s33;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h20, zf::S t21) {
  const E8 e34 = E8{&(*e.p0), &h20};
  zf::S s35 = c.iter_m(7, t21, {}, {&(*e.p0), &h20}, [&](const zf::P& h22, zf::S t23) -> zf::S { return f8(c, e34, h22, t23); });
  return s35;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h18, zf::S t19) {
  const E7 e36 = E7{&h18};
  zf::S s37 = c.iter_m(6, t19, {}, {&h18}, [&](const zf::P& h20, zf::S t21) -> zf::S { return f7(c, e36, h20, t21); });
  return s37;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h48, zf::S t49) {
  zf::S s50 = c.single(c.consts[6]);
  zf::S s51 = c.single((*e.p0));
  zf::S s52 = c.wrap(s51, c.consts[1]);
  zf::S s53 = c.uni(s50, s52);
  zf::S s54 = c.single((*e.p1));
  zf::S s55 = c.wrap(s54, c.consts[4]);
  zf::S s56 = c.uni(s53, s55);
  zf::S s57 = c.single(h48);
  zf::S s58 = c.wrap(s57, c.consts[5]);
  zf::S s59 = c.uni(s56, s58);
  return s59;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h46, zf::S t47) {
  const E11 e60 = E11{&(*e.p0), &h46};
  zf::S s61 = c.iter_m(10, t47, {}, {&(*e.p0), &h46}, [&](const zf::P& h48, zf::S t49) -> zf::S { return f11(c, e60, h48, t49); });
  return s61;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h44, zf::S t45) {
  const E10 e62 = E10{&h44};
  zf::S s63 = c.iter_m(9, t45, {}, {&h44}, [&](const zf::P& h46, zf::S t47) -> zf::S { return f10(c, e62, h46, t47); });
  return s63;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h75, zf::S t76) {
  zf::S s77 = c.single(c.consts[7]);
  zf::S s78 = c.single((*e.p0));
  zf::S s79 = c.wrap(s78, c.consts[1]);
  zf::S s80 = c.uni(s77, s79);
  zf::S s81 = c.single((*e.p1));
  zf::S s82 = c.wrap(s81, c.consts[3]);
  zf::S s83 = c.uni(s80, s82);
  zf::S s84 = c.single(h75);
  zf::S s85 = c.wrap(s84, c.consts[5]);
  zf::S s86 = c.uni(s83, s85);
  return s86;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h73, zf::S t74) {
  const E14 e87 = E14{&(*e.p0), &h73};
  zf::S s88 = c.iter_m(13, t74, {}, {&(*e.p0), &h73}, [&](const zf::P& h75, zf::S t76) -> zf::S { return f14(c, e87, h75, t76); });
  return s88;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h71, zf::S t72) {
  const E13 e89 = E13{&h71};
  zf::S s90 = c.iter_m(12, t72, {}, {&h71}, [&](const zf::P& h73, zf::S t74) -> zf::S { return f13(c, e89, h73, t74); });
  return s90;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h102, zf::S t103) {
  zf::S s104 = c.single(c.consts[8]);
  zf::S s105 = c.single((*e.p1));
  zf::S s106 = c.wrap(s105, c.consts[1]);
  zf::S s107 = c.uni(s104, s106);
  zf::S s108 = c.single((*e.p0));
  zf::S s109 = c.wrap(s108, c.consts[3]);
  zf::S s110 = c.uni(s107, s109);
  zf::S s111 = c.single(h102);
  zf::S s112 = c.wrap(s111, c.consts[4]);
  zf::S s113 = c.uni(s110, s112);
  return s113;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h100, zf::S t101) {
  const E17 e114 = E17{&h100, &(*e.p0)};
  zf::S s115 = c.iter_m(16, t101, {}, {&(*e.p0), &h100}, [&](const zf::P& h102, zf::S t103) -> zf::S { return f17(c, e114, h102, t103); });
  return s115;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h98, zf::S t99) {
  const E16 e116 = E16{&h98};
  zf::S s117 = c.iter_m(15, t99, {}, {&h98}, [&](const zf::P& h100, zf::S t101) -> zf::S { return f16(c, e116, h100, t101); });
  return s117;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h151, zf::S t152) {
  zf::S s153 = c.single(h151);
  return s153;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h149, zf::S t150) {
  const E21 e154 = E21{};
  zf::S s155 = c.iter_m(20, t150, {}, {}, [&](const zf::P& h151, zf::S t152) -> zf::S { return f21(c, e154, h151, t152); });
  zf::S s156 = c.raff(c.lits[4], s155);
  zf::S s157 = c.uni(s156, t150);
  zf::P p158 = zf::Ctx::cat((*e.p0), h149);
  zf::S s159 = c.wrap(s157, p158);
  return s159;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h147, zf::S t148) {
  const E20 e160 = E20{&h147};
  zf::S s161 = c.iter_m(19, t148, {}, {&h147}, [&](const zf::P& h149, zf::S t150) -> zf::S { return f20(c, e160, h149, t150); });
  return s161;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h165, zf::S t166) {
  zf::S s167 = c.unwrap(t166, (*e.p0));
  zf::S s168 = c.wrap(s167, h165);
  zf::S s169 = c.comp(s168, e.m0);
  return s169;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h122, zf::S t123) {
  zf::S s124 = c.single(c.consts[9]);
  zf::S s125 = c.comp(s124, c.lits[0]);
  zf::S s126 = c.single(c.consts[10]);
  zf::S s127 = c.comp(s126, c.lits[1]);
  zf::S s128 = c.uni(s125, s127);
  zf::S s129 = c.single(c.consts[11]);
  zf::S s130 = c.comp(s129, c.lits[2]);
  zf::S s131 = c.uni(s128, s130);
  zf::S s132 = c.single(c.consts[12]);
  zf::S s133 = c.comp(s132, c.lits[1]);
  zf::S s134 = c.uni(s131, s133);
  zf::S s135 = c.single(c.consts[13]);
  zf::S s136 = c.comp(s135, c.lits[0]);
  zf::S s137 = c.uni(s134, s136);
  zf::S s138 = c.single(c.consts[14]);
  zf::S s139 = c.comp(s138, c.lits[3]);
  zf::S s140 = c.uni(s137, s139);
  zf::S s141 = c.single(c.consts[15]);
  zf::S s142 = c.comp(s141, c.lits[2]);
  zf::S s143 = c.uni(s140, s142);
  zf::S s144 = c.single(c.consts[16]);
  zf::S s145 = c.comp(s144, c.lits[3]);
  zf::S s146 = c.uni(s143, s145);
  const E19 e162 = E19{};
  zf::S s163 = c.iter_m(18, s146, {}, {}, [&](const zf::P& h147, zf::S t148) -> zf::S { return f19(c, e162, h147, t148); });
  zf::S s164 = c.unwrap(s163, (*e.p0));
  const E22 e170 = E22{&h122, t123};
  zf::S s171 = c.iter_m(21, s164, {t123}, {&h122}, [&](const zf::P& h165, zf::S t166) -> zf::S { return f22(c, e170, h165, t166); });
  return s171;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h203, zf::S t204) {
  zf::S s205 = c.single(h203);
  return s205;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h201, zf::S t202) {
  const E26 e206 = E26{};
  zf::S s207 = c.iter_m(25, t202, {}, {}, [&](const zf::P& h203, zf::S t204) -> zf::S { return f26(c, e206, h203, t204); });
  zf::S s208 = c.raff(c.lits[4], s207);
  zf::S s209 = c.uni(s208, t202);
  zf::P p210 = zf::Ctx::cat((*e.p0), h201);
  zf::S s211 = c.wrap(s209, p210);
  return s211;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h199, zf::S t200) {
  const E25 e212 = E25{&h199};
  zf::S s213 = c.iter_m(24, t200, {}, {&h199}, [&](const zf::P& h201, zf::S t202) -> zf::S { return f25(c, e212, h201, t202); });
  return s213;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h219, zf::S t220) {
  zf::S s221 = c.single(h219);
  zf::S s222 = c.single(c.consts[1]);
  zf::S s223 = c.inter(s221, s222);
  zf::S s224 = c.unwrap(e.m0, c.consts[3]);
  zf::S s225 = c.unwrap(e.m0, c.consts[4]);
  zf::S s226 = c.comp(s224, s225);
  zf::S s227 = c.unwrap(e.m0, c.consts[5]);
  zf::S s228 = c.comp(s226, s227);
  zf::S s229 = c.comp(s223, s228);
  zf::S s230 = c.single(c.consts[3]);
  zf::S s231 = c.inter(s221, s230);
  zf::S s232 = c.unwrap(e.m0, c.consts[1]);
  zf::S s233 = c.comp(s232, s225);
  zf::S s234 = c.comp(s233, s227);
  zf::S s235 = c.comp(s231, s234);
  zf::S s236 = c.uni(s229, s235);
  zf::S s237 = c.single(c.consts[4]);
  zf::S s238 = c.inter(s221, s237);
  zf::S s239 = c.comp(s232, s224);
  zf::S s240 = c.comp(s239, s227);
  zf::S s241 = c.comp(s238, s240);
  zf::S s242 = c.uni(s236, s241);
  zf::S s243 = c.single(c.consts[5]);
  zf::S s244 = c.inter(s221, s243);
  zf::S s245 = c.comp(s239, s225);
  zf::S s246 = c.comp(s244, s245);
  zf::S s247 = c.uni(s242, s246);
  return s247;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h174, zf::S t175) {
  zf::S s176 = c.single(c.consts[9]);
  zf::S s177 = c.comp(s176, c.lits[0]);
  zf::S s178 = c.single(c.consts[10]);
  zf::S s179 = c.comp(s178, c.lits[1]);
  zf::S s180 = c.uni(s177, s179);
  zf::S s181 = c.single(c.consts[11]);
  zf::S s182 = c.comp(s181, c.lits[2]);
  zf::S s183 = c.uni(s180, s182);
  zf::S s184 = c.single(c.consts[12]);
  zf::S s185 = c.comp(s184, c.lits[1]);
  zf::S s186 = c.uni(s183, s185);
  zf::S s187 = c.single(c.consts[13]);
  zf::S s188 = c.comp(s187, c.lits[0]);
  zf::S s189 = c.uni(s186, s188);
  zf::S s190 = c.single(c.consts[14]);
  zf::S s191 = c.comp(s190, c.lits[3]);
  zf::S s192 = c.uni(s189, s191);
  zf::S s193 = c.single(c.consts[15]);
  zf::S s194 = c.comp(s193, c.lits[2]);
  zf::S s195 = c.uni(s192, s194);
  zf::S s196 = c.single(c.consts[16]);
  zf::S s197 = c.comp(s196, c.lits[3]);
  zf::S s198 = c.uni(s195, s197);
  const E24 e214 = E24{};
  zf::S s215 = c.iter_m(23, s198, {}, {}, [&](const zf::P& h199, zf::S t200) -> zf::S { return f24(c, e214, h199, t200); });
  zf::P p216 = zf::Ctx::cat((*e.p0), h174);
  zf::P p217 = zf::Ctx::cat(p216, (*e.p0));
  zf::S s218 = c.unwrap(s215, p217);
  const E27 e248 = E27{t175};
  zf::S s249 = c.iter_m(26, s218, {t175}, {}, [&](const zf::P& h219, zf::S t220) -> zf::S { return f27(c, e248, h219, t220); });
  return s249;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h9, zf::S t10) {
  zf::S s11 = c.single((*e.p2));
  zf::S s12 = c.single(c.consts[1]);
  zf::S s13 = c.inter(s11, s12);
  zf::S s14 = c.tails_union(s13);
  zf::P p15 = zf::Ctx::cat((*e.p0), (*e.p1));
  zf::P p16 = zf::Ctx::cat(p15, h9);
  zf::S s17 = c.single(p16);
  const E6 e38 = E6{};
  zf::S s39 = c.iter_m(5, s17, {}, {}, [&](const zf::P& h18, zf::S t19) -> zf::S { return f6(c, e38, h18, t19); });
  zf::S s40 = c.comp(s14, s39);
  zf::S s41 = c.single(c.consts[3]);
  zf::S s42 = c.inter(s11, s41);
  zf::S s43 = c.tails_union(s42);
  const E9 e64 = E9{};
  zf::S s65 = c.iter_m(8, s17, {}, {}, [&](const zf::P& h44, zf::S t45) -> zf::S { return f9(c, e64, h44, t45); });
  zf::S s66 = c.comp(s43, s65);
  zf::S s67 = c.uni(s40, s66);
  zf::S s68 = c.single(c.consts[4]);
  zf::S s69 = c.inter(s11, s68);
  zf::S s70 = c.tails_union(s69);
  const E12 e91 = E12{};
  zf::S s92 = c.iter_m(11, s17, {}, {}, [&](const zf::P& h71, zf::S t72) -> zf::S { return f12(c, e91, h71, t72); });
  zf::S s93 = c.comp(s70, s92);
  zf::S s94 = c.uni(s67, s93);
  zf::S s95 = c.single(c.consts[5]);
  zf::S s96 = c.inter(s11, s95);
  zf::S s97 = c.tails_union(s96);
  const E15 e118 = E15{};
  zf::S s119 = c.iter_m(14, s17, {}, {}, [&](const zf::P& h98, zf::S t99) -> zf::S { return f15(c, e118, h98, t99); });
  zf::S s120 = c.comp(s97, s119);
  zf::S s121 = c.uni(s94, s120);
  const E18 e172 = E18{&(*e.p2)};
  zf::S s173 = c.iter_m(17, s121, {}, {&(*e.p2)}, [&](const zf::P& h122, zf::S t123) -> zf::S { return f18(c, e172, h122, t123); });
  const E23 e250 = E23{&(*e.p2)};
  zf::S s251 = c.iter_m(22, s173, {}, {&(*e.p2)}, [&](const zf::P& h174, zf::S t175) -> zf::S { return f23(c, e250, h174, t175); });
  return s251;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8) {
  const E5 e252 = E5{&(*e.p0), &h7, &(*e.p1)};
  zf::S s253 = c.iter_m(4, t8, {}, {&(*e.p0), &(*e.p1), &h7}, [&](const zf::P& h9, zf::S t10) -> zf::S { return f5(c, e252, h9, t10); });
  return s253;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6) {
  const E4 e254 = E4{&h5, &(*e.p0)};
  zf::S s255 = c.iter_m(3, t6, {}, {&(*e.p0), &h5}, [&](const zf::P& h7, zf::S t8) -> zf::S { return f4(c, e254, h7, t8); });
  return s255;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4) {
  const E3 e256 = E3{&h3};
  zf::S s257 = c.iter_m(2, t4, {}, {&h3}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f3(c, e256, h5, t6); });
  return s257;
}
static zf::S f1(zf::Ctx& c, const E1& e, zf::S x2) {
  const E2 e258 = E2{};
  zf::S s259 = c.iter_m(1, x2, {}, {}, [&](const zf::P& h3, zf::S t4) -> zf::S { return f2(c, e258, h3, t4); });
  zf::S s260 = c.uni(x2, s259);
  return s260;
}
zf::S run(zf::Ctx& c) {
  zf::S s1 = c.single(c.consts[0]);
  const E1 e261 = E1{};
  zf::S s262 = c.fix(s1, [&](zf::S x2) -> zf::S { return f1(c, e261, x2); });
  return s262;
}
}

static const zf::Program programs[] = {
  {"c7de2cae19b866a63cde", &p0::run, 17, 5, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
