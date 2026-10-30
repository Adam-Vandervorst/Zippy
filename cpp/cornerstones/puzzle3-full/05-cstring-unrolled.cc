// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 2ca242ac236790647a09
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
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
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r21(zf::Rt& rt, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r48(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r50(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r61(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r73(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r75(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r76(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r77(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r78(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r79(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r80(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r81(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r82(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r83(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r84(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r85(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r86(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r87(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r88(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r89(zf::Rt& rt, const zf::Path& a0, zf::S b0);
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
  const zf::Path p15 = zf::Path::cat(a0, K[2]);
  zf::S s8;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s9); it10.next();) {
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      const zf::S s16 = r1(rt, p15, t12);
      const zf::S r14 = s16;
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s18 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s17;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s18); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      const zf::Path hp24 = zf::Path::one(h20);
      const zf::Path p25 = zf::Path::cat(a0, hp24);
      const zf::S s26 = r2(rt, p25, t21);
      const zf::S r23 = s26;
      acc22.add(r23);
    }
    s17 = acc22.done();
  }
  res7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s17)));
  rt.keep(k6, res7);
  return res7;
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
  const zf::S s30 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p36 = zf::Path::cat(K[1], K[2]);
  zf::S s29;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, s30); it31.next();) {
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S s37 = r3(rt, p36, a0, t33);
      const zf::S r35 = s37;
      acc34.add(r35);
    }
    s29 = acc34.done();
  }
  const zf::S s39 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s38;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, s39); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::Path hp45 = zf::Path::one(h41);
      const zf::Path p46 = zf::Path::cat(K[1], hp45);
      const zf::S s47 = r4(rt, p46, a0, t42);
      const zf::S r44 = s47;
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
  zf::Key k48(-3);
  k48.add(a0);
  k48.add(b0);
  zf::S res49;
  if (rt.look(k48, res49)) return res49;
  const zf::S s51 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p57 = zf::Path::cat(a0, K[2]);
  zf::S s50;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, s51); it52.next();) {
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::S s58 = r1(rt, p57, t54);
      const zf::S r56 = s58;
      acc55.add(r56);
    }
    s50 = acc55.done();
  }
  const zf::S s60 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s59;
  {
    zf::Acc acc64(st);
    for (zf::Arcs it61(st, s60); it61.next();) {
      rt.tick();
      const zf::Label h62 = it61.label;
      const zf::S t63 = it61.target;
      const zf::Path hp66 = zf::Path::one(h62);
      const zf::Path p67 = zf::Path::cat(a0, hp66);
      const zf::S s68 = r5(rt, p67, t63);
      const zf::S r65 = s68;
      acc64.add(r65);
    }
    s59 = acc64.done();
  }
  res49 = zf::mat(st, zf::uni(zf::base(s50), zf::base(s59)));
  rt.keep(k48, res49);
  return res49;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k69(-4);
  k69.add(a0);
  k69.add(a1);
  k69.add(b0);
  zf::S res70;
  if (rt.look(k69, res70)) return res70;
  const zf::S s72 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p78 = zf::Path::cat(K[1], K[2]);
  zf::S s71;
  {
    zf::Acc acc76(st);
    for (zf::Arcs it73(st, s72); it73.next();) {
      rt.tick();
      const zf::Label h74 = it73.label;
      const zf::S t75 = it73.target;
      const zf::S s79 = r6(rt, p78, a0, a1, t75);
      const zf::S r77 = s79;
      acc76.add(r77);
    }
    s71 = acc76.done();
  }
  const zf::S s81 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s80;
  {
    zf::Acc acc85(st);
    for (zf::Arcs it82(st, s81); it82.next();) {
      rt.tick();
      const zf::Label h83 = it82.label;
      const zf::S t84 = it82.target;
      const zf::Path hp87 = zf::Path::one(h83);
      const zf::Path p88 = zf::Path::cat(K[1], hp87);
      const zf::S s89 = r7(rt, p88, a0, a1, t84);
      const zf::S r86 = s89;
      acc85.add(r86);
    }
    s80 = acc85.done();
  }
  res70 = zf::mat(st, zf::uni(zf::base(s71), zf::base(s80)));
  rt.keep(k69, res70);
  return res70;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k90(-5);
  k90.add(a0);
  k90.add(a1);
  k90.add(b0);
  zf::S res91;
  if (rt.look(k90, res91)) return res91;
  const zf::S s93 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p99 = zf::Path::cat(a0, K[2]);
  zf::S s92;
  {
    zf::Acc acc97(st);
    for (zf::Arcs it94(st, s93); it94.next();) {
      rt.tick();
      const zf::Label h95 = it94.label;
      const zf::S t96 = it94.target;
      const zf::S s100 = r3(rt, p99, a1, t96);
      const zf::S r98 = s100;
      acc97.add(r98);
    }
    s92 = acc97.done();
  }
  const zf::S s102 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s101;
  {
    zf::Acc acc106(st);
    for (zf::Arcs it103(st, s102); it103.next();) {
      rt.tick();
      const zf::Label h104 = it103.label;
      const zf::S t105 = it103.target;
      const zf::Path hp108 = zf::Path::one(h104);
      const zf::Path p109 = zf::Path::cat(a0, hp108);
      const zf::S s110 = r8(rt, p109, a1, t105);
      const zf::S r107 = s110;
      acc106.add(r107);
    }
    s101 = acc106.done();
  }
  res91 = zf::mat(st, zf::uni(zf::base(s92), zf::base(s101)));
  rt.keep(k90, res91);
  return res91;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k111(-6);
  k111.add(a0);
  k111.add(b0);
  zf::S res112;
  if (rt.look(k111, res112)) return res112;
  const zf::S s114 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p120 = zf::Path::cat(a0, K[2]);
  zf::S s113;
  {
    zf::Acc acc118(st);
    for (zf::Arcs it115(st, s114); it115.next();) {
      rt.tick();
      const zf::Label h116 = it115.label;
      const zf::S t117 = it115.target;
      const zf::S s121 = r1(rt, p120, t117);
      const zf::S r119 = s121;
      acc118.add(r119);
    }
    s113 = acc118.done();
  }
  res112 = s113;
  rt.keep(k111, res112);
  return res112;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k122(-7);
  k122.add(a0);
  k122.add(a1);
  k122.add(a2);
  k122.add(b0);
  zf::S res123;
  if (rt.look(k122, res123)) return res123;
  const zf::S s125 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p131 = zf::Path::cat(K[1], K[2]);
  zf::S s124;
  {
    zf::Acc acc129(st);
    for (zf::Arcs it126(st, s125); it126.next();) {
      rt.tick();
      const zf::Label h127 = it126.label;
      const zf::S t128 = it126.target;
      const zf::S s132 = r9(rt, p131, a1, a0, a2, t128);
      const zf::S r130 = s132;
      acc129.add(r130);
    }
    s124 = acc129.done();
  }
  const zf::S s134 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s133;
  {
    zf::Acc acc138(st);
    for (zf::Arcs it135(st, s134); it135.next();) {
      rt.tick();
      const zf::Label h136 = it135.label;
      const zf::S t137 = it135.target;
      const zf::Path hp140 = zf::Path::one(h136);
      const zf::Path p141 = zf::Path::cat(K[1], hp140);
      const zf::S s142 = r10(rt, p141, a1, a0, a2, t137);
      const zf::S r139 = s142;
      acc138.add(r139);
    }
    s133 = acc138.done();
  }
  res123 = zf::mat(st, zf::uni(zf::base(s124), zf::base(s133)));
  rt.keep(k122, res123);
  return res123;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k143(-8);
  k143.add(a0);
  k143.add(a1);
  k143.add(a2);
  k143.add(b0);
  zf::S res144;
  if (rt.look(k143, res144)) return res144;
  const zf::S s146 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p152 = zf::Path::cat(a0, K[2]);
  zf::S s145;
  {
    zf::Acc acc150(st);
    for (zf::Arcs it147(st, s146); it147.next();) {
      rt.tick();
      const zf::Label h148 = it147.label;
      const zf::S t149 = it147.target;
      const zf::S s153 = r6(rt, p152, a1, a2, t149);
      const zf::S r151 = s153;
      acc150.add(r151);
    }
    s145 = acc150.done();
  }
  const zf::S s155 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s154;
  {
    zf::Acc acc159(st);
    for (zf::Arcs it156(st, s155); it156.next();) {
      rt.tick();
      const zf::Label h157 = it156.label;
      const zf::S t158 = it156.target;
      const zf::Path hp161 = zf::Path::one(h157);
      const zf::Path p162 = zf::Path::cat(a0, hp161);
      const zf::S s163 = r11(rt, p162, a1, a2, t158);
      const zf::S r160 = s163;
      acc159.add(r160);
    }
    s154 = acc159.done();
  }
  res144 = zf::mat(st, zf::uni(zf::base(s145), zf::base(s154)));
  rt.keep(k143, res144);
  return res144;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k164(-9);
  k164.add(a0);
  k164.add(a1);
  k164.add(b0);
  zf::S res165;
  if (rt.look(k164, res165)) return res165;
  const zf::S s167 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p173 = zf::Path::cat(a0, K[2]);
  zf::S s166;
  {
    zf::Acc acc171(st);
    for (zf::Arcs it168(st, s167); it168.next();) {
      rt.tick();
      const zf::Label h169 = it168.label;
      const zf::S t170 = it168.target;
      const zf::S s174 = r3(rt, p173, a1, t170);
      const zf::S r172 = s174;
      acc171.add(r172);
    }
    s166 = acc171.done();
  }
  res165 = s166;
  rt.keep(k164, res165);
  return res165;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k175(-10);
  k175.add(a0);
  k175.add(a1);
  k175.add(a2);
  k175.add(a3);
  k175.add(b0);
  zf::S res176;
  if (rt.look(k175, res176)) return res176;
  const zf::S s178 = zf::mat(st, zf::single(st, a3));
  const zf::S s179 = r12(rt, zf::mat(st, zf::inter(zf::base(s178), zf::single(st, K[3]))));
  const zf::Path p180 = zf::Path::cat(a1, a2);
  const zf::Path p181 = zf::Path::cat(p180, a0);
  const zf::S s182 = zf::mat(st, zf::single(st, p181));
  const zf::S s183 = r13(rt, K[1], s182);
  const zf::S s184 = r12(rt, zf::mat(st, zf::inter(zf::base(s178), zf::single(st, K[4]))));
  const zf::S s185 = r14(rt, K[1], s182);
  const zf::S s186 = r12(rt, zf::mat(st, zf::inter(zf::base(s178), zf::single(st, K[5]))));
  const zf::S s187 = r15(rt, K[1], s182);
  const zf::S s188 = r12(rt, zf::mat(st, zf::inter(zf::base(s178), zf::single(st, K[6]))));
  const zf::S s189 = r16(rt, K[1], s182);
  const zf::S s190 = r17(rt, K[1], a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s179), s183)), zf::mat(st, zf::cat(zf::base(s184), s185)), zf::mat(st, zf::cat(zf::base(s186), s187)), zf::mat(st, zf::cat(zf::base(s188), s189))})));
  const zf::S s191 = zf::mat(st, zf::res(st, zf::base(s190), zf::single(st, K[2])));
  const zf::Path p197 = zf::Path::cat(K[1], K[2]);
  zf::S s177;
  {
    zf::Acc acc195(st);
    for (zf::Arcs it192(st, s191); it192.next();) {
      rt.tick();
      const zf::Label h193 = it192.label;
      const zf::S t194 = it192.target;
      const zf::S s198 = r18(rt, p197, a3, t194);
      const zf::S r196 = s198;
      acc195.add(r196);
    }
    s177 = acc195.done();
  }
  const zf::S s200 = zf::mat(st, zf::raf(st, zf::base(s190), zf::base(L[0])));
  zf::S s199;
  {
    zf::Acc acc204(st);
    for (zf::Arcs it201(st, s200); it201.next();) {
      rt.tick();
      const zf::Label h202 = it201.label;
      const zf::S t203 = it201.target;
      const zf::Path hp206 = zf::Path::one(h202);
      const zf::Path p207 = zf::Path::cat(K[1], hp206);
      const zf::S s208 = r19(rt, p207, a3, t203);
      const zf::S r205 = s208;
      acc204.add(r205);
    }
    s199 = acc204.done();
  }
  res176 = zf::mat(st, zf::uni(zf::base(s177), zf::base(s199)));
  rt.keep(k175, res176);
  return res176;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k209(-11);
  k209.add(a0);
  k209.add(a1);
  k209.add(a2);
  k209.add(a3);
  k209.add(b0);
  zf::S res210;
  if (rt.look(k209, res210)) return res210;
  const zf::S s212 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p218 = zf::Path::cat(a0, K[2]);
  zf::S s211;
  {
    zf::Acc acc216(st);
    for (zf::Arcs it213(st, s212); it213.next();) {
      rt.tick();
      const zf::Label h214 = it213.label;
      const zf::S t215 = it213.target;
      const zf::S s219 = r9(rt, p218, a1, a2, a3, t215);
      const zf::S r217 = s219;
      acc216.add(r217);
    }
    s211 = acc216.done();
  }
  const zf::S s221 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s220;
  {
    zf::Acc acc225(st);
    for (zf::Arcs it222(st, s221); it222.next();) {
      rt.tick();
      const zf::Label h223 = it222.label;
      const zf::S t224 = it222.target;
      const zf::Path hp227 = zf::Path::one(h223);
      const zf::Path p228 = zf::Path::cat(a0, hp227);
      const zf::S s229 = r20(rt, p228, a1, a2, a3, t224);
      const zf::S r226 = s229;
      acc225.add(r226);
    }
    s220 = acc225.done();
  }
  res210 = zf::mat(st, zf::uni(zf::base(s211), zf::base(s220)));
  rt.keep(k209, res210);
  return res210;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k230(-12);
  k230.add(a0);
  k230.add(a1);
  k230.add(a2);
  k230.add(b0);
  zf::S res231;
  if (rt.look(k230, res231)) return res231;
  const zf::S s233 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p239 = zf::Path::cat(a0, K[2]);
  zf::S s232;
  {
    zf::Acc acc237(st);
    for (zf::Arcs it234(st, s233); it234.next();) {
      rt.tick();
      const zf::Label h235 = it234.label;
      const zf::S t236 = it234.target;
      const zf::S s240 = r6(rt, p239, a1, a2, t236);
      const zf::S r238 = s240;
      acc237.add(r238);
    }
    s232 = acc237.done();
  }
  res231 = s232;
  rt.keep(k230, res231);
  return res231;
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k241(-13);
  k241.add(b0);
  zf::S res242;
  if (rt.look(k241, res242)) return res242;
  const zf::S s244 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s243;
  {
    zf::Acc acc248(st);
    for (zf::Arcs it245(st, s244); it245.next();) {
      rt.tick();
      const zf::Label h246 = it245.label;
      const zf::S t247 = it245.target;
      const zf::S r249 = t247;
      acc248.add(r249);
    }
    s243 = acc248.done();
  }
  const zf::S s251 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s250;
  {
    zf::Acc acc255(st);
    for (zf::Arcs it252(st, s251); it252.next();) {
      rt.tick();
      const zf::Label h253 = it252.label;
      const zf::S t254 = it252.target;
      const zf::S s257 = r21(rt, t254);
      const zf::S r256 = s257;
      acc255.add(r256);
    }
    s250 = acc255.done();
  }
  res242 = zf::mat(st, zf::uni(zf::base(s243), zf::base(s250)));
  rt.keep(k241, res242);
  return res242;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k258(-14);
  k258.add(a0);
  k258.add(b0);
  zf::S res259;
  if (rt.look(k258, res259)) return res259;
  const zf::S s261 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p267 = zf::Path::cat(a0, K[2]);
  zf::S s260;
  {
    zf::Acc acc265(st);
    for (zf::Arcs it262(st, s261); it262.next();) {
      rt.tick();
      const zf::Label h263 = it262.label;
      const zf::S t264 = it262.target;
      const zf::S s268 = r22(rt, p267, t264);
      const zf::S r266 = s268;
      acc265.add(r266);
    }
    s260 = acc265.done();
  }
  const zf::S s270 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s269;
  {
    zf::Acc acc274(st);
    for (zf::Arcs it271(st, s270); it271.next();) {
      rt.tick();
      const zf::Label h272 = it271.label;
      const zf::S t273 = it271.target;
      const zf::Path hp276 = zf::Path::one(h272);
      const zf::Path p277 = zf::Path::cat(a0, hp276);
      const zf::S s278 = r23(rt, p277, t273);
      const zf::S r275 = s278;
      acc274.add(r275);
    }
    s269 = acc274.done();
  }
  res259 = zf::mat(st, zf::uni(zf::base(s260), zf::base(s269)));
  rt.keep(k258, res259);
  return res259;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k279(-15);
  k279.add(a0);
  k279.add(b0);
  zf::S res280;
  if (rt.look(k279, res280)) return res280;
  const zf::S s282 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p288 = zf::Path::cat(a0, K[2]);
  zf::S s281;
  {
    zf::Acc acc286(st);
    for (zf::Arcs it283(st, s282); it283.next();) {
      rt.tick();
      const zf::Label h284 = it283.label;
      const zf::S t285 = it283.target;
      const zf::S s289 = r24(rt, p288, t285);
      const zf::S r287 = s289;
      acc286.add(r287);
    }
    s281 = acc286.done();
  }
  const zf::S s291 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s290;
  {
    zf::Acc acc295(st);
    for (zf::Arcs it292(st, s291); it292.next();) {
      rt.tick();
      const zf::Label h293 = it292.label;
      const zf::S t294 = it292.target;
      const zf::Path hp297 = zf::Path::one(h293);
      const zf::Path p298 = zf::Path::cat(a0, hp297);
      const zf::S s299 = r25(rt, p298, t294);
      const zf::S r296 = s299;
      acc295.add(r296);
    }
    s290 = acc295.done();
  }
  res280 = zf::mat(st, zf::uni(zf::base(s281), zf::base(s290)));
  rt.keep(k279, res280);
  return res280;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k300(-16);
  k300.add(a0);
  k300.add(b0);
  zf::S res301;
  if (rt.look(k300, res301)) return res301;
  const zf::S s303 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p309 = zf::Path::cat(a0, K[2]);
  zf::S s302;
  {
    zf::Acc acc307(st);
    for (zf::Arcs it304(st, s303); it304.next();) {
      rt.tick();
      const zf::Label h305 = it304.label;
      const zf::S t306 = it304.target;
      const zf::S s310 = r26(rt, p309, t306);
      const zf::S r308 = s310;
      acc307.add(r308);
    }
    s302 = acc307.done();
  }
  const zf::S s312 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s311;
  {
    zf::Acc acc316(st);
    for (zf::Arcs it313(st, s312); it313.next();) {
      rt.tick();
      const zf::Label h314 = it313.label;
      const zf::S t315 = it313.target;
      const zf::Path hp318 = zf::Path::one(h314);
      const zf::Path p319 = zf::Path::cat(a0, hp318);
      const zf::S s320 = r27(rt, p319, t315);
      const zf::S r317 = s320;
      acc316.add(r317);
    }
    s311 = acc316.done();
  }
  res301 = zf::mat(st, zf::uni(zf::base(s302), zf::base(s311)));
  rt.keep(k300, res301);
  return res301;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k321(-17);
  k321.add(a0);
  k321.add(b0);
  zf::S res322;
  if (rt.look(k321, res322)) return res322;
  const zf::S s324 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p330 = zf::Path::cat(a0, K[2]);
  zf::S s323;
  {
    zf::Acc acc328(st);
    for (zf::Arcs it325(st, s324); it325.next();) {
      rt.tick();
      const zf::Label h326 = it325.label;
      const zf::S t327 = it325.target;
      const zf::S s331 = r28(rt, p330, t327);
      const zf::S r329 = s331;
      acc328.add(r329);
    }
    s323 = acc328.done();
  }
  const zf::S s333 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s332;
  {
    zf::Acc acc337(st);
    for (zf::Arcs it334(st, s333); it334.next();) {
      rt.tick();
      const zf::Label h335 = it334.label;
      const zf::S t336 = it334.target;
      const zf::Path hp339 = zf::Path::one(h335);
      const zf::Path p340 = zf::Path::cat(a0, hp339);
      const zf::S s341 = r29(rt, p340, t336);
      const zf::S r338 = s341;
      acc337.add(r338);
    }
    s332 = acc337.done();
  }
  res322 = zf::mat(st, zf::uni(zf::base(s323), zf::base(s332)));
  rt.keep(k321, res322);
  return res322;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k342(-18);
  k342.add(a0);
  k342.add(a1);
  k342.add(b0);
  zf::S res343;
  if (rt.look(k342, res343)) return res343;
  const zf::S s345 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p351 = zf::Path::cat(a0, K[2]);
  zf::S s344;
  {
    zf::Acc acc349(st);
    for (zf::Arcs it346(st, s345); it346.next();) {
      rt.tick();
      const zf::Label h347 = it346.label;
      const zf::S t348 = it346.target;
      const zf::S s352 = r30(rt, p351, a1, t348);
      const zf::S r350 = s352;
      acc349.add(r350);
    }
    s344 = acc349.done();
  }
  const zf::S s354 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s353;
  {
    zf::Acc acc358(st);
    for (zf::Arcs it355(st, s354); it355.next();) {
      rt.tick();
      const zf::Label h356 = it355.label;
      const zf::S t357 = it355.target;
      const zf::Path hp360 = zf::Path::one(h356);
      const zf::Path p361 = zf::Path::cat(a0, hp360);
      const zf::S s362 = r31(rt, p361, a1, t357);
      const zf::S r359 = s362;
      acc358.add(r359);
    }
    s353 = acc358.done();
  }
  res343 = zf::mat(st, zf::uni(zf::base(s344), zf::base(s353)));
  rt.keep(k342, res343);
  return res343;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k363(-19);
  k363.add(a0);
  k363.add(a1);
  k363.add(b0);
  zf::S res364;
  if (rt.look(k363, res364)) return res364;
  const zf::S s366 = r32(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::Path p367 = zf::Path::cat(a1, a0);
  const zf::Path p368 = zf::Path::cat(p367, a1);
  const zf::S s369 = st.unwrap(s366, p368);
  const zf::S s370 = zf::mat(st, zf::res(st, zf::base(s369), zf::single(st, K[2])));
  const zf::Path p376 = zf::Path::cat(K[1], K[2]);
  zf::S s365;
  {
    zf::Acc acc374(st);
    for (zf::Arcs it371(st, s370); it371.next();) {
      rt.tick();
      const zf::Label h372 = it371.label;
      const zf::S t373 = it371.target;
      const zf::S s377 = r33(rt, p376, t373, b0);
      const zf::S r375 = s377;
      acc374.add(r375);
    }
    s365 = acc374.done();
  }
  const zf::S s379 = zf::mat(st, zf::raf(st, zf::base(s369), zf::base(L[0])));
  zf::S s378;
  {
    zf::Acc acc383(st);
    for (zf::Arcs it380(st, s379); it380.next();) {
      rt.tick();
      const zf::Label h381 = it380.label;
      const zf::S t382 = it380.target;
      const zf::Path hp385 = zf::Path::one(h381);
      const zf::Path p386 = zf::Path::cat(K[1], hp385);
      const zf::S s387 = r34(rt, p386, t382, b0);
      const zf::S r384 = s387;
      acc383.add(r384);
    }
    s378 = acc383.done();
  }
  res364 = zf::mat(st, zf::uni(zf::base(s365), zf::base(s378)));
  rt.keep(k363, res364);
  return res364;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k388(-20);
  k388.add(a0);
  k388.add(a1);
  k388.add(b0);
  zf::S res389;
  if (rt.look(k388, res389)) return res389;
  const zf::S s391 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p397 = zf::Path::cat(a0, K[2]);
  zf::S s390;
  {
    zf::Acc acc395(st);
    for (zf::Arcs it392(st, s391); it392.next();) {
      rt.tick();
      const zf::Label h393 = it392.label;
      const zf::S t394 = it392.target;
      const zf::S s398 = r18(rt, p397, a1, t394);
      const zf::S r396 = s398;
      acc395.add(r396);
    }
    s390 = acc395.done();
  }
  const zf::S s400 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s399;
  {
    zf::Acc acc404(st);
    for (zf::Arcs it401(st, s400); it401.next();) {
      rt.tick();
      const zf::Label h402 = it401.label;
      const zf::S t403 = it401.target;
      const zf::Path hp406 = zf::Path::one(h402);
      const zf::Path p407 = zf::Path::cat(a0, hp406);
      const zf::S s408 = r35(rt, p407, a1, t403);
      const zf::S r405 = s408;
      acc404.add(r405);
    }
    s399 = acc404.done();
  }
  res389 = zf::mat(st, zf::uni(zf::base(s390), zf::base(s399)));
  rt.keep(k388, res389);
  return res389;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k409(-21);
  k409.add(a0);
  k409.add(a1);
  k409.add(a2);
  k409.add(a3);
  k409.add(b0);
  zf::S res410;
  if (rt.look(k409, res410)) return res410;
  const zf::S s412 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p418 = zf::Path::cat(a0, K[2]);
  zf::S s411;
  {
    zf::Acc acc416(st);
    for (zf::Arcs it413(st, s412); it413.next();) {
      rt.tick();
      const zf::Label h414 = it413.label;
      const zf::S t415 = it413.target;
      const zf::S s419 = r9(rt, p418, a1, a2, a3, t415);
      const zf::S r417 = s419;
      acc416.add(r417);
    }
    s411 = acc416.done();
  }
  res410 = s411;
  rt.keep(k409, res410);
  return res410;
}
static zf::S r21(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k420(-22);
  k420.add(b0);
  zf::S res421;
  if (rt.look(k420, res421)) return res421;
  const zf::S s423 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s422;
  {
    zf::Acc acc427(st);
    for (zf::Arcs it424(st, s423); it424.next();) {
      rt.tick();
      const zf::Label h425 = it424.label;
      const zf::S t426 = it424.target;
      const zf::S r428 = t426;
      acc427.add(r428);
    }
    s422 = acc427.done();
  }
  const zf::S s430 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s429;
  {
    zf::Acc acc434(st);
    for (zf::Arcs it431(st, s430); it431.next();) {
      rt.tick();
      const zf::Label h432 = it431.label;
      const zf::S t433 = it431.target;
      const zf::S s436 = r36(rt, t433);
      const zf::S r435 = s436;
      acc434.add(r435);
    }
    s429 = acc434.done();
  }
  res421 = zf::mat(st, zf::uni(zf::base(s422), zf::base(s429)));
  rt.keep(k420, res421);
  return res421;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k437(-23);
  k437.add(a0);
  k437.add(b0);
  zf::S res438;
  if (rt.look(k437, res438)) return res438;
  const zf::S s439 = r37(rt, K[1], a0, b0);
  res438 = s439;
  rt.keep(k437, res438);
  return res438;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k440(-24);
  k440.add(a0);
  k440.add(b0);
  zf::S res441;
  if (rt.look(k440, res441)) return res441;
  const zf::S s443 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p449 = zf::Path::cat(a0, K[2]);
  zf::S s442;
  {
    zf::Acc acc447(st);
    for (zf::Arcs it444(st, s443); it444.next();) {
      rt.tick();
      const zf::Label h445 = it444.label;
      const zf::S t446 = it444.target;
      const zf::S s450 = r22(rt, p449, t446);
      const zf::S r448 = s450;
      acc447.add(r448);
    }
    s442 = acc447.done();
  }
  const zf::S s452 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s451;
  {
    zf::Acc acc456(st);
    for (zf::Arcs it453(st, s452); it453.next();) {
      rt.tick();
      const zf::Label h454 = it453.label;
      const zf::S t455 = it453.target;
      const zf::Path hp458 = zf::Path::one(h454);
      const zf::Path p459 = zf::Path::cat(a0, hp458);
      const zf::S s460 = r38(rt, p459, t455);
      const zf::S r457 = s460;
      acc456.add(r457);
    }
    s451 = acc456.done();
  }
  res441 = zf::mat(st, zf::uni(zf::base(s442), zf::base(s451)));
  rt.keep(k440, res441);
  return res441;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k461(-25);
  k461.add(a0);
  k461.add(b0);
  zf::S res462;
  if (rt.look(k461, res462)) return res462;
  const zf::S s463 = r39(rt, K[1], a0, b0);
  res462 = s463;
  rt.keep(k461, res462);
  return res462;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k464(-26);
  k464.add(a0);
  k464.add(b0);
  zf::S res465;
  if (rt.look(k464, res465)) return res465;
  const zf::S s467 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p473 = zf::Path::cat(a0, K[2]);
  zf::S s466;
  {
    zf::Acc acc471(st);
    for (zf::Arcs it468(st, s467); it468.next();) {
      rt.tick();
      const zf::Label h469 = it468.label;
      const zf::S t470 = it468.target;
      const zf::S s474 = r24(rt, p473, t470);
      const zf::S r472 = s474;
      acc471.add(r472);
    }
    s466 = acc471.done();
  }
  const zf::S s476 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s475;
  {
    zf::Acc acc480(st);
    for (zf::Arcs it477(st, s476); it477.next();) {
      rt.tick();
      const zf::Label h478 = it477.label;
      const zf::S t479 = it477.target;
      const zf::Path hp482 = zf::Path::one(h478);
      const zf::Path p483 = zf::Path::cat(a0, hp482);
      const zf::S s484 = r40(rt, p483, t479);
      const zf::S r481 = s484;
      acc480.add(r481);
    }
    s475 = acc480.done();
  }
  res465 = zf::mat(st, zf::uni(zf::base(s466), zf::base(s475)));
  rt.keep(k464, res465);
  return res465;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k485(-27);
  k485.add(a0);
  k485.add(b0);
  zf::S res486;
  if (rt.look(k485, res486)) return res486;
  const zf::S s487 = r41(rt, K[1], a0, b0);
  res486 = s487;
  rt.keep(k485, res486);
  return res486;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k488(-28);
  k488.add(a0);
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
      const zf::S s498 = r26(rt, p497, t494);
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
      const zf::S s508 = r42(rt, p507, t503);
      const zf::S r505 = s508;
      acc504.add(r505);
    }
    s499 = acc504.done();
  }
  res489 = zf::mat(st, zf::uni(zf::base(s490), zf::base(s499)));
  rt.keep(k488, res489);
  return res489;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k509(-29);
  k509.add(a0);
  k509.add(b0);
  zf::S res510;
  if (rt.look(k509, res510)) return res510;
  const zf::S s511 = r43(rt, K[1], a0, b0);
  res510 = s511;
  rt.keep(k509, res510);
  return res510;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k512(-30);
  k512.add(a0);
  k512.add(b0);
  zf::S res513;
  if (rt.look(k512, res513)) return res513;
  const zf::S s515 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p521 = zf::Path::cat(a0, K[2]);
  zf::S s514;
  {
    zf::Acc acc519(st);
    for (zf::Arcs it516(st, s515); it516.next();) {
      rt.tick();
      const zf::Label h517 = it516.label;
      const zf::S t518 = it516.target;
      const zf::S s522 = r28(rt, p521, t518);
      const zf::S r520 = s522;
      acc519.add(r520);
    }
    s514 = acc519.done();
  }
  const zf::S s524 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s523;
  {
    zf::Acc acc528(st);
    for (zf::Arcs it525(st, s524); it525.next();) {
      rt.tick();
      const zf::Label h526 = it525.label;
      const zf::S t527 = it525.target;
      const zf::Path hp530 = zf::Path::one(h526);
      const zf::Path p531 = zf::Path::cat(a0, hp530);
      const zf::S s532 = r44(rt, p531, t527);
      const zf::S r529 = s532;
      acc528.add(r529);
    }
    s523 = acc528.done();
  }
  res513 = zf::mat(st, zf::uni(zf::base(s514), zf::base(s523)));
  rt.keep(k512, res513);
  return res513;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k533(-31);
  k533.add(a0);
  k533.add(a1);
  k533.add(b0);
  zf::S res534;
  if (rt.look(k533, res534)) return res534;
  const zf::S s535 = r32(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::S s536 = st.unwrap(s535, a1);
  const zf::S s537 = r45(rt, K[1], a0, s536, b0);
  res534 = s537;
  rt.keep(k533, res534);
  return res534;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k538(-32);
  k538.add(a0);
  k538.add(a1);
  k538.add(b0);
  zf::S res539;
  if (rt.look(k538, res539)) return res539;
  const zf::S s541 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p547 = zf::Path::cat(a0, K[2]);
  zf::S s540;
  {
    zf::Acc acc545(st);
    for (zf::Arcs it542(st, s541); it542.next();) {
      rt.tick();
      const zf::Label h543 = it542.label;
      const zf::S t544 = it542.target;
      const zf::S s548 = r30(rt, p547, a1, t544);
      const zf::S r546 = s548;
      acc545.add(r546);
    }
    s540 = acc545.done();
  }
  const zf::S s550 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s549;
  {
    zf::Acc acc554(st);
    for (zf::Arcs it551(st, s550); it551.next();) {
      rt.tick();
      const zf::Label h552 = it551.label;
      const zf::S t553 = it551.target;
      const zf::Path hp556 = zf::Path::one(h552);
      const zf::Path p557 = zf::Path::cat(a0, hp556);
      const zf::S s558 = r46(rt, p557, a1, t553);
      const zf::S r555 = s558;
      acc554.add(r555);
    }
    s549 = acc554.done();
  }
  res539 = zf::mat(st, zf::uni(zf::base(s540), zf::base(s549)));
  rt.keep(k538, res539);
  return res539;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k559(-33);
  k559.add(a0);
  k559.add(b0);
  zf::S res560;
  if (rt.look(k559, res560)) return res560;
  const zf::S s562 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p568 = zf::Path::cat(a0, K[2]);
  zf::S s561;
  {
    zf::Acc acc566(st);
    for (zf::Arcs it563(st, s562); it563.next();) {
      rt.tick();
      const zf::Label h564 = it563.label;
      const zf::S t565 = it563.target;
      const zf::S s569 = r47(rt, p568, t565);
      const zf::S r567 = s569;
      acc566.add(r567);
    }
    s561 = acc566.done();
  }
  const zf::S s571 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s570;
  {
    zf::Acc acc575(st);
    for (zf::Arcs it572(st, s571); it572.next();) {
      rt.tick();
      const zf::Label h573 = it572.label;
      const zf::S t574 = it572.target;
      const zf::Path hp577 = zf::Path::one(h573);
      const zf::Path p578 = zf::Path::cat(a0, hp577);
      const zf::S s579 = r48(rt, p578, t574);
      const zf::S r576 = s579;
      acc575.add(r576);
    }
    s570 = acc575.done();
  }
  res560 = zf::mat(st, zf::uni(zf::base(s561), zf::base(s570)));
  rt.keep(k559, res560);
  return res560;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k580(-34);
  k580.add(a0);
  k580.add(b0);
  k580.add(b1);
  zf::S res581;
  if (rt.look(k580, res581)) return res581;
  const zf::S s582 = zf::mat(st, zf::single(st, a0));
  const zf::S s583 = st.unwrap(b1, K[4]);
  const zf::S s584 = st.unwrap(b1, K[5]);
  const zf::S s585 = st.unwrap(b1, K[6]);
  const zf::S s586 = st.unwrap(b1, K[3]);
  const zf::S s587 = zf::mat(st, zf::cat(zf::base(s586), s583));
  res581 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s582), zf::single(st, K[3])), zf::mat(st, zf::cat(zf::cat(zf::base(s583), s584), s585)))), zf::mat(st, zf::cat(zf::inter(zf::base(s582), zf::single(st, K[4])), zf::mat(st, zf::cat(zf::cat(zf::base(s586), s584), s585)))), zf::mat(st, zf::cat(zf::inter(zf::base(s582), zf::single(st, K[5])), zf::mat(st, zf::cat(zf::base(s587), s585)))), zf::mat(st, zf::cat(zf::inter(zf::base(s582), zf::single(st, K[6])), zf::mat(st, zf::cat(zf::base(s587), s584))))}));
  rt.keep(k580, res581);
  return res581;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k588(-35);
  k588.add(a0);
  k588.add(b0);
  k588.add(b1);
  zf::S res589;
  if (rt.look(k588, res589)) return res589;
  const zf::S s591 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p597 = zf::Path::cat(a0, K[2]);
  zf::S s590;
  {
    zf::Acc acc595(st);
    for (zf::Arcs it592(st, s591); it592.next();) {
      rt.tick();
      const zf::Label h593 = it592.label;
      const zf::S t594 = it592.target;
      const zf::S s598 = r33(rt, p597, t594, b1);
      const zf::S r596 = s598;
      acc595.add(r596);
    }
    s590 = acc595.done();
  }
  const zf::S s600 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s599;
  {
    zf::Acc acc604(st);
    for (zf::Arcs it601(st, s600); it601.next();) {
      rt.tick();
      const zf::Label h602 = it601.label;
      const zf::S t603 = it601.target;
      const zf::Path hp606 = zf::Path::one(h602);
      const zf::Path p607 = zf::Path::cat(a0, hp606);
      const zf::S s608 = r49(rt, p607, t603, b1);
      const zf::S r605 = s608;
      acc604.add(r605);
    }
    s599 = acc604.done();
  }
  res589 = zf::mat(st, zf::uni(zf::base(s590), zf::base(s599)));
  rt.keep(k588, res589);
  return res589;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k609(-36);
  k609.add(a0);
  k609.add(a1);
  k609.add(b0);
  zf::S res610;
  if (rt.look(k609, res610)) return res610;
  const zf::S s612 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p618 = zf::Path::cat(a0, K[2]);
  zf::S s611;
  {
    zf::Acc acc616(st);
    for (zf::Arcs it613(st, s612); it613.next();) {
      rt.tick();
      const zf::Label h614 = it613.label;
      const zf::S t615 = it613.target;
      const zf::S s619 = r18(rt, p618, a1, t615);
      const zf::S r617 = s619;
      acc616.add(r617);
    }
    s611 = acc616.done();
  }
  res610 = s611;
  rt.keep(k609, res610);
  return res610;
}
static zf::S r36(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k620(-37);
  k620.add(b0);
  zf::S res621;
  if (rt.look(k620, res621)) return res621;
  const zf::S s623 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s622;
  {
    zf::Acc acc627(st);
    for (zf::Arcs it624(st, s623); it624.next();) {
      rt.tick();
      const zf::Label h625 = it624.label;
      const zf::S t626 = it624.target;
      const zf::S r628 = t626;
      acc627.add(r628);
    }
    s622 = acc627.done();
  }
  res621 = s622;
  rt.keep(k620, res621);
  return res621;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k629(-38);
  k629.add(a0);
  k629.add(a1);
  k629.add(b0);
  zf::S res630;
  if (rt.look(k629, res630)) return res630;
  const zf::S s632 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p638 = zf::Path::cat(a0, K[2]);
  zf::S s631;
  {
    zf::Acc acc636(st);
    for (zf::Arcs it633(st, s632); it633.next();) {
      rt.tick();
      const zf::Label h634 = it633.label;
      const zf::S t635 = it633.target;
      const zf::S s639 = r50(rt, p638, a1, t635);
      const zf::S r637 = s639;
      acc636.add(r637);
    }
    s631 = acc636.done();
  }
  const zf::S s641 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s640;
  {
    zf::Acc acc645(st);
    for (zf::Arcs it642(st, s641); it642.next();) {
      rt.tick();
      const zf::Label h643 = it642.label;
      const zf::S t644 = it642.target;
      const zf::Path hp647 = zf::Path::one(h643);
      const zf::Path p648 = zf::Path::cat(a0, hp647);
      const zf::S s649 = r51(rt, p648, a1, t644);
      const zf::S r646 = s649;
      acc645.add(r646);
    }
    s640 = acc645.done();
  }
  res630 = zf::mat(st, zf::uni(zf::base(s631), zf::base(s640)));
  rt.keep(k629, res630);
  return res630;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k650(-39);
  k650.add(a0);
  k650.add(b0);
  zf::S res651;
  if (rt.look(k650, res651)) return res651;
  const zf::S s653 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p659 = zf::Path::cat(a0, K[2]);
  zf::S s652;
  {
    zf::Acc acc657(st);
    for (zf::Arcs it654(st, s653); it654.next();) {
      rt.tick();
      const zf::Label h655 = it654.label;
      const zf::S t656 = it654.target;
      const zf::S s660 = r22(rt, p659, t656);
      const zf::S r658 = s660;
      acc657.add(r658);
    }
    s652 = acc657.done();
  }
  res651 = s652;
  rt.keep(k650, res651);
  return res651;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k661(-40);
  k661.add(a0);
  k661.add(a1);
  k661.add(b0);
  zf::S res662;
  if (rt.look(k661, res662)) return res662;
  const zf::S s664 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p670 = zf::Path::cat(a0, K[2]);
  zf::S s663;
  {
    zf::Acc acc668(st);
    for (zf::Arcs it665(st, s664); it665.next();) {
      rt.tick();
      const zf::Label h666 = it665.label;
      const zf::S t667 = it665.target;
      const zf::S s671 = r52(rt, p670, a1, t667);
      const zf::S r669 = s671;
      acc668.add(r669);
    }
    s663 = acc668.done();
  }
  const zf::S s673 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s672;
  {
    zf::Acc acc677(st);
    for (zf::Arcs it674(st, s673); it674.next();) {
      rt.tick();
      const zf::Label h675 = it674.label;
      const zf::S t676 = it674.target;
      const zf::Path hp679 = zf::Path::one(h675);
      const zf::Path p680 = zf::Path::cat(a0, hp679);
      const zf::S s681 = r53(rt, p680, a1, t676);
      const zf::S r678 = s681;
      acc677.add(r678);
    }
    s672 = acc677.done();
  }
  res662 = zf::mat(st, zf::uni(zf::base(s663), zf::base(s672)));
  rt.keep(k661, res662);
  return res662;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k682(-41);
  k682.add(a0);
  k682.add(b0);
  zf::S res683;
  if (rt.look(k682, res683)) return res683;
  const zf::S s685 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p691 = zf::Path::cat(a0, K[2]);
  zf::S s684;
  {
    zf::Acc acc689(st);
    for (zf::Arcs it686(st, s685); it686.next();) {
      rt.tick();
      const zf::Label h687 = it686.label;
      const zf::S t688 = it686.target;
      const zf::S s692 = r24(rt, p691, t688);
      const zf::S r690 = s692;
      acc689.add(r690);
    }
    s684 = acc689.done();
  }
  res683 = s684;
  rt.keep(k682, res683);
  return res683;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k693(-42);
  k693.add(a0);
  k693.add(a1);
  k693.add(b0);
  zf::S res694;
  if (rt.look(k693, res694)) return res694;
  const zf::S s696 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p702 = zf::Path::cat(a0, K[2]);
  zf::S s695;
  {
    zf::Acc acc700(st);
    for (zf::Arcs it697(st, s696); it697.next();) {
      rt.tick();
      const zf::Label h698 = it697.label;
      const zf::S t699 = it697.target;
      const zf::S s703 = r54(rt, p702, a1, t699);
      const zf::S r701 = s703;
      acc700.add(r701);
    }
    s695 = acc700.done();
  }
  const zf::S s705 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s704;
  {
    zf::Acc acc709(st);
    for (zf::Arcs it706(st, s705); it706.next();) {
      rt.tick();
      const zf::Label h707 = it706.label;
      const zf::S t708 = it706.target;
      const zf::Path hp711 = zf::Path::one(h707);
      const zf::Path p712 = zf::Path::cat(a0, hp711);
      const zf::S s713 = r55(rt, p712, a1, t708);
      const zf::S r710 = s713;
      acc709.add(r710);
    }
    s704 = acc709.done();
  }
  res694 = zf::mat(st, zf::uni(zf::base(s695), zf::base(s704)));
  rt.keep(k693, res694);
  return res694;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k714(-43);
  k714.add(a0);
  k714.add(b0);
  zf::S res715;
  if (rt.look(k714, res715)) return res715;
  const zf::S s717 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p723 = zf::Path::cat(a0, K[2]);
  zf::S s716;
  {
    zf::Acc acc721(st);
    for (zf::Arcs it718(st, s717); it718.next();) {
      rt.tick();
      const zf::Label h719 = it718.label;
      const zf::S t720 = it718.target;
      const zf::S s724 = r26(rt, p723, t720);
      const zf::S r722 = s724;
      acc721.add(r722);
    }
    s716 = acc721.done();
  }
  res715 = s716;
  rt.keep(k714, res715);
  return res715;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k725(-44);
  k725.add(a0);
  k725.add(a1);
  k725.add(b0);
  zf::S res726;
  if (rt.look(k725, res726)) return res726;
  const zf::S s728 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p734 = zf::Path::cat(a0, K[2]);
  zf::S s727;
  {
    zf::Acc acc732(st);
    for (zf::Arcs it729(st, s728); it729.next();) {
      rt.tick();
      const zf::Label h730 = it729.label;
      const zf::S t731 = it729.target;
      const zf::S s735 = r56(rt, p734, a1, t731);
      const zf::S r733 = s735;
      acc732.add(r733);
    }
    s727 = acc732.done();
  }
  const zf::S s737 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s736;
  {
    zf::Acc acc741(st);
    for (zf::Arcs it738(st, s737); it738.next();) {
      rt.tick();
      const zf::Label h739 = it738.label;
      const zf::S t740 = it738.target;
      const zf::Path hp743 = zf::Path::one(h739);
      const zf::Path p744 = zf::Path::cat(a0, hp743);
      const zf::S s745 = r57(rt, p744, a1, t740);
      const zf::S r742 = s745;
      acc741.add(r742);
    }
    s736 = acc741.done();
  }
  res726 = zf::mat(st, zf::uni(zf::base(s727), zf::base(s736)));
  rt.keep(k725, res726);
  return res726;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k746(-45);
  k746.add(a0);
  k746.add(b0);
  zf::S res747;
  if (rt.look(k746, res747)) return res747;
  const zf::S s749 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p755 = zf::Path::cat(a0, K[2]);
  zf::S s748;
  {
    zf::Acc acc753(st);
    for (zf::Arcs it750(st, s749); it750.next();) {
      rt.tick();
      const zf::Label h751 = it750.label;
      const zf::S t752 = it750.target;
      const zf::S s756 = r28(rt, p755, t752);
      const zf::S r754 = s756;
      acc753.add(r754);
    }
    s748 = acc753.done();
  }
  res747 = s748;
  rt.keep(k746, res747);
  return res747;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k757(-46);
  k757.add(a0);
  k757.add(a1);
  k757.add(b0);
  k757.add(b1);
  zf::S res758;
  if (rt.look(k757, res758)) return res758;
  const zf::S s760 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p766 = zf::Path::cat(a0, K[2]);
  zf::S s759;
  {
    zf::Acc acc764(st);
    for (zf::Arcs it761(st, s760); it761.next();) {
      rt.tick();
      const zf::Label h762 = it761.label;
      const zf::S t763 = it761.target;
      const zf::S s767 = r58(rt, p766, a1, t763, b1);
      const zf::S r765 = s767;
      acc764.add(r765);
    }
    s759 = acc764.done();
  }
  const zf::S s769 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s768;
  {
    zf::Acc acc773(st);
    for (zf::Arcs it770(st, s769); it770.next();) {
      rt.tick();
      const zf::Label h771 = it770.label;
      const zf::S t772 = it770.target;
      const zf::Path hp775 = zf::Path::one(h771);
      const zf::Path p776 = zf::Path::cat(a0, hp775);
      const zf::S s777 = r59(rt, p776, a1, t772, b1);
      const zf::S r774 = s777;
      acc773.add(r774);
    }
    s768 = acc773.done();
  }
  res758 = zf::mat(st, zf::uni(zf::base(s759), zf::base(s768)));
  rt.keep(k757, res758);
  return res758;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k778(-47);
  k778.add(a0);
  k778.add(a1);
  k778.add(b0);
  zf::S res779;
  if (rt.look(k778, res779)) return res779;
  const zf::S s781 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p787 = zf::Path::cat(a0, K[2]);
  zf::S s780;
  {
    zf::Acc acc785(st);
    for (zf::Arcs it782(st, s781); it782.next();) {
      rt.tick();
      const zf::Label h783 = it782.label;
      const zf::S t784 = it782.target;
      const zf::S s788 = r30(rt, p787, a1, t784);
      const zf::S r786 = s788;
      acc785.add(r786);
    }
    s780 = acc785.done();
  }
  res779 = s780;
  rt.keep(k778, res779);
  return res779;
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k789(-48);
  k789.add(a0);
  k789.add(b0);
  zf::S res790;
  if (rt.look(k789, res790)) return res790;
  const zf::S s791 = r60(rt, K[1], a0, b0);
  res790 = s791;
  rt.keep(k789, res790);
  return res790;
}
static zf::S r48(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k792(-49);
  k792.add(a0);
  k792.add(b0);
  zf::S res793;
  if (rt.look(k792, res793)) return res793;
  const zf::S s795 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p801 = zf::Path::cat(a0, K[2]);
  zf::S s794;
  {
    zf::Acc acc799(st);
    for (zf::Arcs it796(st, s795); it796.next();) {
      rt.tick();
      const zf::Label h797 = it796.label;
      const zf::S t798 = it796.target;
      const zf::S s802 = r47(rt, p801, t798);
      const zf::S r800 = s802;
      acc799.add(r800);
    }
    s794 = acc799.done();
  }
  const zf::S s804 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s803;
  {
    zf::Acc acc808(st);
    for (zf::Arcs it805(st, s804); it805.next();) {
      rt.tick();
      const zf::Label h806 = it805.label;
      const zf::S t807 = it805.target;
      const zf::Path hp810 = zf::Path::one(h806);
      const zf::Path p811 = zf::Path::cat(a0, hp810);
      const zf::S s812 = r61(rt, p811, t807);
      const zf::S r809 = s812;
      acc808.add(r809);
    }
    s803 = acc808.done();
  }
  res793 = zf::mat(st, zf::uni(zf::base(s794), zf::base(s803)));
  rt.keep(k792, res793);
  return res793;
}
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k813(-50);
  k813.add(a0);
  k813.add(b0);
  k813.add(b1);
  zf::S res814;
  if (rt.look(k813, res814)) return res814;
  const zf::S s816 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p822 = zf::Path::cat(a0, K[2]);
  zf::S s815;
  {
    zf::Acc acc820(st);
    for (zf::Arcs it817(st, s816); it817.next();) {
      rt.tick();
      const zf::Label h818 = it817.label;
      const zf::S t819 = it817.target;
      const zf::S s823 = r33(rt, p822, t819, b1);
      const zf::S r821 = s823;
      acc820.add(r821);
    }
    s815 = acc820.done();
  }
  res814 = s815;
  rt.keep(k813, res814);
  return res814;
}
static zf::S r50(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k824(-51);
  k824.add(a0);
  k824.add(a1);
  k824.add(b0);
  zf::S res825;
  if (rt.look(k824, res825)) return res825;
  const zf::S s826 = r62(rt, K[1], a1, a0, b0);
  res825 = s826;
  rt.keep(k824, res825);
  return res825;
}
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k827(-52);
  k827.add(a0);
  k827.add(a1);
  k827.add(b0);
  zf::S res828;
  if (rt.look(k827, res828)) return res828;
  const zf::S s830 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p836 = zf::Path::cat(a0, K[2]);
  zf::S s829;
  {
    zf::Acc acc834(st);
    for (zf::Arcs it831(st, s830); it831.next();) {
      rt.tick();
      const zf::Label h832 = it831.label;
      const zf::S t833 = it831.target;
      const zf::S s837 = r50(rt, p836, a1, t833);
      const zf::S r835 = s837;
      acc834.add(r835);
    }
    s829 = acc834.done();
  }
  const zf::S s839 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s838;
  {
    zf::Acc acc843(st);
    for (zf::Arcs it840(st, s839); it840.next();) {
      rt.tick();
      const zf::Label h841 = it840.label;
      const zf::S t842 = it840.target;
      const zf::Path hp845 = zf::Path::one(h841);
      const zf::Path p846 = zf::Path::cat(a0, hp845);
      const zf::S s847 = r63(rt, p846, a1, t842);
      const zf::S r844 = s847;
      acc843.add(r844);
    }
    s838 = acc843.done();
  }
  res828 = zf::mat(st, zf::uni(zf::base(s829), zf::base(s838)));
  rt.keep(k827, res828);
  return res828;
}
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k848(-53);
  k848.add(a0);
  k848.add(a1);
  k848.add(b0);
  zf::S res849;
  if (rt.look(k848, res849)) return res849;
  const zf::S s850 = r64(rt, K[1], a1, a0, b0);
  res849 = s850;
  rt.keep(k848, res849);
  return res849;
}
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k851(-54);
  k851.add(a0);
  k851.add(a1);
  k851.add(b0);
  zf::S res852;
  if (rt.look(k851, res852)) return res852;
  const zf::S s854 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p860 = zf::Path::cat(a0, K[2]);
  zf::S s853;
  {
    zf::Acc acc858(st);
    for (zf::Arcs it855(st, s854); it855.next();) {
      rt.tick();
      const zf::Label h856 = it855.label;
      const zf::S t857 = it855.target;
      const zf::S s861 = r52(rt, p860, a1, t857);
      const zf::S r859 = s861;
      acc858.add(r859);
    }
    s853 = acc858.done();
  }
  const zf::S s863 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s862;
  {
    zf::Acc acc867(st);
    for (zf::Arcs it864(st, s863); it864.next();) {
      rt.tick();
      const zf::Label h865 = it864.label;
      const zf::S t866 = it864.target;
      const zf::Path hp869 = zf::Path::one(h865);
      const zf::Path p870 = zf::Path::cat(a0, hp869);
      const zf::S s871 = r65(rt, p870, a1, t866);
      const zf::S r868 = s871;
      acc867.add(r868);
    }
    s862 = acc867.done();
  }
  res852 = zf::mat(st, zf::uni(zf::base(s853), zf::base(s862)));
  rt.keep(k851, res852);
  return res852;
}
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k872(-55);
  k872.add(a0);
  k872.add(a1);
  k872.add(b0);
  zf::S res873;
  if (rt.look(k872, res873)) return res873;
  const zf::S s874 = r66(rt, K[1], a1, a0, b0);
  res873 = s874;
  rt.keep(k872, res873);
  return res873;
}
static zf::S r55(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k875(-56);
  k875.add(a0);
  k875.add(a1);
  k875.add(b0);
  zf::S res876;
  if (rt.look(k875, res876)) return res876;
  const zf::S s878 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p884 = zf::Path::cat(a0, K[2]);
  zf::S s877;
  {
    zf::Acc acc882(st);
    for (zf::Arcs it879(st, s878); it879.next();) {
      rt.tick();
      const zf::Label h880 = it879.label;
      const zf::S t881 = it879.target;
      const zf::S s885 = r54(rt, p884, a1, t881);
      const zf::S r883 = s885;
      acc882.add(r883);
    }
    s877 = acc882.done();
  }
  const zf::S s887 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s886;
  {
    zf::Acc acc891(st);
    for (zf::Arcs it888(st, s887); it888.next();) {
      rt.tick();
      const zf::Label h889 = it888.label;
      const zf::S t890 = it888.target;
      const zf::Path hp893 = zf::Path::one(h889);
      const zf::Path p894 = zf::Path::cat(a0, hp893);
      const zf::S s895 = r67(rt, p894, a1, t890);
      const zf::S r892 = s895;
      acc891.add(r892);
    }
    s886 = acc891.done();
  }
  res876 = zf::mat(st, zf::uni(zf::base(s877), zf::base(s886)));
  rt.keep(k875, res876);
  return res876;
}
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k896(-57);
  k896.add(a0);
  k896.add(a1);
  k896.add(b0);
  zf::S res897;
  if (rt.look(k896, res897)) return res897;
  const zf::S s898 = r68(rt, K[1], a0, a1, b0);
  res897 = s898;
  rt.keep(k896, res897);
  return res897;
}
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k899(-58);
  k899.add(a0);
  k899.add(a1);
  k899.add(b0);
  zf::S res900;
  if (rt.look(k899, res900)) return res900;
  const zf::S s902 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p908 = zf::Path::cat(a0, K[2]);
  zf::S s901;
  {
    zf::Acc acc906(st);
    for (zf::Arcs it903(st, s902); it903.next();) {
      rt.tick();
      const zf::Label h904 = it903.label;
      const zf::S t905 = it903.target;
      const zf::S s909 = r56(rt, p908, a1, t905);
      const zf::S r907 = s909;
      acc906.add(r907);
    }
    s901 = acc906.done();
  }
  const zf::S s911 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s910;
  {
    zf::Acc acc915(st);
    for (zf::Arcs it912(st, s911); it912.next();) {
      rt.tick();
      const zf::Label h913 = it912.label;
      const zf::S t914 = it912.target;
      const zf::Path hp917 = zf::Path::one(h913);
      const zf::Path p918 = zf::Path::cat(a0, hp917);
      const zf::S s919 = r69(rt, p918, a1, t914);
      const zf::S r916 = s919;
      acc915.add(r916);
    }
    s910 = acc915.done();
  }
  res900 = zf::mat(st, zf::uni(zf::base(s901), zf::base(s910)));
  rt.keep(k899, res900);
  return res900;
}
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k920(-59);
  k920.add(a0);
  k920.add(a1);
  k920.add(b0);
  k920.add(b1);
  zf::S res921;
  if (rt.look(k920, res921)) return res921;
  const zf::S s922 = st.unwrap(b0, a1);
  res921 = zf::mat(st, zf::cat(zf::wrap(zf::base(s922), a0), b1));
  rt.keep(k920, res921);
  return res921;
}
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k923(-60);
  k923.add(a0);
  k923.add(a1);
  k923.add(b0);
  k923.add(b1);
  zf::S res924;
  if (rt.look(k923, res924)) return res924;
  const zf::S s926 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p932 = zf::Path::cat(a0, K[2]);
  zf::S s925;
  {
    zf::Acc acc930(st);
    for (zf::Arcs it927(st, s926); it927.next();) {
      rt.tick();
      const zf::Label h928 = it927.label;
      const zf::S t929 = it927.target;
      const zf::S s933 = r58(rt, p932, a1, t929, b1);
      const zf::S r931 = s933;
      acc930.add(r931);
    }
    s925 = acc930.done();
  }
  const zf::S s935 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s934;
  {
    zf::Acc acc939(st);
    for (zf::Arcs it936(st, s935); it936.next();) {
      rt.tick();
      const zf::Label h937 = it936.label;
      const zf::S t938 = it936.target;
      const zf::Path hp941 = zf::Path::one(h937);
      const zf::Path p942 = zf::Path::cat(a0, hp941);
      const zf::S s943 = r70(rt, p942, a1, t938, b1);
      const zf::S r940 = s943;
      acc939.add(r940);
    }
    s934 = acc939.done();
  }
  res924 = zf::mat(st, zf::uni(zf::base(s925), zf::base(s934)));
  rt.keep(k923, res924);
  return res924;
}
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k944(-61);
  k944.add(a0);
  k944.add(a1);
  k944.add(b0);
  zf::S res945;
  if (rt.look(k944, res945)) return res945;
  const zf::S s947 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p953 = zf::Path::cat(a0, K[2]);
  zf::S s946;
  {
    zf::Acc acc951(st);
    for (zf::Arcs it948(st, s947); it948.next();) {
      rt.tick();
      const zf::Label h949 = it948.label;
      const zf::S t950 = it948.target;
      const zf::S s954 = r71(rt, p953, a1, t950);
      const zf::S r952 = s954;
      acc951.add(r952);
    }
    s946 = acc951.done();
  }
  const zf::S s956 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s955;
  {
    zf::Acc acc960(st);
    for (zf::Arcs it957(st, s956); it957.next();) {
      rt.tick();
      const zf::Label h958 = it957.label;
      const zf::S t959 = it957.target;
      const zf::Path hp962 = zf::Path::one(h958);
      const zf::Path p963 = zf::Path::cat(a0, hp962);
      const zf::S s964 = r72(rt, p963, a1, t959);
      const zf::S r961 = s964;
      acc960.add(r961);
    }
    s955 = acc960.done();
  }
  res945 = zf::mat(st, zf::uni(zf::base(s946), zf::base(s955)));
  rt.keep(k944, res945);
  return res945;
}
static zf::S r61(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k965(-62);
  k965.add(a0);
  k965.add(b0);
  zf::S res966;
  if (rt.look(k965, res966)) return res966;
  const zf::S s968 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p974 = zf::Path::cat(a0, K[2]);
  zf::S s967;
  {
    zf::Acc acc972(st);
    for (zf::Arcs it969(st, s968); it969.next();) {
      rt.tick();
      const zf::Label h970 = it969.label;
      const zf::S t971 = it969.target;
      const zf::S s975 = r47(rt, p974, t971);
      const zf::S r973 = s975;
      acc972.add(r973);
    }
    s967 = acc972.done();
  }
  res966 = s967;
  rt.keep(k965, res966);
  return res966;
}
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k976(-63);
  k976.add(a0);
  k976.add(a1);
  k976.add(a2);
  k976.add(b0);
  zf::S res977;
  if (rt.look(k976, res977)) return res977;
  const zf::S s979 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p985 = zf::Path::cat(a0, K[2]);
  zf::S s978;
  {
    zf::Acc acc983(st);
    for (zf::Arcs it980(st, s979); it980.next();) {
      rt.tick();
      const zf::Label h981 = it980.label;
      const zf::S t982 = it980.target;
      const zf::S s986 = r73(rt, p985, a1, a2, t982);
      const zf::S r984 = s986;
      acc983.add(r984);
    }
    s978 = acc983.done();
  }
  const zf::S s988 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s987;
  {
    zf::Acc acc992(st);
    for (zf::Arcs it989(st, s988); it989.next();) {
      rt.tick();
      const zf::Label h990 = it989.label;
      const zf::S t991 = it989.target;
      const zf::Path hp994 = zf::Path::one(h990);
      const zf::Path p995 = zf::Path::cat(a0, hp994);
      const zf::S s996 = r74(rt, p995, a1, a2, t991);
      const zf::S r993 = s996;
      acc992.add(r993);
    }
    s987 = acc992.done();
  }
  res977 = zf::mat(st, zf::uni(zf::base(s978), zf::base(s987)));
  rt.keep(k976, res977);
  return res977;
}
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k997(-64);
  k997.add(a0);
  k997.add(a1);
  k997.add(b0);
  zf::S res998;
  if (rt.look(k997, res998)) return res998;
  const zf::S s1000 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1006 = zf::Path::cat(a0, K[2]);
  zf::S s999;
  {
    zf::Acc acc1004(st);
    for (zf::Arcs it1001(st, s1000); it1001.next();) {
      rt.tick();
      const zf::Label h1002 = it1001.label;
      const zf::S t1003 = it1001.target;
      const zf::S s1007 = r50(rt, p1006, a1, t1003);
      const zf::S r1005 = s1007;
      acc1004.add(r1005);
    }
    s999 = acc1004.done();
  }
  res998 = s999;
  rt.keep(k997, res998);
  return res998;
}
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1008(-65);
  k1008.add(a0);
  k1008.add(a1);
  k1008.add(a2);
  k1008.add(b0);
  zf::S res1009;
  if (rt.look(k1008, res1009)) return res1009;
  const zf::S s1011 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1017 = zf::Path::cat(a0, K[2]);
  zf::S s1010;
  {
    zf::Acc acc1015(st);
    for (zf::Arcs it1012(st, s1011); it1012.next();) {
      rt.tick();
      const zf::Label h1013 = it1012.label;
      const zf::S t1014 = it1012.target;
      const zf::S s1018 = r75(rt, p1017, a1, a2, t1014);
      const zf::S r1016 = s1018;
      acc1015.add(r1016);
    }
    s1010 = acc1015.done();
  }
  const zf::S s1020 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1019;
  {
    zf::Acc acc1024(st);
    for (zf::Arcs it1021(st, s1020); it1021.next();) {
      rt.tick();
      const zf::Label h1022 = it1021.label;
      const zf::S t1023 = it1021.target;
      const zf::Path hp1026 = zf::Path::one(h1022);
      const zf::Path p1027 = zf::Path::cat(a0, hp1026);
      const zf::S s1028 = r76(rt, p1027, a1, a2, t1023);
      const zf::S r1025 = s1028;
      acc1024.add(r1025);
    }
    s1019 = acc1024.done();
  }
  res1009 = zf::mat(st, zf::uni(zf::base(s1010), zf::base(s1019)));
  rt.keep(k1008, res1009);
  return res1009;
}
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1029(-66);
  k1029.add(a0);
  k1029.add(a1);
  k1029.add(b0);
  zf::S res1030;
  if (rt.look(k1029, res1030)) return res1030;
  const zf::S s1032 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1038 = zf::Path::cat(a0, K[2]);
  zf::S s1031;
  {
    zf::Acc acc1036(st);
    for (zf::Arcs it1033(st, s1032); it1033.next();) {
      rt.tick();
      const zf::Label h1034 = it1033.label;
      const zf::S t1035 = it1033.target;
      const zf::S s1039 = r52(rt, p1038, a1, t1035);
      const zf::S r1037 = s1039;
      acc1036.add(r1037);
    }
    s1031 = acc1036.done();
  }
  res1030 = s1031;
  rt.keep(k1029, res1030);
  return res1030;
}
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1040(-67);
  k1040.add(a0);
  k1040.add(a1);
  k1040.add(a2);
  k1040.add(b0);
  zf::S res1041;
  if (rt.look(k1040, res1041)) return res1041;
  const zf::S s1043 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1049 = zf::Path::cat(a0, K[2]);
  zf::S s1042;
  {
    zf::Acc acc1047(st);
    for (zf::Arcs it1044(st, s1043); it1044.next();) {
      rt.tick();
      const zf::Label h1045 = it1044.label;
      const zf::S t1046 = it1044.target;
      const zf::S s1050 = r77(rt, p1049, a1, a2, t1046);
      const zf::S r1048 = s1050;
      acc1047.add(r1048);
    }
    s1042 = acc1047.done();
  }
  const zf::S s1052 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1051;
  {
    zf::Acc acc1056(st);
    for (zf::Arcs it1053(st, s1052); it1053.next();) {
      rt.tick();
      const zf::Label h1054 = it1053.label;
      const zf::S t1055 = it1053.target;
      const zf::Path hp1058 = zf::Path::one(h1054);
      const zf::Path p1059 = zf::Path::cat(a0, hp1058);
      const zf::S s1060 = r78(rt, p1059, a1, a2, t1055);
      const zf::S r1057 = s1060;
      acc1056.add(r1057);
    }
    s1051 = acc1056.done();
  }
  res1041 = zf::mat(st, zf::uni(zf::base(s1042), zf::base(s1051)));
  rt.keep(k1040, res1041);
  return res1041;
}
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1061(-68);
  k1061.add(a0);
  k1061.add(a1);
  k1061.add(b0);
  zf::S res1062;
  if (rt.look(k1061, res1062)) return res1062;
  const zf::S s1064 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1070 = zf::Path::cat(a0, K[2]);
  zf::S s1063;
  {
    zf::Acc acc1068(st);
    for (zf::Arcs it1065(st, s1064); it1065.next();) {
      rt.tick();
      const zf::Label h1066 = it1065.label;
      const zf::S t1067 = it1065.target;
      const zf::S s1071 = r54(rt, p1070, a1, t1067);
      const zf::S r1069 = s1071;
      acc1068.add(r1069);
    }
    s1063 = acc1068.done();
  }
  res1062 = s1063;
  rt.keep(k1061, res1062);
  return res1062;
}
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1072(-69);
  k1072.add(a0);
  k1072.add(a1);
  k1072.add(a2);
  k1072.add(b0);
  zf::S res1073;
  if (rt.look(k1072, res1073)) return res1073;
  const zf::S s1075 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1081 = zf::Path::cat(a0, K[2]);
  zf::S s1074;
  {
    zf::Acc acc1079(st);
    for (zf::Arcs it1076(st, s1075); it1076.next();) {
      rt.tick();
      const zf::Label h1077 = it1076.label;
      const zf::S t1078 = it1076.target;
      const zf::S s1082 = r79(rt, p1081, a1, a2, t1078);
      const zf::S r1080 = s1082;
      acc1079.add(r1080);
    }
    s1074 = acc1079.done();
  }
  const zf::S s1084 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1083;
  {
    zf::Acc acc1088(st);
    for (zf::Arcs it1085(st, s1084); it1085.next();) {
      rt.tick();
      const zf::Label h1086 = it1085.label;
      const zf::S t1087 = it1085.target;
      const zf::Path hp1090 = zf::Path::one(h1086);
      const zf::Path p1091 = zf::Path::cat(a0, hp1090);
      const zf::S s1092 = r80(rt, p1091, a1, a2, t1087);
      const zf::S r1089 = s1092;
      acc1088.add(r1089);
    }
    s1083 = acc1088.done();
  }
  res1073 = zf::mat(st, zf::uni(zf::base(s1074), zf::base(s1083)));
  rt.keep(k1072, res1073);
  return res1073;
}
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1093(-70);
  k1093.add(a0);
  k1093.add(a1);
  k1093.add(b0);
  zf::S res1094;
  if (rt.look(k1093, res1094)) return res1094;
  const zf::S s1096 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1102 = zf::Path::cat(a0, K[2]);
  zf::S s1095;
  {
    zf::Acc acc1100(st);
    for (zf::Arcs it1097(st, s1096); it1097.next();) {
      rt.tick();
      const zf::Label h1098 = it1097.label;
      const zf::S t1099 = it1097.target;
      const zf::S s1103 = r56(rt, p1102, a1, t1099);
      const zf::S r1101 = s1103;
      acc1100.add(r1101);
    }
    s1095 = acc1100.done();
  }
  res1094 = s1095;
  rt.keep(k1093, res1094);
  return res1094;
}
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1104(-71);
  k1104.add(a0);
  k1104.add(a1);
  k1104.add(b0);
  k1104.add(b1);
  zf::S res1105;
  if (rt.look(k1104, res1105)) return res1105;
  const zf::S s1107 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1113 = zf::Path::cat(a0, K[2]);
  zf::S s1106;
  {
    zf::Acc acc1111(st);
    for (zf::Arcs it1108(st, s1107); it1108.next();) {
      rt.tick();
      const zf::Label h1109 = it1108.label;
      const zf::S t1110 = it1108.target;
      const zf::S s1114 = r58(rt, p1113, a1, t1110, b1);
      const zf::S r1112 = s1114;
      acc1111.add(r1112);
    }
    s1106 = acc1111.done();
  }
  res1105 = s1106;
  rt.keep(k1104, res1105);
  return res1105;
}
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1115(-72);
  k1115.add(a0);
  k1115.add(a1);
  k1115.add(b0);
  zf::S res1116;
  if (rt.look(k1115, res1116)) return res1116;
  const zf::S s1117 = r81(rt, K[1], b0);
  const zf::Path p1118 = zf::Path::cat(a1, a0);
  res1116 = zf::mat(st, zf::wrap(zf::uni(zf::raf(st, zf::base(L[5]), zf::base(s1117)), zf::base(b0)), p1118));
  rt.keep(k1115, res1116);
  return res1116;
}
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1119(-73);
  k1119.add(a0);
  k1119.add(a1);
  k1119.add(b0);
  zf::S res1120;
  if (rt.look(k1119, res1120)) return res1120;
  const zf::S s1122 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1128 = zf::Path::cat(a0, K[2]);
  zf::S s1121;
  {
    zf::Acc acc1126(st);
    for (zf::Arcs it1123(st, s1122); it1123.next();) {
      rt.tick();
      const zf::Label h1124 = it1123.label;
      const zf::S t1125 = it1123.target;
      const zf::S s1129 = r71(rt, p1128, a1, t1125);
      const zf::S r1127 = s1129;
      acc1126.add(r1127);
    }
    s1121 = acc1126.done();
  }
  const zf::S s1131 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1130;
  {
    zf::Acc acc1135(st);
    for (zf::Arcs it1132(st, s1131); it1132.next();) {
      rt.tick();
      const zf::Label h1133 = it1132.label;
      const zf::S t1134 = it1132.target;
      const zf::Path hp1137 = zf::Path::one(h1133);
      const zf::Path p1138 = zf::Path::cat(a0, hp1137);
      const zf::S s1139 = r82(rt, p1138, a1, t1134);
      const zf::S r1136 = s1139;
      acc1135.add(r1136);
    }
    s1130 = acc1135.done();
  }
  res1120 = zf::mat(st, zf::uni(zf::base(s1121), zf::base(s1130)));
  rt.keep(k1119, res1120);
  return res1120;
}
static zf::S r73(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1140(-74);
  k1140.add(a0);
  k1140.add(a1);
  k1140.add(a2);
  k1140.add(b0);
  zf::S res1141;
  if (rt.look(k1140, res1141)) return res1141;
  res1141 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[15])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k1140, res1141);
  return res1141;
}
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1142(-75);
  k1142.add(a0);
  k1142.add(a1);
  k1142.add(a2);
  k1142.add(b0);
  zf::S res1143;
  if (rt.look(k1142, res1143)) return res1143;
  const zf::S s1145 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1151 = zf::Path::cat(a0, K[2]);
  zf::S s1144;
  {
    zf::Acc acc1149(st);
    for (zf::Arcs it1146(st, s1145); it1146.next();) {
      rt.tick();
      const zf::Label h1147 = it1146.label;
      const zf::S t1148 = it1146.target;
      const zf::S s1152 = r73(rt, p1151, a1, a2, t1148);
      const zf::S r1150 = s1152;
      acc1149.add(r1150);
    }
    s1144 = acc1149.done();
  }
  const zf::S s1154 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1153;
  {
    zf::Acc acc1158(st);
    for (zf::Arcs it1155(st, s1154); it1155.next();) {
      rt.tick();
      const zf::Label h1156 = it1155.label;
      const zf::S t1157 = it1155.target;
      const zf::Path hp1160 = zf::Path::one(h1156);
      const zf::Path p1161 = zf::Path::cat(a0, hp1160);
      const zf::S s1162 = r83(rt, p1161, a1, a2, t1157);
      const zf::S r1159 = s1162;
      acc1158.add(r1159);
    }
    s1153 = acc1158.done();
  }
  res1143 = zf::mat(st, zf::uni(zf::base(s1144), zf::base(s1153)));
  rt.keep(k1142, res1143);
  return res1143;
}
static zf::S r75(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1163(-76);
  k1163.add(a0);
  k1163.add(a1);
  k1163.add(a2);
  k1163.add(b0);
  zf::S res1164;
  if (rt.look(k1163, res1164)) return res1164;
  res1164 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[16])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k1163, res1164);
  return res1164;
}
static zf::S r76(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1165(-77);
  k1165.add(a0);
  k1165.add(a1);
  k1165.add(a2);
  k1165.add(b0);
  zf::S res1166;
  if (rt.look(k1165, res1166)) return res1166;
  const zf::S s1168 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1174 = zf::Path::cat(a0, K[2]);
  zf::S s1167;
  {
    zf::Acc acc1172(st);
    for (zf::Arcs it1169(st, s1168); it1169.next();) {
      rt.tick();
      const zf::Label h1170 = it1169.label;
      const zf::S t1171 = it1169.target;
      const zf::S s1175 = r75(rt, p1174, a1, a2, t1171);
      const zf::S r1173 = s1175;
      acc1172.add(r1173);
    }
    s1167 = acc1172.done();
  }
  const zf::S s1177 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1176;
  {
    zf::Acc acc1181(st);
    for (zf::Arcs it1178(st, s1177); it1178.next();) {
      rt.tick();
      const zf::Label h1179 = it1178.label;
      const zf::S t1180 = it1178.target;
      const zf::Path hp1183 = zf::Path::one(h1179);
      const zf::Path p1184 = zf::Path::cat(a0, hp1183);
      const zf::S s1185 = r84(rt, p1184, a1, a2, t1180);
      const zf::S r1182 = s1185;
      acc1181.add(r1182);
    }
    s1176 = acc1181.done();
  }
  res1166 = zf::mat(st, zf::uni(zf::base(s1167), zf::base(s1176)));
  rt.keep(k1165, res1166);
  return res1166;
}
static zf::S r77(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1186(-78);
  k1186.add(a0);
  k1186.add(a1);
  k1186.add(a2);
  k1186.add(b0);
  zf::S res1187;
  if (rt.look(k1186, res1187)) return res1187;
  res1187 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[17])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k1186, res1187);
  return res1187;
}
static zf::S r78(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1188(-79);
  k1188.add(a0);
  k1188.add(a1);
  k1188.add(a2);
  k1188.add(b0);
  zf::S res1189;
  if (rt.look(k1188, res1189)) return res1189;
  const zf::S s1191 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1197 = zf::Path::cat(a0, K[2]);
  zf::S s1190;
  {
    zf::Acc acc1195(st);
    for (zf::Arcs it1192(st, s1191); it1192.next();) {
      rt.tick();
      const zf::Label h1193 = it1192.label;
      const zf::S t1194 = it1192.target;
      const zf::S s1198 = r77(rt, p1197, a1, a2, t1194);
      const zf::S r1196 = s1198;
      acc1195.add(r1196);
    }
    s1190 = acc1195.done();
  }
  const zf::S s1200 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1199;
  {
    zf::Acc acc1204(st);
    for (zf::Arcs it1201(st, s1200); it1201.next();) {
      rt.tick();
      const zf::Label h1202 = it1201.label;
      const zf::S t1203 = it1201.target;
      const zf::Path hp1206 = zf::Path::one(h1202);
      const zf::Path p1207 = zf::Path::cat(a0, hp1206);
      const zf::S s1208 = r85(rt, p1207, a1, a2, t1203);
      const zf::S r1205 = s1208;
      acc1204.add(r1205);
    }
    s1199 = acc1204.done();
  }
  res1189 = zf::mat(st, zf::uni(zf::base(s1190), zf::base(s1199)));
  rt.keep(k1188, res1189);
  return res1189;
}
static zf::S r79(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1209(-80);
  k1209.add(a0);
  k1209.add(a1);
  k1209.add(a2);
  k1209.add(b0);
  zf::S res1210;
  if (rt.look(k1209, res1210)) return res1210;
  res1210 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[18])), zf::mat(st, zf::wrap(zf::single(st, a2), K[3])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[5]))}));
  rt.keep(k1209, res1210);
  return res1210;
}
static zf::S r80(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1211(-81);
  k1211.add(a0);
  k1211.add(a1);
  k1211.add(a2);
  k1211.add(b0);
  zf::S res1212;
  if (rt.look(k1211, res1212)) return res1212;
  const zf::S s1214 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1220 = zf::Path::cat(a0, K[2]);
  zf::S s1213;
  {
    zf::Acc acc1218(st);
    for (zf::Arcs it1215(st, s1214); it1215.next();) {
      rt.tick();
      const zf::Label h1216 = it1215.label;
      const zf::S t1217 = it1215.target;
      const zf::S s1221 = r79(rt, p1220, a1, a2, t1217);
      const zf::S r1219 = s1221;
      acc1218.add(r1219);
    }
    s1213 = acc1218.done();
  }
  const zf::S s1223 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1222;
  {
    zf::Acc acc1227(st);
    for (zf::Arcs it1224(st, s1223); it1224.next();) {
      rt.tick();
      const zf::Label h1225 = it1224.label;
      const zf::S t1226 = it1224.target;
      const zf::Path hp1229 = zf::Path::one(h1225);
      const zf::Path p1230 = zf::Path::cat(a0, hp1229);
      const zf::S s1231 = r86(rt, p1230, a1, a2, t1226);
      const zf::S r1228 = s1231;
      acc1227.add(r1228);
    }
    s1222 = acc1227.done();
  }
  res1212 = zf::mat(st, zf::uni(zf::base(s1213), zf::base(s1222)));
  rt.keep(k1211, res1212);
  return res1212;
}
static zf::S r81(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1232(-82);
  k1232.add(a0);
  k1232.add(b0);
  zf::S res1233;
  if (rt.look(k1232, res1233)) return res1233;
  const zf::S s1235 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1241 = zf::Path::cat(a0, K[2]);
  zf::S s1234;
  {
    zf::Acc acc1239(st);
    for (zf::Arcs it1236(st, s1235); it1236.next();) {
      rt.tick();
      const zf::Label h1237 = it1236.label;
      const zf::S t1238 = it1236.target;
      const zf::S s1242 = r87(rt, p1241, t1238);
      const zf::S r1240 = s1242;
      acc1239.add(r1240);
    }
    s1234 = acc1239.done();
  }
  const zf::S s1244 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1243;
  {
    zf::Acc acc1248(st);
    for (zf::Arcs it1245(st, s1244); it1245.next();) {
      rt.tick();
      const zf::Label h1246 = it1245.label;
      const zf::S t1247 = it1245.target;
      const zf::Path hp1250 = zf::Path::one(h1246);
      const zf::Path p1251 = zf::Path::cat(a0, hp1250);
      const zf::S s1252 = r88(rt, p1251, t1247);
      const zf::S r1249 = s1252;
      acc1248.add(r1249);
    }
    s1243 = acc1248.done();
  }
  res1233 = zf::mat(st, zf::uni(zf::base(s1234), zf::base(s1243)));
  rt.keep(k1232, res1233);
  return res1233;
}
static zf::S r82(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1253(-83);
  k1253.add(a0);
  k1253.add(a1);
  k1253.add(b0);
  zf::S res1254;
  if (rt.look(k1253, res1254)) return res1254;
  const zf::S s1256 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1262 = zf::Path::cat(a0, K[2]);
  zf::S s1255;
  {
    zf::Acc acc1260(st);
    for (zf::Arcs it1257(st, s1256); it1257.next();) {
      rt.tick();
      const zf::Label h1258 = it1257.label;
      const zf::S t1259 = it1257.target;
      const zf::S s1263 = r71(rt, p1262, a1, t1259);
      const zf::S r1261 = s1263;
      acc1260.add(r1261);
    }
    s1255 = acc1260.done();
  }
  res1254 = s1255;
  rt.keep(k1253, res1254);
  return res1254;
}
static zf::S r83(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1264(-84);
  k1264.add(a0);
  k1264.add(a1);
  k1264.add(a2);
  k1264.add(b0);
  zf::S res1265;
  if (rt.look(k1264, res1265)) return res1265;
  const zf::S s1267 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1273 = zf::Path::cat(a0, K[2]);
  zf::S s1266;
  {
    zf::Acc acc1271(st);
    for (zf::Arcs it1268(st, s1267); it1268.next();) {
      rt.tick();
      const zf::Label h1269 = it1268.label;
      const zf::S t1270 = it1268.target;
      const zf::S s1274 = r73(rt, p1273, a1, a2, t1270);
      const zf::S r1272 = s1274;
      acc1271.add(r1272);
    }
    s1266 = acc1271.done();
  }
  res1265 = s1266;
  rt.keep(k1264, res1265);
  return res1265;
}
static zf::S r84(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1275(-85);
  k1275.add(a0);
  k1275.add(a1);
  k1275.add(a2);
  k1275.add(b0);
  zf::S res1276;
  if (rt.look(k1275, res1276)) return res1276;
  const zf::S s1278 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1284 = zf::Path::cat(a0, K[2]);
  zf::S s1277;
  {
    zf::Acc acc1282(st);
    for (zf::Arcs it1279(st, s1278); it1279.next();) {
      rt.tick();
      const zf::Label h1280 = it1279.label;
      const zf::S t1281 = it1279.target;
      const zf::S s1285 = r75(rt, p1284, a1, a2, t1281);
      const zf::S r1283 = s1285;
      acc1282.add(r1283);
    }
    s1277 = acc1282.done();
  }
  res1276 = s1277;
  rt.keep(k1275, res1276);
  return res1276;
}
static zf::S r85(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1286(-86);
  k1286.add(a0);
  k1286.add(a1);
  k1286.add(a2);
  k1286.add(b0);
  zf::S res1287;
  if (rt.look(k1286, res1287)) return res1287;
  const zf::S s1289 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1295 = zf::Path::cat(a0, K[2]);
  zf::S s1288;
  {
    zf::Acc acc1293(st);
    for (zf::Arcs it1290(st, s1289); it1290.next();) {
      rt.tick();
      const zf::Label h1291 = it1290.label;
      const zf::S t1292 = it1290.target;
      const zf::S s1296 = r77(rt, p1295, a1, a2, t1292);
      const zf::S r1294 = s1296;
      acc1293.add(r1294);
    }
    s1288 = acc1293.done();
  }
  res1287 = s1288;
  rt.keep(k1286, res1287);
  return res1287;
}
static zf::S r86(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1297(-87);
  k1297.add(a0);
  k1297.add(a1);
  k1297.add(a2);
  k1297.add(b0);
  zf::S res1298;
  if (rt.look(k1297, res1298)) return res1298;
  const zf::S s1300 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1306 = zf::Path::cat(a0, K[2]);
  zf::S s1299;
  {
    zf::Acc acc1304(st);
    for (zf::Arcs it1301(st, s1300); it1301.next();) {
      rt.tick();
      const zf::Label h1302 = it1301.label;
      const zf::S t1303 = it1301.target;
      const zf::S s1307 = r79(rt, p1306, a1, a2, t1303);
      const zf::S r1305 = s1307;
      acc1304.add(r1305);
    }
    s1299 = acc1304.done();
  }
  res1298 = s1299;
  rt.keep(k1297, res1298);
  return res1298;
}
static zf::S r87(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1308(-88);
  k1308.add(a0);
  k1308.add(b0);
  zf::S res1309;
  if (rt.look(k1308, res1309)) return res1309;
  res1309 = zf::mat(st, zf::single(st, a0));
  rt.keep(k1308, res1309);
  return res1309;
}
static zf::S r88(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1310(-89);
  k1310.add(a0);
  k1310.add(b0);
  zf::S res1311;
  if (rt.look(k1310, res1311)) return res1311;
  const zf::S s1313 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1319 = zf::Path::cat(a0, K[2]);
  zf::S s1312;
  {
    zf::Acc acc1317(st);
    for (zf::Arcs it1314(st, s1313); it1314.next();) {
      rt.tick();
      const zf::Label h1315 = it1314.label;
      const zf::S t1316 = it1314.target;
      const zf::S s1320 = r87(rt, p1319, t1316);
      const zf::S r1318 = s1320;
      acc1317.add(r1318);
    }
    s1312 = acc1317.done();
  }
  const zf::S s1322 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1321;
  {
    zf::Acc acc1326(st);
    for (zf::Arcs it1323(st, s1322); it1323.next();) {
      rt.tick();
      const zf::Label h1324 = it1323.label;
      const zf::S t1325 = it1323.target;
      const zf::Path hp1328 = zf::Path::one(h1324);
      const zf::Path p1329 = zf::Path::cat(a0, hp1328);
      const zf::S s1330 = r89(rt, p1329, t1325);
      const zf::S r1327 = s1330;
      acc1326.add(r1327);
    }
    s1321 = acc1326.done();
  }
  res1311 = zf::mat(st, zf::uni(zf::base(s1312), zf::base(s1321)));
  rt.keep(k1310, res1311);
  return res1311;
}
static zf::S r89(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1331(-90);
  k1331.add(a0);
  k1331.add(b0);
  zf::S res1332;
  if (rt.look(k1331, res1332)) return res1332;
  const zf::S s1334 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1340 = zf::Path::cat(a0, K[2]);
  zf::S s1333;
  {
    zf::Acc acc1338(st);
    for (zf::Arcs it1335(st, s1334); it1335.next();) {
      rt.tick();
      const zf::Label h1336 = it1335.label;
      const zf::S t1337 = it1335.target;
      const zf::S s1341 = r87(rt, p1340, t1337);
      const zf::S r1339 = s1341;
      acc1338.add(r1339);
    }
    s1333 = acc1338.done();
  }
  res1332 = s1333;
  rt.keep(k1331, res1332);
  return res1332;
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
  {"2ca242ac236790647a09", &p0::run, 19, 6, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
