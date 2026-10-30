// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 6dab9cee0ead7bc30b35
// inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "34.00"
//   K[2] = "31.00"
//   K[3] = "00"
//   K[4] = "32.00"
//   K[5] = "33.00"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 16 paths
//   L[3] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 05-cstring-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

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
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k25(-1);
  k25.add(a0);
  k25.add(b0);
  zf::S res26;
  if (rt.look(k25, res26)) return res26;
  const zf::S s28 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p34 = zf::Path::cat(a0, K[3]);
  zf::S s27;
  {
    zf::Acc acc32(st);
    for (zf::Arcs it29(st, s28); it29.next();) {
      rt.tick();
      const zf::Label h30 = it29.label;
      const zf::S t31 = it29.target;
      const zf::S s35 = r5(rt, p34, t31);
      const zf::S r33 = s35;
      acc32.add(r33);
    }
    s27 = acc32.done();
  }
  const zf::S s37 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s36;
  {
    zf::Acc acc41(st);
    for (zf::Arcs it38(st, s37); it38.next();) {
      rt.tick();
      const zf::Label h39 = it38.label;
      const zf::S t40 = it38.target;
      const zf::Path hp43 = zf::Path::one(h39);
      const zf::Path p44 = zf::Path::cat(a0, hp43);
      const zf::S s45 = r6(rt, p44, t40);
      const zf::S r42 = s45;
      acc41.add(r42);
    }
    s36 = acc41.done();
  }
  res26 = zf::mat(st, zf::uni(zf::base(s27), zf::base(s36)));
  rt.keep(k25, res26);
  return res26;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k46(-2);
  k46.add(a0);
  k46.add(b0);
  zf::S res47;
  if (rt.look(k46, res47)) return res47;
  const zf::S s49 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p55 = zf::Path::cat(a0, K[3]);
  zf::S s48;
  {
    zf::Acc acc53(st);
    for (zf::Arcs it50(st, s49); it50.next();) {
      rt.tick();
      const zf::Label h51 = it50.label;
      const zf::S t52 = it50.target;
      const zf::S s56 = r7(rt, p55, t52);
      const zf::S r54 = s56;
      acc53.add(r54);
    }
    s48 = acc53.done();
  }
  const zf::S s58 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s57;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, s58); it59.next();) {
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      const zf::Path hp64 = zf::Path::one(h60);
      const zf::Path p65 = zf::Path::cat(a0, hp64);
      const zf::S s66 = r8(rt, p65, t61);
      const zf::S r63 = s66;
      acc62.add(r63);
    }
    s57 = acc62.done();
  }
  res47 = zf::mat(st, zf::uni(zf::base(s48), zf::base(s57)));
  rt.keep(k46, res47);
  return res47;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k67(-3);
  k67.add(a0);
  k67.add(b0);
  zf::S res68;
  if (rt.look(k67, res68)) return res68;
  const zf::S s70 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p76 = zf::Path::cat(a0, K[3]);
  zf::S s69;
  {
    zf::Acc acc74(st);
    for (zf::Arcs it71(st, s70); it71.next();) {
      rt.tick();
      const zf::Label h72 = it71.label;
      const zf::S t73 = it71.target;
      const zf::S s77 = r9(rt, p76, t73);
      const zf::S r75 = s77;
      acc74.add(r75);
    }
    s69 = acc74.done();
  }
  const zf::S s79 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s78;
  {
    zf::Acc acc83(st);
    for (zf::Arcs it80(st, s79); it80.next();) {
      rt.tick();
      const zf::Label h81 = it80.label;
      const zf::S t82 = it80.target;
      const zf::Path hp85 = zf::Path::one(h81);
      const zf::Path p86 = zf::Path::cat(a0, hp85);
      const zf::S s87 = r10(rt, p86, t82);
      const zf::S r84 = s87;
      acc83.add(r84);
    }
    s78 = acc83.done();
  }
  res68 = zf::mat(st, zf::uni(zf::base(s69), zf::base(s78)));
  rt.keep(k67, res68);
  return res68;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k88(-4);
  k88.add(a0);
  k88.add(b0);
  zf::S res89;
  if (rt.look(k88, res89)) return res89;
  const zf::S s91 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p97 = zf::Path::cat(K[0], K[3]);
  zf::S s90;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, s91); it92.next();) {
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S s98 = r11(rt, p97, a0, t94);
      const zf::S r96 = s98;
      acc95.add(r96);
    }
    s90 = acc95.done();
  }
  const zf::S s100 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s99;
  {
    zf::Acc acc104(st);
    for (zf::Arcs it101(st, s100); it101.next();) {
      rt.tick();
      const zf::Label h102 = it101.label;
      const zf::S t103 = it101.target;
      const zf::Path hp106 = zf::Path::one(h102);
      const zf::Path p107 = zf::Path::cat(K[0], hp106);
      const zf::S s108 = r12(rt, p107, a0, t103);
      const zf::S r105 = s108;
      acc104.add(r105);
    }
    s99 = acc104.done();
  }
  res89 = zf::mat(st, zf::uni(zf::base(s90), zf::base(s99)));
  rt.keep(k88, res89);
  return res89;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k109(-5);
  k109.add(a0);
  k109.add(b0);
  zf::S res110;
  if (rt.look(k109, res110)) return res110;
  const zf::S s112 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p118 = zf::Path::cat(a0, K[3]);
  zf::S s111;
  {
    zf::Acc acc116(st);
    for (zf::Arcs it113(st, s112); it113.next();) {
      rt.tick();
      const zf::Label h114 = it113.label;
      const zf::S t115 = it113.target;
      const zf::S s119 = r3(rt, p118, t115);
      const zf::S r117 = s119;
      acc116.add(r117);
    }
    s111 = acc116.done();
  }
  res110 = s111;
  rt.keep(k109, res110);
  return res110;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k120(-6);
  k120.add(a0);
  k120.add(b0);
  zf::S res121;
  if (rt.look(k120, res121)) return res121;
  const zf::S s122 = r13(rt, a0, K[2], K[1]);
  res121 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s122), zf::base(zf::kEmpty)), K[0]), a0));
  rt.keep(k120, res121);
  return res121;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k123(-7);
  k123.add(a0);
  k123.add(b0);
  zf::S res124;
  if (rt.look(k123, res124)) return res124;
  const zf::S s126 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p132 = zf::Path::cat(a0, K[3]);
  zf::S s125;
  {
    zf::Acc acc130(st);
    for (zf::Arcs it127(st, s126); it127.next();) {
      rt.tick();
      const zf::Label h128 = it127.label;
      const zf::S t129 = it127.target;
      const zf::S s133 = r5(rt, p132, t129);
      const zf::S r131 = s133;
      acc130.add(r131);
    }
    s125 = acc130.done();
  }
  res124 = s125;
  rt.keep(k123, res124);
  return res124;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k134(-8);
  k134.add(a0);
  k134.add(b0);
  zf::S res135;
  if (rt.look(k134, res135)) return res135;
  const zf::S s136 = st.unwrap(L[0], K[1]);
  const zf::S s137 = st.unwrap(b0, K[4]);
  const zf::S s138 = r14(rt, K[0], a0, zf::mat(st, zf::sub(zf::base(s136), zf::base(s137))), b0);
  res135 = s138;
  rt.keep(k134, res135);
  return res135;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k139(-9);
  k139.add(a0);
  k139.add(b0);
  zf::S res140;
  if (rt.look(k139, res140)) return res140;
  const zf::S s142 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p148 = zf::Path::cat(a0, K[3]);
  zf::S s141;
  {
    zf::Acc acc146(st);
    for (zf::Arcs it143(st, s142); it143.next();) {
      rt.tick();
      const zf::Label h144 = it143.label;
      const zf::S t145 = it143.target;
      const zf::S s149 = r7(rt, p148, t145);
      const zf::S r147 = s149;
      acc146.add(r147);
    }
    s141 = acc146.done();
  }
  res140 = s141;
  rt.keep(k139, res140);
  return res140;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k150(-10);
  k150.add(a0);
  k150.add(b0);
  zf::S res151;
  if (rt.look(k150, res151)) return res151;
  const zf::S s152 = r15(rt, K[0], a0, b0);
  res151 = s152;
  rt.keep(k150, res151);
  return res151;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k153(-11);
  k153.add(a0);
  k153.add(b0);
  zf::S res154;
  if (rt.look(k153, res154)) return res154;
  const zf::S s156 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p162 = zf::Path::cat(a0, K[3]);
  zf::S s155;
  {
    zf::Acc acc160(st);
    for (zf::Arcs it157(st, s156); it157.next();) {
      rt.tick();
      const zf::Label h158 = it157.label;
      const zf::S t159 = it157.target;
      const zf::S s163 = r9(rt, p162, t159);
      const zf::S r161 = s163;
      acc160.add(r161);
    }
    s155 = acc160.done();
  }
  res154 = s155;
  rt.keep(k153, res154);
  return res154;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k164(-12);
  k164.add(a0);
  k164.add(a1);
  k164.add(b0);
  zf::S res165;
  if (rt.look(k164, res165)) return res165;
  const zf::S s167 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p173 = zf::Path::cat(K[0], K[3]);
  zf::S s166;
  {
    zf::Acc acc171(st);
    for (zf::Arcs it168(st, s167); it168.next();) {
      rt.tick();
      const zf::Label h169 = it168.label;
      const zf::S t170 = it168.target;
      const zf::S s174 = r16(rt, p173, a1, a0, t170);
      const zf::S r172 = s174;
      acc171.add(r172);
    }
    s166 = acc171.done();
  }
  const zf::S s176 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s175;
  {
    zf::Acc acc180(st);
    for (zf::Arcs it177(st, s176); it177.next();) {
      rt.tick();
      const zf::Label h178 = it177.label;
      const zf::S t179 = it177.target;
      const zf::Path hp182 = zf::Path::one(h178);
      const zf::Path p183 = zf::Path::cat(K[0], hp182);
      const zf::S s184 = r17(rt, p183, a1, a0, t179);
      const zf::S r181 = s184;
      acc180.add(r181);
    }
    s175 = acc180.done();
  }
  res165 = zf::mat(st, zf::uni(zf::base(s166), zf::base(s175)));
  rt.keep(k164, res165);
  return res165;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k185(-13);
  k185.add(a0);
  k185.add(a1);
  k185.add(b0);
  zf::S res186;
  if (rt.look(k185, res186)) return res186;
  const zf::S s188 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p194 = zf::Path::cat(a0, K[3]);
  zf::S s187;
  {
    zf::Acc acc192(st);
    for (zf::Arcs it189(st, s188); it189.next();) {
      rt.tick();
      const zf::Label h190 = it189.label;
      const zf::S t191 = it189.target;
      const zf::S s195 = r11(rt, p194, a1, t191);
      const zf::S r193 = s195;
      acc192.add(r193);
    }
    s187 = acc192.done();
  }
  res186 = s187;
  rt.keep(k185, res186);
  return res186;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k196(-14);
  k196.add(a0);
  k196.add(a1);
  k196.add(a2);
  zf::S res197;
  if (rt.look(k196, res197)) return res197;
  const zf::S s199 = st.unwrap(L[0], a2);
  const zf::S s200 = zf::mat(st, zf::res(st, zf::base(s199), zf::single(st, K[3])));
  const zf::Path p206 = zf::Path::cat(K[0], K[3]);
  zf::S s198;
  {
    zf::Acc acc204(st);
    for (zf::Arcs it201(st, s200); it201.next();) {
      rt.tick();
      const zf::Label h202 = it201.label;
      const zf::S t203 = it201.target;
      const zf::S s207 = r18(rt, p206, a1, a0, t203);
      const zf::S r205 = s207;
      acc204.add(r205);
    }
    s198 = acc204.done();
  }
  const zf::S s209 = zf::mat(st, zf::raf(st, zf::base(s199), zf::base(L[1])));
  zf::S s208;
  {
    zf::Acc acc213(st);
    for (zf::Arcs it210(st, s209); it210.next();) {
      rt.tick();
      const zf::Label h211 = it210.label;
      const zf::S t212 = it210.target;
      const zf::Path hp215 = zf::Path::one(h211);
      const zf::Path p216 = zf::Path::cat(K[0], hp215);
      const zf::S s217 = r19(rt, p216, a1, a0, t212);
      const zf::S r214 = s217;
      acc213.add(r214);
    }
    s208 = acc213.done();
  }
  res197 = zf::mat(st, zf::inter(zf::uni(zf::base(s198), zf::base(s208)), zf::cat(zf::base(s199), s199)));
  rt.keep(k196, res197);
  return res197;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k218(-15);
  k218.add(a0);
  k218.add(a1);
  k218.add(b0);
  k218.add(b1);
  zf::S res219;
  if (rt.look(k218, res219)) return res219;
  const zf::S s221 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p227 = zf::Path::cat(a0, K[3]);
  zf::S s220;
  {
    zf::Acc acc225(st);
    for (zf::Arcs it222(st, s221); it222.next();) {
      rt.tick();
      const zf::Label h223 = it222.label;
      const zf::S t224 = it222.target;
      const zf::S s228 = r20(rt, p227, a1, t224, b1);
      const zf::S r226 = s228;
      acc225.add(r226);
    }
    s220 = acc225.done();
  }
  const zf::S s230 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s229;
  {
    zf::Acc acc234(st);
    for (zf::Arcs it231(st, s230); it231.next();) {
      rt.tick();
      const zf::Label h232 = it231.label;
      const zf::S t233 = it231.target;
      const zf::Path hp236 = zf::Path::one(h232);
      const zf::Path p237 = zf::Path::cat(a0, hp236);
      const zf::S s238 = r21(rt, p237, a1, t233, b1);
      const zf::S r235 = s238;
      acc234.add(r235);
    }
    s229 = acc234.done();
  }
  res219 = zf::mat(st, zf::uni(zf::base(s220), zf::base(s229)));
  rt.keep(k218, res219);
  return res219;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k239(-16);
  k239.add(a0);
  k239.add(a1);
  k239.add(b0);
  zf::S res240;
  if (rt.look(k239, res240)) return res240;
  const zf::S s242 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p248 = zf::Path::cat(a0, K[3]);
  zf::S s241;
  {
    zf::Acc acc246(st);
    for (zf::Arcs it243(st, s242); it243.next();) {
      rt.tick();
      const zf::Label h244 = it243.label;
      const zf::S t245 = it243.target;
      const zf::S s249 = r22(rt, p248, a1, t245);
      const zf::S r247 = s249;
      acc246.add(r247);
    }
    s241 = acc246.done();
  }
  const zf::S s251 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s250;
  {
    zf::Acc acc255(st);
    for (zf::Arcs it252(st, s251); it252.next();) {
      rt.tick();
      const zf::Label h253 = it252.label;
      const zf::S t254 = it252.target;
      const zf::Path hp257 = zf::Path::one(h253);
      const zf::Path p258 = zf::Path::cat(a0, hp257);
      const zf::S s259 = r23(rt, p258, a1, t254);
      const zf::S r256 = s259;
      acc255.add(r256);
    }
    s250 = acc255.done();
  }
  res240 = zf::mat(st, zf::uni(zf::base(s241), zf::base(s250)));
  rt.keep(k239, res240);
  return res240;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k260(-17);
  k260.add(a0);
  k260.add(a1);
  k260.add(a2);
  k260.add(b0);
  zf::S res261;
  if (rt.look(k260, res261)) return res261;
  const zf::S s263 = st.unwrap(L[0], K[1]);
  const zf::S s264 = st.unwrap(b0, K[1]);
  const zf::S s265 = zf::mat(st, zf::sub(zf::base(s263), zf::base(s264)));
  const zf::S s266 = zf::mat(st, zf::res(st, zf::base(s265), zf::single(st, K[3])));
  const zf::Path p272 = zf::Path::cat(K[0], K[3]);
  zf::S s262;
  {
    zf::Acc acc270(st);
    for (zf::Arcs it267(st, s266); it267.next();) {
      rt.tick();
      const zf::Label h268 = it267.label;
      const zf::S t269 = it267.target;
      const zf::S s273 = r24(rt, p272, a1, a2, a0, t269, b0);
      const zf::S r271 = s273;
      acc270.add(r271);
    }
    s262 = acc270.done();
  }
  const zf::S s275 = zf::mat(st, zf::raf(st, zf::base(s265), zf::base(L[1])));
  zf::S s274;
  {
    zf::Acc acc279(st);
    for (zf::Arcs it276(st, s275); it276.next();) {
      rt.tick();
      const zf::Label h277 = it276.label;
      const zf::S t278 = it276.target;
      const zf::Path hp281 = zf::Path::one(h277);
      const zf::Path p282 = zf::Path::cat(K[0], hp281);
      const zf::S s283 = r25(rt, p282, a1, a2, a0, t278, b0);
      const zf::S r280 = s283;
      acc279.add(r280);
    }
    s274 = acc279.done();
  }
  res261 = zf::mat(st, zf::uni(zf::base(s262), zf::base(s274)));
  rt.keep(k260, res261);
  return res261;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k284(-18);
  k284.add(a0);
  k284.add(a1);
  k284.add(a2);
  k284.add(b0);
  zf::S res285;
  if (rt.look(k284, res285)) return res285;
  const zf::S s287 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p293 = zf::Path::cat(a0, K[3]);
  zf::S s286;
  {
    zf::Acc acc291(st);
    for (zf::Arcs it288(st, s287); it288.next();) {
      rt.tick();
      const zf::Label h289 = it288.label;
      const zf::S t290 = it288.target;
      const zf::S s294 = r16(rt, p293, a1, a2, t290);
      const zf::S r292 = s294;
      acc291.add(r292);
    }
    s286 = acc291.done();
  }
  res285 = s286;
  rt.keep(k284, res285);
  return res285;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k295(-19);
  k295.add(a0);
  k295.add(a1);
  k295.add(a2);
  k295.add(b0);
  zf::S res296;
  if (rt.look(k295, res296)) return res296;
  const zf::S s297 = st.unwrap(L[2], a1);
  const zf::S s298 = st.unwrap(s297, a0);
  const zf::S s299 = st.unwrap(L[2], a2);
  const zf::S s300 = st.unwrap(s299, a0);
  const zf::S s301 = st.unwrap(L[3], a2);
  const zf::S s302 = st.unwrap(s301, a0);
  const zf::S s303 = st.unwrap(L[3], a1);
  const zf::S s304 = st.unwrap(s303, a0);
  res296 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, a0), a1)), zf::mat(st, zf::wrap(zf::single(st, a2), a0)), zf::mat(st, zf::cat(zf::base(s298), s300)), zf::mat(st, zf::cat(zf::base(s298), s302)), zf::mat(st, zf::cat(zf::base(s304), s300)), zf::mat(st, zf::cat(zf::base(s304), s302))}));
  rt.keep(k295, res296);
  return res296;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k305(-20);
  k305.add(a0);
  k305.add(a1);
  k305.add(a2);
  k305.add(b0);
  zf::S res306;
  if (rt.look(k305, res306)) return res306;
  const zf::S s308 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p314 = zf::Path::cat(a0, K[3]);
  zf::S s307;
  {
    zf::Acc acc312(st);
    for (zf::Arcs it309(st, s308); it309.next();) {
      rt.tick();
      const zf::Label h310 = it309.label;
      const zf::S t311 = it309.target;
      const zf::S s315 = r18(rt, p314, a1, a2, t311);
      const zf::S r313 = s315;
      acc312.add(r313);
    }
    s307 = acc312.done();
  }
  res306 = s307;
  rt.keep(k305, res306);
  return res306;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k316(-21);
  k316.add(a0);
  k316.add(a1);
  k316.add(b0);
  k316.add(b1);
  zf::S res317;
  if (rt.look(k316, res317)) return res317;
  const zf::S s318 = r13(rt, a0, K[4], K[1]);
  res317 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s318), zf::base(b1)), a1), a0));
  rt.keep(k316, res317);
  return res317;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k319(-22);
  k319.add(a0);
  k319.add(a1);
  k319.add(b0);
  k319.add(b1);
  zf::S res320;
  if (rt.look(k319, res320)) return res320;
  const zf::S s322 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p328 = zf::Path::cat(a0, K[3]);
  zf::S s321;
  {
    zf::Acc acc326(st);
    for (zf::Arcs it323(st, s322); it323.next();) {
      rt.tick();
      const zf::Label h324 = it323.label;
      const zf::S t325 = it323.target;
      const zf::S s329 = r20(rt, p328, a1, t325, b1);
      const zf::S r327 = s329;
      acc326.add(r327);
    }
    s321 = acc326.done();
  }
  res320 = s321;
  rt.keep(k319, res320);
  return res320;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k330(-23);
  k330.add(a0);
  k330.add(a1);
  k330.add(b0);
  zf::S res331;
  if (rt.look(k330, res331)) return res331;
  const zf::S s332 = st.unwrap(L[0], K[1]);
  const zf::S s333 = st.unwrap(b0, K[5]);
  const zf::S s334 = r26(rt, K[0], a1, a0, zf::mat(st, zf::sub(zf::base(s332), zf::base(s333))), b0);
  res331 = s334;
  rt.keep(k330, res331);
  return res331;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k335(-24);
  k335.add(a0);
  k335.add(a1);
  k335.add(b0);
  zf::S res336;
  if (rt.look(k335, res336)) return res336;
  const zf::S s338 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p344 = zf::Path::cat(a0, K[3]);
  zf::S s337;
  {
    zf::Acc acc342(st);
    for (zf::Arcs it339(st, s338); it339.next();) {
      rt.tick();
      const zf::Label h340 = it339.label;
      const zf::S t341 = it339.target;
      const zf::S s345 = r22(rt, p344, a1, t341);
      const zf::S r343 = s345;
      acc342.add(r343);
    }
    s337 = acc342.done();
  }
  res336 = s337;
  rt.keep(k335, res336);
  return res336;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k346(-25);
  k346.add(a0);
  k346.add(a1);
  k346.add(a2);
  k346.add(a3);
  k346.add(b0);
  k346.add(b1);
  zf::S res347;
  if (rt.look(k346, res347)) return res347;
  const zf::S s349 = st.unwrap(L[0], K[1]);
  const zf::S s350 = zf::mat(st, zf::res(st, zf::base(s349), zf::single(st, K[3])));
  const zf::Path p356 = zf::Path::cat(K[0], K[3]);
  zf::S s348;
  {
    zf::Acc acc354(st);
    for (zf::Arcs it351(st, s350); it351.next();) {
      rt.tick();
      const zf::Label h352 = it351.label;
      const zf::S t353 = it351.target;
      const zf::S s357 = r18(rt, p356, K[1], a0, t353);
      const zf::S r355 = s357;
      acc354.add(r355);
    }
    s348 = acc354.done();
  }
  const zf::S s359 = zf::mat(st, zf::raf(st, zf::base(s349), zf::base(L[1])));
  zf::S s358;
  {
    zf::Acc acc363(st);
    for (zf::Arcs it360(st, s359); it360.next();) {
      rt.tick();
      const zf::Label h361 = it360.label;
      const zf::S t362 = it360.target;
      const zf::Path hp365 = zf::Path::one(h361);
      const zf::Path p366 = zf::Path::cat(K[0], hp365);
      const zf::S s367 = r19(rt, p366, K[1], a0, t362);
      const zf::S r364 = s367;
      acc363.add(r364);
    }
    s358 = acc363.done();
  }
  const zf::Path p368 = zf::Path::cat(a1, a2);
  const zf::Path p369 = zf::Path::cat(p368, a3);
  res347 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::inter(zf::uni(zf::base(s348), zf::base(s358)), zf::cat(zf::base(s349), s349)), zf::base(b1)), p369), a0));
  rt.keep(k346, res347);
  return res347;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k370(-26);
  k370.add(a0);
  k370.add(a1);
  k370.add(a2);
  k370.add(a3);
  k370.add(b0);
  k370.add(b1);
  zf::S res371;
  if (rt.look(k370, res371)) return res371;
  const zf::S s373 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p379 = zf::Path::cat(a0, K[3]);
  zf::S s372;
  {
    zf::Acc acc377(st);
    for (zf::Arcs it374(st, s373); it374.next();) {
      rt.tick();
      const zf::Label h375 = it374.label;
      const zf::S t376 = it374.target;
      const zf::S s380 = r24(rt, p379, a1, a2, a3, t376, b1);
      const zf::S r378 = s380;
      acc377.add(r378);
    }
    s372 = acc377.done();
  }
  res371 = s372;
  rt.keep(k370, res371);
  return res371;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k381(-27);
  k381.add(a0);
  k381.add(a1);
  k381.add(a2);
  k381.add(b0);
  k381.add(b1);
  zf::S res382;
  if (rt.look(k381, res382)) return res382;
  const zf::S s384 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p390 = zf::Path::cat(a0, K[3]);
  zf::S s383;
  {
    zf::Acc acc388(st);
    for (zf::Arcs it385(st, s384); it385.next();) {
      rt.tick();
      const zf::Label h386 = it385.label;
      const zf::S t387 = it385.target;
      const zf::S s391 = r27(rt, p390, a1, a2, t387, b1);
      const zf::S r389 = s391;
      acc388.add(r389);
    }
    s383 = acc388.done();
  }
  const zf::S s393 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s392;
  {
    zf::Acc acc397(st);
    for (zf::Arcs it394(st, s393); it394.next();) {
      rt.tick();
      const zf::Label h395 = it394.label;
      const zf::S t396 = it394.target;
      const zf::Path hp399 = zf::Path::one(h395);
      const zf::Path p400 = zf::Path::cat(a0, hp399);
      const zf::S s401 = r28(rt, p400, a1, a2, t396, b1);
      const zf::S r398 = s401;
      acc397.add(r398);
    }
    s392 = acc397.done();
  }
  res382 = zf::mat(st, zf::uni(zf::base(s383), zf::base(s392)));
  rt.keep(k381, res382);
  return res382;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k402(-28);
  k402.add(a0);
  k402.add(a1);
  k402.add(a2);
  k402.add(b0);
  k402.add(b1);
  zf::S res403;
  if (rt.look(k402, res403)) return res403;
  const zf::S s404 = r13(rt, a0, K[5], K[1]);
  const zf::Path p405 = zf::Path::cat(a1, a2);
  res403 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s404), zf::base(b1)), p405), a0));
  rt.keep(k402, res403);
  return res403;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k406(-29);
  k406.add(a0);
  k406.add(a1);
  k406.add(a2);
  k406.add(b0);
  k406.add(b1);
  zf::S res407;
  if (rt.look(k406, res407)) return res407;
  const zf::S s409 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p415 = zf::Path::cat(a0, K[3]);
  zf::S s408;
  {
    zf::Acc acc413(st);
    for (zf::Arcs it410(st, s409); it410.next();) {
      rt.tick();
      const zf::Label h411 = it410.label;
      const zf::S t412 = it410.target;
      const zf::S s416 = r27(rt, p415, a1, a2, t412, b1);
      const zf::S r414 = s416;
      acc413.add(r414);
    }
    s408 = acc413.done();
  }
  res407 = s408;
  rt.keep(k406, res407);
  return res407;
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
  const zf::S s16 = zf::mat(st, zf::raf(st, zf::base(s6), zf::base(L[1])));
  zf::S s15;
  {
    zf::Acc acc20(st);
    for (zf::Arcs it17(st, s16); it17.next();) {
      rt.tick();
      const zf::Label h18 = it17.label;
      const zf::S t19 = it17.target;
      const zf::Path hp22 = zf::Path::one(h18);
      const zf::Path p23 = zf::Path::cat(K[0], hp22);
      const zf::S s24 = r4(rt, p23, t19);
      const zf::S r21 = s24;
      acc20.add(r21);
    }
    s15 = acc20.done();
  }
  return zf::mat(st, zf::uni(zf::base(s1), zf::base(s15)));
}
}

static const zf::Program programs[] = {
  {"6dab9cee0ead7bc30b35", &p0::run, 6, 4, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
