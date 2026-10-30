// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 89c029028cfccc8d39a2
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00"
//   K[1] = ""
//   K[2] = "41.75.6e.74.00"
//   K[3] = "70.61.72.65.6e.74.00"
//   K[4] = "63.68.69.6c.64.00"
//   K[5] = "66.65.6d.61.6c.65.00"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r8(zf::Rt& rt, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k20(-1);
  k20.add(a0);
  k20.add(b0);
  k20.add(b1);
  zf::S res21;
  if (rt.look(k20, res21)) return res21;
  const zf::S s23 = st.unwrap(b1, K[3]);
  const zf::S s25 = st.unwrap(b1, K[4]);
  const zf::Path p26 = zf::Path::cat(K[4], a0);
  const zf::S s27 = st.unwrap(b1, p26);
  const zf::S s28 = zf::mat(st, zf::res(st, zf::base(s25), zf::base(s27)));
  const zf::S s29 = zf::mat(st, zf::single(st, K[0]));
  const zf::S s30 = zf::mat(st, zf::res(st, zf::base(s28), zf::base(s29)));
  zf::S s24;
  {
    zf::Acc acc34(st);
    for (zf::Arcs it31(st, s30); it31.next();) {
      rt.tick();
      const zf::Label h32 = it31.label;
      const zf::S t33 = it31.target;
      const zf::S r35 = t33;
      acc34.add(r35);
    }
    s24 = acc34.done();
  }
  const zf::S s37 = zf::mat(st, zf::raf(st, zf::base(s28), zf::base(L[0])));
  zf::S s36;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, s37); it38.next();) {
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::S s43 = r2(rt, t40);
      const zf::S r42 = s43;
      acc41.add(r42);
    }
    s36 = acc41.done();
  }
  const zf::S s44 = zf::mat(st, zf::res(st, zf::base(s23), zf::uni(zf::base(s24), zf::base(s36))));
  const zf::S s45 = zf::mat(st, zf::res(st, zf::base(s44), zf::base(s29)));
  zf::S s22;
  {
    zf::Acc acc49(st);
    for (zf::Arcs it46(st, s45); it46.next();) {
      rt.tick();
      const zf::Label h47 = it46.label;
      const zf::S t48 = it46.target;
      const zf::S r50 = t48;
      acc49.add(r50);
    }
    s22 = acc49.done();
  }
  const zf::S s52 = zf::mat(st, zf::raf(st, zf::base(s44), zf::base(L[0])));
  zf::S s51;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, s52); it53.next();) {
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      const zf::S s58 = r2(rt, t55);
      const zf::S r57 = s58;
      acc56.add(r57);
    }
    s51 = acc56.done();
  }
  const zf::S s59 = st.unwrap(b1, K[5]);
  res21 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::uni(zf::base(s22), zf::base(s51)), zf::base(s27)), zf::base(s59)), a0));
  rt.keep(k20, res21);
  return res21;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k60(-2);
  k60.add(a0);
  k60.add(b0);
  k60.add(b1);
  zf::S res61;
  if (rt.look(k60, res61)) return res61;
  const zf::S s63 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p69 = zf::Path::cat(a0, K[0]);
  zf::S s62;
  {
    zf::Acc acc67(st);
    for (zf::Arcs it64(st, s63); it64.next();) {
      rt.tick();
      const zf::Label h65 = it64.label;
      const zf::S t66 = it64.target;
      const zf::S s70 = r0(rt, p69, t66, b1);
      const zf::S r68 = s70;
      acc67.add(r68);
    }
    s62 = acc67.done();
  }
  const zf::S s72 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s71;
  {
    zf::Acc acc76(st);
    for (zf::Arcs it73(st, s72); it73.next();) {
      rt.tick();
      const zf::Label h74 = it73.label;
      const zf::S t75 = it73.target;
      const zf::Path hp78 = zf::Path::one(h74);
      const zf::Path p79 = zf::Path::cat(a0, hp78);
      const zf::S s80 = r3(rt, p79, t75, b1);
      const zf::S r77 = s80;
      acc76.add(r77);
    }
    s71 = acc76.done();
  }
  res61 = zf::mat(st, zf::uni(zf::base(s62), zf::base(s71)));
  rt.keep(k60, res61);
  return res61;
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k81(-3);
  k81.add(b0);
  zf::S res82;
  if (rt.look(k81, res82)) return res82;
  const zf::S s84 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s83;
  {
    zf::Acc acc88(st);
    for (zf::Arcs it85(st, s84); it85.next();) {
      rt.tick();
      const zf::Label h86 = it85.label;
      const zf::S t87 = it85.target;
      const zf::S r89 = t87;
      acc88.add(r89);
    }
    s83 = acc88.done();
  }
  const zf::S s91 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s90;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, s91); it92.next();) {
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S s97 = r4(rt, t94);
      const zf::S r96 = s97;
      acc95.add(r96);
    }
    s90 = acc95.done();
  }
  res82 = zf::mat(st, zf::uni(zf::base(s83), zf::base(s90)));
  rt.keep(k81, res82);
  return res82;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k98(-4);
  k98.add(a0);
  k98.add(b0);
  k98.add(b1);
  zf::S res99;
  if (rt.look(k98, res99)) return res99;
  const zf::S s101 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p107 = zf::Path::cat(a0, K[0]);
  zf::S s100;
  {
    zf::Acc acc105(st);
    for (zf::Arcs it102(st, s101); it102.next();) {
      rt.tick();
      const zf::Label h103 = it102.label;
      const zf::S t104 = it102.target;
      const zf::S s108 = r0(rt, p107, t104, b1);
      const zf::S r106 = s108;
      acc105.add(r106);
    }
    s100 = acc105.done();
  }
  const zf::S s110 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s109;
  {
    zf::Acc acc114(st);
    for (zf::Arcs it111(st, s110); it111.next();) {
      rt.tick();
      const zf::Label h112 = it111.label;
      const zf::S t113 = it111.target;
      const zf::Path hp116 = zf::Path::one(h112);
      const zf::Path p117 = zf::Path::cat(a0, hp116);
      const zf::S s118 = r5(rt, p117, t113, b1);
      const zf::S r115 = s118;
      acc114.add(r115);
    }
    s109 = acc114.done();
  }
  res99 = zf::mat(st, zf::uni(zf::base(s100), zf::base(s109)));
  rt.keep(k98, res99);
  return res99;
}
static zf::S r4(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k119(-5);
  k119.add(b0);
  zf::S res120;
  if (rt.look(k119, res120)) return res120;
  const zf::S s122 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s121;
  {
    zf::Acc acc126(st);
    for (zf::Arcs it123(st, s122); it123.next();) {
      rt.tick();
      const zf::Label h124 = it123.label;
      const zf::S t125 = it123.target;
      const zf::S r127 = t125;
      acc126.add(r127);
    }
    s121 = acc126.done();
  }
  const zf::S s129 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s128;
  {
    zf::Acc acc133(st);
    for (zf::Arcs it130(st, s129); it130.next();) {
      rt.tick();
      const zf::Label h131 = it130.label;
      const zf::S t132 = it130.target;
      const zf::S s135 = r6(rt, t132);
      const zf::S r134 = s135;
      acc133.add(r134);
    }
    s128 = acc133.done();
  }
  res120 = zf::mat(st, zf::uni(zf::base(s121), zf::base(s128)));
  rt.keep(k119, res120);
  return res120;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k136(-6);
  k136.add(a0);
  k136.add(b0);
  k136.add(b1);
  zf::S res137;
  if (rt.look(k136, res137)) return res137;
  const zf::S s139 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p145 = zf::Path::cat(a0, K[0]);
  zf::S s138;
  {
    zf::Acc acc143(st);
    for (zf::Arcs it140(st, s139); it140.next();) {
      rt.tick();
      const zf::Label h141 = it140.label;
      const zf::S t142 = it140.target;
      const zf::S s146 = r0(rt, p145, t142, b1);
      const zf::S r144 = s146;
      acc143.add(r144);
    }
    s138 = acc143.done();
  }
  const zf::S s148 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s147;
  {
    zf::Acc acc152(st);
    for (zf::Arcs it149(st, s148); it149.next();) {
      rt.tick();
      const zf::Label h150 = it149.label;
      const zf::S t151 = it149.target;
      const zf::Path hp154 = zf::Path::one(h150);
      const zf::Path p155 = zf::Path::cat(a0, hp154);
      const zf::S s156 = r7(rt, p155, t151, b1);
      const zf::S r153 = s156;
      acc152.add(r153);
    }
    s147 = acc152.done();
  }
  res137 = zf::mat(st, zf::uni(zf::base(s138), zf::base(s147)));
  rt.keep(k136, res137);
  return res137;
}
static zf::S r6(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k157(-7);
  k157.add(b0);
  zf::S res158;
  if (rt.look(k157, res158)) return res158;
  const zf::S s160 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s159;
  {
    zf::Acc acc164(st);
    for (zf::Arcs it161(st, s160); it161.next();) {
      rt.tick();
      const zf::Label h162 = it161.label;
      const zf::S t163 = it161.target;
      const zf::S r165 = t163;
      acc164.add(r165);
    }
    s159 = acc164.done();
  }
  const zf::S s167 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s166;
  {
    zf::Acc acc171(st);
    for (zf::Arcs it168(st, s167); it168.next();) {
      rt.tick();
      const zf::Label h169 = it168.label;
      const zf::S t170 = it168.target;
      const zf::S s173 = r8(rt, t170);
      const zf::S r172 = s173;
      acc171.add(r172);
    }
    s166 = acc171.done();
  }
  res158 = zf::mat(st, zf::uni(zf::base(s159), zf::base(s166)));
  rt.keep(k157, res158);
  return res158;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k174(-8);
  k174.add(a0);
  k174.add(b0);
  k174.add(b1);
  zf::S res175;
  if (rt.look(k174, res175)) return res175;
  const zf::S s177 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p183 = zf::Path::cat(a0, K[0]);
  zf::S s176;
  {
    zf::Acc acc181(st);
    for (zf::Arcs it178(st, s177); it178.next();) {
      rt.tick();
      const zf::Label h179 = it178.label;
      const zf::S t180 = it178.target;
      const zf::S s184 = r0(rt, p183, t180, b1);
      const zf::S r182 = s184;
      acc181.add(r182);
    }
    s176 = acc181.done();
  }
  const zf::S s186 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s185;
  {
    zf::Acc acc190(st);
    for (zf::Arcs it187(st, s186); it187.next();) {
      rt.tick();
      const zf::Label h188 = it187.label;
      const zf::S t189 = it187.target;
      const zf::Path hp192 = zf::Path::one(h188);
      const zf::Path p193 = zf::Path::cat(a0, hp192);
      const zf::S s194 = r9(rt, p193, t189, b1);
      const zf::S r191 = s194;
      acc190.add(r191);
    }
    s185 = acc190.done();
  }
  res175 = zf::mat(st, zf::uni(zf::base(s176), zf::base(s185)));
  rt.keep(k174, res175);
  return res175;
}
static zf::S r8(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k195(-9);
  k195.add(b0);
  zf::S res196;
  if (rt.look(k195, res196)) return res196;
  const zf::S s198 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s197;
  {
    zf::Acc acc202(st);
    for (zf::Arcs it199(st, s198); it199.next();) {
      rt.tick();
      const zf::Label h200 = it199.label;
      const zf::S t201 = it199.target;
      const zf::S r203 = t201;
      acc202.add(r203);
    }
    s197 = acc202.done();
  }
  const zf::S s205 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s204;
  {
    zf::Acc acc209(st);
    for (zf::Arcs it206(st, s205); it206.next();) {
      rt.tick();
      const zf::Label h207 = it206.label;
      const zf::S t208 = it206.target;
      const zf::S s211 = r10(rt, t208);
      const zf::S r210 = s211;
      acc209.add(r210);
    }
    s204 = acc209.done();
  }
  res196 = zf::mat(st, zf::uni(zf::base(s197), zf::base(s204)));
  rt.keep(k195, res196);
  return res196;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k212(-10);
  k212.add(a0);
  k212.add(b0);
  k212.add(b1);
  zf::S res213;
  if (rt.look(k212, res213)) return res213;
  const zf::S s215 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p221 = zf::Path::cat(a0, K[0]);
  zf::S s214;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, s215); it216.next();) {
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::S s222 = r0(rt, p221, t218, b1);
      const zf::S r220 = s222;
      acc219.add(r220);
    }
    s214 = acc219.done();
  }
  const zf::S s224 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s223;
  {
    zf::Acc acc228(st);
    for (zf::Arcs it225(st, s224); it225.next();) {
      rt.tick();
      const zf::Label h226 = it225.label;
      const zf::S t227 = it225.target;
      const zf::Path hp230 = zf::Path::one(h226);
      const zf::Path p231 = zf::Path::cat(a0, hp230);
      const zf::S s232 = r11(rt, p231, t227, b1);
      const zf::S r229 = s232;
      acc228.add(r229);
    }
    s223 = acc228.done();
  }
  res213 = zf::mat(st, zf::uni(zf::base(s214), zf::base(s223)));
  rt.keep(k212, res213);
  return res213;
}
static zf::S r10(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k233(-11);
  k233.add(b0);
  zf::S res234;
  if (rt.look(k233, res234)) return res234;
  const zf::S s236 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s235;
  {
    zf::Acc acc240(st);
    for (zf::Arcs it237(st, s236); it237.next();) {
      rt.tick();
      const zf::Label h238 = it237.label;
      const zf::S t239 = it237.target;
      const zf::S r241 = t239;
      acc240.add(r241);
    }
    s235 = acc240.done();
  }
  const zf::S s243 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s242;
  {
    zf::Acc acc247(st);
    for (zf::Arcs it244(st, s243); it244.next();) {
      rt.tick();
      const zf::Label h245 = it244.label;
      const zf::S t246 = it244.target;
      const zf::S s249 = r12(rt, t246);
      const zf::S r248 = s249;
      acc247.add(r248);
    }
    s242 = acc247.done();
  }
  res234 = zf::mat(st, zf::uni(zf::base(s235), zf::base(s242)));
  rt.keep(k233, res234);
  return res234;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k250(-12);
  k250.add(a0);
  k250.add(b0);
  k250.add(b1);
  zf::S res251;
  if (rt.look(k250, res251)) return res251;
  const zf::S s253 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p259 = zf::Path::cat(a0, K[0]);
  zf::S s252;
  {
    zf::Acc acc257(st);
    for (zf::Arcs it254(st, s253); it254.next();) {
      rt.tick();
      const zf::Label h255 = it254.label;
      const zf::S t256 = it254.target;
      const zf::S s260 = r0(rt, p259, t256, b1);
      const zf::S r258 = s260;
      acc257.add(r258);
    }
    s252 = acc257.done();
  }
  res251 = s252;
  rt.keep(k250, res251);
  return res251;
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k261(-13);
  k261.add(b0);
  zf::S res262;
  if (rt.look(k261, res262)) return res262;
  const zf::S s264 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s263;
  {
    zf::Acc acc268(st);
    for (zf::Arcs it265(st, s264); it265.next();) {
      rt.tick();
      const zf::Label h266 = it265.label;
      const zf::S t267 = it265.target;
      const zf::S r269 = t267;
      acc268.add(r269);
    }
    s263 = acc268.done();
  }
  res262 = s263;
  rt.keep(k261, res262);
  return res262;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = zf::mat(st, zf::res(st, zf::base(M[0]), zf::single(st, K[0])));
  const zf::Path p8 = zf::Path::cat(K[1], K[0]);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::S s9 = r0(rt, p8, t5, M[1]);
      const zf::S r7 = s9;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  const zf::S s11 = zf::mat(st, zf::raf(st, zf::base(M[0]), zf::base(L[0])));
  zf::S s10;
  {
    zf::Acc acc15(st);
    for (zf::Arcs it12(st, s11); it12.next();) {
      rt.tick();
      const zf::Label h13 = it12.label;
      const zf::S t14 = it12.target;
      const zf::Path hp17 = zf::Path::one(h13);
      const zf::Path p18 = zf::Path::cat(K[1], hp17);
      const zf::S s19 = r1(rt, p18, t14, M[1]);
      const zf::S r16 = s19;
      acc15.add(r16);
    }
    s10 = acc15.done();
  }
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s1), zf::base(s10)), K[2]));
}
}

static const zf::Program programs[] = {
  {"89c029028cfccc8d39a2", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
