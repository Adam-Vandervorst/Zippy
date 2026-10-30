// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 1e0b60400acf1077bb1c
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(b0);
  k2.add(b1);
  k2.add(b2);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  const zf::S s4 = r1(rt, K[0], b2, b0);
  const zf::S s5 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s6 = r2s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s5))), s5);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s6)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k7(-2);
  k7.add(a0);
  k7.add(b0);
  k7.add(b1);
  zf::S res8;
  if (rt.look(k7, res8)) return res8;
  const zf::S s10 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  const zf::Path p58 = zf::Path::cat(a0, K[1]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      zf::S s16;
      zf::Key k66(-906132502);
      k66.add(74022539);
      k66.add(t13);
      k66.add(p58);
      k66.add(b1);
      if (!rt.look(k66, s16)) {
        zf::Acc acc20(st);
        for (zf::Arcs it17(st, t13); it17.next();) {
          rt.tick();
          const zf::Label h18 = it17.label;
          const zf::S t19 = it17.target;
          zf::S s22;
          zf::Key k65(1688819147);
          k65.add(-575040691);
          k65.add(t19);
          k65.add(p58);
          k65.add(b1);
          if (!rt.look(k65, s22)) {
            zf::Acc acc26(st);
            for (zf::Arcs it23(st, t19); it23.next();) {
              rt.tick();
              const zf::Label h24 = it23.label;
              const zf::S t25 = it23.target;
              zf::S s28;
              zf::Key k64(-2067131969);
              k64.add(968280308);
              k64.add(t25);
              k64.add(p58);
              k64.add(b1);
              if (!rt.look(k64, s28)) {
                zf::Acc acc32(st);
                for (zf::Arcs it29(st, t25); it29.next();) {
                  rt.tick();
                  const zf::Label h30 = it29.label;
                  const zf::S t31 = it29.target;
                  zf::S s34;
                  zf::Key k63(-1021494574);
                  k63.add(338885569);
                  k63.add(t31);
                  k63.add(p58);
                  k63.add(b1);
                  if (!rt.look(k63, s34)) {
                    zf::Acc acc38(st);
                    for (zf::Arcs it35(st, t31); it35.next();) {
                      rt.tick();
                      const zf::Label h36 = it35.label;
                      const zf::S t37 = it35.target;
                      zf::S s40;
                      zf::Key k62(159259169);
                      k62.add(1485558164);
                      k62.add(t37);
                      k62.add(p58);
                      k62.add(b1);
                      if (!rt.look(k62, s40)) {
                        zf::Acc acc44(st);
                        for (zf::Arcs it41(st, t37); it41.next();) {
                          rt.tick();
                          const zf::Label h42 = it41.label;
                          const zf::S t43 = it41.target;
                          zf::S s46;
                          zf::Key k61(-617444819);
                          k61.add(-1967867699);
                          k61.add(t43);
                          k61.add(p58);
                          k61.add(b1);
                          if (!rt.look(k61, s46)) {
                            zf::Acc acc50(st);
                            for (zf::Arcs it47(st, t43); it47.next();) {
                              rt.tick();
                              const zf::Label h48 = it47.label;
                              const zf::S t49 = it47.target;
                              zf::S s52;
                              zf::Key k60(1447965954);
                              k60.add(-574527412);
                              k60.add(t49);
                              k60.add(p58);
                              k60.add(b1);
                              if (!rt.look(k60, s52)) {
                                zf::Acc acc56(st);
                                for (zf::Arcs it53(st, t49); it53.next();) {
                                  rt.tick();
                                  const zf::Label h54 = it53.label;
                                  const zf::S t55 = it53.target;
                                  const zf::S s59 = r3(rt, p58, t55, b1);
                                  const zf::S r57 = s59;
                                  acc56.add(r57);
                                }
                                s52 = acc56.done();
                                rt.keep(k60, s52);
                              }
                              const zf::S r51 = s52;
                              acc50.add(r51);
                            }
                            s46 = acc50.done();
                            rt.keep(k61, s46);
                          }
                          const zf::S r45 = s46;
                          acc44.add(r45);
                        }
                        s40 = acc44.done();
                        rt.keep(k62, s40);
                      }
                      const zf::S r39 = s40;
                      acc38.add(r39);
                    }
                    s34 = acc38.done();
                    rt.keep(k63, s34);
                  }
                  const zf::S r33 = s34;
                  acc32.add(r33);
                }
                s28 = acc32.done();
                rt.keep(k64, s28);
              }
              const zf::S r27 = s28;
              acc26.add(r27);
            }
            s22 = acc26.done();
            rt.keep(k65, s22);
          }
          const zf::S r21 = s22;
          acc20.add(r21);
        }
        s16 = acc20.done();
        rt.keep(k66, s16);
      }
      const zf::S r15 = s16;
      acc14.add(r15);
    }
    s9 = acc14.done();
  }
  const zf::S s68 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s67;
  {
    zf::Acc acc72(st);
    for (zf::Arcs it69(st, s68); it69.next();) {
      rt.tick();
      const zf::Label h70 = it69.label;
      const zf::S t71 = it69.target;
      const zf::Path hp116 = zf::Path::one(h70);
      zf::S s74;
      zf::Key k139(-103675115);
      k139.add(1800622008);
      k139.add(t71);
      k139.add(hp116);
      k139.add(a0);
      k139.add(b1);
      if (!rt.look(k139, s74)) {
        zf::Acc acc78(st);
        for (zf::Arcs it75(st, t71); it75.next();) {
          rt.tick();
          const zf::Label h76 = it75.label;
          const zf::S t77 = it75.target;
          const zf::Path hp117 = zf::Path::one(h76);
          const zf::Path p118 = zf::Path::cat(hp116, hp117);
          zf::S s80;
          zf::Key k138(1871249141);
          k138.add(485831565);
          k138.add(t77);
          k138.add(p118);
          k138.add(a0);
          k138.add(b1);
          if (!rt.look(k138, s80)) {
            zf::Acc acc84(st);
            for (zf::Arcs it81(st, t77); it81.next();) {
              rt.tick();
              const zf::Label h82 = it81.label;
              const zf::S t83 = it81.target;
              const zf::Path hp119 = zf::Path::one(h82);
              const zf::Path p120 = zf::Path::cat(p118, hp119);
              zf::S s86;
              zf::Key k137(163901369);
              k137.add(1027987580);
              k137.add(t83);
              k137.add(p120);
              k137.add(a0);
              k137.add(b1);
              if (!rt.look(k137, s86)) {
                zf::Acc acc90(st);
                for (zf::Arcs it87(st, t83); it87.next();) {
                  rt.tick();
                  const zf::Label h88 = it87.label;
                  const zf::S t89 = it87.target;
                  const zf::Path hp121 = zf::Path::one(h88);
                  const zf::Path p122 = zf::Path::cat(p120, hp121);
                  zf::S s92;
                  zf::Key k136(1960059979);
                  k136.add(703951239);
                  k136.add(t89);
                  k136.add(p122);
                  k136.add(a0);
                  k136.add(b1);
                  if (!rt.look(k136, s92)) {
                    zf::Acc acc96(st);
                    for (zf::Arcs it93(st, t89); it93.next();) {
                      rt.tick();
                      const zf::Label h94 = it93.label;
                      const zf::S t95 = it93.target;
                      const zf::Path hp123 = zf::Path::one(h94);
                      const zf::Path p124 = zf::Path::cat(p122, hp123);
                      zf::S s98;
                      zf::Key k135(1901385479);
                      k135.add(1506216354);
                      k135.add(t95);
                      k135.add(p124);
                      k135.add(a0);
                      k135.add(b1);
                      if (!rt.look(k135, s98)) {
                        zf::Acc acc102(st);
                        for (zf::Arcs it99(st, t95); it99.next();) {
                          rt.tick();
                          const zf::Label h100 = it99.label;
                          const zf::S t101 = it99.target;
                          const zf::Path hp125 = zf::Path::one(h100);
                          const zf::Path p126 = zf::Path::cat(p124, hp125);
                          zf::S s104;
                          zf::Key k134(-1819203928);
                          k134.add(1039719824);
                          k134.add(t101);
                          k134.add(p126);
                          k134.add(a0);
                          k134.add(b1);
                          if (!rt.look(k134, s104)) {
                            zf::Acc acc108(st);
                            for (zf::Arcs it105(st, t101); it105.next();) {
                              rt.tick();
                              const zf::Label h106 = it105.label;
                              const zf::S t107 = it105.target;
                              const zf::Path hp127 = zf::Path::one(h106);
                              const zf::Path p128 = zf::Path::cat(p126, hp127);
                              zf::S s110;
                              zf::Key k133(-825271685);
                              k133.add(1594992884);
                              k133.add(t107);
                              k133.add(p128);
                              k133.add(a0);
                              k133.add(b1);
                              if (!rt.look(k133, s110)) {
                                zf::Acc acc114(st);
                                for (zf::Arcs it111(st, t107); it111.next();) {
                                  rt.tick();
                                  const zf::Label h112 = it111.label;
                                  const zf::S t113 = it111.target;
                                  const zf::Path hp129 = zf::Path::one(h112);
                                  const zf::Path p130 = zf::Path::cat(p128, hp129);
                                  const zf::Path p131 = zf::Path::cat(a0, p130);
                                  const zf::S s132 = r1(rt, p131, t113, b1);
                                  const zf::S r115 = s132;
                                  acc114.add(r115);
                                }
                                s110 = acc114.done();
                                rt.keep(k133, s110);
                              }
                              const zf::S r109 = s110;
                              acc108.add(r109);
                            }
                            s104 = acc108.done();
                            rt.keep(k134, s104);
                          }
                          const zf::S r103 = s104;
                          acc102.add(r103);
                        }
                        s98 = acc102.done();
                        rt.keep(k135, s98);
                      }
                      const zf::S r97 = s98;
                      acc96.add(r97);
                    }
                    s92 = acc96.done();
                    rt.keep(k136, s92);
                  }
                  const zf::S r91 = s92;
                  acc90.add(r91);
                }
                s86 = acc90.done();
                rt.keep(k137, s86);
              }
              const zf::S r85 = s86;
              acc84.add(r85);
            }
            s80 = acc84.done();
            rt.keep(k138, s80);
          }
          const zf::S r79 = s80;
          acc78.add(r79);
        }
        s74 = acc78.done();
        rt.keep(k139, s74);
      }
      const zf::S r73 = s74;
      acc72.add(r73);
    }
    s67 = acc72.done();
  }
  res8 = zf::mat(st, zf::uni(zf::base(s9), zf::base(s67)));
  rt.keep(k7, res8);
  return res8;
}
static zf::S r2s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k140(-3);
  k140.add(b0);
  k140.add(b1);
  k140.add(b2);
  zf::S res141;
  if (rt.look(k140, res141)) return res141;
  bool same142 = true;
  if (same142) {
    const zf::S s143 = r1(rt, K[0], b2, b0);
    same142 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s143), zf::base(b1)))) == b1;
  }
  if (same142) {
    const zf::S s144 = r1(rt, K[0], b2, b0);
    same142 = zf::mat(st, zf::sub(zf::base(s144), zf::base(b1))) == b2;
  }
  if (same142) {
    res141 = b1;
  } else {
    res141 = r0(rt, b0, b1, b2);
  }
  rt.keep(k140, res141);
  return res141;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k145(-4);
  k145.add(a0);
  k145.add(b0);
  k145.add(b1);
  zf::S res146;
  if (rt.look(k145, res146)) return res146;
  const zf::S s147 = r4(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(b0))));
  res146 = zf::mat(st, zf::wrap(zf::base(s147), a0));
  rt.keep(k145, res146);
  return res146;
}
static zf::S r4(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k148(-5);
  k148.add(b0);
  zf::S res149;
  if (rt.look(k148, res149)) return res149;
  const zf::S s151 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[1])));
  zf::S s150;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, s151); it152.next();) {
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      zf::S s157;
      zf::Key k205(-918641153);
      k205.add(-1372333699);
      k205.add(t154);
      if (!rt.look(k205, s157)) {
        zf::Acc acc161(st);
        for (zf::Arcs it158(st, t154); it158.next();) {
          rt.tick();
          const zf::Label h159 = it158.label;
          const zf::S t160 = it158.target;
          zf::S s163;
          zf::Key k204(1029552907);
          k204.add(725375298);
          k204.add(t160);
          if (!rt.look(k204, s163)) {
            zf::Acc acc167(st);
            for (zf::Arcs it164(st, t160); it164.next();) {
              rt.tick();
              const zf::Label h165 = it164.label;
              const zf::S t166 = it164.target;
              zf::S s169;
              zf::Key k203(1451795745);
              k203.add(1810330729);
              k203.add(t166);
              if (!rt.look(k203, s169)) {
                zf::Acc acc173(st);
                for (zf::Arcs it170(st, t166); it170.next();) {
                  rt.tick();
                  const zf::Label h171 = it170.label;
                  const zf::S t172 = it170.target;
                  zf::S s175;
                  zf::Key k202(1187363018);
                  k202.add(1185266066);
                  k202.add(t172);
                  if (!rt.look(k202, s175)) {
                    zf::Acc acc179(st);
                    for (zf::Arcs it176(st, t172); it176.next();) {
                      rt.tick();
                      const zf::Label h177 = it176.label;
                      const zf::S t178 = it176.target;
                      zf::S s181;
                      zf::Key k201(-158866447);
                      k201.add(-1991392035);
                      k201.add(t178);
                      if (!rt.look(k201, s181)) {
                        zf::Acc acc185(st);
                        for (zf::Arcs it182(st, t178); it182.next();) {
                          rt.tick();
                          const zf::Label h183 = it182.label;
                          const zf::S t184 = it182.target;
                          zf::S s187;
                          zf::Key k200(-1499010648);
                          k200.add(-1850916886);
                          k200.add(t184);
                          if (!rt.look(k200, s187)) {
                            zf::Acc acc191(st);
                            for (zf::Arcs it188(st, t184); it188.next();) {
                              rt.tick();
                              const zf::Label h189 = it188.label;
                              const zf::S t190 = it188.target;
                              zf::S s193;
                              zf::Key k199(865583456);
                              k199.add(-238634460);
                              k199.add(t190);
                              if (!rt.look(k199, s193)) {
                                zf::Acc acc197(st);
                                for (zf::Arcs it194(st, t190); it194.next();) {
                                  rt.tick();
                                  const zf::Label h195 = it194.label;
                                  const zf::S t196 = it194.target;
                                  const zf::S r198 = t196;
                                  acc197.add(r198);
                                }
                                s193 = acc197.done();
                                rt.keep(k199, s193);
                              }
                              const zf::S r192 = s193;
                              acc191.add(r192);
                            }
                            s187 = acc191.done();
                            rt.keep(k200, s187);
                          }
                          const zf::S r186 = s187;
                          acc185.add(r186);
                        }
                        s181 = acc185.done();
                        rt.keep(k201, s181);
                      }
                      const zf::S r180 = s181;
                      acc179.add(r180);
                    }
                    s175 = acc179.done();
                    rt.keep(k202, s175);
                  }
                  const zf::S r174 = s175;
                  acc173.add(r174);
                }
                s169 = acc173.done();
                rt.keep(k203, s169);
              }
              const zf::S r168 = s169;
              acc167.add(r168);
            }
            s163 = acc167.done();
            rt.keep(k204, s163);
          }
          const zf::S r162 = s163;
          acc161.add(r162);
        }
        s157 = acc161.done();
        rt.keep(k205, s157);
      }
      const zf::S r156 = s157;
      acc155.add(r156);
    }
    s150 = acc155.done();
  }
  const zf::S s207 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s206;
  {
    zf::Acc acc211(st);
    for (zf::Arcs it208(st, s207); it208.next();) {
      rt.tick();
      const zf::Label h209 = it208.label;
      const zf::S t210 = it208.target;
      zf::S s213;
      zf::Key k262(-1738530198);
      k262.add(-1434220611);
      k262.add(t210);
      if (!rt.look(k262, s213)) {
        zf::Acc acc217(st);
        for (zf::Arcs it214(st, t210); it214.next();) {
          rt.tick();
          const zf::Label h215 = it214.label;
          const zf::S t216 = it214.target;
          zf::S s219;
          zf::Key k261(-1714370765);
          k261.add(1580306618);
          k261.add(t216);
          if (!rt.look(k261, s219)) {
            zf::Acc acc223(st);
            for (zf::Arcs it220(st, t216); it220.next();) {
              rt.tick();
              const zf::Label h221 = it220.label;
              const zf::S t222 = it220.target;
              zf::S s225;
              zf::Key k260(-893537297);
              k260.add(899046973);
              k260.add(t222);
              if (!rt.look(k260, s225)) {
                zf::Acc acc229(st);
                for (zf::Arcs it226(st, t222); it226.next();) {
                  rt.tick();
                  const zf::Label h227 = it226.label;
                  const zf::S t228 = it226.target;
                  zf::S s231;
                  zf::Key k259(1431067570);
                  k259.add(1101970086);
                  k259.add(t228);
                  if (!rt.look(k259, s231)) {
                    zf::Acc acc235(st);
                    for (zf::Arcs it232(st, t228); it232.next();) {
                      rt.tick();
                      const zf::Label h233 = it232.label;
                      const zf::S t234 = it232.target;
                      zf::S s237;
                      zf::Key k258(461760905);
                      k258.add(749836501);
                      k258.add(t234);
                      if (!rt.look(k258, s237)) {
                        zf::Acc acc241(st);
                        for (zf::Arcs it238(st, t234); it238.next();) {
                          rt.tick();
                          const zf::Label h239 = it238.label;
                          const zf::S t240 = it238.target;
                          zf::S s243;
                          zf::Key k257(2075636836);
                          k257.add(-639142870);
                          k257.add(t240);
                          if (!rt.look(k257, s243)) {
                            zf::Acc acc247(st);
                            for (zf::Arcs it244(st, t240); it244.next();) {
                              rt.tick();
                              const zf::Label h245 = it244.label;
                              const zf::S t246 = it244.target;
                              zf::S s249;
                              zf::Key k256(-1386467652);
                              k256.add(2025689221);
                              k256.add(t246);
                              if (!rt.look(k256, s249)) {
                                zf::Acc acc253(st);
                                for (zf::Arcs it250(st, t246); it250.next();) {
                                  rt.tick();
                                  const zf::Label h251 = it250.label;
                                  const zf::S t252 = it250.target;
                                  const zf::S s255 = r4(rt, t252);
                                  const zf::S r254 = s255;
                                  acc253.add(r254);
                                }
                                s249 = acc253.done();
                                rt.keep(k256, s249);
                              }
                              const zf::S r248 = s249;
                              acc247.add(r248);
                            }
                            s243 = acc247.done();
                            rt.keep(k257, s243);
                          }
                          const zf::S r242 = s243;
                          acc241.add(r242);
                        }
                        s237 = acc241.done();
                        rt.keep(k258, s237);
                      }
                      const zf::S r236 = s237;
                      acc235.add(r236);
                    }
                    s231 = acc235.done();
                    rt.keep(k259, s231);
                  }
                  const zf::S r230 = s231;
                  acc229.add(r230);
                }
                s225 = acc229.done();
                rt.keep(k260, s225);
              }
              const zf::S r224 = s225;
              acc223.add(r224);
            }
            s219 = acc223.done();
            rt.keep(k261, s219);
          }
          const zf::S r218 = s219;
          acc217.add(r218);
        }
        s213 = acc217.done();
        rt.keep(k262, s213);
      }
      const zf::S r212 = s213;
      acc211.add(r212);
    }
    s206 = acc211.done();
  }
  res149 = zf::mat(st, zf::uni(zf::base(s150), zf::base(s206)));
  rt.keep(k148, res149);
  return res149;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"1e0b60400acf1077bb1c", &p0::run, 2, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
