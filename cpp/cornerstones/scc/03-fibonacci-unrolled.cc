// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 32d0bdca302e8c6d0a82
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.1.1"
//   K[1] = ""
//   K[2] = "0"
//   K[3] = "1"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r42(zf::Rt& rt, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r48(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r51(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r52(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r53(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r54(zf::Rt& rt, zf::S b0);
static zf::S r55(zf::Rt& rt, zf::S b0);
static zf::S r56(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r59(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r60(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r61(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r62(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r63(zf::Rt& rt, zf::S b0);
static zf::S r64(zf::Rt& rt, zf::S b0);
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r67(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r68(zf::Rt& rt, zf::S b0);
static zf::S r69(zf::Rt& rt, zf::S b0);
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r72(zf::Rt& rt, zf::S b0);
static zf::S r73(zf::Rt& rt, zf::S b0);
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r75(zf::Rt& rt, zf::S b0);
static zf::S r76(zf::Rt& rt, zf::S b0);
static zf::S r77(zf::Rt& rt, zf::S b0);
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
      const zf::S s16 = r4(rt, p15, t12);
      const zf::S r14 = s16;
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s18 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p24 = zf::Path::cat(a0, K[3]);
  zf::S s17;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s18); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      const zf::S s25 = r5(rt, p24, t21);
      const zf::S r23 = s25;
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
  zf::Key k26(-2);
  k26.add(a0);
  k26.add(b0);
  zf::S res27;
  if (rt.look(k26, res27)) return res27;
  const zf::S s29 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p35 = zf::Path::cat(a0, K[2]);
  zf::S s28;
  {
    zf::Acc acc33(st);
    for (zf::Arcs it30(st, s29); it30.next();) {
      rt.tick();
      const zf::Label h31 = it30.label;
      const zf::S t32 = it30.target;
      const zf::S s36 = r6(rt, p35, t32);
      const zf::S r34 = s36;
      acc33.add(r34);
    }
    s28 = acc33.done();
  }
  const zf::S s38 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p44 = zf::Path::cat(a0, K[3]);
  zf::S s37;
  {
    zf::Acc acc42(st);
    for (zf::Arcs it39(st, s38); it39.next();) {
      rt.tick();
      const zf::Label h40 = it39.label;
      const zf::S t41 = it39.target;
      const zf::S s45 = r7(rt, p44, t41);
      const zf::S r43 = s45;
      acc42.add(r43);
    }
    s37 = acc42.done();
  }
  res27 = zf::mat(st, zf::uni(zf::base(s28), zf::base(s37)));
  rt.keep(k26, res27);
  return res27;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k46(-3);
  k46.add(a0);
  k46.add(b0);
  zf::S res47;
  if (rt.look(k46, res47)) return res47;
  const zf::S s49 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p55 = zf::Path::cat(a0, K[2]);
  zf::S s48;
  {
    zf::Acc acc53(st);
    for (zf::Arcs it50(st, s49); it50.next();) {
      rt.tick();
      const zf::Label h51 = it50.label;
      const zf::S t52 = it50.target;
      const zf::S s56 = r8(rt, p55, t52);
      const zf::S r54 = s56;
      acc53.add(r54);
    }
    s48 = acc53.done();
  }
  const zf::S s58 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p64 = zf::Path::cat(a0, K[3]);
  zf::S s57;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, s58); it59.next();) {
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      const zf::S s65 = r9(rt, p64, t61);
      const zf::S r63 = s65;
      acc62.add(r63);
    }
    s57 = acc62.done();
  }
  res47 = zf::mat(st, zf::uni(zf::base(s48), zf::base(s57)));
  rt.keep(k46, res47);
  return res47;
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k66(-4);
  k66.add(b0);
  k66.add(b1);
  k66.add(b2);
  zf::S res67;
  if (rt.look(k66, res67)) return res67;
  const zf::S s68 = st.range(b2, 1, 2);
  const zf::S s69 = r10(rt, K[1], s68, b1, b0, b2);
  res67 = s69;
  rt.keep(k66, res67);
  return res67;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k70(-5);
  k70.add(a0);
  k70.add(b0);
  zf::S res71;
  if (rt.look(k70, res71)) return res71;
  const zf::S s73 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p79 = zf::Path::cat(a0, K[2]);
  zf::S s72;
  {
    zf::Acc acc77(st);
    for (zf::Arcs it74(st, s73); it74.next();) {
      rt.tick();
      const zf::Label h75 = it74.label;
      const zf::S t76 = it74.target;
      const zf::S s80 = r11(rt, p79, t76);
      const zf::S r78 = s80;
      acc77.add(r78);
    }
    s72 = acc77.done();
  }
  const zf::S s82 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p88 = zf::Path::cat(a0, K[3]);
  zf::S s81;
  {
    zf::Acc acc86(st);
    for (zf::Arcs it83(st, s82); it83.next();) {
      rt.tick();
      const zf::Label h84 = it83.label;
      const zf::S t85 = it83.target;
      const zf::S s89 = r12(rt, p88, t85);
      const zf::S r87 = s89;
      acc86.add(r87);
    }
    s81 = acc86.done();
  }
  res71 = zf::mat(st, zf::uni(zf::base(s72), zf::base(s81)));
  rt.keep(k70, res71);
  return res71;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k90(-6);
  k90.add(a0);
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
      const zf::S s100 = r11(rt, p99, t96);
      const zf::S r98 = s100;
      acc97.add(r98);
    }
    s92 = acc97.done();
  }
  const zf::S s102 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p108 = zf::Path::cat(a0, K[3]);
  zf::S s101;
  {
    zf::Acc acc106(st);
    for (zf::Arcs it103(st, s102); it103.next();) {
      rt.tick();
      const zf::Label h104 = it103.label;
      const zf::S t105 = it103.target;
      const zf::S s109 = r13(rt, p108, t105);
      const zf::S r107 = s109;
      acc106.add(r107);
    }
    s101 = acc106.done();
  }
  res91 = zf::mat(st, zf::uni(zf::base(s92), zf::base(s101)));
  rt.keep(k90, res91);
  return res91;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k110(-7);
  k110.add(a0);
  k110.add(b0);
  zf::S res111;
  if (rt.look(k110, res111)) return res111;
  const zf::S s113 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p119 = zf::Path::cat(a0, K[2]);
  zf::S s112;
  {
    zf::Acc acc117(st);
    for (zf::Arcs it114(st, s113); it114.next();) {
      rt.tick();
      const zf::Label h115 = it114.label;
      const zf::S t116 = it114.target;
      const zf::S s120 = r14(rt, p119, t116);
      const zf::S r118 = s120;
      acc117.add(r118);
    }
    s112 = acc117.done();
  }
  const zf::S s122 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p128 = zf::Path::cat(a0, K[3]);
  zf::S s121;
  {
    zf::Acc acc126(st);
    for (zf::Arcs it123(st, s122); it123.next();) {
      rt.tick();
      const zf::Label h124 = it123.label;
      const zf::S t125 = it123.target;
      const zf::S s129 = r15(rt, p128, t125);
      const zf::S r127 = s129;
      acc126.add(r127);
    }
    s121 = acc126.done();
  }
  res111 = zf::mat(st, zf::uni(zf::base(s112), zf::base(s121)));
  rt.keep(k110, res111);
  return res111;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k130(-8);
  k130.add(a0);
  k130.add(b0);
  zf::S res131;
  if (rt.look(k130, res131)) return res131;
  const zf::S s133 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p139 = zf::Path::cat(a0, K[2]);
  zf::S s132;
  {
    zf::Acc acc137(st);
    for (zf::Arcs it134(st, s133); it134.next();) {
      rt.tick();
      const zf::Label h135 = it134.label;
      const zf::S t136 = it134.target;
      const zf::S s140 = r14(rt, p139, t136);
      const zf::S r138 = s140;
      acc137.add(r138);
    }
    s132 = acc137.done();
  }
  const zf::S s142 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p148 = zf::Path::cat(a0, K[3]);
  zf::S s141;
  {
    zf::Acc acc146(st);
    for (zf::Arcs it143(st, s142); it143.next();) {
      rt.tick();
      const zf::Label h144 = it143.label;
      const zf::S t145 = it143.target;
      const zf::S s149 = r16(rt, p148, t145);
      const zf::S r147 = s149;
      acc146.add(r147);
    }
    s141 = acc146.done();
  }
  res131 = zf::mat(st, zf::uni(zf::base(s132), zf::base(s141)));
  rt.keep(k130, res131);
  return res131;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k150(-9);
  k150.add(a0);
  k150.add(b0);
  zf::S res151;
  if (rt.look(k150, res151)) return res151;
  const zf::S s153 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p159 = zf::Path::cat(a0, K[2]);
  zf::S s152;
  {
    zf::Acc acc157(st);
    for (zf::Arcs it154(st, s153); it154.next();) {
      rt.tick();
      const zf::Label h155 = it154.label;
      const zf::S t156 = it154.target;
      const zf::S s160 = r17(rt, p159, t156);
      const zf::S r158 = s160;
      acc157.add(r158);
    }
    s152 = acc157.done();
  }
  const zf::S s162 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p168 = zf::Path::cat(a0, K[3]);
  zf::S s161;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, s162); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      const zf::S s169 = r18(rt, p168, t165);
      const zf::S r167 = s169;
      acc166.add(r167);
    }
    s161 = acc166.done();
  }
  res151 = zf::mat(st, zf::uni(zf::base(s152), zf::base(s161)));
  rt.keep(k150, res151);
  return res151;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k170(-10);
  k170.add(a0);
  k170.add(b0);
  zf::S res171;
  if (rt.look(k170, res171)) return res171;
  const zf::S s173 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p179 = zf::Path::cat(a0, K[2]);
  zf::S s172;
  {
    zf::Acc acc177(st);
    for (zf::Arcs it174(st, s173); it174.next();) {
      rt.tick();
      const zf::Label h175 = it174.label;
      const zf::S t176 = it174.target;
      const zf::S s180 = r17(rt, p179, t176);
      const zf::S r178 = s180;
      acc177.add(r178);
    }
    s172 = acc177.done();
  }
  const zf::S s182 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p188 = zf::Path::cat(a0, K[3]);
  zf::S s181;
  {
    zf::Acc acc186(st);
    for (zf::Arcs it183(st, s182); it183.next();) {
      rt.tick();
      const zf::Label h184 = it183.label;
      const zf::S t185 = it183.target;
      const zf::S s189 = r19(rt, p188, t185);
      const zf::S r187 = s189;
      acc186.add(r187);
    }
    s181 = acc186.done();
  }
  res171 = zf::mat(st, zf::uni(zf::base(s172), zf::base(s181)));
  rt.keep(k170, res171);
  return res171;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k190(-11);
  k190.add(a0);
  k190.add(b0);
  k190.add(b1);
  k190.add(b2);
  k190.add(b3);
  zf::S res191;
  if (rt.look(k190, res191)) return res191;
  const zf::S s193 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p200 = zf::Path::cat(a0, K[2]);
  zf::S s192;
  {
    zf::Acc acc197(st);
    for (zf::Arcs it194(st, s193); it194.next();) {
      rt.tick();
      const zf::Label h195 = it194.label;
      const zf::S t196 = it194.target;
      zf::Key k199(-1405706289);
      k199.add(1079298207);
      k199.add(h195);
      k199.add(t196);
      k199.add(p200);
      k199.add(b1);
      k199.add(b2);
      k199.add(b3);
      zf::S r198;
      if (!rt.look(k199, r198)) {
        const zf::S s201 = r20(rt, p200, t196, b1, b2, b3);
        r198 = s201;
        rt.keep(k199, r198);
      }
      acc197.add(r198);
    }
    s192 = acc197.done();
  }
  const zf::S s203 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p210 = zf::Path::cat(a0, K[3]);
  zf::S s202;
  {
    zf::Acc acc207(st);
    for (zf::Arcs it204(st, s203); it204.next();) {
      rt.tick();
      const zf::Label h205 = it204.label;
      const zf::S t206 = it204.target;
      zf::Key k209(2103286358);
      k209.add(583321923);
      k209.add(h205);
      k209.add(t206);
      k209.add(p210);
      k209.add(b1);
      k209.add(b2);
      k209.add(b3);
      zf::S r208;
      if (!rt.look(k209, r208)) {
        const zf::S s211 = r21(rt, p210, t206, b1, b2, b3);
        r208 = s211;
        rt.keep(k209, r208);
      }
      acc207.add(r208);
    }
    s202 = acc207.done();
  }
  res191 = zf::mat(st, zf::uni(zf::base(s192), zf::base(s202)));
  rt.keep(k190, res191);
  return res191;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k212(-12);
  k212.add(a0);
  k212.add(b0);
  zf::S res213;
  if (rt.look(k212, res213)) return res213;
  const zf::S s215 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p221 = zf::Path::cat(a0, K[2]);
  zf::S s214;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, s215); it216.next();) {
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::S s222 = r22(rt, p221, t218);
      const zf::S r220 = s222;
      acc219.add(r220);
    }
    s214 = acc219.done();
  }
  const zf::S s224 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p230 = zf::Path::cat(a0, K[3]);
  zf::S s223;
  {
    zf::Acc acc228(st);
    for (zf::Arcs it225(st, s224); it225.next();) {
      rt.tick();
      const zf::Label h226 = it225.label;
      const zf::S t227 = it225.target;
      const zf::S s231 = r23(rt, p230, t227);
      const zf::S r229 = s231;
      acc228.add(r229);
    }
    s223 = acc228.done();
  }
  res213 = zf::mat(st, zf::uni(zf::base(s214), zf::base(s223)));
  rt.keep(k212, res213);
  return res213;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k232(-13);
  k232.add(a0);
  k232.add(b0);
  zf::S res233;
  if (rt.look(k232, res233)) return res233;
  const zf::S s235 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p241 = zf::Path::cat(a0, K[2]);
  zf::S s234;
  {
    zf::Acc acc239(st);
    for (zf::Arcs it236(st, s235); it236.next();) {
      rt.tick();
      const zf::Label h237 = it236.label;
      const zf::S t238 = it236.target;
      const zf::S s242 = r22(rt, p241, t238);
      const zf::S r240 = s242;
      acc239.add(r240);
    }
    s234 = acc239.done();
  }
  const zf::S s244 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p250 = zf::Path::cat(a0, K[3]);
  zf::S s243;
  {
    zf::Acc acc248(st);
    for (zf::Arcs it245(st, s244); it245.next();) {
      rt.tick();
      const zf::Label h246 = it245.label;
      const zf::S t247 = it245.target;
      const zf::S s251 = r13(rt, p250, t247);
      const zf::S r249 = s251;
      acc248.add(r249);
    }
    s243 = acc248.done();
  }
  res233 = zf::mat(st, zf::uni(zf::base(s234), zf::base(s243)));
  rt.keep(k232, res233);
  return res233;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k252(-14);
  k252.add(a0);
  k252.add(b0);
  zf::S res253;
  if (rt.look(k252, res253)) return res253;
  const zf::S s254 = r24(rt, K[1], a0, b0);
  res253 = s254;
  rt.keep(k252, res253);
  return res253;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k255(-15);
  k255.add(a0);
  k255.add(b0);
  zf::S res256;
  if (rt.look(k255, res256)) return res256;
  const zf::S s258 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p264 = zf::Path::cat(a0, K[2]);
  zf::S s257;
  {
    zf::Acc acc262(st);
    for (zf::Arcs it259(st, s258); it259.next();) {
      rt.tick();
      const zf::Label h260 = it259.label;
      const zf::S t261 = it259.target;
      const zf::S s265 = r25(rt, p264, t261);
      const zf::S r263 = s265;
      acc262.add(r263);
    }
    s257 = acc262.done();
  }
  const zf::S s267 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p273 = zf::Path::cat(a0, K[3]);
  zf::S s266;
  {
    zf::Acc acc271(st);
    for (zf::Arcs it268(st, s267); it268.next();) {
      rt.tick();
      const zf::Label h269 = it268.label;
      const zf::S t270 = it268.target;
      const zf::S s274 = r26(rt, p273, t270);
      const zf::S r272 = s274;
      acc271.add(r272);
    }
    s266 = acc271.done();
  }
  res256 = zf::mat(st, zf::uni(zf::base(s257), zf::base(s266)));
  rt.keep(k255, res256);
  return res256;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k275(-16);
  k275.add(a0);
  k275.add(b0);
  zf::S res276;
  if (rt.look(k275, res276)) return res276;
  const zf::S s278 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p284 = zf::Path::cat(a0, K[2]);
  zf::S s277;
  {
    zf::Acc acc282(st);
    for (zf::Arcs it279(st, s278); it279.next();) {
      rt.tick();
      const zf::Label h280 = it279.label;
      const zf::S t281 = it279.target;
      const zf::S s285 = r25(rt, p284, t281);
      const zf::S r283 = s285;
      acc282.add(r283);
    }
    s277 = acc282.done();
  }
  const zf::S s287 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p293 = zf::Path::cat(a0, K[3]);
  zf::S s286;
  {
    zf::Acc acc291(st);
    for (zf::Arcs it288(st, s287); it288.next();) {
      rt.tick();
      const zf::Label h289 = it288.label;
      const zf::S t290 = it288.target;
      const zf::S s294 = r16(rt, p293, t290);
      const zf::S r292 = s294;
      acc291.add(r292);
    }
    s286 = acc291.done();
  }
  res276 = zf::mat(st, zf::uni(zf::base(s277), zf::base(s286)));
  rt.keep(k275, res276);
  return res276;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k295(-17);
  k295.add(a0);
  k295.add(b0);
  zf::S res296;
  if (rt.look(k295, res296)) return res296;
  res296 = zf::mat(st, zf::single(st, a0));
  rt.keep(k295, res296);
  return res296;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k297(-18);
  k297.add(a0);
  k297.add(b0);
  zf::S res298;
  if (rt.look(k297, res298)) return res298;
  const zf::S s300 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p306 = zf::Path::cat(a0, K[2]);
  zf::S s299;
  {
    zf::Acc acc304(st);
    for (zf::Arcs it301(st, s300); it301.next();) {
      rt.tick();
      const zf::Label h302 = it301.label;
      const zf::S t303 = it301.target;
      const zf::S s307 = r27(rt, p306, t303);
      const zf::S r305 = s307;
      acc304.add(r305);
    }
    s299 = acc304.done();
  }
  const zf::S s309 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p315 = zf::Path::cat(a0, K[3]);
  zf::S s308;
  {
    zf::Acc acc313(st);
    for (zf::Arcs it310(st, s309); it310.next();) {
      rt.tick();
      const zf::Label h311 = it310.label;
      const zf::S t312 = it310.target;
      const zf::S s316 = r28(rt, p315, t312);
      const zf::S r314 = s316;
      acc313.add(r314);
    }
    s308 = acc313.done();
  }
  res298 = zf::mat(st, zf::uni(zf::base(s299), zf::base(s308)));
  rt.keep(k297, res298);
  return res298;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k317(-19);
  k317.add(a0);
  k317.add(b0);
  zf::S res318;
  if (rt.look(k317, res318)) return res318;
  const zf::S s320 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p326 = zf::Path::cat(a0, K[2]);
  zf::S s319;
  {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, s320); it321.next();) {
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      const zf::S s327 = r27(rt, p326, t323);
      const zf::S r325 = s327;
      acc324.add(r325);
    }
    s319 = acc324.done();
  }
  const zf::S s329 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p335 = zf::Path::cat(a0, K[3]);
  zf::S s328;
  {
    zf::Acc acc333(st);
    for (zf::Arcs it330(st, s329); it330.next();) {
      rt.tick();
      const zf::Label h331 = it330.label;
      const zf::S t332 = it330.target;
      const zf::S s336 = r19(rt, p335, t332);
      const zf::S r334 = s336;
      acc333.add(r334);
    }
    s328 = acc333.done();
  }
  res318 = zf::mat(st, zf::uni(zf::base(s319), zf::base(s328)));
  rt.keep(k317, res318);
  return res318;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k337(-20);
  k337.add(a0);
  k337.add(b0);
  zf::S res338;
  if (rt.look(k337, res338)) return res338;
  res338 = zf::mat(st, zf::single(st, a0));
  rt.keep(k337, res338);
  return res338;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k339(-21);
  k339.add(a0);
  k339.add(b0);
  k339.add(b1);
  k339.add(b2);
  k339.add(b3);
  zf::S res340;
  if (rt.look(k339, res340)) return res340;
  const zf::S s342 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p349 = zf::Path::cat(a0, K[2]);
  zf::S s341;
  {
    zf::Acc acc346(st);
    for (zf::Arcs it343(st, s342); it343.next();) {
      rt.tick();
      const zf::Label h344 = it343.label;
      const zf::S t345 = it343.target;
      zf::Key k348(1886009846);
      k348.add(-221121130);
      k348.add(h344);
      k348.add(t345);
      k348.add(p349);
      k348.add(b1);
      k348.add(b2);
      k348.add(b3);
      zf::S r347;
      if (!rt.look(k348, r347)) {
        const zf::S s350 = r29(rt, p349, t345, b1, b2, b3);
        r347 = s350;
        rt.keep(k348, r347);
      }
      acc346.add(r347);
    }
    s341 = acc346.done();
  }
  const zf::S s352 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p359 = zf::Path::cat(a0, K[3]);
  zf::S s351;
  {
    zf::Acc acc356(st);
    for (zf::Arcs it353(st, s352); it353.next();) {
      rt.tick();
      const zf::Label h354 = it353.label;
      const zf::S t355 = it353.target;
      zf::Key k358(1100035197);
      k358.add(-717097414);
      k358.add(h354);
      k358.add(t355);
      k358.add(p359);
      k358.add(b1);
      k358.add(b2);
      k358.add(b3);
      zf::S r357;
      if (!rt.look(k358, r357)) {
        const zf::S s360 = r30(rt, p359, t355, b1, b2, b3);
        r357 = s360;
        rt.keep(k358, r357);
      }
      acc356.add(r357);
    }
    s351 = acc356.done();
  }
  res340 = zf::mat(st, zf::uni(zf::base(s341), zf::base(s351)));
  rt.keep(k339, res340);
  return res340;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k361(-22);
  k361.add(a0);
  k361.add(b0);
  k361.add(b1);
  k361.add(b2);
  k361.add(b3);
  zf::S res362;
  if (rt.look(k361, res362)) return res362;
  const zf::S s364 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p371 = zf::Path::cat(a0, K[2]);
  zf::S s363;
  {
    zf::Acc acc368(st);
    for (zf::Arcs it365(st, s364); it365.next();) {
      rt.tick();
      const zf::Label h366 = it365.label;
      const zf::S t367 = it365.target;
      zf::Key k370(1535639824);
      k370.add(-730108516);
      k370.add(h366);
      k370.add(t367);
      k370.add(p371);
      k370.add(b1);
      k370.add(b2);
      k370.add(b3);
      zf::S r369;
      if (!rt.look(k370, r369)) {
        const zf::S s372 = r29(rt, p371, t367, b1, b2, b3);
        r369 = s372;
        rt.keep(k370, r369);
      }
      acc368.add(r369);
    }
    s363 = acc368.done();
  }
  const zf::S s374 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p381 = zf::Path::cat(a0, K[3]);
  zf::S s373;
  {
    zf::Acc acc378(st);
    for (zf::Arcs it375(st, s374); it375.next();) {
      rt.tick();
      const zf::Label h376 = it375.label;
      const zf::S t377 = it375.target;
      zf::Key k380(824472432);
      k380.add(1950249760);
      k380.add(h376);
      k380.add(t377);
      k380.add(p381);
      k380.add(b1);
      k380.add(b2);
      k380.add(b3);
      zf::S r379;
      if (!rt.look(k380, r379)) {
        const zf::S s382 = r31(rt, p381, t377, b1, b2, b3);
        r379 = s382;
        rt.keep(k380, r379);
      }
      acc378.add(r379);
    }
    s373 = acc378.done();
  }
  res362 = zf::mat(st, zf::uni(zf::base(s363), zf::base(s373)));
  rt.keep(k361, res362);
  return res362;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k383(-23);
  k383.add(a0);
  k383.add(b0);
  zf::S res384;
  if (rt.look(k383, res384)) return res384;
  const zf::S s386 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p392 = zf::Path::cat(a0, K[2]);
  zf::S s385;
  {
    zf::Acc acc390(st);
    for (zf::Arcs it387(st, s386); it387.next();) {
      rt.tick();
      const zf::Label h388 = it387.label;
      const zf::S t389 = it387.target;
      const zf::S s393 = r32(rt, p392, t389);
      const zf::S r391 = s393;
      acc390.add(r391);
    }
    s385 = acc390.done();
  }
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
  res384 = zf::mat(st, zf::uni(zf::base(s385), zf::base(s394)));
  rt.keep(k383, res384);
  return res384;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k403(-24);
  k403.add(a0);
  k403.add(b0);
  zf::S res404;
  if (rt.look(k403, res404)) return res404;
  const zf::S s406 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p412 = zf::Path::cat(a0, K[2]);
  zf::S s405;
  {
    zf::Acc acc410(st);
    for (zf::Arcs it407(st, s406); it407.next();) {
      rt.tick();
      const zf::Label h408 = it407.label;
      const zf::S t409 = it407.target;
      const zf::S s413 = r32(rt, p412, t409);
      const zf::S r411 = s413;
      acc410.add(r411);
    }
    s405 = acc410.done();
  }
  const zf::S s415 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p421 = zf::Path::cat(a0, K[3]);
  zf::S s414;
  {
    zf::Acc acc419(st);
    for (zf::Arcs it416(st, s415); it416.next();) {
      rt.tick();
      const zf::Label h417 = it416.label;
      const zf::S t418 = it416.target;
      const zf::S s422 = r13(rt, p421, t418);
      const zf::S r420 = s422;
      acc419.add(r420);
    }
    s414 = acc419.done();
  }
  res404 = zf::mat(st, zf::uni(zf::base(s405), zf::base(s414)));
  rt.keep(k403, res404);
  return res404;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k423(-25);
  k423.add(a0);
  k423.add(a1);
  k423.add(b0);
  zf::S res424;
  if (rt.look(k423, res424)) return res424;
  const zf::S s426 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p432 = zf::Path::cat(a0, K[2]);
  zf::S s425;
  {
    zf::Acc acc430(st);
    for (zf::Arcs it427(st, s426); it427.next();) {
      rt.tick();
      const zf::Label h428 = it427.label;
      const zf::S t429 = it427.target;
      const zf::S s433 = r34(rt, p432, a1, t429);
      const zf::S r431 = s433;
      acc430.add(r431);
    }
    s425 = acc430.done();
  }
  const zf::S s435 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p441 = zf::Path::cat(a0, K[3]);
  zf::S s434;
  {
    zf::Acc acc439(st);
    for (zf::Arcs it436(st, s435); it436.next();) {
      rt.tick();
      const zf::Label h437 = it436.label;
      const zf::S t438 = it436.target;
      const zf::S s442 = r35(rt, p441, a1, t438);
      const zf::S r440 = s442;
      acc439.add(r440);
    }
    s434 = acc439.done();
  }
  res424 = zf::mat(st, zf::uni(zf::base(s425), zf::base(s434)));
  rt.keep(k423, res424);
  return res424;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k443(-26);
  k443.add(a0);
  k443.add(b0);
  zf::S res444;
  if (rt.look(k443, res444)) return res444;
  const zf::S s446 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p452 = zf::Path::cat(a0, K[2]);
  zf::S s445;
  {
    zf::Acc acc450(st);
    for (zf::Arcs it447(st, s446); it447.next();) {
      rt.tick();
      const zf::Label h448 = it447.label;
      const zf::S t449 = it447.target;
      const zf::S s453 = r36(rt, p452, t449);
      const zf::S r451 = s453;
      acc450.add(r451);
    }
    s445 = acc450.done();
  }
  const zf::S s455 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p461 = zf::Path::cat(a0, K[3]);
  zf::S s454;
  {
    zf::Acc acc459(st);
    for (zf::Arcs it456(st, s455); it456.next();) {
      rt.tick();
      const zf::Label h457 = it456.label;
      const zf::S t458 = it456.target;
      const zf::S s462 = r37(rt, p461, t458);
      const zf::S r460 = s462;
      acc459.add(r460);
    }
    s454 = acc459.done();
  }
  res444 = zf::mat(st, zf::uni(zf::base(s445), zf::base(s454)));
  rt.keep(k443, res444);
  return res444;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k463(-27);
  k463.add(a0);
  k463.add(b0);
  zf::S res464;
  if (rt.look(k463, res464)) return res464;
  const zf::S s466 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p472 = zf::Path::cat(a0, K[2]);
  zf::S s465;
  {
    zf::Acc acc470(st);
    for (zf::Arcs it467(st, s466); it467.next();) {
      rt.tick();
      const zf::Label h468 = it467.label;
      const zf::S t469 = it467.target;
      const zf::S s473 = r36(rt, p472, t469);
      const zf::S r471 = s473;
      acc470.add(r471);
    }
    s465 = acc470.done();
  }
  const zf::S s475 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p481 = zf::Path::cat(a0, K[3]);
  zf::S s474;
  {
    zf::Acc acc479(st);
    for (zf::Arcs it476(st, s475); it476.next();) {
      rt.tick();
      const zf::Label h477 = it476.label;
      const zf::S t478 = it476.target;
      const zf::S s482 = r16(rt, p481, t478);
      const zf::S r480 = s482;
      acc479.add(r480);
    }
    s474 = acc479.done();
  }
  res464 = zf::mat(st, zf::uni(zf::base(s465), zf::base(s474)));
  rt.keep(k463, res464);
  return res464;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k483(-28);
  k483.add(a0);
  k483.add(b0);
  zf::S res484;
  if (rt.look(k483, res484)) return res484;
  const zf::S s486 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p492 = zf::Path::cat(a0, K[2]);
  zf::S s485;
  {
    zf::Acc acc490(st);
    for (zf::Arcs it487(st, s486); it487.next();) {
      rt.tick();
      const zf::Label h488 = it487.label;
      const zf::S t489 = it487.target;
      const zf::S s493 = r38(rt, p492, t489);
      const zf::S r491 = s493;
      acc490.add(r491);
    }
    s485 = acc490.done();
  }
  const zf::S s495 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p501 = zf::Path::cat(a0, K[3]);
  zf::S s494;
  {
    zf::Acc acc499(st);
    for (zf::Arcs it496(st, s495); it496.next();) {
      rt.tick();
      const zf::Label h497 = it496.label;
      const zf::S t498 = it496.target;
      const zf::S s502 = r39(rt, p501, t498);
      const zf::S r500 = s502;
      acc499.add(r500);
    }
    s494 = acc499.done();
  }
  res484 = zf::mat(st, zf::uni(zf::base(s485), zf::base(s494)));
  rt.keep(k483, res484);
  return res484;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k503(-29);
  k503.add(a0);
  k503.add(b0);
  zf::S res504;
  if (rt.look(k503, res504)) return res504;
  const zf::S s506 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p512 = zf::Path::cat(a0, K[2]);
  zf::S s505;
  {
    zf::Acc acc510(st);
    for (zf::Arcs it507(st, s506); it507.next();) {
      rt.tick();
      const zf::Label h508 = it507.label;
      const zf::S t509 = it507.target;
      const zf::S s513 = r38(rt, p512, t509);
      const zf::S r511 = s513;
      acc510.add(r511);
    }
    s505 = acc510.done();
  }
  const zf::S s515 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p521 = zf::Path::cat(a0, K[3]);
  zf::S s514;
  {
    zf::Acc acc519(st);
    for (zf::Arcs it516(st, s515); it516.next();) {
      rt.tick();
      const zf::Label h517 = it516.label;
      const zf::S t518 = it516.target;
      const zf::S s522 = r19(rt, p521, t518);
      const zf::S r520 = s522;
      acc519.add(r520);
    }
    s514 = acc519.done();
  }
  res504 = zf::mat(st, zf::uni(zf::base(s505), zf::base(s514)));
  rt.keep(k503, res504);
  return res504;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k523(-30);
  k523.add(a0);
  k523.add(b0);
  k523.add(b1);
  k523.add(b2);
  k523.add(b3);
  zf::S res524;
  if (rt.look(k523, res524)) return res524;
  const zf::S s526 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p533 = zf::Path::cat(a0, K[2]);
  zf::S s525;
  {
    zf::Acc acc530(st);
    for (zf::Arcs it527(st, s526); it527.next();) {
      rt.tick();
      const zf::Label h528 = it527.label;
      const zf::S t529 = it527.target;
      zf::Key k532(532388664);
      k532.add(-2030527853);
      k532.add(h528);
      k532.add(t529);
      k532.add(p533);
      k532.add(b1);
      k532.add(b2);
      k532.add(b3);
      zf::S r531;
      if (!rt.look(k532, r531)) {
        const zf::S s534 = r40(rt, p533, t529, b1, b2, b3);
        r531 = s534;
        rt.keep(k532, r531);
      }
      acc530.add(r531);
    }
    s525 = acc530.done();
  }
  const zf::S s536 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p543 = zf::Path::cat(a0, K[3]);
  zf::S s535;
  {
    zf::Acc acc540(st);
    for (zf::Arcs it537(st, s536); it537.next();) {
      rt.tick();
      const zf::Label h538 = it537.label;
      const zf::S t539 = it537.target;
      zf::Key k542(-253585985);
      k542.add(1768463159);
      k542.add(h538);
      k542.add(t539);
      k542.add(p543);
      k542.add(b1);
      k542.add(b2);
      k542.add(b3);
      zf::S r541;
      if (!rt.look(k542, r541)) {
        const zf::S s544 = r41(rt, p543, t539, b1, b2, b3);
        r541 = s544;
        rt.keep(k542, r541);
      }
      acc540.add(r541);
    }
    s535 = acc540.done();
  }
  res524 = zf::mat(st, zf::uni(zf::base(s525), zf::base(s535)));
  rt.keep(k523, res524);
  return res524;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k545(-31);
  k545.add(a0);
  k545.add(b0);
  k545.add(b1);
  k545.add(b2);
  k545.add(b3);
  zf::S res546;
  if (rt.look(k545, res546)) return res546;
  const zf::S s548 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p555 = zf::Path::cat(a0, K[2]);
  zf::S s547;
  {
    zf::Acc acc552(st);
    for (zf::Arcs it549(st, s548); it549.next();) {
      rt.tick();
      const zf::Label h550 = it549.label;
      const zf::S t551 = it549.target;
      zf::Key k554(182018642);
      k554.add(1755452057);
      k554.add(h550);
      k554.add(t551);
      k554.add(p555);
      k554.add(b1);
      k554.add(b2);
      k554.add(b3);
      zf::S r553;
      if (!rt.look(k554, r553)) {
        const zf::S s556 = r40(rt, p555, t551, b1, b2, b3);
        r553 = s556;
        rt.keep(k554, r553);
      }
      acc552.add(r553);
    }
    s547 = acc552.done();
  }
  const zf::S s558 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p565 = zf::Path::cat(a0, K[3]);
  zf::S s557;
  {
    zf::Acc acc562(st);
    for (zf::Arcs it559(st, s558); it559.next();) {
      rt.tick();
      const zf::Label h560 = it559.label;
      const zf::S t561 = it559.target;
      zf::Key k564(700214587);
      k564.add(582387837);
      k564.add(h560);
      k564.add(t561);
      k564.add(p565);
      k564.add(b1);
      k564.add(b2);
      k564.add(b3);
      zf::S r563;
      if (!rt.look(k564, r563)) {
        const zf::S s566 = r31(rt, p565, t561, b1, b2, b3);
        r563 = s566;
        rt.keep(k564, r563);
      }
      acc562.add(r563);
    }
    s557 = acc562.done();
  }
  res546 = zf::mat(st, zf::uni(zf::base(s547), zf::base(s557)));
  rt.keep(k545, res546);
  return res546;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k567(-32);
  k567.add(a0);
  k567.add(b0);
  k567.add(b1);
  k567.add(b2);
  k567.add(b3);
  zf::S res568;
  if (rt.look(k567, res568)) return res568;
  const zf::S s570 = zf::mat(st, zf::single(st, a0));
  zf::S s569;
  {
    zf::S cur571 = s570;
    for (;;) {
      rt.tick();
      const zf::S s573 = r42(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(cur571), zf::base(b3)))));
      const zf::S nx572 = st.uni(cur571, zf::mat(st, zf::inter(zf::uni(zf::base(cur571), zf::base(s573)), zf::base(b3))));
      if (nx572 == cur571) break;
      cur571 = nx572;
    }
    s569 = cur571;
  }
  zf::S s574;
  {
    zf::S cur575 = s570;
    for (;;) {
      rt.tick();
      const zf::S s577 = r42(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(cur575), zf::base(b3)))));
      const zf::S nx576 = st.uni(cur575, zf::mat(st, zf::inter(zf::uni(zf::base(cur575), zf::base(s577)), zf::base(b3))));
      if (nx576 == cur575) break;
      cur575 = nx576;
    }
    s574 = cur575;
  }
  const zf::S s578 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s569), zf::base(s574))));
  const zf::S s579 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s574), zf::base(s569))));
  const zf::S s580 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s569)), zf::base(s574))));
  res568 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s569), zf::base(s574)), zf::base(s570)), a0)), s578, s579, s580}));
  rt.keep(k567, res568);
  return res568;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k581(-33);
  k581.add(a0);
  k581.add(b0);
  zf::S res582;
  if (rt.look(k581, res582)) return res582;
  const zf::S s584 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p590 = zf::Path::cat(a0, K[2]);
  zf::S s583;
  {
    zf::Acc acc588(st);
    for (zf::Arcs it585(st, s584); it585.next();) {
      rt.tick();
      const zf::Label h586 = it585.label;
      const zf::S t587 = it585.target;
      const zf::S s591 = r43(rt, p590, t587);
      const zf::S r589 = s591;
      acc588.add(r589);
    }
    s583 = acc588.done();
  }
  const zf::S s593 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p599 = zf::Path::cat(a0, K[3]);
  zf::S s592;
  {
    zf::Acc acc597(st);
    for (zf::Arcs it594(st, s593); it594.next();) {
      rt.tick();
      const zf::Label h595 = it594.label;
      const zf::S t596 = it594.target;
      const zf::S s600 = r44(rt, p599, t596);
      const zf::S r598 = s600;
      acc597.add(r598);
    }
    s592 = acc597.done();
  }
  res582 = zf::mat(st, zf::uni(zf::base(s583), zf::base(s592)));
  rt.keep(k581, res582);
  return res582;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k601(-34);
  k601.add(a0);
  k601.add(b0);
  zf::S res602;
  if (rt.look(k601, res602)) return res602;
  const zf::S s604 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p610 = zf::Path::cat(a0, K[2]);
  zf::S s603;
  {
    zf::Acc acc608(st);
    for (zf::Arcs it605(st, s604); it605.next();) {
      rt.tick();
      const zf::Label h606 = it605.label;
      const zf::S t607 = it605.target;
      const zf::S s611 = r43(rt, p610, t607);
      const zf::S r609 = s611;
      acc608.add(r609);
    }
    s603 = acc608.done();
  }
  const zf::S s613 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p619 = zf::Path::cat(a0, K[3]);
  zf::S s612;
  {
    zf::Acc acc617(st);
    for (zf::Arcs it614(st, s613); it614.next();) {
      rt.tick();
      const zf::Label h615 = it614.label;
      const zf::S t616 = it614.target;
      const zf::S s620 = r13(rt, p619, t616);
      const zf::S r618 = s620;
      acc617.add(r618);
    }
    s612 = acc617.done();
  }
  res602 = zf::mat(st, zf::uni(zf::base(s603), zf::base(s612)));
  rt.keep(k601, res602);
  return res602;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k621(-35);
  k621.add(a0);
  k621.add(a1);
  k621.add(b0);
  zf::S res622;
  if (rt.look(k621, res622)) return res622;
  const zf::S s624 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p630 = zf::Path::cat(a0, K[2]);
  zf::S s623;
  {
    zf::Acc acc628(st);
    for (zf::Arcs it625(st, s624); it625.next();) {
      rt.tick();
      const zf::Label h626 = it625.label;
      const zf::S t627 = it625.target;
      const zf::S s631 = r45(rt, p630, a1, t627);
      const zf::S r629 = s631;
      acc628.add(r629);
    }
    s623 = acc628.done();
  }
  const zf::S s633 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p639 = zf::Path::cat(a0, K[3]);
  zf::S s632;
  {
    zf::Acc acc637(st);
    for (zf::Arcs it634(st, s633); it634.next();) {
      rt.tick();
      const zf::Label h635 = it634.label;
      const zf::S t636 = it634.target;
      const zf::S s640 = r46(rt, p639, a1, t636);
      const zf::S r638 = s640;
      acc637.add(r638);
    }
    s632 = acc637.done();
  }
  res622 = zf::mat(st, zf::uni(zf::base(s623), zf::base(s632)));
  rt.keep(k621, res622);
  return res622;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k641(-36);
  k641.add(a0);
  k641.add(a1);
  k641.add(b0);
  zf::S res642;
  if (rt.look(k641, res642)) return res642;
  const zf::S s644 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p650 = zf::Path::cat(a0, K[2]);
  zf::S s643;
  {
    zf::Acc acc648(st);
    for (zf::Arcs it645(st, s644); it645.next();) {
      rt.tick();
      const zf::Label h646 = it645.label;
      const zf::S t647 = it645.target;
      const zf::S s651 = r45(rt, p650, a1, t647);
      const zf::S r649 = s651;
      acc648.add(r649);
    }
    s643 = acc648.done();
  }
  const zf::S s653 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p659 = zf::Path::cat(a0, K[3]);
  zf::S s652;
  {
    zf::Acc acc657(st);
    for (zf::Arcs it654(st, s653); it654.next();) {
      rt.tick();
      const zf::Label h655 = it654.label;
      const zf::S t656 = it654.target;
      const zf::S s660 = r47(rt, p659, a1, t656);
      const zf::S r658 = s660;
      acc657.add(r658);
    }
    s652 = acc657.done();
  }
  res642 = zf::mat(st, zf::uni(zf::base(s643), zf::base(s652)));
  rt.keep(k641, res642);
  return res642;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k661(-37);
  k661.add(a0);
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
      const zf::S s671 = r48(rt, p670, t667);
      const zf::S r669 = s671;
      acc668.add(r669);
    }
    s663 = acc668.done();
  }
  const zf::S s673 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p679 = zf::Path::cat(a0, K[3]);
  zf::S s672;
  {
    zf::Acc acc677(st);
    for (zf::Arcs it674(st, s673); it674.next();) {
      rt.tick();
      const zf::Label h675 = it674.label;
      const zf::S t676 = it674.target;
      const zf::S s680 = r49(rt, p679, t676);
      const zf::S r678 = s680;
      acc677.add(r678);
    }
    s672 = acc677.done();
  }
  res662 = zf::mat(st, zf::uni(zf::base(s663), zf::base(s672)));
  rt.keep(k661, res662);
  return res662;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k681(-38);
  k681.add(a0);
  k681.add(b0);
  zf::S res682;
  if (rt.look(k681, res682)) return res682;
  const zf::S s684 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p690 = zf::Path::cat(a0, K[2]);
  zf::S s683;
  {
    zf::Acc acc688(st);
    for (zf::Arcs it685(st, s684); it685.next();) {
      rt.tick();
      const zf::Label h686 = it685.label;
      const zf::S t687 = it685.target;
      const zf::S s691 = r48(rt, p690, t687);
      const zf::S r689 = s691;
      acc688.add(r689);
    }
    s683 = acc688.done();
  }
  const zf::S s693 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p699 = zf::Path::cat(a0, K[3]);
  zf::S s692;
  {
    zf::Acc acc697(st);
    for (zf::Arcs it694(st, s693); it694.next();) {
      rt.tick();
      const zf::Label h695 = it694.label;
      const zf::S t696 = it694.target;
      const zf::S s700 = r16(rt, p699, t696);
      const zf::S r698 = s700;
      acc697.add(r698);
    }
    s692 = acc697.done();
  }
  res682 = zf::mat(st, zf::uni(zf::base(s683), zf::base(s692)));
  rt.keep(k681, res682);
  return res682;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k701(-39);
  k701.add(a0);
  k701.add(b0);
  zf::S res702;
  if (rt.look(k701, res702)) return res702;
  const zf::S s704 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p710 = zf::Path::cat(a0, K[2]);
  zf::S s703;
  {
    zf::Acc acc708(st);
    for (zf::Arcs it705(st, s704); it705.next();) {
      rt.tick();
      const zf::Label h706 = it705.label;
      const zf::S t707 = it705.target;
      const zf::S s711 = r50(rt, p710, t707);
      const zf::S r709 = s711;
      acc708.add(r709);
    }
    s703 = acc708.done();
  }
  const zf::S s713 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p719 = zf::Path::cat(a0, K[3]);
  zf::S s712;
  {
    zf::Acc acc717(st);
    for (zf::Arcs it714(st, s713); it714.next();) {
      rt.tick();
      const zf::Label h715 = it714.label;
      const zf::S t716 = it714.target;
      const zf::S s720 = r51(rt, p719, t716);
      const zf::S r718 = s720;
      acc717.add(r718);
    }
    s712 = acc717.done();
  }
  res702 = zf::mat(st, zf::uni(zf::base(s703), zf::base(s712)));
  rt.keep(k701, res702);
  return res702;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k721(-40);
  k721.add(a0);
  k721.add(b0);
  zf::S res722;
  if (rt.look(k721, res722)) return res722;
  const zf::S s724 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p730 = zf::Path::cat(a0, K[2]);
  zf::S s723;
  {
    zf::Acc acc728(st);
    for (zf::Arcs it725(st, s724); it725.next();) {
      rt.tick();
      const zf::Label h726 = it725.label;
      const zf::S t727 = it725.target;
      const zf::S s731 = r50(rt, p730, t727);
      const zf::S r729 = s731;
      acc728.add(r729);
    }
    s723 = acc728.done();
  }
  const zf::S s733 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p739 = zf::Path::cat(a0, K[3]);
  zf::S s732;
  {
    zf::Acc acc737(st);
    for (zf::Arcs it734(st, s733); it734.next();) {
      rt.tick();
      const zf::Label h735 = it734.label;
      const zf::S t736 = it734.target;
      const zf::S s740 = r19(rt, p739, t736);
      const zf::S r738 = s740;
      acc737.add(r738);
    }
    s732 = acc737.done();
  }
  res722 = zf::mat(st, zf::uni(zf::base(s723), zf::base(s732)));
  rt.keep(k721, res722);
  return res722;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k741(-41);
  k741.add(a0);
  k741.add(b0);
  k741.add(b1);
  k741.add(b2);
  k741.add(b3);
  zf::S res742;
  if (rt.look(k741, res742)) return res742;
  const zf::S s744 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p751 = zf::Path::cat(a0, K[2]);
  zf::S s743;
  {
    zf::Acc acc748(st);
    for (zf::Arcs it745(st, s744); it745.next();) {
      rt.tick();
      const zf::Label h746 = it745.label;
      const zf::S t747 = it745.target;
      zf::Key k750(-244750319);
      k750.add(105145569);
      k750.add(h746);
      k750.add(t747);
      k750.add(p751);
      k750.add(b1);
      k750.add(b2);
      k750.add(b3);
      zf::S r749;
      if (!rt.look(k750, r749)) {
        const zf::S s752 = r52(rt, p751, t747, b1, b2, b3);
        r749 = s752;
        rt.keep(k750, r749);
      }
      acc748.add(r749);
    }
    s743 = acc748.done();
  }
  const zf::S s754 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p761 = zf::Path::cat(a0, K[3]);
  zf::S s753;
  {
    zf::Acc acc758(st);
    for (zf::Arcs it755(st, s754); it755.next();) {
      rt.tick();
      const zf::Label h756 = it755.label;
      const zf::S t757 = it755.target;
      zf::Key k760(-1030724969);
      k760.add(-390830715);
      k760.add(h756);
      k760.add(t757);
      k760.add(p761);
      k760.add(b1);
      k760.add(b2);
      k760.add(b3);
      zf::S r759;
      if (!rt.look(k760, r759)) {
        const zf::S s762 = r53(rt, p761, t757, b1, b2, b3);
        r759 = s762;
        rt.keep(k760, r759);
      }
      acc758.add(r759);
    }
    s753 = acc758.done();
  }
  res742 = zf::mat(st, zf::uni(zf::base(s743), zf::base(s753)));
  rt.keep(k741, res742);
  return res742;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k763(-42);
  k763.add(a0);
  k763.add(b0);
  k763.add(b1);
  k763.add(b2);
  k763.add(b3);
  zf::S res764;
  if (rt.look(k763, res764)) return res764;
  const zf::S s766 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p773 = zf::Path::cat(a0, K[2]);
  zf::S s765;
  {
    zf::Acc acc770(st);
    for (zf::Arcs it767(st, s766); it767.next();) {
      rt.tick();
      const zf::Label h768 = it767.label;
      const zf::S t769 = it767.target;
      zf::Key k772(-595120342);
      k772.add(-403841817);
      k772.add(h768);
      k772.add(t769);
      k772.add(p773);
      k772.add(b1);
      k772.add(b2);
      k772.add(b3);
      zf::S r771;
      if (!rt.look(k772, r771)) {
        const zf::S s774 = r52(rt, p773, t769, b1, b2, b3);
        r771 = s774;
        rt.keep(k772, r771);
      }
      acc770.add(r771);
    }
    s765 = acc770.done();
  }
  const zf::S s776 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p783 = zf::Path::cat(a0, K[3]);
  zf::S s775;
  {
    zf::Acc acc780(st);
    for (zf::Arcs it777(st, s776); it777.next();) {
      rt.tick();
      const zf::Label h778 = it777.label;
      const zf::S t779 = it777.target;
      zf::Key k782(-525458);
      k782.add(-435586935);
      k782.add(h778);
      k782.add(t779);
      k782.add(p783);
      k782.add(b1);
      k782.add(b2);
      k782.add(b3);
      zf::S r781;
      if (!rt.look(k782, r781)) {
        const zf::S s784 = r31(rt, p783, t779, b1, b2, b3);
        r781 = s784;
        rt.keep(k782, r781);
      }
      acc780.add(r781);
    }
    s775 = acc780.done();
  }
  res764 = zf::mat(st, zf::uni(zf::base(s765), zf::base(s775)));
  rt.keep(k763, res764);
  return res764;
}
static zf::S r42(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k785(-43);
  k785.add(b0);
  zf::S res786;
  if (rt.look(k785, res786)) return res786;
  const zf::S s788 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s787;
  {
    zf::Acc acc792(st);
    for (zf::Arcs it789(st, s788); it789.next();) {
      rt.tick();
      const zf::Label h790 = it789.label;
      const zf::S t791 = it789.target;
      const zf::S s794 = r54(rt, t791);
      const zf::S r793 = s794;
      acc792.add(r793);
    }
    s787 = acc792.done();
  }
  const zf::S s796 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s795;
  {
    zf::Acc acc800(st);
    for (zf::Arcs it797(st, s796); it797.next();) {
      rt.tick();
      const zf::Label h798 = it797.label;
      const zf::S t799 = it797.target;
      const zf::S s802 = r55(rt, t799);
      const zf::S r801 = s802;
      acc800.add(r801);
    }
    s795 = acc800.done();
  }
  res786 = zf::mat(st, zf::uni(zf::base(s787), zf::base(s795)));
  rt.keep(k785, res786);
  return res786;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k803(-44);
  k803.add(a0);
  k803.add(b0);
  zf::S res804;
  if (rt.look(k803, res804)) return res804;
  const zf::S s806 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p812 = zf::Path::cat(a0, K[3]);
  zf::S s805;
  {
    zf::Acc acc810(st);
    for (zf::Arcs it807(st, s806); it807.next();) {
      rt.tick();
      const zf::Label h808 = it807.label;
      const zf::S t809 = it807.target;
      const zf::S s813 = r56(rt, p812, t809);
      const zf::S r811 = s813;
      acc810.add(r811);
    }
    s805 = acc810.done();
  }
  res804 = s805;
  rt.keep(k803, res804);
  return res804;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k814(-45);
  k814.add(a0);
  k814.add(b0);
  zf::S res815;
  if (rt.look(k814, res815)) return res815;
  const zf::S s817 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p823 = zf::Path::cat(a0, K[3]);
  zf::S s816;
  {
    zf::Acc acc821(st);
    for (zf::Arcs it818(st, s817); it818.next();) {
      rt.tick();
      const zf::Label h819 = it818.label;
      const zf::S t820 = it818.target;
      const zf::S s824 = r13(rt, p823, t820);
      const zf::S r822 = s824;
      acc821.add(r822);
    }
    s816 = acc821.done();
  }
  res815 = s816;
  rt.keep(k814, res815);
  return res815;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k825(-46);
  k825.add(a0);
  k825.add(a1);
  k825.add(b0);
  zf::S res826;
  if (rt.look(k825, res826)) return res826;
  const zf::S s828 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p834 = zf::Path::cat(a0, K[2]);
  zf::S s827;
  {
    zf::Acc acc832(st);
    for (zf::Arcs it829(st, s828); it829.next();) {
      rt.tick();
      const zf::Label h830 = it829.label;
      const zf::S t831 = it829.target;
      const zf::S s835 = r57(rt, p834, a1, t831);
      const zf::S r833 = s835;
      acc832.add(r833);
    }
    s827 = acc832.done();
  }
  const zf::S s837 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p843 = zf::Path::cat(a0, K[3]);
  zf::S s836;
  {
    zf::Acc acc841(st);
    for (zf::Arcs it838(st, s837); it838.next();) {
      rt.tick();
      const zf::Label h839 = it838.label;
      const zf::S t840 = it838.target;
      const zf::S s844 = r58(rt, p843, a1, t840);
      const zf::S r842 = s844;
      acc841.add(r842);
    }
    s836 = acc841.done();
  }
  res826 = zf::mat(st, zf::uni(zf::base(s827), zf::base(s836)));
  rt.keep(k825, res826);
  return res826;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k845(-47);
  k845.add(a0);
  k845.add(a1);
  k845.add(b0);
  zf::S res846;
  if (rt.look(k845, res846)) return res846;
  const zf::S s848 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p854 = zf::Path::cat(a0, K[2]);
  zf::S s847;
  {
    zf::Acc acc852(st);
    for (zf::Arcs it849(st, s848); it849.next();) {
      rt.tick();
      const zf::Label h850 = it849.label;
      const zf::S t851 = it849.target;
      const zf::S s855 = r57(rt, p854, a1, t851);
      const zf::S r853 = s855;
      acc852.add(r853);
    }
    s847 = acc852.done();
  }
  const zf::S s857 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p863 = zf::Path::cat(a0, K[3]);
  zf::S s856;
  {
    zf::Acc acc861(st);
    for (zf::Arcs it858(st, s857); it858.next();) {
      rt.tick();
      const zf::Label h859 = it858.label;
      const zf::S t860 = it858.target;
      const zf::S s864 = r47(rt, p863, a1, t860);
      const zf::S r862 = s864;
      acc861.add(r862);
    }
    s856 = acc861.done();
  }
  res846 = zf::mat(st, zf::uni(zf::base(s847), zf::base(s856)));
  rt.keep(k845, res846);
  return res846;
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k865(-48);
  k865.add(a0);
  k865.add(a1);
  k865.add(b0);
  zf::S res866;
  if (rt.look(k865, res866)) return res866;
  const zf::Path p867 = zf::Path::cat(a0, a1);
  res866 = zf::mat(st, zf::single(st, p867));
  rt.keep(k865, res866);
  return res866;
}
static zf::S r48(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k868(-49);
  k868.add(a0);
  k868.add(b0);
  zf::S res869;
  if (rt.look(k868, res869)) return res869;
  const zf::S s871 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p877 = zf::Path::cat(a0, K[3]);
  zf::S s870;
  {
    zf::Acc acc875(st);
    for (zf::Arcs it872(st, s871); it872.next();) {
      rt.tick();
      const zf::Label h873 = it872.label;
      const zf::S t874 = it872.target;
      const zf::S s878 = r59(rt, p877, t874);
      const zf::S r876 = s878;
      acc875.add(r876);
    }
    s870 = acc875.done();
  }
  res869 = s870;
  rt.keep(k868, res869);
  return res869;
}
static zf::S r49(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k879(-50);
  k879.add(a0);
  k879.add(b0);
  zf::S res880;
  if (rt.look(k879, res880)) return res880;
  const zf::S s882 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p888 = zf::Path::cat(a0, K[3]);
  zf::S s881;
  {
    zf::Acc acc886(st);
    for (zf::Arcs it883(st, s882); it883.next();) {
      rt.tick();
      const zf::Label h884 = it883.label;
      const zf::S t885 = it883.target;
      const zf::S s889 = r16(rt, p888, t885);
      const zf::S r887 = s889;
      acc886.add(r887);
    }
    s881 = acc886.done();
  }
  res880 = s881;
  rt.keep(k879, res880);
  return res880;
}
static zf::S r50(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k890(-51);
  k890.add(a0);
  k890.add(b0);
  zf::S res891;
  if (rt.look(k890, res891)) return res891;
  const zf::S s893 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p899 = zf::Path::cat(a0, K[3]);
  zf::S s892;
  {
    zf::Acc acc897(st);
    for (zf::Arcs it894(st, s893); it894.next();) {
      rt.tick();
      const zf::Label h895 = it894.label;
      const zf::S t896 = it894.target;
      const zf::S s900 = r60(rt, p899, t896);
      const zf::S r898 = s900;
      acc897.add(r898);
    }
    s892 = acc897.done();
  }
  res891 = s892;
  rt.keep(k890, res891);
  return res891;
}
static zf::S r51(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k901(-52);
  k901.add(a0);
  k901.add(b0);
  zf::S res902;
  if (rt.look(k901, res902)) return res902;
  const zf::S s904 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p910 = zf::Path::cat(a0, K[3]);
  zf::S s903;
  {
    zf::Acc acc908(st);
    for (zf::Arcs it905(st, s904); it905.next();) {
      rt.tick();
      const zf::Label h906 = it905.label;
      const zf::S t907 = it905.target;
      const zf::S s911 = r19(rt, p910, t907);
      const zf::S r909 = s911;
      acc908.add(r909);
    }
    s903 = acc908.done();
  }
  res902 = s903;
  rt.keep(k901, res902);
  return res902;
}
static zf::S r52(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k912(-53);
  k912.add(a0);
  k912.add(b0);
  k912.add(b1);
  k912.add(b2);
  k912.add(b3);
  zf::S res913;
  if (rt.look(k912, res913)) return res913;
  const zf::S s915 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p922 = zf::Path::cat(a0, K[2]);
  zf::S s914;
  {
    zf::Acc acc919(st);
    for (zf::Arcs it916(st, s915); it916.next();) {
      rt.tick();
      const zf::Label h917 = it916.label;
      const zf::S t918 = it916.target;
      zf::Key k921(-1598371502);
      k921.add(-1704261154);
      k921.add(h917);
      k921.add(t918);
      k921.add(p922);
      k921.add(b1);
      k921.add(b2);
      k921.add(b3);
      zf::S r920;
      if (!rt.look(k921, r920)) {
        const zf::S s923 = r61(rt, p922, t918, b1, b2, b3);
        r920 = s923;
        rt.keep(k921, r920);
      }
      acc919.add(r920);
    }
    s914 = acc919.done();
  }
  const zf::S s925 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p932 = zf::Path::cat(a0, K[3]);
  zf::S s924;
  {
    zf::Acc acc929(st);
    for (zf::Arcs it926(st, s925); it926.next();) {
      rt.tick();
      const zf::Label h927 = it926.label;
      const zf::S t928 = it926.target;
      zf::Key k931(1910621145);
      k931.add(2094729858);
      k931.add(h927);
      k931.add(t928);
      k931.add(p932);
      k931.add(b1);
      k931.add(b2);
      k931.add(b3);
      zf::S r930;
      if (!rt.look(k931, r930)) {
        const zf::S s933 = r62(rt, p932, t928, b1, b2, b3);
        r930 = s933;
        rt.keep(k931, r930);
      }
      acc929.add(r930);
    }
    s924 = acc929.done();
  }
  res913 = zf::mat(st, zf::uni(zf::base(s914), zf::base(s924)));
  rt.keep(k912, res913);
  return res913;
}
static zf::S r53(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k934(-54);
  k934.add(a0);
  k934.add(b0);
  k934.add(b1);
  k934.add(b2);
  k934.add(b3);
  zf::S res935;
  if (rt.look(k934, res935)) return res935;
  const zf::S s937 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p944 = zf::Path::cat(a0, K[2]);
  zf::S s936;
  {
    zf::Acc acc941(st);
    for (zf::Arcs it938(st, s937); it938.next();) {
      rt.tick();
      const zf::Label h939 = it938.label;
      const zf::S t940 = it938.target;
      zf::Key k943(-1948741524);
      k943.add(2081718756);
      k943.add(h939);
      k943.add(t940);
      k943.add(p944);
      k943.add(b1);
      k943.add(b2);
      k943.add(b3);
      zf::S r942;
      if (!rt.look(k943, r942)) {
        const zf::S s945 = r61(rt, p944, t940, b1, b2, b3);
        r942 = s945;
        rt.keep(k943, r942);
      }
      acc941.add(r942);
    }
    s936 = acc941.done();
  }
  const zf::S s947 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p954 = zf::Path::cat(a0, K[3]);
  zf::S s946;
  {
    zf::Acc acc951(st);
    for (zf::Arcs it948(st, s947); it948.next();) {
      rt.tick();
      const zf::Label h949 = it948.label;
      const zf::S t950 = it948.target;
      zf::Key k953(-701265502);
      k953.add(-1453561707);
      k953.add(h949);
      k953.add(t950);
      k953.add(p954);
      k953.add(b1);
      k953.add(b2);
      k953.add(b3);
      zf::S r952;
      if (!rt.look(k953, r952)) {
        const zf::S s955 = r31(rt, p954, t950, b1, b2, b3);
        r952 = s955;
        rt.keep(k953, r952);
      }
      acc951.add(r952);
    }
    s946 = acc951.done();
  }
  res935 = zf::mat(st, zf::uni(zf::base(s936), zf::base(s946)));
  rt.keep(k934, res935);
  return res935;
}
static zf::S r54(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k956(-55);
  k956.add(b0);
  zf::S res957;
  if (rt.look(k956, res957)) return res957;
  const zf::S s959 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s958;
  {
    zf::Acc acc963(st);
    for (zf::Arcs it960(st, s959); it960.next();) {
      rt.tick();
      const zf::Label h961 = it960.label;
      const zf::S t962 = it960.target;
      const zf::S s965 = r63(rt, t962);
      const zf::S r964 = s965;
      acc963.add(r964);
    }
    s958 = acc963.done();
  }
  const zf::S s967 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s966;
  {
    zf::Acc acc971(st);
    for (zf::Arcs it968(st, s967); it968.next();) {
      rt.tick();
      const zf::Label h969 = it968.label;
      const zf::S t970 = it968.target;
      const zf::S s973 = r64(rt, t970);
      const zf::S r972 = s973;
      acc971.add(r972);
    }
    s966 = acc971.done();
  }
  res957 = zf::mat(st, zf::uni(zf::base(s958), zf::base(s966)));
  rt.keep(k956, res957);
  return res957;
}
static zf::S r55(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k974(-56);
  k974.add(b0);
  zf::S res975;
  if (rt.look(k974, res975)) return res975;
  const zf::S s977 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s976;
  {
    zf::Acc acc981(st);
    for (zf::Arcs it978(st, s977); it978.next();) {
      rt.tick();
      const zf::Label h979 = it978.label;
      const zf::S t980 = it978.target;
      const zf::S s983 = r63(rt, t980);
      const zf::S r982 = s983;
      acc981.add(r982);
    }
    s976 = acc981.done();
  }
  const zf::S s985 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s984;
  {
    zf::Acc acc989(st);
    for (zf::Arcs it986(st, s985); it986.next();) {
      rt.tick();
      const zf::Label h987 = it986.label;
      const zf::S t988 = it986.target;
      const zf::S r990 = t988;
      acc989.add(r990);
    }
    s984 = acc989.done();
  }
  res975 = zf::mat(st, zf::uni(zf::base(s976), zf::base(s984)));
  rt.keep(k974, res975);
  return res975;
}
static zf::S r56(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k991(-57);
  k991.add(a0);
  k991.add(b0);
  zf::S res992;
  if (rt.look(k991, res992)) return res992;
  const zf::S s994 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1000 = zf::Path::cat(a0, K[3]);
  zf::S s993;
  {
    zf::Acc acc998(st);
    for (zf::Arcs it995(st, s994); it995.next();) {
      rt.tick();
      const zf::Label h996 = it995.label;
      const zf::S t997 = it995.target;
      const zf::S s1001 = r13(rt, p1000, t997);
      const zf::S r999 = s1001;
      acc998.add(r999);
    }
    s993 = acc998.done();
  }
  res992 = s993;
  rt.keep(k991, res992);
  return res992;
}
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1002(-58);
  k1002.add(a0);
  k1002.add(a1);
  k1002.add(b0);
  zf::S res1003;
  if (rt.look(k1002, res1003)) return res1003;
  const zf::S s1005 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1011 = zf::Path::cat(a0, K[2]);
  zf::S s1004;
  {
    zf::Acc acc1009(st);
    for (zf::Arcs it1006(st, s1005); it1006.next();) {
      rt.tick();
      const zf::Label h1007 = it1006.label;
      const zf::S t1008 = it1006.target;
      const zf::S s1012 = r65(rt, p1011, a1, t1008);
      const zf::S r1010 = s1012;
      acc1009.add(r1010);
    }
    s1004 = acc1009.done();
  }
  const zf::S s1014 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1020 = zf::Path::cat(a0, K[3]);
  zf::S s1013;
  {
    zf::Acc acc1018(st);
    for (zf::Arcs it1015(st, s1014); it1015.next();) {
      rt.tick();
      const zf::Label h1016 = it1015.label;
      const zf::S t1017 = it1015.target;
      const zf::S s1021 = r66(rt, p1020, a1, t1017);
      const zf::S r1019 = s1021;
      acc1018.add(r1019);
    }
    s1013 = acc1018.done();
  }
  res1003 = zf::mat(st, zf::uni(zf::base(s1004), zf::base(s1013)));
  rt.keep(k1002, res1003);
  return res1003;
}
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1022(-59);
  k1022.add(a0);
  k1022.add(a1);
  k1022.add(b0);
  zf::S res1023;
  if (rt.look(k1022, res1023)) return res1023;
  const zf::S s1025 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1031 = zf::Path::cat(a0, K[2]);
  zf::S s1024;
  {
    zf::Acc acc1029(st);
    for (zf::Arcs it1026(st, s1025); it1026.next();) {
      rt.tick();
      const zf::Label h1027 = it1026.label;
      const zf::S t1028 = it1026.target;
      const zf::S s1032 = r65(rt, p1031, a1, t1028);
      const zf::S r1030 = s1032;
      acc1029.add(r1030);
    }
    s1024 = acc1029.done();
  }
  const zf::S s1034 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1040 = zf::Path::cat(a0, K[3]);
  zf::S s1033;
  {
    zf::Acc acc1038(st);
    for (zf::Arcs it1035(st, s1034); it1035.next();) {
      rt.tick();
      const zf::Label h1036 = it1035.label;
      const zf::S t1037 = it1035.target;
      const zf::S s1041 = r47(rt, p1040, a1, t1037);
      const zf::S r1039 = s1041;
      acc1038.add(r1039);
    }
    s1033 = acc1038.done();
  }
  res1023 = zf::mat(st, zf::uni(zf::base(s1024), zf::base(s1033)));
  rt.keep(k1022, res1023);
  return res1023;
}
static zf::S r59(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1042(-60);
  k1042.add(a0);
  k1042.add(b0);
  zf::S res1043;
  if (rt.look(k1042, res1043)) return res1043;
  const zf::S s1045 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1051 = zf::Path::cat(a0, K[3]);
  zf::S s1044;
  {
    zf::Acc acc1049(st);
    for (zf::Arcs it1046(st, s1045); it1046.next();) {
      rt.tick();
      const zf::Label h1047 = it1046.label;
      const zf::S t1048 = it1046.target;
      const zf::S s1052 = r16(rt, p1051, t1048);
      const zf::S r1050 = s1052;
      acc1049.add(r1050);
    }
    s1044 = acc1049.done();
  }
  res1043 = s1044;
  rt.keep(k1042, res1043);
  return res1043;
}
static zf::S r60(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1053(-61);
  k1053.add(a0);
  k1053.add(b0);
  zf::S res1054;
  if (rt.look(k1053, res1054)) return res1054;
  const zf::S s1056 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1062 = zf::Path::cat(a0, K[3]);
  zf::S s1055;
  {
    zf::Acc acc1060(st);
    for (zf::Arcs it1057(st, s1056); it1057.next();) {
      rt.tick();
      const zf::Label h1058 = it1057.label;
      const zf::S t1059 = it1057.target;
      const zf::S s1063 = r19(rt, p1062, t1059);
      const zf::S r1061 = s1063;
      acc1060.add(r1061);
    }
    s1055 = acc1060.done();
  }
  res1054 = s1055;
  rt.keep(k1053, res1054);
  return res1054;
}
static zf::S r61(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1064(-62);
  k1064.add(a0);
  k1064.add(b0);
  k1064.add(b1);
  k1064.add(b2);
  k1064.add(b3);
  zf::S res1065;
  if (rt.look(k1064, res1065)) return res1065;
  const zf::S s1067 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1074 = zf::Path::cat(a0, K[3]);
  zf::S s1066;
  {
    zf::Acc acc1071(st);
    for (zf::Arcs it1068(st, s1067); it1068.next();) {
      rt.tick();
      const zf::Label h1069 = it1068.label;
      const zf::S t1070 = it1068.target;
      zf::Key k1073(-586199695);
      k1073.add(1298608268);
      k1073.add(h1069);
      k1073.add(t1070);
      k1073.add(p1074);
      k1073.add(b1);
      k1073.add(b2);
      k1073.add(b3);
      zf::S r1072;
      if (!rt.look(k1073, r1072)) {
        const zf::S s1075 = r67(rt, p1074, t1070, b1, b2, b3);
        r1072 = s1075;
        rt.keep(k1073, r1072);
      }
      acc1071.add(r1072);
    }
    s1066 = acc1071.done();
  }
  res1065 = s1066;
  rt.keep(k1064, res1065);
  return res1065;
}
static zf::S r62(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1076(-63);
  k1076.add(a0);
  k1076.add(b0);
  k1076.add(b1);
  k1076.add(b2);
  k1076.add(b3);
  zf::S res1077;
  if (rt.look(k1076, res1077)) return res1077;
  const zf::S s1079 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1086 = zf::Path::cat(a0, K[3]);
  zf::S s1078;
  {
    zf::Acc acc1083(st);
    for (zf::Arcs it1080(st, s1079); it1080.next();) {
      rt.tick();
      const zf::Label h1081 = it1080.label;
      const zf::S t1082 = it1080.target;
      zf::Key k1085(1749762092);
      k1085.add(-1458251346);
      k1085.add(h1081);
      k1085.add(t1082);
      k1085.add(p1086);
      k1085.add(b1);
      k1085.add(b2);
      k1085.add(b3);
      zf::S r1084;
      if (!rt.look(k1085, r1084)) {
        const zf::S s1087 = r31(rt, p1086, t1082, b1, b2, b3);
        r1084 = s1087;
        rt.keep(k1085, r1084);
      }
      acc1083.add(r1084);
    }
    s1078 = acc1083.done();
  }
  res1077 = s1078;
  rt.keep(k1076, res1077);
  return res1077;
}
static zf::S r63(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1088(-64);
  k1088.add(b0);
  zf::S res1089;
  if (rt.look(k1088, res1089)) return res1089;
  const zf::S s1091 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1090;
  {
    zf::Acc acc1095(st);
    for (zf::Arcs it1092(st, s1091); it1092.next();) {
      rt.tick();
      const zf::Label h1093 = it1092.label;
      const zf::S t1094 = it1092.target;
      const zf::S s1097 = r68(rt, t1094);
      const zf::S r1096 = s1097;
      acc1095.add(r1096);
    }
    s1090 = acc1095.done();
  }
  const zf::S s1099 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1098;
  {
    zf::Acc acc1103(st);
    for (zf::Arcs it1100(st, s1099); it1100.next();) {
      rt.tick();
      const zf::Label h1101 = it1100.label;
      const zf::S t1102 = it1100.target;
      const zf::S s1105 = r69(rt, t1102);
      const zf::S r1104 = s1105;
      acc1103.add(r1104);
    }
    s1098 = acc1103.done();
  }
  res1089 = zf::mat(st, zf::uni(zf::base(s1090), zf::base(s1098)));
  rt.keep(k1088, res1089);
  return res1089;
}
static zf::S r64(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1106(-65);
  k1106.add(b0);
  zf::S res1107;
  if (rt.look(k1106, res1107)) return res1107;
  const zf::S s1109 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1108;
  {
    zf::Acc acc1113(st);
    for (zf::Arcs it1110(st, s1109); it1110.next();) {
      rt.tick();
      const zf::Label h1111 = it1110.label;
      const zf::S t1112 = it1110.target;
      const zf::S s1115 = r68(rt, t1112);
      const zf::S r1114 = s1115;
      acc1113.add(r1114);
    }
    s1108 = acc1113.done();
  }
  const zf::S s1117 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1116;
  {
    zf::Acc acc1121(st);
    for (zf::Arcs it1118(st, s1117); it1118.next();) {
      rt.tick();
      const zf::Label h1119 = it1118.label;
      const zf::S t1120 = it1118.target;
      const zf::S r1122 = t1120;
      acc1121.add(r1122);
    }
    s1116 = acc1121.done();
  }
  res1107 = zf::mat(st, zf::uni(zf::base(s1108), zf::base(s1116)));
  rt.keep(k1106, res1107);
  return res1107;
}
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1123(-66);
  k1123.add(a0);
  k1123.add(a1);
  k1123.add(b0);
  zf::S res1124;
  if (rt.look(k1123, res1124)) return res1124;
  const zf::S s1126 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1132 = zf::Path::cat(a0, K[2]);
  zf::S s1125;
  {
    zf::Acc acc1130(st);
    for (zf::Arcs it1127(st, s1126); it1127.next();) {
      rt.tick();
      const zf::Label h1128 = it1127.label;
      const zf::S t1129 = it1127.target;
      const zf::S s1133 = r70(rt, p1132, a1, t1129);
      const zf::S r1131 = s1133;
      acc1130.add(r1131);
    }
    s1125 = acc1130.done();
  }
  const zf::S s1135 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1141 = zf::Path::cat(a0, K[3]);
  zf::S s1134;
  {
    zf::Acc acc1139(st);
    for (zf::Arcs it1136(st, s1135); it1136.next();) {
      rt.tick();
      const zf::Label h1137 = it1136.label;
      const zf::S t1138 = it1136.target;
      const zf::S s1142 = r71(rt, p1141, a1, t1138);
      const zf::S r1140 = s1142;
      acc1139.add(r1140);
    }
    s1134 = acc1139.done();
  }
  res1124 = zf::mat(st, zf::uni(zf::base(s1125), zf::base(s1134)));
  rt.keep(k1123, res1124);
  return res1124;
}
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1143(-67);
  k1143.add(a0);
  k1143.add(a1);
  k1143.add(b0);
  zf::S res1144;
  if (rt.look(k1143, res1144)) return res1144;
  const zf::S s1146 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1152 = zf::Path::cat(a0, K[2]);
  zf::S s1145;
  {
    zf::Acc acc1150(st);
    for (zf::Arcs it1147(st, s1146); it1147.next();) {
      rt.tick();
      const zf::Label h1148 = it1147.label;
      const zf::S t1149 = it1147.target;
      const zf::S s1153 = r70(rt, p1152, a1, t1149);
      const zf::S r1151 = s1153;
      acc1150.add(r1151);
    }
    s1145 = acc1150.done();
  }
  const zf::S s1155 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1161 = zf::Path::cat(a0, K[3]);
  zf::S s1154;
  {
    zf::Acc acc1159(st);
    for (zf::Arcs it1156(st, s1155); it1156.next();) {
      rt.tick();
      const zf::Label h1157 = it1156.label;
      const zf::S t1158 = it1156.target;
      const zf::S s1162 = r47(rt, p1161, a1, t1158);
      const zf::S r1160 = s1162;
      acc1159.add(r1160);
    }
    s1154 = acc1159.done();
  }
  res1144 = zf::mat(st, zf::uni(zf::base(s1145), zf::base(s1154)));
  rt.keep(k1143, res1144);
  return res1144;
}
static zf::S r67(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1163(-68);
  k1163.add(a0);
  k1163.add(b0);
  k1163.add(b1);
  k1163.add(b2);
  k1163.add(b3);
  zf::S res1164;
  if (rt.look(k1163, res1164)) return res1164;
  const zf::S s1166 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1173 = zf::Path::cat(a0, K[3]);
  zf::S s1165;
  {
    zf::Acc acc1170(st);
    for (zf::Arcs it1167(st, s1166); it1167.next();) {
      rt.tick();
      const zf::Label h1168 = it1167.label;
      const zf::S t1169 = it1167.target;
      zf::Key k1172(1399392070);
      k1172.add(-1967238732);
      k1172.add(h1168);
      k1172.add(t1169);
      k1172.add(p1173);
      k1172.add(b1);
      k1172.add(b2);
      k1172.add(b3);
      zf::S r1171;
      if (!rt.look(k1172, r1171)) {
        const zf::S s1174 = r31(rt, p1173, t1169, b1, b2, b3);
        r1171 = s1174;
        rt.keep(k1172, r1171);
      }
      acc1170.add(r1171);
    }
    s1165 = acc1170.done();
  }
  res1164 = s1165;
  rt.keep(k1163, res1164);
  return res1164;
}
static zf::S r68(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1175(-69);
  k1175.add(b0);
  zf::S res1176;
  if (rt.look(k1175, res1176)) return res1176;
  const zf::S s1178 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1177;
  {
    zf::Acc acc1182(st);
    for (zf::Arcs it1179(st, s1178); it1179.next();) {
      rt.tick();
      const zf::Label h1180 = it1179.label;
      const zf::S t1181 = it1179.target;
      const zf::S s1184 = r72(rt, t1181);
      const zf::S r1183 = s1184;
      acc1182.add(r1183);
    }
    s1177 = acc1182.done();
  }
  const zf::S s1186 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1185;
  {
    zf::Acc acc1190(st);
    for (zf::Arcs it1187(st, s1186); it1187.next();) {
      rt.tick();
      const zf::Label h1188 = it1187.label;
      const zf::S t1189 = it1187.target;
      const zf::S s1192 = r73(rt, t1189);
      const zf::S r1191 = s1192;
      acc1190.add(r1191);
    }
    s1185 = acc1190.done();
  }
  res1176 = zf::mat(st, zf::uni(zf::base(s1177), zf::base(s1185)));
  rt.keep(k1175, res1176);
  return res1176;
}
static zf::S r69(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1193(-70);
  k1193.add(b0);
  zf::S res1194;
  if (rt.look(k1193, res1194)) return res1194;
  const zf::S s1196 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1195;
  {
    zf::Acc acc1200(st);
    for (zf::Arcs it1197(st, s1196); it1197.next();) {
      rt.tick();
      const zf::Label h1198 = it1197.label;
      const zf::S t1199 = it1197.target;
      const zf::S s1202 = r72(rt, t1199);
      const zf::S r1201 = s1202;
      acc1200.add(r1201);
    }
    s1195 = acc1200.done();
  }
  const zf::S s1204 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1203;
  {
    zf::Acc acc1208(st);
    for (zf::Arcs it1205(st, s1204); it1205.next();) {
      rt.tick();
      const zf::Label h1206 = it1205.label;
      const zf::S t1207 = it1205.target;
      const zf::S r1209 = t1207;
      acc1208.add(r1209);
    }
    s1203 = acc1208.done();
  }
  res1194 = zf::mat(st, zf::uni(zf::base(s1195), zf::base(s1203)));
  rt.keep(k1193, res1194);
  return res1194;
}
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1210(-71);
  k1210.add(a0);
  k1210.add(a1);
  k1210.add(b0);
  zf::S res1211;
  if (rt.look(k1210, res1211)) return res1211;
  const zf::S s1213 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1219 = zf::Path::cat(a0, K[3]);
  zf::S s1212;
  {
    zf::Acc acc1217(st);
    for (zf::Arcs it1214(st, s1213); it1214.next();) {
      rt.tick();
      const zf::Label h1215 = it1214.label;
      const zf::S t1216 = it1214.target;
      const zf::S s1220 = r74(rt, p1219, a1, t1216);
      const zf::S r1218 = s1220;
      acc1217.add(r1218);
    }
    s1212 = acc1217.done();
  }
  res1211 = s1212;
  rt.keep(k1210, res1211);
  return res1211;
}
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1221(-72);
  k1221.add(a0);
  k1221.add(a1);
  k1221.add(b0);
  zf::S res1222;
  if (rt.look(k1221, res1222)) return res1222;
  const zf::S s1224 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1230 = zf::Path::cat(a0, K[3]);
  zf::S s1223;
  {
    zf::Acc acc1228(st);
    for (zf::Arcs it1225(st, s1224); it1225.next();) {
      rt.tick();
      const zf::Label h1226 = it1225.label;
      const zf::S t1227 = it1225.target;
      const zf::S s1231 = r47(rt, p1230, a1, t1227);
      const zf::S r1229 = s1231;
      acc1228.add(r1229);
    }
    s1223 = acc1228.done();
  }
  res1222 = s1223;
  rt.keep(k1221, res1222);
  return res1222;
}
static zf::S r72(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1232(-73);
  k1232.add(b0);
  zf::S res1233;
  if (rt.look(k1232, res1233)) return res1233;
  const zf::S s1235 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1234;
  {
    zf::Acc acc1239(st);
    for (zf::Arcs it1236(st, s1235); it1236.next();) {
      rt.tick();
      const zf::Label h1237 = it1236.label;
      const zf::S t1238 = it1236.target;
      const zf::S s1241 = r75(rt, t1238);
      const zf::S r1240 = s1241;
      acc1239.add(r1240);
    }
    s1234 = acc1239.done();
  }
  const zf::S s1243 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1242;
  {
    zf::Acc acc1247(st);
    for (zf::Arcs it1244(st, s1243); it1244.next();) {
      rt.tick();
      const zf::Label h1245 = it1244.label;
      const zf::S t1246 = it1244.target;
      const zf::S s1249 = r76(rt, t1246);
      const zf::S r1248 = s1249;
      acc1247.add(r1248);
    }
    s1242 = acc1247.done();
  }
  res1233 = zf::mat(st, zf::uni(zf::base(s1234), zf::base(s1242)));
  rt.keep(k1232, res1233);
  return res1233;
}
static zf::S r73(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1250(-74);
  k1250.add(b0);
  zf::S res1251;
  if (rt.look(k1250, res1251)) return res1251;
  const zf::S s1253 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s1252;
  {
    zf::Acc acc1257(st);
    for (zf::Arcs it1254(st, s1253); it1254.next();) {
      rt.tick();
      const zf::Label h1255 = it1254.label;
      const zf::S t1256 = it1254.target;
      const zf::S s1259 = r75(rt, t1256);
      const zf::S r1258 = s1259;
      acc1257.add(r1258);
    }
    s1252 = acc1257.done();
  }
  const zf::S s1261 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1260;
  {
    zf::Acc acc1265(st);
    for (zf::Arcs it1262(st, s1261); it1262.next();) {
      rt.tick();
      const zf::Label h1263 = it1262.label;
      const zf::S t1264 = it1262.target;
      const zf::S r1266 = t1264;
      acc1265.add(r1266);
    }
    s1260 = acc1265.done();
  }
  res1251 = zf::mat(st, zf::uni(zf::base(s1252), zf::base(s1260)));
  rt.keep(k1250, res1251);
  return res1251;
}
static zf::S r74(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1267(-75);
  k1267.add(a0);
  k1267.add(a1);
  k1267.add(b0);
  zf::S res1268;
  if (rt.look(k1267, res1268)) return res1268;
  const zf::S s1270 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1276 = zf::Path::cat(a0, K[3]);
  zf::S s1269;
  {
    zf::Acc acc1274(st);
    for (zf::Arcs it1271(st, s1270); it1271.next();) {
      rt.tick();
      const zf::Label h1272 = it1271.label;
      const zf::S t1273 = it1271.target;
      const zf::S s1277 = r47(rt, p1276, a1, t1273);
      const zf::S r1275 = s1277;
      acc1274.add(r1275);
    }
    s1269 = acc1274.done();
  }
  res1268 = s1269;
  rt.keep(k1267, res1268);
  return res1268;
}
static zf::S r75(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1278(-76);
  k1278.add(b0);
  zf::S res1279;
  if (rt.look(k1278, res1279)) return res1279;
  const zf::S s1281 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1280;
  {
    zf::Acc acc1285(st);
    for (zf::Arcs it1282(st, s1281); it1282.next();) {
      rt.tick();
      const zf::Label h1283 = it1282.label;
      const zf::S t1284 = it1282.target;
      const zf::S s1287 = r77(rt, t1284);
      const zf::S r1286 = s1287;
      acc1285.add(r1286);
    }
    s1280 = acc1285.done();
  }
  res1279 = s1280;
  rt.keep(k1278, res1279);
  return res1279;
}
static zf::S r76(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1288(-77);
  k1288.add(b0);
  zf::S res1289;
  if (rt.look(k1288, res1289)) return res1289;
  const zf::S s1291 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1290;
  {
    zf::Acc acc1295(st);
    for (zf::Arcs it1292(st, s1291); it1292.next();) {
      rt.tick();
      const zf::Label h1293 = it1292.label;
      const zf::S t1294 = it1292.target;
      const zf::S r1296 = t1294;
      acc1295.add(r1296);
    }
    s1290 = acc1295.done();
  }
  res1289 = s1290;
  rt.keep(k1288, res1289);
  return res1289;
}
static zf::S r77(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1297(-78);
  k1297.add(b0);
  zf::S res1298;
  if (rt.look(k1297, res1298)) return res1298;
  const zf::S s1300 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1299;
  {
    zf::Acc acc1304(st);
    for (zf::Arcs it1301(st, s1300); it1301.next();) {
      rt.tick();
      const zf::Label h1302 = it1301.label;
      const zf::S t1303 = it1301.target;
      const zf::S r1305 = t1303;
      acc1304.add(r1305);
    }
    s1299 = acc1304.done();
  }
  res1298 = s1299;
  rt.keep(k1297, res1298);
  return res1298;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[0]);
  const zf::S s2 = r0(rt, K[1], s1);
  const zf::S s3 = r1(rt, K[1], s1);
  const zf::S s4 = r2(rt, K[1], s2);
  const zf::S s5 = r3(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s3), zf::base(s4))));
  return s5;
}
}

static const zf::Program programs[] = {
  {"32d0bdca302e8c6d0a82", &p0::run, 4, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
