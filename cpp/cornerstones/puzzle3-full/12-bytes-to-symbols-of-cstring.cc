// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key fcef8b1697c79274d617
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "63.30.00.31.00.32.00.33.00"
//   K[1] = ""
//   K[2] = "00"
//   K[3] = "63.30.00"
//   K[4] = "63.31.00"
//   K[5] = "63.32.00"
//   K[6] = "63.33.00"
//   K[7] = "63.30.00.63.32.00"
//   K[8] = "63.30.00.63.31.00"
//   K[9] = "63.31.00.63.33.00"
//   K[10] = "63.31.00.63.30.00"
//   K[11] = "63.32.00.63.30.00"
//   K[12] = "63.32.00.63.33.00"
//   K[13] = "63.33.00.63.31.00"
//   K[14] = "63.33.00.63.32.00"
//   K[15] = "63.30.00.5f.00"
//   K[16] = "63.31.00.5f.00"
//   K[17] = "63.32.00.5f.00"
//   K[18] = "63.33.00.5f.00"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 2 paths
//   L[2] = a literal, 2 paths
//   L[3] = a literal, 2 paths
//   L[4] = a literal, 2 paths
//   L[5] = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r8(zf::Rt& rt, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0);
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
      zf::Key k15(-1820978814);
      k15.add(-1414262880);
      k15.add(h11);
      k15.add(t12);
      k15.add(p16);
      zf::S r14;
      if (!rt.look(k15, r14)) {
        const zf::S s17 = r1(rt, p16, t12);
        r14 = s17;
        rt.keep(k15, r14);
      }
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s19 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      zf::Key k25(1366283873);
      k25.add(-188493091);
      k25.add(h21);
      k25.add(t22);
      k25.add(a0);
      zf::S r24;
      if (!rt.look(k25, r24)) {
        const zf::Path hp26 = zf::Path::one(h21);
        const zf::Path p27 = zf::Path::cat(a0, hp26);
        const zf::S s28 = r0(rt, p27, t22);
        r24 = s28;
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
  zf::Key k29(-2);
  k29.add(a0);
  k29.add(b0);
  zf::S res30;
  if (rt.look(k29, res30)) return res30;
  const zf::S s31 = r2(rt, K[1], a0, b0);
  res30 = s31;
  rt.keep(k29, res30);
  return res30;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k32(-3);
  k32.add(a0);
  k32.add(a1);
  k32.add(b0);
  zf::S res33;
  if (rt.look(k32, res33)) return res33;
  const zf::S s35 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p42 = zf::Path::cat(a0, K[2]);
  zf::S s34;
  {
    zf::Acc acc39(st);
    for (zf::Arcs it36(st, s35); it36.next();) {
      rt.tick();
      const zf::Label h37 = it36.label;
      const zf::S t38 = it36.target;
      zf::Key k41(457491627);
      k41.add(-792111577);
      k41.add(h37);
      k41.add(t38);
      k41.add(p42);
      k41.add(a1);
      zf::S r40;
      if (!rt.look(k41, r40)) {
        const zf::S s43 = r3(rt, p42, a1, t38);
        r40 = s43;
        rt.keep(k41, r40);
      }
      acc39.add(r40);
    }
    s34 = acc39.done();
  }
  const zf::S s45 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s44;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, s45); it46.next();) {
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      zf::Key k51(516886929);
      k51.add(-1410221269);
      k51.add(h47);
      k51.add(t48);
      k51.add(a0);
      k51.add(a1);
      zf::S r50;
      if (!rt.look(k51, r50)) {
        const zf::Path hp52 = zf::Path::one(h47);
        const zf::Path p53 = zf::Path::cat(a0, hp52);
        const zf::S s54 = r2(rt, p53, a1, t48);
        r50 = s54;
        rt.keep(k51, r50);
      }
      acc49.add(r50);
    }
    s44 = acc49.done();
  }
  res33 = zf::mat(st, zf::uni(zf::base(s34), zf::base(s44)));
  rt.keep(k32, res33);
  return res33;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k55(-4);
  k55.add(a0);
  k55.add(a1);
  k55.add(b0);
  zf::S res56;
  if (rt.look(k55, res56)) return res56;
  const zf::S s57 = r4(rt, K[1], a0, a1, b0);
  res56 = s57;
  rt.keep(k55, res56);
  return res56;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k58(-5);
  k58.add(a0);
  k58.add(a1);
  k58.add(a2);
  k58.add(b0);
  zf::S res59;
  if (rt.look(k58, res59)) return res59;
  const zf::S s61 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p68 = zf::Path::cat(a0, K[2]);
  zf::S s60;
  {
    zf::Acc acc65(st);
    for (zf::Arcs it62(st, s61); it62.next();) {
      rt.tick();
      const zf::Label h63 = it62.label;
      const zf::S t64 = it62.target;
      zf::Key k67(1378636575);
      k67.add(2001650008);
      k67.add(h63);
      k67.add(t64);
      k67.add(p68);
      k67.add(a1);
      k67.add(a2);
      zf::S r66;
      if (!rt.look(k67, r66)) {
        const zf::S s69 = r5(rt, p68, a1, a2, t64);
        r66 = s69;
        rt.keep(k67, r66);
      }
      acc65.add(r66);
    }
    s60 = acc65.done();
  }
  const zf::S s71 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s70;
  {
    zf::Acc acc75(st);
    for (zf::Arcs it72(st, s71); it72.next();) {
      rt.tick();
      const zf::Label h73 = it72.label;
      const zf::S t74 = it72.target;
      zf::Key k77(-758777524);
      k77.add(-1815901222);
      k77.add(h73);
      k77.add(t74);
      k77.add(a0);
      k77.add(a1);
      k77.add(a2);
      zf::S r76;
      if (!rt.look(k77, r76)) {
        const zf::Path hp78 = zf::Path::one(h73);
        const zf::Path p79 = zf::Path::cat(a0, hp78);
        const zf::S s80 = r4(rt, p79, a1, a2, t74);
        r76 = s80;
        rt.keep(k77, r76);
      }
      acc75.add(r76);
    }
    s70 = acc75.done();
  }
  res59 = zf::mat(st, zf::uni(zf::base(s60), zf::base(s70)));
  rt.keep(k58, res59);
  return res59;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k81(-6);
  k81.add(a0);
  k81.add(a1);
  k81.add(a2);
  k81.add(b0);
  zf::S res82;
  if (rt.look(k81, res82)) return res82;
  const zf::S s83 = r6(rt, K[1], a1, a0, a2, b0);
  res82 = s83;
  rt.keep(k81, res82);
  return res82;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k84(-7);
  k84.add(a0);
  k84.add(a1);
  k84.add(a2);
  k84.add(a3);
  k84.add(b0);
  zf::S res85;
  if (rt.look(k84, res85)) return res85;
  const zf::S s87 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p94 = zf::Path::cat(a0, K[2]);
  zf::S s86;
  {
    zf::Acc acc91(st);
    for (zf::Arcs it88(st, s87); it88.next();) {
      rt.tick();
      const zf::Label h89 = it88.label;
      const zf::S t90 = it88.target;
      zf::Key k93(-1527330045);
      k93.add(227888310);
      k93.add(h89);
      k93.add(t90);
      k93.add(p94);
      k93.add(a1);
      k93.add(a2);
      k93.add(a3);
      zf::S r92;
      if (!rt.look(k93, r92)) {
        const zf::S s95 = r7(rt, p94, a1, a2, a3, t90);
        r92 = s95;
        rt.keep(k93, r92);
      }
      acc91.add(r92);
    }
    s86 = acc91.done();
  }
  const zf::S s97 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s96;
  {
    zf::Acc acc101(st);
    for (zf::Arcs it98(st, s97); it98.next();) {
      rt.tick();
      const zf::Label h99 = it98.label;
      const zf::S t100 = it98.target;
      zf::Key k103(1119016142);
      k103.add(-1344545524);
      k103.add(h99);
      k103.add(t100);
      k103.add(a0);
      k103.add(a1);
      k103.add(a2);
      k103.add(a3);
      zf::S r102;
      if (!rt.look(k103, r102)) {
        const zf::Path hp104 = zf::Path::one(h99);
        const zf::Path p105 = zf::Path::cat(a0, hp104);
        const zf::S s106 = r6(rt, p105, a1, a2, a3, t100);
        r102 = s106;
        rt.keep(k103, r102);
      }
      acc101.add(r102);
    }
    s96 = acc101.done();
  }
  res85 = zf::mat(st, zf::uni(zf::base(s86), zf::base(s96)));
  rt.keep(k84, res85);
  return res85;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k107(-8);
  k107.add(a0);
  k107.add(a1);
  k107.add(a2);
  k107.add(a3);
  k107.add(b0);
  zf::S res108;
  if (rt.look(k107, res108)) return res108;
  const zf::S s109 = zf::mat(st, zf::single(st, a3));
  const zf::S s110 = r8(rt, zf::mat(st, zf::inter(zf::base(s109), zf::single(st, K[3]))));
  const zf::Path p111 = zf::Path::cat(a1, a2);
  const zf::Path p112 = zf::Path::cat(p111, a0);
  const zf::S s113 = zf::mat(st, zf::single(st, p112));
  const zf::S s114 = r9(rt, K[1], s113);
  const zf::S s115 = r8(rt, zf::mat(st, zf::inter(zf::base(s109), zf::single(st, K[4]))));
  const zf::S s116 = r10(rt, K[1], s113);
  const zf::S s117 = r8(rt, zf::mat(st, zf::inter(zf::base(s109), zf::single(st, K[5]))));
  const zf::S s118 = r11(rt, K[1], s113);
  const zf::S s119 = r8(rt, zf::mat(st, zf::inter(zf::base(s109), zf::single(st, K[6]))));
  const zf::S s120 = r12(rt, K[1], s113);
  const zf::S s121 = r13(rt, K[1], a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s110), s114)), zf::mat(st, zf::cat(zf::base(s115), s116)), zf::mat(st, zf::cat(zf::base(s117), s118)), zf::mat(st, zf::cat(zf::base(s119), s120))})));
  const zf::S s122 = r14(rt, K[1], a3, s121);
  res108 = s122;
  rt.keep(k107, res108);
  return res108;
}
static zf::S r8(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k123(-9);
  k123.add(b0);
  zf::S res124;
  if (rt.look(k123, res124)) return res124;
  const zf::S s126 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s125;
  {
    zf::Acc acc130(st);
    for (zf::Arcs it127(st, s126); it127.next();) {
      rt.tick();
      const zf::Label h128 = it127.label;
      const zf::S t129 = it127.target;
      const zf::S r131 = t129;
      acc130.add(r131);
    }
    s125 = acc130.done();
  }
  const zf::S s133 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s132;
  {
    zf::Acc acc137(st);
    for (zf::Arcs it134(st, s133); it134.next();) {
      rt.tick();
      const zf::Label h135 = it134.label;
      const zf::S t136 = it134.target;
      const zf::S s139 = r8(rt, t136);
      const zf::S r138 = s139;
      acc137.add(r138);
    }
    s132 = acc137.done();
  }
  res124 = zf::mat(st, zf::uni(zf::base(s125), zf::base(s132)));
  rt.keep(k123, res124);
  return res124;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k140(-10);
  k140.add(a0);
  k140.add(b0);
  zf::S res141;
  if (rt.look(k140, res141)) return res141;
  const zf::S s143 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p149 = zf::Path::cat(a0, K[2]);
  zf::S s142;
  {
    zf::Acc acc147(st);
    for (zf::Arcs it144(st, s143); it144.next();) {
      rt.tick();
      const zf::Label h145 = it144.label;
      const zf::S t146 = it144.target;
      const zf::S s150 = r15(rt, p149, t146);
      const zf::S r148 = s150;
      acc147.add(r148);
    }
    s142 = acc147.done();
  }
  const zf::S s152 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s151;
  {
    zf::Acc acc156(st);
    for (zf::Arcs it153(st, s152); it153.next();) {
      rt.tick();
      const zf::Label h154 = it153.label;
      const zf::S t155 = it153.target;
      const zf::Path hp158 = zf::Path::one(h154);
      const zf::Path p159 = zf::Path::cat(a0, hp158);
      const zf::S s160 = r9(rt, p159, t155);
      const zf::S r157 = s160;
      acc156.add(r157);
    }
    s151 = acc156.done();
  }
  res141 = zf::mat(st, zf::uni(zf::base(s142), zf::base(s151)));
  rt.keep(k140, res141);
  return res141;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k161(-11);
  k161.add(a0);
  k161.add(b0);
  zf::S res162;
  if (rt.look(k161, res162)) return res162;
  const zf::S s164 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p170 = zf::Path::cat(a0, K[2]);
  zf::S s163;
  {
    zf::Acc acc168(st);
    for (zf::Arcs it165(st, s164); it165.next();) {
      rt.tick();
      const zf::Label h166 = it165.label;
      const zf::S t167 = it165.target;
      const zf::S s171 = r16(rt, p170, t167);
      const zf::S r169 = s171;
      acc168.add(r169);
    }
    s163 = acc168.done();
  }
  const zf::S s173 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s172;
  {
    zf::Acc acc177(st);
    for (zf::Arcs it174(st, s173); it174.next();) {
      rt.tick();
      const zf::Label h175 = it174.label;
      const zf::S t176 = it174.target;
      const zf::Path hp179 = zf::Path::one(h175);
      const zf::Path p180 = zf::Path::cat(a0, hp179);
      const zf::S s181 = r10(rt, p180, t176);
      const zf::S r178 = s181;
      acc177.add(r178);
    }
    s172 = acc177.done();
  }
  res162 = zf::mat(st, zf::uni(zf::base(s163), zf::base(s172)));
  rt.keep(k161, res162);
  return res162;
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
  const zf::S s185 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p191 = zf::Path::cat(a0, K[2]);
  zf::S s184;
  {
    zf::Acc acc189(st);
    for (zf::Arcs it186(st, s185); it186.next();) {
      rt.tick();
      const zf::Label h187 = it186.label;
      const zf::S t188 = it186.target;
      const zf::S s192 = r17(rt, p191, t188);
      const zf::S r190 = s192;
      acc189.add(r190);
    }
    s184 = acc189.done();
  }
  const zf::S s194 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s193;
  {
    zf::Acc acc198(st);
    for (zf::Arcs it195(st, s194); it195.next();) {
      rt.tick();
      const zf::Label h196 = it195.label;
      const zf::S t197 = it195.target;
      const zf::Path hp200 = zf::Path::one(h196);
      const zf::Path p201 = zf::Path::cat(a0, hp200);
      const zf::S s202 = r11(rt, p201, t197);
      const zf::S r199 = s202;
      acc198.add(r199);
    }
    s193 = acc198.done();
  }
  res183 = zf::mat(st, zf::uni(zf::base(s184), zf::base(s193)));
  rt.keep(k182, res183);
  return res183;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k203(-13);
  k203.add(a0);
  k203.add(b0);
  zf::S res204;
  if (rt.look(k203, res204)) return res204;
  const zf::S s206 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p212 = zf::Path::cat(a0, K[2]);
  zf::S s205;
  {
    zf::Acc acc210(st);
    for (zf::Arcs it207(st, s206); it207.next();) {
      rt.tick();
      const zf::Label h208 = it207.label;
      const zf::S t209 = it207.target;
      const zf::S s213 = r18(rt, p212, t209);
      const zf::S r211 = s213;
      acc210.add(r211);
    }
    s205 = acc210.done();
  }
  const zf::S s215 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s214;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, s215); it216.next();) {
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::Path hp221 = zf::Path::one(h217);
      const zf::Path p222 = zf::Path::cat(a0, hp221);
      const zf::S s223 = r12(rt, p222, t218);
      const zf::S r220 = s223;
      acc219.add(r220);
    }
    s214 = acc219.done();
  }
  res204 = zf::mat(st, zf::uni(zf::base(s205), zf::base(s214)));
  rt.keep(k203, res204);
  return res204;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k224(-14);
  k224.add(a0);
  k224.add(a1);
  k224.add(b0);
  zf::S res225;
  if (rt.look(k224, res225)) return res225;
  const zf::S s227 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p233 = zf::Path::cat(a0, K[2]);
  zf::S s226;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, s227); it228.next();) {
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      const zf::S s234 = r19(rt, p233, a1, t230);
      const zf::S r232 = s234;
      acc231.add(r232);
    }
    s226 = acc231.done();
  }
  const zf::S s236 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s235;
  {
    zf::Acc acc240(st);
    for (zf::Arcs it237(st, s236); it237.next();) {
      rt.tick();
      const zf::Label h238 = it237.label;
      const zf::S t239 = it237.target;
      const zf::Path hp242 = zf::Path::one(h238);
      const zf::Path p243 = zf::Path::cat(a0, hp242);
      const zf::S s244 = r13(rt, p243, a1, t239);
      const zf::S r241 = s244;
      acc240.add(r241);
    }
    s235 = acc240.done();
  }
  res225 = zf::mat(st, zf::uni(zf::base(s226), zf::base(s235)));
  rt.keep(k224, res225);
  return res225;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k245(-15);
  k245.add(a0);
  k245.add(a1);
  k245.add(b0);
  zf::S res246;
  if (rt.look(k245, res246)) return res246;
  const zf::S s248 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p255 = zf::Path::cat(a0, K[2]);
  zf::S s247;
  {
    zf::Acc acc252(st);
    for (zf::Arcs it249(st, s248); it249.next();) {
      rt.tick();
      const zf::Label h250 = it249.label;
      const zf::S t251 = it249.target;
      zf::Key k254(-637455973);
      k254.add(216304073);
      k254.add(h250);
      k254.add(t251);
      k254.add(p255);
      k254.add(a1);
      zf::S r253;
      if (!rt.look(k254, r253)) {
        const zf::S s256 = r20(rt, p255, a1, t251);
        r253 = s256;
        rt.keep(k254, r253);
      }
      acc252.add(r253);
    }
    s247 = acc252.done();
  }
  const zf::S s258 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s257;
  {
    zf::Acc acc262(st);
    for (zf::Arcs it259(st, s258); it259.next();) {
      rt.tick();
      const zf::Label h260 = it259.label;
      const zf::S t261 = it259.target;
      zf::Key k264(-751816171);
      k264.add(1652265225);
      k264.add(h260);
      k264.add(t261);
      k264.add(a0);
      k264.add(a1);
      zf::S r263;
      if (!rt.look(k264, r263)) {
        const zf::Path hp265 = zf::Path::one(h260);
        const zf::Path p266 = zf::Path::cat(a0, hp265);
        const zf::S s267 = r14(rt, p266, a1, t261);
        r263 = s267;
        rt.keep(k264, r263);
      }
      acc262.add(r263);
    }
    s257 = acc262.done();
  }
  res246 = zf::mat(st, zf::uni(zf::base(s247), zf::base(s257)));
  rt.keep(k245, res246);
  return res246;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k268(-16);
  k268.add(a0);
  k268.add(b0);
  zf::S res269;
  if (rt.look(k268, res269)) return res269;
  const zf::S s270 = r21(rt, K[1], a0, b0);
  res269 = s270;
  rt.keep(k268, res269);
  return res269;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k271(-17);
  k271.add(a0);
  k271.add(b0);
  zf::S res272;
  if (rt.look(k271, res272)) return res272;
  const zf::S s273 = r22(rt, K[1], a0, b0);
  res272 = s273;
  rt.keep(k271, res272);
  return res272;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k274(-18);
  k274.add(a0);
  k274.add(b0);
  zf::S res275;
  if (rt.look(k274, res275)) return res275;
  const zf::S s276 = r23(rt, K[1], a0, b0);
  res275 = s276;
  rt.keep(k274, res275);
  return res275;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k277(-19);
  k277.add(a0);
  k277.add(b0);
  zf::S res278;
  if (rt.look(k277, res278)) return res278;
  const zf::S s279 = r24(rt, K[1], a0, b0);
  res278 = s279;
  rt.keep(k277, res278);
  return res278;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k280(-20);
  k280.add(a0);
  k280.add(a1);
  k280.add(b0);
  zf::S res281;
  if (rt.look(k280, res281)) return res281;
  const zf::S s282 = r25(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::S s283 = st.unwrap(s282, a1);
  const zf::S s284 = r26(rt, K[1], a0, s283, b0);
  res281 = s284;
  rt.keep(k280, res281);
  return res281;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k285(-21);
  k285.add(a0);
  k285.add(a1);
  k285.add(b0);
  zf::S res286;
  if (rt.look(k285, res286)) return res286;
  const zf::S s287 = r25(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::Path p288 = zf::Path::cat(a1, a0);
  const zf::Path p289 = zf::Path::cat(p288, a1);
  const zf::S s290 = st.unwrap(s287, p289);
  const zf::S s291 = r27(rt, K[1], s290, b0);
  res286 = s291;
  rt.keep(k285, res286);
  return res286;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k292(-22);
  k292.add(a0);
  k292.add(a1);
  k292.add(b0);
  zf::S res293;
  if (rt.look(k292, res293)) return res293;
  const zf::S s295 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p301 = zf::Path::cat(a0, K[2]);
  zf::S s294;
  {
    zf::Acc acc299(st);
    for (zf::Arcs it296(st, s295); it296.next();) {
      rt.tick();
      const zf::Label h297 = it296.label;
      const zf::S t298 = it296.target;
      const zf::S s302 = r28(rt, p301, a1, t298);
      const zf::S r300 = s302;
      acc299.add(r300);
    }
    s294 = acc299.done();
  }
  const zf::S s304 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s303;
  {
    zf::Acc acc308(st);
    for (zf::Arcs it305(st, s304); it305.next();) {
      rt.tick();
      const zf::Label h306 = it305.label;
      const zf::S t307 = it305.target;
      const zf::Path hp310 = zf::Path::one(h306);
      const zf::Path p311 = zf::Path::cat(a0, hp310);
      const zf::S s312 = r21(rt, p311, a1, t307);
      const zf::S r309 = s312;
      acc308.add(r309);
    }
    s303 = acc308.done();
  }
  res293 = zf::mat(st, zf::uni(zf::base(s294), zf::base(s303)));
  rt.keep(k292, res293);
  return res293;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k313(-23);
  k313.add(a0);
  k313.add(a1);
  k313.add(b0);
  zf::S res314;
  if (rt.look(k313, res314)) return res314;
  const zf::S s316 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p322 = zf::Path::cat(a0, K[2]);
  zf::S s315;
  {
    zf::Acc acc320(st);
    for (zf::Arcs it317(st, s316); it317.next();) {
      rt.tick();
      const zf::Label h318 = it317.label;
      const zf::S t319 = it317.target;
      const zf::S s323 = r29(rt, p322, a1, t319);
      const zf::S r321 = s323;
      acc320.add(r321);
    }
    s315 = acc320.done();
  }
  const zf::S s325 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s324;
  {
    zf::Acc acc329(st);
    for (zf::Arcs it326(st, s325); it326.next();) {
      rt.tick();
      const zf::Label h327 = it326.label;
      const zf::S t328 = it326.target;
      const zf::Path hp331 = zf::Path::one(h327);
      const zf::Path p332 = zf::Path::cat(a0, hp331);
      const zf::S s333 = r22(rt, p332, a1, t328);
      const zf::S r330 = s333;
      acc329.add(r330);
    }
    s324 = acc329.done();
  }
  res314 = zf::mat(st, zf::uni(zf::base(s315), zf::base(s324)));
  rt.keep(k313, res314);
  return res314;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k334(-24);
  k334.add(a0);
  k334.add(a1);
  k334.add(b0);
  zf::S res335;
  if (rt.look(k334, res335)) return res335;
  const zf::S s337 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p343 = zf::Path::cat(a0, K[2]);
  zf::S s336;
  {
    zf::Acc acc341(st);
    for (zf::Arcs it338(st, s337); it338.next();) {
      rt.tick();
      const zf::Label h339 = it338.label;
      const zf::S t340 = it338.target;
      const zf::S s344 = r30(rt, p343, a1, t340);
      const zf::S r342 = s344;
      acc341.add(r342);
    }
    s336 = acc341.done();
  }
  const zf::S s346 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s345;
  {
    zf::Acc acc350(st);
    for (zf::Arcs it347(st, s346); it347.next();) {
      rt.tick();
      const zf::Label h348 = it347.label;
      const zf::S t349 = it347.target;
      const zf::Path hp352 = zf::Path::one(h348);
      const zf::Path p353 = zf::Path::cat(a0, hp352);
      const zf::S s354 = r23(rt, p353, a1, t349);
      const zf::S r351 = s354;
      acc350.add(r351);
    }
    s345 = acc350.done();
  }
  res335 = zf::mat(st, zf::uni(zf::base(s336), zf::base(s345)));
  rt.keep(k334, res335);
  return res335;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k355(-25);
  k355.add(a0);
  k355.add(a1);
  k355.add(b0);
  zf::S res356;
  if (rt.look(k355, res356)) return res356;
  const zf::S s358 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p364 = zf::Path::cat(a0, K[2]);
  zf::S s357;
  {
    zf::Acc acc362(st);
    for (zf::Arcs it359(st, s358); it359.next();) {
      rt.tick();
      const zf::Label h360 = it359.label;
      const zf::S t361 = it359.target;
      const zf::S s365 = r31(rt, p364, a1, t361);
      const zf::S r363 = s365;
      acc362.add(r363);
    }
    s357 = acc362.done();
  }
  const zf::S s367 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s366;
  {
    zf::Acc acc371(st);
    for (zf::Arcs it368(st, s367); it368.next();) {
      rt.tick();
      const zf::Label h369 = it368.label;
      const zf::S t370 = it368.target;
      const zf::Path hp373 = zf::Path::one(h369);
      const zf::Path p374 = zf::Path::cat(a0, hp373);
      const zf::S s375 = r24(rt, p374, a1, t370);
      const zf::S r372 = s375;
      acc371.add(r372);
    }
    s366 = acc371.done();
  }
  res356 = zf::mat(st, zf::uni(zf::base(s357), zf::base(s366)));
  rt.keep(k355, res356);
  return res356;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k376(-26);
  k376.add(a0);
  k376.add(b0);
  zf::S res377;
  if (rt.look(k376, res377)) return res377;
  const zf::S s379 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p385 = zf::Path::cat(a0, K[2]);
  zf::S s378;
  {
    zf::Acc acc383(st);
    for (zf::Arcs it380(st, s379); it380.next();) {
      rt.tick();
      const zf::Label h381 = it380.label;
      const zf::S t382 = it380.target;
      const zf::S s386 = r32(rt, p385, t382);
      const zf::S r384 = s386;
      acc383.add(r384);
    }
    s378 = acc383.done();
  }
  const zf::S s388 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s387;
  {
    zf::Acc acc392(st);
    for (zf::Arcs it389(st, s388); it389.next();) {
      rt.tick();
      const zf::Label h390 = it389.label;
      const zf::S t391 = it389.target;
      const zf::Path hp394 = zf::Path::one(h390);
      const zf::Path p395 = zf::Path::cat(a0, hp394);
      const zf::S s396 = r25(rt, p395, t391);
      const zf::S r393 = s396;
      acc392.add(r393);
    }
    s387 = acc392.done();
  }
  res377 = zf::mat(st, zf::uni(zf::base(s378), zf::base(s387)));
  rt.keep(k376, res377);
  return res377;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k397(-27);
  k397.add(a0);
  k397.add(a1);
  k397.add(b0);
  k397.add(b1);
  zf::S res398;
  if (rt.look(k397, res398)) return res398;
  const zf::S s400 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p406 = zf::Path::cat(a0, K[2]);
  zf::S s399;
  {
    zf::Acc acc404(st);
    for (zf::Arcs it401(st, s400); it401.next();) {
      rt.tick();
      const zf::Label h402 = it401.label;
      const zf::S t403 = it401.target;
      const zf::S s407 = r33(rt, p406, a1, t403, b1);
      const zf::S r405 = s407;
      acc404.add(r405);
    }
    s399 = acc404.done();
  }
  const zf::S s409 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s408;
  {
    zf::Acc acc413(st);
    for (zf::Arcs it410(st, s409); it410.next();) {
      rt.tick();
      const zf::Label h411 = it410.label;
      const zf::S t412 = it410.target;
      const zf::Path hp415 = zf::Path::one(h411);
      const zf::Path p416 = zf::Path::cat(a0, hp415);
      const zf::S s417 = r26(rt, p416, a1, t412, b1);
      const zf::S r414 = s417;
      acc413.add(r414);
    }
    s408 = acc413.done();
  }
  res398 = zf::mat(st, zf::uni(zf::base(s399), zf::base(s408)));
  rt.keep(k397, res398);
  return res398;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k418(-28);
  k418.add(a0);
  k418.add(b0);
  k418.add(b1);
  zf::S res419;
  if (rt.look(k418, res419)) return res419;
  const zf::S s421 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p428 = zf::Path::cat(a0, K[2]);
  zf::S s420;
  {
    zf::Acc acc425(st);
    for (zf::Arcs it422(st, s421); it422.next();) {
      rt.tick();
      const zf::Label h423 = it422.label;
      const zf::S t424 = it422.target;
      zf::Key k427(-416569623);
      k427.add(341526714);
      k427.add(h423);
      k427.add(t424);
      k427.add(p428);
      k427.add(b1);
      zf::S r426;
      if (!rt.look(k427, r426)) {
        const zf::S s429 = r34(rt, p428, t424, b1);
        r426 = s429;
        rt.keep(k427, r426);
      }
      acc425.add(r426);
    }
    s420 = acc425.done();
  }
  const zf::S s431 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s430;
  {
    zf::Acc acc435(st);
    for (zf::Arcs it432(st, s431); it432.next();) {
      rt.tick();
      const zf::Label h433 = it432.label;
      const zf::S t434 = it432.target;
      zf::Key k437(985726679);
      k437.add(116045002);
      k437.add(h433);
      k437.add(t434);
      k437.add(a0);
      k437.add(b1);
      zf::S r436;
      if (!rt.look(k437, r436)) {
        const zf::Path hp438 = zf::Path::one(h433);
        const zf::Path p439 = zf::Path::cat(a0, hp438);
        const zf::S s440 = r27(rt, p439, t434, b1);
        r436 = s440;
        rt.keep(k437, r436);
      }
      acc435.add(r436);
    }
    s430 = acc435.done();
  }
  res419 = zf::mat(st, zf::uni(zf::base(s420), zf::base(s430)));
  rt.keep(k418, res419);
  return res419;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k441(-29);
  k441.add(a0);
  k441.add(a1);
  k441.add(b0);
  zf::S res442;
  if (rt.look(k441, res442)) return res442;
  const zf::S s443 = r35(rt, K[1], a1, a0, b0);
  res442 = s443;
  rt.keep(k441, res442);
  return res442;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k444(-30);
  k444.add(a0);
  k444.add(a1);
  k444.add(b0);
  zf::S res445;
  if (rt.look(k444, res445)) return res445;
  const zf::S s446 = r36(rt, K[1], a1, a0, b0);
  res445 = s446;
  rt.keep(k444, res445);
  return res445;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k447(-31);
  k447.add(a0);
  k447.add(a1);
  k447.add(b0);
  zf::S res448;
  if (rt.look(k447, res448)) return res448;
  const zf::S s449 = r37(rt, K[1], a1, a0, b0);
  res448 = s449;
  rt.keep(k447, res448);
  return res448;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k450(-32);
  k450.add(a0);
  k450.add(a1);
  k450.add(b0);
  zf::S res451;
  if (rt.look(k450, res451)) return res451;
  const zf::S s452 = r38(rt, K[1], a0, a1, b0);
  res451 = s452;
  rt.keep(k450, res451);
  return res451;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k453(-33);
  k453.add(a0);
  k453.add(b0);
  zf::S res454;
  if (rt.look(k453, res454)) return res454;
  const zf::S s455 = r39(rt, K[1], a0, b0);
  res454 = s455;
  rt.keep(k453, res454);
  return res454;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k456(-34);
  k456.add(a0);
  k456.add(a1);
  k456.add(b0);
  k456.add(b1);
  zf::S res457;
  if (rt.look(k456, res457)) return res457;
  const zf::S s458 = st.unwrap(b0, a1);
  res457 = zf::mat(st, zf::cat(zf::wrap(zf::base(s458), a0), b1));
  rt.keep(k456, res457);
  return res457;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k459(-35);
  k459.add(a0);
  k459.add(b0);
  k459.add(b1);
  zf::S res460;
  if (rt.look(k459, res460)) return res460;
  const zf::S s461 = zf::mat(st, zf::single(st, a0));
  const zf::S s462 = st.unwrap(b1, K[4]);
  const zf::S s463 = st.unwrap(b1, K[5]);
  const zf::S s464 = st.unwrap(b1, K[6]);
  const zf::S s465 = st.unwrap(b1, K[3]);
  const zf::S s466 = zf::mat(st, zf::cat(zf::base(s465), s462));
  res460 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s461), zf::single(st, K[3])), zf::mat(st, zf::cat(zf::cat(zf::base(s462), s463), s464)))), zf::mat(st, zf::cat(zf::inter(zf::base(s461), zf::single(st, K[4])), zf::mat(st, zf::cat(zf::cat(zf::base(s465), s463), s464)))), zf::mat(st, zf::cat(zf::inter(zf::base(s461), zf::single(st, K[5])), zf::mat(st, zf::cat(zf::base(s466), s464)))), zf::mat(st, zf::cat(zf::inter(zf::base(s461), zf::single(st, K[6])), zf::mat(st, zf::cat(zf::base(s466), s463))))}));
  rt.keep(k459, res460);
  return res460;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k467(-36);
  k467.add(a0);
  k467.add(a1);
  k467.add(a2);
  k467.add(b0);
  zf::S res468;
  if (rt.look(k467, res468)) return res468;
  const zf::S s470 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p476 = zf::Path::cat(a0, K[2]);
  zf::S s469;
  {
    zf::Acc acc474(st);
    for (zf::Arcs it471(st, s470); it471.next();) {
      rt.tick();
      const zf::Label h472 = it471.label;
      const zf::S t473 = it471.target;
      const zf::S s477 = r40(rt, p476, a1, a2, t473);
      const zf::S r475 = s477;
      acc474.add(r475);
    }
    s469 = acc474.done();
  }
  const zf::S s479 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s478;
  {
    zf::Acc acc483(st);
    for (zf::Arcs it480(st, s479); it480.next();) {
      rt.tick();
      const zf::Label h481 = it480.label;
      const zf::S t482 = it480.target;
      const zf::Path hp485 = zf::Path::one(h481);
      const zf::Path p486 = zf::Path::cat(a0, hp485);
      const zf::S s487 = r35(rt, p486, a1, a2, t482);
      const zf::S r484 = s487;
      acc483.add(r484);
    }
    s478 = acc483.done();
  }
  res468 = zf::mat(st, zf::uni(zf::base(s469), zf::base(s478)));
  rt.keep(k467, res468);
  return res468;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k488(-37);
  k488.add(a0);
  k488.add(a1);
  k488.add(a2);
  k488.add(b0);
  zf::S res489;
  if (rt.look(k488, res489)) return res489;
  const zf::S s491 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p497 = zf::Path::cat(a0, K[2]);
  zf::S s490;
  {
    zf::Acc acc495(st);
    for (zf::Arcs it492(st, s491); it492.next();) {
      rt.tick();
      const zf::Label h493 = it492.label;
      const zf::S t494 = it492.target;
      const zf::S s498 = r41(rt, p497, a1, a2, t494);
      const zf::S r496 = s498;
      acc495.add(r496);
    }
    s490 = acc495.done();
  }
  const zf::S s500 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s499;
  {
    zf::Acc acc504(st);
    for (zf::Arcs it501(st, s500); it501.next();) {
      rt.tick();
      const zf::Label h502 = it501.label;
      const zf::S t503 = it501.target;
      const zf::Path hp506 = zf::Path::one(h502);
      const zf::Path p507 = zf::Path::cat(a0, hp506);
      const zf::S s508 = r36(rt, p507, a1, a2, t503);
      const zf::S r505 = s508;
      acc504.add(r505);
    }
    s499 = acc504.done();
  }
  res489 = zf::mat(st, zf::uni(zf::base(s490), zf::base(s499)));
  rt.keep(k488, res489);
  return res489;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k509(-38);
  k509.add(a0);
  k509.add(a1);
  k509.add(a2);
  k509.add(b0);
  zf::S res510;
  if (rt.look(k509, res510)) return res510;
  const zf::S s512 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p518 = zf::Path::cat(a0, K[2]);
  zf::S s511;
  {
    zf::Acc acc516(st);
    for (zf::Arcs it513(st, s512); it513.next();) {
      rt.tick();
      const zf::Label h514 = it513.label;
      const zf::S t515 = it513.target;
      const zf::S s519 = r42(rt, p518, a1, a2, t515);
      const zf::S r517 = s519;
      acc516.add(r517);
    }
    s511 = acc516.done();
  }
  const zf::S s521 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s520;
  {
    zf::Acc acc525(st);
    for (zf::Arcs it522(st, s521); it522.next();) {
      rt.tick();
      const zf::Label h523 = it522.label;
      const zf::S t524 = it522.target;
      const zf::Path hp527 = zf::Path::one(h523);
      const zf::Path p528 = zf::Path::cat(a0, hp527);
      const zf::S s529 = r37(rt, p528, a1, a2, t524);
      const zf::S r526 = s529;
      acc525.add(r526);
    }
    s520 = acc525.done();
  }
  res510 = zf::mat(st, zf::uni(zf::base(s511), zf::base(s520)));
  rt.keep(k509, res510);
  return res510;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k530(-39);
  k530.add(a0);
  k530.add(a1);
  k530.add(a2);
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
      const zf::S s540 = r43(rt, p539, a1, a2, t536);
      const zf::S r538 = s540;
      acc537.add(r538);
    }
    s532 = acc537.done();
  }
  const zf::S s542 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s541;
  {
    zf::Acc acc546(st);
    for (zf::Arcs it543(st, s542); it543.next();) {
      rt.tick();
      const zf::Label h544 = it543.label;
      const zf::S t545 = it543.target;
      const zf::Path hp548 = zf::Path::one(h544);
      const zf::Path p549 = zf::Path::cat(a0, hp548);
      const zf::S s550 = r38(rt, p549, a1, a2, t545);
      const zf::S r547 = s550;
      acc546.add(r547);
    }
    s541 = acc546.done();
  }
  res531 = zf::mat(st, zf::uni(zf::base(s532), zf::base(s541)));
  rt.keep(k530, res531);
  return res531;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k551(-40);
  k551.add(a0);
  k551.add(a1);
  k551.add(b0);
  zf::S res552;
  if (rt.look(k551, res552)) return res552;
  const zf::S s554 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p560 = zf::Path::cat(a0, K[2]);
  zf::S s553;
  {
    zf::Acc acc558(st);
    for (zf::Arcs it555(st, s554); it555.next();) {
      rt.tick();
      const zf::Label h556 = it555.label;
      const zf::S t557 = it555.target;
      const zf::S s561 = r44(rt, p560, a1, t557);
      const zf::S r559 = s561;
      acc558.add(r559);
    }
    s553 = acc558.done();
  }
  const zf::S s563 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s562;
  {
    zf::Acc acc567(st);
    for (zf::Arcs it564(st, s563); it564.next();) {
      rt.tick();
      const zf::Label h565 = it564.label;
      const zf::S t566 = it564.target;
      const zf::Path hp569 = zf::Path::one(h565);
      const zf::Path p570 = zf::Path::cat(a0, hp569);
      const zf::S s571 = r39(rt, p570, a1, t566);
      const zf::S r568 = s571;
      acc567.add(r568);
    }
    s562 = acc567.done();
  }
  res552 = zf::mat(st, zf::uni(zf::base(s553), zf::base(s562)));
  rt.keep(k551, res552);
  return res552;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k572(-41);
  k572.add(a0);
  k572.add(a1);
  k572.add(a2);
  k572.add(b0);
  zf::S res573;
  if (rt.look(k572, res573)) return res573;
  res573 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[15])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k572, res573);
  return res573;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k574(-42);
  k574.add(a0);
  k574.add(a1);
  k574.add(a2);
  k574.add(b0);
  zf::S res575;
  if (rt.look(k574, res575)) return res575;
  res575 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[16])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k574, res575);
  return res575;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k576(-43);
  k576.add(a0);
  k576.add(a1);
  k576.add(a2);
  k576.add(b0);
  zf::S res577;
  if (rt.look(k576, res577)) return res577;
  res577 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[17])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k576, res577);
  return res577;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k578(-44);
  k578.add(a0);
  k578.add(a1);
  k578.add(a2);
  k578.add(b0);
  zf::S res579;
  if (rt.look(k578, res579)) return res579;
  res579 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[18])), zf::mat(st, zf::wrap(zf::single(st, a2), K[3])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[5]))}));
  rt.keep(k578, res579);
  return res579;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k580(-45);
  k580.add(a0);
  k580.add(a1);
  k580.add(b0);
  zf::S res581;
  if (rt.look(k580, res581)) return res581;
  const zf::S s582 = r45(rt, K[1], b0);
  const zf::Path p583 = zf::Path::cat(a1, a0);
  res581 = zf::mat(st, zf::wrap(zf::uni(zf::raf(st, zf::base(L[5]), zf::base(s582)), zf::base(b0)), p583));
  rt.keep(k580, res581);
  return res581;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k584(-46);
  k584.add(a0);
  k584.add(b0);
  zf::S res585;
  if (rt.look(k584, res585)) return res585;
  const zf::S s587 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p593 = zf::Path::cat(a0, K[2]);
  zf::S s586;
  {
    zf::Acc acc591(st);
    for (zf::Arcs it588(st, s587); it588.next();) {
      rt.tick();
      const zf::Label h589 = it588.label;
      const zf::S t590 = it588.target;
      const zf::S s594 = r46(rt, p593, t590);
      const zf::S r592 = s594;
      acc591.add(r592);
    }
    s586 = acc591.done();
  }
  const zf::S s596 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s595;
  {
    zf::Acc acc600(st);
    for (zf::Arcs it597(st, s596); it597.next();) {
      rt.tick();
      const zf::Label h598 = it597.label;
      const zf::S t599 = it597.target;
      const zf::Path hp602 = zf::Path::one(h598);
      const zf::Path p603 = zf::Path::cat(a0, hp602);
      const zf::S s604 = r45(rt, p603, t599);
      const zf::S r601 = s604;
      acc600.add(r601);
    }
    s595 = acc600.done();
  }
  res585 = zf::mat(st, zf::uni(zf::base(s586), zf::base(s595)));
  rt.keep(k584, res585);
  return res585;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k605(-47);
  k605.add(a0);
  k605.add(b0);
  zf::S res606;
  if (rt.look(k605, res606)) return res606;
  res606 = zf::mat(st, zf::single(st, a0));
  rt.keep(k605, res606);
  return res606;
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
  {"fcef8b1697c79274d617", &p0::run, 19, 6, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
