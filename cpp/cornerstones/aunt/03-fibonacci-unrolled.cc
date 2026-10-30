// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 17af514d00b5471b4de5
// inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0"
//   K[1] = ""
//   K[2] = "1"
//   K[3] = "0.0.0.0.1.1"
//   K[4] = "1.0.1.1"
//   K[5] = "1.0.0.0.1.1"
//   K[6] = "1.0.0.1.1"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, zf::S b0);
static zf::S r8(zf::Rt& rt, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r11(zf::Rt& rt, zf::S b0);
static zf::S r12(zf::Rt& rt, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r15(zf::Rt& rt, zf::S b0);
static zf::S r16(zf::Rt& rt, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r18(zf::Rt& rt, zf::S b0);
static zf::S r19(zf::Rt& rt, zf::S b0);
static zf::S r20(zf::Rt& rt, zf::S b0);
static zf::S r21(zf::Rt& rt, zf::S b0);
static zf::S r22(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k19(-1);
  k19.add(a0);
  k19.add(b0);
  k19.add(b1);
  zf::S res20;
  if (rt.look(k19, res20)) return res20;
  const zf::S s22 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p28 = zf::Path::cat(a0, K[0]);
  zf::S s21;
  {
    zf::Acc acc26(st);
    for (zf::Arcs it23(st, s22); it23.next();) {
      rt.tick();
      const zf::Label h24 = it23.label;
      const zf::S t25 = it23.target;
      const zf::S s29 = r2(rt, p28, t25, b1);
      const zf::S r27 = s29;
      acc26.add(r27);
    }
    s21 = acc26.done();
  }
  const zf::S s31 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p37 = zf::Path::cat(a0, K[2]);
  zf::S s30;
  {
    zf::Acc acc35(st);
    for (zf::Arcs it32(st, s31); it32.next();) {
      rt.tick();
      const zf::Label h33 = it32.label;
      const zf::S t34 = it32.target;
      const zf::S s38 = r3(rt, p37, t34, b1);
      const zf::S r36 = s38;
      acc35.add(r36);
    }
    s30 = acc35.done();
  }
  res20 = zf::mat(st, zf::uni(zf::base(s21), zf::base(s30)));
  rt.keep(k19, res20);
  return res20;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k39(-2);
  k39.add(a0);
  k39.add(b0);
  k39.add(b1);
  zf::S res40;
  if (rt.look(k39, res40)) return res40;
  const zf::S s42 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p48 = zf::Path::cat(a0, K[0]);
  zf::S s41;
  {
    zf::Acc acc46(st);
    for (zf::Arcs it43(st, s42); it43.next();) {
      rt.tick();
      const zf::Label h44 = it43.label;
      const zf::S t45 = it43.target;
      const zf::S s49 = r2(rt, p48, t45, b1);
      const zf::S r47 = s49;
      acc46.add(r47);
    }
    s41 = acc46.done();
  }
  const zf::S s51 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p57 = zf::Path::cat(a0, K[2]);
  zf::S s50;
  {
    zf::Acc acc55(st);
    for (zf::Arcs it52(st, s51); it52.next();) {
      rt.tick();
      const zf::Label h53 = it52.label;
      const zf::S t54 = it52.target;
      const zf::S s58 = r4(rt, p57, t54, b1);
      const zf::S r56 = s58;
      acc55.add(r56);
    }
    s50 = acc55.done();
  }
  res40 = zf::mat(st, zf::uni(zf::base(s41), zf::base(s50)));
  rt.keep(k39, res40);
  return res40;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k59(-3);
  k59.add(a0);
  k59.add(b0);
  k59.add(b1);
  zf::S res60;
  if (rt.look(k59, res60)) return res60;
  const zf::S s62 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p68 = zf::Path::cat(a0, K[0]);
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
  const zf::S s71 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p77 = zf::Path::cat(a0, K[2]);
  zf::S s70;
  {
    zf::Acc acc75(st);
    for (zf::Arcs it72(st, s71); it72.next();) {
      rt.tick();
      const zf::Label h73 = it72.label;
      const zf::S t74 = it72.target;
      const zf::S s78 = r6(rt, p77, t74, b1);
      const zf::S r76 = s78;
      acc75.add(r76);
    }
    s70 = acc75.done();
  }
  res60 = zf::mat(st, zf::uni(zf::base(s61), zf::base(s70)));
  rt.keep(k59, res60);
  return res60;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k79(-4);
  k79.add(a0);
  k79.add(b0);
  k79.add(b1);
  zf::S res80;
  if (rt.look(k79, res80)) return res80;
  const zf::S s82 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p88 = zf::Path::cat(a0, K[0]);
  zf::S s81;
  {
    zf::Acc acc86(st);
    for (zf::Arcs it83(st, s82); it83.next();) {
      rt.tick();
      const zf::Label h84 = it83.label;
      const zf::S t85 = it83.target;
      const zf::S s89 = r5(rt, p88, t85, b1);
      const zf::S r87 = s89;
      acc86.add(r87);
    }
    s81 = acc86.done();
  }
  const zf::S s91 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p97 = zf::Path::cat(a0, K[2]);
  zf::S s90;
  {
    zf::Acc acc95(st);
    for (zf::Arcs it92(st, s91); it92.next();) {
      rt.tick();
      const zf::Label h93 = it92.label;
      const zf::S t94 = it92.target;
      const zf::S s98 = r4(rt, p97, t94, b1);
      const zf::S r96 = s98;
      acc95.add(r96);
    }
    s90 = acc95.done();
  }
  res80 = zf::mat(st, zf::uni(zf::base(s81), zf::base(s90)));
  rt.keep(k79, res80);
  return res80;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k99(-5);
  k99.add(a0);
  k99.add(b0);
  k99.add(b1);
  zf::S res100;
  if (rt.look(k99, res100)) return res100;
  const zf::S s102 = st.unwrap(b1, K[4]);
  const zf::S s104 = st.unwrap(b1, K[5]);
  const zf::Path p105 = zf::Path::cat(K[5], a0);
  const zf::S s106 = st.unwrap(b1, p105);
  const zf::S s107 = zf::mat(st, zf::res(st, zf::base(s104), zf::base(s106)));
  const zf::S s108 = zf::mat(st, zf::single(st, K[0]));
  const zf::S s109 = zf::mat(st, zf::res(st, zf::base(s107), zf::base(s108)));
  zf::S s103;
  {
    zf::Acc acc113(st);
    for (zf::Arcs it110(st, s109); it110.next();) {
      rt.tick();
      const zf::Label h111 = it110.label;
      const zf::S t112 = it110.target;
      const zf::S s115 = r7(rt, t112);
      const zf::S r114 = s115;
      acc113.add(r114);
    }
    s103 = acc113.done();
  }
  const zf::S s117 = zf::mat(st, zf::single(st, K[2]));
  const zf::S s118 = zf::mat(st, zf::res(st, zf::base(s107), zf::base(s117)));
  zf::S s116;
  {
    zf::Acc acc122(st);
    for (zf::Arcs it119(st, s118); it119.next();) {
      rt.tick();
      const zf::Label h120 = it119.label;
      const zf::S t121 = it119.target;
      const zf::S s124 = r8(rt, t121);
      const zf::S r123 = s124;
      acc122.add(r123);
    }
    s116 = acc122.done();
  }
  const zf::S s125 = zf::mat(st, zf::res(st, zf::base(s102), zf::uni(zf::base(s103), zf::base(s116))));
  const zf::S s126 = zf::mat(st, zf::res(st, zf::base(s125), zf::base(s108)));
  zf::S s101;
  {
    zf::Acc acc130(st);
    for (zf::Arcs it127(st, s126); it127.next();) {
      rt.tick();
      const zf::Label h128 = it127.label;
      const zf::S t129 = it127.target;
      const zf::S s132 = r7(rt, t129);
      const zf::S r131 = s132;
      acc130.add(r131);
    }
    s101 = acc130.done();
  }
  const zf::S s134 = zf::mat(st, zf::res(st, zf::base(s125), zf::base(s117)));
  zf::S s133;
  {
    zf::Acc acc138(st);
    for (zf::Arcs it135(st, s134); it135.next();) {
      rt.tick();
      const zf::Label h136 = it135.label;
      const zf::S t137 = it135.target;
      const zf::S s140 = r8(rt, t137);
      const zf::S r139 = s140;
      acc138.add(r139);
    }
    s133 = acc138.done();
  }
  const zf::S s141 = st.unwrap(b1, K[6]);
  res100 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::uni(zf::base(s101), zf::base(s133)), zf::base(s106)), zf::base(s141)), a0));
  rt.keep(k99, res100);
  return res100;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k142(-6);
  k142.add(a0);
  k142.add(b0);
  k142.add(b1);
  zf::S res143;
  if (rt.look(k142, res143)) return res143;
  const zf::S s145 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p151 = zf::Path::cat(a0, K[0]);
  zf::S s144;
  {
    zf::Acc acc149(st);
    for (zf::Arcs it146(st, s145); it146.next();) {
      rt.tick();
      const zf::Label h147 = it146.label;
      const zf::S t148 = it146.target;
      const zf::S s152 = r9(rt, p151, t148, b1);
      const zf::S r150 = s152;
      acc149.add(r150);
    }
    s144 = acc149.done();
  }
  const zf::S s154 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p160 = zf::Path::cat(a0, K[2]);
  zf::S s153;
  {
    zf::Acc acc158(st);
    for (zf::Arcs it155(st, s154); it155.next();) {
      rt.tick();
      const zf::Label h156 = it155.label;
      const zf::S t157 = it155.target;
      const zf::S s161 = r10(rt, p160, t157, b1);
      const zf::S r159 = s161;
      acc158.add(r159);
    }
    s153 = acc158.done();
  }
  res143 = zf::mat(st, zf::uni(zf::base(s144), zf::base(s153)));
  rt.keep(k142, res143);
  return res143;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k162(-7);
  k162.add(a0);
  k162.add(b0);
  k162.add(b1);
  zf::S res163;
  if (rt.look(k162, res163)) return res163;
  const zf::S s165 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p171 = zf::Path::cat(a0, K[0]);
  zf::S s164;
  {
    zf::Acc acc169(st);
    for (zf::Arcs it166(st, s165); it166.next();) {
      rt.tick();
      const zf::Label h167 = it166.label;
      const zf::S t168 = it166.target;
      const zf::S s172 = r9(rt, p171, t168, b1);
      const zf::S r170 = s172;
      acc169.add(r170);
    }
    s164 = acc169.done();
  }
  const zf::S s174 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p180 = zf::Path::cat(a0, K[2]);
  zf::S s173;
  {
    zf::Acc acc178(st);
    for (zf::Arcs it175(st, s174); it175.next();) {
      rt.tick();
      const zf::Label h176 = it175.label;
      const zf::S t177 = it175.target;
      const zf::S s181 = r4(rt, p180, t177, b1);
      const zf::S r179 = s181;
      acc178.add(r179);
    }
    s173 = acc178.done();
  }
  res163 = zf::mat(st, zf::uni(zf::base(s164), zf::base(s173)));
  rt.keep(k162, res163);
  return res163;
}
static zf::S r7(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k182(-8);
  k182.add(b0);
  zf::S res183;
  if (rt.look(k182, res183)) return res183;
  const zf::S s185 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s184;
  {
    zf::Acc acc189(st);
    for (zf::Arcs it186(st, s185); it186.next();) {
      rt.tick();
      const zf::Label h187 = it186.label;
      const zf::S t188 = it186.target;
      const zf::S s191 = r11(rt, t188);
      const zf::S r190 = s191;
      acc189.add(r190);
    }
    s184 = acc189.done();
  }
  const zf::S s193 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s192;
  {
    zf::Acc acc197(st);
    for (zf::Arcs it194(st, s193); it194.next();) {
      rt.tick();
      const zf::Label h195 = it194.label;
      const zf::S t196 = it194.target;
      const zf::S s199 = r12(rt, t196);
      const zf::S r198 = s199;
      acc197.add(r198);
    }
    s192 = acc197.done();
  }
  res183 = zf::mat(st, zf::uni(zf::base(s184), zf::base(s192)));
  rt.keep(k182, res183);
  return res183;
}
static zf::S r8(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k200(-9);
  k200.add(b0);
  zf::S res201;
  if (rt.look(k200, res201)) return res201;
  const zf::S s203 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s202;
  {
    zf::Acc acc207(st);
    for (zf::Arcs it204(st, s203); it204.next();) {
      rt.tick();
      const zf::Label h205 = it204.label;
      const zf::S t206 = it204.target;
      const zf::S s209 = r11(rt, t206);
      const zf::S r208 = s209;
      acc207.add(r208);
    }
    s202 = acc207.done();
  }
  const zf::S s211 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s210;
  {
    zf::Acc acc215(st);
    for (zf::Arcs it212(st, s211); it212.next();) {
      rt.tick();
      const zf::Label h213 = it212.label;
      const zf::S t214 = it212.target;
      const zf::S r216 = t214;
      acc215.add(r216);
    }
    s210 = acc215.done();
  }
  res201 = zf::mat(st, zf::uni(zf::base(s202), zf::base(s210)));
  rt.keep(k200, res201);
  return res201;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k217(-10);
  k217.add(a0);
  k217.add(b0);
  k217.add(b1);
  zf::S res218;
  if (rt.look(k217, res218)) return res218;
  const zf::S s220 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p226 = zf::Path::cat(a0, K[0]);
  zf::S s219;
  {
    zf::Acc acc224(st);
    for (zf::Arcs it221(st, s220); it221.next();) {
      rt.tick();
      const zf::Label h222 = it221.label;
      const zf::S t223 = it221.target;
      const zf::S s227 = r13(rt, p226, t223, b1);
      const zf::S r225 = s227;
      acc224.add(r225);
    }
    s219 = acc224.done();
  }
  const zf::S s229 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p235 = zf::Path::cat(a0, K[2]);
  zf::S s228;
  {
    zf::Acc acc233(st);
    for (zf::Arcs it230(st, s229); it230.next();) {
      rt.tick();
      const zf::Label h231 = it230.label;
      const zf::S t232 = it230.target;
      const zf::S s236 = r14(rt, p235, t232, b1);
      const zf::S r234 = s236;
      acc233.add(r234);
    }
    s228 = acc233.done();
  }
  res218 = zf::mat(st, zf::uni(zf::base(s219), zf::base(s228)));
  rt.keep(k217, res218);
  return res218;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k237(-11);
  k237.add(a0);
  k237.add(b0);
  k237.add(b1);
  zf::S res238;
  if (rt.look(k237, res238)) return res238;
  const zf::S s240 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  const zf::Path p246 = zf::Path::cat(a0, K[0]);
  zf::S s239;
  {
    zf::Acc acc244(st);
    for (zf::Arcs it241(st, s240); it241.next();) {
      rt.tick();
      const zf::Label h242 = it241.label;
      const zf::S t243 = it241.target;
      const zf::S s247 = r13(rt, p246, t243, b1);
      const zf::S r245 = s247;
      acc244.add(r245);
    }
    s239 = acc244.done();
  }
  const zf::S s249 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p255 = zf::Path::cat(a0, K[2]);
  zf::S s248;
  {
    zf::Acc acc253(st);
    for (zf::Arcs it250(st, s249); it250.next();) {
      rt.tick();
      const zf::Label h251 = it250.label;
      const zf::S t252 = it250.target;
      const zf::S s256 = r4(rt, p255, t252, b1);
      const zf::S r254 = s256;
      acc253.add(r254);
    }
    s248 = acc253.done();
  }
  res238 = zf::mat(st, zf::uni(zf::base(s239), zf::base(s248)));
  rt.keep(k237, res238);
  return res238;
}
static zf::S r11(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k257(-12);
  k257.add(b0);
  zf::S res258;
  if (rt.look(k257, res258)) return res258;
  const zf::S s260 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s259;
  {
    zf::Acc acc264(st);
    for (zf::Arcs it261(st, s260); it261.next();) {
      rt.tick();
      const zf::Label h262 = it261.label;
      const zf::S t263 = it261.target;
      const zf::S s266 = r15(rt, t263);
      const zf::S r265 = s266;
      acc264.add(r265);
    }
    s259 = acc264.done();
  }
  const zf::S s268 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s267;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, s268); it269.next();) {
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::S s274 = r16(rt, t271);
      const zf::S r273 = s274;
      acc272.add(r273);
    }
    s267 = acc272.done();
  }
  res258 = zf::mat(st, zf::uni(zf::base(s259), zf::base(s267)));
  rt.keep(k257, res258);
  return res258;
}
static zf::S r12(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k275(-13);
  k275.add(b0);
  zf::S res276;
  if (rt.look(k275, res276)) return res276;
  const zf::S s278 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s277;
  {
    zf::Acc acc282(st);
    for (zf::Arcs it279(st, s278); it279.next();) {
      rt.tick();
      const zf::Label h280 = it279.label;
      const zf::S t281 = it279.target;
      const zf::S s284 = r15(rt, t281);
      const zf::S r283 = s284;
      acc282.add(r283);
    }
    s277 = acc282.done();
  }
  const zf::S s286 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s285;
  {
    zf::Acc acc290(st);
    for (zf::Arcs it287(st, s286); it287.next();) {
      rt.tick();
      const zf::Label h288 = it287.label;
      const zf::S t289 = it287.target;
      const zf::S r291 = t289;
      acc290.add(r291);
    }
    s285 = acc290.done();
  }
  res276 = zf::mat(st, zf::uni(zf::base(s277), zf::base(s285)));
  rt.keep(k275, res276);
  return res276;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k292(-14);
  k292.add(a0);
  k292.add(b0);
  k292.add(b1);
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
      const zf::S s302 = r17(rt, p301, t298, b1);
      const zf::S r300 = s302;
      acc299.add(r300);
    }
    s294 = acc299.done();
  }
  res293 = s294;
  rt.keep(k292, res293);
  return res293;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k303(-15);
  k303.add(a0);
  k303.add(b0);
  k303.add(b1);
  zf::S res304;
  if (rt.look(k303, res304)) return res304;
  const zf::S s306 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p312 = zf::Path::cat(a0, K[2]);
  zf::S s305;
  {
    zf::Acc acc310(st);
    for (zf::Arcs it307(st, s306); it307.next();) {
      rt.tick();
      const zf::Label h308 = it307.label;
      const zf::S t309 = it307.target;
      const zf::S s313 = r4(rt, p312, t309, b1);
      const zf::S r311 = s313;
      acc310.add(r311);
    }
    s305 = acc310.done();
  }
  res304 = s305;
  rt.keep(k303, res304);
  return res304;
}
static zf::S r15(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k314(-16);
  k314.add(b0);
  zf::S res315;
  if (rt.look(k314, res315)) return res315;
  const zf::S s317 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s316;
  {
    zf::Acc acc321(st);
    for (zf::Arcs it318(st, s317); it318.next();) {
      rt.tick();
      const zf::Label h319 = it318.label;
      const zf::S t320 = it318.target;
      const zf::S s323 = r18(rt, t320);
      const zf::S r322 = s323;
      acc321.add(r322);
    }
    s316 = acc321.done();
  }
  const zf::S s325 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s324;
  {
    zf::Acc acc329(st);
    for (zf::Arcs it326(st, s325); it326.next();) {
      rt.tick();
      const zf::Label h327 = it326.label;
      const zf::S t328 = it326.target;
      const zf::S s331 = r19(rt, t328);
      const zf::S r330 = s331;
      acc329.add(r330);
    }
    s324 = acc329.done();
  }
  res315 = zf::mat(st, zf::uni(zf::base(s316), zf::base(s324)));
  rt.keep(k314, res315);
  return res315;
}
static zf::S r16(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k332(-17);
  k332.add(b0);
  zf::S res333;
  if (rt.look(k332, res333)) return res333;
  const zf::S s335 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s334;
  {
    zf::Acc acc339(st);
    for (zf::Arcs it336(st, s335); it336.next();) {
      rt.tick();
      const zf::Label h337 = it336.label;
      const zf::S t338 = it336.target;
      const zf::S s341 = r18(rt, t338);
      const zf::S r340 = s341;
      acc339.add(r340);
    }
    s334 = acc339.done();
  }
  const zf::S s343 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s342;
  {
    zf::Acc acc347(st);
    for (zf::Arcs it344(st, s343); it344.next();) {
      rt.tick();
      const zf::Label h345 = it344.label;
      const zf::S t346 = it344.target;
      const zf::S r348 = t346;
      acc347.add(r348);
    }
    s342 = acc347.done();
  }
  res333 = zf::mat(st, zf::uni(zf::base(s334), zf::base(s342)));
  rt.keep(k332, res333);
  return res333;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k349(-18);
  k349.add(a0);
  k349.add(b0);
  k349.add(b1);
  zf::S res350;
  if (rt.look(k349, res350)) return res350;
  const zf::S s352 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p358 = zf::Path::cat(a0, K[2]);
  zf::S s351;
  {
    zf::Acc acc356(st);
    for (zf::Arcs it353(st, s352); it353.next();) {
      rt.tick();
      const zf::Label h354 = it353.label;
      const zf::S t355 = it353.target;
      const zf::S s359 = r4(rt, p358, t355, b1);
      const zf::S r357 = s359;
      acc356.add(r357);
    }
    s351 = acc356.done();
  }
  res350 = s351;
  rt.keep(k349, res350);
  return res350;
}
static zf::S r18(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k360(-19);
  k360.add(b0);
  zf::S res361;
  if (rt.look(k360, res361)) return res361;
  const zf::S s363 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s362;
  {
    zf::Acc acc367(st);
    for (zf::Arcs it364(st, s363); it364.next();) {
      rt.tick();
      const zf::Label h365 = it364.label;
      const zf::S t366 = it364.target;
      const zf::S s369 = r20(rt, t366);
      const zf::S r368 = s369;
      acc367.add(r368);
    }
    s362 = acc367.done();
  }
  const zf::S s371 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s370;
  {
    zf::Acc acc375(st);
    for (zf::Arcs it372(st, s371); it372.next();) {
      rt.tick();
      const zf::Label h373 = it372.label;
      const zf::S t374 = it372.target;
      const zf::S s377 = r21(rt, t374);
      const zf::S r376 = s377;
      acc375.add(r376);
    }
    s370 = acc375.done();
  }
  res361 = zf::mat(st, zf::uni(zf::base(s362), zf::base(s370)));
  rt.keep(k360, res361);
  return res361;
}
static zf::S r19(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k378(-20);
  k378.add(b0);
  zf::S res379;
  if (rt.look(k378, res379)) return res379;
  const zf::S s381 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[0])));
  zf::S s380;
  {
    zf::Acc acc385(st);
    for (zf::Arcs it382(st, s381); it382.next();) {
      rt.tick();
      const zf::Label h383 = it382.label;
      const zf::S t384 = it382.target;
      const zf::S s387 = r20(rt, t384);
      const zf::S r386 = s387;
      acc385.add(r386);
    }
    s380 = acc385.done();
  }
  const zf::S s389 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s388;
  {
    zf::Acc acc393(st);
    for (zf::Arcs it390(st, s389); it390.next();) {
      rt.tick();
      const zf::Label h391 = it390.label;
      const zf::S t392 = it390.target;
      const zf::S r394 = t392;
      acc393.add(r394);
    }
    s388 = acc393.done();
  }
  res379 = zf::mat(st, zf::uni(zf::base(s380), zf::base(s388)));
  rt.keep(k378, res379);
  return res379;
}
static zf::S r20(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k395(-21);
  k395.add(b0);
  zf::S res396;
  if (rt.look(k395, res396)) return res396;
  const zf::S s398 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s397;
  {
    zf::Acc acc402(st);
    for (zf::Arcs it399(st, s398); it399.next();) {
      rt.tick();
      const zf::Label h400 = it399.label;
      const zf::S t401 = it399.target;
      const zf::S s404 = r22(rt, t401);
      const zf::S r403 = s404;
      acc402.add(r403);
    }
    s397 = acc402.done();
  }
  res396 = s397;
  rt.keep(k395, res396);
  return res396;
}
static zf::S r21(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k405(-22);
  k405.add(b0);
  zf::S res406;
  if (rt.look(k405, res406)) return res406;
  const zf::S s408 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s407;
  {
    zf::Acc acc412(st);
    for (zf::Arcs it409(st, s408); it409.next();) {
      rt.tick();
      const zf::Label h410 = it409.label;
      const zf::S t411 = it409.target;
      const zf::S r413 = t411;
      acc412.add(r413);
    }
    s407 = acc412.done();
  }
  res406 = s407;
  rt.keep(k405, res406);
  return res406;
}
static zf::S r22(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k414(-23);
  k414.add(b0);
  zf::S res415;
  if (rt.look(k414, res415)) return res415;
  const zf::S s417 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s416;
  {
    zf::Acc acc421(st);
    for (zf::Arcs it418(st, s417); it418.next();) {
      rt.tick();
      const zf::Label h419 = it418.label;
      const zf::S t420 = it418.target;
      const zf::S r422 = t420;
      acc421.add(r422);
    }
    s416 = acc421.done();
  }
  res415 = s416;
  rt.keep(k414, res415);
  return res415;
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
  const zf::S s11 = zf::mat(st, zf::res(st, zf::base(M[0]), zf::single(st, K[2])));
  const zf::Path p17 = zf::Path::cat(K[1], K[2]);
  zf::S s10;
  {
    zf::Acc acc15(st);
    for (zf::Arcs it12(st, s11); it12.next();) {
      rt.tick();
      const zf::Label h13 = it12.label;
      const zf::S t14 = it12.target;
      const zf::S s18 = r1(rt, p17, t14, M[1]);
      const zf::S r16 = s18;
      acc15.add(r16);
    }
    s10 = acc15.done();
  }
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s1), zf::base(s10)), K[3]));
}
}

static const zf::Program programs[] = {
  {"17af514d00b5471b4de5", &p0::run, 7, 0, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
