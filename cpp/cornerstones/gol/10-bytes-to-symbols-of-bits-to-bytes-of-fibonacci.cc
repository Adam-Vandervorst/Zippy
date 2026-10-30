// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key d5b29b1f78950fbee8f0
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "01.01"
//   K[2] = "00"
//   K[3] = "01"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k5(-1);
  k5.add(a0);
  k5.add(b0);
  k5.add(b1);
  zf::S res6;
  if (rt.look(k5, res6)) return res6;
  const zf::S s8 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p15 = zf::Path::cat(a0, K[2]);
  zf::S s7;
  {
    zf::Acc acc12(st);
    for (zf::Arcs it9(st, s8); it9.next();) {
      rt.tick();
      const zf::Label h10 = it9.label;
      const zf::S t11 = it9.target;
      zf::Key k14(2143757245);
      k14.add(-1477209235);
      k14.add(h10);
      k14.add(t11);
      k14.add(p15);
      k14.add(b1);
      zf::S r13;
      if (!rt.look(k14, r13)) {
        const zf::S s16 = r0(rt, p15, t11, b1);
        r13 = s16;
        rt.keep(k14, r13);
      }
      acc12.add(r13);
    }
    s7 = acc12.done();
  }
  const zf::S s18 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p25 = zf::Path::cat(a0, K[3]);
  zf::S s17;
  {
    zf::Acc acc22(st);
    for (zf::Arcs it19(st, s18); it19.next();) {
      rt.tick();
      const zf::Label h20 = it19.label;
      const zf::S t21 = it19.target;
      zf::Key k24(-1917006553);
      k24.add(-1141565004);
      k24.add(h20);
      k24.add(t21);
      k24.add(p25);
      k24.add(b1);
      zf::S r23;
      if (!rt.look(k24, r23)) {
        const zf::S s26 = r3(rt, p25, t21, b1);
        r23 = s26;
        rt.keep(k24, r23);
      }
      acc22.add(r23);
    }
    s17 = acc22.done();
  }
  res6 = zf::mat(st, zf::uni(zf::base(s7), zf::base(s17)));
  rt.keep(k5, res6);
  return res6;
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
  const zf::Path p36 = zf::Path::cat(a0, K[2]);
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
  const zf::S s39 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p45 = zf::Path::cat(a0, K[3]);
  zf::S s38;
  {
    zf::Acc acc43(st);
    for (zf::Arcs it40(st, s39); it40.next();) {
      rt.tick();
      const zf::Label h41 = it40.label;
      const zf::S t42 = it40.target;
      const zf::S s46 = r4(rt, p45, t42);
      const zf::S r44 = s46;
      acc43.add(r44);
    }
    s38 = acc43.done();
  }
  res28 = zf::mat(st, zf::uni(zf::base(s29), zf::base(s38)));
  rt.keep(k27, res28);
  return res28;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k47(-3);
  k47.add(a0);
  k47.add(b0);
  k47.add(b1);
  zf::S res48;
  if (rt.look(k47, res48)) return res48;
  const zf::S s50 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p57 = zf::Path::cat(a0, K[2]);
  zf::S s49;
  {
    zf::Acc acc54(st);
    for (zf::Arcs it51(st, s50); it51.next();) {
      rt.tick();
      const zf::Label h52 = it51.label;
      const zf::S t53 = it51.target;
      zf::Key k56(1622109855);
      k56.add(1010666647);
      k56.add(h52);
      k56.add(t53);
      k56.add(p57);
      k56.add(b1);
      zf::S r55;
      if (!rt.look(k56, r55)) {
        const zf::S s58 = r2(rt, p57, t53, b1);
        r55 = s58;
        rt.keep(k56, r55);
      }
      acc54.add(r55);
    }
    s49 = acc54.done();
  }
  const zf::S s60 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p67 = zf::Path::cat(a0, K[3]);
  zf::S s59;
  {
    zf::Acc acc64(st);
    for (zf::Arcs it61(st, s60); it61.next();) {
      rt.tick();
      const zf::Label h62 = it61.label;
      const zf::S t63 = it61.target;
      zf::Key k66(-854050321);
      k66.add(1219551453);
      k66.add(h62);
      k66.add(t63);
      k66.add(p67);
      k66.add(b1);
      zf::S r65;
      if (!rt.look(k66, r65)) {
        const zf::S s68 = r5(rt, p67, t63, b1);
        r65 = s68;
        rt.keep(k66, r65);
      }
      acc64.add(r65);
    }
    s59 = acc64.done();
  }
  res48 = zf::mat(st, zf::uni(zf::base(s49), zf::base(s59)));
  rt.keep(k47, res48);
  return res48;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k69(-4);
  k69.add(a0);
  k69.add(b0);
  k69.add(b1);
  zf::S res70;
  if (rt.look(k69, res70)) return res70;
  const zf::S s72 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p79 = zf::Path::cat(a0, K[2]);
  zf::S s71;
  {
    zf::Acc acc76(st);
    for (zf::Arcs it73(st, s72); it73.next();) {
      rt.tick();
      const zf::Label h74 = it73.label;
      const zf::S t75 = it73.target;
      zf::Key k78(-1087237233);
      k78.add(1541193620);
      k78.add(h74);
      k78.add(t75);
      k78.add(p79);
      k78.add(b1);
      zf::S r77;
      if (!rt.look(k78, r77)) {
        const zf::S s80 = r0(rt, p79, t75, b1);
        r77 = s80;
        rt.keep(k78, r77);
      }
      acc76.add(r77);
    }
    s71 = acc76.done();
  }
  const zf::S s82 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p89 = zf::Path::cat(a0, K[3]);
  zf::S s81;
  {
    zf::Acc acc86(st);
    for (zf::Arcs it83(st, s82); it83.next();) {
      rt.tick();
      const zf::Label h84 = it83.label;
      const zf::S t85 = it83.target;
      zf::Key k88(-2104133110);
      k88.add(-560722916);
      k88.add(h84);
      k88.add(t85);
      k88.add(p89);
      k88.add(b1);
      zf::S r87;
      if (!rt.look(k88, r87)) {
        const zf::S s90 = r6(rt, p89, t85, b1);
        r87 = s90;
        rt.keep(k88, r87);
      }
      acc86.add(r87);
    }
    s81 = acc86.done();
  }
  res70 = zf::mat(st, zf::uni(zf::base(s71), zf::base(s81)));
  rt.keep(k69, res70);
  return res70;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k91(-5);
  k91.add(a0);
  k91.add(b0);
  zf::S res92;
  if (rt.look(k91, res92)) return res92;
  const zf::S s94 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p100 = zf::Path::cat(a0, K[2]);
  zf::S s93;
  {
    zf::Acc acc98(st);
    for (zf::Arcs it95(st, s94); it95.next();) {
      rt.tick();
      const zf::Label h96 = it95.label;
      const zf::S t97 = it95.target;
      const zf::S s101 = r1(rt, p100, t97);
      const zf::S r99 = s101;
      acc98.add(r99);
    }
    s93 = acc98.done();
  }
  const zf::S s103 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p109 = zf::Path::cat(a0, K[3]);
  zf::S s102;
  {
    zf::Acc acc107(st);
    for (zf::Arcs it104(st, s103); it104.next();) {
      rt.tick();
      const zf::Label h105 = it104.label;
      const zf::S t106 = it104.target;
      const zf::S s110 = r7(rt, p109, t106);
      const zf::S r108 = s110;
      acc107.add(r108);
    }
    s102 = acc107.done();
  }
  res92 = zf::mat(st, zf::uni(zf::base(s93), zf::base(s102)));
  rt.keep(k91, res92);
  return res92;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k111(-6);
  k111.add(a0);
  k111.add(b0);
  k111.add(b1);
  zf::S res112;
  if (rt.look(k111, res112)) return res112;
  const zf::S s114 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p121 = zf::Path::cat(a0, K[2]);
  zf::S s113;
  {
    zf::Acc acc118(st);
    for (zf::Arcs it115(st, s114); it115.next();) {
      rt.tick();
      const zf::Label h116 = it115.label;
      const zf::S t117 = it115.target;
      zf::Key k120(-131515809);
      k120.add(2052311372);
      k120.add(h116);
      k120.add(t117);
      k120.add(p121);
      k120.add(b1);
      zf::S r119;
      if (!rt.look(k120, r119)) {
        const zf::S s122 = r2(rt, p121, t117, b1);
        r119 = s122;
        rt.keep(k120, r119);
      }
      acc118.add(r119);
    }
    s113 = acc118.done();
  }
  const zf::S s124 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p131 = zf::Path::cat(a0, K[3]);
  zf::S s123;
  {
    zf::Acc acc128(st);
    for (zf::Arcs it125(st, s124); it125.next();) {
      rt.tick();
      const zf::Label h126 = it125.label;
      const zf::S t127 = it125.target;
      zf::Key k130(1324978606);
      k130.add(1039707732);
      k130.add(h126);
      k130.add(t127);
      k130.add(p131);
      k130.add(b1);
      zf::S r129;
      if (!rt.look(k130, r129)) {
        const zf::S s132 = r8(rt, p131, t127, b1);
        r129 = s132;
        rt.keep(k130, r129);
      }
      acc128.add(r129);
    }
    s123 = acc128.done();
  }
  res112 = zf::mat(st, zf::uni(zf::base(s113), zf::base(s123)));
  rt.keep(k111, res112);
  return res112;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k133(-7);
  k133.add(a0);
  k133.add(b0);
  k133.add(b1);
  zf::S res134;
  if (rt.look(k133, res134)) return res134;
  const zf::S s135 = r9(rt, K[0], a0, b0, b1);
  res134 = s135;
  rt.keep(k133, res134);
  return res134;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k136(-8);
  k136.add(a0);
  k136.add(b0);
  zf::S res137;
  if (rt.look(k136, res137)) return res137;
  const zf::S s138 = r10(rt, K[0], a0, b0);
  res137 = s138;
  rt.keep(k136, res137);
  return res137;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k139(-9);
  k139.add(a0);
  k139.add(b0);
  k139.add(b1);
  zf::S res140;
  if (rt.look(k139, res140)) return res140;
  const zf::S s141 = r11(rt, K[0], a0, b0, b1);
  res140 = s141;
  rt.keep(k139, res140);
  return res140;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k142(-10);
  k142.add(a0);
  k142.add(a1);
  k142.add(b0);
  k142.add(b1);
  zf::S res143;
  if (rt.look(k142, res143)) return res143;
  const zf::S s145 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p152 = zf::Path::cat(a0, K[2]);
  zf::S s144;
  {
    zf::Acc acc149(st);
    for (zf::Arcs it146(st, s145); it146.next();) {
      rt.tick();
      const zf::Label h147 = it146.label;
      const zf::S t148 = it146.target;
      zf::Key k151(-113720913);
      k151.add(-1670702737);
      k151.add(h147);
      k151.add(t148);
      k151.add(p152);
      k151.add(a1);
      k151.add(b1);
      zf::S r150;
      if (!rt.look(k151, r150)) {
        const zf::S s153 = r9(rt, p152, a1, t148, b1);
        r150 = s153;
        rt.keep(k151, r150);
      }
      acc149.add(r150);
    }
    s144 = acc149.done();
  }
  const zf::S s155 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p162 = zf::Path::cat(a0, K[3]);
  zf::S s154;
  {
    zf::Acc acc159(st);
    for (zf::Arcs it156(st, s155); it156.next();) {
      rt.tick();
      const zf::Label h157 = it156.label;
      const zf::S t158 = it156.target;
      zf::Key k161(618527671);
      k161.add(1053958373);
      k161.add(h157);
      k161.add(t158);
      k161.add(p162);
      k161.add(a1);
      k161.add(b1);
      zf::S r160;
      if (!rt.look(k161, r160)) {
        const zf::S s163 = r12(rt, p162, a1, t158, b1);
        r160 = s163;
        rt.keep(k161, r160);
      }
      acc159.add(r160);
    }
    s154 = acc159.done();
  }
  res143 = zf::mat(st, zf::uni(zf::base(s144), zf::base(s154)));
  rt.keep(k142, res143);
  return res143;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k164(-11);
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
      const zf::S s174 = r10(rt, p173, a1, t170);
      const zf::S r172 = s174;
      acc171.add(r172);
    }
    s166 = acc171.done();
  }
  const zf::S s176 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p182 = zf::Path::cat(a0, K[3]);
  zf::S s175;
  {
    zf::Acc acc180(st);
    for (zf::Arcs it177(st, s176); it177.next();) {
      rt.tick();
      const zf::Label h178 = it177.label;
      const zf::S t179 = it177.target;
      const zf::S s183 = r13(rt, p182, a1, t179);
      const zf::S r181 = s183;
      acc180.add(r181);
    }
    s175 = acc180.done();
  }
  res165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s175)));
  rt.keep(k164, res165);
  return res165;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k184(-12);
  k184.add(a0);
  k184.add(a1);
  k184.add(b0);
  k184.add(b1);
  zf::S res185;
  if (rt.look(k184, res185)) return res185;
  const zf::S s187 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p194 = zf::Path::cat(a0, K[2]);
  zf::S s186;
  {
    zf::Acc acc191(st);
    for (zf::Arcs it188(st, s187); it188.next();) {
      rt.tick();
      const zf::Label h189 = it188.label;
      const zf::S t190 = it188.target;
      zf::Key k193(-555710791);
      k193.add(1204826857);
      k193.add(h189);
      k193.add(t190);
      k193.add(p194);
      k193.add(a1);
      k193.add(b1);
      zf::S r192;
      if (!rt.look(k193, r192)) {
        const zf::S s195 = r11(rt, p194, a1, t190, b1);
        r192 = s195;
        rt.keep(k193, r192);
      }
      acc191.add(r192);
    }
    s186 = acc191.done();
  }
  const zf::S s197 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p204 = zf::Path::cat(a0, K[3]);
  zf::S s196;
  {
    zf::Acc acc201(st);
    for (zf::Arcs it198(st, s197); it198.next();) {
      rt.tick();
      const zf::Label h199 = it198.label;
      const zf::S t200 = it198.target;
      zf::Key k203(176537792);
      k203.add(-365479329);
      k203.add(h199);
      k203.add(t200);
      k203.add(p204);
      k203.add(a1);
      k203.add(b1);
      zf::S r202;
      if (!rt.look(k203, r202)) {
        const zf::S s205 = r14(rt, p204, a1, t200, b1);
        r202 = s205;
        rt.keep(k203, r202);
      }
      acc201.add(r202);
    }
    s196 = acc201.done();
  }
  res185 = zf::mat(st, zf::uni(zf::base(s186), zf::base(s196)));
  rt.keep(k184, res185);
  return res185;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k206(-13);
  k206.add(a0);
  k206.add(a1);
  k206.add(b0);
  k206.add(b1);
  zf::S res207;
  if (rt.look(k206, res207)) return res207;
  const zf::S s209 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p216 = zf::Path::cat(a0, K[2]);
  zf::S s208;
  {
    zf::Acc acc213(st);
    for (zf::Arcs it210(st, s209); it210.next();) {
      rt.tick();
      const zf::Label h211 = it210.label;
      const zf::S t212 = it210.target;
      zf::Key k215(-1429715392);
      k215.add(1115964869);
      k215.add(h211);
      k215.add(t212);
      k215.add(p216);
      k215.add(a1);
      k215.add(b1);
      zf::S r214;
      if (!rt.look(k215, r214)) {
        const zf::S s217 = r9(rt, p216, a1, t212, b1);
        r214 = s217;
        rt.keep(k215, r214);
      }
      acc213.add(r214);
    }
    s208 = acc213.done();
  }
  const zf::S s219 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p226 = zf::Path::cat(a0, K[3]);
  zf::S s218;
  {
    zf::Acc acc223(st);
    for (zf::Arcs it220(st, s219); it220.next();) {
      rt.tick();
      const zf::Label h221 = it220.label;
      const zf::S t222 = it220.target;
      zf::Key k225(1107857807);
      k225.add(-843770803);
      k225.add(h221);
      k225.add(t222);
      k225.add(p226);
      k225.add(a1);
      k225.add(b1);
      zf::S r224;
      if (!rt.look(k225, r224)) {
        const zf::S s227 = r15(rt, p226, a1, t222, b1);
        r224 = s227;
        rt.keep(k225, r224);
      }
      acc223.add(r224);
    }
    s218 = acc223.done();
  }
  res207 = zf::mat(st, zf::uni(zf::base(s208), zf::base(s218)));
  rt.keep(k206, res207);
  return res207;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k228(-14);
  k228.add(a0);
  k228.add(a1);
  k228.add(b0);
  zf::S res229;
  if (rt.look(k228, res229)) return res229;
  const zf::S s231 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p237 = zf::Path::cat(a0, K[2]);
  zf::S s230;
  {
    zf::Acc acc235(st);
    for (zf::Arcs it232(st, s231); it232.next();) {
      rt.tick();
      const zf::Label h233 = it232.label;
      const zf::S t234 = it232.target;
      const zf::S s238 = r10(rt, p237, a1, t234);
      const zf::S r236 = s238;
      acc235.add(r236);
    }
    s230 = acc235.done();
  }
  const zf::S s240 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p246 = zf::Path::cat(a0, K[3]);
  zf::S s239;
  {
    zf::Acc acc244(st);
    for (zf::Arcs it241(st, s240); it241.next();) {
      rt.tick();
      const zf::Label h242 = it241.label;
      const zf::S t243 = it241.target;
      const zf::S s247 = r16(rt, p246, a1, t243);
      const zf::S r245 = s247;
      acc244.add(r245);
    }
    s239 = acc244.done();
  }
  res229 = zf::mat(st, zf::uni(zf::base(s230), zf::base(s239)));
  rt.keep(k228, res229);
  return res229;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k248(-15);
  k248.add(a0);
  k248.add(a1);
  k248.add(b0);
  k248.add(b1);
  zf::S res249;
  if (rt.look(k248, res249)) return res249;
  const zf::S s251 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p258 = zf::Path::cat(a0, K[2]);
  zf::S s250;
  {
    zf::Acc acc255(st);
    for (zf::Arcs it252(st, s251); it252.next();) {
      rt.tick();
      const zf::Label h253 = it252.label;
      const zf::S t254 = it252.target;
      zf::Key k257(-1871705271);
      k257.add(-303472833);
      k257.add(h253);
      k257.add(t254);
      k257.add(p258);
      k257.add(a1);
      k257.add(b1);
      zf::S r256;
      if (!rt.look(k257, r256)) {
        const zf::S s259 = r11(rt, p258, a1, t254, b1);
        r256 = s259;
        rt.keep(k257, r256);
      }
      acc255.add(r256);
    }
    s250 = acc255.done();
  }
  const zf::S s261 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p268 = zf::Path::cat(a0, K[3]);
  zf::S s260;
  {
    zf::Acc acc265(st);
    for (zf::Arcs it262(st, s261); it262.next();) {
      rt.tick();
      const zf::Label h263 = it262.label;
      const zf::S t264 = it262.target;
      zf::Key k267(2030479963);
      k267.add(1858554439);
      k267.add(h263);
      k267.add(t264);
      k267.add(p268);
      k267.add(a1);
      k267.add(b1);
      zf::S r266;
      if (!rt.look(k267, r266)) {
        const zf::S s269 = r17(rt, p268, a1, t264, b1);
        r266 = s269;
        rt.keep(k267, r266);
      }
      acc265.add(r266);
    }
    s260 = acc265.done();
  }
  res249 = zf::mat(st, zf::uni(zf::base(s250), zf::base(s260)));
  rt.keep(k248, res249);
  return res249;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k270(-16);
  k270.add(a0);
  k270.add(a1);
  k270.add(b0);
  k270.add(b1);
  zf::S res271;
  if (rt.look(k270, res271)) return res271;
  const zf::S s272 = r18(rt, a1, a0);
  const zf::S s273 = st.unwrap(b1, K[1]);
  const zf::S s274 = zf::mat(st, zf::inter(zf::base(s272), zf::base(s273)));
  const zf::S s275 = st.range(s274, 2, 3);
  const zf::S s276 = r19(rt, a1, a0, s275);
  const zf::S s277 = st.range(s274, 3, 4);
  const zf::S s278 = r19(rt, a1, a0, s277);
  res271 = zf::mat(st, zf::sub(zf::base(s276), zf::base(s278)));
  rt.keep(k270, res271);
  return res271;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k279(-17);
  k279.add(a0);
  k279.add(a1);
  k279.add(b0);
  zf::S res280;
  if (rt.look(k279, res280)) return res280;
  const zf::S s281 = r18(rt, a1, a0);
  res280 = s281;
  rt.keep(k279, res280);
  return res280;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k282(-18);
  k282.add(a0);
  k282.add(a1);
  k282.add(b0);
  k282.add(b1);
  zf::S res283;
  if (rt.look(k282, res283)) return res283;
  const zf::S s284 = r18(rt, a1, a0);
  const zf::S s285 = st.unwrap(b1, K[1]);
  const zf::S s286 = zf::mat(st, zf::inter(zf::base(s284), zf::base(s285)));
  const zf::S s287 = st.range(s286, 3, 4);
  const zf::S s288 = r19(rt, a1, a0, s287);
  const zf::S s289 = st.range(s286, 4, 5);
  const zf::S s290 = r19(rt, a1, a0, s289);
  res283 = zf::mat(st, zf::sub(zf::base(s288), zf::base(s290)));
  rt.keep(k282, res283);
  return res283;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k291(-19);
  k291.add(a0);
  k291.add(a1);
  zf::S res292;
  if (rt.look(k291, res292)) return res292;
  const zf::S s293 = st.unwrap(L[0], a0);
  const zf::S s294 = st.unwrap(L[0], a1);
  const zf::S s295 = st.unwrap(L[1], a1);
  const zf::S s296 = st.unwrap(L[2], a1);
  const zf::S s297 = st.unwrap(L[1], a0);
  const zf::S s298 = st.unwrap(L[2], a0);
  res292 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s293), s294)), zf::mat(st, zf::cat(zf::base(s293), s295)), zf::mat(st, zf::cat(zf::base(s293), s296)), zf::mat(st, zf::cat(zf::base(s297), s294)), zf::mat(st, zf::cat(zf::base(s297), s295)), zf::mat(st, zf::cat(zf::base(s297), s296)), zf::mat(st, zf::cat(zf::base(s298), s294)), zf::mat(st, zf::cat(zf::base(s298), s295)), zf::mat(st, zf::cat(zf::base(s298), s296))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k291, res292);
  return res292;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k299(-20);
  k299.add(a0);
  k299.add(a1);
  k299.add(b0);
  zf::S res300;
  if (rt.look(k299, res300)) return res300;
  const zf::S s302 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s301;
  {
    zf::Acc acc306(st);
    for (zf::Arcs it303(st, s302); it303.next();) {
      rt.tick();
      const zf::Label h304 = it303.label;
      const zf::S t305 = it303.target;
      zf::Key k308(-1535270580);
      k308.add(-690909755);
      k308.add(h304);
      k308.add(t305);
      k308.add(a0);
      k308.add(a1);
      zf::S r307;
      if (!rt.look(k308, r307)) {
        const zf::S s309 = r19(rt, a0, a1, t305);
        r307 = s309;
        rt.keep(k308, r307);
      }
      acc306.add(r307);
    }
    s301 = acc306.done();
  }
  const zf::S s311 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s310;
  {
    zf::Acc acc315(st);
    for (zf::Arcs it312(st, s311); it312.next();) {
      rt.tick();
      const zf::Label h313 = it312.label;
      const zf::S t314 = it312.target;
      zf::Key k317(-1193037409);
      k317.add(902085853);
      k317.add(h313);
      k317.add(t314);
      k317.add(a0);
      k317.add(a1);
      zf::S r316;
      if (!rt.look(k317, r316)) {
        const zf::S s318 = r20(rt, a0, a1, t314);
        r316 = s318;
        rt.keep(k317, r316);
      }
      acc315.add(r316);
    }
    s310 = acc315.done();
  }
  res300 = zf::mat(st, zf::uni(zf::base(s301), zf::base(s310)));
  rt.keep(k299, res300);
  return res300;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k319(-21);
  k319.add(a0);
  k319.add(a1);
  k319.add(b0);
  zf::S res320;
  if (rt.look(k319, res320)) return res320;
  const zf::S s322 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s321;
  {
    zf::Acc acc326(st);
    for (zf::Arcs it323(st, s322); it323.next();) {
      rt.tick();
      const zf::Label h324 = it323.label;
      const zf::S t325 = it323.target;
      zf::Key k328(1113305860);
      k328.add(-2094233621);
      k328.add(h324);
      k328.add(t325);
      k328.add(a0);
      k328.add(a1);
      zf::S r327;
      if (!rt.look(k328, r327)) {
        const zf::S s329 = r19(rt, a0, a1, t325);
        r327 = s329;
        rt.keep(k328, r327);
      }
      acc326.add(r327);
    }
    s321 = acc326.done();
  }
  const zf::S s331 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p338 = zf::Path::cat(a0, a1);
  zf::S s330;
  {
    zf::Acc acc335(st);
    for (zf::Arcs it332(st, s331); it332.next();) {
      rt.tick();
      const zf::Label h333 = it332.label;
      const zf::S t334 = it332.target;
      zf::Key k337(-681356693);
      k337.add(392455965);
      k337.add(h333);
      k337.add(t334);
      k337.add(p338);
      zf::S r336;
      if (!rt.look(k337, r336)) {
        r336 = zf::mat(st, zf::single(st, p338));
        rt.keep(k337, r336);
      }
      acc335.add(r336);
    }
    s330 = acc335.done();
  }
  res320 = zf::mat(st, zf::uni(zf::base(s321), zf::base(s330)));
  rt.keep(k319, res320);
  return res320;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[1]);
  const zf::S s2 = r0(rt, K[0], s1, M[0]);
  const zf::S s3 = r1(rt, K[0], s1);
  const zf::S s4 = r2(rt, K[0], s3, M[0]);
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s2), zf::base(s4)), K[1]));
}
}

static const zf::Program programs[] = {
  {"d5b29b1f78950fbee8f0", &p0::run, 4, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
