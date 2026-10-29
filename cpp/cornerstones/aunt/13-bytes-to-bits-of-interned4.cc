// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(interned4) (bits dialect), transpiled from 13-bytes-to-bits-of-interned4.zippy; program key 035e8fbffec6b74cea65
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   c.consts[0] = "00000000000000000000000000001011"
//   c.consts[1] = "00000000000000000000000000001000"
//   c.consts[2] = "00000000000000000000000000001001"
//   c.consts[3] = "00000000000000000000000000000001"
//   c.mens[0]   = S"family", 26 paths
//   c.mens[1]   = S"people", 7 paths
// value: 3 paths
// build: c++ -std=c++17 -O0 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
struct E1 { };
struct E2 { const zf::P* p0; };
struct E3 { const zf::P* p0; const zf::P* p1; };
struct E4 { const zf::P* p0; const zf::P* p1; const zf::P* p2; };
struct E5 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; };
struct E6 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; };
struct E7 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; };
struct E8 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; };
struct E9 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; };
struct E10 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; };
struct E11 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; };
struct E12 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; };
struct E13 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; };
struct E14 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; };
struct E15 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; };
struct E16 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; };
struct E17 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; };
struct E18 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; };
struct E19 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; };
struct E20 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; };
struct E21 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; };
struct E22 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; };
struct E23 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; };
struct E24 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; };
struct E25 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; };
struct E26 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; };
struct E27 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; };
struct E28 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; const zf::P* p26; };
struct E29 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; const zf::P* p26; const zf::P* p27; };
struct E30 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; const zf::P* p26; const zf::P* p27; const zf::P* p28; };
struct E31 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; const zf::P* p26; const zf::P* p27; const zf::P* p28; const zf::P* p29; };
struct E32 { const zf::P* p0; const zf::P* p1; const zf::P* p2; const zf::P* p3; const zf::P* p4; const zf::P* p5; const zf::P* p6; const zf::P* p7; const zf::P* p8; const zf::P* p9; const zf::P* p10; const zf::P* p11; const zf::P* p12; const zf::P* p13; const zf::P* p14; const zf::P* p15; const zf::P* p16; const zf::P* p17; const zf::P* p18; const zf::P* p19; const zf::P* p20; const zf::P* p21; const zf::P* p22; const zf::P* p23; const zf::P* p24; const zf::P* p25; const zf::P* p26; const zf::P* p27; const zf::P* p28; const zf::P* p29; const zf::P* p30; };
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h63, zf::S t64);
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h61, zf::S t62);
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h59, zf::S t60);
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h57, zf::S t58);
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h55, zf::S t56);
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h53, zf::S t54);
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h51, zf::S t52);
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h49, zf::S t50);
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h47, zf::S t48);
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h45, zf::S t46);
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h43, zf::S t44);
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h41, zf::S t42);
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h39, zf::S t40);
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h37, zf::S t38);
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h35, zf::S t36);
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h33, zf::S t34);
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h31, zf::S t32);
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h29, zf::S t30);
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h27, zf::S t28);
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h25, zf::S t26);
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h23, zf::S t24);
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h21, zf::S t22);
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h19, zf::S t20);
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h17, zf::S t18);
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h15, zf::S t16);
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h13, zf::S t14);
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h11, zf::S t12);
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h9, zf::S t10);
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8);
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6);
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4);
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2);
static zf::S f32(zf::Ctx& c, const E32& e, const zf::P& h63, zf::S t64) {
  zf::S s65 = c.unwrap(c.mens[0], c.consts[0]);
  zf::S s66 = c.unwrap(c.mens[0], c.consts[1]);
  zf::P p67 = zf::Ctx::cat((*e.p17), (*e.p18));
  zf::P p68 = zf::Ctx::cat(p67, (*e.p19));
  zf::P p69 = zf::Ctx::cat(p68, (*e.p20));
  zf::P p70 = zf::Ctx::cat(p69, (*e.p21));
  zf::P p71 = zf::Ctx::cat(p70, (*e.p22));
  zf::P p72 = zf::Ctx::cat(p71, (*e.p23));
  zf::P p73 = zf::Ctx::cat(p72, (*e.p24));
  zf::P p74 = zf::Ctx::cat((*e.p9), (*e.p10));
  zf::P p75 = zf::Ctx::cat(p74, (*e.p11));
  zf::P p76 = zf::Ctx::cat(p75, (*e.p12));
  zf::P p77 = zf::Ctx::cat(p76, (*e.p13));
  zf::P p78 = zf::Ctx::cat(p77, (*e.p14));
  zf::P p79 = zf::Ctx::cat(p78, (*e.p15));
  zf::P p80 = zf::Ctx::cat(p79, (*e.p16));
  zf::P p81 = zf::Ctx::cat(p73, p80);
  zf::P p82 = zf::Ctx::cat((*e.p1), (*e.p2));
  zf::P p83 = zf::Ctx::cat(p82, (*e.p3));
  zf::P p84 = zf::Ctx::cat(p83, (*e.p4));
  zf::P p85 = zf::Ctx::cat(p84, (*e.p5));
  zf::P p86 = zf::Ctx::cat(p85, (*e.p6));
  zf::P p87 = zf::Ctx::cat(p86, (*e.p7));
  zf::P p88 = zf::Ctx::cat(p87, (*e.p8));
  zf::P p89 = zf::Ctx::cat(p81, p88);
  zf::P p90 = zf::Ctx::cat((*e.p25), (*e.p26));
  zf::P p91 = zf::Ctx::cat(p90, (*e.p27));
  zf::P p92 = zf::Ctx::cat(p91, (*e.p28));
  zf::P p93 = zf::Ctx::cat(p92, (*e.p29));
  zf::P p94 = zf::Ctx::cat(p93, (*e.p30));
  zf::P p95 = zf::Ctx::cat(p94, (*e.p0));
  zf::P p96 = zf::Ctx::cat(p95, h63);
  zf::P p97 = zf::Ctx::cat(p89, p96);
  zf::P p98 = zf::Ctx::cat(c.consts[1], p97);
  zf::S s99 = c.unwrap(c.mens[0], p98);
  zf::S s100 = c.restrict_(s66, s99);
  zf::S s101 = c.tails_union(s100);
  zf::S s102 = c.tails_union(s101);
  zf::S s103 = c.tails_union(s102);
  zf::S s104 = c.tails_union(s103);
  zf::S s105 = c.tails_union(s104);
  zf::S s106 = c.tails_union(s105);
  zf::S s107 = c.tails_union(s106);
  zf::S s108 = c.tails_union(s107);
  zf::S s109 = c.tails_union(s108);
  zf::S s110 = c.tails_union(s109);
  zf::S s111 = c.tails_union(s110);
  zf::S s112 = c.tails_union(s111);
  zf::S s113 = c.tails_union(s112);
  zf::S s114 = c.tails_union(s113);
  zf::S s115 = c.tails_union(s114);
  zf::S s116 = c.tails_union(s115);
  zf::S s117 = c.tails_union(s116);
  zf::S s118 = c.tails_union(s117);
  zf::S s119 = c.tails_union(s118);
  zf::S s120 = c.tails_union(s119);
  zf::S s121 = c.tails_union(s120);
  zf::S s122 = c.tails_union(s121);
  zf::S s123 = c.tails_union(s122);
  zf::S s124 = c.tails_union(s123);
  zf::S s125 = c.tails_union(s124);
  zf::S s126 = c.tails_union(s125);
  zf::S s127 = c.tails_union(s126);
  zf::S s128 = c.tails_union(s127);
  zf::S s129 = c.tails_union(s128);
  zf::S s130 = c.tails_union(s129);
  zf::S s131 = c.tails_union(s130);
  zf::S s132 = c.tails_union(s131);
  zf::S s133 = c.restrict_(s65, s132);
  zf::S s134 = c.tails_union(s133);
  zf::S s135 = c.tails_union(s134);
  zf::S s136 = c.tails_union(s135);
  zf::S s137 = c.tails_union(s136);
  zf::S s138 = c.tails_union(s137);
  zf::S s139 = c.tails_union(s138);
  zf::S s140 = c.tails_union(s139);
  zf::S s141 = c.tails_union(s140);
  zf::S s142 = c.tails_union(s141);
  zf::S s143 = c.tails_union(s142);
  zf::S s144 = c.tails_union(s143);
  zf::S s145 = c.tails_union(s144);
  zf::S s146 = c.tails_union(s145);
  zf::S s147 = c.tails_union(s146);
  zf::S s148 = c.tails_union(s147);
  zf::S s149 = c.tails_union(s148);
  zf::S s150 = c.tails_union(s149);
  zf::S s151 = c.tails_union(s150);
  zf::S s152 = c.tails_union(s151);
  zf::S s153 = c.tails_union(s152);
  zf::S s154 = c.tails_union(s153);
  zf::S s155 = c.tails_union(s154);
  zf::S s156 = c.tails_union(s155);
  zf::S s157 = c.tails_union(s156);
  zf::S s158 = c.tails_union(s157);
  zf::S s159 = c.tails_union(s158);
  zf::S s160 = c.tails_union(s159);
  zf::S s161 = c.tails_union(s160);
  zf::S s162 = c.tails_union(s161);
  zf::S s163 = c.tails_union(s162);
  zf::S s164 = c.tails_union(s163);
  zf::S s165 = c.tails_union(s164);
  zf::S s166 = c.sub(s165, s99);
  zf::S s167 = c.unwrap(c.mens[0], c.consts[2]);
  zf::S s168 = c.inter(s166, s167);
  zf::S s169 = c.wrap(s168, p97);
  return s169;
}
static zf::S f31(zf::Ctx& c, const E31& e, const zf::P& h61, zf::S t62) {
  const E32 e170 = E32{&h61, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &(*e.p28), &(*e.p29)};
  zf::S s171 = c.iter_m(32, t62, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &(*e.p28), &(*e.p29), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h61}, [&](const zf::P& h63, zf::S t64) -> zf::S { return f32(c, e170, h63, t64); });
  return s171;
}
static zf::S f30(zf::Ctx& c, const E30& e, const zf::P& h59, zf::S t60) {
  const E31 e172 = E31{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &(*e.p28), &h59};
  zf::S s173 = c.iter_m(31, t60, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &(*e.p28), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h59}, [&](const zf::P& h61, zf::S t62) -> zf::S { return f31(c, e172, h61, t62); });
  return s173;
}
static zf::S f29(zf::Ctx& c, const E29& e, const zf::P& h57, zf::S t58) {
  const E30 e174 = E30{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &h57};
  zf::S s175 = c.iter_m(30, t58, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p27), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h57}, [&](const zf::P& h59, zf::S t60) -> zf::S { return f30(c, e174, h59, t60); });
  return s175;
}
static zf::S f28(zf::Ctx& c, const E28& e, const zf::P& h55, zf::S t56) {
  const E29 e176 = E29{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &h55};
  zf::S s177 = c.iter_m(29, t56, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p26), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h55}, [&](const zf::P& h57, zf::S t58) -> zf::S { return f29(c, e176, h57, t58); });
  return s177;
}
static zf::S f27(zf::Ctx& c, const E27& e, const zf::P& h53, zf::S t54) {
  const E28 e178 = E28{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &h53};
  zf::S s179 = c.iter_m(28, t54, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p25), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h53}, [&](const zf::P& h55, zf::S t56) -> zf::S { return f28(c, e178, h55, t56); });
  return s179;
}
static zf::S f26(zf::Ctx& c, const E26& e, const zf::P& h51, zf::S t52) {
  const E27 e180 = E27{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &h51};
  zf::S s181 = c.iter_m(27, t52, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p24), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h51}, [&](const zf::P& h53, zf::S t54) -> zf::S { return f27(c, e180, h53, t54); });
  return s181;
}
static zf::S f25(zf::Ctx& c, const E25& e, const zf::P& h49, zf::S t50) {
  const E26 e182 = E26{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &h49};
  zf::S s183 = c.iter_m(26, t50, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p23), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h49}, [&](const zf::P& h51, zf::S t52) -> zf::S { return f26(c, e182, h51, t52); });
  return s183;
}
static zf::S f24(zf::Ctx& c, const E24& e, const zf::P& h47, zf::S t48) {
  const E25 e184 = E25{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h47, &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21), &(*e.p22)};
  zf::S s185 = c.iter_m(25, t48, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p22), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h47}, [&](const zf::P& h49, zf::S t50) -> zf::S { return f25(c, e184, h49, t50); });
  return s185;
}
static zf::S f23(zf::Ctx& c, const E23& e, const zf::P& h45, zf::S t46) {
  const E24 e186 = E24{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h45, &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20), &(*e.p21)};
  zf::S s187 = c.iter_m(24, t46, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p21), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h45}, [&](const zf::P& h47, zf::S t48) -> zf::S { return f24(c, e186, h47, t48); });
  return s187;
}
static zf::S f22(zf::Ctx& c, const E22& e, const zf::P& h43, zf::S t44) {
  const E23 e188 = E23{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h43, &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p20)};
  zf::S s189 = c.iter_m(23, t44, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p20), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h43}, [&](const zf::P& h45, zf::S t46) -> zf::S { return f23(c, e188, h45, t46); });
  return s189;
}
static zf::S f21(zf::Ctx& c, const E21& e, const zf::P& h41, zf::S t42) {
  const E22 e190 = E22{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h41, &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19)};
  zf::S s191 = c.iter_m(22, t42, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p19), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h41}, [&](const zf::P& h43, zf::S t44) -> zf::S { return f22(c, e190, h43, t44); });
  return s191;
}
static zf::S f20(zf::Ctx& c, const E20& e, const zf::P& h39, zf::S t40) {
  const E21 e192 = E21{&(*e.p0), &(*e.p1), &(*e.p2), &h39, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18)};
  zf::S s193 = c.iter_m(21, t40, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p18), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h39}, [&](const zf::P& h41, zf::S t42) -> zf::S { return f21(c, e192, h41, t42); });
  return s193;
}
static zf::S f19(zf::Ctx& c, const E19& e, const zf::P& h37, zf::S t38) {
  const E20 e194 = E20{&(*e.p0), &(*e.p1), &h37, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17)};
  zf::S s195 = c.iter_m(20, t38, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p17), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h37}, [&](const zf::P& h39, zf::S t40) -> zf::S { return f20(c, e194, h39, t40); });
  return s195;
}
static zf::S f18(zf::Ctx& c, const E18& e, const zf::P& h35, zf::S t36) {
  const E19 e196 = E19{&(*e.p0), &h35, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16)};
  zf::S s197 = c.iter_m(19, t36, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p16), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h35}, [&](const zf::P& h37, zf::S t38) -> zf::S { return f19(c, e196, h37, t38); });
  return s197;
}
static zf::S f17(zf::Ctx& c, const E17& e, const zf::P& h33, zf::S t34) {
  const E18 e198 = E18{&h33, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15)};
  zf::S s199 = c.iter_m(18, t34, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p15), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h33}, [&](const zf::P& h35, zf::S t36) -> zf::S { return f18(c, e198, h35, t36); });
  return s199;
}
static zf::S f16(zf::Ctx& c, const E16& e, const zf::P& h31, zf::S t32) {
  const E17 e200 = E17{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h31, &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14)};
  zf::S s201 = c.iter_m(17, t32, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p14), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h31}, [&](const zf::P& h33, zf::S t34) -> zf::S { return f17(c, e200, h33, t34); });
  return s201;
}
static zf::S f15(zf::Ctx& c, const E15& e, const zf::P& h29, zf::S t30) {
  const E16 e202 = E16{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h29, &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13)};
  zf::S s203 = c.iter_m(16, t30, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p13), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h29}, [&](const zf::P& h31, zf::S t32) -> zf::S { return f16(c, e202, h31, t32); });
  return s203;
}
static zf::S f14(zf::Ctx& c, const E14& e, const zf::P& h27, zf::S t28) {
  const E15 e204 = E15{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h27, &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11), &(*e.p12)};
  zf::S s205 = c.iter_m(15, t28, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p12), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h27}, [&](const zf::P& h29, zf::S t30) -> zf::S { return f15(c, e204, h29, t30); });
  return s205;
}
static zf::S f13(zf::Ctx& c, const E13& e, const zf::P& h25, zf::S t26) {
  const E14 e206 = E14{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h25, &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10), &(*e.p11)};
  zf::S s207 = c.iter_m(14, t26, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p11), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h25}, [&](const zf::P& h27, zf::S t28) -> zf::S { return f14(c, e206, h27, t28); });
  return s207;
}
static zf::S f12(zf::Ctx& c, const E12& e, const zf::P& h23, zf::S t24) {
  const E13 e208 = E13{&(*e.p0), &(*e.p1), &(*e.p2), &h23, &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &(*e.p10)};
  zf::S s209 = c.iter_m(13, t24, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p10), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h23}, [&](const zf::P& h25, zf::S t26) -> zf::S { return f13(c, e208, h25, t26); });
  return s209;
}
static zf::S f11(zf::Ctx& c, const E11& e, const zf::P& h21, zf::S t22) {
  const E12 e210 = E12{&(*e.p0), &(*e.p1), &h21, &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9)};
  zf::S s211 = c.iter_m(12, t22, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &(*e.p9), &h21}, [&](const zf::P& h23, zf::S t24) -> zf::S { return f12(c, e210, h23, t24); });
  return s211;
}
static zf::S f10(zf::Ctx& c, const E10& e, const zf::P& h19, zf::S t20) {
  const E11 e212 = E11{&(*e.p0), &h19, &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8)};
  zf::S s213 = c.iter_m(11, t20, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &(*e.p8), &h19}, [&](const zf::P& h21, zf::S t22) -> zf::S { return f11(c, e212, h21, t22); });
  return s213;
}
static zf::S f9(zf::Ctx& c, const E9& e, const zf::P& h17, zf::S t18) {
  const E10 e214 = E10{&h17, &(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7)};
  zf::S s215 = c.iter_m(10, t18, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &(*e.p7), &h17}, [&](const zf::P& h19, zf::S t20) -> zf::S { return f10(c, e214, h19, t20); });
  return s215;
}
static zf::S f8(zf::Ctx& c, const E8& e, const zf::P& h15, zf::S t16) {
  const E9 e216 = E9{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h15};
  zf::S s217 = c.iter_m(9, t16, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &(*e.p6), &h15}, [&](const zf::P& h17, zf::S t18) -> zf::S { return f9(c, e216, h17, t18); });
  return s217;
}
static zf::S f7(zf::Ctx& c, const E7& e, const zf::P& h13, zf::S t14) {
  const E8 e218 = E8{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h13};
  zf::S s219 = c.iter_m(8, t14, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &(*e.p5), &h13}, [&](const zf::P& h15, zf::S t16) -> zf::S { return f8(c, e218, h15, t16); });
  return s219;
}
static zf::S f6(zf::Ctx& c, const E6& e, const zf::P& h11, zf::S t12) {
  const E7 e220 = E7{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h11};
  zf::S s221 = c.iter_m(7, t12, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &(*e.p4), &h11}, [&](const zf::P& h13, zf::S t14) -> zf::S { return f7(c, e220, h13, t14); });
  return s221;
}
static zf::S f5(zf::Ctx& c, const E5& e, const zf::P& h9, zf::S t10) {
  const E6 e222 = E6{&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h9};
  zf::S s223 = c.iter_m(6, t10, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &(*e.p3), &h9}, [&](const zf::P& h11, zf::S t12) -> zf::S { return f6(c, e222, h11, t12); });
  return s223;
}
static zf::S f4(zf::Ctx& c, const E4& e, const zf::P& h7, zf::S t8) {
  const E5 e224 = E5{&(*e.p0), &(*e.p1), &(*e.p2), &h7};
  zf::S s225 = c.iter_m(5, t8, {c.mens[0]}, {&(*e.p0), &(*e.p1), &(*e.p2), &h7}, [&](const zf::P& h9, zf::S t10) -> zf::S { return f5(c, e224, h9, t10); });
  return s225;
}
static zf::S f3(zf::Ctx& c, const E3& e, const zf::P& h5, zf::S t6) {
  const E4 e226 = E4{&(*e.p0), &(*e.p1), &h5};
  zf::S s227 = c.iter_m(4, t6, {c.mens[0]}, {&(*e.p0), &(*e.p1), &h5}, [&](const zf::P& h7, zf::S t8) -> zf::S { return f4(c, e226, h7, t8); });
  return s227;
}
static zf::S f2(zf::Ctx& c, const E2& e, const zf::P& h3, zf::S t4) {
  const E3 e228 = E3{&(*e.p0), &h3};
  zf::S s229 = c.iter_m(3, t4, {c.mens[0]}, {&(*e.p0), &h3}, [&](const zf::P& h5, zf::S t6) -> zf::S { return f3(c, e228, h5, t6); });
  return s229;
}
static zf::S f1(zf::Ctx& c, const E1& e, const zf::P& h1, zf::S t2) {
  const E2 e230 = E2{&h1};
  zf::S s231 = c.iter_m(2, t2, {c.mens[0]}, {&h1}, [&](const zf::P& h3, zf::S t4) -> zf::S { return f2(c, e230, h3, t4); });
  return s231;
}
zf::S run(zf::Ctx& c) {
  const E1 e232 = E1{};
  zf::S s233 = c.iter_m(1, c.mens[1], {c.mens[0]}, {}, [&](const zf::P& h1, zf::S t2) -> zf::S { return f1(c, e232, h1, t2); });
  zf::S s234 = c.wrap(s233, c.consts[3]);
  return s234;
}
}

static const zf::Program programs[] = {
  {"035e8fbffec6b74cea65", &p0::run, 4, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
