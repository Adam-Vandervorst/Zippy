// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 7d4d822aecf39889a485
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "1.1"
//   K[1] = "0"
//   K[2] = ""
//   K[3] = "1"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r49(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r50(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r55(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k39(-1);
  k39.add(a0);
  k39.add(b0);
  k39.add(b1);
  zf::S res40;
  if (rt.look(k39, res40)) return res40;
  const zf::S s42 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p48 = zf::Path::cat(a0, K[1]);
  zf::S s41;
  {
    zf::Acc acc46(st);
    for (zf::Arcs it43(st, s42); it43.next();) {
      rt.tick();
      const zf::Label h44 = it43.label;
      const zf::S t45 = it43.target;
      const zf::S s49 = r5(rt, p48, t45, b1);
      const zf::S r47 = s49;
      acc46.add(r47);
    }
    s41 = acc46.done();
  }
  const zf::S s51 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p57 = zf::Path::cat(a0, K[3]);
  zf::S s50;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, s51); it52.next();) {
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::S s58 = r6(rt, p57, t54, b1);
      const zf::S r56 = s58;
      acc55.add(r56);
    }
    s50 = acc55.done();
  }
  res40 = zf::mat(st, zf::uni(zf::base(s41), zf::base(s50)));
  rt.keep(k39, res40);
  return res40;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k59(-2);
  k59.add(a0);
  k59.add(b0);
  k59.add(b1);
  zf::S res60;
  if (rt.look(k59, res60)) return res60;
  const zf::S s62 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p68 = zf::Path::cat(a0, K[1]);
  zf::S s61;
  {
    zf::Acc acc66(st);
    for (zf::Arcs it63(st, s62); it63.next();) {
      rt.tick();
      const zf::Label h64 = it63.label;
      const zf::S t65 = it63.target;
      const zf::S s69 = r5(rt, p68, t65, b1);
      const zf::S r67 = s69;
      acc66.add(r67);
    }
    s61 = acc66.done();
  }
  const zf::S s71 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p77 = zf::Path::cat(a0, K[3]);
  zf::S s70;
  {
    zf::Acc acc75(st);
    for (zf::Arcs it72(st, s71); it72.next();) {
      rt.tick();
      const zf::Label h73 = it72.label;
      const zf::S t74 = it72.target;
      const zf::S s78 = r7(rt, p77, t74, b1);
      const zf::S r76 = s78;
      acc75.add(r76);
    }
    s70 = acc75.done();
  }
  res60 = zf::mat(st, zf::uni(zf::base(s61), zf::base(s70)));
  rt.keep(k59, res60);
  return res60;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k79(-3);
  k79.add(a0);
  k79.add(b0);
  zf::S res80;
  if (rt.look(k79, res80)) return res80;
  const zf::S s82 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p88 = zf::Path::cat(a0, K[1]);
  zf::S s81;
  {
    zf::Acc acc86(st);
    for (zf::Arcs it83(st, s82); it83.next();) {
      rt.tick();
      const zf::Label h84 = it83.label;
      const zf::S t85 = it83.target;
      const zf::S s89 = r8(rt, p88, t85);
      const zf::S r87 = s89;
      acc86.add(r87);
    }
    s81 = acc86.done();
  }
  const zf::S s91 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p97 = zf::Path::cat(a0, K[3]);
  zf::S s90;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, s91); it92.next();) {
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S s98 = r9(rt, p97, t94);
      const zf::S r96 = s98;
      acc95.add(r96);
    }
    s90 = acc95.done();
  }
  res80 = zf::mat(st, zf::uni(zf::base(s81), zf::base(s90)));
  rt.keep(k79, res80);
  return res80;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k99(-4);
  k99.add(a0);
  k99.add(b0);
  k99.add(b1);
  zf::S res100;
  if (rt.look(k99, res100)) return res100;
  const zf::S s102 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p108 = zf::Path::cat(a0, K[1]);
  zf::S s101;
  {
    zf::Acc acc106(st);
    for (zf::Arcs it103(st, s102); it103.next();) {
      rt.tick();
      const zf::Label h104 = it103.label;
      const zf::S t105 = it103.target;
      const zf::S s109 = r10(rt, p108, t105, b1);
      const zf::S r107 = s109;
      acc106.add(r107);
    }
    s101 = acc106.done();
  }
  const zf::S s111 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p117 = zf::Path::cat(a0, K[3]);
  zf::S s110;
  {
    zf::Acc acc115(st);
    for (zf::Arcs it112(st, s111); it112.next();) {
      rt.tick();
      const zf::Label h113 = it112.label;
      const zf::S t114 = it112.target;
      const zf::S s118 = r11(rt, p117, t114, b1);
      const zf::S r116 = s118;
      acc115.add(r116);
    }
    s110 = acc115.done();
  }
  res100 = zf::mat(st, zf::uni(zf::base(s101), zf::base(s110)));
  rt.keep(k99, res100);
  return res100;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k119(-5);
  k119.add(a0);
  k119.add(b0);
  k119.add(b1);
  zf::S res120;
  if (rt.look(k119, res120)) return res120;
  const zf::S s122 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p128 = zf::Path::cat(a0, K[1]);
  zf::S s121;
  {
    zf::Acc acc126(st);
    for (zf::Arcs it123(st, s122); it123.next();) {
      rt.tick();
      const zf::Label h124 = it123.label;
      const zf::S t125 = it123.target;
      const zf::S s129 = r10(rt, p128, t125, b1);
      const zf::S r127 = s129;
      acc126.add(r127);
    }
    s121 = acc126.done();
  }
  const zf::S s131 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p137 = zf::Path::cat(a0, K[3]);
  zf::S s130;
  {
    zf::Acc acc135(st);
    for (zf::Arcs it132(st, s131); it132.next();) {
      rt.tick();
      const zf::Label h133 = it132.label;
      const zf::S t134 = it132.target;
      const zf::S s138 = r12(rt, p137, t134, b1);
      const zf::S r136 = s138;
      acc135.add(r136);
    }
    s130 = acc135.done();
  }
  res120 = zf::mat(st, zf::uni(zf::base(s121), zf::base(s130)));
  rt.keep(k119, res120);
  return res120;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k139(-6);
  k139.add(a0);
  k139.add(b0);
  k139.add(b1);
  zf::S res140;
  if (rt.look(k139, res140)) return res140;
  const zf::S s142 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p148 = zf::Path::cat(a0, K[1]);
  zf::S s141;
  {
    zf::Acc acc146(st);
    for (zf::Arcs it143(st, s142); it143.next();) {
      rt.tick();
      const zf::Label h144 = it143.label;
      const zf::S t145 = it143.target;
      const zf::S s149 = r13(rt, p148, t145, b1);
      const zf::S r147 = s149;
      acc146.add(r147);
    }
    s141 = acc146.done();
  }
  const zf::S s151 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p157 = zf::Path::cat(a0, K[3]);
  zf::S s150;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, s151); it152.next();) {
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      const zf::S s158 = r14(rt, p157, t154, b1);
      const zf::S r156 = s158;
      acc155.add(r156);
    }
    s150 = acc155.done();
  }
  res140 = zf::mat(st, zf::uni(zf::base(s141), zf::base(s150)));
  rt.keep(k139, res140);
  return res140;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k159(-7);
  k159.add(a0);
  k159.add(b0);
  k159.add(b1);
  zf::S res160;
  if (rt.look(k159, res160)) return res160;
  const zf::S s162 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p168 = zf::Path::cat(a0, K[1]);
  zf::S s161;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, s162); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      const zf::S s169 = r13(rt, p168, t165, b1);
      const zf::S r167 = s169;
      acc166.add(r167);
    }
    s161 = acc166.done();
  }
  const zf::S s171 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p177 = zf::Path::cat(a0, K[3]);
  zf::S s170;
  {
    zf::Acc acc175(st);
    for (zf::Arcs it172(st, s171); it172.next();) {
      rt.tick();
      const zf::Label h173 = it172.label;
      const zf::S t174 = it172.target;
      const zf::S s178 = r7(rt, p177, t174, b1);
      const zf::S r176 = s178;
      acc175.add(r176);
    }
    s170 = acc175.done();
  }
  res160 = zf::mat(st, zf::uni(zf::base(s161), zf::base(s170)));
  rt.keep(k159, res160);
  return res160;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k179(-8);
  k179.add(a0);
  k179.add(b0);
  k179.add(b1);
  zf::S res180;
  if (rt.look(k179, res180)) return res180;
  const zf::S s182 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p188 = zf::Path::cat(K[2], K[1]);
  zf::S s181;
  {
    zf::Acc acc186(st);
    for (zf::Arcs it183(st, s182); it183.next();) {
      rt.tick();
      const zf::Label h184 = it183.label;
      const zf::S t185 = it183.target;
      const zf::S s189 = r15(rt, p188, a0, t185, b1);
      const zf::S r187 = s189;
      acc186.add(r187);
    }
    s181 = acc186.done();
  }
  const zf::S s191 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p197 = zf::Path::cat(K[2], K[3]);
  zf::S s190;
  {
    zf::Acc acc195(st);
    for (zf::Arcs it192(st, s191); it192.next();) {
      rt.tick();
      const zf::Label h193 = it192.label;
      const zf::S t194 = it192.target;
      const zf::S s198 = r16(rt, p197, a0, t194, b1);
      const zf::S r196 = s198;
      acc195.add(r196);
    }
    s190 = acc195.done();
  }
  res180 = zf::mat(st, zf::uni(zf::base(s181), zf::base(s190)));
  rt.keep(k179, res180);
  return res180;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k199(-9);
  k199.add(a0);
  k199.add(b0);
  zf::S res200;
  if (rt.look(k199, res200)) return res200;
  const zf::S s202 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p208 = zf::Path::cat(a0, K[1]);
  zf::S s201;
  {
    zf::Acc acc206(st);
    for (zf::Arcs it203(st, s202); it203.next();) {
      rt.tick();
      const zf::Label h204 = it203.label;
      const zf::S t205 = it203.target;
      const zf::S s209 = r17(rt, p208, t205);
      const zf::S r207 = s209;
      acc206.add(r207);
    }
    s201 = acc206.done();
  }
  const zf::S s211 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p217 = zf::Path::cat(a0, K[3]);
  zf::S s210;
  {
    zf::Acc acc215(st);
    for (zf::Arcs it212(st, s211); it212.next();) {
      rt.tick();
      const zf::Label h213 = it212.label;
      const zf::S t214 = it212.target;
      const zf::S s218 = r18(rt, p217, t214);
      const zf::S r216 = s218;
      acc215.add(r216);
    }
    s210 = acc215.done();
  }
  res200 = zf::mat(st, zf::uni(zf::base(s201), zf::base(s210)));
  rt.keep(k199, res200);
  return res200;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k219(-10);
  k219.add(a0);
  k219.add(b0);
  zf::S res220;
  if (rt.look(k219, res220)) return res220;
  const zf::S s222 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p228 = zf::Path::cat(a0, K[1]);
  zf::S s221;
  {
    zf::Acc acc226(st);
    for (zf::Arcs it223(st, s222); it223.next();) {
      rt.tick();
      const zf::Label h224 = it223.label;
      const zf::S t225 = it223.target;
      const zf::S s229 = r17(rt, p228, t225);
      const zf::S r227 = s229;
      acc226.add(r227);
    }
    s221 = acc226.done();
  }
  const zf::S s231 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p237 = zf::Path::cat(a0, K[3]);
  zf::S s230;
  {
    zf::Acc acc235(st);
    for (zf::Arcs it232(st, s231); it232.next();) {
      rt.tick();
      const zf::Label h233 = it232.label;
      const zf::S t234 = it232.target;
      const zf::S s238 = r19(rt, p237, t234);
      const zf::S r236 = s238;
      acc235.add(r236);
    }
    s230 = acc235.done();
  }
  res220 = zf::mat(st, zf::uni(zf::base(s221), zf::base(s230)));
  rt.keep(k219, res220);
  return res220;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k239(-11);
  k239.add(a0);
  k239.add(b0);
  k239.add(b1);
  zf::S res240;
  if (rt.look(k239, res240)) return res240;
  const zf::S s242 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p248 = zf::Path::cat(a0, K[1]);
  zf::S s241;
  {
    zf::Acc acc246(st);
    for (zf::Arcs it243(st, s242); it243.next();) {
      rt.tick();
      const zf::Label h244 = it243.label;
      const zf::S t245 = it243.target;
      const zf::S s249 = r20(rt, p248, t245, b1);
      const zf::S r247 = s249;
      acc246.add(r247);
    }
    s241 = acc246.done();
  }
  const zf::S s251 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p257 = zf::Path::cat(a0, K[3]);
  zf::S s250;
  {
    zf::Acc acc255(st);
    for (zf::Arcs it252(st, s251); it252.next();) {
      rt.tick();
      const zf::Label h253 = it252.label;
      const zf::S t254 = it252.target;
      const zf::S s258 = r21(rt, p257, t254, b1);
      const zf::S r256 = s258;
      acc255.add(r256);
    }
    s250 = acc255.done();
  }
  res240 = zf::mat(st, zf::uni(zf::base(s241), zf::base(s250)));
  rt.keep(k239, res240);
  return res240;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k259(-12);
  k259.add(a0);
  k259.add(b0);
  k259.add(b1);
  zf::S res260;
  if (rt.look(k259, res260)) return res260;
  const zf::S s262 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p268 = zf::Path::cat(a0, K[1]);
  zf::S s261;
  {
    zf::Acc acc266(st);
    for (zf::Arcs it263(st, s262); it263.next();) {
      rt.tick();
      const zf::Label h264 = it263.label;
      const zf::S t265 = it263.target;
      const zf::S s269 = r20(rt, p268, t265, b1);
      const zf::S r267 = s269;
      acc266.add(r267);
    }
    s261 = acc266.done();
  }
  const zf::S s271 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p277 = zf::Path::cat(a0, K[3]);
  zf::S s270;
  {
    zf::Acc acc275(st);
    for (zf::Arcs it272(st, s271); it272.next();) {
      rt.tick();
      const zf::Label h273 = it272.label;
      const zf::S t274 = it272.target;
      const zf::S s278 = r12(rt, p277, t274, b1);
      const zf::S r276 = s278;
      acc275.add(r276);
    }
    s270 = acc275.done();
  }
  res260 = zf::mat(st, zf::uni(zf::base(s261), zf::base(s270)));
  rt.keep(k259, res260);
  return res260;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k279(-13);
  k279.add(a0);
  k279.add(b0);
  k279.add(b1);
  zf::S res280;
  if (rt.look(k279, res280)) return res280;
  const zf::S s282 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p288 = zf::Path::cat(K[2], K[1]);
  zf::S s281;
  {
    zf::Acc acc286(st);
    for (zf::Arcs it283(st, s282); it283.next();) {
      rt.tick();
      const zf::Label h284 = it283.label;
      const zf::S t285 = it283.target;
      const zf::S s289 = r22(rt, p288, a0, t285, b1);
      const zf::S r287 = s289;
      acc286.add(r287);
    }
    s281 = acc286.done();
  }
  const zf::S s291 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p297 = zf::Path::cat(K[2], K[3]);
  zf::S s290;
  {
    zf::Acc acc295(st);
    for (zf::Arcs it292(st, s291); it292.next();) {
      rt.tick();
      const zf::Label h293 = it292.label;
      const zf::S t294 = it292.target;
      const zf::S s298 = r23(rt, p297, a0, t294, b1);
      const zf::S r296 = s298;
      acc295.add(r296);
    }
    s290 = acc295.done();
  }
  res280 = zf::mat(st, zf::uni(zf::base(s281), zf::base(s290)));
  rt.keep(k279, res280);
  return res280;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k299(-14);
  k299.add(a0);
  k299.add(b0);
  k299.add(b1);
  zf::S res300;
  if (rt.look(k299, res300)) return res300;
  const zf::S s302 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p308 = zf::Path::cat(a0, K[1]);
  zf::S s301;
  {
    zf::Acc acc306(st);
    for (zf::Arcs it303(st, s302); it303.next();) {
      rt.tick();
      const zf::Label h304 = it303.label;
      const zf::S t305 = it303.target;
      const zf::S s309 = r24(rt, p308, t305, b1);
      const zf::S r307 = s309;
      acc306.add(r307);
    }
    s301 = acc306.done();
  }
  const zf::S s311 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p317 = zf::Path::cat(a0, K[3]);
  zf::S s310;
  {
    zf::Acc acc315(st);
    for (zf::Arcs it312(st, s311); it312.next();) {
      rt.tick();
      const zf::Label h313 = it312.label;
      const zf::S t314 = it312.target;
      const zf::S s318 = r25(rt, p317, t314, b1);
      const zf::S r316 = s318;
      acc315.add(r316);
    }
    s310 = acc315.done();
  }
  res300 = zf::mat(st, zf::uni(zf::base(s301), zf::base(s310)));
  rt.keep(k299, res300);
  return res300;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k319(-15);
  k319.add(a0);
  k319.add(b0);
  k319.add(b1);
  zf::S res320;
  if (rt.look(k319, res320)) return res320;
  const zf::S s322 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p328 = zf::Path::cat(a0, K[1]);
  zf::S s321;
  {
    zf::Acc acc326(st);
    for (zf::Arcs it323(st, s322); it323.next();) {
      rt.tick();
      const zf::Label h324 = it323.label;
      const zf::S t325 = it323.target;
      const zf::S s329 = r24(rt, p328, t325, b1);
      const zf::S r327 = s329;
      acc326.add(r327);
    }
    s321 = acc326.done();
  }
  const zf::S s331 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p337 = zf::Path::cat(a0, K[3]);
  zf::S s330;
  {
    zf::Acc acc335(st);
    for (zf::Arcs it332(st, s331); it332.next();) {
      rt.tick();
      const zf::Label h333 = it332.label;
      const zf::S t334 = it332.target;
      const zf::S s338 = r7(rt, p337, t334, b1);
      const zf::S r336 = s338;
      acc335.add(r336);
    }
    s330 = acc335.done();
  }
  res320 = zf::mat(st, zf::uni(zf::base(s321), zf::base(s330)));
  rt.keep(k319, res320);
  return res320;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k339(-16);
  k339.add(a0);
  k339.add(a1);
  k339.add(b0);
  k339.add(b1);
  zf::S res340;
  if (rt.look(k339, res340)) return res340;
  const zf::S s342 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p348 = zf::Path::cat(a0, K[1]);
  zf::S s341;
  {
    zf::Acc acc346(st);
    for (zf::Arcs it343(st, s342); it343.next();) {
      rt.tick();
      const zf::Label h344 = it343.label;
      const zf::S t345 = it343.target;
      const zf::S s349 = r26(rt, p348, a1, t345, b1);
      const zf::S r347 = s349;
      acc346.add(r347);
    }
    s341 = acc346.done();
  }
  const zf::S s351 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p357 = zf::Path::cat(a0, K[3]);
  zf::S s350;
  {
    zf::Acc acc355(st);
    for (zf::Arcs it352(st, s351); it352.next();) {
      rt.tick();
      const zf::Label h353 = it352.label;
      const zf::S t354 = it352.target;
      const zf::S s358 = r27(rt, p357, a1, t354, b1);
      const zf::S r356 = s358;
      acc355.add(r356);
    }
    s350 = acc355.done();
  }
  res340 = zf::mat(st, zf::uni(zf::base(s341), zf::base(s350)));
  rt.keep(k339, res340);
  return res340;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k359(-17);
  k359.add(a0);
  k359.add(a1);
  k359.add(b0);
  k359.add(b1);
  zf::S res360;
  if (rt.look(k359, res360)) return res360;
  const zf::S s362 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p368 = zf::Path::cat(a0, K[1]);
  zf::S s361;
  {
    zf::Acc acc366(st);
    for (zf::Arcs it363(st, s362); it363.next();) {
      rt.tick();
      const zf::Label h364 = it363.label;
      const zf::S t365 = it363.target;
      const zf::S s369 = r26(rt, p368, a1, t365, b1);
      const zf::S r367 = s369;
      acc366.add(r367);
    }
    s361 = acc366.done();
  }
  const zf::S s371 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p377 = zf::Path::cat(a0, K[3]);
  zf::S s370;
  {
    zf::Acc acc375(st);
    for (zf::Arcs it372(st, s371); it372.next();) {
      rt.tick();
      const zf::Label h373 = it372.label;
      const zf::S t374 = it372.target;
      const zf::S s378 = r28(rt, p377, a1, t374, b1);
      const zf::S r376 = s378;
      acc375.add(r376);
    }
    s370 = acc375.done();
  }
  res360 = zf::mat(st, zf::uni(zf::base(s361), zf::base(s370)));
  rt.keep(k359, res360);
  return res360;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k379(-18);
  k379.add(a0);
  k379.add(b0);
  zf::S res380;
  if (rt.look(k379, res380)) return res380;
  const zf::S s382 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p388 = zf::Path::cat(a0, K[1]);
  zf::S s381;
  {
    zf::Acc acc386(st);
    for (zf::Arcs it383(st, s382); it383.next();) {
      rt.tick();
      const zf::Label h384 = it383.label;
      const zf::S t385 = it383.target;
      const zf::S s389 = r29(rt, p388, t385);
      const zf::S r387 = s389;
      acc386.add(r387);
    }
    s381 = acc386.done();
  }
  const zf::S s391 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p397 = zf::Path::cat(a0, K[3]);
  zf::S s390;
  {
    zf::Acc acc395(st);
    for (zf::Arcs it392(st, s391); it392.next();) {
      rt.tick();
      const zf::Label h393 = it392.label;
      const zf::S t394 = it392.target;
      const zf::S s398 = r30(rt, p397, t394);
      const zf::S r396 = s398;
      acc395.add(r396);
    }
    s390 = acc395.done();
  }
  res380 = zf::mat(st, zf::uni(zf::base(s381), zf::base(s390)));
  rt.keep(k379, res380);
  return res380;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k399(-19);
  k399.add(a0);
  k399.add(b0);
  zf::S res400;
  if (rt.look(k399, res400)) return res400;
  const zf::S s402 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p408 = zf::Path::cat(a0, K[1]);
  zf::S s401;
  {
    zf::Acc acc406(st);
    for (zf::Arcs it403(st, s402); it403.next();) {
      rt.tick();
      const zf::Label h404 = it403.label;
      const zf::S t405 = it403.target;
      const zf::S s409 = r29(rt, p408, t405);
      const zf::S r407 = s409;
      acc406.add(r407);
    }
    s401 = acc406.done();
  }
  const zf::S s411 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p417 = zf::Path::cat(a0, K[3]);
  zf::S s410;
  {
    zf::Acc acc415(st);
    for (zf::Arcs it412(st, s411); it412.next();) {
      rt.tick();
      const zf::Label h413 = it412.label;
      const zf::S t414 = it412.target;
      const zf::S s418 = r19(rt, p417, t414);
      const zf::S r416 = s418;
      acc415.add(r416);
    }
    s410 = acc415.done();
  }
  res400 = zf::mat(st, zf::uni(zf::base(s401), zf::base(s410)));
  rt.keep(k399, res400);
  return res400;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k419(-20);
  k419.add(a0);
  k419.add(b0);
  zf::S res420;
  if (rt.look(k419, res420)) return res420;
  const zf::S s421 = r31(rt, K[2], a0, b0);
  res420 = s421;
  rt.keep(k419, res420);
  return res420;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k422(-21);
  k422.add(a0);
  k422.add(b0);
  k422.add(b1);
  zf::S res423;
  if (rt.look(k422, res423)) return res423;
  const zf::S s425 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p431 = zf::Path::cat(a0, K[1]);
  zf::S s424;
  {
    zf::Acc acc429(st);
    for (zf::Arcs it426(st, s425); it426.next();) {
      rt.tick();
      const zf::Label h427 = it426.label;
      const zf::S t428 = it426.target;
      const zf::S s432 = r32(rt, p431, t428, b1);
      const zf::S r430 = s432;
      acc429.add(r430);
    }
    s424 = acc429.done();
  }
  const zf::S s434 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p440 = zf::Path::cat(a0, K[3]);
  zf::S s433;
  {
    zf::Acc acc438(st);
    for (zf::Arcs it435(st, s434); it435.next();) {
      rt.tick();
      const zf::Label h436 = it435.label;
      const zf::S t437 = it435.target;
      const zf::S s441 = r33(rt, p440, t437, b1);
      const zf::S r439 = s441;
      acc438.add(r439);
    }
    s433 = acc438.done();
  }
  res423 = zf::mat(st, zf::uni(zf::base(s424), zf::base(s433)));
  rt.keep(k422, res423);
  return res423;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k442(-22);
  k442.add(a0);
  k442.add(b0);
  k442.add(b1);
  zf::S res443;
  if (rt.look(k442, res443)) return res443;
  const zf::S s445 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p451 = zf::Path::cat(a0, K[1]);
  zf::S s444;
  {
    zf::Acc acc449(st);
    for (zf::Arcs it446(st, s445); it446.next();) {
      rt.tick();
      const zf::Label h447 = it446.label;
      const zf::S t448 = it446.target;
      const zf::S s452 = r32(rt, p451, t448, b1);
      const zf::S r450 = s452;
      acc449.add(r450);
    }
    s444 = acc449.done();
  }
  const zf::S s454 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p460 = zf::Path::cat(a0, K[3]);
  zf::S s453;
  {
    zf::Acc acc458(st);
    for (zf::Arcs it455(st, s454); it455.next();) {
      rt.tick();
      const zf::Label h456 = it455.label;
      const zf::S t457 = it455.target;
      const zf::S s461 = r12(rt, p460, t457, b1);
      const zf::S r459 = s461;
      acc458.add(r459);
    }
    s453 = acc458.done();
  }
  res443 = zf::mat(st, zf::uni(zf::base(s444), zf::base(s453)));
  rt.keep(k442, res443);
  return res443;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k462(-23);
  k462.add(a0);
  k462.add(a1);
  k462.add(b0);
  k462.add(b1);
  zf::S res463;
  if (rt.look(k462, res463)) return res463;
  const zf::S s465 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p471 = zf::Path::cat(a0, K[1]);
  zf::S s464;
  {
    zf::Acc acc469(st);
    for (zf::Arcs it466(st, s465); it466.next();) {
      rt.tick();
      const zf::Label h467 = it466.label;
      const zf::S t468 = it466.target;
      const zf::S s472 = r34(rt, p471, a1, t468, b1);
      const zf::S r470 = s472;
      acc469.add(r470);
    }
    s464 = acc469.done();
  }
  const zf::S s474 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p480 = zf::Path::cat(a0, K[3]);
  zf::S s473;
  {
    zf::Acc acc478(st);
    for (zf::Arcs it475(st, s474); it475.next();) {
      rt.tick();
      const zf::Label h476 = it475.label;
      const zf::S t477 = it475.target;
      const zf::S s481 = r35(rt, p480, a1, t477, b1);
      const zf::S r479 = s481;
      acc478.add(r479);
    }
    s473 = acc478.done();
  }
  res463 = zf::mat(st, zf::uni(zf::base(s464), zf::base(s473)));
  rt.keep(k462, res463);
  return res463;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k482(-24);
  k482.add(a0);
  k482.add(a1);
  k482.add(b0);
  k482.add(b1);
  zf::S res483;
  if (rt.look(k482, res483)) return res483;
  const zf::S s485 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p491 = zf::Path::cat(a0, K[1]);
  zf::S s484;
  {
    zf::Acc acc489(st);
    for (zf::Arcs it486(st, s485); it486.next();) {
      rt.tick();
      const zf::Label h487 = it486.label;
      const zf::S t488 = it486.target;
      const zf::S s492 = r34(rt, p491, a1, t488, b1);
      const zf::S r490 = s492;
      acc489.add(r490);
    }
    s484 = acc489.done();
  }
  const zf::S s494 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p500 = zf::Path::cat(a0, K[3]);
  zf::S s493;
  {
    zf::Acc acc498(st);
    for (zf::Arcs it495(st, s494); it495.next();) {
      rt.tick();
      const zf::Label h496 = it495.label;
      const zf::S t497 = it495.target;
      const zf::S s501 = r36(rt, p500, a1, t497, b1);
      const zf::S r499 = s501;
      acc498.add(r499);
    }
    s493 = acc498.done();
  }
  res483 = zf::mat(st, zf::uni(zf::base(s484), zf::base(s493)));
  rt.keep(k482, res483);
  return res483;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k502(-25);
  k502.add(a0);
  k502.add(b0);
  k502.add(b1);
  zf::S res503;
  if (rt.look(k502, res503)) return res503;
  const zf::S s505 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p511 = zf::Path::cat(a0, K[3]);
  zf::S s504;
  {
    zf::Acc acc509(st);
    for (zf::Arcs it506(st, s505); it506.next();) {
      rt.tick();
      const zf::Label h507 = it506.label;
      const zf::S t508 = it506.target;
      const zf::S s512 = r37(rt, p511, t508, b1);
      const zf::S r510 = s512;
      acc509.add(r510);
    }
    s504 = acc509.done();
  }
  res503 = s504;
  rt.keep(k502, res503);
  return res503;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k513(-26);
  k513.add(a0);
  k513.add(b0);
  k513.add(b1);
  zf::S res514;
  if (rt.look(k513, res514)) return res514;
  const zf::S s516 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p522 = zf::Path::cat(a0, K[3]);
  zf::S s515;
  {
    zf::Acc acc520(st);
    for (zf::Arcs it517(st, s516); it517.next();) {
      rt.tick();
      const zf::Label h518 = it517.label;
      const zf::S t519 = it517.target;
      const zf::S s523 = r7(rt, p522, t519, b1);
      const zf::S r521 = s523;
      acc520.add(r521);
    }
    s515 = acc520.done();
  }
  res514 = s515;
  rt.keep(k513, res514);
  return res514;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k524(-27);
  k524.add(a0);
  k524.add(a1);
  k524.add(b0);
  k524.add(b1);
  zf::S res525;
  if (rt.look(k524, res525)) return res525;
  const zf::S s527 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p533 = zf::Path::cat(a0, K[1]);
  zf::S s526;
  {
    zf::Acc acc531(st);
    for (zf::Arcs it528(st, s527); it528.next();) {
      rt.tick();
      const zf::Label h529 = it528.label;
      const zf::S t530 = it528.target;
      const zf::S s534 = r38(rt, p533, a1, t530, b1);
      const zf::S r532 = s534;
      acc531.add(r532);
    }
    s526 = acc531.done();
  }
  const zf::S s536 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p542 = zf::Path::cat(a0, K[3]);
  zf::S s535;
  {
    zf::Acc acc540(st);
    for (zf::Arcs it537(st, s536); it537.next();) {
      rt.tick();
      const zf::Label h538 = it537.label;
      const zf::S t539 = it537.target;
      const zf::S s543 = r39(rt, p542, a1, t539, b1);
      const zf::S r541 = s543;
      acc540.add(r541);
    }
    s535 = acc540.done();
  }
  res525 = zf::mat(st, zf::uni(zf::base(s526), zf::base(s535)));
  rt.keep(k524, res525);
  return res525;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k544(-28);
  k544.add(a0);
  k544.add(a1);
  k544.add(b0);
  k544.add(b1);
  zf::S res545;
  if (rt.look(k544, res545)) return res545;
  const zf::S s547 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p553 = zf::Path::cat(a0, K[1]);
  zf::S s546;
  {
    zf::Acc acc551(st);
    for (zf::Arcs it548(st, s547); it548.next();) {
      rt.tick();
      const zf::Label h549 = it548.label;
      const zf::S t550 = it548.target;
      const zf::S s554 = r38(rt, p553, a1, t550, b1);
      const zf::S r552 = s554;
      acc551.add(r552);
    }
    s546 = acc551.done();
  }
  const zf::S s556 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p562 = zf::Path::cat(a0, K[3]);
  zf::S s555;
  {
    zf::Acc acc560(st);
    for (zf::Arcs it557(st, s556); it557.next();) {
      rt.tick();
      const zf::Label h558 = it557.label;
      const zf::S t559 = it557.target;
      const zf::S s563 = r28(rt, p562, a1, t559, b1);
      const zf::S r561 = s563;
      acc560.add(r561);
    }
    s555 = acc560.done();
  }
  res545 = zf::mat(st, zf::uni(zf::base(s546), zf::base(s555)));
  rt.keep(k544, res545);
  return res545;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k564(-29);
  k564.add(a0);
  k564.add(a1);
  k564.add(b0);
  k564.add(b1);
  zf::S res565;
  if (rt.look(k564, res565)) return res565;
  const zf::S s567 = r40(rt, a1, a0);
  const zf::S s568 = st.unwrap(b1, K[0]);
  const zf::S s569 = zf::mat(st, zf::inter(zf::base(s567), zf::base(s568)));
  const zf::S s570 = st.range(s569, 2, 3);
  const zf::S s571 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s572 = zf::mat(st, zf::res(st, zf::base(s570), zf::base(s571)));
  zf::S s566;
  {
    zf::Acc acc576(st);
    for (zf::Arcs it573(st, s572); it573.next();) {
      rt.tick();
      const zf::Label h574 = it573.label;
      const zf::S t575 = it573.target;
      const zf::S s578 = r41(rt, a1, a0, t575);
      const zf::S r577 = s578;
      acc576.add(r577);
    }
    s566 = acc576.done();
  }
  const zf::S s580 = zf::mat(st, zf::single(st, K[3]));
  const zf::S s581 = zf::mat(st, zf::res(st, zf::base(s570), zf::base(s580)));
  zf::S s579;
  {
    zf::Acc acc585(st);
    for (zf::Arcs it582(st, s581); it582.next();) {
      rt.tick();
      const zf::Label h583 = it582.label;
      const zf::S t584 = it582.target;
      const zf::S s587 = r42(rt, a1, a0, t584);
      const zf::S r586 = s587;
      acc585.add(r586);
    }
    s579 = acc585.done();
  }
  const zf::S s589 = st.range(s569, 3, 4);
  const zf::S s590 = zf::mat(st, zf::res(st, zf::base(s589), zf::base(s571)));
  zf::S s588;
  {
    zf::Acc acc594(st);
    for (zf::Arcs it591(st, s590); it591.next();) {
      rt.tick();
      const zf::Label h592 = it591.label;
      const zf::S t593 = it591.target;
      const zf::S s596 = r41(rt, a1, a0, t593);
      const zf::S r595 = s596;
      acc594.add(r595);
    }
    s588 = acc594.done();
  }
  const zf::S s598 = zf::mat(st, zf::res(st, zf::base(s589), zf::base(s580)));
  zf::S s597;
  {
    zf::Acc acc602(st);
    for (zf::Arcs it599(st, s598); it599.next();) {
      rt.tick();
      const zf::Label h600 = it599.label;
      const zf::S t601 = it599.target;
      const zf::S s604 = r42(rt, a1, a0, t601);
      const zf::S r603 = s604;
      acc602.add(r603);
    }
    s597 = acc602.done();
  }
  res565 = zf::mat(st, zf::sub(zf::uni(zf::base(s566), zf::base(s579)), zf::uni(zf::base(s588), zf::base(s597))));
  rt.keep(k564, res565);
  return res565;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k605(-30);
  k605.add(a0);
  k605.add(b0);
  zf::S res606;
  if (rt.look(k605, res606)) return res606;
  const zf::S s608 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p614 = zf::Path::cat(a0, K[1]);
  zf::S s607;
  {
    zf::Acc acc612(st);
    for (zf::Arcs it609(st, s608); it609.next();) {
      rt.tick();
      const zf::Label h610 = it609.label;
      const zf::S t611 = it609.target;
      const zf::S s615 = r43(rt, p614, t611);
      const zf::S r613 = s615;
      acc612.add(r613);
    }
    s607 = acc612.done();
  }
  const zf::S s617 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p623 = zf::Path::cat(a0, K[3]);
  zf::S s616;
  {
    zf::Acc acc621(st);
    for (zf::Arcs it618(st, s617); it618.next();) {
      rt.tick();
      const zf::Label h619 = it618.label;
      const zf::S t620 = it618.target;
      const zf::S s624 = r44(rt, p623, t620);
      const zf::S r622 = s624;
      acc621.add(r622);
    }
    s616 = acc621.done();
  }
  res606 = zf::mat(st, zf::uni(zf::base(s607), zf::base(s616)));
  rt.keep(k605, res606);
  return res606;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k625(-31);
  k625.add(a0);
  k625.add(b0);
  zf::S res626;
  if (rt.look(k625, res626)) return res626;
  const zf::S s628 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p634 = zf::Path::cat(a0, K[1]);
  zf::S s627;
  {
    zf::Acc acc632(st);
    for (zf::Arcs it629(st, s628); it629.next();) {
      rt.tick();
      const zf::Label h630 = it629.label;
      const zf::S t631 = it629.target;
      const zf::S s635 = r43(rt, p634, t631);
      const zf::S r633 = s635;
      acc632.add(r633);
    }
    s627 = acc632.done();
  }
  const zf::S s637 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p643 = zf::Path::cat(a0, K[3]);
  zf::S s636;
  {
    zf::Acc acc641(st);
    for (zf::Arcs it638(st, s637); it638.next();) {
      rt.tick();
      const zf::Label h639 = it638.label;
      const zf::S t640 = it638.target;
      const zf::S s644 = r19(rt, p643, t640);
      const zf::S r642 = s644;
      acc641.add(r642);
    }
    s636 = acc641.done();
  }
  res626 = zf::mat(st, zf::uni(zf::base(s627), zf::base(s636)));
  rt.keep(k625, res626);
  return res626;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k645(-32);
  k645.add(a0);
  k645.add(a1);
  k645.add(b0);
  zf::S res646;
  if (rt.look(k645, res646)) return res646;
  const zf::S s648 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p654 = zf::Path::cat(a0, K[1]);
  zf::S s647;
  {
    zf::Acc acc652(st);
    for (zf::Arcs it649(st, s648); it649.next();) {
      rt.tick();
      const zf::Label h650 = it649.label;
      const zf::S t651 = it649.target;
      const zf::S s655 = r45(rt, p654, a1, t651);
      const zf::S r653 = s655;
      acc652.add(r653);
    }
    s647 = acc652.done();
  }
  const zf::S s657 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p663 = zf::Path::cat(a0, K[3]);
  zf::S s656;
  {
    zf::Acc acc661(st);
    for (zf::Arcs it658(st, s657); it658.next();) {
      rt.tick();
      const zf::Label h659 = it658.label;
      const zf::S t660 = it658.target;
      const zf::S s664 = r46(rt, p663, a1, t660);
      const zf::S r662 = s664;
      acc661.add(r662);
    }
    s656 = acc661.done();
  }
  res646 = zf::mat(st, zf::uni(zf::base(s647), zf::base(s656)));
  rt.keep(k645, res646);
  return res646;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k665(-33);
  k665.add(a0);
  k665.add(b0);
  k665.add(b1);
  zf::S res666;
  if (rt.look(k665, res666)) return res666;
  const zf::S s668 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p674 = zf::Path::cat(a0, K[3]);
  zf::S s667;
  {
    zf::Acc acc672(st);
    for (zf::Arcs it669(st, s668); it669.next();) {
      rt.tick();
      const zf::Label h670 = it669.label;
      const zf::S t671 = it669.target;
      const zf::S s675 = r47(rt, p674, t671, b1);
      const zf::S r673 = s675;
      acc672.add(r673);
    }
    s667 = acc672.done();
  }
  res666 = s667;
  rt.keep(k665, res666);
  return res666;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k676(-34);
  k676.add(a0);
  k676.add(b0);
  k676.add(b1);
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
      const zf::S s686 = r12(rt, p685, t682, b1);
      const zf::S r684 = s686;
      acc683.add(r684);
    }
    s678 = acc683.done();
  }
  res677 = s678;
  rt.keep(k676, res677);
  return res677;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k687(-35);
  k687.add(a0);
  k687.add(a1);
  k687.add(b0);
  k687.add(b1);
  zf::S res688;
  if (rt.look(k687, res688)) return res688;
  const zf::S s690 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p696 = zf::Path::cat(a0, K[1]);
  zf::S s689;
  {
    zf::Acc acc694(st);
    for (zf::Arcs it691(st, s690); it691.next();) {
      rt.tick();
      const zf::Label h692 = it691.label;
      const zf::S t693 = it691.target;
      const zf::S s697 = r48(rt, p696, a1, t693, b1);
      const zf::S r695 = s697;
      acc694.add(r695);
    }
    s689 = acc694.done();
  }
  const zf::S s699 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p705 = zf::Path::cat(a0, K[3]);
  zf::S s698;
  {
    zf::Acc acc703(st);
    for (zf::Arcs it700(st, s699); it700.next();) {
      rt.tick();
      const zf::Label h701 = it700.label;
      const zf::S t702 = it700.target;
      const zf::S s706 = r49(rt, p705, a1, t702, b1);
      const zf::S r704 = s706;
      acc703.add(r704);
    }
    s698 = acc703.done();
  }
  res688 = zf::mat(st, zf::uni(zf::base(s689), zf::base(s698)));
  rt.keep(k687, res688);
  return res688;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k707(-36);
  k707.add(a0);
  k707.add(a1);
  k707.add(b0);
  k707.add(b1);
  zf::S res708;
  if (rt.look(k707, res708)) return res708;
  const zf::S s710 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p716 = zf::Path::cat(a0, K[1]);
  zf::S s709;
  {
    zf::Acc acc714(st);
    for (zf::Arcs it711(st, s710); it711.next();) {
      rt.tick();
      const zf::Label h712 = it711.label;
      const zf::S t713 = it711.target;
      const zf::S s717 = r48(rt, p716, a1, t713, b1);
      const zf::S r715 = s717;
      acc714.add(r715);
    }
    s709 = acc714.done();
  }
  const zf::S s719 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p725 = zf::Path::cat(a0, K[3]);
  zf::S s718;
  {
    zf::Acc acc723(st);
    for (zf::Arcs it720(st, s719); it720.next();) {
      rt.tick();
      const zf::Label h721 = it720.label;
      const zf::S t722 = it720.target;
      const zf::S s726 = r36(rt, p725, a1, t722, b1);
      const zf::S r724 = s726;
      acc723.add(r724);
    }
    s718 = acc723.done();
  }
  res708 = zf::mat(st, zf::uni(zf::base(s709), zf::base(s718)));
  rt.keep(k707, res708);
  return res708;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k727(-37);
  k727.add(a0);
  k727.add(a1);
  k727.add(b0);
  k727.add(b1);
  zf::S res728;
  if (rt.look(k727, res728)) return res728;
  const zf::S s730 = r40(rt, a1, a0);
  const zf::S s731 = st.unwrap(b1, K[0]);
  const zf::S s732 = zf::mat(st, zf::inter(zf::base(s730), zf::base(s731)));
  const zf::S s733 = st.range(s732, 3, 4);
  const zf::S s734 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s735 = zf::mat(st, zf::res(st, zf::base(s733), zf::base(s734)));
  zf::S s729;
  {
    zf::Acc acc739(st);
    for (zf::Arcs it736(st, s735); it736.next();) {
      rt.tick();
      const zf::Label h737 = it736.label;
      const zf::S t738 = it736.target;
      const zf::S s741 = r41(rt, a1, a0, t738);
      const zf::S r740 = s741;
      acc739.add(r740);
    }
    s729 = acc739.done();
  }
  const zf::S s743 = zf::mat(st, zf::single(st, K[3]));
  const zf::S s744 = zf::mat(st, zf::res(st, zf::base(s733), zf::base(s743)));
  zf::S s742;
  {
    zf::Acc acc748(st);
    for (zf::Arcs it745(st, s744); it745.next();) {
      rt.tick();
      const zf::Label h746 = it745.label;
      const zf::S t747 = it745.target;
      const zf::S s750 = r42(rt, a1, a0, t747);
      const zf::S r749 = s750;
      acc748.add(r749);
    }
    s742 = acc748.done();
  }
  const zf::S s752 = st.range(s732, 4, 5);
  const zf::S s753 = zf::mat(st, zf::res(st, zf::base(s752), zf::base(s734)));
  zf::S s751;
  {
    zf::Acc acc757(st);
    for (zf::Arcs it754(st, s753); it754.next();) {
      rt.tick();
      const zf::Label h755 = it754.label;
      const zf::S t756 = it754.target;
      const zf::S s759 = r41(rt, a1, a0, t756);
      const zf::S r758 = s759;
      acc757.add(r758);
    }
    s751 = acc757.done();
  }
  const zf::S s761 = zf::mat(st, zf::res(st, zf::base(s752), zf::base(s743)));
  zf::S s760;
  {
    zf::Acc acc765(st);
    for (zf::Arcs it762(st, s761); it762.next();) {
      rt.tick();
      const zf::Label h763 = it762.label;
      const zf::S t764 = it762.target;
      const zf::S s767 = r42(rt, a1, a0, t764);
      const zf::S r766 = s767;
      acc765.add(r766);
    }
    s760 = acc765.done();
  }
  res728 = zf::mat(st, zf::sub(zf::uni(zf::base(s729), zf::base(s742)), zf::uni(zf::base(s751), zf::base(s760))));
  rt.keep(k727, res728);
  return res728;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k768(-38);
  k768.add(a0);
  k768.add(b0);
  k768.add(b1);
  zf::S res769;
  if (rt.look(k768, res769)) return res769;
  const zf::S s771 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p777 = zf::Path::cat(a0, K[3]);
  zf::S s770;
  {
    zf::Acc acc775(st);
    for (zf::Arcs it772(st, s771); it772.next();) {
      rt.tick();
      const zf::Label h773 = it772.label;
      const zf::S t774 = it772.target;
      const zf::S s778 = r7(rt, p777, t774, b1);
      const zf::S r776 = s778;
      acc775.add(r776);
    }
    s770 = acc775.done();
  }
  res769 = s770;
  rt.keep(k768, res769);
  return res769;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k779(-39);
  k779.add(a0);
  k779.add(a1);
  k779.add(b0);
  k779.add(b1);
  zf::S res780;
  if (rt.look(k779, res780)) return res780;
  const zf::S s782 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p788 = zf::Path::cat(a0, K[1]);
  zf::S s781;
  {
    zf::Acc acc786(st);
    for (zf::Arcs it783(st, s782); it783.next();) {
      rt.tick();
      const zf::Label h784 = it783.label;
      const zf::S t785 = it783.target;
      const zf::S s789 = r50(rt, p788, a1, t785, b1);
      const zf::S r787 = s789;
      acc786.add(r787);
    }
    s781 = acc786.done();
  }
  const zf::S s791 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p797 = zf::Path::cat(a0, K[3]);
  zf::S s790;
  {
    zf::Acc acc795(st);
    for (zf::Arcs it792(st, s791); it792.next();) {
      rt.tick();
      const zf::Label h793 = it792.label;
      const zf::S t794 = it792.target;
      const zf::S s798 = r51(rt, p797, a1, t794, b1);
      const zf::S r796 = s798;
      acc795.add(r796);
    }
    s790 = acc795.done();
  }
  res780 = zf::mat(st, zf::uni(zf::base(s781), zf::base(s790)));
  rt.keep(k779, res780);
  return res780;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k799(-40);
  k799.add(a0);
  k799.add(a1);
  k799.add(b0);
  k799.add(b1);
  zf::S res800;
  if (rt.look(k799, res800)) return res800;
  const zf::S s802 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p808 = zf::Path::cat(a0, K[1]);
  zf::S s801;
  {
    zf::Acc acc806(st);
    for (zf::Arcs it803(st, s802); it803.next();) {
      rt.tick();
      const zf::Label h804 = it803.label;
      const zf::S t805 = it803.target;
      const zf::S s809 = r50(rt, p808, a1, t805, b1);
      const zf::S r807 = s809;
      acc806.add(r807);
    }
    s801 = acc806.done();
  }
  const zf::S s811 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p817 = zf::Path::cat(a0, K[3]);
  zf::S s810;
  {
    zf::Acc acc815(st);
    for (zf::Arcs it812(st, s811); it812.next();) {
      rt.tick();
      const zf::Label h813 = it812.label;
      const zf::S t814 = it812.target;
      const zf::S s818 = r28(rt, p817, a1, t814, b1);
      const zf::S r816 = s818;
      acc815.add(r816);
    }
    s810 = acc815.done();
  }
  res800 = zf::mat(st, zf::uni(zf::base(s801), zf::base(s810)));
  rt.keep(k799, res800);
  return res800;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k819(-41);
  k819.add(a0);
  k819.add(a1);
  zf::S res820;
  if (rt.look(k819, res820)) return res820;
  const zf::S s821 = st.unwrap(L[0], a0);
  const zf::S s822 = st.unwrap(L[0], a1);
  const zf::S s823 = st.unwrap(L[1], a1);
  const zf::S s824 = st.unwrap(L[2], a1);
  const zf::S s825 = st.unwrap(L[1], a0);
  const zf::S s826 = st.unwrap(L[2], a0);
  res820 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s821), s822)), zf::mat(st, zf::cat(zf::base(s821), s823)), zf::mat(st, zf::cat(zf::base(s821), s824)), zf::mat(st, zf::cat(zf::base(s825), s822)), zf::mat(st, zf::cat(zf::base(s825), s823)), zf::mat(st, zf::cat(zf::base(s825), s824)), zf::mat(st, zf::cat(zf::base(s826), s822)), zf::mat(st, zf::cat(zf::base(s826), s823)), zf::mat(st, zf::cat(zf::base(s826), s824))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k819, res820);
  return res820;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k827(-42);
  k827.add(a0);
  k827.add(a1);
  k827.add(b0);
  zf::S res828;
  if (rt.look(k827, res828)) return res828;
  const zf::S s830 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s829;
  {
    zf::Acc acc834(st);
    for (zf::Arcs it831(st, s830); it831.next();) {
      rt.tick();
      const zf::Label h832 = it831.label;
      const zf::S t833 = it831.target;
      const zf::S s836 = r52(rt, a0, a1, t833);
      const zf::S r835 = s836;
      acc834.add(r835);
    }
    s829 = acc834.done();
  }
  const zf::S s838 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s837;
  {
    zf::Acc acc842(st);
    for (zf::Arcs it839(st, s838); it839.next();) {
      rt.tick();
      const zf::Label h840 = it839.label;
      const zf::S t841 = it839.target;
      const zf::S s844 = r53(rt, a0, a1, t841);
      const zf::S r843 = s844;
      acc842.add(r843);
    }
    s837 = acc842.done();
  }
  res828 = zf::mat(st, zf::uni(zf::base(s829), zf::base(s837)));
  rt.keep(k827, res828);
  return res828;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k845(-43);
  k845.add(a0);
  k845.add(a1);
  k845.add(b0);
  zf::S res846;
  if (rt.look(k845, res846)) return res846;
  const zf::S s848 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s847;
  {
    zf::Acc acc852(st);
    for (zf::Arcs it849(st, s848); it849.next();) {
      rt.tick();
      const zf::Label h850 = it849.label;
      const zf::S t851 = it849.target;
      const zf::S s854 = r52(rt, a0, a1, t851);
      const zf::S r853 = s854;
      acc852.add(r853);
    }
    s847 = acc852.done();
  }
  const zf::S s856 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s855;
  {
    zf::Acc acc860(st);
    for (zf::Arcs it857(st, s856); it857.next();) {
      rt.tick();
      const zf::Label h858 = it857.label;
      const zf::S t859 = it857.target;
      const zf::S s862 = r54(rt, a0, a1, t859);
      const zf::S r861 = s862;
      acc860.add(r861);
    }
    s855 = acc860.done();
  }
  res846 = zf::mat(st, zf::uni(zf::base(s847), zf::base(s855)));
  rt.keep(k845, res846);
  return res846;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k863(-44);
  k863.add(a0);
  k863.add(b0);
  zf::S res864;
  if (rt.look(k863, res864)) return res864;
  const zf::S s866 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p872 = zf::Path::cat(a0, K[3]);
  zf::S s865;
  {
    zf::Acc acc870(st);
    for (zf::Arcs it867(st, s866); it867.next();) {
      rt.tick();
      const zf::Label h868 = it867.label;
      const zf::S t869 = it867.target;
      const zf::S s873 = r55(rt, p872, t869);
      const zf::S r871 = s873;
      acc870.add(r871);
    }
    s865 = acc870.done();
  }
  res864 = s865;
  rt.keep(k863, res864);
  return res864;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k874(-45);
  k874.add(a0);
  k874.add(b0);
  zf::S res875;
  if (rt.look(k874, res875)) return res875;
  const zf::S s877 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p883 = zf::Path::cat(a0, K[3]);
  zf::S s876;
  {
    zf::Acc acc881(st);
    for (zf::Arcs it878(st, s877); it878.next();) {
      rt.tick();
      const zf::Label h879 = it878.label;
      const zf::S t880 = it878.target;
      const zf::S s884 = r19(rt, p883, t880);
      const zf::S r882 = s884;
      acc881.add(r882);
    }
    s876 = acc881.done();
  }
  res875 = s876;
  rt.keep(k874, res875);
  return res875;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k885(-46);
  k885.add(a0);
  k885.add(a1);
  k885.add(b0);
  zf::S res886;
  if (rt.look(k885, res886)) return res886;
  const zf::S s888 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p894 = zf::Path::cat(a0, K[1]);
  zf::S s887;
  {
    zf::Acc acc892(st);
    for (zf::Arcs it889(st, s888); it889.next();) {
      rt.tick();
      const zf::Label h890 = it889.label;
      const zf::S t891 = it889.target;
      const zf::S s895 = r56(rt, p894, a1, t891);
      const zf::S r893 = s895;
      acc892.add(r893);
    }
    s887 = acc892.done();
  }
  const zf::S s897 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p903 = zf::Path::cat(a0, K[3]);
  zf::S s896;
  {
    zf::Acc acc901(st);
    for (zf::Arcs it898(st, s897); it898.next();) {
      rt.tick();
      const zf::Label h899 = it898.label;
      const zf::S t900 = it898.target;
      const zf::S s904 = r57(rt, p903, a1, t900);
      const zf::S r902 = s904;
      acc901.add(r902);
    }
    s896 = acc901.done();
  }
  res886 = zf::mat(st, zf::uni(zf::base(s887), zf::base(s896)));
  rt.keep(k885, res886);
  return res886;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k905(-47);
  k905.add(a0);
  k905.add(a1);
  k905.add(b0);
  zf::S res906;
  if (rt.look(k905, res906)) return res906;
  const zf::S s908 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p914 = zf::Path::cat(a0, K[1]);
  zf::S s907;
  {
    zf::Acc acc912(st);
    for (zf::Arcs it909(st, s908); it909.next();) {
      rt.tick();
      const zf::Label h910 = it909.label;
      const zf::S t911 = it909.target;
      const zf::S s915 = r56(rt, p914, a1, t911);
      const zf::S r913 = s915;
      acc912.add(r913);
    }
    s907 = acc912.done();
  }
  const zf::S s917 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p923 = zf::Path::cat(a0, K[3]);
  zf::S s916;
  {
    zf::Acc acc921(st);
    for (zf::Arcs it918(st, s917); it918.next();) {
      rt.tick();
      const zf::Label h919 = it918.label;
      const zf::S t920 = it918.target;
      const zf::S s924 = r58(rt, p923, a1, t920);
      const zf::S r922 = s924;
      acc921.add(r922);
    }
    s916 = acc921.done();
  }
  res906 = zf::mat(st, zf::uni(zf::base(s907), zf::base(s916)));
  rt.keep(k905, res906);
  return res906;
}
static zf::S r47(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k925(-48);
  k925.add(a0);
  k925.add(b0);
  k925.add(b1);
  zf::S res926;
  if (rt.look(k925, res926)) return res926;
  const zf::S s928 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p934 = zf::Path::cat(a0, K[3]);
  zf::S s927;
  {
    zf::Acc acc932(st);
    for (zf::Arcs it929(st, s928); it929.next();) {
      rt.tick();
      const zf::Label h930 = it929.label;
      const zf::S t931 = it929.target;
      const zf::S s935 = r12(rt, p934, t931, b1);
      const zf::S r933 = s935;
      acc932.add(r933);
    }
    s927 = acc932.done();
  }
  res926 = s927;
  rt.keep(k925, res926);
  return res926;
}
static zf::S r48(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k936(-49);
  k936.add(a0);
  k936.add(a1);
  k936.add(b0);
  k936.add(b1);
  zf::S res937;
  if (rt.look(k936, res937)) return res937;
  const zf::S s939 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p945 = zf::Path::cat(a0, K[1]);
  zf::S s938;
  {
    zf::Acc acc943(st);
    for (zf::Arcs it940(st, s939); it940.next();) {
      rt.tick();
      const zf::Label h941 = it940.label;
      const zf::S t942 = it940.target;
      const zf::S s946 = r59(rt, p945, a1, t942, b1);
      const zf::S r944 = s946;
      acc943.add(r944);
    }
    s938 = acc943.done();
  }
  const zf::S s948 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p954 = zf::Path::cat(a0, K[3]);
  zf::S s947;
  {
    zf::Acc acc952(st);
    for (zf::Arcs it949(st, s948); it949.next();) {
      rt.tick();
      const zf::Label h950 = it949.label;
      const zf::S t951 = it949.target;
      const zf::S s955 = r60(rt, p954, a1, t951, b1);
      const zf::S r953 = s955;
      acc952.add(r953);
    }
    s947 = acc952.done();
  }
  res937 = zf::mat(st, zf::uni(zf::base(s938), zf::base(s947)));
  rt.keep(k936, res937);
  return res937;
}
static zf::S r49(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k956(-50);
  k956.add(a0);
  k956.add(a1);
  k956.add(b0);
  k956.add(b1);
  zf::S res957;
  if (rt.look(k956, res957)) return res957;
  const zf::S s959 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p965 = zf::Path::cat(a0, K[1]);
  zf::S s958;
  {
    zf::Acc acc963(st);
    for (zf::Arcs it960(st, s959); it960.next();) {
      rt.tick();
      const zf::Label h961 = it960.label;
      const zf::S t962 = it960.target;
      const zf::S s966 = r59(rt, p965, a1, t962, b1);
      const zf::S r964 = s966;
      acc963.add(r964);
    }
    s958 = acc963.done();
  }
  const zf::S s968 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p974 = zf::Path::cat(a0, K[3]);
  zf::S s967;
  {
    zf::Acc acc972(st);
    for (zf::Arcs it969(st, s968); it969.next();) {
      rt.tick();
      const zf::Label h970 = it969.label;
      const zf::S t971 = it969.target;
      const zf::S s975 = r36(rt, p974, a1, t971, b1);
      const zf::S r973 = s975;
      acc972.add(r973);
    }
    s967 = acc972.done();
  }
  res957 = zf::mat(st, zf::uni(zf::base(s958), zf::base(s967)));
  rt.keep(k956, res957);
  return res957;
}
static zf::S r50(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k976(-51);
  k976.add(a0);
  k976.add(a1);
  k976.add(b0);
  k976.add(b1);
  zf::S res977;
  if (rt.look(k976, res977)) return res977;
  const zf::S s979 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p985 = zf::Path::cat(a0, K[3]);
  zf::S s978;
  {
    zf::Acc acc983(st);
    for (zf::Arcs it980(st, s979); it980.next();) {
      rt.tick();
      const zf::Label h981 = it980.label;
      const zf::S t982 = it980.target;
      const zf::S s986 = r61(rt, p985, a1, t982, b1);
      const zf::S r984 = s986;
      acc983.add(r984);
    }
    s978 = acc983.done();
  }
  res977 = s978;
  rt.keep(k976, res977);
  return res977;
}
static zf::S r51(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k987(-52);
  k987.add(a0);
  k987.add(a1);
  k987.add(b0);
  k987.add(b1);
  zf::S res988;
  if (rt.look(k987, res988)) return res988;
  const zf::S s990 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p996 = zf::Path::cat(a0, K[3]);
  zf::S s989;
  {
    zf::Acc acc994(st);
    for (zf::Arcs it991(st, s990); it991.next();) {
      rt.tick();
      const zf::Label h992 = it991.label;
      const zf::S t993 = it991.target;
      const zf::S s997 = r28(rt, p996, a1, t993, b1);
      const zf::S r995 = s997;
      acc994.add(r995);
    }
    s989 = acc994.done();
  }
  res988 = s989;
  rt.keep(k987, res988);
  return res988;
}
static zf::S r52(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k998(-53);
  k998.add(a0);
  k998.add(a1);
  k998.add(b0);
  zf::S res999;
  if (rt.look(k998, res999)) return res999;
  const zf::S s1001 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s1000;
  {
    zf::Acc acc1005(st);
    for (zf::Arcs it1002(st, s1001); it1002.next();) {
      rt.tick();
      const zf::Label h1003 = it1002.label;
      const zf::S t1004 = it1002.target;
      const zf::S s1007 = r62(rt, a0, a1, t1004);
      const zf::S r1006 = s1007;
      acc1005.add(r1006);
    }
    s1000 = acc1005.done();
  }
  const zf::S s1009 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1008;
  {
    zf::Acc acc1013(st);
    for (zf::Arcs it1010(st, s1009); it1010.next();) {
      rt.tick();
      const zf::Label h1011 = it1010.label;
      const zf::S t1012 = it1010.target;
      const zf::S s1015 = r63(rt, a0, a1, t1012);
      const zf::S r1014 = s1015;
      acc1013.add(r1014);
    }
    s1008 = acc1013.done();
  }
  res999 = zf::mat(st, zf::uni(zf::base(s1000), zf::base(s1008)));
  rt.keep(k998, res999);
  return res999;
}
static zf::S r53(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1016(-54);
  k1016.add(a0);
  k1016.add(a1);
  k1016.add(b0);
  zf::S res1017;
  if (rt.look(k1016, res1017)) return res1017;
  const zf::S s1019 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s1018;
  {
    zf::Acc acc1023(st);
    for (zf::Arcs it1020(st, s1019); it1020.next();) {
      rt.tick();
      const zf::Label h1021 = it1020.label;
      const zf::S t1022 = it1020.target;
      const zf::S s1025 = r62(rt, a0, a1, t1022);
      const zf::S r1024 = s1025;
      acc1023.add(r1024);
    }
    s1018 = acc1023.done();
  }
  const zf::S s1027 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1026;
  {
    zf::Acc acc1031(st);
    for (zf::Arcs it1028(st, s1027); it1028.next();) {
      rt.tick();
      const zf::Label h1029 = it1028.label;
      const zf::S t1030 = it1028.target;
      const zf::S s1033 = r54(rt, a0, a1, t1030);
      const zf::S r1032 = s1033;
      acc1031.add(r1032);
    }
    s1026 = acc1031.done();
  }
  res1017 = zf::mat(st, zf::uni(zf::base(s1018), zf::base(s1026)));
  rt.keep(k1016, res1017);
  return res1017;
}
static zf::S r54(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1034(-55);
  k1034.add(a0);
  k1034.add(a1);
  k1034.add(b0);
  zf::S res1035;
  if (rt.look(k1034, res1035)) return res1035;
  const zf::Path p1036 = zf::Path::cat(a0, a1);
  res1035 = zf::mat(st, zf::single(st, p1036));
  rt.keep(k1034, res1035);
  return res1035;
}
static zf::S r55(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1037(-56);
  k1037.add(a0);
  k1037.add(b0);
  zf::S res1038;
  if (rt.look(k1037, res1038)) return res1038;
  const zf::S s1040 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1046 = zf::Path::cat(a0, K[3]);
  zf::S s1039;
  {
    zf::Acc acc1044(st);
    for (zf::Arcs it1041(st, s1040); it1041.next();) {
      rt.tick();
      const zf::Label h1042 = it1041.label;
      const zf::S t1043 = it1041.target;
      const zf::S s1047 = r19(rt, p1046, t1043);
      const zf::S r1045 = s1047;
      acc1044.add(r1045);
    }
    s1039 = acc1044.done();
  }
  res1038 = s1039;
  rt.keep(k1037, res1038);
  return res1038;
}
static zf::S r56(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1048(-57);
  k1048.add(a0);
  k1048.add(a1);
  k1048.add(b0);
  zf::S res1049;
  if (rt.look(k1048, res1049)) return res1049;
  const zf::S s1051 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p1057 = zf::Path::cat(a0, K[1]);
  zf::S s1050;
  {
    zf::Acc acc1055(st);
    for (zf::Arcs it1052(st, s1051); it1052.next();) {
      rt.tick();
      const zf::Label h1053 = it1052.label;
      const zf::S t1054 = it1052.target;
      const zf::S s1058 = r64(rt, p1057, a1, t1054);
      const zf::S r1056 = s1058;
      acc1055.add(r1056);
    }
    s1050 = acc1055.done();
  }
  const zf::S s1060 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1066 = zf::Path::cat(a0, K[3]);
  zf::S s1059;
  {
    zf::Acc acc1064(st);
    for (zf::Arcs it1061(st, s1060); it1061.next();) {
      rt.tick();
      const zf::Label h1062 = it1061.label;
      const zf::S t1063 = it1061.target;
      const zf::S s1067 = r65(rt, p1066, a1, t1063);
      const zf::S r1065 = s1067;
      acc1064.add(r1065);
    }
    s1059 = acc1064.done();
  }
  res1049 = zf::mat(st, zf::uni(zf::base(s1050), zf::base(s1059)));
  rt.keep(k1048, res1049);
  return res1049;
}
static zf::S r57(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1068(-58);
  k1068.add(a0);
  k1068.add(a1);
  k1068.add(b0);
  zf::S res1069;
  if (rt.look(k1068, res1069)) return res1069;
  const zf::S s1071 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p1077 = zf::Path::cat(a0, K[1]);
  zf::S s1070;
  {
    zf::Acc acc1075(st);
    for (zf::Arcs it1072(st, s1071); it1072.next();) {
      rt.tick();
      const zf::Label h1073 = it1072.label;
      const zf::S t1074 = it1072.target;
      const zf::S s1078 = r64(rt, p1077, a1, t1074);
      const zf::S r1076 = s1078;
      acc1075.add(r1076);
    }
    s1070 = acc1075.done();
  }
  const zf::S s1080 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1086 = zf::Path::cat(a0, K[3]);
  zf::S s1079;
  {
    zf::Acc acc1084(st);
    for (zf::Arcs it1081(st, s1080); it1081.next();) {
      rt.tick();
      const zf::Label h1082 = it1081.label;
      const zf::S t1083 = it1081.target;
      const zf::S s1087 = r58(rt, p1086, a1, t1083);
      const zf::S r1085 = s1087;
      acc1084.add(r1085);
    }
    s1079 = acc1084.done();
  }
  res1069 = zf::mat(st, zf::uni(zf::base(s1070), zf::base(s1079)));
  rt.keep(k1068, res1069);
  return res1069;
}
static zf::S r58(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1088(-59);
  k1088.add(a0);
  k1088.add(a1);
  k1088.add(b0);
  zf::S res1089;
  if (rt.look(k1088, res1089)) return res1089;
  const zf::S s1090 = r40(rt, a1, a0);
  res1089 = s1090;
  rt.keep(k1088, res1089);
  return res1089;
}
static zf::S r59(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1091(-60);
  k1091.add(a0);
  k1091.add(a1);
  k1091.add(b0);
  k1091.add(b1);
  zf::S res1092;
  if (rt.look(k1091, res1092)) return res1092;
  const zf::S s1094 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1100 = zf::Path::cat(a0, K[3]);
  zf::S s1093;
  {
    zf::Acc acc1098(st);
    for (zf::Arcs it1095(st, s1094); it1095.next();) {
      rt.tick();
      const zf::Label h1096 = it1095.label;
      const zf::S t1097 = it1095.target;
      const zf::S s1101 = r66(rt, p1100, a1, t1097, b1);
      const zf::S r1099 = s1101;
      acc1098.add(r1099);
    }
    s1093 = acc1098.done();
  }
  res1092 = s1093;
  rt.keep(k1091, res1092);
  return res1092;
}
static zf::S r60(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1102(-61);
  k1102.add(a0);
  k1102.add(a1);
  k1102.add(b0);
  k1102.add(b1);
  zf::S res1103;
  if (rt.look(k1102, res1103)) return res1103;
  const zf::S s1105 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1111 = zf::Path::cat(a0, K[3]);
  zf::S s1104;
  {
    zf::Acc acc1109(st);
    for (zf::Arcs it1106(st, s1105); it1106.next();) {
      rt.tick();
      const zf::Label h1107 = it1106.label;
      const zf::S t1108 = it1106.target;
      const zf::S s1112 = r36(rt, p1111, a1, t1108, b1);
      const zf::S r1110 = s1112;
      acc1109.add(r1110);
    }
    s1104 = acc1109.done();
  }
  res1103 = s1104;
  rt.keep(k1102, res1103);
  return res1103;
}
static zf::S r61(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1113(-62);
  k1113.add(a0);
  k1113.add(a1);
  k1113.add(b0);
  k1113.add(b1);
  zf::S res1114;
  if (rt.look(k1113, res1114)) return res1114;
  const zf::S s1116 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1122 = zf::Path::cat(a0, K[3]);
  zf::S s1115;
  {
    zf::Acc acc1120(st);
    for (zf::Arcs it1117(st, s1116); it1117.next();) {
      rt.tick();
      const zf::Label h1118 = it1117.label;
      const zf::S t1119 = it1117.target;
      const zf::S s1123 = r28(rt, p1122, a1, t1119, b1);
      const zf::S r1121 = s1123;
      acc1120.add(r1121);
    }
    s1115 = acc1120.done();
  }
  res1114 = s1115;
  rt.keep(k1113, res1114);
  return res1114;
}
static zf::S r62(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1124(-63);
  k1124.add(a0);
  k1124.add(a1);
  k1124.add(b0);
  zf::S res1125;
  if (rt.look(k1124, res1125)) return res1125;
  const zf::S s1127 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s1126;
  {
    zf::Acc acc1131(st);
    for (zf::Arcs it1128(st, s1127); it1128.next();) {
      rt.tick();
      const zf::Label h1129 = it1128.label;
      const zf::S t1130 = it1128.target;
      const zf::S s1133 = r67(rt, a0, a1, t1130);
      const zf::S r1132 = s1133;
      acc1131.add(r1132);
    }
    s1126 = acc1131.done();
  }
  const zf::S s1135 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1134;
  {
    zf::Acc acc1139(st);
    for (zf::Arcs it1136(st, s1135); it1136.next();) {
      rt.tick();
      const zf::Label h1137 = it1136.label;
      const zf::S t1138 = it1136.target;
      const zf::S s1141 = r68(rt, a0, a1, t1138);
      const zf::S r1140 = s1141;
      acc1139.add(r1140);
    }
    s1134 = acc1139.done();
  }
  res1125 = zf::mat(st, zf::uni(zf::base(s1126), zf::base(s1134)));
  rt.keep(k1124, res1125);
  return res1125;
}
static zf::S r63(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1142(-64);
  k1142.add(a0);
  k1142.add(a1);
  k1142.add(b0);
  zf::S res1143;
  if (rt.look(k1142, res1143)) return res1143;
  const zf::S s1145 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s1144;
  {
    zf::Acc acc1149(st);
    for (zf::Arcs it1146(st, s1145); it1146.next();) {
      rt.tick();
      const zf::Label h1147 = it1146.label;
      const zf::S t1148 = it1146.target;
      const zf::S s1151 = r67(rt, a0, a1, t1148);
      const zf::S r1150 = s1151;
      acc1149.add(r1150);
    }
    s1144 = acc1149.done();
  }
  const zf::S s1153 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1152;
  {
    zf::Acc acc1157(st);
    for (zf::Arcs it1154(st, s1153); it1154.next();) {
      rt.tick();
      const zf::Label h1155 = it1154.label;
      const zf::S t1156 = it1154.target;
      const zf::S s1159 = r54(rt, a0, a1, t1156);
      const zf::S r1158 = s1159;
      acc1157.add(r1158);
    }
    s1152 = acc1157.done();
  }
  res1143 = zf::mat(st, zf::uni(zf::base(s1144), zf::base(s1152)));
  rt.keep(k1142, res1143);
  return res1143;
}
static zf::S r64(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1160(-65);
  k1160.add(a0);
  k1160.add(a1);
  k1160.add(b0);
  zf::S res1161;
  if (rt.look(k1160, res1161)) return res1161;
  const zf::S s1163 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p1169 = zf::Path::cat(a0, K[1]);
  zf::S s1162;
  {
    zf::Acc acc1167(st);
    for (zf::Arcs it1164(st, s1163); it1164.next();) {
      rt.tick();
      const zf::Label h1165 = it1164.label;
      const zf::S t1166 = it1164.target;
      const zf::S s1170 = r69(rt, p1169, a1, t1166);
      const zf::S r1168 = s1170;
      acc1167.add(r1168);
    }
    s1162 = acc1167.done();
  }
  const zf::S s1172 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1178 = zf::Path::cat(a0, K[3]);
  zf::S s1171;
  {
    zf::Acc acc1176(st);
    for (zf::Arcs it1173(st, s1172); it1173.next();) {
      rt.tick();
      const zf::Label h1174 = it1173.label;
      const zf::S t1175 = it1173.target;
      const zf::S s1179 = r70(rt, p1178, a1, t1175);
      const zf::S r1177 = s1179;
      acc1176.add(r1177);
    }
    s1171 = acc1176.done();
  }
  res1161 = zf::mat(st, zf::uni(zf::base(s1162), zf::base(s1171)));
  rt.keep(k1160, res1161);
  return res1161;
}
static zf::S r65(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1180(-66);
  k1180.add(a0);
  k1180.add(a1);
  k1180.add(b0);
  zf::S res1181;
  if (rt.look(k1180, res1181)) return res1181;
  const zf::S s1183 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p1189 = zf::Path::cat(a0, K[1]);
  zf::S s1182;
  {
    zf::Acc acc1187(st);
    for (zf::Arcs it1184(st, s1183); it1184.next();) {
      rt.tick();
      const zf::Label h1185 = it1184.label;
      const zf::S t1186 = it1184.target;
      const zf::S s1190 = r69(rt, p1189, a1, t1186);
      const zf::S r1188 = s1190;
      acc1187.add(r1188);
    }
    s1182 = acc1187.done();
  }
  const zf::S s1192 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1198 = zf::Path::cat(a0, K[3]);
  zf::S s1191;
  {
    zf::Acc acc1196(st);
    for (zf::Arcs it1193(st, s1192); it1193.next();) {
      rt.tick();
      const zf::Label h1194 = it1193.label;
      const zf::S t1195 = it1193.target;
      const zf::S s1199 = r58(rt, p1198, a1, t1195);
      const zf::S r1197 = s1199;
      acc1196.add(r1197);
    }
    s1191 = acc1196.done();
  }
  res1181 = zf::mat(st, zf::uni(zf::base(s1182), zf::base(s1191)));
  rt.keep(k1180, res1181);
  return res1181;
}
static zf::S r66(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1200(-67);
  k1200.add(a0);
  k1200.add(a1);
  k1200.add(b0);
  k1200.add(b1);
  zf::S res1201;
  if (rt.look(k1200, res1201)) return res1201;
  const zf::S s1203 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1209 = zf::Path::cat(a0, K[3]);
  zf::S s1202;
  {
    zf::Acc acc1207(st);
    for (zf::Arcs it1204(st, s1203); it1204.next();) {
      rt.tick();
      const zf::Label h1205 = it1204.label;
      const zf::S t1206 = it1204.target;
      const zf::S s1210 = r36(rt, p1209, a1, t1206, b1);
      const zf::S r1208 = s1210;
      acc1207.add(r1208);
    }
    s1202 = acc1207.done();
  }
  res1201 = s1202;
  rt.keep(k1200, res1201);
  return res1201;
}
static zf::S r67(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1211(-68);
  k1211.add(a0);
  k1211.add(a1);
  k1211.add(b0);
  zf::S res1212;
  if (rt.look(k1211, res1212)) return res1212;
  const zf::S s1214 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1213;
  {
    zf::Acc acc1218(st);
    for (zf::Arcs it1215(st, s1214); it1215.next();) {
      rt.tick();
      const zf::Label h1216 = it1215.label;
      const zf::S t1217 = it1215.target;
      const zf::S s1220 = r71(rt, a0, a1, t1217);
      const zf::S r1219 = s1220;
      acc1218.add(r1219);
    }
    s1213 = acc1218.done();
  }
  res1212 = s1213;
  rt.keep(k1211, res1212);
  return res1212;
}
static zf::S r68(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1221(-69);
  k1221.add(a0);
  k1221.add(a1);
  k1221.add(b0);
  zf::S res1222;
  if (rt.look(k1221, res1222)) return res1222;
  const zf::S s1224 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1223;
  {
    zf::Acc acc1228(st);
    for (zf::Arcs it1225(st, s1224); it1225.next();) {
      rt.tick();
      const zf::Label h1226 = it1225.label;
      const zf::S t1227 = it1225.target;
      const zf::S s1230 = r54(rt, a0, a1, t1227);
      const zf::S r1229 = s1230;
      acc1228.add(r1229);
    }
    s1223 = acc1228.done();
  }
  res1222 = s1223;
  rt.keep(k1221, res1222);
  return res1222;
}
static zf::S r69(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1231(-70);
  k1231.add(a0);
  k1231.add(a1);
  k1231.add(b0);
  zf::S res1232;
  if (rt.look(k1231, res1232)) return res1232;
  const zf::S s1234 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1240 = zf::Path::cat(a0, K[3]);
  zf::S s1233;
  {
    zf::Acc acc1238(st);
    for (zf::Arcs it1235(st, s1234); it1235.next();) {
      rt.tick();
      const zf::Label h1236 = it1235.label;
      const zf::S t1237 = it1235.target;
      const zf::S s1241 = r72(rt, p1240, a1, t1237);
      const zf::S r1239 = s1241;
      acc1238.add(r1239);
    }
    s1233 = acc1238.done();
  }
  res1232 = s1233;
  rt.keep(k1231, res1232);
  return res1232;
}
static zf::S r70(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1242(-71);
  k1242.add(a0);
  k1242.add(a1);
  k1242.add(b0);
  zf::S res1243;
  if (rt.look(k1242, res1243)) return res1243;
  const zf::S s1245 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1251 = zf::Path::cat(a0, K[3]);
  zf::S s1244;
  {
    zf::Acc acc1249(st);
    for (zf::Arcs it1246(st, s1245); it1246.next();) {
      rt.tick();
      const zf::Label h1247 = it1246.label;
      const zf::S t1248 = it1246.target;
      const zf::S s1252 = r58(rt, p1251, a1, t1248);
      const zf::S r1250 = s1252;
      acc1249.add(r1250);
    }
    s1244 = acc1249.done();
  }
  res1243 = s1244;
  rt.keep(k1242, res1243);
  return res1243;
}
static zf::S r71(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1253(-72);
  k1253.add(a0);
  k1253.add(a1);
  k1253.add(b0);
  zf::S res1254;
  if (rt.look(k1253, res1254)) return res1254;
  const zf::S s1256 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s1255;
  {
    zf::Acc acc1260(st);
    for (zf::Arcs it1257(st, s1256); it1257.next();) {
      rt.tick();
      const zf::Label h1258 = it1257.label;
      const zf::S t1259 = it1257.target;
      const zf::S s1262 = r54(rt, a0, a1, t1259);
      const zf::S r1261 = s1262;
      acc1260.add(r1261);
    }
    s1255 = acc1260.done();
  }
  res1254 = s1255;
  rt.keep(k1253, res1254);
  return res1254;
}
static zf::S r72(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1263(-73);
  k1263.add(a0);
  k1263.add(a1);
  k1263.add(b0);
  zf::S res1264;
  if (rt.look(k1263, res1264)) return res1264;
  const zf::S s1266 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1272 = zf::Path::cat(a0, K[3]);
  zf::S s1265;
  {
    zf::Acc acc1270(st);
    for (zf::Arcs it1267(st, s1266); it1267.next();) {
      rt.tick();
      const zf::Label h1268 = it1267.label;
      const zf::S t1269 = it1267.target;
      const zf::S s1273 = r58(rt, p1272, a1, t1269);
      const zf::S r1271 = s1273;
      acc1270.add(r1271);
    }
    s1265 = acc1270.done();
  }
  res1264 = s1265;
  rt.keep(k1263, res1264);
  return res1264;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K[0]);
  const zf::S s3 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s4 = zf::mat(st, zf::res(st, zf::base(s2), zf::base(s3)));
  const zf::Path p10 = zf::Path::cat(K[2], K[1]);
  zf::S s1;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, s4); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      const zf::S s11 = r0(rt, p10, t7, M[0]);
      const zf::S r9 = s11;
      acc8.add(r9);
    }
    s1 = acc8.done();
  }
  const zf::S s13 = zf::mat(st, zf::single(st, K[3]));
  const zf::S s14 = zf::mat(st, zf::res(st, zf::base(s2), zf::base(s13)));
  const zf::Path p20 = zf::Path::cat(K[2], K[3]);
  zf::S s12;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, s14); it15.next();) {
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::S s21 = r1(rt, p20, t17, M[0]);
      const zf::S r19 = s21;
      acc18.add(r19);
    }
    s12 = acc18.done();
  }
  const zf::S s23 = r2(rt, K[2], s2);
  const zf::S s24 = zf::mat(st, zf::res(st, zf::base(s23), zf::base(s3)));
  zf::S s22;
  {
    zf::Acc acc28(st);
    for (zf::Arcs it25(st, s24); it25.next();) {
      rt.tick();
      const zf::Label h26 = it25.label;
      const zf::S t27 = it25.target;
      const zf::S s30 = r3(rt, p10, t27, M[0]);
      const zf::S r29 = s30;
      acc28.add(r29);
    }
    s22 = acc28.done();
  }
  const zf::S s32 = zf::mat(st, zf::res(st, zf::base(s23), zf::base(s13)));
  zf::S s31;
  {
    zf::Acc acc36(st);
    for (zf::Arcs it33(st, s32); it33.next();) {
      rt.tick();
      const zf::Label h34 = it33.label;
      const zf::S t35 = it33.target;
      const zf::S s38 = r4(rt, p20, t35, M[0]);
      const zf::S r37 = s38;
      acc36.add(r37);
    }
    s31 = acc36.done();
  }
  return zf::mat(st, zf::wrap(zf::union_of({s1, s12, s22, s31}), K[0]));
}
}

static const zf::Program programs[] = {
  {"7d4d822aecf39889a485", &p0::run, 4, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
