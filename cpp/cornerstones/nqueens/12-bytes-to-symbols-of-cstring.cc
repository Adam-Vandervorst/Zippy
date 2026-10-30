// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 3e1dda672d6356026885
// inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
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
// build: c++ -std=c++17 -O2 -I<repo>/cpp 12-bytes-to-symbols-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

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
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k7(-1);
  k7.add(a0);
  k7.add(b0);
  zf::S res8;
  if (rt.look(k7, res8)) return res8;
  const zf::S s10 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p16 = zf::Path::cat(a0, K[3]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      const zf::S s17 = r4(rt, p16, t13);
      const zf::S r15 = s17;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s19 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s18;
  {
    zf::Acc acc23(st);
    for (zf::Arcs it20(st, s19); it20.next();) {
      rt.tick();
      const zf::Label h21 = it20.label;
      const zf::S t22 = it20.target;
      const zf::Path hp25 = zf::Path::one(h21);
      const zf::Path p26 = zf::Path::cat(a0, hp25);
      const zf::S s27 = r0(rt, p26, t22);
      const zf::S r24 = s27;
      acc23.add(r24);
    }
    s18 = acc23.done();
  }
  res8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s18)));
  rt.keep(k7, res8);
  return res8;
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
  const zf::S s31 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p37 = zf::Path::cat(a0, K[3]);
  zf::S s30;
  {
    zf::Acc acc35(st);
    for (zf::Arcs it32(st, s31); it32.next();) {
      rt.tick();
      const zf::Label h33 = it32.label;
      const zf::S t34 = it32.target;
      const zf::S s38 = r5(rt, p37, t34);
      const zf::S r36 = s38;
      acc35.add(r36);
    }
    s30 = acc35.done();
  }
  const zf::S s40 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s39;
  {
    zf::Acc acc44(st);
    for (zf::Arcs it41(st, s40); it41.next();) {
      rt.tick();
      const zf::Label h42 = it41.label;
      const zf::S t43 = it41.target;
      const zf::Path hp46 = zf::Path::one(h42);
      const zf::Path p47 = zf::Path::cat(a0, hp46);
      const zf::S s48 = r1(rt, p47, t43);
      const zf::S r45 = s48;
      acc44.add(r45);
    }
    s39 = acc44.done();
  }
  res29 = zf::mat(st, zf::uni(zf::base(s30), zf::base(s39)));
  rt.keep(k28, res29);
  return res29;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k49(-3);
  k49.add(a0);
  k49.add(b0);
  zf::S res50;
  if (rt.look(k49, res50)) return res50;
  const zf::S s52 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p58 = zf::Path::cat(a0, K[3]);
  zf::S s51;
  {
    zf::Acc acc56(st);
    for (zf::Arcs it53(st, s52); it53.next();) {
      rt.tick();
      const zf::Label h54 = it53.label;
      const zf::S t55 = it53.target;
      const zf::S s59 = r6(rt, p58, t55);
      const zf::S r57 = s59;
      acc56.add(r57);
    }
    s51 = acc56.done();
  }
  const zf::S s61 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s60;
  {
    zf::Acc acc65(st);
    for (zf::Arcs it62(st, s61); it62.next();) {
      rt.tick();
      const zf::Label h63 = it62.label;
      const zf::S t64 = it62.target;
      const zf::Path hp67 = zf::Path::one(h63);
      const zf::Path p68 = zf::Path::cat(a0, hp67);
      const zf::S s69 = r2(rt, p68, t64);
      const zf::S r66 = s69;
      acc65.add(r66);
    }
    s60 = acc65.done();
  }
  res50 = zf::mat(st, zf::uni(zf::base(s51), zf::base(s60)));
  rt.keep(k49, res50);
  return res50;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k70(-4);
  k70.add(a0);
  k70.add(b0);
  zf::S res71;
  if (rt.look(k70, res71)) return res71;
  const zf::S s73 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p80 = zf::Path::cat(a0, K[3]);
  zf::S s72;
  {
    zf::Acc acc77(st);
    for (zf::Arcs it74(st, s73); it74.next();) {
      rt.tick();
      const zf::Label h75 = it74.label;
      const zf::S t76 = it74.target;
      zf::Key k79(-1066481302);
      k79.add(1639648757);
      k79.add(h75);
      k79.add(t76);
      k79.add(p80);
      zf::S r78;
      if (!rt.look(k79, r78)) {
        const zf::S s81 = r7(rt, p80, t76);
        r78 = s81;
        rt.keep(k79, r78);
      }
      acc77.add(r78);
    }
    s72 = acc77.done();
  }
  const zf::S s83 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s82;
  {
    zf::Acc acc87(st);
    for (zf::Arcs it84(st, s83); it84.next();) {
      rt.tick();
      const zf::Label h85 = it84.label;
      const zf::S t86 = it84.target;
      zf::Key k89(1056217005);
      k89.add(-1573435268);
      k89.add(h85);
      k89.add(t86);
      k89.add(a0);
      zf::S r88;
      if (!rt.look(k89, r88)) {
        const zf::Path hp90 = zf::Path::one(h85);
        const zf::Path p91 = zf::Path::cat(a0, hp90);
        const zf::S s92 = r3(rt, p91, t86);
        r88 = s92;
        rt.keep(k89, r88);
      }
      acc87.add(r88);
    }
    s82 = acc87.done();
  }
  res71 = zf::mat(st, zf::uni(zf::base(s72), zf::base(s82)));
  rt.keep(k70, res71);
  return res71;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k93(-5);
  k93.add(a0);
  k93.add(b0);
  zf::S res94;
  if (rt.look(k93, res94)) return res94;
  const zf::S s95 = r8(rt, a0, K[2], K[1]);
  res94 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s95), zf::base(zf::kEmpty)), K[0]), a0));
  rt.keep(k93, res94);
  return res94;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k96(-6);
  k96.add(a0);
  k96.add(b0);
  zf::S res97;
  if (rt.look(k96, res97)) return res97;
  const zf::S s98 = st.unwrap(L[0], K[1]);
  const zf::S s99 = st.unwrap(b0, K[4]);
  const zf::S s100 = r9(rt, K[0], a0, zf::mat(st, zf::sub(zf::base(s98), zf::base(s99))), b0);
  res97 = s100;
  rt.keep(k96, res97);
  return res97;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k101(-7);
  k101.add(a0);
  k101.add(b0);
  zf::S res102;
  if (rt.look(k101, res102)) return res102;
  const zf::S s103 = r10(rt, K[0], a0, b0);
  res102 = s103;
  rt.keep(k101, res102);
  return res102;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k104(-8);
  k104.add(a0);
  k104.add(b0);
  zf::S res105;
  if (rt.look(k104, res105)) return res105;
  const zf::S s106 = r11(rt, K[0], a0, b0);
  res105 = s106;
  rt.keep(k104, res105);
  return res105;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k107(-9);
  k107.add(a0);
  k107.add(a1);
  k107.add(a2);
  zf::S res108;
  if (rt.look(k107, res108)) return res108;
  const zf::S s109 = st.unwrap(L[0], a2);
  const zf::S s110 = r12(rt, K[0], a1, a0, s109);
  res108 = zf::mat(st, zf::inter(zf::base(s110), zf::cat(zf::base(s109), s109)));
  rt.keep(k107, res108);
  return res108;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k111(-10);
  k111.add(a0);
  k111.add(a1);
  k111.add(b0);
  k111.add(b1);
  zf::S res112;
  if (rt.look(k111, res112)) return res112;
  const zf::S s114 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p120 = zf::Path::cat(a0, K[3]);
  zf::S s113;
  {
    zf::Acc acc118(st);
    for (zf::Arcs it115(st, s114); it115.next();) {
      rt.tick();
      const zf::Label h116 = it115.label;
      const zf::S t117 = it115.target;
      const zf::S s121 = r13(rt, p120, a1, t117, b1);
      const zf::S r119 = s121;
      acc118.add(r119);
    }
    s113 = acc118.done();
  }
  const zf::S s123 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s122;
  {
    zf::Acc acc127(st);
    for (zf::Arcs it124(st, s123); it124.next();) {
      rt.tick();
      const zf::Label h125 = it124.label;
      const zf::S t126 = it124.target;
      const zf::Path hp129 = zf::Path::one(h125);
      const zf::Path p130 = zf::Path::cat(a0, hp129);
      const zf::S s131 = r9(rt, p130, a1, t126, b1);
      const zf::S r128 = s131;
      acc127.add(r128);
    }
    s122 = acc127.done();
  }
  res112 = zf::mat(st, zf::uni(zf::base(s113), zf::base(s122)));
  rt.keep(k111, res112);
  return res112;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k132(-11);
  k132.add(a0);
  k132.add(a1);
  k132.add(b0);
  zf::S res133;
  if (rt.look(k132, res133)) return res133;
  const zf::S s135 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p141 = zf::Path::cat(a0, K[3]);
  zf::S s134;
  {
    zf::Acc acc139(st);
    for (zf::Arcs it136(st, s135); it136.next();) {
      rt.tick();
      const zf::Label h137 = it136.label;
      const zf::S t138 = it136.target;
      const zf::S s142 = r14(rt, p141, a1, t138);
      const zf::S r140 = s142;
      acc139.add(r140);
    }
    s134 = acc139.done();
  }
  const zf::S s144 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s143;
  {
    zf::Acc acc148(st);
    for (zf::Arcs it145(st, s144); it145.next();) {
      rt.tick();
      const zf::Label h146 = it145.label;
      const zf::S t147 = it145.target;
      const zf::Path hp150 = zf::Path::one(h146);
      const zf::Path p151 = zf::Path::cat(a0, hp150);
      const zf::S s152 = r10(rt, p151, a1, t147);
      const zf::S r149 = s152;
      acc148.add(r149);
    }
    s143 = acc148.done();
  }
  res133 = zf::mat(st, zf::uni(zf::base(s134), zf::base(s143)));
  rt.keep(k132, res133);
  return res133;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k153(-12);
  k153.add(a0);
  k153.add(a1);
  k153.add(b0);
  zf::S res154;
  if (rt.look(k153, res154)) return res154;
  const zf::S s156 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p163 = zf::Path::cat(a0, K[3]);
  zf::S s155;
  {
    zf::Acc acc160(st);
    for (zf::Arcs it157(st, s156); it157.next();) {
      rt.tick();
      const zf::Label h158 = it157.label;
      const zf::S t159 = it157.target;
      zf::Key k162(-731530535);
      k162.add(905142435);
      k162.add(h158);
      k162.add(t159);
      k162.add(p163);
      k162.add(a1);
      zf::S r161;
      if (!rt.look(k162, r161)) {
        const zf::S s164 = r15(rt, p163, a1, t159);
        r161 = s164;
        rt.keep(k162, r161);
      }
      acc160.add(r161);
    }
    s155 = acc160.done();
  }
  const zf::S s166 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s165;
  {
    zf::Acc acc170(st);
    for (zf::Arcs it167(st, s166); it167.next();) {
      rt.tick();
      const zf::Label h168 = it167.label;
      const zf::S t169 = it167.target;
      zf::Key k172(-894367570);
      k172.add(667816223);
      k172.add(h168);
      k172.add(t169);
      k172.add(a0);
      k172.add(a1);
      zf::S r171;
      if (!rt.look(k172, r171)) {
        const zf::Path hp173 = zf::Path::one(h168);
        const zf::Path p174 = zf::Path::cat(a0, hp173);
        const zf::S s175 = r11(rt, p174, a1, t169);
        r171 = s175;
        rt.keep(k172, r171);
      }
      acc170.add(r171);
    }
    s165 = acc170.done();
  }
  res154 = zf::mat(st, zf::uni(zf::base(s155), zf::base(s165)));
  rt.keep(k153, res154);
  return res154;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k176(-13);
  k176.add(a0);
  k176.add(a1);
  k176.add(a2);
  k176.add(b0);
  zf::S res177;
  if (rt.look(k176, res177)) return res177;
  const zf::S s179 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p186 = zf::Path::cat(a0, K[3]);
  zf::S s178;
  {
    zf::Acc acc183(st);
    for (zf::Arcs it180(st, s179); it180.next();) {
      rt.tick();
      const zf::Label h181 = it180.label;
      const zf::S t182 = it180.target;
      zf::Key k185(-581781786);
      k185.add(522730870);
      k185.add(h181);
      k185.add(t182);
      k185.add(p186);
      k185.add(a1);
      k185.add(a2);
      zf::S r184;
      if (!rt.look(k185, r184)) {
        const zf::S s187 = r16(rt, p186, a1, a2, t182);
        r184 = s187;
        rt.keep(k185, r184);
      }
      acc183.add(r184);
    }
    s178 = acc183.done();
  }
  const zf::S s189 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s188;
  {
    zf::Acc acc193(st);
    for (zf::Arcs it190(st, s189); it190.next();) {
      rt.tick();
      const zf::Label h191 = it190.label;
      const zf::S t192 = it190.target;
      zf::Key k195(1941056117);
      k195.add(-1558922865);
      k195.add(h191);
      k195.add(t192);
      k195.add(a0);
      k195.add(a1);
      k195.add(a2);
      zf::S r194;
      if (!rt.look(k195, r194)) {
        const zf::Path hp196 = zf::Path::one(h191);
        const zf::Path p197 = zf::Path::cat(a0, hp196);
        const zf::S s198 = r12(rt, p197, a1, a2, t192);
        r194 = s198;
        rt.keep(k195, r194);
      }
      acc193.add(r194);
    }
    s188 = acc193.done();
  }
  res177 = zf::mat(st, zf::uni(zf::base(s178), zf::base(s188)));
  rt.keep(k176, res177);
  return res177;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k199(-14);
  k199.add(a0);
  k199.add(a1);
  k199.add(b0);
  k199.add(b1);
  zf::S res200;
  if (rt.look(k199, res200)) return res200;
  const zf::S s201 = r8(rt, a0, K[4], K[1]);
  res200 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s201), zf::base(b1)), a1), a0));
  rt.keep(k199, res200);
  return res200;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k202(-15);
  k202.add(a0);
  k202.add(a1);
  k202.add(b0);
  zf::S res203;
  if (rt.look(k202, res203)) return res203;
  const zf::S s204 = st.unwrap(L[0], K[1]);
  const zf::S s205 = st.unwrap(b0, K[5]);
  const zf::S s206 = r17(rt, K[0], a1, a0, zf::mat(st, zf::sub(zf::base(s204), zf::base(s205))), b0);
  res203 = s206;
  rt.keep(k202, res203);
  return res203;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k207(-16);
  k207.add(a0);
  k207.add(a1);
  k207.add(b0);
  zf::S res208;
  if (rt.look(k207, res208)) return res208;
  const zf::S s209 = r18(rt, K[0], a1, a0, b0);
  res208 = s209;
  rt.keep(k207, res208);
  return res208;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k210(-17);
  k210.add(a0);
  k210.add(a1);
  k210.add(a2);
  k210.add(b0);
  zf::S res211;
  if (rt.look(k210, res211)) return res211;
  const zf::S s212 = st.unwrap(L[2], a1);
  const zf::S s213 = st.unwrap(s212, a0);
  const zf::S s214 = st.unwrap(L[2], a2);
  const zf::S s215 = st.unwrap(s214, a0);
  const zf::S s216 = st.unwrap(L[3], a2);
  const zf::S s217 = st.unwrap(s216, a0);
  const zf::S s218 = st.unwrap(L[3], a1);
  const zf::S s219 = st.unwrap(s218, a0);
  res211 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, a0), a1)), zf::mat(st, zf::wrap(zf::single(st, a2), a0)), zf::mat(st, zf::cat(zf::base(s213), s215)), zf::mat(st, zf::cat(zf::base(s213), s217)), zf::mat(st, zf::cat(zf::base(s219), s215)), zf::mat(st, zf::cat(zf::base(s219), s217))}));
  rt.keep(k210, res211);
  return res211;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k220(-18);
  k220.add(a0);
  k220.add(a1);
  k220.add(a2);
  k220.add(b0);
  k220.add(b1);
  zf::S res221;
  if (rt.look(k220, res221)) return res221;
  const zf::S s223 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p229 = zf::Path::cat(a0, K[3]);
  zf::S s222;
  {
    zf::Acc acc227(st);
    for (zf::Arcs it224(st, s223); it224.next();) {
      rt.tick();
      const zf::Label h225 = it224.label;
      const zf::S t226 = it224.target;
      const zf::S s230 = r19(rt, p229, a1, a2, t226, b1);
      const zf::S r228 = s230;
      acc227.add(r228);
    }
    s222 = acc227.done();
  }
  const zf::S s232 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s231;
  {
    zf::Acc acc236(st);
    for (zf::Arcs it233(st, s232); it233.next();) {
      rt.tick();
      const zf::Label h234 = it233.label;
      const zf::S t235 = it233.target;
      const zf::Path hp238 = zf::Path::one(h234);
      const zf::Path p239 = zf::Path::cat(a0, hp238);
      const zf::S s240 = r17(rt, p239, a1, a2, t235, b1);
      const zf::S r237 = s240;
      acc236.add(r237);
    }
    s231 = acc236.done();
  }
  res221 = zf::mat(st, zf::uni(zf::base(s222), zf::base(s231)));
  rt.keep(k220, res221);
  return res221;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k241(-19);
  k241.add(a0);
  k241.add(a1);
  k241.add(a2);
  k241.add(b0);
  zf::S res242;
  if (rt.look(k241, res242)) return res242;
  const zf::S s244 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p251 = zf::Path::cat(a0, K[3]);
  zf::S s243;
  {
    zf::Acc acc248(st);
    for (zf::Arcs it245(st, s244); it245.next();) {
      rt.tick();
      const zf::Label h246 = it245.label;
      const zf::S t247 = it245.target;
      zf::Key k250(1467110269);
      k250.add(1598339899);
      k250.add(h246);
      k250.add(t247);
      k250.add(p251);
      k250.add(a1);
      k250.add(a2);
      zf::S r249;
      if (!rt.look(k250, r249)) {
        const zf::S s252 = r20(rt, p251, a1, a2, t247);
        r249 = s252;
        rt.keep(k250, r249);
      }
      acc248.add(r249);
    }
    s243 = acc248.done();
  }
  const zf::S s254 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s253;
  {
    zf::Acc acc258(st);
    for (zf::Arcs it255(st, s254); it255.next();) {
      rt.tick();
      const zf::Label h256 = it255.label;
      const zf::S t257 = it255.target;
      zf::Key k260(1442572325);
      k260.add(23342958);
      k260.add(h256);
      k260.add(t257);
      k260.add(a0);
      k260.add(a1);
      k260.add(a2);
      zf::S r259;
      if (!rt.look(k260, r259)) {
        const zf::Path hp261 = zf::Path::one(h256);
        const zf::Path p262 = zf::Path::cat(a0, hp261);
        const zf::S s263 = r18(rt, p262, a1, a2, t257);
        r259 = s263;
        rt.keep(k260, r259);
      }
      acc258.add(r259);
    }
    s253 = acc258.done();
  }
  res242 = zf::mat(st, zf::uni(zf::base(s243), zf::base(s253)));
  rt.keep(k241, res242);
  return res242;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k264(-20);
  k264.add(a0);
  k264.add(a1);
  k264.add(a2);
  k264.add(b0);
  k264.add(b1);
  zf::S res265;
  if (rt.look(k264, res265)) return res265;
  const zf::S s266 = r8(rt, a0, K[5], K[1]);
  const zf::Path p267 = zf::Path::cat(a1, a2);
  res265 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s266), zf::base(b1)), p267), a0));
  rt.keep(k264, res265);
  return res265;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k268(-21);
  k268.add(a0);
  k268.add(a1);
  k268.add(a2);
  k268.add(b0);
  zf::S res269;
  if (rt.look(k268, res269)) return res269;
  const zf::S s270 = st.unwrap(L[0], K[1]);
  const zf::S s271 = st.unwrap(b0, K[1]);
  const zf::S s272 = r21(rt, K[0], a1, a2, a0, zf::mat(st, zf::sub(zf::base(s270), zf::base(s271))), b0);
  res269 = s272;
  rt.keep(k268, res269);
  return res269;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k273(-22);
  k273.add(a0);
  k273.add(a1);
  k273.add(a2);
  k273.add(a3);
  k273.add(b0);
  k273.add(b1);
  zf::S res274;
  if (rt.look(k273, res274)) return res274;
  const zf::S s276 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p283 = zf::Path::cat(a0, K[3]);
  zf::S s275;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, s276); it277.next();) {
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      zf::Key k282(1659273368);
      k282.add(36563772);
      k282.add(h278);
      k282.add(t279);
      k282.add(p283);
      k282.add(a1);
      k282.add(a2);
      k282.add(a3);
      k282.add(b1);
      zf::S r281;
      if (!rt.look(k282, r281)) {
        const zf::S s284 = r22(rt, p283, a1, a2, a3, t279, b1);
        r281 = s284;
        rt.keep(k282, r281);
      }
      acc280.add(r281);
    }
    s275 = acc280.done();
  }
  const zf::S s286 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s285;
  {
    zf::Acc acc290(st);
    for (zf::Arcs it287(st, s286); it287.next();) {
      rt.tick();
      const zf::Label h288 = it287.label;
      const zf::S t289 = it287.target;
      zf::Key k292(1417403674);
      k292.add(-758623297);
      k292.add(h288);
      k292.add(t289);
      k292.add(a0);
      k292.add(a1);
      k292.add(a2);
      k292.add(a3);
      k292.add(b1);
      zf::S r291;
      if (!rt.look(k292, r291)) {
        const zf::Path hp293 = zf::Path::one(h288);
        const zf::Path p294 = zf::Path::cat(a0, hp293);
        const zf::S s295 = r21(rt, p294, a1, a2, a3, t289, b1);
        r291 = s295;
        rt.keep(k292, r291);
      }
      acc290.add(r291);
    }
    s285 = acc290.done();
  }
  res274 = zf::mat(st, zf::uni(zf::base(s275), zf::base(s285)));
  rt.keep(k273, res274);
  return res274;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k296(-23);
  k296.add(a0);
  k296.add(a1);
  k296.add(a2);
  k296.add(a3);
  k296.add(b0);
  k296.add(b1);
  zf::S res297;
  if (rt.look(k296, res297)) return res297;
  const zf::S s298 = st.unwrap(L[0], K[1]);
  const zf::S s299 = r12(rt, K[0], K[1], a0, s298);
  const zf::Path p300 = zf::Path::cat(a1, a2);
  const zf::Path p301 = zf::Path::cat(p300, a3);
  res297 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::inter(zf::base(s299), zf::cat(zf::base(s298), s298)), zf::base(b1)), p301), a0));
  rt.keep(k296, res297);
  return res297;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(L[0], K[1]);
  const zf::S s2 = st.unwrap(zf::kEmpty, K[2]);
  const zf::S s3 = r0(rt, K[0], zf::mat(st, zf::sub(zf::base(s1), zf::base(s2))));
  const zf::S s4 = r1(rt, K[0], s3);
  const zf::S s5 = r2(rt, K[0], s4);
  const zf::S s6 = r3(rt, K[0], s5);
  return s6;
}
}

static const zf::Program programs[] = {
  {"3e1dda672d6356026885", &p0::run, 6, 4, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
