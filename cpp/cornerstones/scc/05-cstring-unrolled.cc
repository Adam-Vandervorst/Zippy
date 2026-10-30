// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 6e2304940c49540f5e72
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "65.64.67.65.00"
//   K[1] = ""
//   K[2] = "00"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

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
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r22(zf::Rt& rt, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r28(zf::Rt& rt, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r34(zf::Rt& rt, zf::S b0);
static zf::S r35(zf::Rt& rt, zf::S b0);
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
      const zf::S s26 = r5(rt, p25, t21);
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
  const zf::Path p36 = zf::Path::cat(a0, K[2]);
  zf::S s29;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, s30); it31.next();) {
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S s37 = r6(rt, p36, t33);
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
      const zf::Path p46 = zf::Path::cat(a0, hp45);
      const zf::S s47 = r7(rt, p46, t42);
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
      const zf::S s58 = r8(rt, p57, t54);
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
      const zf::S s68 = r9(rt, p67, t63);
      const zf::S r65 = s68;
      acc64.add(r65);
    }
    s59 = acc64.done();
  }
  res49 = zf::mat(st, zf::uni(zf::base(s50), zf::base(s59)));
  rt.keep(k48, res49);
  return res49;
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k69(-4);
  k69.add(b0);
  k69.add(b1);
  k69.add(b2);
  zf::S res70;
  if (rt.look(k69, res70)) return res70;
  const zf::S s71 = st.range(b2, 1, 2);
  const zf::S s72 = r10(rt, K[1], s71, b1, b0, b2);
  res70 = s72;
  rt.keep(k69, res70);
  return res70;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k73(-5);
  k73.add(a0);
  k73.add(b0);
  zf::S res74;
  if (rt.look(k73, res74)) return res74;
  const zf::S s75 = r11(rt, K[1], a0, b0);
  res74 = s75;
  rt.keep(k73, res74);
  return res74;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k76(-6);
  k76.add(a0);
  k76.add(b0);
  zf::S res77;
  if (rt.look(k76, res77)) return res77;
  const zf::S s79 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p85 = zf::Path::cat(a0, K[2]);
  zf::S s78;
  {
    zf::Acc acc83(st);
    for (zf::Arcs it80(st, s79); it80.next();) {
      rt.tick();
      const zf::Label h81 = it80.label;
      const zf::S t82 = it80.target;
      const zf::S s86 = r4(rt, p85, t82);
      const zf::S r84 = s86;
      acc83.add(r84);
    }
    s78 = acc83.done();
  }
  const zf::S s88 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s87;
  {
    zf::Acc acc92(st);
    for (zf::Arcs it89(st, s88); it89.next();) {
      rt.tick();
      const zf::Label h90 = it89.label;
      const zf::S t91 = it89.target;
      const zf::Path hp94 = zf::Path::one(h90);
      const zf::Path p95 = zf::Path::cat(a0, hp94);
      const zf::S s96 = r12(rt, p95, t91);
      const zf::S r93 = s96;
      acc92.add(r93);
    }
    s87 = acc92.done();
  }
  res77 = zf::mat(st, zf::uni(zf::base(s78), zf::base(s87)));
  rt.keep(k76, res77);
  return res77;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k97(-7);
  k97.add(a0);
  k97.add(b0);
  zf::S res98;
  if (rt.look(k97, res98)) return res98;
  res98 = zf::mat(st, zf::single(st, a0));
  rt.keep(k97, res98);
  return res98;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k99(-8);
  k99.add(a0);
  k99.add(b0);
  zf::S res100;
  if (rt.look(k99, res100)) return res100;
  const zf::S s102 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p108 = zf::Path::cat(a0, K[2]);
  zf::S s101;
  {
    zf::Acc acc106(st);
    for (zf::Arcs it103(st, s102); it103.next();) {
      rt.tick();
      const zf::Label h104 = it103.label;
      const zf::S t105 = it103.target;
      const zf::S s109 = r6(rt, p108, t105);
      const zf::S r107 = s109;
      acc106.add(r107);
    }
    s101 = acc106.done();
  }
  const zf::S s111 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s110;
  {
    zf::Acc acc115(st);
    for (zf::Arcs it112(st, s111); it112.next();) {
      rt.tick();
      const zf::Label h113 = it112.label;
      const zf::S t114 = it112.target;
      const zf::Path hp117 = zf::Path::one(h113);
      const zf::Path p118 = zf::Path::cat(a0, hp117);
      const zf::S s119 = r13(rt, p118, t114);
      const zf::S r116 = s119;
      acc115.add(r116);
    }
    s110 = acc115.done();
  }
  res100 = zf::mat(st, zf::uni(zf::base(s101), zf::base(s110)));
  rt.keep(k99, res100);
  return res100;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k120(-9);
  k120.add(a0);
  k120.add(b0);
  zf::S res121;
  if (rt.look(k120, res121)) return res121;
  res121 = zf::mat(st, zf::single(st, a0));
  rt.keep(k120, res121);
  return res121;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k122(-10);
  k122.add(a0);
  k122.add(b0);
  zf::S res123;
  if (rt.look(k122, res123)) return res123;
  const zf::S s125 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p131 = zf::Path::cat(a0, K[2]);
  zf::S s124;
  {
    zf::Acc acc129(st);
    for (zf::Arcs it126(st, s125); it126.next();) {
      rt.tick();
      const zf::Label h127 = it126.label;
      const zf::S t128 = it126.target;
      const zf::S s132 = r8(rt, p131, t128);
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
      const zf::Path p141 = zf::Path::cat(a0, hp140);
      const zf::S s142 = r14(rt, p141, t137);
      const zf::S r139 = s142;
      acc138.add(r139);
    }
    s133 = acc138.done();
  }
  res123 = zf::mat(st, zf::uni(zf::base(s124), zf::base(s133)));
  rt.keep(k122, res123);
  return res123;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k143(-11);
  k143.add(a0);
  k143.add(b0);
  k143.add(b1);
  k143.add(b2);
  k143.add(b3);
  zf::S res144;
  if (rt.look(k143, res144)) return res144;
  const zf::S s146 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p153 = zf::Path::cat(a0, K[2]);
  zf::S s145;
  {
    zf::Acc acc150(st);
    for (zf::Arcs it147(st, s146); it147.next();) {
      rt.tick();
      const zf::Label h148 = it147.label;
      const zf::S t149 = it147.target;
      zf::Key k152(-58884234);
      k152.add(990436319);
      k152.add(h148);
      k152.add(t149);
      k152.add(p153);
      k152.add(b1);
      k152.add(b2);
      k152.add(b3);
      zf::S r151;
      if (!rt.look(k152, r151)) {
        const zf::S s154 = r15(rt, p153, t149, b1, b2, b3);
        r151 = s154;
        rt.keep(k152, r151);
      }
      acc150.add(r151);
    }
    s145 = acc150.done();
  }
  const zf::S s156 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s155;
  {
    zf::Acc acc160(st);
    for (zf::Arcs it157(st, s156); it157.next();) {
      rt.tick();
      const zf::Label h158 = it157.label;
      const zf::S t159 = it157.target;
      zf::Key k162(864617571);
      k162.add(-1895576668);
      k162.add(h158);
      k162.add(t159);
      k162.add(a0);
      k162.add(b1);
      k162.add(b2);
      k162.add(b3);
      zf::S r161;
      if (!rt.look(k162, r161)) {
        const zf::Path hp163 = zf::Path::one(h158);
        const zf::Path p164 = zf::Path::cat(a0, hp163);
        const zf::S s165 = r16(rt, p164, t159, b1, b2, b3);
        r161 = s165;
        rt.keep(k162, r161);
      }
      acc160.add(r161);
    }
    s155 = acc160.done();
  }
  res144 = zf::mat(st, zf::uni(zf::base(s145), zf::base(s155)));
  rt.keep(k143, res144);
  return res144;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k166(-12);
  k166.add(a0);
  k166.add(a1);
  k166.add(b0);
  zf::S res167;
  if (rt.look(k166, res167)) return res167;
  const zf::S s169 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p175 = zf::Path::cat(a0, K[2]);
  zf::S s168;
  {
    zf::Acc acc173(st);
    for (zf::Arcs it170(st, s169); it170.next();) {
      rt.tick();
      const zf::Label h171 = it170.label;
      const zf::S t172 = it170.target;
      const zf::S s176 = r17(rt, p175, a1, t172);
      const zf::S r174 = s176;
      acc173.add(r174);
    }
    s168 = acc173.done();
  }
  const zf::S s178 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s177;
  {
    zf::Acc acc182(st);
    for (zf::Arcs it179(st, s178); it179.next();) {
      rt.tick();
      const zf::Label h180 = it179.label;
      const zf::S t181 = it179.target;
      const zf::Path hp184 = zf::Path::one(h180);
      const zf::Path p185 = zf::Path::cat(a0, hp184);
      const zf::S s186 = r18(rt, p185, a1, t181);
      const zf::S r183 = s186;
      acc182.add(r183);
    }
    s177 = acc182.done();
  }
  res167 = zf::mat(st, zf::uni(zf::base(s168), zf::base(s177)));
  rt.keep(k166, res167);
  return res167;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k187(-13);
  k187.add(a0);
  k187.add(b0);
  zf::S res188;
  if (rt.look(k187, res188)) return res188;
  const zf::S s190 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p196 = zf::Path::cat(a0, K[2]);
  zf::S s189;
  {
    zf::Acc acc194(st);
    for (zf::Arcs it191(st, s190); it191.next();) {
      rt.tick();
      const zf::Label h192 = it191.label;
      const zf::S t193 = it191.target;
      const zf::S s197 = r4(rt, p196, t193);
      const zf::S r195 = s197;
      acc194.add(r195);
    }
    s189 = acc194.done();
  }
  const zf::S s199 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s198;
  {
    zf::Acc acc203(st);
    for (zf::Arcs it200(st, s199); it200.next();) {
      rt.tick();
      const zf::Label h201 = it200.label;
      const zf::S t202 = it200.target;
      const zf::Path hp205 = zf::Path::one(h201);
      const zf::Path p206 = zf::Path::cat(a0, hp205);
      const zf::S s207 = r19(rt, p206, t202);
      const zf::S r204 = s207;
      acc203.add(r204);
    }
    s198 = acc203.done();
  }
  res188 = zf::mat(st, zf::uni(zf::base(s189), zf::base(s198)));
  rt.keep(k187, res188);
  return res188;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k208(-14);
  k208.add(a0);
  k208.add(b0);
  zf::S res209;
  if (rt.look(k208, res209)) return res209;
  const zf::S s211 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p217 = zf::Path::cat(a0, K[2]);
  zf::S s210;
  {
    zf::Acc acc215(st);
    for (zf::Arcs it212(st, s211); it212.next();) {
      rt.tick();
      const zf::Label h213 = it212.label;
      const zf::S t214 = it212.target;
      const zf::S s218 = r6(rt, p217, t214);
      const zf::S r216 = s218;
      acc215.add(r216);
    }
    s210 = acc215.done();
  }
  const zf::S s220 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s219;
  {
    zf::Acc acc224(st);
    for (zf::Arcs it221(st, s220); it221.next();) {
      rt.tick();
      const zf::Label h222 = it221.label;
      const zf::S t223 = it221.target;
      const zf::Path hp226 = zf::Path::one(h222);
      const zf::Path p227 = zf::Path::cat(a0, hp226);
      const zf::S s228 = r20(rt, p227, t223);
      const zf::S r225 = s228;
      acc224.add(r225);
    }
    s219 = acc224.done();
  }
  res209 = zf::mat(st, zf::uni(zf::base(s210), zf::base(s219)));
  rt.keep(k208, res209);
  return res209;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k229(-15);
  k229.add(a0);
  k229.add(b0);
  zf::S res230;
  if (rt.look(k229, res230)) return res230;
  const zf::S s232 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p238 = zf::Path::cat(a0, K[2]);
  zf::S s231;
  {
    zf::Acc acc236(st);
    for (zf::Arcs it233(st, s232); it233.next();) {
      rt.tick();
      const zf::Label h234 = it233.label;
      const zf::S t235 = it233.target;
      const zf::S s239 = r8(rt, p238, t235);
      const zf::S r237 = s239;
      acc236.add(r237);
    }
    s231 = acc236.done();
  }
  const zf::S s241 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s240;
  {
    zf::Acc acc245(st);
    for (zf::Arcs it242(st, s241); it242.next();) {
      rt.tick();
      const zf::Label h243 = it242.label;
      const zf::S t244 = it242.target;
      const zf::Path hp247 = zf::Path::one(h243);
      const zf::Path p248 = zf::Path::cat(a0, hp247);
      const zf::S s249 = r21(rt, p248, t244);
      const zf::S r246 = s249;
      acc245.add(r246);
    }
    s240 = acc245.done();
  }
  res230 = zf::mat(st, zf::uni(zf::base(s231), zf::base(s240)));
  rt.keep(k229, res230);
  return res230;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k250(-16);
  k250.add(a0);
  k250.add(b0);
  k250.add(b1);
  k250.add(b2);
  k250.add(b3);
  zf::S res251;
  if (rt.look(k250, res251)) return res251;
  const zf::S s253 = zf::mat(st, zf::single(st, a0));
  zf::S s252;
  {
    zf::S cur254 = s253;
    for (;;) {
      rt.tick();
      const zf::S s256 = r22(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(cur254), zf::base(b3)))));
      const zf::S nx255 = st.uni(cur254, zf::mat(st, zf::inter(zf::uni(zf::base(cur254), zf::base(s256)), zf::base(b3))));
      if (nx255 == cur254) break;
      cur254 = nx255;
    }
    s252 = cur254;
  }
  zf::S s257;
  {
    zf::S cur258 = s253;
    for (;;) {
      rt.tick();
      const zf::S s260 = r22(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(cur258), zf::base(b3)))));
      const zf::S nx259 = st.uni(cur258, zf::mat(st, zf::inter(zf::uni(zf::base(cur258), zf::base(s260)), zf::base(b3))));
      if (nx259 == cur258) break;
      cur258 = nx259;
    }
    s257 = cur258;
  }
  const zf::S s261 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s252), zf::base(s257))));
  const zf::S s262 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s257), zf::base(s252))));
  const zf::S s263 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s252)), zf::base(s257))));
  res251 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s252), zf::base(s257)), zf::base(s253)), a0)), s261, s262, s263}));
  rt.keep(k250, res251);
  return res251;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k264(-17);
  k264.add(a0);
  k264.add(b0);
  k264.add(b1);
  k264.add(b2);
  k264.add(b3);
  zf::S res265;
  if (rt.look(k264, res265)) return res265;
  const zf::S s267 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p274 = zf::Path::cat(a0, K[2]);
  zf::S s266;
  {
    zf::Acc acc271(st);
    for (zf::Arcs it268(st, s267); it268.next();) {
      rt.tick();
      const zf::Label h269 = it268.label;
      const zf::S t270 = it268.target;
      zf::Key k273(-409254256);
      k273.add(481448933);
      k273.add(h269);
      k273.add(t270);
      k273.add(p274);
      k273.add(b1);
      k273.add(b2);
      k273.add(b3);
      zf::S r272;
      if (!rt.look(k273, r272)) {
        const zf::S s275 = r15(rt, p274, t270, b1, b2, b3);
        r272 = s275;
        rt.keep(k273, r272);
      }
      acc271.add(r272);
    }
    s266 = acc271.done();
  }
  const zf::S s277 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s276;
  {
    zf::Acc acc281(st);
    for (zf::Arcs it278(st, s277); it278.next();) {
      rt.tick();
      const zf::Label h279 = it278.label;
      const zf::S t280 = it278.target;
      zf::Key k283(-421617596);
      k283.add(-707966179);
      k283.add(h279);
      k283.add(t280);
      k283.add(a0);
      k283.add(b1);
      k283.add(b2);
      k283.add(b3);
      zf::S r282;
      if (!rt.look(k283, r282)) {
        const zf::Path hp284 = zf::Path::one(h279);
        const zf::Path p285 = zf::Path::cat(a0, hp284);
        const zf::S s286 = r23(rt, p285, t280, b1, b2, b3);
        r282 = s286;
        rt.keep(k283, r282);
      }
      acc281.add(r282);
    }
    s276 = acc281.done();
  }
  res265 = zf::mat(st, zf::uni(zf::base(s266), zf::base(s276)));
  rt.keep(k264, res265);
  return res265;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k287(-18);
  k287.add(a0);
  k287.add(a1);
  k287.add(b0);
  zf::S res288;
  if (rt.look(k287, res288)) return res288;
  const zf::Path p289 = zf::Path::cat(a0, a1);
  res288 = zf::mat(st, zf::single(st, p289));
  rt.keep(k287, res288);
  return res288;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k290(-19);
  k290.add(a0);
  k290.add(a1);
  k290.add(b0);
  zf::S res291;
  if (rt.look(k290, res291)) return res291;
  const zf::S s293 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p299 = zf::Path::cat(a0, K[2]);
  zf::S s292;
  {
    zf::Acc acc297(st);
    for (zf::Arcs it294(st, s293); it294.next();) {
      rt.tick();
      const zf::Label h295 = it294.label;
      const zf::S t296 = it294.target;
      const zf::S s300 = r17(rt, p299, a1, t296);
      const zf::S r298 = s300;
      acc297.add(r298);
    }
    s292 = acc297.done();
  }
  const zf::S s302 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s301;
  {
    zf::Acc acc306(st);
    for (zf::Arcs it303(st, s302); it303.next();) {
      rt.tick();
      const zf::Label h304 = it303.label;
      const zf::S t305 = it303.target;
      const zf::Path hp308 = zf::Path::one(h304);
      const zf::Path p309 = zf::Path::cat(a0, hp308);
      const zf::S s310 = r24(rt, p309, a1, t305);
      const zf::S r307 = s310;
      acc306.add(r307);
    }
    s301 = acc306.done();
  }
  res291 = zf::mat(st, zf::uni(zf::base(s292), zf::base(s301)));
  rt.keep(k290, res291);
  return res291;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k311(-20);
  k311.add(a0);
  k311.add(b0);
  zf::S res312;
  if (rt.look(k311, res312)) return res312;
  const zf::S s314 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p320 = zf::Path::cat(a0, K[2]);
  zf::S s313;
  {
    zf::Acc acc318(st);
    for (zf::Arcs it315(st, s314); it315.next();) {
      rt.tick();
      const zf::Label h316 = it315.label;
      const zf::S t317 = it315.target;
      const zf::S s321 = r4(rt, p320, t317);
      const zf::S r319 = s321;
      acc318.add(r319);
    }
    s313 = acc318.done();
  }
  const zf::S s323 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s322;
  {
    zf::Acc acc327(st);
    for (zf::Arcs it324(st, s323); it324.next();) {
      rt.tick();
      const zf::Label h325 = it324.label;
      const zf::S t326 = it324.target;
      const zf::Path hp329 = zf::Path::one(h325);
      const zf::Path p330 = zf::Path::cat(a0, hp329);
      const zf::S s331 = r25(rt, p330, t326);
      const zf::S r328 = s331;
      acc327.add(r328);
    }
    s322 = acc327.done();
  }
  res312 = zf::mat(st, zf::uni(zf::base(s313), zf::base(s322)));
  rt.keep(k311, res312);
  return res312;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k332(-21);
  k332.add(a0);
  k332.add(b0);
  zf::S res333;
  if (rt.look(k332, res333)) return res333;
  const zf::S s335 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p341 = zf::Path::cat(a0, K[2]);
  zf::S s334;
  {
    zf::Acc acc339(st);
    for (zf::Arcs it336(st, s335); it336.next();) {
      rt.tick();
      const zf::Label h337 = it336.label;
      const zf::S t338 = it336.target;
      const zf::S s342 = r6(rt, p341, t338);
      const zf::S r340 = s342;
      acc339.add(r340);
    }
    s334 = acc339.done();
  }
  const zf::S s344 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s343;
  {
    zf::Acc acc348(st);
    for (zf::Arcs it345(st, s344); it345.next();) {
      rt.tick();
      const zf::Label h346 = it345.label;
      const zf::S t347 = it345.target;
      const zf::Path hp350 = zf::Path::one(h346);
      const zf::Path p351 = zf::Path::cat(a0, hp350);
      const zf::S s352 = r26(rt, p351, t347);
      const zf::S r349 = s352;
      acc348.add(r349);
    }
    s343 = acc348.done();
  }
  res333 = zf::mat(st, zf::uni(zf::base(s334), zf::base(s343)));
  rt.keep(k332, res333);
  return res333;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k353(-22);
  k353.add(a0);
  k353.add(b0);
  zf::S res354;
  if (rt.look(k353, res354)) return res354;
  const zf::S s356 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p362 = zf::Path::cat(a0, K[2]);
  zf::S s355;
  {
    zf::Acc acc360(st);
    for (zf::Arcs it357(st, s356); it357.next();) {
      rt.tick();
      const zf::Label h358 = it357.label;
      const zf::S t359 = it357.target;
      const zf::S s363 = r8(rt, p362, t359);
      const zf::S r361 = s363;
      acc360.add(r361);
    }
    s355 = acc360.done();
  }
  const zf::S s365 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s364;
  {
    zf::Acc acc369(st);
    for (zf::Arcs it366(st, s365); it366.next();) {
      rt.tick();
      const zf::Label h367 = it366.label;
      const zf::S t368 = it366.target;
      const zf::Path hp371 = zf::Path::one(h367);
      const zf::Path p372 = zf::Path::cat(a0, hp371);
      const zf::S s373 = r27(rt, p372, t368);
      const zf::S r370 = s373;
      acc369.add(r370);
    }
    s364 = acc369.done();
  }
  res354 = zf::mat(st, zf::uni(zf::base(s355), zf::base(s364)));
  rt.keep(k353, res354);
  return res354;
}
static zf::S r22(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k374(-23);
  k374.add(b0);
  zf::S res375;
  if (rt.look(k374, res375)) return res375;
  const zf::S s377 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s376;
  {
    zf::Acc acc381(st);
    for (zf::Arcs it378(st, s377); it378.next();) {
      rt.tick();
      const zf::Label h379 = it378.label;
      const zf::S t380 = it378.target;
      const zf::S r382 = t380;
      acc381.add(r382);
    }
    s376 = acc381.done();
  }
  const zf::S s384 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s383;
  {
    zf::Acc acc388(st);
    for (zf::Arcs it385(st, s384); it385.next();) {
      rt.tick();
      const zf::Label h386 = it385.label;
      const zf::S t387 = it385.target;
      const zf::S s390 = r28(rt, t387);
      const zf::S r389 = s390;
      acc388.add(r389);
    }
    s383 = acc388.done();
  }
  res375 = zf::mat(st, zf::uni(zf::base(s376), zf::base(s383)));
  rt.keep(k374, res375);
  return res375;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k391(-24);
  k391.add(a0);
  k391.add(b0);
  k391.add(b1);
  k391.add(b2);
  k391.add(b3);
  zf::S res392;
  if (rt.look(k391, res392)) return res392;
  const zf::S s394 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p401 = zf::Path::cat(a0, K[2]);
  zf::S s393;
  {
    zf::Acc acc398(st);
    for (zf::Arcs it395(st, s394); it395.next();) {
      rt.tick();
      const zf::Label h396 = it395.label;
      const zf::S t397 = it395.target;
      zf::Key k400(-759624279);
      k400.add(-27538453);
      k400.add(h396);
      k400.add(t397);
      k400.add(p401);
      k400.add(b1);
      k400.add(b2);
      k400.add(b3);
      zf::S r399;
      if (!rt.look(k400, r399)) {
        const zf::S s402 = r15(rt, p401, t397, b1, b2, b3);
        r399 = s402;
        rt.keep(k400, r399);
      }
      acc398.add(r399);
    }
    s393 = acc398.done();
  }
  const zf::S s404 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s403;
  {
    zf::Acc acc408(st);
    for (zf::Arcs it405(st, s404); it405.next();) {
      rt.tick();
      const zf::Label h406 = it405.label;
      const zf::S t407 = it405.target;
      zf::Key k410(-1707852762);
      k410.add(479644310);
      k410.add(h406);
      k410.add(t407);
      k410.add(a0);
      k410.add(b1);
      k410.add(b2);
      k410.add(b3);
      zf::S r409;
      if (!rt.look(k410, r409)) {
        const zf::Path hp411 = zf::Path::one(h406);
        const zf::Path p412 = zf::Path::cat(a0, hp411);
        const zf::S s413 = r29(rt, p412, t407, b1, b2, b3);
        r409 = s413;
        rt.keep(k410, r409);
      }
      acc408.add(r409);
    }
    s403 = acc408.done();
  }
  res392 = zf::mat(st, zf::uni(zf::base(s393), zf::base(s403)));
  rt.keep(k391, res392);
  return res392;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k414(-25);
  k414.add(a0);
  k414.add(a1);
  k414.add(b0);
  zf::S res415;
  if (rt.look(k414, res415)) return res415;
  const zf::S s417 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p423 = zf::Path::cat(a0, K[2]);
  zf::S s416;
  {
    zf::Acc acc421(st);
    for (zf::Arcs it418(st, s417); it418.next();) {
      rt.tick();
      const zf::Label h419 = it418.label;
      const zf::S t420 = it418.target;
      const zf::S s424 = r17(rt, p423, a1, t420);
      const zf::S r422 = s424;
      acc421.add(r422);
    }
    s416 = acc421.done();
  }
  const zf::S s426 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s425;
  {
    zf::Acc acc430(st);
    for (zf::Arcs it427(st, s426); it427.next();) {
      rt.tick();
      const zf::Label h428 = it427.label;
      const zf::S t429 = it427.target;
      const zf::Path hp432 = zf::Path::one(h428);
      const zf::Path p433 = zf::Path::cat(a0, hp432);
      const zf::S s434 = r30(rt, p433, a1, t429);
      const zf::S r431 = s434;
      acc430.add(r431);
    }
    s425 = acc430.done();
  }
  res415 = zf::mat(st, zf::uni(zf::base(s416), zf::base(s425)));
  rt.keep(k414, res415);
  return res415;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k435(-26);
  k435.add(a0);
  k435.add(b0);
  zf::S res436;
  if (rt.look(k435, res436)) return res436;
  const zf::S s438 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p444 = zf::Path::cat(a0, K[2]);
  zf::S s437;
  {
    zf::Acc acc442(st);
    for (zf::Arcs it439(st, s438); it439.next();) {
      rt.tick();
      const zf::Label h440 = it439.label;
      const zf::S t441 = it439.target;
      const zf::S s445 = r4(rt, p444, t441);
      const zf::S r443 = s445;
      acc442.add(r443);
    }
    s437 = acc442.done();
  }
  res436 = s437;
  rt.keep(k435, res436);
  return res436;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k446(-27);
  k446.add(a0);
  k446.add(b0);
  zf::S res447;
  if (rt.look(k446, res447)) return res447;
  const zf::S s449 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p455 = zf::Path::cat(a0, K[2]);
  zf::S s448;
  {
    zf::Acc acc453(st);
    for (zf::Arcs it450(st, s449); it450.next();) {
      rt.tick();
      const zf::Label h451 = it450.label;
      const zf::S t452 = it450.target;
      const zf::S s456 = r6(rt, p455, t452);
      const zf::S r454 = s456;
      acc453.add(r454);
    }
    s448 = acc453.done();
  }
  res447 = s448;
  rt.keep(k446, res447);
  return res447;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k457(-28);
  k457.add(a0);
  k457.add(b0);
  zf::S res458;
  if (rt.look(k457, res458)) return res458;
  const zf::S s460 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p466 = zf::Path::cat(a0, K[2]);
  zf::S s459;
  {
    zf::Acc acc464(st);
    for (zf::Arcs it461(st, s460); it461.next();) {
      rt.tick();
      const zf::Label h462 = it461.label;
      const zf::S t463 = it461.target;
      const zf::S s467 = r8(rt, p466, t463);
      const zf::S r465 = s467;
      acc464.add(r465);
    }
    s459 = acc464.done();
  }
  res458 = s459;
  rt.keep(k457, res458);
  return res458;
}
static zf::S r28(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k468(-29);
  k468.add(b0);
  zf::S res469;
  if (rt.look(k468, res469)) return res469;
  const zf::S s471 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s470;
  {
    zf::Acc acc475(st);
    for (zf::Arcs it472(st, s471); it472.next();) {
      rt.tick();
      const zf::Label h473 = it472.label;
      const zf::S t474 = it472.target;
      const zf::S r476 = t474;
      acc475.add(r476);
    }
    s470 = acc475.done();
  }
  const zf::S s478 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s477;
  {
    zf::Acc acc482(st);
    for (zf::Arcs it479(st, s478); it479.next();) {
      rt.tick();
      const zf::Label h480 = it479.label;
      const zf::S t481 = it479.target;
      const zf::S s484 = r31(rt, t481);
      const zf::S r483 = s484;
      acc482.add(r483);
    }
    s477 = acc482.done();
  }
  res469 = zf::mat(st, zf::uni(zf::base(s470), zf::base(s477)));
  rt.keep(k468, res469);
  return res469;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k485(-30);
  k485.add(a0);
  k485.add(b0);
  k485.add(b1);
  k485.add(b2);
  k485.add(b3);
  zf::S res486;
  if (rt.look(k485, res486)) return res486;
  const zf::S s488 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p495 = zf::Path::cat(a0, K[2]);
  zf::S s487;
  {
    zf::Acc acc492(st);
    for (zf::Arcs it489(st, s488); it489.next();) {
      rt.tick();
      const zf::Label h490 = it489.label;
      const zf::S t491 = it489.target;
      zf::Key k494(-1109994301);
      k494.add(-536525839);
      k494.add(h490);
      k494.add(t491);
      k494.add(p495);
      k494.add(b1);
      k494.add(b2);
      k494.add(b3);
      zf::S r493;
      if (!rt.look(k494, r493)) {
        const zf::S s496 = r15(rt, p495, t491, b1, b2, b3);
        r493 = s496;
        rt.keep(k494, r493);
      }
      acc492.add(r493);
    }
    s487 = acc492.done();
  }
  const zf::S s498 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s497;
  {
    zf::Acc acc502(st);
    for (zf::Arcs it499(st, s498); it499.next();) {
      rt.tick();
      const zf::Label h500 = it499.label;
      const zf::S t501 = it499.target;
      zf::Key k504(1300879367);
      k504.add(1667254799);
      k504.add(h500);
      k504.add(t501);
      k504.add(a0);
      k504.add(b1);
      k504.add(b2);
      k504.add(b3);
      zf::S r503;
      if (!rt.look(k504, r503)) {
        const zf::Path hp505 = zf::Path::one(h500);
        const zf::Path p506 = zf::Path::cat(a0, hp505);
        const zf::S s507 = r32(rt, p506, t501, b1, b2, b3);
        r503 = s507;
        rt.keep(k504, r503);
      }
      acc502.add(r503);
    }
    s497 = acc502.done();
  }
  res486 = zf::mat(st, zf::uni(zf::base(s487), zf::base(s497)));
  rt.keep(k485, res486);
  return res486;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k508(-31);
  k508.add(a0);
  k508.add(a1);
  k508.add(b0);
  zf::S res509;
  if (rt.look(k508, res509)) return res509;
  const zf::S s511 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p517 = zf::Path::cat(a0, K[2]);
  zf::S s510;
  {
    zf::Acc acc515(st);
    for (zf::Arcs it512(st, s511); it512.next();) {
      rt.tick();
      const zf::Label h513 = it512.label;
      const zf::S t514 = it512.target;
      const zf::S s518 = r17(rt, p517, a1, t514);
      const zf::S r516 = s518;
      acc515.add(r516);
    }
    s510 = acc515.done();
  }
  const zf::S s520 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s519;
  {
    zf::Acc acc524(st);
    for (zf::Arcs it521(st, s520); it521.next();) {
      rt.tick();
      const zf::Label h522 = it521.label;
      const zf::S t523 = it521.target;
      const zf::Path hp526 = zf::Path::one(h522);
      const zf::Path p527 = zf::Path::cat(a0, hp526);
      const zf::S s528 = r33(rt, p527, a1, t523);
      const zf::S r525 = s528;
      acc524.add(r525);
    }
    s519 = acc524.done();
  }
  res509 = zf::mat(st, zf::uni(zf::base(s510), zf::base(s519)));
  rt.keep(k508, res509);
  return res509;
}
static zf::S r31(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k529(-32);
  k529.add(b0);
  zf::S res530;
  if (rt.look(k529, res530)) return res530;
  const zf::S s532 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s531;
  {
    zf::Acc acc536(st);
    for (zf::Arcs it533(st, s532); it533.next();) {
      rt.tick();
      const zf::Label h534 = it533.label;
      const zf::S t535 = it533.target;
      const zf::S r537 = t535;
      acc536.add(r537);
    }
    s531 = acc536.done();
  }
  const zf::S s539 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s538;
  {
    zf::Acc acc543(st);
    for (zf::Arcs it540(st, s539); it540.next();) {
      rt.tick();
      const zf::Label h541 = it540.label;
      const zf::S t542 = it540.target;
      const zf::S s545 = r34(rt, t542);
      const zf::S r544 = s545;
      acc543.add(r544);
    }
    s538 = acc543.done();
  }
  res530 = zf::mat(st, zf::uni(zf::base(s531), zf::base(s538)));
  rt.keep(k529, res530);
  return res530;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k546(-33);
  k546.add(a0);
  k546.add(b0);
  k546.add(b1);
  k546.add(b2);
  k546.add(b3);
  zf::S res547;
  if (rt.look(k546, res547)) return res547;
  const zf::S s549 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p556 = zf::Path::cat(a0, K[2]);
  zf::S s548;
  {
    zf::Acc acc553(st);
    for (zf::Arcs it550(st, s549); it550.next();) {
      rt.tick();
      const zf::Label h551 = it550.label;
      const zf::S t552 = it550.target;
      zf::Key k555(-1460364323);
      k555.add(-1045513225);
      k555.add(h551);
      k555.add(t552);
      k555.add(p556);
      k555.add(b1);
      k555.add(b2);
      k555.add(b3);
      zf::S r554;
      if (!rt.look(k555, r554)) {
        const zf::S s557 = r15(rt, p556, t552, b1, b2, b3);
        r554 = s557;
        rt.keep(k555, r554);
      }
      acc553.add(r554);
    }
    s548 = acc553.done();
  }
  res547 = s548;
  rt.keep(k546, res547);
  return res547;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k558(-34);
  k558.add(a0);
  k558.add(a1);
  k558.add(b0);
  zf::S res559;
  if (rt.look(k558, res559)) return res559;
  const zf::S s561 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p567 = zf::Path::cat(a0, K[2]);
  zf::S s560;
  {
    zf::Acc acc565(st);
    for (zf::Arcs it562(st, s561); it562.next();) {
      rt.tick();
      const zf::Label h563 = it562.label;
      const zf::S t564 = it562.target;
      const zf::S s568 = r17(rt, p567, a1, t564);
      const zf::S r566 = s568;
      acc565.add(r566);
    }
    s560 = acc565.done();
  }
  res559 = s560;
  rt.keep(k558, res559);
  return res559;
}
static zf::S r34(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k569(-35);
  k569.add(b0);
  zf::S res570;
  if (rt.look(k569, res570)) return res570;
  const zf::S s572 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s571;
  {
    zf::Acc acc576(st);
    for (zf::Arcs it573(st, s572); it573.next();) {
      rt.tick();
      const zf::Label h574 = it573.label;
      const zf::S t575 = it573.target;
      const zf::S r577 = t575;
      acc576.add(r577);
    }
    s571 = acc576.done();
  }
  const zf::S s579 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s578;
  {
    zf::Acc acc583(st);
    for (zf::Arcs it580(st, s579); it580.next();) {
      rt.tick();
      const zf::Label h581 = it580.label;
      const zf::S t582 = it580.target;
      const zf::S s585 = r35(rt, t582);
      const zf::S r584 = s585;
      acc583.add(r584);
    }
    s578 = acc583.done();
  }
  res570 = zf::mat(st, zf::uni(zf::base(s571), zf::base(s578)));
  rt.keep(k569, res570);
  return res570;
}
static zf::S r35(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k586(-36);
  k586.add(b0);
  zf::S res587;
  if (rt.look(k586, res587)) return res587;
  const zf::S s589 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s588;
  {
    zf::Acc acc593(st);
    for (zf::Arcs it590(st, s589); it590.next();) {
      rt.tick();
      const zf::Label h591 = it590.label;
      const zf::S t592 = it590.target;
      const zf::S r594 = t592;
      acc593.add(r594);
    }
    s588 = acc593.done();
  }
  res587 = s588;
  rt.keep(k586, res587);
  return res587;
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
  {"6e2304940c49540f5e72", &p0::run, 3, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
