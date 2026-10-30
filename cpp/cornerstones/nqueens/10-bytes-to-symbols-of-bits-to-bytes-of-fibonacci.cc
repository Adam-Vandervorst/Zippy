// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 02d889ae808a6ea71c36
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "00.01.01"
//   K[2] = "00.00.00.01.01"
//   K[3] = "00"
//   K[4] = "01"
//   K[5] = "00.00.01.01"
//   K[6] = "00.01.00.01.01"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k7(-1);
  k7.add(a0);
  k7.add(b0);
  zf::S res8;
  if (rt.look(k7, res8)) return res8;
  const zf::S s10 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p16 = zf::Path::cat(a0, K[3]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      const zf::S s17 = r0(rt, p16, t13);
      const zf::S r15 = s17;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s19 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p25 = zf::Path::cat(a0, K[4]);
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      const zf::S s26 = r4(rt, p25, t22);
      const zf::S r24 = s26;
      acc23.add(r24);
    }
    s18 = acc23.done();
  }
  res8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s18)));
  rt.keep(k7, res8);
  return res8;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k27(-2);
  k27.add(a0);
  k27.add(b0);
  zf::S res28;
  if (rt.look(k27, res28)) return res28;
  const zf::S s30 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p36 = zf::Path::cat(a0, K[3]);
  zf::S s29;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, s30); it31.next();) {
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S s37 = r1(rt, p36, t33);
      const zf::S r35 = s37;
      acc34.add(r35);
    }
    s29 = acc34.done();
  }
  const zf::S s39 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p45 = zf::Path::cat(a0, K[4]);
  zf::S s38;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, s39); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::S s46 = r5(rt, p45, t42);
      const zf::S r44 = s46;
      acc43.add(r44);
    }
    s38 = acc43.done();
  }
  res28 = zf::mat(st, zf::uni(zf::base(s29), zf::base(s38)));
  rt.keep(k27, res28);
  return res28;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k47(-3);
  k47.add(a0);
  k47.add(b0);
  zf::S res48;
  if (rt.look(k47, res48)) return res48;
  const zf::S s50 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p56 = zf::Path::cat(a0, K[3]);
  zf::S s49;
  {
    zf::Acc acc54(st);
    for (zf::Arcs it51(st, s50); it51.next();) {
      rt.tick();
      const zf::Label h52 = it51.label;
      const zf::S t53 = it51.target;
      const zf::S s57 = r2(rt, p56, t53);
      const zf::S r55 = s57;
      acc54.add(r55);
    }
    s49 = acc54.done();
  }
  const zf::S s59 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p65 = zf::Path::cat(a0, K[4]);
  zf::S s58;
  {
    zf::Acc acc63(st);
    for (zf::Arcs it60(st, s59); it60.next();) {
      rt.tick();
      const zf::Label h61 = it60.label;
      const zf::S t62 = it60.target;
      const zf::S s66 = r6(rt, p65, t62);
      const zf::S r64 = s66;
      acc63.add(r64);
    }
    s58 = acc63.done();
  }
  res48 = zf::mat(st, zf::uni(zf::base(s49), zf::base(s58)));
  rt.keep(k47, res48);
  return res48;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k67(-4);
  k67.add(a0);
  k67.add(b0);
  zf::S res68;
  if (rt.look(k67, res68)) return res68;
  const zf::S s70 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p77 = zf::Path::cat(a0, K[3]);
  zf::S s69;
  {
    zf::Acc acc74(st);
    for (zf::Arcs it71(st, s70); it71.next();) {
      rt.tick();
      const zf::Label h72 = it71.label;
      const zf::S t73 = it71.target;
      zf::Key k76(-1359067733);
      k76.add(1413231682);
      k76.add(h72);
      k76.add(t73);
      k76.add(p77);
      zf::S r75;
      if (!rt.look(k76, r75)) {
        const zf::S s78 = r3(rt, p77, t73);
        r75 = s78;
        rt.keep(k76, r75);
      }
      acc74.add(r75);
    }
    s69 = acc74.done();
  }
  const zf::S s80 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p87 = zf::Path::cat(a0, K[4]);
  zf::S s79;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s80); it81.next();) {
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      zf::Key k86(625884779);
      k86.add(-330331432);
      k86.add(h82);
      k86.add(t83);
      k86.add(p87);
      zf::S r85;
      if (!rt.look(k86, r85)) {
        const zf::S s88 = r7(rt, p87, t83);
        r85 = s88;
        rt.keep(k86, r85);
      }
      acc84.add(r85);
    }
    s79 = acc84.done();
  }
  res68 = zf::mat(st, zf::uni(zf::base(s69), zf::base(s79)));
  rt.keep(k67, res68);
  return res68;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k89(-5);
  k89.add(a0);
  k89.add(b0);
  zf::S res90;
  if (rt.look(k89, res90)) return res90;
  const zf::S s92 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p98 = zf::Path::cat(a0, K[3]);
  zf::S s91;
  {
    zf::Acc acc96(st);
    for (zf::Arcs it93(st, s92); it93.next();) {
      rt.tick();
      const zf::Label h94 = it93.label;
      const zf::S t95 = it93.target;
      const zf::S s99 = r0(rt, p98, t95);
      const zf::S r97 = s99;
      acc96.add(r97);
    }
    s91 = acc96.done();
  }
  const zf::S s101 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p107 = zf::Path::cat(a0, K[4]);
  zf::S s100;
  {
    zf::Acc acc105(st);
    for (zf::Arcs it102(st, s101); it102.next();) {
      rt.tick();
      const zf::Label h103 = it102.label;
      const zf::S t104 = it102.target;
      const zf::S s108 = r8(rt, p107, t104);
      const zf::S r106 = s108;
      acc105.add(r106);
    }
    s100 = acc105.done();
  }
  res90 = zf::mat(st, zf::uni(zf::base(s91), zf::base(s100)));
  rt.keep(k89, res90);
  return res90;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k109(-6);
  k109.add(a0);
  k109.add(b0);
  zf::S res110;
  if (rt.look(k109, res110)) return res110;
  const zf::S s112 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p118 = zf::Path::cat(a0, K[3]);
  zf::S s111;
  {
    zf::Acc acc116(st);
    for (zf::Arcs it113(st, s112); it113.next();) {
      rt.tick();
      const zf::Label h114 = it113.label;
      const zf::S t115 = it113.target;
      const zf::S s119 = r1(rt, p118, t115);
      const zf::S r117 = s119;
      acc116.add(r117);
    }
    s111 = acc116.done();
  }
  const zf::S s121 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p127 = zf::Path::cat(a0, K[4]);
  zf::S s120;
  {
    zf::Acc acc125(st);
    for (zf::Arcs it122(st, s121); it122.next();) {
      rt.tick();
      const zf::Label h123 = it122.label;
      const zf::S t124 = it122.target;
      const zf::S s128 = r9(rt, p127, t124);
      const zf::S r126 = s128;
      acc125.add(r126);
    }
    s120 = acc125.done();
  }
  res110 = zf::mat(st, zf::uni(zf::base(s111), zf::base(s120)));
  rt.keep(k109, res110);
  return res110;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k129(-7);
  k129.add(a0);
  k129.add(b0);
  zf::S res130;
  if (rt.look(k129, res130)) return res130;
  const zf::S s132 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p138 = zf::Path::cat(a0, K[3]);
  zf::S s131;
  {
    zf::Acc acc136(st);
    for (zf::Arcs it133(st, s132); it133.next();) {
      rt.tick();
      const zf::Label h134 = it133.label;
      const zf::S t135 = it133.target;
      const zf::S s139 = r2(rt, p138, t135);
      const zf::S r137 = s139;
      acc136.add(r137);
    }
    s131 = acc136.done();
  }
  const zf::S s141 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p147 = zf::Path::cat(a0, K[4]);
  zf::S s140;
  {
    zf::Acc acc145(st);
    for (zf::Arcs it142(st, s141); it142.next();) {
      rt.tick();
      const zf::Label h143 = it142.label;
      const zf::S t144 = it142.target;
      const zf::S s148 = r10(rt, p147, t144);
      const zf::S r146 = s148;
      acc145.add(r146);
    }
    s140 = acc145.done();
  }
  res130 = zf::mat(st, zf::uni(zf::base(s131), zf::base(s140)));
  rt.keep(k129, res130);
  return res130;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k149(-8);
  k149.add(a0);
  k149.add(b0);
  zf::S res150;
  if (rt.look(k149, res150)) return res150;
  const zf::S s152 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p159 = zf::Path::cat(a0, K[3]);
  zf::S s151;
  {
    zf::Acc acc156(st);
    for (zf::Arcs it153(st, s152); it153.next();) {
      rt.tick();
      const zf::Label h154 = it153.label;
      const zf::S t155 = it153.target;
      zf::Key k158(-1092679612);
      k158.add(1578375951);
      k158.add(h154);
      k158.add(t155);
      k158.add(p159);
      zf::S r157;
      if (!rt.look(k158, r157)) {
        const zf::S s160 = r3(rt, p159, t155);
        r157 = s160;
        rt.keep(k158, r157);
      }
      acc156.add(r157);
    }
    s151 = acc156.done();
  }
  const zf::S s162 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p169 = zf::Path::cat(a0, K[4]);
  zf::S s161;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, s162); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      zf::Key k168(-1079075205);
      k168.add(966581719);
      k168.add(h164);
      k168.add(t165);
      k168.add(p169);
      zf::S r167;
      if (!rt.look(k168, r167)) {
        const zf::S s170 = r11(rt, p169, t165);
        r167 = s170;
        rt.keep(k168, r167);
      }
      acc166.add(r167);
    }
    s161 = acc166.done();
  }
  res150 = zf::mat(st, zf::uni(zf::base(s151), zf::base(s161)));
  rt.keep(k149, res150);
  return res150;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k171(-9);
  k171.add(a0);
  k171.add(b0);
  zf::S res172;
  if (rt.look(k171, res172)) return res172;
  const zf::S s173 = r12(rt, a0, K[2], K[1]);
  res172 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s173), zf::base(zf::kEmpty)), K[0]), a0));
  rt.keep(k171, res172);
  return res172;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k174(-10);
  k174.add(a0);
  k174.add(b0);
  zf::S res175;
  if (rt.look(k174, res175)) return res175;
  const zf::S s176 = st.unwrap(L[0], K[1]);
  const zf::S s177 = st.unwrap(b0, K[5]);
  const zf::S s178 = r13(rt, K[0], a0, zf::mat(st, zf::sub(zf::base(s176), zf::base(s177))), b0);
  res175 = s178;
  rt.keep(k174, res175);
  return res175;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k179(-11);
  k179.add(a0);
  k179.add(b0);
  zf::S res180;
  if (rt.look(k179, res180)) return res180;
  const zf::S s181 = r14(rt, K[0], a0, b0);
  res180 = s181;
  rt.keep(k179, res180);
  return res180;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k182(-12);
  k182.add(a0);
  k182.add(b0);
  zf::S res183;
  if (rt.look(k182, res183)) return res183;
  const zf::S s184 = r15(rt, K[0], a0, b0);
  res183 = s184;
  rt.keep(k182, res183);
  return res183;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k185(-13);
  k185.add(a0);
  k185.add(a1);
  k185.add(a2);
  zf::S res186;
  if (rt.look(k185, res186)) return res186;
  const zf::S s187 = st.unwrap(L[0], a2);
  const zf::S s188 = r16(rt, K[0], a1, a0, s187);
  res186 = zf::mat(st, zf::inter(zf::base(s188), zf::cat(zf::base(s187), s187)));
  rt.keep(k185, res186);
  return res186;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k189(-14);
  k189.add(a0);
  k189.add(a1);
  k189.add(b0);
  k189.add(b1);
  zf::S res190;
  if (rt.look(k189, res190)) return res190;
  const zf::S s192 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p198 = zf::Path::cat(a0, K[3]);
  zf::S s191;
  {
    zf::Acc acc196(st);
    for (zf::Arcs it193(st, s192); it193.next();) {
      rt.tick();
      const zf::Label h194 = it193.label;
      const zf::S t195 = it193.target;
      const zf::S s199 = r13(rt, p198, a1, t195, b1);
      const zf::S r197 = s199;
      acc196.add(r197);
    }
    s191 = acc196.done();
  }
  const zf::S s201 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p207 = zf::Path::cat(a0, K[4]);
  zf::S s200;
  {
    zf::Acc acc205(st);
    for (zf::Arcs it202(st, s201); it202.next();) {
      rt.tick();
      const zf::Label h203 = it202.label;
      const zf::S t204 = it202.target;
      const zf::S s208 = r17(rt, p207, a1, t204, b1);
      const zf::S r206 = s208;
      acc205.add(r206);
    }
    s200 = acc205.done();
  }
  res190 = zf::mat(st, zf::uni(zf::base(s191), zf::base(s200)));
  rt.keep(k189, res190);
  return res190;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k209(-15);
  k209.add(a0);
  k209.add(a1);
  k209.add(b0);
  zf::S res210;
  if (rt.look(k209, res210)) return res210;
  const zf::S s212 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p218 = zf::Path::cat(a0, K[3]);
  zf::S s211;
  {
    zf::Acc acc216(st);
    for (zf::Arcs it213(st, s212); it213.next();) {
      rt.tick();
      const zf::Label h214 = it213.label;
      const zf::S t215 = it213.target;
      const zf::S s219 = r14(rt, p218, a1, t215);
      const zf::S r217 = s219;
      acc216.add(r217);
    }
    s211 = acc216.done();
  }
  const zf::S s221 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p227 = zf::Path::cat(a0, K[4]);
  zf::S s220;
  {
    zf::Acc acc225(st);
    for (zf::Arcs it222(st, s221); it222.next();) {
      rt.tick();
      const zf::Label h223 = it222.label;
      const zf::S t224 = it222.target;
      const zf::S s228 = r18(rt, p227, a1, t224);
      const zf::S r226 = s228;
      acc225.add(r226);
    }
    s220 = acc225.done();
  }
  res210 = zf::mat(st, zf::uni(zf::base(s211), zf::base(s220)));
  rt.keep(k209, res210);
  return res210;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k229(-16);
  k229.add(a0);
  k229.add(a1);
  k229.add(b0);
  zf::S res230;
  if (rt.look(k229, res230)) return res230;
  const zf::S s232 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p239 = zf::Path::cat(a0, K[3]);
  zf::S s231;
  {
    zf::Acc acc236(st);
    for (zf::Arcs it233(st, s232); it233.next();) {
      rt.tick();
      const zf::Label h234 = it233.label;
      const zf::S t235 = it233.target;
      zf::Key k238(446201286);
      k238.add(1043864819);
      k238.add(h234);
      k238.add(t235);
      k238.add(p239);
      k238.add(a1);
      zf::S r237;
      if (!rt.look(k238, r237)) {
        const zf::S s240 = r15(rt, p239, a1, t235);
        r237 = s240;
        rt.keep(k238, r237);
      }
      acc236.add(r237);
    }
    s231 = acc236.done();
  }
  const zf::S s242 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p249 = zf::Path::cat(a0, K[4]);
  zf::S s241;
  {
    zf::Acc acc246(st);
    for (zf::Arcs it243(st, s242); it243.next();) {
      rt.tick();
      const zf::Label h244 = it243.label;
      const zf::S t245 = it243.target;
      zf::Key k248(-2029958890);
      k248.add(1252749625);
      k248.add(h244);
      k248.add(t245);
      k248.add(p249);
      k248.add(a1);
      zf::S r247;
      if (!rt.look(k248, r247)) {
        const zf::S s250 = r19(rt, p249, a1, t245);
        r247 = s250;
        rt.keep(k248, r247);
      }
      acc246.add(r247);
    }
    s241 = acc246.done();
  }
  res230 = zf::mat(st, zf::uni(zf::base(s231), zf::base(s241)));
  rt.keep(k229, res230);
  return res230;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k251(-17);
  k251.add(a0);
  k251.add(a1);
  k251.add(a2);
  k251.add(b0);
  zf::S res252;
  if (rt.look(k251, res252)) return res252;
  const zf::S s254 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p261 = zf::Path::cat(a0, K[3]);
  zf::S s253;
  {
    zf::Acc acc258(st);
    for (zf::Arcs it255(st, s254); it255.next();) {
      rt.tick();
      const zf::Label h256 = it255.label;
      const zf::S t257 = it255.target;
      zf::Key k260(1372044254);
      k260.add(753064571);
      k260.add(h256);
      k260.add(t257);
      k260.add(p261);
      k260.add(a1);
      k260.add(a2);
      zf::S r259;
      if (!rt.look(k260, r259)) {
        const zf::S s262 = r16(rt, p261, a1, a2, t257);
        r259 = s262;
        rt.keep(k260, r259);
      }
      acc258.add(r259);
    }
    s253 = acc258.done();
  }
  const zf::S s264 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p271 = zf::Path::cat(a0, K[4]);
  zf::S s263;
  {
    zf::Acc acc268(st);
    for (zf::Arcs it265(st, s264); it265.next();) {
      rt.tick();
      const zf::Label h266 = it265.label;
      const zf::S t267 = it265.target;
      zf::Key k270(2104292837);
      k270.add(-817241615);
      k270.add(h266);
      k270.add(t267);
      k270.add(p271);
      k270.add(a1);
      k270.add(a2);
      zf::S r269;
      if (!rt.look(k270, r269)) {
        const zf::S s272 = r20(rt, p271, a1, a2, t267);
        r269 = s272;
        rt.keep(k270, r269);
      }
      acc268.add(r269);
    }
    s263 = acc268.done();
  }
  res252 = zf::mat(st, zf::uni(zf::base(s253), zf::base(s263)));
  rt.keep(k251, res252);
  return res252;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k273(-18);
  k273.add(a0);
  k273.add(a1);
  k273.add(b0);
  k273.add(b1);
  zf::S res274;
  if (rt.look(k273, res274)) return res274;
  const zf::S s276 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p282 = zf::Path::cat(a0, K[3]);
  zf::S s275;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, s276); it277.next();) {
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      const zf::S s283 = r13(rt, p282, a1, t279, b1);
      const zf::S r281 = s283;
      acc280.add(r281);
    }
    s275 = acc280.done();
  }
  const zf::S s285 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p291 = zf::Path::cat(a0, K[4]);
  zf::S s284;
  {
    zf::Acc acc289(st);
    for (zf::Arcs it286(st, s285); it286.next();) {
      rt.tick();
      const zf::Label h287 = it286.label;
      const zf::S t288 = it286.target;
      const zf::S s292 = r21(rt, p291, a1, t288, b1);
      const zf::S r290 = s292;
      acc289.add(r290);
    }
    s284 = acc289.done();
  }
  res274 = zf::mat(st, zf::uni(zf::base(s275), zf::base(s284)));
  rt.keep(k273, res274);
  return res274;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k293(-19);
  k293.add(a0);
  k293.add(a1);
  k293.add(b0);
  zf::S res294;
  if (rt.look(k293, res294)) return res294;
  const zf::S s296 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p302 = zf::Path::cat(a0, K[3]);
  zf::S s295;
  {
    zf::Acc acc300(st);
    for (zf::Arcs it297(st, s296); it297.next();) {
      rt.tick();
      const zf::Label h298 = it297.label;
      const zf::S t299 = it297.target;
      const zf::S s303 = r14(rt, p302, a1, t299);
      const zf::S r301 = s303;
      acc300.add(r301);
    }
    s295 = acc300.done();
  }
  const zf::S s305 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p311 = zf::Path::cat(a0, K[4]);
  zf::S s304;
  {
    zf::Acc acc309(st);
    for (zf::Arcs it306(st, s305); it306.next();) {
      rt.tick();
      const zf::Label h307 = it306.label;
      const zf::S t308 = it306.target;
      const zf::S s312 = r22(rt, p311, a1, t308);
      const zf::S r310 = s312;
      acc309.add(r310);
    }
    s304 = acc309.done();
  }
  res294 = zf::mat(st, zf::uni(zf::base(s295), zf::base(s304)));
  rt.keep(k293, res294);
  return res294;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k313(-20);
  k313.add(a0);
  k313.add(a1);
  k313.add(b0);
  zf::S res314;
  if (rt.look(k313, res314)) return res314;
  const zf::S s316 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p323 = zf::Path::cat(a0, K[3]);
  zf::S s315;
  {
    zf::Acc acc320(st);
    for (zf::Arcs it317(st, s316); it317.next();) {
      rt.tick();
      const zf::Label h318 = it317.label;
      const zf::S t319 = it317.target;
      zf::Key k322(-1200189571);
      k322.add(-359459047);
      k322.add(h318);
      k322.add(t319);
      k322.add(p323);
      k322.add(a1);
      zf::S r321;
      if (!rt.look(k322, r321)) {
        const zf::S s324 = r15(rt, p323, a1, t319);
        r321 = s324;
        rt.keep(k322, r321);
      }
      acc320.add(r321);
    }
    s315 = acc320.done();
  }
  const zf::S s326 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p333 = zf::Path::cat(a0, K[4]);
  zf::S s325;
  {
    zf::Acc acc330(st);
    for (zf::Arcs it327(st, s326); it327.next();) {
      rt.tick();
      const zf::Label h328 = it327.label;
      const zf::S t329 = it327.target;
      zf::Key k332(1167093347);
      k332.add(230764513);
      k332.add(h328);
      k332.add(t329);
      k332.add(p333);
      k332.add(a1);
      zf::S r331;
      if (!rt.look(k332, r331)) {
        const zf::S s334 = r23(rt, p333, a1, t329);
        r331 = s334;
        rt.keep(k332, r331);
      }
      acc330.add(r331);
    }
    s325 = acc330.done();
  }
  res314 = zf::mat(st, zf::uni(zf::base(s315), zf::base(s325)));
  rt.keep(k313, res314);
  return res314;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k335(-21);
  k335.add(a0);
  k335.add(a1);
  k335.add(a2);
  k335.add(b0);
  zf::S res336;
  if (rt.look(k335, res336)) return res336;
  const zf::S s338 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p345 = zf::Path::cat(a0, K[3]);
  zf::S s337;
  {
    zf::Acc acc342(st);
    for (zf::Arcs it339(st, s338); it339.next();) {
      rt.tick();
      const zf::Label h340 = it339.label;
      const zf::S t341 = it339.target;
      zf::Key k344(56049774);
      k344.add(-755235119);
      k344.add(h340);
      k344.add(t341);
      k344.add(p345);
      k344.add(a1);
      k344.add(a2);
      zf::S r343;
      if (!rt.look(k344, r343)) {
        const zf::S s346 = r16(rt, p345, a1, a2, t341);
        r343 = s346;
        rt.keep(k344, r343);
      }
      acc342.add(r343);
    }
    s337 = acc342.done();
  }
  const zf::S s348 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p355 = zf::Path::cat(a0, K[4]);
  zf::S s347;
  {
    zf::Acc acc352(st);
    for (zf::Arcs it349(st, s348); it349.next();) {
      rt.tick();
      const zf::Label h350 = it349.label;
      const zf::S t351 = it349.target;
      zf::Key k354(1911316957);
      k354.add(1666598681);
      k354.add(h350);
      k354.add(t351);
      k354.add(p355);
      k354.add(a1);
      k354.add(a2);
      zf::S r353;
      if (!rt.look(k354, r353)) {
        const zf::S s356 = r24(rt, p355, a1, a2, t351);
        r353 = s356;
        rt.keep(k354, r353);
      }
      acc352.add(r353);
    }
    s347 = acc352.done();
  }
  res336 = zf::mat(st, zf::uni(zf::base(s337), zf::base(s347)));
  rt.keep(k335, res336);
  return res336;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k357(-22);
  k357.add(a0);
  k357.add(a1);
  k357.add(b0);
  k357.add(b1);
  zf::S res358;
  if (rt.look(k357, res358)) return res358;
  const zf::S s359 = r12(rt, a0, K[5], K[1]);
  res358 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s359), zf::base(b1)), a1), a0));
  rt.keep(k357, res358);
  return res358;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k360(-23);
  k360.add(a0);
  k360.add(a1);
  k360.add(b0);
  zf::S res361;
  if (rt.look(k360, res361)) return res361;
  const zf::S s362 = st.unwrap(L[0], K[1]);
  const zf::S s363 = st.unwrap(b0, K[6]);
  const zf::S s364 = r25(rt, K[0], a1, a0, zf::mat(st, zf::sub(zf::base(s362), zf::base(s363))), b0);
  res361 = s364;
  rt.keep(k360, res361);
  return res361;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k365(-24);
  k365.add(a0);
  k365.add(a1);
  k365.add(b0);
  zf::S res366;
  if (rt.look(k365, res366)) return res366;
  const zf::S s367 = r26(rt, K[0], a1, a0, b0);
  res366 = s367;
  rt.keep(k365, res366);
  return res366;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k368(-25);
  k368.add(a0);
  k368.add(a1);
  k368.add(a2);
  k368.add(b0);
  zf::S res369;
  if (rt.look(k368, res369)) return res369;
  const zf::S s370 = st.unwrap(L[1], a1);
  const zf::S s371 = st.unwrap(s370, a0);
  const zf::S s372 = st.unwrap(L[1], a2);
  const zf::S s373 = st.unwrap(s372, a0);
  const zf::S s374 = st.unwrap(L[2], a2);
  const zf::S s375 = st.unwrap(s374, a0);
  const zf::S s376 = st.unwrap(L[2], a1);
  const zf::S s377 = st.unwrap(s376, a0);
  res369 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, a0), a1)), zf::mat(st, zf::wrap(zf::single(st, a2), a0)), zf::mat(st, zf::cat(zf::base(s371), s373)), zf::mat(st, zf::cat(zf::base(s371), s375)), zf::mat(st, zf::cat(zf::base(s377), s373)), zf::mat(st, zf::cat(zf::base(s377), s375))}));
  rt.keep(k368, res369);
  return res369;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k378(-26);
  k378.add(a0);
  k378.add(a1);
  k378.add(a2);
  k378.add(b0);
  k378.add(b1);
  zf::S res379;
  if (rt.look(k378, res379)) return res379;
  const zf::S s381 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p387 = zf::Path::cat(a0, K[3]);
  zf::S s380;
  {
    zf::Acc acc385(st);
    for (zf::Arcs it382(st, s381); it382.next();) {
      rt.tick();
      const zf::Label h383 = it382.label;
      const zf::S t384 = it382.target;
      const zf::S s388 = r25(rt, p387, a1, a2, t384, b1);
      const zf::S r386 = s388;
      acc385.add(r386);
    }
    s380 = acc385.done();
  }
  const zf::S s390 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p396 = zf::Path::cat(a0, K[4]);
  zf::S s389;
  {
    zf::Acc acc394(st);
    for (zf::Arcs it391(st, s390); it391.next();) {
      rt.tick();
      const zf::Label h392 = it391.label;
      const zf::S t393 = it391.target;
      const zf::S s397 = r27(rt, p396, a1, a2, t393, b1);
      const zf::S r395 = s397;
      acc394.add(r395);
    }
    s389 = acc394.done();
  }
  res379 = zf::mat(st, zf::uni(zf::base(s380), zf::base(s389)));
  rt.keep(k378, res379);
  return res379;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k398(-27);
  k398.add(a0);
  k398.add(a1);
  k398.add(a2);
  k398.add(b0);
  zf::S res399;
  if (rt.look(k398, res399)) return res399;
  const zf::S s401 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p408 = zf::Path::cat(a0, K[3]);
  zf::S s400;
  {
    zf::Acc acc405(st);
    for (zf::Arcs it402(st, s401); it402.next();) {
      rt.tick();
      const zf::Label h403 = it402.label;
      const zf::S t404 = it402.target;
      zf::Key k407(930054375);
      k407.add(-666373131);
      k407.add(h403);
      k407.add(t404);
      k407.add(p408);
      k407.add(a1);
      k407.add(a2);
      zf::S r406;
      if (!rt.look(k407, r406)) {
        const zf::S s409 = r26(rt, p408, a1, a2, t404);
        r406 = s409;
        rt.keep(k407, r406);
      }
      acc405.add(r406);
    }
    s400 = acc405.done();
  }
  const zf::S s411 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p418 = zf::Path::cat(a0, K[4]);
  zf::S s410;
  {
    zf::Acc acc415(st);
    for (zf::Arcs it412(st, s411); it412.next();) {
      rt.tick();
      const zf::Label h413 = it412.label;
      const zf::S t414 = it412.target;
      zf::Key k417(1662302959);
      k417.add(2058287979);
      k417.add(h413);
      k417.add(t414);
      k417.add(p418);
      k417.add(a1);
      k417.add(a2);
      zf::S r416;
      if (!rt.look(k417, r416)) {
        const zf::S s419 = r28(rt, p418, a1, a2, t414);
        r416 = s419;
        rt.keep(k417, r416);
      }
      acc415.add(r416);
    }
    s410 = acc415.done();
  }
  res399 = zf::mat(st, zf::uni(zf::base(s400), zf::base(s410)));
  rt.keep(k398, res399);
  return res399;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k420(-28);
  k420.add(a0);
  k420.add(a1);
  k420.add(a2);
  k420.add(b0);
  k420.add(b1);
  zf::S res421;
  if (rt.look(k420, res421)) return res421;
  const zf::S s423 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p429 = zf::Path::cat(a0, K[3]);
  zf::S s422;
  {
    zf::Acc acc427(st);
    for (zf::Arcs it424(st, s423); it424.next();) {
      rt.tick();
      const zf::Label h425 = it424.label;
      const zf::S t426 = it424.target;
      const zf::S s430 = r25(rt, p429, a1, a2, t426, b1);
      const zf::S r428 = s430;
      acc427.add(r428);
    }
    s422 = acc427.done();
  }
  const zf::S s432 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p438 = zf::Path::cat(a0, K[4]);
  zf::S s431;
  {
    zf::Acc acc436(st);
    for (zf::Arcs it433(st, s432); it433.next();) {
      rt.tick();
      const zf::Label h434 = it433.label;
      const zf::S t435 = it433.target;
      const zf::S s439 = r29(rt, p438, a1, a2, t435, b1);
      const zf::S r437 = s439;
      acc436.add(r437);
    }
    s431 = acc436.done();
  }
  res421 = zf::mat(st, zf::uni(zf::base(s422), zf::base(s431)));
  rt.keep(k420, res421);
  return res421;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k440(-29);
  k440.add(a0);
  k440.add(a1);
  k440.add(a2);
  k440.add(b0);
  zf::S res441;
  if (rt.look(k440, res441)) return res441;
  const zf::S s443 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p450 = zf::Path::cat(a0, K[3]);
  zf::S s442;
  {
    zf::Acc acc447(st);
    for (zf::Arcs it444(st, s443); it444.next();) {
      rt.tick();
      const zf::Label h445 = it444.label;
      const zf::S t446 = it444.target;
      zf::Key k449(-385940104);
      k449.add(2120294475);
      k449.add(h445);
      k449.add(t446);
      k449.add(p450);
      k449.add(a1);
      k449.add(a2);
      zf::S r448;
      if (!rt.look(k449, r448)) {
        const zf::S s451 = r26(rt, p450, a1, a2, t446);
        r448 = s451;
        rt.keep(k449, r448);
      }
      acc447.add(r448);
    }
    s442 = acc447.done();
  }
  const zf::S s453 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p460 = zf::Path::cat(a0, K[4]);
  zf::S s452;
  {
    zf::Acc acc457(st);
    for (zf::Arcs it454(st, s453); it454.next();) {
      rt.tick();
      const zf::Label h455 = it454.label;
      const zf::S t456 = it454.target;
      zf::Key k459(-1461028183);
      k459.add(73956627);
      k459.add(h455);
      k459.add(t456);
      k459.add(p460);
      k459.add(a1);
      k459.add(a2);
      zf::S r458;
      if (!rt.look(k459, r458)) {
        const zf::S s461 = r30(rt, p460, a1, a2, t456);
        r458 = s461;
        rt.keep(k459, r458);
      }
      acc457.add(r458);
    }
    s452 = acc457.done();
  }
  res441 = zf::mat(st, zf::uni(zf::base(s442), zf::base(s452)));
  rt.keep(k440, res441);
  return res441;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k462(-30);
  k462.add(a0);
  k462.add(a1);
  k462.add(a2);
  k462.add(b0);
  k462.add(b1);
  zf::S res463;
  if (rt.look(k462, res463)) return res463;
  const zf::S s464 = r12(rt, a0, K[6], K[1]);
  const zf::Path p465 = zf::Path::cat(a1, a2);
  res463 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s464), zf::base(b1)), p465), a0));
  rt.keep(k462, res463);
  return res463;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k466(-31);
  k466.add(a0);
  k466.add(a1);
  k466.add(a2);
  k466.add(b0);
  zf::S res467;
  if (rt.look(k466, res467)) return res467;
  const zf::S s468 = st.unwrap(L[0], K[1]);
  const zf::S s469 = st.unwrap(b0, K[1]);
  const zf::S s470 = r31(rt, K[0], a1, a2, a0, zf::mat(st, zf::sub(zf::base(s468), zf::base(s469))), b0);
  res467 = s470;
  rt.keep(k466, res467);
  return res467;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k471(-32);
  k471.add(a0);
  k471.add(a1);
  k471.add(a2);
  k471.add(a3);
  k471.add(b0);
  k471.add(b1);
  zf::S res472;
  if (rt.look(k471, res472)) return res472;
  const zf::S s474 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p481 = zf::Path::cat(a0, K[3]);
  zf::S s473;
  {
    zf::Acc acc478(st);
    for (zf::Arcs it475(st, s474); it475.next();) {
      rt.tick();
      const zf::Label h476 = it475.label;
      const zf::S t477 = it475.target;
      zf::Key k480(-774993087);
      k480.add(-958242873);
      k480.add(h476);
      k480.add(t477);
      k480.add(p481);
      k480.add(a1);
      k480.add(a2);
      k480.add(a3);
      k480.add(b1);
      zf::S r479;
      if (!rt.look(k480, r479)) {
        const zf::S s482 = r31(rt, p481, a1, a2, a3, t477, b1);
        r479 = s482;
        rt.keep(k480, r479);
      }
      acc478.add(r479);
    }
    s473 = acc478.done();
  }
  const zf::S s484 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p491 = zf::Path::cat(a0, K[4]);
  zf::S s483;
  {
    zf::Acc acc488(st);
    for (zf::Arcs it485(st, s484); it485.next();) {
      rt.tick();
      const zf::Label h486 = it485.label;
      const zf::S t487 = it485.target;
      zf::Key k490(2045337941);
      k490.add(318570013);
      k490.add(h486);
      k490.add(t487);
      k490.add(p491);
      k490.add(a1);
      k490.add(a2);
      k490.add(a3);
      k490.add(b1);
      zf::S r489;
      if (!rt.look(k490, r489)) {
        const zf::S s492 = r32(rt, p491, a1, a2, a3, t487, b1);
        r489 = s492;
        rt.keep(k490, r489);
      }
      acc488.add(r489);
    }
    s483 = acc488.done();
  }
  res472 = zf::mat(st, zf::uni(zf::base(s473), zf::base(s483)));
  rt.keep(k471, res472);
  return res472;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k493(-33);
  k493.add(a0);
  k493.add(a1);
  k493.add(a2);
  k493.add(a3);
  k493.add(b0);
  k493.add(b1);
  zf::S res494;
  if (rt.look(k493, res494)) return res494;
  const zf::S s496 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p503 = zf::Path::cat(a0, K[3]);
  zf::S s495;
  {
    zf::Acc acc500(st);
    for (zf::Arcs it497(st, s496); it497.next();) {
      rt.tick();
      const zf::Label h498 = it497.label;
      const zf::S t499 = it497.target;
      zf::Key k502(-231752243);
      k502.add(1999587581);
      k502.add(h498);
      k502.add(t499);
      k502.add(p503);
      k502.add(a1);
      k502.add(a2);
      k502.add(a3);
      k502.add(b1);
      zf::S r501;
      if (!rt.look(k502, r501)) {
        const zf::S s504 = r31(rt, p503, a1, a2, a3, t499, b1);
        r501 = s504;
        rt.keep(k502, r501);
      }
      acc500.add(r501);
    }
    s495 = acc500.done();
  }
  const zf::S s506 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p513 = zf::Path::cat(a0, K[4]);
  zf::S s505;
  {
    zf::Acc acc510(st);
    for (zf::Arcs it507(st, s506); it507.next();) {
      rt.tick();
      const zf::Label h508 = it507.label;
      const zf::S t509 = it507.target;
      zf::Key k512(-32886697);
      k512.add(-1835091451);
      k512.add(h508);
      k512.add(t509);
      k512.add(p513);
      k512.add(a1);
      k512.add(a2);
      k512.add(a3);
      k512.add(b1);
      zf::S r511;
      if (!rt.look(k512, r511)) {
        const zf::S s514 = r33(rt, p513, a1, a2, a3, t509, b1);
        r511 = s514;
        rt.keep(k512, r511);
      }
      acc510.add(r511);
    }
    s505 = acc510.done();
  }
  res494 = zf::mat(st, zf::uni(zf::base(s495), zf::base(s505)));
  rt.keep(k493, res494);
  return res494;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k515(-34);
  k515.add(a0);
  k515.add(a1);
  k515.add(a2);
  k515.add(a3);
  k515.add(b0);
  k515.add(b1);
  zf::S res516;
  if (rt.look(k515, res516)) return res516;
  const zf::S s517 = st.unwrap(L[0], K[1]);
  const zf::S s518 = r16(rt, K[0], K[1], a0, s517);
  const zf::Path p519 = zf::Path::cat(a1, a2);
  const zf::Path p520 = zf::Path::cat(p519, a3);
  res516 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::inter(zf::base(s518), zf::cat(zf::base(s517), s517)), zf::base(b1)), p520), a0));
  rt.keep(k515, res516);
  return res516;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(L[0], K[1]);
  const zf::S s2 = st.unwrap(zf::kEmpty, K[2]);
  const zf::S s3 = r0(rt, K[0], zf::mat(st, zf::sub(zf::base(s1), zf::base(s2))));
  const zf::S s4 = r1(rt, K[0], s3);
  const zf::S s5 = r2(rt, K[0], s4);
  const zf::S s6 = r3(rt, K[0], s5);
  return s6;
}
}

static const zf::Program programs[] = {
  {"02d889ae808a6ea71c36", &p0::run, 7, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
