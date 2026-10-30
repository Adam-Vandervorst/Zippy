// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key ed03530b35f5b46fb36a
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.01.01"
//   K[1] = ""
//   K[2] = "00"
//   K[3] = "01"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r17(zf::Rt& rt, zf::S b0);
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
      const zf::S s16 = r0(rt, p15, t12);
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
      const zf::S s25 = r4(rt, p24, t21);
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
      const zf::S s36 = r1(rt, p35, t32);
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
      const zf::S s45 = r5(rt, p44, t41);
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
      const zf::S s56 = r2(rt, p55, t52);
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
      const zf::S s65 = r6(rt, p64, t61);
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
  const zf::S s69 = r7(rt, K[1], s68, b1, b0, b2);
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
      const zf::S s80 = r0(rt, p79, t76);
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
      const zf::S s89 = r8(rt, p88, t85);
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
      const zf::S s100 = r1(rt, p99, t96);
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
      const zf::S s109 = r9(rt, p108, t105);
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
      const zf::S s120 = r2(rt, p119, t116);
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
      const zf::S s129 = r10(rt, p128, t125);
      const zf::S r127 = s129;
      acc126.add(r127);
    }
    s121 = acc126.done();
  }
  res111 = zf::mat(st, zf::uni(zf::base(s112), zf::base(s121)));
  rt.keep(k110, res111);
  return res111;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k130(-8);
  k130.add(a0);
  k130.add(b0);
  k130.add(b1);
  k130.add(b2);
  k130.add(b3);
  zf::S res131;
  if (rt.look(k130, res131)) return res131;
  const zf::S s133 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p140 = zf::Path::cat(a0, K[2]);
  zf::S s132;
  {
    zf::Acc acc137(st);
    for (zf::Arcs it134(st, s133); it134.next();) {
      rt.tick();
      const zf::Label h135 = it134.label;
      const zf::S t136 = it134.target;
      zf::Key k139(-407643698);
      k139.add(791868556);
      k139.add(h135);
      k139.add(t136);
      k139.add(p140);
      k139.add(b1);
      k139.add(b2);
      k139.add(b3);
      zf::S r138;
      if (!rt.look(k139, r138)) {
        const zf::S s141 = r7(rt, p140, t136, b1, b2, b3);
        r138 = s141;
        rt.keep(k139, r138);
      }
      acc137.add(r138);
    }
    s132 = acc137.done();
  }
  const zf::S s143 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p150 = zf::Path::cat(a0, K[3]);
  zf::S s142;
  {
    zf::Acc acc147(st);
    for (zf::Arcs it144(st, s143); it144.next();) {
      rt.tick();
      const zf::Label h145 = it144.label;
      const zf::S t146 = it144.target;
      zf::Key k149(523571874);
      k149.add(1978224818);
      k149.add(h145);
      k149.add(t146);
      k149.add(p150);
      k149.add(b1);
      k149.add(b2);
      k149.add(b3);
      zf::S r148;
      if (!rt.look(k149, r148)) {
        const zf::S s151 = r11(rt, p150, t146, b1, b2, b3);
        r148 = s151;
        rt.keep(k149, r148);
      }
      acc147.add(r148);
    }
    s142 = acc147.done();
  }
  res131 = zf::mat(st, zf::uni(zf::base(s132), zf::base(s142)));
  rt.keep(k130, res131);
  return res131;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k152(-9);
  k152.add(a0);
  k152.add(b0);
  zf::S res153;
  if (rt.look(k152, res153)) return res153;
  const zf::S s154 = r12(rt, K[1], a0, b0);
  res153 = s154;
  rt.keep(k152, res153);
  return res153;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k155(-10);
  k155.add(a0);
  k155.add(b0);
  zf::S res156;
  if (rt.look(k155, res156)) return res156;
  res156 = zf::mat(st, zf::single(st, a0));
  rt.keep(k155, res156);
  return res156;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k157(-11);
  k157.add(a0);
  k157.add(b0);
  zf::S res158;
  if (rt.look(k157, res158)) return res158;
  res158 = zf::mat(st, zf::single(st, a0));
  rt.keep(k157, res158);
  return res158;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k159(-12);
  k159.add(a0);
  k159.add(b0);
  k159.add(b1);
  k159.add(b2);
  k159.add(b3);
  zf::S res160;
  if (rt.look(k159, res160)) return res160;
  const zf::S s162 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p169 = zf::Path::cat(a0, K[2]);
  zf::S s161;
  {
    zf::Acc acc166(st);
    for (zf::Arcs it163(st, s162); it163.next();) {
      rt.tick();
      const zf::Label h164 = it163.label;
      const zf::S t165 = it163.target;
      zf::Key k168(-758013720);
      k168.add(282881170);
      k168.add(h164);
      k168.add(t165);
      k168.add(p169);
      k168.add(b1);
      k168.add(b2);
      k168.add(b3);
      zf::S r167;
      if (!rt.look(k168, r167)) {
        const zf::S s170 = r7(rt, p169, t165, b1, b2, b3);
        r167 = s170;
        rt.keep(k168, r167);
      }
      acc166.add(r167);
    }
    s161 = acc166.done();
  }
  const zf::S s172 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p179 = zf::Path::cat(a0, K[3]);
  zf::S s171;
  {
    zf::Acc acc176(st);
    for (zf::Arcs it173(st, s172); it173.next();) {
      rt.tick();
      const zf::Label h174 = it173.label;
      const zf::S t175 = it173.target;
      zf::Key k178(1174842454);
      k178.add(-1835730150);
      k178.add(h174);
      k178.add(t175);
      k178.add(p179);
      k178.add(b1);
      k178.add(b2);
      k178.add(b3);
      zf::S r177;
      if (!rt.look(k178, r177)) {
        const zf::S s180 = r13(rt, p179, t175, b1, b2, b3);
        r177 = s180;
        rt.keep(k178, r177);
      }
      acc176.add(r177);
    }
    s171 = acc176.done();
  }
  res160 = zf::mat(st, zf::uni(zf::base(s161), zf::base(s171)));
  rt.keep(k159, res160);
  return res160;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k181(-13);
  k181.add(a0);
  k181.add(a1);
  k181.add(b0);
  zf::S res182;
  if (rt.look(k181, res182)) return res182;
  const zf::S s184 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p190 = zf::Path::cat(a0, K[2]);
  zf::S s183;
  {
    zf::Acc acc188(st);
    for (zf::Arcs it185(st, s184); it185.next();) {
      rt.tick();
      const zf::Label h186 = it185.label;
      const zf::S t187 = it185.target;
      const zf::S s191 = r12(rt, p190, a1, t187);
      const zf::S r189 = s191;
      acc188.add(r189);
    }
    s183 = acc188.done();
  }
  const zf::S s193 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p199 = zf::Path::cat(a0, K[3]);
  zf::S s192;
  {
    zf::Acc acc197(st);
    for (zf::Arcs it194(st, s193); it194.next();) {
      rt.tick();
      const zf::Label h195 = it194.label;
      const zf::S t196 = it194.target;
      const zf::S s200 = r14(rt, p199, a1, t196);
      const zf::S r198 = s200;
      acc197.add(r198);
    }
    s192 = acc197.done();
  }
  res182 = zf::mat(st, zf::uni(zf::base(s183), zf::base(s192)));
  rt.keep(k181, res182);
  return res182;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k201(-14);
  k201.add(a0);
  k201.add(b0);
  k201.add(b1);
  k201.add(b2);
  k201.add(b3);
  zf::S res202;
  if (rt.look(k201, res202)) return res202;
  const zf::S s204 = zf::mat(st, zf::single(st, a0));
  zf::S s203;
  {
    zf::S cur205 = s204;
    for (;;) {
      rt.tick();
      const zf::S s207 = r15(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(cur205), zf::base(b3)))));
      const zf::S nx206 = st.uni(cur205, zf::mat(st, zf::inter(zf::uni(zf::base(cur205), zf::base(s207)), zf::base(b3))));
      if (nx206 == cur205) break;
      cur205 = nx206;
    }
    s203 = cur205;
  }
  zf::S s208;
  {
    zf::S cur209 = s204;
    for (;;) {
      rt.tick();
      const zf::S s211 = r15(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(cur209), zf::base(b3)))));
      const zf::S nx210 = st.uni(cur209, zf::mat(st, zf::inter(zf::uni(zf::base(cur209), zf::base(s211)), zf::base(b3))));
      if (nx210 == cur209) break;
      cur209 = nx210;
    }
    s208 = cur209;
  }
  const zf::S s212 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s203), zf::base(s208))));
  const zf::S s213 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s208), zf::base(s203))));
  const zf::S s214 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s203)), zf::base(s208))));
  res202 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s203), zf::base(s208)), zf::base(s204)), a0)), s212, s213, s214}));
  rt.keep(k201, res202);
  return res202;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k215(-15);
  k215.add(a0);
  k215.add(a1);
  k215.add(b0);
  zf::S res216;
  if (rt.look(k215, res216)) return res216;
  const zf::S s218 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p224 = zf::Path::cat(a0, K[2]);
  zf::S s217;
  {
    zf::Acc acc222(st);
    for (zf::Arcs it219(st, s218); it219.next();) {
      rt.tick();
      const zf::Label h220 = it219.label;
      const zf::S t221 = it219.target;
      const zf::S s225 = r12(rt, p224, a1, t221);
      const zf::S r223 = s225;
      acc222.add(r223);
    }
    s217 = acc222.done();
  }
  const zf::S s227 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p233 = zf::Path::cat(a0, K[3]);
  zf::S s226;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, s227); it228.next();) {
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      const zf::S s234 = r16(rt, p233, a1, t230);
      const zf::S r232 = s234;
      acc231.add(r232);
    }
    s226 = acc231.done();
  }
  res216 = zf::mat(st, zf::uni(zf::base(s217), zf::base(s226)));
  rt.keep(k215, res216);
  return res216;
}
static zf::S r15(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k235(-16);
  k235.add(b0);
  zf::S res236;
  if (rt.look(k235, res236)) return res236;
  const zf::S s238 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s237;
  {
    zf::Acc acc242(st);
    for (zf::Arcs it239(st, s238); it239.next();) {
      rt.tick();
      const zf::Label h240 = it239.label;
      const zf::S t241 = it239.target;
      const zf::S s244 = r15(rt, t241);
      const zf::S r243 = s244;
      acc242.add(r243);
    }
    s237 = acc242.done();
  }
  const zf::S s246 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s245;
  {
    zf::Acc acc250(st);
    for (zf::Arcs it247(st, s246); it247.next();) {
      rt.tick();
      const zf::Label h248 = it247.label;
      const zf::S t249 = it247.target;
      const zf::S s252 = r17(rt, t249);
      const zf::S r251 = s252;
      acc250.add(r251);
    }
    s245 = acc250.done();
  }
  res236 = zf::mat(st, zf::uni(zf::base(s237), zf::base(s245)));
  rt.keep(k235, res236);
  return res236;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k253(-17);
  k253.add(a0);
  k253.add(a1);
  k253.add(b0);
  zf::S res254;
  if (rt.look(k253, res254)) return res254;
  const zf::Path p255 = zf::Path::cat(a0, a1);
  res254 = zf::mat(st, zf::single(st, p255));
  rt.keep(k253, res254);
  return res254;
}
static zf::S r17(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k256(-18);
  k256.add(b0);
  zf::S res257;
  if (rt.look(k256, res257)) return res257;
  const zf::S s259 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s258;
  {
    zf::Acc acc263(st);
    for (zf::Arcs it260(st, s259); it260.next();) {
      rt.tick();
      const zf::Label h261 = it260.label;
      const zf::S t262 = it260.target;
      const zf::S s265 = r15(rt, t262);
      const zf::S r264 = s265;
      acc263.add(r264);
    }
    s258 = acc263.done();
  }
  const zf::S s267 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  zf::S s266;
  {
    zf::Acc acc271(st);
    for (zf::Arcs it268(st, s267); it268.next();) {
      rt.tick();
      const zf::Label h269 = it268.label;
      const zf::S t270 = it268.target;
      const zf::S r272 = t270;
      acc271.add(r272);
    }
    s266 = acc271.done();
  }
  res257 = zf::mat(st, zf::uni(zf::base(s258), zf::base(s266)));
  rt.keep(k256, res257);
  return res257;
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
  {"ed03530b35f5b46fb36a", &p0::run, 4, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
