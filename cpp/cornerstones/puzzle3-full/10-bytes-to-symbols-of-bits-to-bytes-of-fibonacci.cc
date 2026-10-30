// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 891cbd070b7f9614eaea
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.01.01.00.00.00.00.01.01.00.00.00.01.01.00.00.01.01"
//   K[1] = ""
//   K[2] = "00"
//   K[3] = "01"
//   K[4] = "00.01.01"
//   K[5] = "01.00.00.01.01"
//   K[6] = "01.00.01.01"
//   K[7] = "01.01"
//   K[8] = "00.01.01.01.00.01.01"
//   K[9] = "00.01.01.01.00.00.01.01"
//   K[10] = "01.00.00.01.01.01.01"
//   K[11] = "01.00.00.01.01.00.01.01"
//   K[12] = "01.00.01.01.00.01.01"
//   K[13] = "01.00.01.01.01.01"
//   K[14] = "01.01.01.00.00.01.01"
//   K[15] = "01.01.01.00.01.01"
//   K[16] = "00.01.01.00.01.00.01.01"
//   K[17] = "01.00.00.01.01.00.01.00.01.01"
//   K[18] = "01.00.01.01.00.01.00.01.01"
//   K[19] = "01.01.00.01.00.01.01"
//   L[0] = a literal, 2 paths
//   L[1] = a literal, 2 paths
//   L[2] = a literal, 2 paths
//   L[3] = a literal, 2 paths
//   L[4] = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r49(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r52(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r68(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r69(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r70(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k6(-1);
  k6.add(a0);
  k6.add(b0);
  zf::S res7;
  if (rt.look(k6, res7)) return res7;
  const zf::S s9 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p16 = zf::Path::cat(a0, K[2]);
  zf::S s8;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s9); it10.next();) {
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      zf::Key k15(-1891110797);
      k15.add(-234261365);
      k15.add(h11);
      k15.add(t12);
      k15.add(p16);
      zf::S r14;
      if (!rt.look(k15, r14)) {
        const zf::S s17 = r0(rt, p16, t12);
        r14 = s17;
        rt.keep(k15, r14);
      }
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s19 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p26 = zf::Path::cat(a0, K[3]);
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      zf::Key k25(732427260);
      k25.add(268159199);
      k25.add(h21);
      k25.add(t22);
      k25.add(p26);
      zf::S r24;
      if (!rt.look(k25, r24)) {
        const zf::S s27 = r1(rt, p26, t22);
        r24 = s27;
        rt.keep(k25, r24);
      }
      acc23.add(r24);
    }
    s18 = acc23.done();
  }
  res7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s18)));
  rt.keep(k6, res7);
  return res7;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k28(-2);
  k28.add(a0);
  k28.add(b0);
  zf::S res29;
  if (rt.look(k28, res29)) return res29;
  const zf::S s31 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p38 = zf::Path::cat(a0, K[2]);
  zf::S s30;
  {
    zf::Acc acc35(st);
    for (zf::Arcs it32(st, s31); it32.next();) {
      rt.tick();
      const zf::Label h33 = it32.label;
      const zf::S t34 = it32.target;
      zf::Key k37(-108934817);
      k37.add(158705599);
      k37.add(h33);
      k37.add(t34);
      k37.add(p38);
      zf::S r36;
      if (!rt.look(k37, r36)) {
        const zf::S s39 = r0(rt, p38, t34);
        r36 = s39;
        rt.keep(k37, r36);
      }
      acc35.add(r36);
    }
    s30 = acc35.done();
  }
  const zf::S s41 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p48 = zf::Path::cat(a0, K[3]);
  zf::S s40;
  {
    zf::Acc acc45(st);
    for (zf::Arcs it42(st, s41); it42.next();) {
      rt.tick();
      const zf::Label h43 = it42.label;
      const zf::S t44 = it42.target;
      zf::Key k47(721754975);
      k47.add(1070590215);
      k47.add(h43);
      k47.add(t44);
      k47.add(p48);
      zf::S r46;
      if (!rt.look(k47, r46)) {
        const zf::S s49 = r2(rt, p48, t44);
        r46 = s49;
        rt.keep(k47, r46);
      }
      acc45.add(r46);
    }
    s40 = acc45.done();
  }
  res29 = zf::mat(st, zf::uni(zf::base(s30), zf::base(s40)));
  rt.keep(k28, res29);
  return res29;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k50(-3);
  k50.add(a0);
  k50.add(b0);
  zf::S res51;
  if (rt.look(k50, res51)) return res51;
  const zf::S s52 = r3(rt, K[1], a0, b0);
  res51 = s52;
  rt.keep(k50, res51);
  return res51;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k53(-4);
  k53.add(a0);
  k53.add(a1);
  k53.add(b0);
  zf::S res54;
  if (rt.look(k53, res54)) return res54;
  const zf::S s56 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p63 = zf::Path::cat(a0, K[2]);
  zf::S s55;
  {
    zf::Acc acc60(st);
    for (zf::Arcs it57(st, s56); it57.next();) {
      rt.tick();
      const zf::Label h58 = it57.label;
      const zf::S t59 = it57.target;
      zf::Key k62(1024455822);
      k62.add(1316768004);
      k62.add(h58);
      k62.add(t59);
      k62.add(p63);
      k62.add(a1);
      zf::S r61;
      if (!rt.look(k62, r61)) {
        const zf::S s64 = r3(rt, p63, a1, t59);
        r61 = s64;
        rt.keep(k62, r61);
      }
      acc60.add(r61);
    }
    s55 = acc60.done();
  }
  const zf::S s66 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p73 = zf::Path::cat(a0, K[3]);
  zf::S s65;
  {
    zf::Acc acc70(st);
    for (zf::Arcs it67(st, s66); it67.next();) {
      rt.tick();
      const zf::Label h68 = it67.label;
      const zf::S t69 = it67.target;
      zf::Key k72(-1451704354);
      k72.add(1525652810);
      k72.add(h68);
      k72.add(t69);
      k72.add(p73);
      k72.add(a1);
      zf::S r71;
      if (!rt.look(k72, r71)) {
        const zf::S s74 = r4(rt, p73, a1, t69);
        r71 = s74;
        rt.keep(k72, r71);
      }
      acc70.add(r71);
    }
    s65 = acc70.done();
  }
  res54 = zf::mat(st, zf::uni(zf::base(s55), zf::base(s65)));
  rt.keep(k53, res54);
  return res54;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k75(-5);
  k75.add(a0);
  k75.add(a1);
  k75.add(b0);
  zf::S res76;
  if (rt.look(k75, res76)) return res76;
  const zf::S s78 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p85 = zf::Path::cat(a0, K[2]);
  zf::S s77;
  {
    zf::Acc acc82(st);
    for (zf::Arcs it79(st, s78); it79.next();) {
      rt.tick();
      const zf::Label h80 = it79.label;
      const zf::S t81 = it79.target;
      zf::Key k84(-621935035);
      k84.add(-86555862);
      k84.add(h80);
      k84.add(t81);
      k84.add(p85);
      k84.add(a1);
      zf::S r83;
      if (!rt.look(k84, r83)) {
        const zf::S s86 = r3(rt, p85, a1, t81);
        r83 = s86;
        rt.keep(k84, r83);
      }
      acc82.add(r83);
    }
    s77 = acc82.done();
  }
  const zf::S s88 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p95 = zf::Path::cat(a0, K[3]);
  zf::S s87;
  {
    zf::Acc acc92(st);
    for (zf::Arcs it89(st, s88); it89.next();) {
      rt.tick();
      const zf::Label h90 = it89.label;
      const zf::S t91 = it89.target;
      zf::Key k94(-1999842593);
      k94.add(-1296658830);
      k94.add(h90);
      k94.add(t91);
      k94.add(p95);
      k94.add(a1);
      zf::S r93;
      if (!rt.look(k94, r93)) {
        const zf::S s96 = r5(rt, p95, a1, t91);
        r93 = s96;
        rt.keep(k94, r93);
      }
      acc92.add(r93);
    }
    s87 = acc92.done();
  }
  res76 = zf::mat(st, zf::uni(zf::base(s77), zf::base(s87)));
  rt.keep(k75, res76);
  return res76;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k97(-6);
  k97.add(a0);
  k97.add(a1);
  k97.add(b0);
  zf::S res98;
  if (rt.look(k97, res98)) return res98;
  const zf::S s99 = r6(rt, K[1], a0, a1, b0);
  res98 = s99;
  rt.keep(k97, res98);
  return res98;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k100(-7);
  k100.add(a0);
  k100.add(a1);
  k100.add(a2);
  k100.add(b0);
  zf::S res101;
  if (rt.look(k100, res101)) return res101;
  const zf::S s103 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p110 = zf::Path::cat(a0, K[2]);
  zf::S s102;
  {
    zf::Acc acc107(st);
    for (zf::Arcs it104(st, s103); it104.next();) {
      rt.tick();
      const zf::Label h105 = it104.label;
      const zf::S t106 = it104.target;
      zf::Key k109(545745924);
      k109.add(-2134247922);
      k109.add(h105);
      k109.add(t106);
      k109.add(p110);
      k109.add(a1);
      k109.add(a2);
      zf::S r108;
      if (!rt.look(k109, r108)) {
        const zf::S s111 = r6(rt, p110, a1, a2, t106);
        r108 = s111;
        rt.keep(k109, r108);
      }
      acc107.add(r108);
    }
    s102 = acc107.done();
  }
  const zf::S s113 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p120 = zf::Path::cat(a0, K[3]);
  zf::S s112;
  {
    zf::Acc acc117(st);
    for (zf::Arcs it114(st, s113); it114.next();) {
      rt.tick();
      const zf::Label h115 = it114.label;
      const zf::S t116 = it114.target;
      zf::Key k119(1277994508);
      k119.add(590413188);
      k119.add(h115);
      k119.add(t116);
      k119.add(p120);
      k119.add(a1);
      k119.add(a2);
      zf::S r118;
      if (!rt.look(k119, r118)) {
        const zf::S s121 = r7(rt, p120, a1, a2, t116);
        r118 = s121;
        rt.keep(k119, r118);
      }
      acc117.add(r118);
    }
    s112 = acc117.done();
  }
  res101 = zf::mat(st, zf::uni(zf::base(s102), zf::base(s112)));
  rt.keep(k100, res101);
  return res101;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k122(-8);
  k122.add(a0);
  k122.add(a1);
  k122.add(a2);
  k122.add(b0);
  zf::S res123;
  if (rt.look(k122, res123)) return res123;
  const zf::S s125 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p132 = zf::Path::cat(a0, K[2]);
  zf::S s124;
  {
    zf::Acc acc129(st);
    for (zf::Arcs it126(st, s125); it126.next();) {
      rt.tick();
      const zf::Label h127 = it126.label;
      const zf::S t128 = it126.target;
      zf::Key k131(-770248555);
      k131.add(652419684);
      k131.add(h127);
      k131.add(t128);
      k131.add(p132);
      k131.add(a1);
      k131.add(a2);
      zf::S r130;
      if (!rt.look(k131, r130)) {
        const zf::S s133 = r6(rt, p132, a1, a2, t128);
        r130 = s133;
        rt.keep(k131, r130);
      }
      acc129.add(r130);
    }
    s124 = acc129.done();
  }
  const zf::S s135 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p142 = zf::Path::cat(a0, K[3]);
  zf::S s134;
  {
    zf::Acc acc139(st);
    for (zf::Arcs it136(st, s135); it136.next();) {
      rt.tick();
      const zf::Label h137 = it136.label;
      const zf::S t138 = it136.target;
      zf::Key k141(-512062050);
      k141.add(1807156652);
      k141.add(h137);
      k141.add(t138);
      k141.add(p142);
      k141.add(a1);
      k141.add(a2);
      zf::S r140;
      if (!rt.look(k141, r140)) {
        const zf::S s143 = r8(rt, p142, a1, a2, t138);
        r140 = s143;
        rt.keep(k141, r140);
      }
      acc139.add(r140);
    }
    s134 = acc139.done();
  }
  res123 = zf::mat(st, zf::uni(zf::base(s124), zf::base(s134)));
  rt.keep(k122, res123);
  return res123;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k144(-9);
  k144.add(a0);
  k144.add(a1);
  k144.add(a2);
  k144.add(b0);
  zf::S res145;
  if (rt.look(k144, res145)) return res145;
  const zf::S s146 = r9(rt, K[1], a1, a0, a2, b0);
  res145 = s146;
  rt.keep(k144, res145);
  return res145;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k147(-10);
  k147.add(a0);
  k147.add(a1);
  k147.add(a2);
  k147.add(a3);
  k147.add(b0);
  zf::S res148;
  if (rt.look(k147, res148)) return res148;
  const zf::S s150 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p157 = zf::Path::cat(a0, K[2]);
  zf::S s149;
  {
    zf::Acc acc154(st);
    for (zf::Arcs it151(st, s150); it151.next();) {
      rt.tick();
      const zf::Label h152 = it151.label;
      const zf::S t153 = it151.target;
      zf::Key k156(-31429245);
      k156.add(135102807);
      k156.add(h152);
      k156.add(t153);
      k156.add(p157);
      k156.add(a1);
      k156.add(a2);
      k156.add(a3);
      zf::S r155;
      if (!rt.look(k156, r155)) {
        const zf::S s158 = r9(rt, p157, a1, a2, a3, t153);
        r155 = s158;
        rt.keep(k156, r155);
      }
      acc154.add(r155);
    }
    s149 = acc154.done();
  }
  const zf::S s160 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p167 = zf::Path::cat(a0, K[3]);
  zf::S s159;
  {
    zf::Acc acc164(st);
    for (zf::Arcs it161(st, s160); it161.next();) {
      rt.tick();
      const zf::Label h162 = it161.label;
      const zf::S t163 = it161.target;
      zf::Key k166(899786327);
      k166.add(1321459069);
      k166.add(h162);
      k166.add(t163);
      k166.add(p167);
      k166.add(a1);
      k166.add(a2);
      k166.add(a3);
      zf::S r165;
      if (!rt.look(k166, r165)) {
        const zf::S s168 = r10(rt, p167, a1, a2, a3, t163);
        r165 = s168;
        rt.keep(k166, r165);
      }
      acc164.add(r165);
    }
    s159 = acc164.done();
  }
  res148 = zf::mat(st, zf::uni(zf::base(s149), zf::base(s159)));
  rt.keep(k147, res148);
  return res148;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k169(-11);
  k169.add(a0);
  k169.add(a1);
  k169.add(a2);
  k169.add(a3);
  k169.add(b0);
  zf::S res170;
  if (rt.look(k169, res170)) return res170;
  const zf::S s172 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p179 = zf::Path::cat(a0, K[2]);
  zf::S s171;
  {
    zf::Acc acc176(st);
    for (zf::Arcs it173(st, s172); it173.next();) {
      rt.tick();
      const zf::Label h174 = it173.label;
      const zf::S t175 = it173.target;
      zf::Key k178(-381799268);
      k178.add(-373884579);
      k178.add(h174);
      k178.add(t175);
      k178.add(p179);
      k178.add(a1);
      k178.add(a2);
      k178.add(a3);
      zf::S r177;
      if (!rt.look(k178, r177)) {
        const zf::S s180 = r9(rt, p179, a1, a2, a3, t175);
        r177 = s180;
        rt.keep(k178, r177);
      }
      acc176.add(r177);
    }
    s171 = acc176.done();
  }
  const zf::S s182 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p189 = zf::Path::cat(a0, K[3]);
  zf::S s181;
  {
    zf::Acc acc186(st);
    for (zf::Arcs it183(st, s182); it183.next();) {
      rt.tick();
      const zf::Label h184 = it183.label;
      const zf::S t185 = it183.target;
      zf::Key k188(-2073109833);
      k188.add(-845157980);
      k188.add(h184);
      k188.add(t185);
      k188.add(p189);
      k188.add(a1);
      k188.add(a2);
      k188.add(a3);
      zf::S r187;
      if (!rt.look(k188, r187)) {
        const zf::S s190 = r11(rt, p189, a1, a2, a3, t185);
        r187 = s190;
        rt.keep(k188, r187);
      }
      acc186.add(r187);
    }
    s181 = acc186.done();
  }
  res170 = zf::mat(st, zf::uni(zf::base(s171), zf::base(s181)));
  rt.keep(k169, res170);
  return res170;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k191(-12);
  k191.add(a0);
  k191.add(a1);
  k191.add(a2);
  k191.add(a3);
  k191.add(b0);
  zf::S res192;
  if (rt.look(k191, res192)) return res192;
  const zf::S s193 = zf::mat(st, zf::single(st, a3));
  const zf::S s194 = r12(rt, zf::mat(st, zf::inter(zf::base(s193), zf::single(st, K[4]))));
  const zf::Path p195 = zf::Path::cat(a1, a2);
  const zf::Path p196 = zf::Path::cat(p195, a0);
  const zf::S s197 = zf::mat(st, zf::single(st, p196));
  const zf::S s198 = r13(rt, K[1], s197);
  const zf::S s199 = r12(rt, zf::mat(st, zf::inter(zf::base(s193), zf::single(st, K[5]))));
  const zf::S s200 = r14(rt, K[1], s197);
  const zf::S s201 = r12(rt, zf::mat(st, zf::inter(zf::base(s193), zf::single(st, K[6]))));
  const zf::S s202 = r15(rt, K[1], s197);
  const zf::S s203 = r12(rt, zf::mat(st, zf::inter(zf::base(s193), zf::single(st, K[7]))));
  const zf::S s204 = r16(rt, K[1], s197);
  const zf::S s205 = r17(rt, K[1], a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s194), s198)), zf::mat(st, zf::cat(zf::base(s199), s200)), zf::mat(st, zf::cat(zf::base(s201), s202)), zf::mat(st, zf::cat(zf::base(s203), s204))})));
  const zf::S s206 = r18(rt, K[1], a3, s205);
  res192 = s206;
  rt.keep(k191, res192);
  return res192;
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k207(-13);
  k207.add(b0);
  zf::S res208;
  if (rt.look(k207, res208)) return res208;
  const zf::S s210 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s209;
  {
    zf::Acc acc214(st);
    for (zf::Arcs it211(st, s210); it211.next();) {
      rt.tick();
      const zf::Label h212 = it211.label;
      const zf::S t213 = it211.target;
      const zf::S s216 = r12(rt, t213);
      const zf::S r215 = s216;
      acc214.add(r215);
    }
    s209 = acc214.done();
  }
  const zf::S s218 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s217;
  {
    zf::Acc acc222(st);
    for (zf::Arcs it219(st, s218); it219.next();) {
      rt.tick();
      const zf::Label h220 = it219.label;
      const zf::S t221 = it219.target;
      const zf::S s224 = r19(rt, t221);
      const zf::S r223 = s224;
      acc222.add(r223);
    }
    s217 = acc222.done();
  }
  res208 = zf::mat(st, zf::uni(zf::base(s209), zf::base(s217)));
  rt.keep(k207, res208);
  return res208;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k225(-14);
  k225.add(a0);
  k225.add(b0);
  zf::S res226;
  if (rt.look(k225, res226)) return res226;
  const zf::S s228 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p234 = zf::Path::cat(a0, K[2]);
  zf::S s227;
  {
    zf::Acc acc232(st);
    for (zf::Arcs it229(st, s228); it229.next();) {
      rt.tick();
      const zf::Label h230 = it229.label;
      const zf::S t231 = it229.target;
      const zf::S s235 = r13(rt, p234, t231);
      const zf::S r233 = s235;
      acc232.add(r233);
    }
    s227 = acc232.done();
  }
  const zf::S s237 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p243 = zf::Path::cat(a0, K[3]);
  zf::S s236;
  {
    zf::Acc acc241(st);
    for (zf::Arcs it238(st, s237); it238.next();) {
      rt.tick();
      const zf::Label h239 = it238.label;
      const zf::S t240 = it238.target;
      const zf::S s244 = r20(rt, p243, t240);
      const zf::S r242 = s244;
      acc241.add(r242);
    }
    s236 = acc241.done();
  }
  res226 = zf::mat(st, zf::uni(zf::base(s227), zf::base(s236)));
  rt.keep(k225, res226);
  return res226;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k245(-15);
  k245.add(a0);
  k245.add(b0);
  zf::S res246;
  if (rt.look(k245, res246)) return res246;
  const zf::S s248 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p254 = zf::Path::cat(a0, K[2]);
  zf::S s247;
  {
    zf::Acc acc252(st);
    for (zf::Arcs it249(st, s248); it249.next();) {
      rt.tick();
      const zf::Label h250 = it249.label;
      const zf::S t251 = it249.target;
      const zf::S s255 = r14(rt, p254, t251);
      const zf::S r253 = s255;
      acc252.add(r253);
    }
    s247 = acc252.done();
  }
  const zf::S s257 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p263 = zf::Path::cat(a0, K[3]);
  zf::S s256;
  {
    zf::Acc acc261(st);
    for (zf::Arcs it258(st, s257); it258.next();) {
      rt.tick();
      const zf::Label h259 = it258.label;
      const zf::S t260 = it258.target;
      const zf::S s264 = r21(rt, p263, t260);
      const zf::S r262 = s264;
      acc261.add(r262);
    }
    s256 = acc261.done();
  }
  res246 = zf::mat(st, zf::uni(zf::base(s247), zf::base(s256)));
  rt.keep(k245, res246);
  return res246;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k265(-16);
  k265.add(a0);
  k265.add(b0);
  zf::S res266;
  if (rt.look(k265, res266)) return res266;
  const zf::S s268 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p274 = zf::Path::cat(a0, K[2]);
  zf::S s267;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, s268); it269.next();) {
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::S s275 = r15(rt, p274, t271);
      const zf::S r273 = s275;
      acc272.add(r273);
    }
    s267 = acc272.done();
  }
  const zf::S s277 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p283 = zf::Path::cat(a0, K[3]);
  zf::S s276;
  {
    zf::Acc acc281(st);
    for (zf::Arcs it278(st, s277); it278.next();) {
      rt.tick();
      const zf::Label h279 = it278.label;
      const zf::S t280 = it278.target;
      const zf::S s284 = r22(rt, p283, t280);
      const zf::S r282 = s284;
      acc281.add(r282);
    }
    s276 = acc281.done();
  }
  res266 = zf::mat(st, zf::uni(zf::base(s267), zf::base(s276)));
  rt.keep(k265, res266);
  return res266;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k285(-17);
  k285.add(a0);
  k285.add(b0);
  zf::S res286;
  if (rt.look(k285, res286)) return res286;
  const zf::S s288 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p294 = zf::Path::cat(a0, K[2]);
  zf::S s287;
  {
    zf::Acc acc292(st);
    for (zf::Arcs it289(st, s288); it289.next();) {
      rt.tick();
      const zf::Label h290 = it289.label;
      const zf::S t291 = it289.target;
      const zf::S s295 = r16(rt, p294, t291);
      const zf::S r293 = s295;
      acc292.add(r293);
    }
    s287 = acc292.done();
  }
  const zf::S s297 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p303 = zf::Path::cat(a0, K[3]);
  zf::S s296;
  {
    zf::Acc acc301(st);
    for (zf::Arcs it298(st, s297); it298.next();) {
      rt.tick();
      const zf::Label h299 = it298.label;
      const zf::S t300 = it298.target;
      const zf::S s304 = r23(rt, p303, t300);
      const zf::S r302 = s304;
      acc301.add(r302);
    }
    s296 = acc301.done();
  }
  res286 = zf::mat(st, zf::uni(zf::base(s287), zf::base(s296)));
  rt.keep(k285, res286);
  return res286;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k305(-18);
  k305.add(a0);
  k305.add(a1);
  k305.add(b0);
  zf::S res306;
  if (rt.look(k305, res306)) return res306;
  const zf::S s308 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p314 = zf::Path::cat(a0, K[2]);
  zf::S s307;
  {
    zf::Acc acc312(st);
    for (zf::Arcs it309(st, s308); it309.next();) {
      rt.tick();
      const zf::Label h310 = it309.label;
      const zf::S t311 = it309.target;
      const zf::S s315 = r17(rt, p314, a1, t311);
      const zf::S r313 = s315;
      acc312.add(r313);
    }
    s307 = acc312.done();
  }
  const zf::S s317 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p323 = zf::Path::cat(a0, K[3]);
  zf::S s316;
  {
    zf::Acc acc321(st);
    for (zf::Arcs it318(st, s317); it318.next();) {
      rt.tick();
      const zf::Label h319 = it318.label;
      const zf::S t320 = it318.target;
      const zf::S s324 = r24(rt, p323, a1, t320);
      const zf::S r322 = s324;
      acc321.add(r322);
    }
    s316 = acc321.done();
  }
  res306 = zf::mat(st, zf::uni(zf::base(s307), zf::base(s316)));
  rt.keep(k305, res306);
  return res306;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k325(-19);
  k325.add(a0);
  k325.add(a1);
  k325.add(b0);
  zf::S res326;
  if (rt.look(k325, res326)) return res326;
  const zf::S s328 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p335 = zf::Path::cat(a0, K[2]);
  zf::S s327;
  {
    zf::Acc acc332(st);
    for (zf::Arcs it329(st, s328); it329.next();) {
      rt.tick();
      const zf::Label h330 = it329.label;
      const zf::S t331 = it329.target;
      zf::Key k334(1389277116);
      k334.add(427770366);
      k334.add(h330);
      k334.add(t331);
      k334.add(p335);
      k334.add(a1);
      zf::S r333;
      if (!rt.look(k334, r333)) {
        const zf::S s336 = r18(rt, p335, a1, t331);
        r333 = s336;
        rt.keep(k334, r333);
      }
      acc332.add(r333);
    }
    s327 = acc332.done();
  }
  const zf::S s338 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p345 = zf::Path::cat(a0, K[3]);
  zf::S s337;
  {
    zf::Acc acc342(st);
    for (zf::Arcs it339(st, s338); it339.next();) {
      rt.tick();
      const zf::Label h340 = it339.label;
      const zf::S t341 = it339.target;
      zf::Key k344(-1086883060);
      k344.add(636655172);
      k344.add(h340);
      k344.add(t341);
      k344.add(p345);
      k344.add(a1);
      zf::S r343;
      if (!rt.look(k344, r343)) {
        const zf::S s346 = r25(rt, p345, a1, t341);
        r343 = s346;
        rt.keep(k344, r343);
      }
      acc342.add(r343);
    }
    s337 = acc342.done();
  }
  res326 = zf::mat(st, zf::uni(zf::base(s327), zf::base(s337)));
  rt.keep(k325, res326);
  return res326;
}
static zf::S r19(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k347(-20);
  k347.add(b0);
  zf::S res348;
  if (rt.look(k347, res348)) return res348;
  const zf::S s350 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s349;
  {
    zf::Acc acc354(st);
    for (zf::Arcs it351(st, s350); it351.next();) {
      rt.tick();
      const zf::Label h352 = it351.label;
      const zf::S t353 = it351.target;
      const zf::S s356 = r12(rt, t353);
      const zf::S r355 = s356;
      acc354.add(r355);
    }
    s349 = acc354.done();
  }
  const zf::S s358 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s357;
  {
    zf::Acc acc362(st);
    for (zf::Arcs it359(st, s358); it359.next();) {
      rt.tick();
      const zf::Label h360 = it359.label;
      const zf::S t361 = it359.target;
      const zf::S r363 = t361;
      acc362.add(r363);
    }
    s357 = acc362.done();
  }
  res348 = zf::mat(st, zf::uni(zf::base(s349), zf::base(s357)));
  rt.keep(k347, res348);
  return res348;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k364(-21);
  k364.add(a0);
  k364.add(b0);
  zf::S res365;
  if (rt.look(k364, res365)) return res365;
  const zf::S s367 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p373 = zf::Path::cat(a0, K[2]);
  zf::S s366;
  {
    zf::Acc acc371(st);
    for (zf::Arcs it368(st, s367); it368.next();) {
      rt.tick();
      const zf::Label h369 = it368.label;
      const zf::S t370 = it368.target;
      const zf::S s374 = r13(rt, p373, t370);
      const zf::S r372 = s374;
      acc371.add(r372);
    }
    s366 = acc371.done();
  }
  const zf::S s376 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p382 = zf::Path::cat(a0, K[3]);
  zf::S s375;
  {
    zf::Acc acc380(st);
    for (zf::Arcs it377(st, s376); it377.next();) {
      rt.tick();
      const zf::Label h378 = it377.label;
      const zf::S t379 = it377.target;
      const zf::S s383 = r26(rt, p382, t379);
      const zf::S r381 = s383;
      acc380.add(r381);
    }
    s375 = acc380.done();
  }
  res365 = zf::mat(st, zf::uni(zf::base(s366), zf::base(s375)));
  rt.keep(k364, res365);
  return res365;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k384(-22);
  k384.add(a0);
  k384.add(b0);
  zf::S res385;
  if (rt.look(k384, res385)) return res385;
  const zf::S s387 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p393 = zf::Path::cat(a0, K[2]);
  zf::S s386;
  {
    zf::Acc acc391(st);
    for (zf::Arcs it388(st, s387); it388.next();) {
      rt.tick();
      const zf::Label h389 = it388.label;
      const zf::S t390 = it388.target;
      const zf::S s394 = r14(rt, p393, t390);
      const zf::S r392 = s394;
      acc391.add(r392);
    }
    s386 = acc391.done();
  }
  const zf::S s396 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p402 = zf::Path::cat(a0, K[3]);
  zf::S s395;
  {
    zf::Acc acc400(st);
    for (zf::Arcs it397(st, s396); it397.next();) {
      rt.tick();
      const zf::Label h398 = it397.label;
      const zf::S t399 = it397.target;
      const zf::S s403 = r27(rt, p402, t399);
      const zf::S r401 = s403;
      acc400.add(r401);
    }
    s395 = acc400.done();
  }
  res385 = zf::mat(st, zf::uni(zf::base(s386), zf::base(s395)));
  rt.keep(k384, res385);
  return res385;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k404(-23);
  k404.add(a0);
  k404.add(b0);
  zf::S res405;
  if (rt.look(k404, res405)) return res405;
  const zf::S s407 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p413 = zf::Path::cat(a0, K[2]);
  zf::S s406;
  {
    zf::Acc acc411(st);
    for (zf::Arcs it408(st, s407); it408.next();) {
      rt.tick();
      const zf::Label h409 = it408.label;
      const zf::S t410 = it408.target;
      const zf::S s414 = r15(rt, p413, t410);
      const zf::S r412 = s414;
      acc411.add(r412);
    }
    s406 = acc411.done();
  }
  const zf::S s416 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p422 = zf::Path::cat(a0, K[3]);
  zf::S s415;
  {
    zf::Acc acc420(st);
    for (zf::Arcs it417(st, s416); it417.next();) {
      rt.tick();
      const zf::Label h418 = it417.label;
      const zf::S t419 = it417.target;
      const zf::S s423 = r28(rt, p422, t419);
      const zf::S r421 = s423;
      acc420.add(r421);
    }
    s415 = acc420.done();
  }
  res405 = zf::mat(st, zf::uni(zf::base(s406), zf::base(s415)));
  rt.keep(k404, res405);
  return res405;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k424(-24);
  k424.add(a0);
  k424.add(b0);
  zf::S res425;
  if (rt.look(k424, res425)) return res425;
  const zf::S s427 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p433 = zf::Path::cat(a0, K[2]);
  zf::S s426;
  {
    zf::Acc acc431(st);
    for (zf::Arcs it428(st, s427); it428.next();) {
      rt.tick();
      const zf::Label h429 = it428.label;
      const zf::S t430 = it428.target;
      const zf::S s434 = r16(rt, p433, t430);
      const zf::S r432 = s434;
      acc431.add(r432);
    }
    s426 = acc431.done();
  }
  const zf::S s436 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p442 = zf::Path::cat(a0, K[3]);
  zf::S s435;
  {
    zf::Acc acc440(st);
    for (zf::Arcs it437(st, s436); it437.next();) {
      rt.tick();
      const zf::Label h438 = it437.label;
      const zf::S t439 = it437.target;
      const zf::S s443 = r29(rt, p442, t439);
      const zf::S r441 = s443;
      acc440.add(r441);
    }
    s435 = acc440.done();
  }
  res425 = zf::mat(st, zf::uni(zf::base(s426), zf::base(s435)));
  rt.keep(k424, res425);
  return res425;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k444(-25);
  k444.add(a0);
  k444.add(a1);
  k444.add(b0);
  zf::S res445;
  if (rt.look(k444, res445)) return res445;
  const zf::S s447 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p453 = zf::Path::cat(a0, K[2]);
  zf::S s446;
  {
    zf::Acc acc451(st);
    for (zf::Arcs it448(st, s447); it448.next();) {
      rt.tick();
      const zf::Label h449 = it448.label;
      const zf::S t450 = it448.target;
      const zf::S s454 = r17(rt, p453, a1, t450);
      const zf::S r452 = s454;
      acc451.add(r452);
    }
    s446 = acc451.done();
  }
  const zf::S s456 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p462 = zf::Path::cat(a0, K[3]);
  zf::S s455;
  {
    zf::Acc acc460(st);
    for (zf::Arcs it457(st, s456); it457.next();) {
      rt.tick();
      const zf::Label h458 = it457.label;
      const zf::S t459 = it457.target;
      const zf::S s463 = r30(rt, p462, a1, t459);
      const zf::S r461 = s463;
      acc460.add(r461);
    }
    s455 = acc460.done();
  }
  res445 = zf::mat(st, zf::uni(zf::base(s446), zf::base(s455)));
  rt.keep(k444, res445);
  return res445;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k464(-26);
  k464.add(a0);
  k464.add(a1);
  k464.add(b0);
  zf::S res465;
  if (rt.look(k464, res465)) return res465;
  const zf::S s467 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p474 = zf::Path::cat(a0, K[2]);
  zf::S s466;
  {
    zf::Acc acc471(st);
    for (zf::Arcs it468(st, s467); it468.next();) {
      rt.tick();
      const zf::Label h469 = it468.label;
      const zf::S t470 = it468.target;
      zf::Key k473(-364348548);
      k473.add(1469415091);
      k473.add(h469);
      k473.add(t470);
      k473.add(p474);
      k473.add(a1);
      zf::S r472;
      if (!rt.look(k473, r472)) {
        const zf::S s475 = r18(rt, p474, a1, t470);
        r472 = s475;
        rt.keep(k473, r472);
      }
      acc471.add(r472);
    }
    s466 = acc471.done();
  }
  const zf::S s477 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p484 = zf::Path::cat(a0, K[3]);
  zf::S s476;
  {
    zf::Acc acc481(st);
    for (zf::Arcs it478(st, s477); it478.next();) {
      rt.tick();
      const zf::Label h479 = it478.label;
      const zf::S t480 = it478.target;
      zf::Key k483(1092145867);
      k483.add(456811451);
      k483.add(h479);
      k483.add(t480);
      k483.add(p484);
      k483.add(a1);
      zf::S r482;
      if (!rt.look(k483, r482)) {
        const zf::S s485 = r31(rt, p484, a1, t480);
        r482 = s485;
        rt.keep(k483, r482);
      }
      acc481.add(r482);
    }
    s476 = acc481.done();
  }
  res465 = zf::mat(st, zf::uni(zf::base(s466), zf::base(s476)));
  rt.keep(k464, res465);
  return res465;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k486(-27);
  k486.add(a0);
  k486.add(b0);
  zf::S res487;
  if (rt.look(k486, res487)) return res487;
  const zf::S s488 = r32(rt, K[1], a0, b0);
  res487 = s488;
  rt.keep(k486, res487);
  return res487;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k489(-28);
  k489.add(a0);
  k489.add(b0);
  zf::S res490;
  if (rt.look(k489, res490)) return res490;
  const zf::S s491 = r33(rt, K[1], a0, b0);
  res490 = s491;
  rt.keep(k489, res490);
  return res490;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k492(-29);
  k492.add(a0);
  k492.add(b0);
  zf::S res493;
  if (rt.look(k492, res493)) return res493;
  const zf::S s494 = r34(rt, K[1], a0, b0);
  res493 = s494;
  rt.keep(k492, res493);
  return res493;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k495(-30);
  k495.add(a0);
  k495.add(b0);
  zf::S res496;
  if (rt.look(k495, res496)) return res496;
  const zf::S s497 = r35(rt, K[1], a0, b0);
  res496 = s497;
  rt.keep(k495, res496);
  return res496;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k498(-31);
  k498.add(a0);
  k498.add(a1);
  k498.add(b0);
  zf::S res499;
  if (rt.look(k498, res499)) return res499;
  const zf::S s500 = r36(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[0]), K[8])), zf::mat(st, zf::wrap(zf::base(L[1]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[0]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[2]), K[14])), zf::mat(st, zf::wrap(zf::base(L[3]), K[15]))})));
  const zf::S s501 = st.unwrap(s500, a1);
  const zf::S s502 = r37(rt, K[1], a0, s501, b0);
  res499 = s502;
  rt.keep(k498, res499);
  return res499;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k503(-32);
  k503.add(a0);
  k503.add(a1);
  k503.add(b0);
  zf::S res504;
  if (rt.look(k503, res504)) return res504;
  const zf::S s505 = r36(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[0]), K[8])), zf::mat(st, zf::wrap(zf::base(L[1]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[0]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[2]), K[14])), zf::mat(st, zf::wrap(zf::base(L[3]), K[15]))})));
  const zf::Path p506 = zf::Path::cat(a1, a0);
  const zf::Path p507 = zf::Path::cat(p506, a1);
  const zf::S s508 = st.unwrap(s505, p507);
  const zf::S s509 = r38(rt, K[1], s508, b0);
  res504 = s509;
  rt.keep(k503, res504);
  return res504;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k510(-33);
  k510.add(a0);
  k510.add(a1);
  k510.add(b0);
  zf::S res511;
  if (rt.look(k510, res511)) return res511;
  const zf::S s513 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p519 = zf::Path::cat(a0, K[2]);
  zf::S s512;
  {
    zf::Acc acc517(st);
    for (zf::Arcs it514(st, s513); it514.next();) {
      rt.tick();
      const zf::Label h515 = it514.label;
      const zf::S t516 = it514.target;
      const zf::S s520 = r32(rt, p519, a1, t516);
      const zf::S r518 = s520;
      acc517.add(r518);
    }
    s512 = acc517.done();
  }
  const zf::S s522 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p528 = zf::Path::cat(a0, K[3]);
  zf::S s521;
  {
    zf::Acc acc526(st);
    for (zf::Arcs it523(st, s522); it523.next();) {
      rt.tick();
      const zf::Label h524 = it523.label;
      const zf::S t525 = it523.target;
      const zf::S s529 = r39(rt, p528, a1, t525);
      const zf::S r527 = s529;
      acc526.add(r527);
    }
    s521 = acc526.done();
  }
  res511 = zf::mat(st, zf::uni(zf::base(s512), zf::base(s521)));
  rt.keep(k510, res511);
  return res511;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k530(-34);
  k530.add(a0);
  k530.add(a1);
  k530.add(b0);
  zf::S res531;
  if (rt.look(k530, res531)) return res531;
  const zf::S s533 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p539 = zf::Path::cat(a0, K[2]);
  zf::S s532;
  {
    zf::Acc acc537(st);
    for (zf::Arcs it534(st, s533); it534.next();) {
      rt.tick();
      const zf::Label h535 = it534.label;
      const zf::S t536 = it534.target;
      const zf::S s540 = r33(rt, p539, a1, t536);
      const zf::S r538 = s540;
      acc537.add(r538);
    }
    s532 = acc537.done();
  }
  const zf::S s542 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p548 = zf::Path::cat(a0, K[3]);
  zf::S s541;
  {
    zf::Acc acc546(st);
    for (zf::Arcs it543(st, s542); it543.next();) {
      rt.tick();
      const zf::Label h544 = it543.label;
      const zf::S t545 = it543.target;
      const zf::S s549 = r40(rt, p548, a1, t545);
      const zf::S r547 = s549;
      acc546.add(r547);
    }
    s541 = acc546.done();
  }
  res531 = zf::mat(st, zf::uni(zf::base(s532), zf::base(s541)));
  rt.keep(k530, res531);
  return res531;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k550(-35);
  k550.add(a0);
  k550.add(a1);
  k550.add(b0);
  zf::S res551;
  if (rt.look(k550, res551)) return res551;
  const zf::S s553 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p559 = zf::Path::cat(a0, K[2]);
  zf::S s552;
  {
    zf::Acc acc557(st);
    for (zf::Arcs it554(st, s553); it554.next();) {
      rt.tick();
      const zf::Label h555 = it554.label;
      const zf::S t556 = it554.target;
      const zf::S s560 = r34(rt, p559, a1, t556);
      const zf::S r558 = s560;
      acc557.add(r558);
    }
    s552 = acc557.done();
  }
  const zf::S s562 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p568 = zf::Path::cat(a0, K[3]);
  zf::S s561;
  {
    zf::Acc acc566(st);
    for (zf::Arcs it563(st, s562); it563.next();) {
      rt.tick();
      const zf::Label h564 = it563.label;
      const zf::S t565 = it563.target;
      const zf::S s569 = r41(rt, p568, a1, t565);
      const zf::S r567 = s569;
      acc566.add(r567);
    }
    s561 = acc566.done();
  }
  res551 = zf::mat(st, zf::uni(zf::base(s552), zf::base(s561)));
  rt.keep(k550, res551);
  return res551;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k570(-36);
  k570.add(a0);
  k570.add(a1);
  k570.add(b0);
  zf::S res571;
  if (rt.look(k570, res571)) return res571;
  const zf::S s573 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p579 = zf::Path::cat(a0, K[2]);
  zf::S s572;
  {
    zf::Acc acc577(st);
    for (zf::Arcs it574(st, s573); it574.next();) {
      rt.tick();
      const zf::Label h575 = it574.label;
      const zf::S t576 = it574.target;
      const zf::S s580 = r35(rt, p579, a1, t576);
      const zf::S r578 = s580;
      acc577.add(r578);
    }
    s572 = acc577.done();
  }
  const zf::S s582 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p588 = zf::Path::cat(a0, K[3]);
  zf::S s581;
  {
    zf::Acc acc586(st);
    for (zf::Arcs it583(st, s582); it583.next();) {
      rt.tick();
      const zf::Label h584 = it583.label;
      const zf::S t585 = it583.target;
      const zf::S s589 = r42(rt, p588, a1, t585);
      const zf::S r587 = s589;
      acc586.add(r587);
    }
    s581 = acc586.done();
  }
  res571 = zf::mat(st, zf::uni(zf::base(s572), zf::base(s581)));
  rt.keep(k570, res571);
  return res571;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k590(-37);
  k590.add(a0);
  k590.add(b0);
  zf::S res591;
  if (rt.look(k590, res591)) return res591;
  const zf::S s593 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p599 = zf::Path::cat(a0, K[2]);
  zf::S s592;
  {
    zf::Acc acc597(st);
    for (zf::Arcs it594(st, s593); it594.next();) {
      rt.tick();
      const zf::Label h595 = it594.label;
      const zf::S t596 = it594.target;
      const zf::S s600 = r36(rt, p599, t596);
      const zf::S r598 = s600;
      acc597.add(r598);
    }
    s592 = acc597.done();
  }
  const zf::S s602 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p608 = zf::Path::cat(a0, K[3]);
  zf::S s601;
  {
    zf::Acc acc606(st);
    for (zf::Arcs it603(st, s602); it603.next();) {
      rt.tick();
      const zf::Label h604 = it603.label;
      const zf::S t605 = it603.target;
      const zf::S s609 = r43(rt, p608, t605);
      const zf::S r607 = s609;
      acc606.add(r607);
    }
    s601 = acc606.done();
  }
  res591 = zf::mat(st, zf::uni(zf::base(s592), zf::base(s601)));
  rt.keep(k590, res591);
  return res591;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k610(-38);
  k610.add(a0);
  k610.add(a1);
  k610.add(b0);
  k610.add(b1);
  zf::S res611;
  if (rt.look(k610, res611)) return res611;
  const zf::S s613 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p619 = zf::Path::cat(a0, K[2]);
  zf::S s612;
  {
    zf::Acc acc617(st);
    for (zf::Arcs it614(st, s613); it614.next();) {
      rt.tick();
      const zf::Label h615 = it614.label;
      const zf::S t616 = it614.target;
      const zf::S s620 = r37(rt, p619, a1, t616, b1);
      const zf::S r618 = s620;
      acc617.add(r618);
    }
    s612 = acc617.done();
  }
  const zf::S s622 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p628 = zf::Path::cat(a0, K[3]);
  zf::S s621;
  {
    zf::Acc acc626(st);
    for (zf::Arcs it623(st, s622); it623.next();) {
      rt.tick();
      const zf::Label h624 = it623.label;
      const zf::S t625 = it623.target;
      const zf::S s629 = r44(rt, p628, a1, t625, b1);
      const zf::S r627 = s629;
      acc626.add(r627);
    }
    s621 = acc626.done();
  }
  res611 = zf::mat(st, zf::uni(zf::base(s612), zf::base(s621)));
  rt.keep(k610, res611);
  return res611;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k630(-39);
  k630.add(a0);
  k630.add(b0);
  k630.add(b1);
  zf::S res631;
  if (rt.look(k630, res631)) return res631;
  const zf::S s633 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p640 = zf::Path::cat(a0, K[2]);
  zf::S s632;
  {
    zf::Acc acc637(st);
    for (zf::Arcs it634(st, s633); it634.next();) {
      rt.tick();
      const zf::Label h635 = it634.label;
      const zf::S t636 = it634.target;
      zf::Key k639(257605585);
      k639.add(-245020329);
      k639.add(h635);
      k639.add(t636);
      k639.add(p640);
      k639.add(b1);
      zf::S r638;
      if (!rt.look(k639, r638)) {
        const zf::S s641 = r38(rt, p640, t636, b1);
        r638 = s641;
        rt.keep(k639, r638);
      }
      acc637.add(r638);
    }
    s632 = acc637.done();
  }
  const zf::S s643 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p650 = zf::Path::cat(a0, K[3]);
  zf::S s642;
  {
    zf::Acc acc647(st);
    for (zf::Arcs it644(st, s643); it644.next();) {
      rt.tick();
      const zf::Label h645 = it644.label;
      const zf::S t646 = it644.target;
      zf::Key k649(2076412705);
      k649.add(-36135523);
      k649.add(h645);
      k649.add(t646);
      k649.add(p650);
      k649.add(b1);
      zf::S r648;
      if (!rt.look(k649, r648)) {
        const zf::S s651 = r45(rt, p650, t646, b1);
        r648 = s651;
        rt.keep(k649, r648);
      }
      acc647.add(r648);
    }
    s642 = acc647.done();
  }
  res631 = zf::mat(st, zf::uni(zf::base(s632), zf::base(s642)));
  rt.keep(k630, res631);
  return res631;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k652(-40);
  k652.add(a0);
  k652.add(a1);
  k652.add(b0);
  zf::S res653;
  if (rt.look(k652, res653)) return res653;
  const zf::S s655 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p661 = zf::Path::cat(a0, K[2]);
  zf::S s654;
  {
    zf::Acc acc659(st);
    for (zf::Arcs it656(st, s655); it656.next();) {
      rt.tick();
      const zf::Label h657 = it656.label;
      const zf::S t658 = it656.target;
      const zf::S s662 = r32(rt, p661, a1, t658);
      const zf::S r660 = s662;
      acc659.add(r660);
    }
    s654 = acc659.done();
  }
  const zf::S s664 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p670 = zf::Path::cat(a0, K[3]);
  zf::S s663;
  {
    zf::Acc acc668(st);
    for (zf::Arcs it665(st, s664); it665.next();) {
      rt.tick();
      const zf::Label h666 = it665.label;
      const zf::S t667 = it665.target;
      const zf::S s671 = r46(rt, p670, a1, t667);
      const zf::S r669 = s671;
      acc668.add(r669);
    }
    s663 = acc668.done();
  }
  res653 = zf::mat(st, zf::uni(zf::base(s654), zf::base(s663)));
  rt.keep(k652, res653);
  return res653;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k672(-41);
  k672.add(a0);
  k672.add(a1);
  k672.add(b0);
  zf::S res673;
  if (rt.look(k672, res673)) return res673;
  const zf::S s675 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p681 = zf::Path::cat(a0, K[2]);
  zf::S s674;
  {
    zf::Acc acc679(st);
    for (zf::Arcs it676(st, s675); it676.next();) {
      rt.tick();
      const zf::Label h677 = it676.label;
      const zf::S t678 = it676.target;
      const zf::S s682 = r33(rt, p681, a1, t678);
      const zf::S r680 = s682;
      acc679.add(r680);
    }
    s674 = acc679.done();
  }
  const zf::S s684 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p690 = zf::Path::cat(a0, K[3]);
  zf::S s683;
  {
    zf::Acc acc688(st);
    for (zf::Arcs it685(st, s684); it685.next();) {
      rt.tick();
      const zf::Label h686 = it685.label;
      const zf::S t687 = it685.target;
      const zf::S s691 = r47(rt, p690, a1, t687);
      const zf::S r689 = s691;
      acc688.add(r689);
    }
    s683 = acc688.done();
  }
  res673 = zf::mat(st, zf::uni(zf::base(s674), zf::base(s683)));
  rt.keep(k672, res673);
  return res673;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k692(-42);
  k692.add(a0);
  k692.add(a1);
  k692.add(b0);
  zf::S res693;
  if (rt.look(k692, res693)) return res693;
  const zf::S s695 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p701 = zf::Path::cat(a0, K[2]);
  zf::S s694;
  {
    zf::Acc acc699(st);
    for (zf::Arcs it696(st, s695); it696.next();) {
      rt.tick();
      const zf::Label h697 = it696.label;
      const zf::S t698 = it696.target;
      const zf::S s702 = r34(rt, p701, a1, t698);
      const zf::S r700 = s702;
      acc699.add(r700);
    }
    s694 = acc699.done();
  }
  const zf::S s704 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p710 = zf::Path::cat(a0, K[3]);
  zf::S s703;
  {
    zf::Acc acc708(st);
    for (zf::Arcs it705(st, s704); it705.next();) {
      rt.tick();
      const zf::Label h706 = it705.label;
      const zf::S t707 = it705.target;
      const zf::S s711 = r48(rt, p710, a1, t707);
      const zf::S r709 = s711;
      acc708.add(r709);
    }
    s703 = acc708.done();
  }
  res693 = zf::mat(st, zf::uni(zf::base(s694), zf::base(s703)));
  rt.keep(k692, res693);
  return res693;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k712(-43);
  k712.add(a0);
  k712.add(a1);
  k712.add(b0);
  zf::S res713;
  if (rt.look(k712, res713)) return res713;
  const zf::S s715 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p721 = zf::Path::cat(a0, K[2]);
  zf::S s714;
  {
    zf::Acc acc719(st);
    for (zf::Arcs it716(st, s715); it716.next();) {
      rt.tick();
      const zf::Label h717 = it716.label;
      const zf::S t718 = it716.target;
      const zf::S s722 = r35(rt, p721, a1, t718);
      const zf::S r720 = s722;
      acc719.add(r720);
    }
    s714 = acc719.done();
  }
  const zf::S s724 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p730 = zf::Path::cat(a0, K[3]);
  zf::S s723;
  {
    zf::Acc acc728(st);
    for (zf::Arcs it725(st, s724); it725.next();) {
      rt.tick();
      const zf::Label h726 = it725.label;
      const zf::S t727 = it725.target;
      const zf::S s731 = r49(rt, p730, a1, t727);
      const zf::S r729 = s731;
      acc728.add(r729);
    }
    s723 = acc728.done();
  }
  res713 = zf::mat(st, zf::uni(zf::base(s714), zf::base(s723)));
  rt.keep(k712, res713);
  return res713;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k732(-44);
  k732.add(a0);
  k732.add(b0);
  zf::S res733;
  if (rt.look(k732, res733)) return res733;
  const zf::S s735 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p741 = zf::Path::cat(a0, K[2]);
  zf::S s734;
  {
    zf::Acc acc739(st);
    for (zf::Arcs it736(st, s735); it736.next();) {
      rt.tick();
      const zf::Label h737 = it736.label;
      const zf::S t738 = it736.target;
      const zf::S s742 = r36(rt, p741, t738);
      const zf::S r740 = s742;
      acc739.add(r740);
    }
    s734 = acc739.done();
  }
  const zf::S s744 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p750 = zf::Path::cat(a0, K[3]);
  zf::S s743;
  {
    zf::Acc acc748(st);
    for (zf::Arcs it745(st, s744); it745.next();) {
      rt.tick();
      const zf::Label h746 = it745.label;
      const zf::S t747 = it745.target;
      const zf::S s751 = r50(rt, p750, t747);
      const zf::S r749 = s751;
      acc748.add(r749);
    }
    s743 = acc748.done();
  }
  res733 = zf::mat(st, zf::uni(zf::base(s734), zf::base(s743)));
  rt.keep(k732, res733);
  return res733;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k752(-45);
  k752.add(a0);
  k752.add(a1);
  k752.add(b0);
  k752.add(b1);
  zf::S res753;
  if (rt.look(k752, res753)) return res753;
  const zf::S s755 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p761 = zf::Path::cat(a0, K[2]);
  zf::S s754;
  {
    zf::Acc acc759(st);
    for (zf::Arcs it756(st, s755); it756.next();) {
      rt.tick();
      const zf::Label h757 = it756.label;
      const zf::S t758 = it756.target;
      const zf::S s762 = r37(rt, p761, a1, t758, b1);
      const zf::S r760 = s762;
      acc759.add(r760);
    }
    s754 = acc759.done();
  }
  const zf::S s764 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p770 = zf::Path::cat(a0, K[3]);
  zf::S s763;
  {
    zf::Acc acc768(st);
    for (zf::Arcs it765(st, s764); it765.next();) {
      rt.tick();
      const zf::Label h766 = it765.label;
      const zf::S t767 = it765.target;
      const zf::S s771 = r51(rt, p770, a1, t767, b1);
      const zf::S r769 = s771;
      acc768.add(r769);
    }
    s763 = acc768.done();
  }
  res753 = zf::mat(st, zf::uni(zf::base(s754), zf::base(s763)));
  rt.keep(k752, res753);
  return res753;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k772(-46);
  k772.add(a0);
  k772.add(b0);
  k772.add(b1);
  zf::S res773;
  if (rt.look(k772, res773)) return res773;
  const zf::S s775 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p782 = zf::Path::cat(a0, K[2]);
  zf::S s774;
  {
    zf::Acc acc779(st);
    for (zf::Arcs it776(st, s775); it776.next();) {
      rt.tick();
      const zf::Label h777 = it776.label;
      const zf::S t778 = it776.target;
      zf::Key k781(-1388785271);
      k781.add(-1648344195);
      k781.add(h777);
      k781.add(t778);
      k781.add(p782);
      k781.add(b1);
      zf::S r780;
      if (!rt.look(k781, r780)) {
        const zf::S s783 = r38(rt, p782, t778, b1);
        r780 = s783;
        rt.keep(k781, r780);
      }
      acc779.add(r780);
    }
    s774 = acc779.done();
  }
  const zf::S s785 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p792 = zf::Path::cat(a0, K[3]);
  zf::S s784;
  {
    zf::Acc acc789(st);
    for (zf::Arcs it786(st, s785); it786.next();) {
      rt.tick();
      const zf::Label h787 = it786.label;
      const zf::S t788 = it786.target;
      zf::Key k791(-584104143);
      k791.add(-544606331);
      k791.add(h787);
      k791.add(t788);
      k791.add(p792);
      k791.add(b1);
      zf::S r790;
      if (!rt.look(k791, r790)) {
        const zf::S s793 = r52(rt, p792, t788, b1);
        r790 = s793;
        rt.keep(k791, r790);
      }
      acc789.add(r790);
    }
    s784 = acc789.done();
  }
  res773 = zf::mat(st, zf::uni(zf::base(s774), zf::base(s784)));
  rt.keep(k772, res773);
  return res773;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k794(-47);
  k794.add(a0);
  k794.add(a1);
  k794.add(b0);
  zf::S res795;
  if (rt.look(k794, res795)) return res795;
  const zf::S s796 = r53(rt, K[1], a1, a0, b0);
  res795 = s796;
  rt.keep(k794, res795);
  return res795;
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k797(-48);
  k797.add(a0);
  k797.add(a1);
  k797.add(b0);
  zf::S res798;
  if (rt.look(k797, res798)) return res798;
  const zf::S s799 = r54(rt, K[1], a1, a0, b0);
  res798 = s799;
  rt.keep(k797, res798);
  return res798;
}
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k800(-49);
  k800.add(a0);
  k800.add(a1);
  k800.add(b0);
  zf::S res801;
  if (rt.look(k800, res801)) return res801;
  const zf::S s802 = r55(rt, K[1], a1, a0, b0);
  res801 = s802;
  rt.keep(k800, res801);
  return res801;
}
static zf::S r49(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k803(-50);
  k803.add(a0);
  k803.add(a1);
  k803.add(b0);
  zf::S res804;
  if (rt.look(k803, res804)) return res804;
  const zf::S s805 = r56(rt, K[1], a0, a1, b0);
  res804 = s805;
  rt.keep(k803, res804);
  return res804;
}
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k806(-51);
  k806.add(a0);
  k806.add(b0);
  zf::S res807;
  if (rt.look(k806, res807)) return res807;
  const zf::S s808 = r57(rt, K[1], a0, b0);
  res807 = s808;
  rt.keep(k806, res807);
  return res807;
}
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k809(-52);
  k809.add(a0);
  k809.add(a1);
  k809.add(b0);
  k809.add(b1);
  zf::S res810;
  if (rt.look(k809, res810)) return res810;
  const zf::S s811 = st.unwrap(b0, a1);
  res810 = zf::mat(st, zf::cat(zf::wrap(zf::base(s811), a0), b1));
  rt.keep(k809, res810);
  return res810;
}
static zf::S r52(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k812(-53);
  k812.add(a0);
  k812.add(b0);
  k812.add(b1);
  zf::S res813;
  if (rt.look(k812, res813)) return res813;
  const zf::S s814 = zf::mat(st, zf::single(st, a0));
  const zf::S s815 = st.unwrap(b1, K[5]);
  const zf::S s816 = st.unwrap(b1, K[6]);
  const zf::S s817 = st.unwrap(b1, K[7]);
  const zf::S s818 = st.unwrap(b1, K[4]);
  const zf::S s819 = zf::mat(st, zf::cat(zf::base(s818), s815));
  res813 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s814), zf::single(st, K[4])), zf::mat(st, zf::cat(zf::cat(zf::base(s815), s816), s817)))), zf::mat(st, zf::cat(zf::inter(zf::base(s814), zf::single(st, K[5])), zf::mat(st, zf::cat(zf::cat(zf::base(s818), s816), s817)))), zf::mat(st, zf::cat(zf::inter(zf::base(s814), zf::single(st, K[6])), zf::mat(st, zf::cat(zf::base(s819), s817)))), zf::mat(st, zf::cat(zf::inter(zf::base(s814), zf::single(st, K[7])), zf::mat(st, zf::cat(zf::base(s819), s816))))}));
  rt.keep(k812, res813);
  return res813;
}
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k820(-54);
  k820.add(a0);
  k820.add(a1);
  k820.add(a2);
  k820.add(b0);
  zf::S res821;
  if (rt.look(k820, res821)) return res821;
  const zf::S s823 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p829 = zf::Path::cat(a0, K[2]);
  zf::S s822;
  {
    zf::Acc acc827(st);
    for (zf::Arcs it824(st, s823); it824.next();) {
      rt.tick();
      const zf::Label h825 = it824.label;
      const zf::S t826 = it824.target;
      const zf::S s830 = r53(rt, p829, a1, a2, t826);
      const zf::S r828 = s830;
      acc827.add(r828);
    }
    s822 = acc827.done();
  }
  const zf::S s832 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p838 = zf::Path::cat(a0, K[3]);
  zf::S s831;
  {
    zf::Acc acc836(st);
    for (zf::Arcs it833(st, s832); it833.next();) {
      rt.tick();
      const zf::Label h834 = it833.label;
      const zf::S t835 = it833.target;
      const zf::S s839 = r58(rt, p838, a1, a2, t835);
      const zf::S r837 = s839;
      acc836.add(r837);
    }
    s831 = acc836.done();
  }
  res821 = zf::mat(st, zf::uni(zf::base(s822), zf::base(s831)));
  rt.keep(k820, res821);
  return res821;
}
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k840(-55);
  k840.add(a0);
  k840.add(a1);
  k840.add(a2);
  k840.add(b0);
  zf::S res841;
  if (rt.look(k840, res841)) return res841;
  const zf::S s843 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p849 = zf::Path::cat(a0, K[2]);
  zf::S s842;
  {
    zf::Acc acc847(st);
    for (zf::Arcs it844(st, s843); it844.next();) {
      rt.tick();
      const zf::Label h845 = it844.label;
      const zf::S t846 = it844.target;
      const zf::S s850 = r54(rt, p849, a1, a2, t846);
      const zf::S r848 = s850;
      acc847.add(r848);
    }
    s842 = acc847.done();
  }
  const zf::S s852 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p858 = zf::Path::cat(a0, K[3]);
  zf::S s851;
  {
    zf::Acc acc856(st);
    for (zf::Arcs it853(st, s852); it853.next();) {
      rt.tick();
      const zf::Label h854 = it853.label;
      const zf::S t855 = it853.target;
      const zf::S s859 = r59(rt, p858, a1, a2, t855);
      const zf::S r857 = s859;
      acc856.add(r857);
    }
    s851 = acc856.done();
  }
  res841 = zf::mat(st, zf::uni(zf::base(s842), zf::base(s851)));
  rt.keep(k840, res841);
  return res841;
}
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k860(-56);
  k860.add(a0);
  k860.add(a1);
  k860.add(a2);
  k860.add(b0);
  zf::S res861;
  if (rt.look(k860, res861)) return res861;
  const zf::S s863 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p869 = zf::Path::cat(a0, K[2]);
  zf::S s862;
  {
    zf::Acc acc867(st);
    for (zf::Arcs it864(st, s863); it864.next();) {
      rt.tick();
      const zf::Label h865 = it864.label;
      const zf::S t866 = it864.target;
      const zf::S s870 = r55(rt, p869, a1, a2, t866);
      const zf::S r868 = s870;
      acc867.add(r868);
    }
    s862 = acc867.done();
  }
  const zf::S s872 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p878 = zf::Path::cat(a0, K[3]);
  zf::S s871;
  {
    zf::Acc acc876(st);
    for (zf::Arcs it873(st, s872); it873.next();) {
      rt.tick();
      const zf::Label h874 = it873.label;
      const zf::S t875 = it873.target;
      const zf::S s879 = r60(rt, p878, a1, a2, t875);
      const zf::S r877 = s879;
      acc876.add(r877);
    }
    s871 = acc876.done();
  }
  res861 = zf::mat(st, zf::uni(zf::base(s862), zf::base(s871)));
  rt.keep(k860, res861);
  return res861;
}
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k880(-57);
  k880.add(a0);
  k880.add(a1);
  k880.add(a2);
  k880.add(b0);
  zf::S res881;
  if (rt.look(k880, res881)) return res881;
  const zf::S s883 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p889 = zf::Path::cat(a0, K[2]);
  zf::S s882;
  {
    zf::Acc acc887(st);
    for (zf::Arcs it884(st, s883); it884.next();) {
      rt.tick();
      const zf::Label h885 = it884.label;
      const zf::S t886 = it884.target;
      const zf::S s890 = r56(rt, p889, a1, a2, t886);
      const zf::S r888 = s890;
      acc887.add(r888);
    }
    s882 = acc887.done();
  }
  const zf::S s892 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p898 = zf::Path::cat(a0, K[3]);
  zf::S s891;
  {
    zf::Acc acc896(st);
    for (zf::Arcs it893(st, s892); it893.next();) {
      rt.tick();
      const zf::Label h894 = it893.label;
      const zf::S t895 = it893.target;
      const zf::S s899 = r61(rt, p898, a1, a2, t895);
      const zf::S r897 = s899;
      acc896.add(r897);
    }
    s891 = acc896.done();
  }
  res881 = zf::mat(st, zf::uni(zf::base(s882), zf::base(s891)));
  rt.keep(k880, res881);
  return res881;
}
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k900(-58);
  k900.add(a0);
  k900.add(a1);
  k900.add(b0);
  zf::S res901;
  if (rt.look(k900, res901)) return res901;
  const zf::S s903 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p909 = zf::Path::cat(a0, K[2]);
  zf::S s902;
  {
    zf::Acc acc907(st);
    for (zf::Arcs it904(st, s903); it904.next();) {
      rt.tick();
      const zf::Label h905 = it904.label;
      const zf::S t906 = it904.target;
      const zf::S s910 = r57(rt, p909, a1, t906);
      const zf::S r908 = s910;
      acc907.add(r908);
    }
    s902 = acc907.done();
  }
  const zf::S s912 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p918 = zf::Path::cat(a0, K[3]);
  zf::S s911;
  {
    zf::Acc acc916(st);
    for (zf::Arcs it913(st, s912); it913.next();) {
      rt.tick();
      const zf::Label h914 = it913.label;
      const zf::S t915 = it913.target;
      const zf::S s919 = r62(rt, p918, a1, t915);
      const zf::S r917 = s919;
      acc916.add(r917);
    }
    s911 = acc916.done();
  }
  res901 = zf::mat(st, zf::uni(zf::base(s902), zf::base(s911)));
  rt.keep(k900, res901);
  return res901;
}
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k920(-59);
  k920.add(a0);
  k920.add(a1);
  k920.add(a2);
  k920.add(b0);
  zf::S res921;
  if (rt.look(k920, res921)) return res921;
  const zf::S s923 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p929 = zf::Path::cat(a0, K[2]);
  zf::S s922;
  {
    zf::Acc acc927(st);
    for (zf::Arcs it924(st, s923); it924.next();) {
      rt.tick();
      const zf::Label h925 = it924.label;
      const zf::S t926 = it924.target;
      const zf::S s930 = r53(rt, p929, a1, a2, t926);
      const zf::S r928 = s930;
      acc927.add(r928);
    }
    s922 = acc927.done();
  }
  const zf::S s932 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p938 = zf::Path::cat(a0, K[3]);
  zf::S s931;
  {
    zf::Acc acc936(st);
    for (zf::Arcs it933(st, s932); it933.next();) {
      rt.tick();
      const zf::Label h934 = it933.label;
      const zf::S t935 = it933.target;
      const zf::S s939 = r63(rt, p938, a1, a2, t935);
      const zf::S r937 = s939;
      acc936.add(r937);
    }
    s931 = acc936.done();
  }
  res921 = zf::mat(st, zf::uni(zf::base(s922), zf::base(s931)));
  rt.keep(k920, res921);
  return res921;
}
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k940(-60);
  k940.add(a0);
  k940.add(a1);
  k940.add(a2);
  k940.add(b0);
  zf::S res941;
  if (rt.look(k940, res941)) return res941;
  const zf::S s943 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p949 = zf::Path::cat(a0, K[2]);
  zf::S s942;
  {
    zf::Acc acc947(st);
    for (zf::Arcs it944(st, s943); it944.next();) {
      rt.tick();
      const zf::Label h945 = it944.label;
      const zf::S t946 = it944.target;
      const zf::S s950 = r54(rt, p949, a1, a2, t946);
      const zf::S r948 = s950;
      acc947.add(r948);
    }
    s942 = acc947.done();
  }
  const zf::S s952 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p958 = zf::Path::cat(a0, K[3]);
  zf::S s951;
  {
    zf::Acc acc956(st);
    for (zf::Arcs it953(st, s952); it953.next();) {
      rt.tick();
      const zf::Label h954 = it953.label;
      const zf::S t955 = it953.target;
      const zf::S s959 = r64(rt, p958, a1, a2, t955);
      const zf::S r957 = s959;
      acc956.add(r957);
    }
    s951 = acc956.done();
  }
  res941 = zf::mat(st, zf::uni(zf::base(s942), zf::base(s951)));
  rt.keep(k940, res941);
  return res941;
}
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k960(-61);
  k960.add(a0);
  k960.add(a1);
  k960.add(a2);
  k960.add(b0);
  zf::S res961;
  if (rt.look(k960, res961)) return res961;
  const zf::S s963 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p969 = zf::Path::cat(a0, K[2]);
  zf::S s962;
  {
    zf::Acc acc967(st);
    for (zf::Arcs it964(st, s963); it964.next();) {
      rt.tick();
      const zf::Label h965 = it964.label;
      const zf::S t966 = it964.target;
      const zf::S s970 = r55(rt, p969, a1, a2, t966);
      const zf::S r968 = s970;
      acc967.add(r968);
    }
    s962 = acc967.done();
  }
  const zf::S s972 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p978 = zf::Path::cat(a0, K[3]);
  zf::S s971;
  {
    zf::Acc acc976(st);
    for (zf::Arcs it973(st, s972); it973.next();) {
      rt.tick();
      const zf::Label h974 = it973.label;
      const zf::S t975 = it973.target;
      const zf::S s979 = r65(rt, p978, a1, a2, t975);
      const zf::S r977 = s979;
      acc976.add(r977);
    }
    s971 = acc976.done();
  }
  res961 = zf::mat(st, zf::uni(zf::base(s962), zf::base(s971)));
  rt.keep(k960, res961);
  return res961;
}
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k980(-62);
  k980.add(a0);
  k980.add(a1);
  k980.add(a2);
  k980.add(b0);
  zf::S res981;
  if (rt.look(k980, res981)) return res981;
  const zf::S s983 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p989 = zf::Path::cat(a0, K[2]);
  zf::S s982;
  {
    zf::Acc acc987(st);
    for (zf::Arcs it984(st, s983); it984.next();) {
      rt.tick();
      const zf::Label h985 = it984.label;
      const zf::S t986 = it984.target;
      const zf::S s990 = r56(rt, p989, a1, a2, t986);
      const zf::S r988 = s990;
      acc987.add(r988);
    }
    s982 = acc987.done();
  }
  const zf::S s992 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p998 = zf::Path::cat(a0, K[3]);
  zf::S s991;
  {
    zf::Acc acc996(st);
    for (zf::Arcs it993(st, s992); it993.next();) {
      rt.tick();
      const zf::Label h994 = it993.label;
      const zf::S t995 = it993.target;
      const zf::S s999 = r66(rt, p998, a1, a2, t995);
      const zf::S r997 = s999;
      acc996.add(r997);
    }
    s991 = acc996.done();
  }
  res981 = zf::mat(st, zf::uni(zf::base(s982), zf::base(s991)));
  rt.keep(k980, res981);
  return res981;
}
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1000(-63);
  k1000.add(a0);
  k1000.add(a1);
  k1000.add(b0);
  zf::S res1001;
  if (rt.look(k1000, res1001)) return res1001;
  const zf::S s1003 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1009 = zf::Path::cat(a0, K[2]);
  zf::S s1002;
  {
    zf::Acc acc1007(st);
    for (zf::Arcs it1004(st, s1003); it1004.next();) {
      rt.tick();
      const zf::Label h1005 = it1004.label;
      const zf::S t1006 = it1004.target;
      const zf::S s1010 = r57(rt, p1009, a1, t1006);
      const zf::S r1008 = s1010;
      acc1007.add(r1008);
    }
    s1002 = acc1007.done();
  }
  const zf::S s1012 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1018 = zf::Path::cat(a0, K[3]);
  zf::S s1011;
  {
    zf::Acc acc1016(st);
    for (zf::Arcs it1013(st, s1012); it1013.next();) {
      rt.tick();
      const zf::Label h1014 = it1013.label;
      const zf::S t1015 = it1013.target;
      const zf::S s1019 = r67(rt, p1018, a1, t1015);
      const zf::S r1017 = s1019;
      acc1016.add(r1017);
    }
    s1011 = acc1016.done();
  }
  res1001 = zf::mat(st, zf::uni(zf::base(s1002), zf::base(s1011)));
  rt.keep(k1000, res1001);
  return res1001;
}
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1020(-64);
  k1020.add(a0);
  k1020.add(a1);
  k1020.add(a2);
  k1020.add(b0);
  zf::S res1021;
  if (rt.look(k1020, res1021)) return res1021;
  res1021 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[16])), zf::mat(st, zf::wrap(zf::single(st, a1), K[5])), zf::mat(st, zf::wrap(zf::single(st, a2), K[6])), zf::mat(st, zf::wrap(zf::single(st, a0), K[7]))}));
  rt.keep(k1020, res1021);
  return res1021;
}
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1022(-65);
  k1022.add(a0);
  k1022.add(a1);
  k1022.add(a2);
  k1022.add(b0);
  zf::S res1023;
  if (rt.look(k1022, res1023)) return res1023;
  res1023 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[17])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a2), K[6])), zf::mat(st, zf::wrap(zf::single(st, a0), K[7]))}));
  rt.keep(k1022, res1023);
  return res1023;
}
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1024(-66);
  k1024.add(a0);
  k1024.add(a1);
  k1024.add(a2);
  k1024.add(b0);
  zf::S res1025;
  if (rt.look(k1024, res1025)) return res1025;
  res1025 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[18])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[7]))}));
  rt.keep(k1024, res1025);
  return res1025;
}
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1026(-67);
  k1026.add(a0);
  k1026.add(a1);
  k1026.add(a2);
  k1026.add(b0);
  zf::S res1027;
  if (rt.look(k1026, res1027)) return res1027;
  res1027 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[19])), zf::mat(st, zf::wrap(zf::single(st, a2), K[4])), zf::mat(st, zf::wrap(zf::single(st, a1), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k1026, res1027);
  return res1027;
}
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1028(-68);
  k1028.add(a0);
  k1028.add(a1);
  k1028.add(b0);
  zf::S res1029;
  if (rt.look(k1028, res1029)) return res1029;
  const zf::S s1030 = r68(rt, K[1], b0);
  const zf::Path p1031 = zf::Path::cat(a1, a0);
  res1029 = zf::mat(st, zf::wrap(zf::uni(zf::raf(st, zf::base(L[4]), zf::base(s1030)), zf::base(b0)), p1031));
  rt.keep(k1028, res1029);
  return res1029;
}
static zf::S r68(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1032(-69);
  k1032.add(a0);
  k1032.add(b0);
  zf::S res1033;
  if (rt.look(k1032, res1033)) return res1033;
  const zf::S s1035 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1041 = zf::Path::cat(a0, K[2]);
  zf::S s1034;
  {
    zf::Acc acc1039(st);
    for (zf::Arcs it1036(st, s1035); it1036.next();) {
      rt.tick();
      const zf::Label h1037 = it1036.label;
      const zf::S t1038 = it1036.target;
      const zf::S s1042 = r68(rt, p1041, t1038);
      const zf::S r1040 = s1042;
      acc1039.add(r1040);
    }
    s1034 = acc1039.done();
  }
  const zf::S s1044 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1050 = zf::Path::cat(a0, K[3]);
  zf::S s1043;
  {
    zf::Acc acc1048(st);
    for (zf::Arcs it1045(st, s1044); it1045.next();) {
      rt.tick();
      const zf::Label h1046 = it1045.label;
      const zf::S t1047 = it1045.target;
      const zf::S s1051 = r69(rt, p1050, t1047);
      const zf::S r1049 = s1051;
      acc1048.add(r1049);
    }
    s1043 = acc1048.done();
  }
  res1033 = zf::mat(st, zf::uni(zf::base(s1034), zf::base(s1043)));
  rt.keep(k1032, res1033);
  return res1033;
}
static zf::S r69(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1052(-70);
  k1052.add(a0);
  k1052.add(b0);
  zf::S res1053;
  if (rt.look(k1052, res1053)) return res1053;
  const zf::S s1055 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1061 = zf::Path::cat(a0, K[2]);
  zf::S s1054;
  {
    zf::Acc acc1059(st);
    for (zf::Arcs it1056(st, s1055); it1056.next();) {
      rt.tick();
      const zf::Label h1057 = it1056.label;
      const zf::S t1058 = it1056.target;
      const zf::S s1062 = r68(rt, p1061, t1058);
      const zf::S r1060 = s1062;
      acc1059.add(r1060);
    }
    s1054 = acc1059.done();
  }
  const zf::S s1064 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1070 = zf::Path::cat(a0, K[3]);
  zf::S s1063;
  {
    zf::Acc acc1068(st);
    for (zf::Arcs it1065(st, s1064); it1065.next();) {
      rt.tick();
      const zf::Label h1066 = it1065.label;
      const zf::S t1067 = it1065.target;
      const zf::S s1071 = r70(rt, p1070, t1067);
      const zf::S r1069 = s1071;
      acc1068.add(r1069);
    }
    s1063 = acc1068.done();
  }
  res1053 = zf::mat(st, zf::uni(zf::base(s1054), zf::base(s1063)));
  rt.keep(k1052, res1053);
  return res1053;
}
static zf::S r70(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1072(-71);
  k1072.add(a0);
  k1072.add(b0);
  zf::S res1073;
  if (rt.look(k1072, res1073)) return res1073;
  res1073 = zf::mat(st, zf::single(st, a0));
  rt.keep(k1072, res1073);
  return res1073;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = zf::mat(st, zf::single(st, K[0]));
  zf::S s1;
  {
    zf::S cur3 = s2;
    for (;;) {
      rt.tick();
      const zf::S s5 = r0(rt, K[1], cur3);
      const zf::S nx4 = st.uni(cur3, zf::mat(st, zf::uni(zf::base(cur3), zf::base(s5))));
      if (nx4 == cur3) break;
      cur3 = nx4;
    }
    s1 = cur3;
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"891cbd070b7f9614eaea", &p0::run, 20, 5, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
