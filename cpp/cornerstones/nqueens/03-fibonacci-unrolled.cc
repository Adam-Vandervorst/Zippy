// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key b3d1e1c774e92bcd038c
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.1"
//   K[2] = "0.0.0.1.1"
//   K[3] = "0"
//   K[4] = "1"
//   K[5] = "0.0.1.1"
//   K[6] = "0.1.0.1.1"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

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
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r53(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r58(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r62(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r66(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r73(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r75(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r76(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r77(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r78(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r79(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r80(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r81(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r82(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r83(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r84(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r85(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r86(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r87(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r88(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r89(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r90(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r91(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r92(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r93(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r94(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r95(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r96(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r97(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r98(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r99(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r100(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r101(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r102(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r103(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r104(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r105(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r106(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r107(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r108(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r109(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r110(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r111(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r112(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r113(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r114(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r115(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r116(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k24(-1);
  k24.add(a0);
  k24.add(b0);
  zf::S res25;
  if (rt.look(k24, res25)) return res25;
  const zf::S s27 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p33 = zf::Path::cat(a0, K[3]);
  zf::S s26;
  {
    zf::Acc acc31(st);
    for (zf::Arcs it28(st, s27); it28.next();) {
      rt.tick();
      const zf::Label h29 = it28.label;
      const zf::S t30 = it28.target;
      const zf::S s34 = r5(rt, p33, t30);
      const zf::S r32 = s34;
      acc31.add(r32);
    }
    s26 = acc31.done();
  }
  const zf::S s36 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p42 = zf::Path::cat(a0, K[4]);
  zf::S s35;
  {
    zf::Acc acc40(st);
    for (zf::Arcs it37(st, s36); it37.next();) {
      rt.tick();
      const zf::Label h38 = it37.label;
      const zf::S t39 = it37.target;
      const zf::S s43 = r6(rt, p42, t39);
      const zf::S r41 = s43;
      acc40.add(r41);
    }
    s35 = acc40.done();
  }
  res25 = zf::mat(st, zf::uni(zf::base(s26), zf::base(s35)));
  rt.keep(k24, res25);
  return res25;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k44(-2);
  k44.add(a0);
  k44.add(b0);
  zf::S res45;
  if (rt.look(k44, res45)) return res45;
  const zf::S s47 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p53 = zf::Path::cat(a0, K[3]);
  zf::S s46;
  {
    zf::Acc acc51(st);
    for (zf::Arcs it48(st, s47); it48.next();) {
      rt.tick();
      const zf::Label h49 = it48.label;
      const zf::S t50 = it48.target;
      const zf::S s54 = r7(rt, p53, t50);
      const zf::S r52 = s54;
      acc51.add(r52);
    }
    s46 = acc51.done();
  }
  const zf::S s56 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p62 = zf::Path::cat(a0, K[4]);
  zf::S s55;
  {
    zf::Acc acc60(st);
    for (zf::Arcs it57(st, s56); it57.next();) {
      rt.tick();
      const zf::Label h58 = it57.label;
      const zf::S t59 = it57.target;
      const zf::S s63 = r8(rt, p62, t59);
      const zf::S r61 = s63;
      acc60.add(r61);
    }
    s55 = acc60.done();
  }
  res45 = zf::mat(st, zf::uni(zf::base(s46), zf::base(s55)));
  rt.keep(k44, res45);
  return res45;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k64(-3);
  k64.add(a0);
  k64.add(b0);
  zf::S res65;
  if (rt.look(k64, res65)) return res65;
  const zf::S s67 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p73 = zf::Path::cat(a0, K[3]);
  zf::S s66;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, s67); it68.next();) {
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      const zf::S s74 = r9(rt, p73, t70);
      const zf::S r72 = s74;
      acc71.add(r72);
    }
    s66 = acc71.done();
  }
  const zf::S s76 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p82 = zf::Path::cat(a0, K[4]);
  zf::S s75;
  {
    zf::Acc acc80(st);
    for (zf::Arcs it77(st, s76); it77.next();) {
      rt.tick();
      const zf::Label h78 = it77.label;
      const zf::S t79 = it77.target;
      const zf::S s83 = r10(rt, p82, t79);
      const zf::S r81 = s83;
      acc80.add(r81);
    }
    s75 = acc80.done();
  }
  res65 = zf::mat(st, zf::uni(zf::base(s66), zf::base(s75)));
  rt.keep(k64, res65);
  return res65;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k84(-4);
  k84.add(a0);
  k84.add(b0);
  zf::S res85;
  if (rt.look(k84, res85)) return res85;
  const zf::S s87 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p93 = zf::Path::cat(a0, K[3]);
  zf::S s86;
  {
    zf::Acc acc91(st);
    for (zf::Arcs it88(st, s87); it88.next();) {
      rt.tick();
      const zf::Label h89 = it88.label;
      const zf::S t90 = it88.target;
      const zf::S s94 = r11(rt, p93, t90);
      const zf::S r92 = s94;
      acc91.add(r92);
    }
    s86 = acc91.done();
  }
  const zf::S s96 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p102 = zf::Path::cat(a0, K[4]);
  zf::S s95;
  {
    zf::Acc acc100(st);
    for (zf::Arcs it97(st, s96); it97.next();) {
      rt.tick();
      const zf::Label h98 = it97.label;
      const zf::S t99 = it97.target;
      const zf::S s103 = r12(rt, p102, t99);
      const zf::S r101 = s103;
      acc100.add(r101);
    }
    s95 = acc100.done();
  }
  res85 = zf::mat(st, zf::uni(zf::base(s86), zf::base(s95)));
  rt.keep(k84, res85);
  return res85;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k104(-5);
  k104.add(a0);
  k104.add(b0);
  zf::S res105;
  if (rt.look(k104, res105)) return res105;
  const zf::S s107 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p113 = zf::Path::cat(a0, K[3]);
  zf::S s106;
  {
    zf::Acc acc111(st);
    for (zf::Arcs it108(st, s107); it108.next();) {
      rt.tick();
      const zf::Label h109 = it108.label;
      const zf::S t110 = it108.target;
      const zf::S s114 = r11(rt, p113, t110);
      const zf::S r112 = s114;
      acc111.add(r112);
    }
    s106 = acc111.done();
  }
  const zf::S s116 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p122 = zf::Path::cat(a0, K[4]);
  zf::S s115;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, s116); it117.next();) {
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      const zf::S s123 = r13(rt, p122, t119);
      const zf::S r121 = s123;
      acc120.add(r121);
    }
    s115 = acc120.done();
  }
  res105 = zf::mat(st, zf::uni(zf::base(s106), zf::base(s115)));
  rt.keep(k104, res105);
  return res105;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k124(-6);
  k124.add(a0);
  k124.add(b0);
  zf::S res125;
  if (rt.look(k124, res125)) return res125;
  const zf::S s127 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p133 = zf::Path::cat(a0, K[3]);
  zf::S s126;
  {
    zf::Acc acc131(st);
    for (zf::Arcs it128(st, s127); it128.next();) {
      rt.tick();
      const zf::Label h129 = it128.label;
      const zf::S t130 = it128.target;
      const zf::S s134 = r14(rt, p133, t130);
      const zf::S r132 = s134;
      acc131.add(r132);
    }
    s126 = acc131.done();
  }
  const zf::S s136 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p142 = zf::Path::cat(a0, K[4]);
  zf::S s135;
  {
    zf::Acc acc140(st);
    for (zf::Arcs it137(st, s136); it137.next();) {
      rt.tick();
      const zf::Label h138 = it137.label;
      const zf::S t139 = it137.target;
      const zf::S s143 = r15(rt, p142, t139);
      const zf::S r141 = s143;
      acc140.add(r141);
    }
    s135 = acc140.done();
  }
  res125 = zf::mat(st, zf::uni(zf::base(s126), zf::base(s135)));
  rt.keep(k124, res125);
  return res125;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k144(-7);
  k144.add(a0);
  k144.add(b0);
  zf::S res145;
  if (rt.look(k144, res145)) return res145;
  const zf::S s147 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p153 = zf::Path::cat(a0, K[3]);
  zf::S s146;
  {
    zf::Acc acc151(st);
    for (zf::Arcs it148(st, s147); it148.next();) {
      rt.tick();
      const zf::Label h149 = it148.label;
      const zf::S t150 = it148.target;
      const zf::S s154 = r14(rt, p153, t150);
      const zf::S r152 = s154;
      acc151.add(r152);
    }
    s146 = acc151.done();
  }
  const zf::S s156 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p162 = zf::Path::cat(a0, K[4]);
  zf::S s155;
  {
    zf::Acc acc160(st);
    for (zf::Arcs it157(st, s156); it157.next();) {
      rt.tick();
      const zf::Label h158 = it157.label;
      const zf::S t159 = it157.target;
      const zf::S s163 = r16(rt, p162, t159);
      const zf::S r161 = s163;
      acc160.add(r161);
    }
    s155 = acc160.done();
  }
  res145 = zf::mat(st, zf::uni(zf::base(s146), zf::base(s155)));
  rt.keep(k144, res145);
  return res145;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k164(-8);
  k164.add(a0);
  k164.add(b0);
  zf::S res165;
  if (rt.look(k164, res165)) return res165;
  const zf::S s167 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p173 = zf::Path::cat(a0, K[3]);
  zf::S s166;
  {
    zf::Acc acc171(st);
    for (zf::Arcs it168(st, s167); it168.next();) {
      rt.tick();
      const zf::Label h169 = it168.label;
      const zf::S t170 = it168.target;
      const zf::S s174 = r17(rt, p173, t170);
      const zf::S r172 = s174;
      acc171.add(r172);
    }
    s166 = acc171.done();
  }
  const zf::S s176 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p182 = zf::Path::cat(a0, K[4]);
  zf::S s175;
  {
    zf::Acc acc180(st);
    for (zf::Arcs it177(st, s176); it177.next();) {
      rt.tick();
      const zf::Label h178 = it177.label;
      const zf::S t179 = it177.target;
      const zf::S s183 = r18(rt, p182, t179);
      const zf::S r181 = s183;
      acc180.add(r181);
    }
    s175 = acc180.done();
  }
  res165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s175)));
  rt.keep(k164, res165);
  return res165;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k184(-9);
  k184.add(a0);
  k184.add(b0);
  zf::S res185;
  if (rt.look(k184, res185)) return res185;
  const zf::S s187 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p193 = zf::Path::cat(a0, K[3]);
  zf::S s186;
  {
    zf::Acc acc191(st);
    for (zf::Arcs it188(st, s187); it188.next();) {
      rt.tick();
      const zf::Label h189 = it188.label;
      const zf::S t190 = it188.target;
      const zf::S s194 = r17(rt, p193, t190);
      const zf::S r192 = s194;
      acc191.add(r192);
    }
    s186 = acc191.done();
  }
  const zf::S s196 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p202 = zf::Path::cat(a0, K[4]);
  zf::S s195;
  {
    zf::Acc acc200(st);
    for (zf::Arcs it197(st, s196); it197.next();) {
      rt.tick();
      const zf::Label h198 = it197.label;
      const zf::S t199 = it197.target;
      const zf::S s203 = r19(rt, p202, t199);
      const zf::S r201 = s203;
      acc200.add(r201);
    }
    s195 = acc200.done();
  }
  res185 = zf::mat(st, zf::uni(zf::base(s186), zf::base(s195)));
  rt.keep(k184, res185);
  return res185;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k204(-10);
  k204.add(a0);
  k204.add(b0);
  zf::S res205;
  if (rt.look(k204, res205)) return res205;
  const zf::S s207 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p213 = zf::Path::cat(a0, K[3]);
  zf::S s206;
  {
    zf::Acc acc211(st);
    for (zf::Arcs it208(st, s207); it208.next();) {
      rt.tick();
      const zf::Label h209 = it208.label;
      const zf::S t210 = it208.target;
      const zf::S s214 = r20(rt, p213, t210);
      const zf::S r212 = s214;
      acc211.add(r212);
    }
    s206 = acc211.done();
  }
  const zf::S s216 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p222 = zf::Path::cat(a0, K[4]);
  zf::S s215;
  {
    zf::Acc acc220(st);
    for (zf::Arcs it217(st, s216); it217.next();) {
      rt.tick();
      const zf::Label h218 = it217.label;
      const zf::S t219 = it217.target;
      const zf::S s223 = r21(rt, p222, t219);
      const zf::S r221 = s223;
      acc220.add(r221);
    }
    s215 = acc220.done();
  }
  res205 = zf::mat(st, zf::uni(zf::base(s206), zf::base(s215)));
  rt.keep(k204, res205);
  return res205;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k224(-11);
  k224.add(a0);
  k224.add(b0);
  zf::S res225;
  if (rt.look(k224, res225)) return res225;
  const zf::S s227 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p233 = zf::Path::cat(a0, K[3]);
  zf::S s226;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, s227); it228.next();) {
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      const zf::S s234 = r20(rt, p233, t230);
      const zf::S r232 = s234;
      acc231.add(r232);
    }
    s226 = acc231.done();
  }
  const zf::S s236 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p242 = zf::Path::cat(a0, K[4]);
  zf::S s235;
  {
    zf::Acc acc240(st);
    for (zf::Arcs it237(st, s236); it237.next();) {
      rt.tick();
      const zf::Label h238 = it237.label;
      const zf::S t239 = it237.target;
      const zf::S s243 = r22(rt, p242, t239);
      const zf::S r241 = s243;
      acc240.add(r241);
    }
    s235 = acc240.done();
  }
  res225 = zf::mat(st, zf::uni(zf::base(s226), zf::base(s235)));
  rt.keep(k224, res225);
  return res225;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k244(-12);
  k244.add(a0);
  k244.add(b0);
  zf::S res245;
  if (rt.look(k244, res245)) return res245;
  const zf::S s247 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p253 = zf::Path::cat(a0, K[3]);
  zf::S s246;
  {
    zf::Acc acc251(st);
    for (zf::Arcs it248(st, s247); it248.next();) {
      rt.tick();
      const zf::Label h249 = it248.label;
      const zf::S t250 = it248.target;
      const zf::S s254 = r23(rt, p253, t250);
      const zf::S r252 = s254;
      acc251.add(r252);
    }
    s246 = acc251.done();
  }
  const zf::S s256 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p262 = zf::Path::cat(a0, K[4]);
  zf::S s255;
  {
    zf::Acc acc260(st);
    for (zf::Arcs it257(st, s256); it257.next();) {
      rt.tick();
      const zf::Label h258 = it257.label;
      const zf::S t259 = it257.target;
      const zf::S s263 = r24(rt, p262, t259);
      const zf::S r261 = s263;
      acc260.add(r261);
    }
    s255 = acc260.done();
  }
  res245 = zf::mat(st, zf::uni(zf::base(s246), zf::base(s255)));
  rt.keep(k244, res245);
  return res245;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k264(-13);
  k264.add(a0);
  k264.add(b0);
  zf::S res265;
  if (rt.look(k264, res265)) return res265;
  const zf::S s267 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p273 = zf::Path::cat(a0, K[3]);
  zf::S s266;
  {
    zf::Acc acc271(st);
    for (zf::Arcs it268(st, s267); it268.next();) {
      rt.tick();
      const zf::Label h269 = it268.label;
      const zf::S t270 = it268.target;
      const zf::S s274 = r23(rt, p273, t270);
      const zf::S r272 = s274;
      acc271.add(r272);
    }
    s266 = acc271.done();
  }
  const zf::S s276 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p282 = zf::Path::cat(a0, K[4]);
  zf::S s275;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, s276); it277.next();) {
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      const zf::S s283 = r13(rt, p282, t279);
      const zf::S r281 = s283;
      acc280.add(r281);
    }
    s275 = acc280.done();
  }
  res265 = zf::mat(st, zf::uni(zf::base(s266), zf::base(s275)));
  rt.keep(k264, res265);
  return res265;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k284(-14);
  k284.add(a0);
  k284.add(b0);
  zf::S res285;
  if (rt.look(k284, res285)) return res285;
  const zf::S s287 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p293 = zf::Path::cat(K[0], K[3]);
  zf::S s286;
  {
    zf::Acc acc291(st);
    for (zf::Arcs it288(st, s287); it288.next();) {
      rt.tick();
      const zf::Label h289 = it288.label;
      const zf::S t290 = it288.target;
      const zf::S s294 = r25(rt, p293, a0, t290);
      const zf::S r292 = s294;
      acc291.add(r292);
    }
    s286 = acc291.done();
  }
  const zf::S s296 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p302 = zf::Path::cat(K[0], K[4]);
  zf::S s295;
  {
    zf::Acc acc300(st);
    for (zf::Arcs it297(st, s296); it297.next();) {
      rt.tick();
      const zf::Label h298 = it297.label;
      const zf::S t299 = it297.target;
      const zf::S s303 = r26(rt, p302, a0, t299);
      const zf::S r301 = s303;
      acc300.add(r301);
    }
    s295 = acc300.done();
  }
  res285 = zf::mat(st, zf::uni(zf::base(s286), zf::base(s295)));
  rt.keep(k284, res285);
  return res285;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k304(-15);
  k304.add(a0);
  k304.add(b0);
  zf::S res305;
  if (rt.look(k304, res305)) return res305;
  const zf::S s307 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p313 = zf::Path::cat(a0, K[3]);
  zf::S s306;
  {
    zf::Acc acc311(st);
    for (zf::Arcs it308(st, s307); it308.next();) {
      rt.tick();
      const zf::Label h309 = it308.label;
      const zf::S t310 = it308.target;
      const zf::S s314 = r27(rt, p313, t310);
      const zf::S r312 = s314;
      acc311.add(r312);
    }
    s306 = acc311.done();
  }
  const zf::S s316 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p322 = zf::Path::cat(a0, K[4]);
  zf::S s315;
  {
    zf::Acc acc320(st);
    for (zf::Arcs it317(st, s316); it317.next();) {
      rt.tick();
      const zf::Label h318 = it317.label;
      const zf::S t319 = it317.target;
      const zf::S s323 = r28(rt, p322, t319);
      const zf::S r321 = s323;
      acc320.add(r321);
    }
    s315 = acc320.done();
  }
  res305 = zf::mat(st, zf::uni(zf::base(s306), zf::base(s315)));
  rt.keep(k304, res305);
  return res305;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k324(-16);
  k324.add(a0);
  k324.add(b0);
  zf::S res325;
  if (rt.look(k324, res325)) return res325;
  const zf::S s327 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p333 = zf::Path::cat(a0, K[3]);
  zf::S s326;
  {
    zf::Acc acc331(st);
    for (zf::Arcs it328(st, s327); it328.next();) {
      rt.tick();
      const zf::Label h329 = it328.label;
      const zf::S t330 = it328.target;
      const zf::S s334 = r27(rt, p333, t330);
      const zf::S r332 = s334;
      acc331.add(r332);
    }
    s326 = acc331.done();
  }
  const zf::S s336 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p342 = zf::Path::cat(a0, K[4]);
  zf::S s335;
  {
    zf::Acc acc340(st);
    for (zf::Arcs it337(st, s336); it337.next();) {
      rt.tick();
      const zf::Label h338 = it337.label;
      const zf::S t339 = it337.target;
      const zf::S s343 = r16(rt, p342, t339);
      const zf::S r341 = s343;
      acc340.add(r341);
    }
    s335 = acc340.done();
  }
  res325 = zf::mat(st, zf::uni(zf::base(s326), zf::base(s335)));
  rt.keep(k324, res325);
  return res325;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k344(-17);
  k344.add(a0);
  k344.add(b0);
  zf::S res345;
  if (rt.look(k344, res345)) return res345;
  const zf::S s346 = r29(rt, a0, K[2], K[1]);
  res345 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s346), zf::base(zf::kEmpty)), K[0]), a0));
  rt.keep(k344, res345);
  return res345;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k347(-18);
  k347.add(a0);
  k347.add(b0);
  zf::S res348;
  if (rt.look(k347, res348)) return res348;
  const zf::S s350 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p356 = zf::Path::cat(a0, K[3]);
  zf::S s349;
  {
    zf::Acc acc354(st);
    for (zf::Arcs it351(st, s350); it351.next();) {
      rt.tick();
      const zf::Label h352 = it351.label;
      const zf::S t353 = it351.target;
      const zf::S s357 = r30(rt, p356, t353);
      const zf::S r355 = s357;
      acc354.add(r355);
    }
    s349 = acc354.done();
  }
  const zf::S s359 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p365 = zf::Path::cat(a0, K[4]);
  zf::S s358;
  {
    zf::Acc acc363(st);
    for (zf::Arcs it360(st, s359); it360.next();) {
      rt.tick();
      const zf::Label h361 = it360.label;
      const zf::S t362 = it360.target;
      const zf::S s366 = r31(rt, p365, t362);
      const zf::S r364 = s366;
      acc363.add(r364);
    }
    s358 = acc363.done();
  }
  res348 = zf::mat(st, zf::uni(zf::base(s349), zf::base(s358)));
  rt.keep(k347, res348);
  return res348;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k367(-19);
  k367.add(a0);
  k367.add(b0);
  zf::S res368;
  if (rt.look(k367, res368)) return res368;
  const zf::S s370 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p376 = zf::Path::cat(a0, K[3]);
  zf::S s369;
  {
    zf::Acc acc374(st);
    for (zf::Arcs it371(st, s370); it371.next();) {
      rt.tick();
      const zf::Label h372 = it371.label;
      const zf::S t373 = it371.target;
      const zf::S s377 = r30(rt, p376, t373);
      const zf::S r375 = s377;
      acc374.add(r375);
    }
    s369 = acc374.done();
  }
  const zf::S s379 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p385 = zf::Path::cat(a0, K[4]);
  zf::S s378;
  {
    zf::Acc acc383(st);
    for (zf::Arcs it380(st, s379); it380.next();) {
      rt.tick();
      const zf::Label h381 = it380.label;
      const zf::S t382 = it380.target;
      const zf::S s386 = r19(rt, p385, t382);
      const zf::S r384 = s386;
      acc383.add(r384);
    }
    s378 = acc383.done();
  }
  res368 = zf::mat(st, zf::uni(zf::base(s369), zf::base(s378)));
  rt.keep(k367, res368);
  return res368;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k387(-20);
  k387.add(a0);
  k387.add(b0);
  zf::S res388;
  if (rt.look(k387, res388)) return res388;
  const zf::S s389 = st.unwrap(L[0], K[1]);
  const zf::S s390 = st.unwrap(b0, K[5]);
  const zf::S s391 = r32(rt, K[0], a0, zf::mat(st, zf::sub(zf::base(s389), zf::base(s390))), b0);
  res388 = s391;
  rt.keep(k387, res388);
  return res388;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k392(-21);
  k392.add(a0);
  k392.add(b0);
  zf::S res393;
  if (rt.look(k392, res393)) return res393;
  const zf::S s395 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p401 = zf::Path::cat(a0, K[3]);
  zf::S s394;
  {
    zf::Acc acc399(st);
    for (zf::Arcs it396(st, s395); it396.next();) {
      rt.tick();
      const zf::Label h397 = it396.label;
      const zf::S t398 = it396.target;
      const zf::S s402 = r33(rt, p401, t398);
      const zf::S r400 = s402;
      acc399.add(r400);
    }
    s394 = acc399.done();
  }
  const zf::S s404 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p410 = zf::Path::cat(a0, K[4]);
  zf::S s403;
  {
    zf::Acc acc408(st);
    for (zf::Arcs it405(st, s404); it405.next();) {
      rt.tick();
      const zf::Label h406 = it405.label;
      const zf::S t407 = it405.target;
      const zf::S s411 = r34(rt, p410, t407);
      const zf::S r409 = s411;
      acc408.add(r409);
    }
    s403 = acc408.done();
  }
  res393 = zf::mat(st, zf::uni(zf::base(s394), zf::base(s403)));
  rt.keep(k392, res393);
  return res393;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k412(-22);
  k412.add(a0);
  k412.add(b0);
  zf::S res413;
  if (rt.look(k412, res413)) return res413;
  const zf::S s415 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p421 = zf::Path::cat(a0, K[3]);
  zf::S s414;
  {
    zf::Acc acc419(st);
    for (zf::Arcs it416(st, s415); it416.next();) {
      rt.tick();
      const zf::Label h417 = it416.label;
      const zf::S t418 = it416.target;
      const zf::S s422 = r33(rt, p421, t418);
      const zf::S r420 = s422;
      acc419.add(r420);
    }
    s414 = acc419.done();
  }
  const zf::S s424 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p430 = zf::Path::cat(a0, K[4]);
  zf::S s423;
  {
    zf::Acc acc428(st);
    for (zf::Arcs it425(st, s424); it425.next();) {
      rt.tick();
      const zf::Label h426 = it425.label;
      const zf::S t427 = it425.target;
      const zf::S s431 = r22(rt, p430, t427);
      const zf::S r429 = s431;
      acc428.add(r429);
    }
    s423 = acc428.done();
  }
  res413 = zf::mat(st, zf::uni(zf::base(s414), zf::base(s423)));
  rt.keep(k412, res413);
  return res413;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k432(-23);
  k432.add(a0);
  k432.add(b0);
  zf::S res433;
  if (rt.look(k432, res433)) return res433;
  const zf::S s434 = r35(rt, K[0], a0, b0);
  res433 = s434;
  rt.keep(k432, res433);
  return res433;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k435(-24);
  k435.add(a0);
  k435.add(b0);
  zf::S res436;
  if (rt.look(k435, res436)) return res436;
  const zf::S s438 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p444 = zf::Path::cat(a0, K[3]);
  zf::S s437;
  {
    zf::Acc acc442(st);
    for (zf::Arcs it439(st, s438); it439.next();) {
      rt.tick();
      const zf::Label h440 = it439.label;
      const zf::S t441 = it439.target;
      const zf::S s445 = r36(rt, p444, t441);
      const zf::S r443 = s445;
      acc442.add(r443);
    }
    s437 = acc442.done();
  }
  const zf::S s447 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p453 = zf::Path::cat(a0, K[4]);
  zf::S s446;
  {
    zf::Acc acc451(st);
    for (zf::Arcs it448(st, s447); it448.next();) {
      rt.tick();
      const zf::Label h449 = it448.label;
      const zf::S t450 = it448.target;
      const zf::S s454 = r37(rt, p453, t450);
      const zf::S r452 = s454;
      acc451.add(r452);
    }
    s446 = acc451.done();
  }
  res436 = zf::mat(st, zf::uni(zf::base(s437), zf::base(s446)));
  rt.keep(k435, res436);
  return res436;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k455(-25);
  k455.add(a0);
  k455.add(b0);
  zf::S res456;
  if (rt.look(k455, res456)) return res456;
  const zf::S s458 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p464 = zf::Path::cat(a0, K[3]);
  zf::S s457;
  {
    zf::Acc acc462(st);
    for (zf::Arcs it459(st, s458); it459.next();) {
      rt.tick();
      const zf::Label h460 = it459.label;
      const zf::S t461 = it459.target;
      const zf::S s465 = r36(rt, p464, t461);
      const zf::S r463 = s465;
      acc462.add(r463);
    }
    s457 = acc462.done();
  }
  const zf::S s467 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p473 = zf::Path::cat(a0, K[4]);
  zf::S s466;
  {
    zf::Acc acc471(st);
    for (zf::Arcs it468(st, s467); it468.next();) {
      rt.tick();
      const zf::Label h469 = it468.label;
      const zf::S t470 = it468.target;
      const zf::S s474 = r13(rt, p473, t470);
      const zf::S r472 = s474;
      acc471.add(r472);
    }
    s466 = acc471.done();
  }
  res456 = zf::mat(st, zf::uni(zf::base(s457), zf::base(s466)));
  rt.keep(k455, res456);
  return res456;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k475(-26);
  k475.add(a0);
  k475.add(a1);
  k475.add(b0);
  zf::S res476;
  if (rt.look(k475, res476)) return res476;
  const zf::S s478 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p484 = zf::Path::cat(a0, K[3]);
  zf::S s477;
  {
    zf::Acc acc482(st);
    for (zf::Arcs it479(st, s478); it479.next();) {
      rt.tick();
      const zf::Label h480 = it479.label;
      const zf::S t481 = it479.target;
      const zf::S s485 = r38(rt, p484, a1, t481);
      const zf::S r483 = s485;
      acc482.add(r483);
    }
    s477 = acc482.done();
  }
  const zf::S s487 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p493 = zf::Path::cat(a0, K[4]);
  zf::S s486;
  {
    zf::Acc acc491(st);
    for (zf::Arcs it488(st, s487); it488.next();) {
      rt.tick();
      const zf::Label h489 = it488.label;
      const zf::S t490 = it488.target;
      const zf::S s494 = r39(rt, p493, a1, t490);
      const zf::S r492 = s494;
      acc491.add(r492);
    }
    s486 = acc491.done();
  }
  res476 = zf::mat(st, zf::uni(zf::base(s477), zf::base(s486)));
  rt.keep(k475, res476);
  return res476;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k495(-27);
  k495.add(a0);
  k495.add(a1);
  k495.add(b0);
  zf::S res496;
  if (rt.look(k495, res496)) return res496;
  const zf::S s498 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p504 = zf::Path::cat(a0, K[3]);
  zf::S s497;
  {
    zf::Acc acc502(st);
    for (zf::Arcs it499(st, s498); it499.next();) {
      rt.tick();
      const zf::Label h500 = it499.label;
      const zf::S t501 = it499.target;
      const zf::S s505 = r38(rt, p504, a1, t501);
      const zf::S r503 = s505;
      acc502.add(r503);
    }
    s497 = acc502.done();
  }
  const zf::S s507 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p513 = zf::Path::cat(a0, K[4]);
  zf::S s506;
  {
    zf::Acc acc511(st);
    for (zf::Arcs it508(st, s507); it508.next();) {
      rt.tick();
      const zf::Label h509 = it508.label;
      const zf::S t510 = it508.target;
      const zf::S s514 = r40(rt, p513, a1, t510);
      const zf::S r512 = s514;
      acc511.add(r512);
    }
    s506 = acc511.done();
  }
  res496 = zf::mat(st, zf::uni(zf::base(s497), zf::base(s506)));
  rt.keep(k495, res496);
  return res496;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k515(-28);
  k515.add(a0);
  k515.add(b0);
  zf::S res516;
  if (rt.look(k515, res516)) return res516;
  const zf::S s518 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p524 = zf::Path::cat(a0, K[3]);
  zf::S s517;
  {
    zf::Acc acc522(st);
    for (zf::Arcs it519(st, s518); it519.next();) {
      rt.tick();
      const zf::Label h520 = it519.label;
      const zf::S t521 = it519.target;
      const zf::S s525 = r41(rt, p524, t521);
      const zf::S r523 = s525;
      acc522.add(r523);
    }
    s517 = acc522.done();
  }
  const zf::S s527 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p533 = zf::Path::cat(a0, K[4]);
  zf::S s526;
  {
    zf::Acc acc531(st);
    for (zf::Arcs it528(st, s527); it528.next();) {
      rt.tick();
      const zf::Label h529 = it528.label;
      const zf::S t530 = it528.target;
      const zf::S s534 = r42(rt, p533, t530);
      const zf::S r532 = s534;
      acc531.add(r532);
    }
    s526 = acc531.done();
  }
  res516 = zf::mat(st, zf::uni(zf::base(s517), zf::base(s526)));
  rt.keep(k515, res516);
  return res516;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k535(-29);
  k535.add(a0);
  k535.add(b0);
  zf::S res536;
  if (rt.look(k535, res536)) return res536;
  const zf::S s538 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p544 = zf::Path::cat(a0, K[3]);
  zf::S s537;
  {
    zf::Acc acc542(st);
    for (zf::Arcs it539(st, s538); it539.next();) {
      rt.tick();
      const zf::Label h540 = it539.label;
      const zf::S t541 = it539.target;
      const zf::S s545 = r41(rt, p544, t541);
      const zf::S r543 = s545;
      acc542.add(r543);
    }
    s537 = acc542.done();
  }
  const zf::S s547 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p553 = zf::Path::cat(a0, K[4]);
  zf::S s546;
  {
    zf::Acc acc551(st);
    for (zf::Arcs it548(st, s547); it548.next();) {
      rt.tick();
      const zf::Label h549 = it548.label;
      const zf::S t550 = it548.target;
      const zf::S s554 = r16(rt, p553, t550);
      const zf::S r552 = s554;
      acc551.add(r552);
    }
    s546 = acc551.done();
  }
  res536 = zf::mat(st, zf::uni(zf::base(s537), zf::base(s546)));
  rt.keep(k535, res536);
  return res536;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k555(-30);
  k555.add(a0);
  k555.add(a1);
  k555.add(a2);
  zf::S res556;
  if (rt.look(k555, res556)) return res556;
  const zf::S s558 = st.unwrap(L[0], a2);
  const zf::S s559 = zf::mat(st, zf::res(st, zf::base(s558), zf::single(st, K[3])));
  const zf::Path p565 = zf::Path::cat(K[0], K[3]);
  zf::S s557;
  {
    zf::Acc acc563(st);
    for (zf::Arcs it560(st, s559); it560.next();) {
      rt.tick();
      const zf::Label h561 = it560.label;
      const zf::S t562 = it560.target;
      const zf::S s566 = r43(rt, p565, a1, a0, t562);
      const zf::S r564 = s566;
      acc563.add(r564);
    }
    s557 = acc563.done();
  }
  const zf::S s568 = zf::mat(st, zf::res(st, zf::base(s558), zf::single(st, K[4])));
  const zf::Path p574 = zf::Path::cat(K[0], K[4]);
  zf::S s567;
  {
    zf::Acc acc572(st);
    for (zf::Arcs it569(st, s568); it569.next();) {
      rt.tick();
      const zf::Label h570 = it569.label;
      const zf::S t571 = it569.target;
      const zf::S s575 = r44(rt, p574, a1, a0, t571);
      const zf::S r573 = s575;
      acc572.add(r573);
    }
    s567 = acc572.done();
  }
  res556 = zf::mat(st, zf::inter(zf::uni(zf::base(s557), zf::base(s567)), zf::cat(zf::base(s558), s558)));
  rt.keep(k555, res556);
  return res556;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k576(-31);
  k576.add(a0);
  k576.add(b0);
  zf::S res577;
  if (rt.look(k576, res577)) return res577;
  const zf::S s579 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p585 = zf::Path::cat(a0, K[3]);
  zf::S s578;
  {
    zf::Acc acc583(st);
    for (zf::Arcs it580(st, s579); it580.next();) {
      rt.tick();
      const zf::Label h581 = it580.label;
      const zf::S t582 = it580.target;
      const zf::S s586 = r45(rt, p585, t582);
      const zf::S r584 = s586;
      acc583.add(r584);
    }
    s578 = acc583.done();
  }
  const zf::S s588 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p594 = zf::Path::cat(a0, K[4]);
  zf::S s587;
  {
    zf::Acc acc592(st);
    for (zf::Arcs it589(st, s588); it589.next();) {
      rt.tick();
      const zf::Label h590 = it589.label;
      const zf::S t591 = it589.target;
      const zf::S s595 = r46(rt, p594, t591);
      const zf::S r593 = s595;
      acc592.add(r593);
    }
    s587 = acc592.done();
  }
  res577 = zf::mat(st, zf::uni(zf::base(s578), zf::base(s587)));
  rt.keep(k576, res577);
  return res577;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k596(-32);
  k596.add(a0);
  k596.add(b0);
  zf::S res597;
  if (rt.look(k596, res597)) return res597;
  const zf::S s599 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p605 = zf::Path::cat(a0, K[3]);
  zf::S s598;
  {
    zf::Acc acc603(st);
    for (zf::Arcs it600(st, s599); it600.next();) {
      rt.tick();
      const zf::Label h601 = it600.label;
      const zf::S t602 = it600.target;
      const zf::S s606 = r45(rt, p605, t602);
      const zf::S r604 = s606;
      acc603.add(r604);
    }
    s598 = acc603.done();
  }
  const zf::S s608 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p614 = zf::Path::cat(a0, K[4]);
  zf::S s607;
  {
    zf::Acc acc612(st);
    for (zf::Arcs it609(st, s608); it609.next();) {
      rt.tick();
      const zf::Label h610 = it609.label;
      const zf::S t611 = it609.target;
      const zf::S s615 = r19(rt, p614, t611);
      const zf::S r613 = s615;
      acc612.add(r613);
    }
    s607 = acc612.done();
  }
  res597 = zf::mat(st, zf::uni(zf::base(s598), zf::base(s607)));
  rt.keep(k596, res597);
  return res597;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k616(-33);
  k616.add(a0);
  k616.add(a1);
  k616.add(b0);
  k616.add(b1);
  zf::S res617;
  if (rt.look(k616, res617)) return res617;
  const zf::S s619 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p625 = zf::Path::cat(a0, K[3]);
  zf::S s618;
  {
    zf::Acc acc623(st);
    for (zf::Arcs it620(st, s619); it620.next();) {
      rt.tick();
      const zf::Label h621 = it620.label;
      const zf::S t622 = it620.target;
      const zf::S s626 = r47(rt, p625, a1, t622, b1);
      const zf::S r624 = s626;
      acc623.add(r624);
    }
    s618 = acc623.done();
  }
  const zf::S s628 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p634 = zf::Path::cat(a0, K[4]);
  zf::S s627;
  {
    zf::Acc acc632(st);
    for (zf::Arcs it629(st, s628); it629.next();) {
      rt.tick();
      const zf::Label h630 = it629.label;
      const zf::S t631 = it629.target;
      const zf::S s635 = r48(rt, p634, a1, t631, b1);
      const zf::S r633 = s635;
      acc632.add(r633);
    }
    s627 = acc632.done();
  }
  res617 = zf::mat(st, zf::uni(zf::base(s618), zf::base(s627)));
  rt.keep(k616, res617);
  return res617;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k636(-34);
  k636.add(a0);
  k636.add(b0);
  zf::S res637;
  if (rt.look(k636, res637)) return res637;
  const zf::S s639 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p645 = zf::Path::cat(a0, K[3]);
  zf::S s638;
  {
    zf::Acc acc643(st);
    for (zf::Arcs it640(st, s639); it640.next();) {
      rt.tick();
      const zf::Label h641 = it640.label;
      const zf::S t642 = it640.target;
      const zf::S s646 = r49(rt, p645, t642);
      const zf::S r644 = s646;
      acc643.add(r644);
    }
    s638 = acc643.done();
  }
  const zf::S s648 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p654 = zf::Path::cat(a0, K[4]);
  zf::S s647;
  {
    zf::Acc acc652(st);
    for (zf::Arcs it649(st, s648); it649.next();) {
      rt.tick();
      const zf::Label h650 = it649.label;
      const zf::S t651 = it649.target;
      const zf::S s655 = r50(rt, p654, t651);
      const zf::S r653 = s655;
      acc652.add(r653);
    }
    s647 = acc652.done();
  }
  res637 = zf::mat(st, zf::uni(zf::base(s638), zf::base(s647)));
  rt.keep(k636, res637);
  return res637;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k656(-35);
  k656.add(a0);
  k656.add(b0);
  zf::S res657;
  if (rt.look(k656, res657)) return res657;
  const zf::S s659 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p665 = zf::Path::cat(a0, K[3]);
  zf::S s658;
  {
    zf::Acc acc663(st);
    for (zf::Arcs it660(st, s659); it660.next();) {
      rt.tick();
      const zf::Label h661 = it660.label;
      const zf::S t662 = it660.target;
      const zf::S s666 = r49(rt, p665, t662);
      const zf::S r664 = s666;
      acc663.add(r664);
    }
    s658 = acc663.done();
  }
  const zf::S s668 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p674 = zf::Path::cat(a0, K[4]);
  zf::S s667;
  {
    zf::Acc acc672(st);
    for (zf::Arcs it669(st, s668); it669.next();) {
      rt.tick();
      const zf::Label h670 = it669.label;
      const zf::S t671 = it669.target;
      const zf::S s675 = r22(rt, p674, t671);
      const zf::S r673 = s675;
      acc672.add(r673);
    }
    s667 = acc672.done();
  }
  res657 = zf::mat(st, zf::uni(zf::base(s658), zf::base(s667)));
  rt.keep(k656, res657);
  return res657;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k676(-36);
  k676.add(a0);
  k676.add(a1);
  k676.add(b0);
  zf::S res677;
  if (rt.look(k676, res677)) return res677;
  const zf::S s679 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p685 = zf::Path::cat(a0, K[3]);
  zf::S s678;
  {
    zf::Acc acc683(st);
    for (zf::Arcs it680(st, s679); it680.next();) {
      rt.tick();
      const zf::Label h681 = it680.label;
      const zf::S t682 = it680.target;
      const zf::S s686 = r51(rt, p685, a1, t682);
      const zf::S r684 = s686;
      acc683.add(r684);
    }
    s678 = acc683.done();
  }
  const zf::S s688 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p694 = zf::Path::cat(a0, K[4]);
  zf::S s687;
  {
    zf::Acc acc692(st);
    for (zf::Arcs it689(st, s688); it689.next();) {
      rt.tick();
      const zf::Label h690 = it689.label;
      const zf::S t691 = it689.target;
      const zf::S s695 = r52(rt, p694, a1, t691);
      const zf::S r693 = s695;
      acc692.add(r693);
    }
    s687 = acc692.done();
  }
  res677 = zf::mat(st, zf::uni(zf::base(s678), zf::base(s687)));
  rt.keep(k676, res677);
  return res677;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k696(-37);
  k696.add(a0);
  k696.add(b0);
  zf::S res697;
  if (rt.look(k696, res697)) return res697;
  const zf::S s699 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p705 = zf::Path::cat(a0, K[4]);
  zf::S s698;
  {
    zf::Acc acc703(st);
    for (zf::Arcs it700(st, s699); it700.next();) {
      rt.tick();
      const zf::Label h701 = it700.label;
      const zf::S t702 = it700.target;
      const zf::S s706 = r53(rt, p705, t702);
      const zf::S r704 = s706;
      acc703.add(r704);
    }
    s698 = acc703.done();
  }
  res697 = s698;
  rt.keep(k696, res697);
  return res697;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k707(-38);
  k707.add(a0);
  k707.add(b0);
  zf::S res708;
  if (rt.look(k707, res708)) return res708;
  const zf::S s710 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p716 = zf::Path::cat(a0, K[4]);
  zf::S s709;
  {
    zf::Acc acc714(st);
    for (zf::Arcs it711(st, s710); it711.next();) {
      rt.tick();
      const zf::Label h712 = it711.label;
      const zf::S t713 = it711.target;
      const zf::S s717 = r13(rt, p716, t713);
      const zf::S r715 = s717;
      acc714.add(r715);
    }
    s709 = acc714.done();
  }
  res708 = s709;
  rt.keep(k707, res708);
  return res708;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k718(-39);
  k718.add(a0);
  k718.add(a1);
  k718.add(b0);
  zf::S res719;
  if (rt.look(k718, res719)) return res719;
  const zf::S s721 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p727 = zf::Path::cat(a0, K[3]);
  zf::S s720;
  {
    zf::Acc acc725(st);
    for (zf::Arcs it722(st, s721); it722.next();) {
      rt.tick();
      const zf::Label h723 = it722.label;
      const zf::S t724 = it722.target;
      const zf::S s728 = r54(rt, p727, a1, t724);
      const zf::S r726 = s728;
      acc725.add(r726);
    }
    s720 = acc725.done();
  }
  const zf::S s730 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p736 = zf::Path::cat(a0, K[4]);
  zf::S s729;
  {
    zf::Acc acc734(st);
    for (zf::Arcs it731(st, s730); it731.next();) {
      rt.tick();
      const zf::Label h732 = it731.label;
      const zf::S t733 = it731.target;
      const zf::S s737 = r55(rt, p736, a1, t733);
      const zf::S r735 = s737;
      acc734.add(r735);
    }
    s729 = acc734.done();
  }
  res719 = zf::mat(st, zf::uni(zf::base(s720), zf::base(s729)));
  rt.keep(k718, res719);
  return res719;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k738(-40);
  k738.add(a0);
  k738.add(a1);
  k738.add(b0);
  zf::S res739;
  if (rt.look(k738, res739)) return res739;
  const zf::S s741 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p747 = zf::Path::cat(a0, K[3]);
  zf::S s740;
  {
    zf::Acc acc745(st);
    for (zf::Arcs it742(st, s741); it742.next();) {
      rt.tick();
      const zf::Label h743 = it742.label;
      const zf::S t744 = it742.target;
      const zf::S s748 = r54(rt, p747, a1, t744);
      const zf::S r746 = s748;
      acc745.add(r746);
    }
    s740 = acc745.done();
  }
  const zf::S s750 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p756 = zf::Path::cat(a0, K[4]);
  zf::S s749;
  {
    zf::Acc acc754(st);
    for (zf::Arcs it751(st, s750); it751.next();) {
      rt.tick();
      const zf::Label h752 = it751.label;
      const zf::S t753 = it751.target;
      const zf::S s757 = r40(rt, p756, a1, t753);
      const zf::S r755 = s757;
      acc754.add(r755);
    }
    s749 = acc754.done();
  }
  res739 = zf::mat(st, zf::uni(zf::base(s740), zf::base(s749)));
  rt.keep(k738, res739);
  return res739;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k758(-41);
  k758.add(a0);
  k758.add(a1);
  k758.add(b0);
  zf::S res759;
  if (rt.look(k758, res759)) return res759;
  const zf::S s761 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p767 = zf::Path::cat(K[0], K[3]);
  zf::S s760;
  {
    zf::Acc acc765(st);
    for (zf::Arcs it762(st, s761); it762.next();) {
      rt.tick();
      const zf::Label h763 = it762.label;
      const zf::S t764 = it762.target;
      const zf::S s768 = r56(rt, p767, a1, a0, t764);
      const zf::S r766 = s768;
      acc765.add(r766);
    }
    s760 = acc765.done();
  }
  const zf::S s770 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p776 = zf::Path::cat(K[0], K[4]);
  zf::S s769;
  {
    zf::Acc acc774(st);
    for (zf::Arcs it771(st, s770); it771.next();) {
      rt.tick();
      const zf::Label h772 = it771.label;
      const zf::S t773 = it771.target;
      const zf::S s777 = r57(rt, p776, a1, a0, t773);
      const zf::S r775 = s777;
      acc774.add(r775);
    }
    s769 = acc774.done();
  }
  res759 = zf::mat(st, zf::uni(zf::base(s760), zf::base(s769)));
  rt.keep(k758, res759);
  return res759;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k778(-42);
  k778.add(a0);
  k778.add(b0);
  zf::S res779;
  if (rt.look(k778, res779)) return res779;
  const zf::S s781 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p787 = zf::Path::cat(a0, K[4]);
  zf::S s780;
  {
    zf::Acc acc785(st);
    for (zf::Arcs it782(st, s781); it782.next();) {
      rt.tick();
      const zf::Label h783 = it782.label;
      const zf::S t784 = it782.target;
      const zf::S s788 = r58(rt, p787, t784);
      const zf::S r786 = s788;
      acc785.add(r786);
    }
    s780 = acc785.done();
  }
  res779 = s780;
  rt.keep(k778, res779);
  return res779;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k789(-43);
  k789.add(a0);
  k789.add(b0);
  zf::S res790;
  if (rt.look(k789, res790)) return res790;
  const zf::S s792 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p798 = zf::Path::cat(a0, K[4]);
  zf::S s791;
  {
    zf::Acc acc796(st);
    for (zf::Arcs it793(st, s792); it793.next();) {
      rt.tick();
      const zf::Label h794 = it793.label;
      const zf::S t795 = it793.target;
      const zf::S s799 = r16(rt, p798, t795);
      const zf::S r797 = s799;
      acc796.add(r797);
    }
    s791 = acc796.done();
  }
  res790 = s791;
  rt.keep(k789, res790);
  return res790;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k800(-44);
  k800.add(a0);
  k800.add(a1);
  k800.add(a2);
  k800.add(b0);
  zf::S res801;
  if (rt.look(k800, res801)) return res801;
  const zf::S s803 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p809 = zf::Path::cat(a0, K[3]);
  zf::S s802;
  {
    zf::Acc acc807(st);
    for (zf::Arcs it804(st, s803); it804.next();) {
      rt.tick();
      const zf::Label h805 = it804.label;
      const zf::S t806 = it804.target;
      const zf::S s810 = r59(rt, p809, a1, a2, t806);
      const zf::S r808 = s810;
      acc807.add(r808);
    }
    s802 = acc807.done();
  }
  const zf::S s812 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p818 = zf::Path::cat(a0, K[4]);
  zf::S s811;
  {
    zf::Acc acc816(st);
    for (zf::Arcs it813(st, s812); it813.next();) {
      rt.tick();
      const zf::Label h814 = it813.label;
      const zf::S t815 = it813.target;
      const zf::S s819 = r60(rt, p818, a1, a2, t815);
      const zf::S r817 = s819;
      acc816.add(r817);
    }
    s811 = acc816.done();
  }
  res801 = zf::mat(st, zf::uni(zf::base(s802), zf::base(s811)));
  rt.keep(k800, res801);
  return res801;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k820(-45);
  k820.add(a0);
  k820.add(a1);
  k820.add(a2);
  k820.add(b0);
  zf::S res821;
  if (rt.look(k820, res821)) return res821;
  const zf::S s823 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p829 = zf::Path::cat(a0, K[3]);
  zf::S s822;
  {
    zf::Acc acc827(st);
    for (zf::Arcs it824(st, s823); it824.next();) {
      rt.tick();
      const zf::Label h825 = it824.label;
      const zf::S t826 = it824.target;
      const zf::S s830 = r59(rt, p829, a1, a2, t826);
      const zf::S r828 = s830;
      acc827.add(r828);
    }
    s822 = acc827.done();
  }
  const zf::S s832 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p838 = zf::Path::cat(a0, K[4]);
  zf::S s831;
  {
    zf::Acc acc836(st);
    for (zf::Arcs it833(st, s832); it833.next();) {
      rt.tick();
      const zf::Label h834 = it833.label;
      const zf::S t835 = it833.target;
      const zf::S s839 = r61(rt, p838, a1, a2, t835);
      const zf::S r837 = s839;
      acc836.add(r837);
    }
    s831 = acc836.done();
  }
  res821 = zf::mat(st, zf::uni(zf::base(s822), zf::base(s831)));
  rt.keep(k820, res821);
  return res821;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k840(-46);
  k840.add(a0);
  k840.add(b0);
  zf::S res841;
  if (rt.look(k840, res841)) return res841;
  const zf::S s843 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p849 = zf::Path::cat(a0, K[4]);
  zf::S s842;
  {
    zf::Acc acc847(st);
    for (zf::Arcs it844(st, s843); it844.next();) {
      rt.tick();
      const zf::Label h845 = it844.label;
      const zf::S t846 = it844.target;
      const zf::S s850 = r62(rt, p849, t846);
      const zf::S r848 = s850;
      acc847.add(r848);
    }
    s842 = acc847.done();
  }
  res841 = s842;
  rt.keep(k840, res841);
  return res841;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k851(-47);
  k851.add(a0);
  k851.add(b0);
  zf::S res852;
  if (rt.look(k851, res852)) return res852;
  const zf::S s854 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p860 = zf::Path::cat(a0, K[4]);
  zf::S s853;
  {
    zf::Acc acc858(st);
    for (zf::Arcs it855(st, s854); it855.next();) {
      rt.tick();
      const zf::Label h856 = it855.label;
      const zf::S t857 = it855.target;
      const zf::S s861 = r19(rt, p860, t857);
      const zf::S r859 = s861;
      acc858.add(r859);
    }
    s853 = acc858.done();
  }
  res852 = s853;
  rt.keep(k851, res852);
  return res852;
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k862(-48);
  k862.add(a0);
  k862.add(a1);
  k862.add(b0);
  k862.add(b1);
  zf::S res863;
  if (rt.look(k862, res863)) return res863;
  const zf::S s865 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p871 = zf::Path::cat(a0, K[3]);
  zf::S s864;
  {
    zf::Acc acc869(st);
    for (zf::Arcs it866(st, s865); it866.next();) {
      rt.tick();
      const zf::Label h867 = it866.label;
      const zf::S t868 = it866.target;
      const zf::S s872 = r63(rt, p871, a1, t868, b1);
      const zf::S r870 = s872;
      acc869.add(r870);
    }
    s864 = acc869.done();
  }
  const zf::S s874 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p880 = zf::Path::cat(a0, K[4]);
  zf::S s873;
  {
    zf::Acc acc878(st);
    for (zf::Arcs it875(st, s874); it875.next();) {
      rt.tick();
      const zf::Label h876 = it875.label;
      const zf::S t877 = it875.target;
      const zf::S s881 = r64(rt, p880, a1, t877, b1);
      const zf::S r879 = s881;
      acc878.add(r879);
    }
    s873 = acc878.done();
  }
  res863 = zf::mat(st, zf::uni(zf::base(s864), zf::base(s873)));
  rt.keep(k862, res863);
  return res863;
}
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k882(-49);
  k882.add(a0);
  k882.add(a1);
  k882.add(b0);
  k882.add(b1);
  zf::S res883;
  if (rt.look(k882, res883)) return res883;
  const zf::S s885 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p891 = zf::Path::cat(a0, K[3]);
  zf::S s884;
  {
    zf::Acc acc889(st);
    for (zf::Arcs it886(st, s885); it886.next();) {
      rt.tick();
      const zf::Label h887 = it886.label;
      const zf::S t888 = it886.target;
      const zf::S s892 = r63(rt, p891, a1, t888, b1);
      const zf::S r890 = s892;
      acc889.add(r890);
    }
    s884 = acc889.done();
  }
  const zf::S s894 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p900 = zf::Path::cat(a0, K[4]);
  zf::S s893;
  {
    zf::Acc acc898(st);
    for (zf::Arcs it895(st, s894); it895.next();) {
      rt.tick();
      const zf::Label h896 = it895.label;
      const zf::S t897 = it895.target;
      const zf::S s901 = r65(rt, p900, a1, t897, b1);
      const zf::S r899 = s901;
      acc898.add(r899);
    }
    s893 = acc898.done();
  }
  res883 = zf::mat(st, zf::uni(zf::base(s884), zf::base(s893)));
  rt.keep(k882, res883);
  return res883;
}
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k902(-50);
  k902.add(a0);
  k902.add(b0);
  zf::S res903;
  if (rt.look(k902, res903)) return res903;
  const zf::S s905 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p911 = zf::Path::cat(a0, K[4]);
  zf::S s904;
  {
    zf::Acc acc909(st);
    for (zf::Arcs it906(st, s905); it906.next();) {
      rt.tick();
      const zf::Label h907 = it906.label;
      const zf::S t908 = it906.target;
      const zf::S s912 = r66(rt, p911, t908);
      const zf::S r910 = s912;
      acc909.add(r910);
    }
    s904 = acc909.done();
  }
  res903 = s904;
  rt.keep(k902, res903);
  return res903;
}
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k913(-51);
  k913.add(a0);
  k913.add(b0);
  zf::S res914;
  if (rt.look(k913, res914)) return res914;
  const zf::S s916 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p922 = zf::Path::cat(a0, K[4]);
  zf::S s915;
  {
    zf::Acc acc920(st);
    for (zf::Arcs it917(st, s916); it917.next();) {
      rt.tick();
      const zf::Label h918 = it917.label;
      const zf::S t919 = it917.target;
      const zf::S s923 = r22(rt, p922, t919);
      const zf::S r921 = s923;
      acc920.add(r921);
    }
    s915 = acc920.done();
  }
  res914 = s915;
  rt.keep(k913, res914);
  return res914;
}
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k924(-52);
  k924.add(a0);
  k924.add(a1);
  k924.add(b0);
  zf::S res925;
  if (rt.look(k924, res925)) return res925;
  const zf::S s927 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p933 = zf::Path::cat(a0, K[3]);
  zf::S s926;
  {
    zf::Acc acc931(st);
    for (zf::Arcs it928(st, s927); it928.next();) {
      rt.tick();
      const zf::Label h929 = it928.label;
      const zf::S t930 = it928.target;
      const zf::S s934 = r67(rt, p933, a1, t930);
      const zf::S r932 = s934;
      acc931.add(r932);
    }
    s926 = acc931.done();
  }
  const zf::S s936 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p942 = zf::Path::cat(a0, K[4]);
  zf::S s935;
  {
    zf::Acc acc940(st);
    for (zf::Arcs it937(st, s936); it937.next();) {
      rt.tick();
      const zf::Label h938 = it937.label;
      const zf::S t939 = it937.target;
      const zf::S s943 = r68(rt, p942, a1, t939);
      const zf::S r941 = s943;
      acc940.add(r941);
    }
    s935 = acc940.done();
  }
  res925 = zf::mat(st, zf::uni(zf::base(s926), zf::base(s935)));
  rt.keep(k924, res925);
  return res925;
}
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k944(-53);
  k944.add(a0);
  k944.add(a1);
  k944.add(b0);
  zf::S res945;
  if (rt.look(k944, res945)) return res945;
  const zf::S s947 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p953 = zf::Path::cat(a0, K[3]);
  zf::S s946;
  {
    zf::Acc acc951(st);
    for (zf::Arcs it948(st, s947); it948.next();) {
      rt.tick();
      const zf::Label h949 = it948.label;
      const zf::S t950 = it948.target;
      const zf::S s954 = r67(rt, p953, a1, t950);
      const zf::S r952 = s954;
      acc951.add(r952);
    }
    s946 = acc951.done();
  }
  const zf::S s956 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p962 = zf::Path::cat(a0, K[4]);
  zf::S s955;
  {
    zf::Acc acc960(st);
    for (zf::Arcs it957(st, s956); it957.next();) {
      rt.tick();
      const zf::Label h958 = it957.label;
      const zf::S t959 = it957.target;
      const zf::S s963 = r69(rt, p962, a1, t959);
      const zf::S r961 = s963;
      acc960.add(r961);
    }
    s955 = acc960.done();
  }
  res945 = zf::mat(st, zf::uni(zf::base(s946), zf::base(s955)));
  rt.keep(k944, res945);
  return res945;
}
static zf::S r53(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k964(-54);
  k964.add(a0);
  k964.add(b0);
  zf::S res965;
  if (rt.look(k964, res965)) return res965;
  const zf::S s967 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p973 = zf::Path::cat(a0, K[4]);
  zf::S s966;
  {
    zf::Acc acc971(st);
    for (zf::Arcs it968(st, s967); it968.next();) {
      rt.tick();
      const zf::Label h969 = it968.label;
      const zf::S t970 = it968.target;
      const zf::S s974 = r13(rt, p973, t970);
      const zf::S r972 = s974;
      acc971.add(r972);
    }
    s966 = acc971.done();
  }
  res965 = s966;
  rt.keep(k964, res965);
  return res965;
}
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k975(-55);
  k975.add(a0);
  k975.add(a1);
  k975.add(b0);
  zf::S res976;
  if (rt.look(k975, res976)) return res976;
  const zf::S s978 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p984 = zf::Path::cat(a0, K[3]);
  zf::S s977;
  {
    zf::Acc acc982(st);
    for (zf::Arcs it979(st, s978); it979.next();) {
      rt.tick();
      const zf::Label h980 = it979.label;
      const zf::S t981 = it979.target;
      const zf::S s985 = r70(rt, p984, a1, t981);
      const zf::S r983 = s985;
      acc982.add(r983);
    }
    s977 = acc982.done();
  }
  const zf::S s987 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p993 = zf::Path::cat(a0, K[4]);
  zf::S s986;
  {
    zf::Acc acc991(st);
    for (zf::Arcs it988(st, s987); it988.next();) {
      rt.tick();
      const zf::Label h989 = it988.label;
      const zf::S t990 = it988.target;
      const zf::S s994 = r71(rt, p993, a1, t990);
      const zf::S r992 = s994;
      acc991.add(r992);
    }
    s986 = acc991.done();
  }
  res976 = zf::mat(st, zf::uni(zf::base(s977), zf::base(s986)));
  rt.keep(k975, res976);
  return res976;
}
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k995(-56);
  k995.add(a0);
  k995.add(a1);
  k995.add(b0);
  zf::S res996;
  if (rt.look(k995, res996)) return res996;
  const zf::S s998 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1004 = zf::Path::cat(a0, K[3]);
  zf::S s997;
  {
    zf::Acc acc1002(st);
    for (zf::Arcs it999(st, s998); it999.next();) {
      rt.tick();
      const zf::Label h1000 = it999.label;
      const zf::S t1001 = it999.target;
      const zf::S s1005 = r70(rt, p1004, a1, t1001);
      const zf::S r1003 = s1005;
      acc1002.add(r1003);
    }
    s997 = acc1002.done();
  }
  const zf::S s1007 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1013 = zf::Path::cat(a0, K[4]);
  zf::S s1006;
  {
    zf::Acc acc1011(st);
    for (zf::Arcs it1008(st, s1007); it1008.next();) {
      rt.tick();
      const zf::Label h1009 = it1008.label;
      const zf::S t1010 = it1008.target;
      const zf::S s1014 = r40(rt, p1013, a1, t1010);
      const zf::S r1012 = s1014;
      acc1011.add(r1012);
    }
    s1006 = acc1011.done();
  }
  res996 = zf::mat(st, zf::uni(zf::base(s997), zf::base(s1006)));
  rt.keep(k995, res996);
  return res996;
}
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1015(-57);
  k1015.add(a0);
  k1015.add(a1);
  k1015.add(a2);
  k1015.add(b0);
  zf::S res1016;
  if (rt.look(k1015, res1016)) return res1016;
  const zf::S s1018 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1024 = zf::Path::cat(a0, K[3]);
  zf::S s1017;
  {
    zf::Acc acc1022(st);
    for (zf::Arcs it1019(st, s1018); it1019.next();) {
      rt.tick();
      const zf::Label h1020 = it1019.label;
      const zf::S t1021 = it1019.target;
      const zf::S s1025 = r72(rt, p1024, a1, a2, t1021);
      const zf::S r1023 = s1025;
      acc1022.add(r1023);
    }
    s1017 = acc1022.done();
  }
  const zf::S s1027 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1033 = zf::Path::cat(a0, K[4]);
  zf::S s1026;
  {
    zf::Acc acc1031(st);
    for (zf::Arcs it1028(st, s1027); it1028.next();) {
      rt.tick();
      const zf::Label h1029 = it1028.label;
      const zf::S t1030 = it1028.target;
      const zf::S s1034 = r73(rt, p1033, a1, a2, t1030);
      const zf::S r1032 = s1034;
      acc1031.add(r1032);
    }
    s1026 = acc1031.done();
  }
  res1016 = zf::mat(st, zf::uni(zf::base(s1017), zf::base(s1026)));
  rt.keep(k1015, res1016);
  return res1016;
}
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1035(-58);
  k1035.add(a0);
  k1035.add(a1);
  k1035.add(a2);
  k1035.add(b0);
  zf::S res1036;
  if (rt.look(k1035, res1036)) return res1036;
  const zf::S s1038 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1044 = zf::Path::cat(a0, K[3]);
  zf::S s1037;
  {
    zf::Acc acc1042(st);
    for (zf::Arcs it1039(st, s1038); it1039.next();) {
      rt.tick();
      const zf::Label h1040 = it1039.label;
      const zf::S t1041 = it1039.target;
      const zf::S s1045 = r72(rt, p1044, a1, a2, t1041);
      const zf::S r1043 = s1045;
      acc1042.add(r1043);
    }
    s1037 = acc1042.done();
  }
  const zf::S s1047 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1053 = zf::Path::cat(a0, K[4]);
  zf::S s1046;
  {
    zf::Acc acc1051(st);
    for (zf::Arcs it1048(st, s1047); it1048.next();) {
      rt.tick();
      const zf::Label h1049 = it1048.label;
      const zf::S t1050 = it1048.target;
      const zf::S s1054 = r74(rt, p1053, a1, a2, t1050);
      const zf::S r1052 = s1054;
      acc1051.add(r1052);
    }
    s1046 = acc1051.done();
  }
  res1036 = zf::mat(st, zf::uni(zf::base(s1037), zf::base(s1046)));
  rt.keep(k1035, res1036);
  return res1036;
}
static zf::S r58(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1055(-59);
  k1055.add(a0);
  k1055.add(b0);
  zf::S res1056;
  if (rt.look(k1055, res1056)) return res1056;
  const zf::S s1058 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1064 = zf::Path::cat(a0, K[4]);
  zf::S s1057;
  {
    zf::Acc acc1062(st);
    for (zf::Arcs it1059(st, s1058); it1059.next();) {
      rt.tick();
      const zf::Label h1060 = it1059.label;
      const zf::S t1061 = it1059.target;
      const zf::S s1065 = r16(rt, p1064, t1061);
      const zf::S r1063 = s1065;
      acc1062.add(r1063);
    }
    s1057 = acc1062.done();
  }
  res1056 = s1057;
  rt.keep(k1055, res1056);
  return res1056;
}
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1066(-60);
  k1066.add(a0);
  k1066.add(a1);
  k1066.add(a2);
  k1066.add(b0);
  zf::S res1067;
  if (rt.look(k1066, res1067)) return res1067;
  const zf::S s1069 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1075 = zf::Path::cat(a0, K[3]);
  zf::S s1068;
  {
    zf::Acc acc1073(st);
    for (zf::Arcs it1070(st, s1069); it1070.next();) {
      rt.tick();
      const zf::Label h1071 = it1070.label;
      const zf::S t1072 = it1070.target;
      const zf::S s1076 = r75(rt, p1075, a1, a2, t1072);
      const zf::S r1074 = s1076;
      acc1073.add(r1074);
    }
    s1068 = acc1073.done();
  }
  const zf::S s1078 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1084 = zf::Path::cat(a0, K[4]);
  zf::S s1077;
  {
    zf::Acc acc1082(st);
    for (zf::Arcs it1079(st, s1078); it1079.next();) {
      rt.tick();
      const zf::Label h1080 = it1079.label;
      const zf::S t1081 = it1079.target;
      const zf::S s1085 = r76(rt, p1084, a1, a2, t1081);
      const zf::S r1083 = s1085;
      acc1082.add(r1083);
    }
    s1077 = acc1082.done();
  }
  res1067 = zf::mat(st, zf::uni(zf::base(s1068), zf::base(s1077)));
  rt.keep(k1066, res1067);
  return res1067;
}
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1086(-61);
  k1086.add(a0);
  k1086.add(a1);
  k1086.add(a2);
  k1086.add(b0);
  zf::S res1087;
  if (rt.look(k1086, res1087)) return res1087;
  const zf::S s1089 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1095 = zf::Path::cat(a0, K[3]);
  zf::S s1088;
  {
    zf::Acc acc1093(st);
    for (zf::Arcs it1090(st, s1089); it1090.next();) {
      rt.tick();
      const zf::Label h1091 = it1090.label;
      const zf::S t1092 = it1090.target;
      const zf::S s1096 = r75(rt, p1095, a1, a2, t1092);
      const zf::S r1094 = s1096;
      acc1093.add(r1094);
    }
    s1088 = acc1093.done();
  }
  const zf::S s1098 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1104 = zf::Path::cat(a0, K[4]);
  zf::S s1097;
  {
    zf::Acc acc1102(st);
    for (zf::Arcs it1099(st, s1098); it1099.next();) {
      rt.tick();
      const zf::Label h1100 = it1099.label;
      const zf::S t1101 = it1099.target;
      const zf::S s1105 = r61(rt, p1104, a1, a2, t1101);
      const zf::S r1103 = s1105;
      acc1102.add(r1103);
    }
    s1097 = acc1102.done();
  }
  res1087 = zf::mat(st, zf::uni(zf::base(s1088), zf::base(s1097)));
  rt.keep(k1086, res1087);
  return res1087;
}
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1106(-62);
  k1106.add(a0);
  k1106.add(a1);
  k1106.add(a2);
  k1106.add(b0);
  zf::S res1107;
  if (rt.look(k1106, res1107)) return res1107;
  const zf::S s1108 = st.unwrap(L[1], a1);
  const zf::S s1109 = st.unwrap(s1108, a0);
  const zf::S s1110 = st.unwrap(L[1], a2);
  const zf::S s1111 = st.unwrap(s1110, a0);
  const zf::S s1112 = st.unwrap(L[2], a2);
  const zf::S s1113 = st.unwrap(s1112, a0);
  const zf::S s1114 = st.unwrap(L[2], a1);
  const zf::S s1115 = st.unwrap(s1114, a0);
  res1107 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, a0), a1)), zf::mat(st, zf::wrap(zf::single(st, a2), a0)), zf::mat(st, zf::cat(zf::base(s1109), s1111)), zf::mat(st, zf::cat(zf::base(s1109), s1113)), zf::mat(st, zf::cat(zf::base(s1115), s1111)), zf::mat(st, zf::cat(zf::base(s1115), s1113))}));
  rt.keep(k1106, res1107);
  return res1107;
}
static zf::S r62(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1116(-63);
  k1116.add(a0);
  k1116.add(b0);
  zf::S res1117;
  if (rt.look(k1116, res1117)) return res1117;
  const zf::S s1119 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1125 = zf::Path::cat(a0, K[4]);
  zf::S s1118;
  {
    zf::Acc acc1123(st);
    for (zf::Arcs it1120(st, s1119); it1120.next();) {
      rt.tick();
      const zf::Label h1121 = it1120.label;
      const zf::S t1122 = it1120.target;
      const zf::S s1126 = r19(rt, p1125, t1122);
      const zf::S r1124 = s1126;
      acc1123.add(r1124);
    }
    s1118 = acc1123.done();
  }
  res1117 = s1118;
  rt.keep(k1116, res1117);
  return res1117;
}
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1127(-64);
  k1127.add(a0);
  k1127.add(a1);
  k1127.add(b0);
  k1127.add(b1);
  zf::S res1128;
  if (rt.look(k1127, res1128)) return res1128;
  const zf::S s1130 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1136 = zf::Path::cat(a0, K[3]);
  zf::S s1129;
  {
    zf::Acc acc1134(st);
    for (zf::Arcs it1131(st, s1130); it1131.next();) {
      rt.tick();
      const zf::Label h1132 = it1131.label;
      const zf::S t1133 = it1131.target;
      const zf::S s1137 = r77(rt, p1136, a1, t1133, b1);
      const zf::S r1135 = s1137;
      acc1134.add(r1135);
    }
    s1129 = acc1134.done();
  }
  const zf::S s1139 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1145 = zf::Path::cat(a0, K[4]);
  zf::S s1138;
  {
    zf::Acc acc1143(st);
    for (zf::Arcs it1140(st, s1139); it1140.next();) {
      rt.tick();
      const zf::Label h1141 = it1140.label;
      const zf::S t1142 = it1140.target;
      const zf::S s1146 = r78(rt, p1145, a1, t1142, b1);
      const zf::S r1144 = s1146;
      acc1143.add(r1144);
    }
    s1138 = acc1143.done();
  }
  res1128 = zf::mat(st, zf::uni(zf::base(s1129), zf::base(s1138)));
  rt.keep(k1127, res1128);
  return res1128;
}
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1147(-65);
  k1147.add(a0);
  k1147.add(a1);
  k1147.add(b0);
  k1147.add(b1);
  zf::S res1148;
  if (rt.look(k1147, res1148)) return res1148;
  const zf::S s1150 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1156 = zf::Path::cat(a0, K[3]);
  zf::S s1149;
  {
    zf::Acc acc1154(st);
    for (zf::Arcs it1151(st, s1150); it1151.next();) {
      rt.tick();
      const zf::Label h1152 = it1151.label;
      const zf::S t1153 = it1151.target;
      const zf::S s1157 = r77(rt, p1156, a1, t1153, b1);
      const zf::S r1155 = s1157;
      acc1154.add(r1155);
    }
    s1149 = acc1154.done();
  }
  const zf::S s1159 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1165 = zf::Path::cat(a0, K[4]);
  zf::S s1158;
  {
    zf::Acc acc1163(st);
    for (zf::Arcs it1160(st, s1159); it1160.next();) {
      rt.tick();
      const zf::Label h1161 = it1160.label;
      const zf::S t1162 = it1160.target;
      const zf::S s1166 = r65(rt, p1165, a1, t1162, b1);
      const zf::S r1164 = s1166;
      acc1163.add(r1164);
    }
    s1158 = acc1163.done();
  }
  res1148 = zf::mat(st, zf::uni(zf::base(s1149), zf::base(s1158)));
  rt.keep(k1147, res1148);
  return res1148;
}
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1167(-66);
  k1167.add(a0);
  k1167.add(a1);
  k1167.add(b0);
  k1167.add(b1);
  zf::S res1168;
  if (rt.look(k1167, res1168)) return res1168;
  const zf::S s1169 = r29(rt, a0, K[5], K[1]);
  res1168 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s1169), zf::base(b1)), a1), a0));
  rt.keep(k1167, res1168);
  return res1168;
}
static zf::S r66(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1170(-67);
  k1170.add(a0);
  k1170.add(b0);
  zf::S res1171;
  if (rt.look(k1170, res1171)) return res1171;
  const zf::S s1173 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1179 = zf::Path::cat(a0, K[4]);
  zf::S s1172;
  {
    zf::Acc acc1177(st);
    for (zf::Arcs it1174(st, s1173); it1174.next();) {
      rt.tick();
      const zf::Label h1175 = it1174.label;
      const zf::S t1176 = it1174.target;
      const zf::S s1180 = r22(rt, p1179, t1176);
      const zf::S r1178 = s1180;
      acc1177.add(r1178);
    }
    s1172 = acc1177.done();
  }
  res1171 = s1172;
  rt.keep(k1170, res1171);
  return res1171;
}
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1181(-68);
  k1181.add(a0);
  k1181.add(a1);
  k1181.add(b0);
  zf::S res1182;
  if (rt.look(k1181, res1182)) return res1182;
  const zf::S s1184 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1190 = zf::Path::cat(a0, K[3]);
  zf::S s1183;
  {
    zf::Acc acc1188(st);
    for (zf::Arcs it1185(st, s1184); it1185.next();) {
      rt.tick();
      const zf::Label h1186 = it1185.label;
      const zf::S t1187 = it1185.target;
      const zf::S s1191 = r79(rt, p1190, a1, t1187);
      const zf::S r1189 = s1191;
      acc1188.add(r1189);
    }
    s1183 = acc1188.done();
  }
  const zf::S s1193 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1199 = zf::Path::cat(a0, K[4]);
  zf::S s1192;
  {
    zf::Acc acc1197(st);
    for (zf::Arcs it1194(st, s1193); it1194.next();) {
      rt.tick();
      const zf::Label h1195 = it1194.label;
      const zf::S t1196 = it1194.target;
      const zf::S s1200 = r80(rt, p1199, a1, t1196);
      const zf::S r1198 = s1200;
      acc1197.add(r1198);
    }
    s1192 = acc1197.done();
  }
  res1182 = zf::mat(st, zf::uni(zf::base(s1183), zf::base(s1192)));
  rt.keep(k1181, res1182);
  return res1182;
}
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1201(-69);
  k1201.add(a0);
  k1201.add(a1);
  k1201.add(b0);
  zf::S res1202;
  if (rt.look(k1201, res1202)) return res1202;
  const zf::S s1204 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1210 = zf::Path::cat(a0, K[3]);
  zf::S s1203;
  {
    zf::Acc acc1208(st);
    for (zf::Arcs it1205(st, s1204); it1205.next();) {
      rt.tick();
      const zf::Label h1206 = it1205.label;
      const zf::S t1207 = it1205.target;
      const zf::S s1211 = r79(rt, p1210, a1, t1207);
      const zf::S r1209 = s1211;
      acc1208.add(r1209);
    }
    s1203 = acc1208.done();
  }
  const zf::S s1213 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1219 = zf::Path::cat(a0, K[4]);
  zf::S s1212;
  {
    zf::Acc acc1217(st);
    for (zf::Arcs it1214(st, s1213); it1214.next();) {
      rt.tick();
      const zf::Label h1215 = it1214.label;
      const zf::S t1216 = it1214.target;
      const zf::S s1220 = r69(rt, p1219, a1, t1216);
      const zf::S r1218 = s1220;
      acc1217.add(r1218);
    }
    s1212 = acc1217.done();
  }
  res1202 = zf::mat(st, zf::uni(zf::base(s1203), zf::base(s1212)));
  rt.keep(k1201, res1202);
  return res1202;
}
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1221(-70);
  k1221.add(a0);
  k1221.add(a1);
  k1221.add(b0);
  zf::S res1222;
  if (rt.look(k1221, res1222)) return res1222;
  const zf::S s1223 = st.unwrap(L[0], K[1]);
  const zf::S s1224 = st.unwrap(b0, K[6]);
  const zf::S s1225 = r81(rt, K[0], a1, a0, zf::mat(st, zf::sub(zf::base(s1223), zf::base(s1224))), b0);
  res1222 = s1225;
  rt.keep(k1221, res1222);
  return res1222;
}
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1226(-71);
  k1226.add(a0);
  k1226.add(a1);
  k1226.add(b0);
  zf::S res1227;
  if (rt.look(k1226, res1227)) return res1227;
  const zf::S s1229 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1235 = zf::Path::cat(a0, K[4]);
  zf::S s1228;
  {
    zf::Acc acc1233(st);
    for (zf::Arcs it1230(st, s1229); it1230.next();) {
      rt.tick();
      const zf::Label h1231 = it1230.label;
      const zf::S t1232 = it1230.target;
      const zf::S s1236 = r82(rt, p1235, a1, t1232);
      const zf::S r1234 = s1236;
      acc1233.add(r1234);
    }
    s1228 = acc1233.done();
  }
  res1227 = s1228;
  rt.keep(k1226, res1227);
  return res1227;
}
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1237(-72);
  k1237.add(a0);
  k1237.add(a1);
  k1237.add(b0);
  zf::S res1238;
  if (rt.look(k1237, res1238)) return res1238;
  const zf::S s1240 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1246 = zf::Path::cat(a0, K[4]);
  zf::S s1239;
  {
    zf::Acc acc1244(st);
    for (zf::Arcs it1241(st, s1240); it1241.next();) {
      rt.tick();
      const zf::Label h1242 = it1241.label;
      const zf::S t1243 = it1241.target;
      const zf::S s1247 = r40(rt, p1246, a1, t1243);
      const zf::S r1245 = s1247;
      acc1244.add(r1245);
    }
    s1239 = acc1244.done();
  }
  res1238 = s1239;
  rt.keep(k1237, res1238);
  return res1238;
}
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1248(-73);
  k1248.add(a0);
  k1248.add(a1);
  k1248.add(a2);
  k1248.add(b0);
  zf::S res1249;
  if (rt.look(k1248, res1249)) return res1249;
  const zf::S s1251 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1257 = zf::Path::cat(a0, K[3]);
  zf::S s1250;
  {
    zf::Acc acc1255(st);
    for (zf::Arcs it1252(st, s1251); it1252.next();) {
      rt.tick();
      const zf::Label h1253 = it1252.label;
      const zf::S t1254 = it1252.target;
      const zf::S s1258 = r83(rt, p1257, a1, a2, t1254);
      const zf::S r1256 = s1258;
      acc1255.add(r1256);
    }
    s1250 = acc1255.done();
  }
  const zf::S s1260 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1266 = zf::Path::cat(a0, K[4]);
  zf::S s1259;
  {
    zf::Acc acc1264(st);
    for (zf::Arcs it1261(st, s1260); it1261.next();) {
      rt.tick();
      const zf::Label h1262 = it1261.label;
      const zf::S t1263 = it1261.target;
      const zf::S s1267 = r84(rt, p1266, a1, a2, t1263);
      const zf::S r1265 = s1267;
      acc1264.add(r1265);
    }
    s1259 = acc1264.done();
  }
  res1249 = zf::mat(st, zf::uni(zf::base(s1250), zf::base(s1259)));
  rt.keep(k1248, res1249);
  return res1249;
}
static zf::S r73(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1268(-74);
  k1268.add(a0);
  k1268.add(a1);
  k1268.add(a2);
  k1268.add(b0);
  zf::S res1269;
  if (rt.look(k1268, res1269)) return res1269;
  const zf::S s1271 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1277 = zf::Path::cat(a0, K[3]);
  zf::S s1270;
  {
    zf::Acc acc1275(st);
    for (zf::Arcs it1272(st, s1271); it1272.next();) {
      rt.tick();
      const zf::Label h1273 = it1272.label;
      const zf::S t1274 = it1272.target;
      const zf::S s1278 = r83(rt, p1277, a1, a2, t1274);
      const zf::S r1276 = s1278;
      acc1275.add(r1276);
    }
    s1270 = acc1275.done();
  }
  const zf::S s1280 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1286 = zf::Path::cat(a0, K[4]);
  zf::S s1279;
  {
    zf::Acc acc1284(st);
    for (zf::Arcs it1281(st, s1280); it1281.next();) {
      rt.tick();
      const zf::Label h1282 = it1281.label;
      const zf::S t1283 = it1281.target;
      const zf::S s1287 = r74(rt, p1286, a1, a2, t1283);
      const zf::S r1285 = s1287;
      acc1284.add(r1285);
    }
    s1279 = acc1284.done();
  }
  res1269 = zf::mat(st, zf::uni(zf::base(s1270), zf::base(s1279)));
  rt.keep(k1268, res1269);
  return res1269;
}
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1288(-75);
  k1288.add(a0);
  k1288.add(a1);
  k1288.add(a2);
  k1288.add(b0);
  zf::S res1289;
  if (rt.look(k1288, res1289)) return res1289;
  const zf::S s1291 = st.unwrap(L[0], K[1]);
  const zf::S s1292 = st.unwrap(b0, K[1]);
  const zf::S s1293 = zf::mat(st, zf::sub(zf::base(s1291), zf::base(s1292)));
  const zf::S s1294 = zf::mat(st, zf::res(st, zf::base(s1293), zf::single(st, K[3])));
  const zf::Path p1300 = zf::Path::cat(K[0], K[3]);
  zf::S s1290;
  {
    zf::Acc acc1298(st);
    for (zf::Arcs it1295(st, s1294); it1295.next();) {
      rt.tick();
      const zf::Label h1296 = it1295.label;
      const zf::S t1297 = it1295.target;
      const zf::S s1301 = r85(rt, p1300, a1, a2, a0, t1297, b0);
      const zf::S r1299 = s1301;
      acc1298.add(r1299);
    }
    s1290 = acc1298.done();
  }
  const zf::S s1303 = zf::mat(st, zf::res(st, zf::base(s1293), zf::single(st, K[4])));
  const zf::Path p1309 = zf::Path::cat(K[0], K[4]);
  zf::S s1302;
  {
    zf::Acc acc1307(st);
    for (zf::Arcs it1304(st, s1303); it1304.next();) {
      rt.tick();
      const zf::Label h1305 = it1304.label;
      const zf::S t1306 = it1304.target;
      const zf::S s1310 = r86(rt, p1309, a1, a2, a0, t1306, b0);
      const zf::S r1308 = s1310;
      acc1307.add(r1308);
    }
    s1302 = acc1307.done();
  }
  res1289 = zf::mat(st, zf::uni(zf::base(s1290), zf::base(s1302)));
  rt.keep(k1288, res1289);
  return res1289;
}
static zf::S r75(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1311(-76);
  k1311.add(a0);
  k1311.add(a1);
  k1311.add(a2);
  k1311.add(b0);
  zf::S res1312;
  if (rt.look(k1311, res1312)) return res1312;
  const zf::S s1314 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1320 = zf::Path::cat(a0, K[3]);
  zf::S s1313;
  {
    zf::Acc acc1318(st);
    for (zf::Arcs it1315(st, s1314); it1315.next();) {
      rt.tick();
      const zf::Label h1316 = it1315.label;
      const zf::S t1317 = it1315.target;
      const zf::S s1321 = r87(rt, p1320, a1, a2, t1317);
      const zf::S r1319 = s1321;
      acc1318.add(r1319);
    }
    s1313 = acc1318.done();
  }
  const zf::S s1323 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1329 = zf::Path::cat(a0, K[4]);
  zf::S s1322;
  {
    zf::Acc acc1327(st);
    for (zf::Arcs it1324(st, s1323); it1324.next();) {
      rt.tick();
      const zf::Label h1325 = it1324.label;
      const zf::S t1326 = it1324.target;
      const zf::S s1330 = r88(rt, p1329, a1, a2, t1326);
      const zf::S r1328 = s1330;
      acc1327.add(r1328);
    }
    s1322 = acc1327.done();
  }
  res1312 = zf::mat(st, zf::uni(zf::base(s1313), zf::base(s1322)));
  rt.keep(k1311, res1312);
  return res1312;
}
static zf::S r76(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1331(-77);
  k1331.add(a0);
  k1331.add(a1);
  k1331.add(a2);
  k1331.add(b0);
  zf::S res1332;
  if (rt.look(k1331, res1332)) return res1332;
  const zf::S s1334 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1340 = zf::Path::cat(a0, K[3]);
  zf::S s1333;
  {
    zf::Acc acc1338(st);
    for (zf::Arcs it1335(st, s1334); it1335.next();) {
      rt.tick();
      const zf::Label h1336 = it1335.label;
      const zf::S t1337 = it1335.target;
      const zf::S s1341 = r87(rt, p1340, a1, a2, t1337);
      const zf::S r1339 = s1341;
      acc1338.add(r1339);
    }
    s1333 = acc1338.done();
  }
  const zf::S s1343 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1349 = zf::Path::cat(a0, K[4]);
  zf::S s1342;
  {
    zf::Acc acc1347(st);
    for (zf::Arcs it1344(st, s1343); it1344.next();) {
      rt.tick();
      const zf::Label h1345 = it1344.label;
      const zf::S t1346 = it1344.target;
      const zf::S s1350 = r61(rt, p1349, a1, a2, t1346);
      const zf::S r1348 = s1350;
      acc1347.add(r1348);
    }
    s1342 = acc1347.done();
  }
  res1332 = zf::mat(st, zf::uni(zf::base(s1333), zf::base(s1342)));
  rt.keep(k1331, res1332);
  return res1332;
}
static zf::S r77(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1351(-78);
  k1351.add(a0);
  k1351.add(a1);
  k1351.add(b0);
  k1351.add(b1);
  zf::S res1352;
  if (rt.look(k1351, res1352)) return res1352;
  const zf::S s1354 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1360 = zf::Path::cat(a0, K[3]);
  zf::S s1353;
  {
    zf::Acc acc1358(st);
    for (zf::Arcs it1355(st, s1354); it1355.next();) {
      rt.tick();
      const zf::Label h1356 = it1355.label;
      const zf::S t1357 = it1355.target;
      const zf::S s1361 = r89(rt, p1360, a1, t1357, b1);
      const zf::S r1359 = s1361;
      acc1358.add(r1359);
    }
    s1353 = acc1358.done();
  }
  const zf::S s1363 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1369 = zf::Path::cat(a0, K[4]);
  zf::S s1362;
  {
    zf::Acc acc1367(st);
    for (zf::Arcs it1364(st, s1363); it1364.next();) {
      rt.tick();
      const zf::Label h1365 = it1364.label;
      const zf::S t1366 = it1364.target;
      const zf::S s1370 = r90(rt, p1369, a1, t1366, b1);
      const zf::S r1368 = s1370;
      acc1367.add(r1368);
    }
    s1362 = acc1367.done();
  }
  res1352 = zf::mat(st, zf::uni(zf::base(s1353), zf::base(s1362)));
  rt.keep(k1351, res1352);
  return res1352;
}
static zf::S r78(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1371(-79);
  k1371.add(a0);
  k1371.add(a1);
  k1371.add(b0);
  k1371.add(b1);
  zf::S res1372;
  if (rt.look(k1371, res1372)) return res1372;
  const zf::S s1374 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1380 = zf::Path::cat(a0, K[3]);
  zf::S s1373;
  {
    zf::Acc acc1378(st);
    for (zf::Arcs it1375(st, s1374); it1375.next();) {
      rt.tick();
      const zf::Label h1376 = it1375.label;
      const zf::S t1377 = it1375.target;
      const zf::S s1381 = r89(rt, p1380, a1, t1377, b1);
      const zf::S r1379 = s1381;
      acc1378.add(r1379);
    }
    s1373 = acc1378.done();
  }
  const zf::S s1383 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1389 = zf::Path::cat(a0, K[4]);
  zf::S s1382;
  {
    zf::Acc acc1387(st);
    for (zf::Arcs it1384(st, s1383); it1384.next();) {
      rt.tick();
      const zf::Label h1385 = it1384.label;
      const zf::S t1386 = it1384.target;
      const zf::S s1390 = r65(rt, p1389, a1, t1386, b1);
      const zf::S r1388 = s1390;
      acc1387.add(r1388);
    }
    s1382 = acc1387.done();
  }
  res1372 = zf::mat(st, zf::uni(zf::base(s1373), zf::base(s1382)));
  rt.keep(k1371, res1372);
  return res1372;
}
static zf::S r79(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1391(-80);
  k1391.add(a0);
  k1391.add(a1);
  k1391.add(b0);
  zf::S res1392;
  if (rt.look(k1391, res1392)) return res1392;
  const zf::S s1394 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1400 = zf::Path::cat(a0, K[3]);
  zf::S s1393;
  {
    zf::Acc acc1398(st);
    for (zf::Arcs it1395(st, s1394); it1395.next();) {
      rt.tick();
      const zf::Label h1396 = it1395.label;
      const zf::S t1397 = it1395.target;
      const zf::S s1401 = r91(rt, p1400, a1, t1397);
      const zf::S r1399 = s1401;
      acc1398.add(r1399);
    }
    s1393 = acc1398.done();
  }
  const zf::S s1403 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1409 = zf::Path::cat(a0, K[4]);
  zf::S s1402;
  {
    zf::Acc acc1407(st);
    for (zf::Arcs it1404(st, s1403); it1404.next();) {
      rt.tick();
      const zf::Label h1405 = it1404.label;
      const zf::S t1406 = it1404.target;
      const zf::S s1410 = r92(rt, p1409, a1, t1406);
      const zf::S r1408 = s1410;
      acc1407.add(r1408);
    }
    s1402 = acc1407.done();
  }
  res1392 = zf::mat(st, zf::uni(zf::base(s1393), zf::base(s1402)));
  rt.keep(k1391, res1392);
  return res1392;
}
static zf::S r80(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1411(-81);
  k1411.add(a0);
  k1411.add(a1);
  k1411.add(b0);
  zf::S res1412;
  if (rt.look(k1411, res1412)) return res1412;
  const zf::S s1414 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1420 = zf::Path::cat(a0, K[3]);
  zf::S s1413;
  {
    zf::Acc acc1418(st);
    for (zf::Arcs it1415(st, s1414); it1415.next();) {
      rt.tick();
      const zf::Label h1416 = it1415.label;
      const zf::S t1417 = it1415.target;
      const zf::S s1421 = r91(rt, p1420, a1, t1417);
      const zf::S r1419 = s1421;
      acc1418.add(r1419);
    }
    s1413 = acc1418.done();
  }
  const zf::S s1423 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1429 = zf::Path::cat(a0, K[4]);
  zf::S s1422;
  {
    zf::Acc acc1427(st);
    for (zf::Arcs it1424(st, s1423); it1424.next();) {
      rt.tick();
      const zf::Label h1425 = it1424.label;
      const zf::S t1426 = it1424.target;
      const zf::S s1430 = r69(rt, p1429, a1, t1426);
      const zf::S r1428 = s1430;
      acc1427.add(r1428);
    }
    s1422 = acc1427.done();
  }
  res1412 = zf::mat(st, zf::uni(zf::base(s1413), zf::base(s1422)));
  rt.keep(k1411, res1412);
  return res1412;
}
static zf::S r81(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1431(-82);
  k1431.add(a0);
  k1431.add(a1);
  k1431.add(a2);
  k1431.add(b0);
  k1431.add(b1);
  zf::S res1432;
  if (rt.look(k1431, res1432)) return res1432;
  const zf::S s1434 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1440 = zf::Path::cat(a0, K[3]);
  zf::S s1433;
  {
    zf::Acc acc1438(st);
    for (zf::Arcs it1435(st, s1434); it1435.next();) {
      rt.tick();
      const zf::Label h1436 = it1435.label;
      const zf::S t1437 = it1435.target;
      const zf::S s1441 = r93(rt, p1440, a1, a2, t1437, b1);
      const zf::S r1439 = s1441;
      acc1438.add(r1439);
    }
    s1433 = acc1438.done();
  }
  const zf::S s1443 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1449 = zf::Path::cat(a0, K[4]);
  zf::S s1442;
  {
    zf::Acc acc1447(st);
    for (zf::Arcs it1444(st, s1443); it1444.next();) {
      rt.tick();
      const zf::Label h1445 = it1444.label;
      const zf::S t1446 = it1444.target;
      const zf::S s1450 = r94(rt, p1449, a1, a2, t1446, b1);
      const zf::S r1448 = s1450;
      acc1447.add(r1448);
    }
    s1442 = acc1447.done();
  }
  res1432 = zf::mat(st, zf::uni(zf::base(s1433), zf::base(s1442)));
  rt.keep(k1431, res1432);
  return res1432;
}
static zf::S r82(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1451(-83);
  k1451.add(a0);
  k1451.add(a1);
  k1451.add(b0);
  zf::S res1452;
  if (rt.look(k1451, res1452)) return res1452;
  const zf::S s1454 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1460 = zf::Path::cat(a0, K[4]);
  zf::S s1453;
  {
    zf::Acc acc1458(st);
    for (zf::Arcs it1455(st, s1454); it1455.next();) {
      rt.tick();
      const zf::Label h1456 = it1455.label;
      const zf::S t1457 = it1455.target;
      const zf::S s1461 = r40(rt, p1460, a1, t1457);
      const zf::S r1459 = s1461;
      acc1458.add(r1459);
    }
    s1453 = acc1458.done();
  }
  res1452 = s1453;
  rt.keep(k1451, res1452);
  return res1452;
}
static zf::S r83(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1462(-84);
  k1462.add(a0);
  k1462.add(a1);
  k1462.add(a2);
  k1462.add(b0);
  zf::S res1463;
  if (rt.look(k1462, res1463)) return res1463;
  const zf::S s1465 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1471 = zf::Path::cat(a0, K[3]);
  zf::S s1464;
  {
    zf::Acc acc1469(st);
    for (zf::Arcs it1466(st, s1465); it1466.next();) {
      rt.tick();
      const zf::Label h1467 = it1466.label;
      const zf::S t1468 = it1466.target;
      const zf::S s1472 = r95(rt, p1471, a1, a2, t1468);
      const zf::S r1470 = s1472;
      acc1469.add(r1470);
    }
    s1464 = acc1469.done();
  }
  const zf::S s1474 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1480 = zf::Path::cat(a0, K[4]);
  zf::S s1473;
  {
    zf::Acc acc1478(st);
    for (zf::Arcs it1475(st, s1474); it1475.next();) {
      rt.tick();
      const zf::Label h1476 = it1475.label;
      const zf::S t1477 = it1475.target;
      const zf::S s1481 = r96(rt, p1480, a1, a2, t1477);
      const zf::S r1479 = s1481;
      acc1478.add(r1479);
    }
    s1473 = acc1478.done();
  }
  res1463 = zf::mat(st, zf::uni(zf::base(s1464), zf::base(s1473)));
  rt.keep(k1462, res1463);
  return res1463;
}
static zf::S r84(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1482(-85);
  k1482.add(a0);
  k1482.add(a1);
  k1482.add(a2);
  k1482.add(b0);
  zf::S res1483;
  if (rt.look(k1482, res1483)) return res1483;
  const zf::S s1485 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1491 = zf::Path::cat(a0, K[3]);
  zf::S s1484;
  {
    zf::Acc acc1489(st);
    for (zf::Arcs it1486(st, s1485); it1486.next();) {
      rt.tick();
      const zf::Label h1487 = it1486.label;
      const zf::S t1488 = it1486.target;
      const zf::S s1492 = r95(rt, p1491, a1, a2, t1488);
      const zf::S r1490 = s1492;
      acc1489.add(r1490);
    }
    s1484 = acc1489.done();
  }
  const zf::S s1494 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1500 = zf::Path::cat(a0, K[4]);
  zf::S s1493;
  {
    zf::Acc acc1498(st);
    for (zf::Arcs it1495(st, s1494); it1495.next();) {
      rt.tick();
      const zf::Label h1496 = it1495.label;
      const zf::S t1497 = it1495.target;
      const zf::S s1501 = r74(rt, p1500, a1, a2, t1497);
      const zf::S r1499 = s1501;
      acc1498.add(r1499);
    }
    s1493 = acc1498.done();
  }
  res1483 = zf::mat(st, zf::uni(zf::base(s1484), zf::base(s1493)));
  rt.keep(k1482, res1483);
  return res1483;
}
static zf::S r85(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1502(-86);
  k1502.add(a0);
  k1502.add(a1);
  k1502.add(a2);
  k1502.add(a3);
  k1502.add(b0);
  k1502.add(b1);
  zf::S res1503;
  if (rt.look(k1502, res1503)) return res1503;
  const zf::S s1505 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1511 = zf::Path::cat(a0, K[3]);
  zf::S s1504;
  {
    zf::Acc acc1509(st);
    for (zf::Arcs it1506(st, s1505); it1506.next();) {
      rt.tick();
      const zf::Label h1507 = it1506.label;
      const zf::S t1508 = it1506.target;
      const zf::S s1512 = r97(rt, p1511, a1, a2, a3, t1508, b1);
      const zf::S r1510 = s1512;
      acc1509.add(r1510);
    }
    s1504 = acc1509.done();
  }
  const zf::S s1514 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1520 = zf::Path::cat(a0, K[4]);
  zf::S s1513;
  {
    zf::Acc acc1518(st);
    for (zf::Arcs it1515(st, s1514); it1515.next();) {
      rt.tick();
      const zf::Label h1516 = it1515.label;
      const zf::S t1517 = it1515.target;
      const zf::S s1521 = r98(rt, p1520, a1, a2, a3, t1517, b1);
      const zf::S r1519 = s1521;
      acc1518.add(r1519);
    }
    s1513 = acc1518.done();
  }
  res1503 = zf::mat(st, zf::uni(zf::base(s1504), zf::base(s1513)));
  rt.keep(k1502, res1503);
  return res1503;
}
static zf::S r86(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1522(-87);
  k1522.add(a0);
  k1522.add(a1);
  k1522.add(a2);
  k1522.add(a3);
  k1522.add(b0);
  k1522.add(b1);
  zf::S res1523;
  if (rt.look(k1522, res1523)) return res1523;
  const zf::S s1525 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1531 = zf::Path::cat(a0, K[3]);
  zf::S s1524;
  {
    zf::Acc acc1529(st);
    for (zf::Arcs it1526(st, s1525); it1526.next();) {
      rt.tick();
      const zf::Label h1527 = it1526.label;
      const zf::S t1528 = it1526.target;
      const zf::S s1532 = r97(rt, p1531, a1, a2, a3, t1528, b1);
      const zf::S r1530 = s1532;
      acc1529.add(r1530);
    }
    s1524 = acc1529.done();
  }
  const zf::S s1534 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1540 = zf::Path::cat(a0, K[4]);
  zf::S s1533;
  {
    zf::Acc acc1538(st);
    for (zf::Arcs it1535(st, s1534); it1535.next();) {
      rt.tick();
      const zf::Label h1536 = it1535.label;
      const zf::S t1537 = it1535.target;
      const zf::S s1541 = r99(rt, p1540, a1, a2, a3, t1537, b1);
      const zf::S r1539 = s1541;
      acc1538.add(r1539);
    }
    s1533 = acc1538.done();
  }
  res1523 = zf::mat(st, zf::uni(zf::base(s1524), zf::base(s1533)));
  rt.keep(k1522, res1523);
  return res1523;
}
static zf::S r87(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1542(-88);
  k1542.add(a0);
  k1542.add(a1);
  k1542.add(a2);
  k1542.add(b0);
  zf::S res1543;
  if (rt.look(k1542, res1543)) return res1543;
  const zf::S s1545 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1551 = zf::Path::cat(a0, K[4]);
  zf::S s1544;
  {
    zf::Acc acc1549(st);
    for (zf::Arcs it1546(st, s1545); it1546.next();) {
      rt.tick();
      const zf::Label h1547 = it1546.label;
      const zf::S t1548 = it1546.target;
      const zf::S s1552 = r100(rt, p1551, a1, a2, t1548);
      const zf::S r1550 = s1552;
      acc1549.add(r1550);
    }
    s1544 = acc1549.done();
  }
  res1543 = s1544;
  rt.keep(k1542, res1543);
  return res1543;
}
static zf::S r88(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1553(-89);
  k1553.add(a0);
  k1553.add(a1);
  k1553.add(a2);
  k1553.add(b0);
  zf::S res1554;
  if (rt.look(k1553, res1554)) return res1554;
  const zf::S s1556 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1562 = zf::Path::cat(a0, K[4]);
  zf::S s1555;
  {
    zf::Acc acc1560(st);
    for (zf::Arcs it1557(st, s1556); it1557.next();) {
      rt.tick();
      const zf::Label h1558 = it1557.label;
      const zf::S t1559 = it1557.target;
      const zf::S s1563 = r61(rt, p1562, a1, a2, t1559);
      const zf::S r1561 = s1563;
      acc1560.add(r1561);
    }
    s1555 = acc1560.done();
  }
  res1554 = s1555;
  rt.keep(k1553, res1554);
  return res1554;
}
static zf::S r89(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1564(-90);
  k1564.add(a0);
  k1564.add(a1);
  k1564.add(b0);
  k1564.add(b1);
  zf::S res1565;
  if (rt.look(k1564, res1565)) return res1565;
  const zf::S s1567 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1573 = zf::Path::cat(a0, K[4]);
  zf::S s1566;
  {
    zf::Acc acc1571(st);
    for (zf::Arcs it1568(st, s1567); it1568.next();) {
      rt.tick();
      const zf::Label h1569 = it1568.label;
      const zf::S t1570 = it1568.target;
      const zf::S s1574 = r101(rt, p1573, a1, t1570, b1);
      const zf::S r1572 = s1574;
      acc1571.add(r1572);
    }
    s1566 = acc1571.done();
  }
  res1565 = s1566;
  rt.keep(k1564, res1565);
  return res1565;
}
static zf::S r90(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1575(-91);
  k1575.add(a0);
  k1575.add(a1);
  k1575.add(b0);
  k1575.add(b1);
  zf::S res1576;
  if (rt.look(k1575, res1576)) return res1576;
  const zf::S s1578 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1584 = zf::Path::cat(a0, K[4]);
  zf::S s1577;
  {
    zf::Acc acc1582(st);
    for (zf::Arcs it1579(st, s1578); it1579.next();) {
      rt.tick();
      const zf::Label h1580 = it1579.label;
      const zf::S t1581 = it1579.target;
      const zf::S s1585 = r65(rt, p1584, a1, t1581, b1);
      const zf::S r1583 = s1585;
      acc1582.add(r1583);
    }
    s1577 = acc1582.done();
  }
  res1576 = s1577;
  rt.keep(k1575, res1576);
  return res1576;
}
static zf::S r91(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1586(-92);
  k1586.add(a0);
  k1586.add(a1);
  k1586.add(b0);
  zf::S res1587;
  if (rt.look(k1586, res1587)) return res1587;
  const zf::S s1589 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1595 = zf::Path::cat(a0, K[4]);
  zf::S s1588;
  {
    zf::Acc acc1593(st);
    for (zf::Arcs it1590(st, s1589); it1590.next();) {
      rt.tick();
      const zf::Label h1591 = it1590.label;
      const zf::S t1592 = it1590.target;
      const zf::S s1596 = r102(rt, p1595, a1, t1592);
      const zf::S r1594 = s1596;
      acc1593.add(r1594);
    }
    s1588 = acc1593.done();
  }
  res1587 = s1588;
  rt.keep(k1586, res1587);
  return res1587;
}
static zf::S r92(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1597(-93);
  k1597.add(a0);
  k1597.add(a1);
  k1597.add(b0);
  zf::S res1598;
  if (rt.look(k1597, res1598)) return res1598;
  const zf::S s1600 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1606 = zf::Path::cat(a0, K[4]);
  zf::S s1599;
  {
    zf::Acc acc1604(st);
    for (zf::Arcs it1601(st, s1600); it1601.next();) {
      rt.tick();
      const zf::Label h1602 = it1601.label;
      const zf::S t1603 = it1601.target;
      const zf::S s1607 = r69(rt, p1606, a1, t1603);
      const zf::S r1605 = s1607;
      acc1604.add(r1605);
    }
    s1599 = acc1604.done();
  }
  res1598 = s1599;
  rt.keep(k1597, res1598);
  return res1598;
}
static zf::S r93(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1608(-94);
  k1608.add(a0);
  k1608.add(a1);
  k1608.add(a2);
  k1608.add(b0);
  k1608.add(b1);
  zf::S res1609;
  if (rt.look(k1608, res1609)) return res1609;
  const zf::S s1611 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1617 = zf::Path::cat(a0, K[3]);
  zf::S s1610;
  {
    zf::Acc acc1615(st);
    for (zf::Arcs it1612(st, s1611); it1612.next();) {
      rt.tick();
      const zf::Label h1613 = it1612.label;
      const zf::S t1614 = it1612.target;
      const zf::S s1618 = r103(rt, p1617, a1, a2, t1614, b1);
      const zf::S r1616 = s1618;
      acc1615.add(r1616);
    }
    s1610 = acc1615.done();
  }
  const zf::S s1620 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1626 = zf::Path::cat(a0, K[4]);
  zf::S s1619;
  {
    zf::Acc acc1624(st);
    for (zf::Arcs it1621(st, s1620); it1621.next();) {
      rt.tick();
      const zf::Label h1622 = it1621.label;
      const zf::S t1623 = it1621.target;
      const zf::S s1627 = r104(rt, p1626, a1, a2, t1623, b1);
      const zf::S r1625 = s1627;
      acc1624.add(r1625);
    }
    s1619 = acc1624.done();
  }
  res1609 = zf::mat(st, zf::uni(zf::base(s1610), zf::base(s1619)));
  rt.keep(k1608, res1609);
  return res1609;
}
static zf::S r94(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1628(-95);
  k1628.add(a0);
  k1628.add(a1);
  k1628.add(a2);
  k1628.add(b0);
  k1628.add(b1);
  zf::S res1629;
  if (rt.look(k1628, res1629)) return res1629;
  const zf::S s1631 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1637 = zf::Path::cat(a0, K[3]);
  zf::S s1630;
  {
    zf::Acc acc1635(st);
    for (zf::Arcs it1632(st, s1631); it1632.next();) {
      rt.tick();
      const zf::Label h1633 = it1632.label;
      const zf::S t1634 = it1632.target;
      const zf::S s1638 = r103(rt, p1637, a1, a2, t1634, b1);
      const zf::S r1636 = s1638;
      acc1635.add(r1636);
    }
    s1630 = acc1635.done();
  }
  const zf::S s1640 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1646 = zf::Path::cat(a0, K[4]);
  zf::S s1639;
  {
    zf::Acc acc1644(st);
    for (zf::Arcs it1641(st, s1640); it1641.next();) {
      rt.tick();
      const zf::Label h1642 = it1641.label;
      const zf::S t1643 = it1641.target;
      const zf::S s1647 = r105(rt, p1646, a1, a2, t1643, b1);
      const zf::S r1645 = s1647;
      acc1644.add(r1645);
    }
    s1639 = acc1644.done();
  }
  res1629 = zf::mat(st, zf::uni(zf::base(s1630), zf::base(s1639)));
  rt.keep(k1628, res1629);
  return res1629;
}
static zf::S r95(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1648(-96);
  k1648.add(a0);
  k1648.add(a1);
  k1648.add(a2);
  k1648.add(b0);
  zf::S res1649;
  if (rt.look(k1648, res1649)) return res1649;
  const zf::S s1651 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1657 = zf::Path::cat(a0, K[4]);
  zf::S s1650;
  {
    zf::Acc acc1655(st);
    for (zf::Arcs it1652(st, s1651); it1652.next();) {
      rt.tick();
      const zf::Label h1653 = it1652.label;
      const zf::S t1654 = it1652.target;
      const zf::S s1658 = r106(rt, p1657, a1, a2, t1654);
      const zf::S r1656 = s1658;
      acc1655.add(r1656);
    }
    s1650 = acc1655.done();
  }
  res1649 = s1650;
  rt.keep(k1648, res1649);
  return res1649;
}
static zf::S r96(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1659(-97);
  k1659.add(a0);
  k1659.add(a1);
  k1659.add(a2);
  k1659.add(b0);
  zf::S res1660;
  if (rt.look(k1659, res1660)) return res1660;
  const zf::S s1662 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1668 = zf::Path::cat(a0, K[4]);
  zf::S s1661;
  {
    zf::Acc acc1666(st);
    for (zf::Arcs it1663(st, s1662); it1663.next();) {
      rt.tick();
      const zf::Label h1664 = it1663.label;
      const zf::S t1665 = it1663.target;
      const zf::S s1669 = r74(rt, p1668, a1, a2, t1665);
      const zf::S r1667 = s1669;
      acc1666.add(r1667);
    }
    s1661 = acc1666.done();
  }
  res1660 = s1661;
  rt.keep(k1659, res1660);
  return res1660;
}
static zf::S r97(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1670(-98);
  k1670.add(a0);
  k1670.add(a1);
  k1670.add(a2);
  k1670.add(a3);
  k1670.add(b0);
  k1670.add(b1);
  zf::S res1671;
  if (rt.look(k1670, res1671)) return res1671;
  const zf::S s1673 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1679 = zf::Path::cat(a0, K[3]);
  zf::S s1672;
  {
    zf::Acc acc1677(st);
    for (zf::Arcs it1674(st, s1673); it1674.next();) {
      rt.tick();
      const zf::Label h1675 = it1674.label;
      const zf::S t1676 = it1674.target;
      const zf::S s1680 = r107(rt, p1679, a1, a2, a3, t1676, b1);
      const zf::S r1678 = s1680;
      acc1677.add(r1678);
    }
    s1672 = acc1677.done();
  }
  const zf::S s1682 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1688 = zf::Path::cat(a0, K[4]);
  zf::S s1681;
  {
    zf::Acc acc1686(st);
    for (zf::Arcs it1683(st, s1682); it1683.next();) {
      rt.tick();
      const zf::Label h1684 = it1683.label;
      const zf::S t1685 = it1683.target;
      const zf::S s1689 = r108(rt, p1688, a1, a2, a3, t1685, b1);
      const zf::S r1687 = s1689;
      acc1686.add(r1687);
    }
    s1681 = acc1686.done();
  }
  res1671 = zf::mat(st, zf::uni(zf::base(s1672), zf::base(s1681)));
  rt.keep(k1670, res1671);
  return res1671;
}
static zf::S r98(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1690(-99);
  k1690.add(a0);
  k1690.add(a1);
  k1690.add(a2);
  k1690.add(a3);
  k1690.add(b0);
  k1690.add(b1);
  zf::S res1691;
  if (rt.look(k1690, res1691)) return res1691;
  const zf::S s1693 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1699 = zf::Path::cat(a0, K[3]);
  zf::S s1692;
  {
    zf::Acc acc1697(st);
    for (zf::Arcs it1694(st, s1693); it1694.next();) {
      rt.tick();
      const zf::Label h1695 = it1694.label;
      const zf::S t1696 = it1694.target;
      const zf::S s1700 = r107(rt, p1699, a1, a2, a3, t1696, b1);
      const zf::S r1698 = s1700;
      acc1697.add(r1698);
    }
    s1692 = acc1697.done();
  }
  const zf::S s1702 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1708 = zf::Path::cat(a0, K[4]);
  zf::S s1701;
  {
    zf::Acc acc1706(st);
    for (zf::Arcs it1703(st, s1702); it1703.next();) {
      rt.tick();
      const zf::Label h1704 = it1703.label;
      const zf::S t1705 = it1703.target;
      const zf::S s1709 = r99(rt, p1708, a1, a2, a3, t1705, b1);
      const zf::S r1707 = s1709;
      acc1706.add(r1707);
    }
    s1701 = acc1706.done();
  }
  res1691 = zf::mat(st, zf::uni(zf::base(s1692), zf::base(s1701)));
  rt.keep(k1690, res1691);
  return res1691;
}
static zf::S r99(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1710(-100);
  k1710.add(a0);
  k1710.add(a1);
  k1710.add(a2);
  k1710.add(a3);
  k1710.add(b0);
  k1710.add(b1);
  zf::S res1711;
  if (rt.look(k1710, res1711)) return res1711;
  const zf::S s1713 = st.unwrap(L[0], K[1]);
  const zf::S s1714 = zf::mat(st, zf::res(st, zf::base(s1713), zf::single(st, K[3])));
  const zf::Path p1720 = zf::Path::cat(K[0], K[3]);
  zf::S s1712;
  {
    zf::Acc acc1718(st);
    for (zf::Arcs it1715(st, s1714); it1715.next();) {
      rt.tick();
      const zf::Label h1716 = it1715.label;
      const zf::S t1717 = it1715.target;
      const zf::S s1721 = r43(rt, p1720, K[1], a0, t1717);
      const zf::S r1719 = s1721;
      acc1718.add(r1719);
    }
    s1712 = acc1718.done();
  }
  const zf::S s1723 = zf::mat(st, zf::res(st, zf::base(s1713), zf::single(st, K[4])));
  const zf::Path p1729 = zf::Path::cat(K[0], K[4]);
  zf::S s1722;
  {
    zf::Acc acc1727(st);
    for (zf::Arcs it1724(st, s1723); it1724.next();) {
      rt.tick();
      const zf::Label h1725 = it1724.label;
      const zf::S t1726 = it1724.target;
      const zf::S s1730 = r44(rt, p1729, K[1], a0, t1726);
      const zf::S r1728 = s1730;
      acc1727.add(r1728);
    }
    s1722 = acc1727.done();
  }
  const zf::Path p1731 = zf::Path::cat(a1, a2);
  const zf::Path p1732 = zf::Path::cat(p1731, a3);
  res1711 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::inter(zf::uni(zf::base(s1712), zf::base(s1722)), zf::cat(zf::base(s1713), s1713)), zf::base(b1)), p1732), a0));
  rt.keep(k1710, res1711);
  return res1711;
}
static zf::S r100(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1733(-101);
  k1733.add(a0);
  k1733.add(a1);
  k1733.add(a2);
  k1733.add(b0);
  zf::S res1734;
  if (rt.look(k1733, res1734)) return res1734;
  const zf::S s1736 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1742 = zf::Path::cat(a0, K[4]);
  zf::S s1735;
  {
    zf::Acc acc1740(st);
    for (zf::Arcs it1737(st, s1736); it1737.next();) {
      rt.tick();
      const zf::Label h1738 = it1737.label;
      const zf::S t1739 = it1737.target;
      const zf::S s1743 = r61(rt, p1742, a1, a2, t1739);
      const zf::S r1741 = s1743;
      acc1740.add(r1741);
    }
    s1735 = acc1740.done();
  }
  res1734 = s1735;
  rt.keep(k1733, res1734);
  return res1734;
}
static zf::S r101(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1744(-102);
  k1744.add(a0);
  k1744.add(a1);
  k1744.add(b0);
  k1744.add(b1);
  zf::S res1745;
  if (rt.look(k1744, res1745)) return res1745;
  const zf::S s1747 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1753 = zf::Path::cat(a0, K[4]);
  zf::S s1746;
  {
    zf::Acc acc1751(st);
    for (zf::Arcs it1748(st, s1747); it1748.next();) {
      rt.tick();
      const zf::Label h1749 = it1748.label;
      const zf::S t1750 = it1748.target;
      const zf::S s1754 = r65(rt, p1753, a1, t1750, b1);
      const zf::S r1752 = s1754;
      acc1751.add(r1752);
    }
    s1746 = acc1751.done();
  }
  res1745 = s1746;
  rt.keep(k1744, res1745);
  return res1745;
}
static zf::S r102(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1755(-103);
  k1755.add(a0);
  k1755.add(a1);
  k1755.add(b0);
  zf::S res1756;
  if (rt.look(k1755, res1756)) return res1756;
  const zf::S s1758 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1764 = zf::Path::cat(a0, K[4]);
  zf::S s1757;
  {
    zf::Acc acc1762(st);
    for (zf::Arcs it1759(st, s1758); it1759.next();) {
      rt.tick();
      const zf::Label h1760 = it1759.label;
      const zf::S t1761 = it1759.target;
      const zf::S s1765 = r69(rt, p1764, a1, t1761);
      const zf::S r1763 = s1765;
      acc1762.add(r1763);
    }
    s1757 = acc1762.done();
  }
  res1756 = s1757;
  rt.keep(k1755, res1756);
  return res1756;
}
static zf::S r103(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1766(-104);
  k1766.add(a0);
  k1766.add(a1);
  k1766.add(a2);
  k1766.add(b0);
  k1766.add(b1);
  zf::S res1767;
  if (rt.look(k1766, res1767)) return res1767;
  const zf::S s1769 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1775 = zf::Path::cat(a0, K[3]);
  zf::S s1768;
  {
    zf::Acc acc1773(st);
    for (zf::Arcs it1770(st, s1769); it1770.next();) {
      rt.tick();
      const zf::Label h1771 = it1770.label;
      const zf::S t1772 = it1770.target;
      const zf::S s1776 = r109(rt, p1775, a1, a2, t1772, b1);
      const zf::S r1774 = s1776;
      acc1773.add(r1774);
    }
    s1768 = acc1773.done();
  }
  const zf::S s1778 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1784 = zf::Path::cat(a0, K[4]);
  zf::S s1777;
  {
    zf::Acc acc1782(st);
    for (zf::Arcs it1779(st, s1778); it1779.next();) {
      rt.tick();
      const zf::Label h1780 = it1779.label;
      const zf::S t1781 = it1779.target;
      const zf::S s1785 = r110(rt, p1784, a1, a2, t1781, b1);
      const zf::S r1783 = s1785;
      acc1782.add(r1783);
    }
    s1777 = acc1782.done();
  }
  res1767 = zf::mat(st, zf::uni(zf::base(s1768), zf::base(s1777)));
  rt.keep(k1766, res1767);
  return res1767;
}
static zf::S r104(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1786(-105);
  k1786.add(a0);
  k1786.add(a1);
  k1786.add(a2);
  k1786.add(b0);
  k1786.add(b1);
  zf::S res1787;
  if (rt.look(k1786, res1787)) return res1787;
  const zf::S s1789 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1795 = zf::Path::cat(a0, K[3]);
  zf::S s1788;
  {
    zf::Acc acc1793(st);
    for (zf::Arcs it1790(st, s1789); it1790.next();) {
      rt.tick();
      const zf::Label h1791 = it1790.label;
      const zf::S t1792 = it1790.target;
      const zf::S s1796 = r109(rt, p1795, a1, a2, t1792, b1);
      const zf::S r1794 = s1796;
      acc1793.add(r1794);
    }
    s1788 = acc1793.done();
  }
  const zf::S s1798 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1804 = zf::Path::cat(a0, K[4]);
  zf::S s1797;
  {
    zf::Acc acc1802(st);
    for (zf::Arcs it1799(st, s1798); it1799.next();) {
      rt.tick();
      const zf::Label h1800 = it1799.label;
      const zf::S t1801 = it1799.target;
      const zf::S s1805 = r105(rt, p1804, a1, a2, t1801, b1);
      const zf::S r1803 = s1805;
      acc1802.add(r1803);
    }
    s1797 = acc1802.done();
  }
  res1787 = zf::mat(st, zf::uni(zf::base(s1788), zf::base(s1797)));
  rt.keep(k1786, res1787);
  return res1787;
}
static zf::S r105(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1806(-106);
  k1806.add(a0);
  k1806.add(a1);
  k1806.add(a2);
  k1806.add(b0);
  k1806.add(b1);
  zf::S res1807;
  if (rt.look(k1806, res1807)) return res1807;
  const zf::S s1808 = r29(rt, a0, K[6], K[1]);
  const zf::Path p1809 = zf::Path::cat(a1, a2);
  res1807 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s1808), zf::base(b1)), p1809), a0));
  rt.keep(k1806, res1807);
  return res1807;
}
static zf::S r106(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1810(-107);
  k1810.add(a0);
  k1810.add(a1);
  k1810.add(a2);
  k1810.add(b0);
  zf::S res1811;
  if (rt.look(k1810, res1811)) return res1811;
  const zf::S s1813 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1819 = zf::Path::cat(a0, K[4]);
  zf::S s1812;
  {
    zf::Acc acc1817(st);
    for (zf::Arcs it1814(st, s1813); it1814.next();) {
      rt.tick();
      const zf::Label h1815 = it1814.label;
      const zf::S t1816 = it1814.target;
      const zf::S s1820 = r74(rt, p1819, a1, a2, t1816);
      const zf::S r1818 = s1820;
      acc1817.add(r1818);
    }
    s1812 = acc1817.done();
  }
  res1811 = s1812;
  rt.keep(k1810, res1811);
  return res1811;
}
static zf::S r107(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1821(-108);
  k1821.add(a0);
  k1821.add(a1);
  k1821.add(a2);
  k1821.add(a3);
  k1821.add(b0);
  k1821.add(b1);
  zf::S res1822;
  if (rt.look(k1821, res1822)) return res1822;
  const zf::S s1824 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1830 = zf::Path::cat(a0, K[3]);
  zf::S s1823;
  {
    zf::Acc acc1828(st);
    for (zf::Arcs it1825(st, s1824); it1825.next();) {
      rt.tick();
      const zf::Label h1826 = it1825.label;
      const zf::S t1827 = it1825.target;
      const zf::S s1831 = r111(rt, p1830, a1, a2, a3, t1827, b1);
      const zf::S r1829 = s1831;
      acc1828.add(r1829);
    }
    s1823 = acc1828.done();
  }
  const zf::S s1833 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1839 = zf::Path::cat(a0, K[4]);
  zf::S s1832;
  {
    zf::Acc acc1837(st);
    for (zf::Arcs it1834(st, s1833); it1834.next();) {
      rt.tick();
      const zf::Label h1835 = it1834.label;
      const zf::S t1836 = it1834.target;
      const zf::S s1840 = r112(rt, p1839, a1, a2, a3, t1836, b1);
      const zf::S r1838 = s1840;
      acc1837.add(r1838);
    }
    s1832 = acc1837.done();
  }
  res1822 = zf::mat(st, zf::uni(zf::base(s1823), zf::base(s1832)));
  rt.keep(k1821, res1822);
  return res1822;
}
static zf::S r108(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1841(-109);
  k1841.add(a0);
  k1841.add(a1);
  k1841.add(a2);
  k1841.add(a3);
  k1841.add(b0);
  k1841.add(b1);
  zf::S res1842;
  if (rt.look(k1841, res1842)) return res1842;
  const zf::S s1844 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1850 = zf::Path::cat(a0, K[3]);
  zf::S s1843;
  {
    zf::Acc acc1848(st);
    for (zf::Arcs it1845(st, s1844); it1845.next();) {
      rt.tick();
      const zf::Label h1846 = it1845.label;
      const zf::S t1847 = it1845.target;
      const zf::S s1851 = r111(rt, p1850, a1, a2, a3, t1847, b1);
      const zf::S r1849 = s1851;
      acc1848.add(r1849);
    }
    s1843 = acc1848.done();
  }
  const zf::S s1853 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1859 = zf::Path::cat(a0, K[4]);
  zf::S s1852;
  {
    zf::Acc acc1857(st);
    for (zf::Arcs it1854(st, s1853); it1854.next();) {
      rt.tick();
      const zf::Label h1855 = it1854.label;
      const zf::S t1856 = it1854.target;
      const zf::S s1860 = r99(rt, p1859, a1, a2, a3, t1856, b1);
      const zf::S r1858 = s1860;
      acc1857.add(r1858);
    }
    s1852 = acc1857.done();
  }
  res1842 = zf::mat(st, zf::uni(zf::base(s1843), zf::base(s1852)));
  rt.keep(k1841, res1842);
  return res1842;
}
static zf::S r109(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1861(-110);
  k1861.add(a0);
  k1861.add(a1);
  k1861.add(a2);
  k1861.add(b0);
  k1861.add(b1);
  zf::S res1862;
  if (rt.look(k1861, res1862)) return res1862;
  const zf::S s1864 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1870 = zf::Path::cat(a0, K[3]);
  zf::S s1863;
  {
    zf::Acc acc1868(st);
    for (zf::Arcs it1865(st, s1864); it1865.next();) {
      rt.tick();
      const zf::Label h1866 = it1865.label;
      const zf::S t1867 = it1865.target;
      const zf::S s1871 = r113(rt, p1870, a1, a2, t1867, b1);
      const zf::S r1869 = s1871;
      acc1868.add(r1869);
    }
    s1863 = acc1868.done();
  }
  const zf::S s1873 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1879 = zf::Path::cat(a0, K[4]);
  zf::S s1872;
  {
    zf::Acc acc1877(st);
    for (zf::Arcs it1874(st, s1873); it1874.next();) {
      rt.tick();
      const zf::Label h1875 = it1874.label;
      const zf::S t1876 = it1874.target;
      const zf::S s1880 = r114(rt, p1879, a1, a2, t1876, b1);
      const zf::S r1878 = s1880;
      acc1877.add(r1878);
    }
    s1872 = acc1877.done();
  }
  res1862 = zf::mat(st, zf::uni(zf::base(s1863), zf::base(s1872)));
  rt.keep(k1861, res1862);
  return res1862;
}
static zf::S r110(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1881(-111);
  k1881.add(a0);
  k1881.add(a1);
  k1881.add(a2);
  k1881.add(b0);
  k1881.add(b1);
  zf::S res1882;
  if (rt.look(k1881, res1882)) return res1882;
  const zf::S s1884 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1890 = zf::Path::cat(a0, K[3]);
  zf::S s1883;
  {
    zf::Acc acc1888(st);
    for (zf::Arcs it1885(st, s1884); it1885.next();) {
      rt.tick();
      const zf::Label h1886 = it1885.label;
      const zf::S t1887 = it1885.target;
      const zf::S s1891 = r113(rt, p1890, a1, a2, t1887, b1);
      const zf::S r1889 = s1891;
      acc1888.add(r1889);
    }
    s1883 = acc1888.done();
  }
  const zf::S s1893 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1899 = zf::Path::cat(a0, K[4]);
  zf::S s1892;
  {
    zf::Acc acc1897(st);
    for (zf::Arcs it1894(st, s1893); it1894.next();) {
      rt.tick();
      const zf::Label h1895 = it1894.label;
      const zf::S t1896 = it1894.target;
      const zf::S s1900 = r105(rt, p1899, a1, a2, t1896, b1);
      const zf::S r1898 = s1900;
      acc1897.add(r1898);
    }
    s1892 = acc1897.done();
  }
  res1882 = zf::mat(st, zf::uni(zf::base(s1883), zf::base(s1892)));
  rt.keep(k1881, res1882);
  return res1882;
}
static zf::S r111(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1901(-112);
  k1901.add(a0);
  k1901.add(a1);
  k1901.add(a2);
  k1901.add(a3);
  k1901.add(b0);
  k1901.add(b1);
  zf::S res1902;
  if (rt.look(k1901, res1902)) return res1902;
  const zf::S s1904 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1910 = zf::Path::cat(a0, K[4]);
  zf::S s1903;
  {
    zf::Acc acc1908(st);
    for (zf::Arcs it1905(st, s1904); it1905.next();) {
      rt.tick();
      const zf::Label h1906 = it1905.label;
      const zf::S t1907 = it1905.target;
      const zf::S s1911 = r115(rt, p1910, a1, a2, a3, t1907, b1);
      const zf::S r1909 = s1911;
      acc1908.add(r1909);
    }
    s1903 = acc1908.done();
  }
  res1902 = s1903;
  rt.keep(k1901, res1902);
  return res1902;
}
static zf::S r112(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1912(-113);
  k1912.add(a0);
  k1912.add(a1);
  k1912.add(a2);
  k1912.add(a3);
  k1912.add(b0);
  k1912.add(b1);
  zf::S res1913;
  if (rt.look(k1912, res1913)) return res1913;
  const zf::S s1915 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1921 = zf::Path::cat(a0, K[4]);
  zf::S s1914;
  {
    zf::Acc acc1919(st);
    for (zf::Arcs it1916(st, s1915); it1916.next();) {
      rt.tick();
      const zf::Label h1917 = it1916.label;
      const zf::S t1918 = it1916.target;
      const zf::S s1922 = r99(rt, p1921, a1, a2, a3, t1918, b1);
      const zf::S r1920 = s1922;
      acc1919.add(r1920);
    }
    s1914 = acc1919.done();
  }
  res1913 = s1914;
  rt.keep(k1912, res1913);
  return res1913;
}
static zf::S r113(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1923(-114);
  k1923.add(a0);
  k1923.add(a1);
  k1923.add(a2);
  k1923.add(b0);
  k1923.add(b1);
  zf::S res1924;
  if (rt.look(k1923, res1924)) return res1924;
  const zf::S s1926 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1932 = zf::Path::cat(a0, K[4]);
  zf::S s1925;
  {
    zf::Acc acc1930(st);
    for (zf::Arcs it1927(st, s1926); it1927.next();) {
      rt.tick();
      const zf::Label h1928 = it1927.label;
      const zf::S t1929 = it1927.target;
      const zf::S s1933 = r116(rt, p1932, a1, a2, t1929, b1);
      const zf::S r1931 = s1933;
      acc1930.add(r1931);
    }
    s1925 = acc1930.done();
  }
  res1924 = s1925;
  rt.keep(k1923, res1924);
  return res1924;
}
static zf::S r114(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1934(-115);
  k1934.add(a0);
  k1934.add(a1);
  k1934.add(a2);
  k1934.add(b0);
  k1934.add(b1);
  zf::S res1935;
  if (rt.look(k1934, res1935)) return res1935;
  const zf::S s1937 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1943 = zf::Path::cat(a0, K[4]);
  zf::S s1936;
  {
    zf::Acc acc1941(st);
    for (zf::Arcs it1938(st, s1937); it1938.next();) {
      rt.tick();
      const zf::Label h1939 = it1938.label;
      const zf::S t1940 = it1938.target;
      const zf::S s1944 = r105(rt, p1943, a1, a2, t1940, b1);
      const zf::S r1942 = s1944;
      acc1941.add(r1942);
    }
    s1936 = acc1941.done();
  }
  res1935 = s1936;
  rt.keep(k1934, res1935);
  return res1935;
}
static zf::S r115(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1945(-116);
  k1945.add(a0);
  k1945.add(a1);
  k1945.add(a2);
  k1945.add(a3);
  k1945.add(b0);
  k1945.add(b1);
  zf::S res1946;
  if (rt.look(k1945, res1946)) return res1946;
  const zf::S s1948 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1954 = zf::Path::cat(a0, K[4]);
  zf::S s1947;
  {
    zf::Acc acc1952(st);
    for (zf::Arcs it1949(st, s1948); it1949.next();) {
      rt.tick();
      const zf::Label h1950 = it1949.label;
      const zf::S t1951 = it1949.target;
      const zf::S s1955 = r99(rt, p1954, a1, a2, a3, t1951, b1);
      const zf::S r1953 = s1955;
      acc1952.add(r1953);
    }
    s1947 = acc1952.done();
  }
  res1946 = s1947;
  rt.keep(k1945, res1946);
  return res1946;
}
static zf::S r116(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1956(-117);
  k1956.add(a0);
  k1956.add(a1);
  k1956.add(a2);
  k1956.add(b0);
  k1956.add(b1);
  zf::S res1957;
  if (rt.look(k1956, res1957)) return res1957;
  const zf::S s1959 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[4])));
  const zf::Path p1965 = zf::Path::cat(a0, K[4]);
  zf::S s1958;
  {
    zf::Acc acc1963(st);
    for (zf::Arcs it1960(st, s1959); it1960.next();) {
      rt.tick();
      const zf::Label h1961 = it1960.label;
      const zf::S t1962 = it1960.target;
      const zf::S s1966 = r105(rt, p1965, a1, a2, t1962, b1);
      const zf::S r1964 = s1966;
      acc1963.add(r1964);
    }
    s1958 = acc1963.done();
  }
  res1957 = s1958;
  rt.keep(k1956, res1957);
  return res1957;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(L[0], K[1]);
  const zf::S s3 = st.unwrap(zf::kEmpty, K[2]);
  const zf::S s4 = r0(rt, K[0], zf::mat(st, zf::sub(zf::base(s2), zf::base(s3))));
  const zf::S s5 = r1(rt, K[0], s4);
  const zf::S s6 = r2(rt, K[0], s5);
  const zf::S s7 = zf::mat(st, zf::res(st, zf::base(s6), zf::single(st, K[3])));
  const zf::Path p13 = zf::Path::cat(K[0], K[3]);
  zf::S s1;
  {
    zf::Acc acc11(st);
    for (zf::Arcs it8(st, s7); it8.next();) {
      rt.tick();
      const zf::Label h9 = it8.label;
      const zf::S t10 = it8.target;
      const zf::S s14 = r3(rt, p13, t10);
      const zf::S r12 = s14;
      acc11.add(r12);
    }
    s1 = acc11.done();
  }
  const zf::S s16 = zf::mat(st, zf::res(st, zf::base(s6), zf::single(st, K[4])));
  const zf::Path p22 = zf::Path::cat(K[0], K[4]);
  zf::S s15;
  {
    zf::Acc acc20(st);
    for (zf::Arcs it17(st, s16); it17.next();) {
      rt.tick();
      const zf::Label h18 = it17.label;
      const zf::S t19 = it17.target;
      const zf::S s23 = r4(rt, p22, t19);
      const zf::S r21 = s23;
      acc20.add(r21);
    }
    s15 = acc20.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1), zf::base(s15)));
}
}

static const zf::Program programs[] = {
  {"b3d1e1c774e92bcd038c", &p0::run, 7, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
