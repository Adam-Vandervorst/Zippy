// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 2e43137b7e2fca6941a7
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.0.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[3] = "0.0.0.0.0.0.0.0"
//   K[4] = "0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[5] = "0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 16 paths
//   L[3] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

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
  const zf::Path p58 = zf::Path::cat(a0, K[3]);
  zf::S s9;
  {
    zf::Acc acc14(st);
    for (zf::Arcs it11(st, s10); it11.next();) {
      rt.tick();
      const zf::Label h12 = it11.label;
      const zf::S t13 = it11.target;
      zf::S s16;
      zf::Key k66(-935378301);
      k66.add(-387505536);
      k66.add(t13);
      k66.add(p58);
      if (!rt.look(k66, s16)) {
        zf::Acc acc20(st);
        for (zf::Arcs it17(st, t13); it17.next();) {
          rt.tick();
          const zf::Label h18 = it17.label;
          const zf::S t19 = it17.target;
          zf::S s22;
          zf::Key k65(1677894477);
          k65.add(-1053155635);
          k65.add(t19);
          k65.add(p58);
          if (!rt.look(k65, s22)) {
            zf::Acc acc26(st);
            for (zf::Arcs it23(st, t19); it23.next();) {
              rt.tick();
              const zf::Label h24 = it23.label;
              const zf::S t25 = it23.target;
              zf::S s28;
              zf::Key k64(-1522331208);
              k64.add(175268240);
              k64.add(t25);
              k64.add(p58);
              if (!rt.look(k64, s28)) {
                zf::Acc acc32(st);
                for (zf::Arcs it29(st, t25); it29.next();) {
                  rt.tick();
                  const zf::Label h30 = it29.label;
                  const zf::S t31 = it29.target;
                  zf::S s34;
                  zf::Key k63(-1640875258);
                  k63.add(649024041);
                  k63.add(t31);
                  k63.add(p58);
                  if (!rt.look(k63, s34)) {
                    zf::Acc acc38(st);
                    for (zf::Arcs it35(st, t31); it35.next();) {
                      rt.tick();
                      const zf::Label h36 = it35.label;
                      const zf::S t37 = it35.target;
                      zf::S s40;
                      zf::Key k62(-2014708607);
                      k62.add(1587000440);
                      k62.add(t37);
                      k62.add(p58);
                      if (!rt.look(k62, s40)) {
                        zf::Acc acc44(st);
                        for (zf::Arcs it41(st, t37); it41.next();) {
                          rt.tick();
                          const zf::Label h42 = it41.label;
                          const zf::S t43 = it41.target;
                          zf::S s46;
                          zf::Key k61(-1851948714);
                          k61.add(677021917);
                          k61.add(t43);
                          k61.add(p58);
                          if (!rt.look(k61, s46)) {
                            zf::Acc acc50(st);
                            for (zf::Arcs it47(st, t43); it47.next();) {
                              rt.tick();
                              const zf::Label h48 = it47.label;
                              const zf::S t49 = it47.target;
                              zf::S s52;
                              zf::Key k60(2099516617);
                              k60.add(-874066888);
                              k60.add(t49);
                              k60.add(p58);
                              if (!rt.look(k60, s52)) {
                                zf::Acc acc56(st);
                                for (zf::Arcs it53(st, t49); it53.next();) {
                                  rt.tick();
                                  const zf::Label h54 = it53.label;
                                  const zf::S t55 = it53.target;
                                  const zf::S s59 = r4(rt, p58, t55);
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
  const zf::S s68 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s67;
  {
    zf::Acc acc72(st);
    for (zf::Arcs it69(st, s68); it69.next();) {
      rt.tick();
      const zf::Label h70 = it69.label;
      const zf::S t71 = it69.target;
      const zf::Path hp116 = zf::Path::one(h70);
      zf::S s74;
      zf::Key k139(1980105352);
      k139.add(-1696832146);
      k139.add(t71);
      k139.add(hp116);
      k139.add(a0);
      if (!rt.look(k139, s74)) {
        zf::Acc acc78(st);
        for (zf::Arcs it75(st, t71); it75.next();) {
          rt.tick();
          const zf::Label h76 = it75.label;
          const zf::S t77 = it75.target;
          const zf::Path hp117 = zf::Path::one(h76);
          const zf::Path p118 = zf::Path::cat(hp116, hp117);
          zf::S s80;
          zf::Key k138(1399957223);
          k138.add(318014941);
          k138.add(t77);
          k138.add(p118);
          k138.add(a0);
          if (!rt.look(k138, s80)) {
            zf::Acc acc84(st);
            for (zf::Arcs it81(st, t77); it81.next();) {
              rt.tick();
              const zf::Label h82 = it81.label;
              const zf::S t83 = it81.target;
              const zf::Path hp119 = zf::Path::one(h82);
              const zf::Path p120 = zf::Path::cat(p118, hp119);
              zf::S s86;
              zf::Key k137(-685302183);
              k137.add(-484410758);
              k137.add(t83);
              k137.add(p120);
              k137.add(a0);
              if (!rt.look(k137, s86)) {
                zf::Acc acc90(st);
                for (zf::Arcs it87(st, t83); it87.next();) {
                  rt.tick();
                  const zf::Label h88 = it87.label;
                  const zf::S t89 = it87.target;
                  const zf::Path hp121 = zf::Path::one(h88);
                  const zf::Path p122 = zf::Path::cat(p120, hp121);
                  zf::S s92;
                  zf::Key k136(771606636);
                  k136.add(1799845183);
                  k136.add(t89);
                  k136.add(p122);
                  k136.add(a0);
                  if (!rt.look(k136, s92)) {
                    zf::Acc acc96(st);
                    for (zf::Arcs it93(st, t89); it93.next();) {
                      rt.tick();
                      const zf::Label h94 = it93.label;
                      const zf::S t95 = it93.target;
                      const zf::Path hp123 = zf::Path::one(h94);
                      const zf::Path p124 = zf::Path::cat(p122, hp123);
                      zf::S s98;
                      zf::Key k135(-821483433);
                      k135.add(-1149008507);
                      k135.add(t95);
                      k135.add(p124);
                      k135.add(a0);
                      if (!rt.look(k135, s98)) {
                        zf::Acc acc102(st);
                        for (zf::Arcs it99(st, t95); it99.next();) {
                          rt.tick();
                          const zf::Label h100 = it99.label;
                          const zf::S t101 = it99.target;
                          const zf::Path hp125 = zf::Path::one(h100);
                          const zf::Path p126 = zf::Path::cat(p124, hp125);
                          zf::S s104;
                          zf::Key k134(-1808880399);
                          k134.add(-1884436433);
                          k134.add(t101);
                          k134.add(p126);
                          k134.add(a0);
                          if (!rt.look(k134, s104)) {
                            zf::Acc acc108(st);
                            for (zf::Arcs it105(st, t101); it105.next();) {
                              rt.tick();
                              const zf::Label h106 = it105.label;
                              const zf::S t107 = it105.target;
                              const zf::Path hp127 = zf::Path::one(h106);
                              const zf::Path p128 = zf::Path::cat(p126, hp127);
                              zf::S s110;
                              zf::Key k133(-1186541288);
                              k133.add(-233988937);
                              k133.add(t107);
                              k133.add(p128);
                              k133.add(a0);
                              if (!rt.look(k133, s110)) {
                                zf::Acc acc114(st);
                                for (zf::Arcs it111(st, t107); it111.next();) {
                                  rt.tick();
                                  const zf::Label h112 = it111.label;
                                  const zf::S t113 = it111.target;
                                  const zf::Path hp129 = zf::Path::one(h112);
                                  const zf::Path p130 = zf::Path::cat(p128, hp129);
                                  const zf::Path p131 = zf::Path::cat(a0, p130);
                                  const zf::S s132 = r0(rt, p131, t113);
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
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k140(-2);
  k140.add(a0);
  k140.add(b0);
  zf::S res141;
  if (rt.look(k140, res141)) return res141;
  const zf::S s143 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p191 = zf::Path::cat(a0, K[3]);
  zf::S s142;
  {
    zf::Acc acc147(st);
    for (zf::Arcs it144(st, s143); it144.next();) {
      rt.tick();
      const zf::Label h145 = it144.label;
      const zf::S t146 = it144.target;
      zf::S s149;
      zf::Key k199(1480347219);
      k199.add(1246129599);
      k199.add(t146);
      k199.add(p191);
      if (!rt.look(k199, s149)) {
        zf::Acc acc153(st);
        for (zf::Arcs it150(st, t146); it150.next();) {
          rt.tick();
          const zf::Label h151 = it150.label;
          const zf::S t152 = it150.target;
          zf::S s155;
          zf::Key k198(1035566496);
          k198.add(-229601299);
          k198.add(t152);
          k198.add(p191);
          if (!rt.look(k198, s155)) {
            zf::Acc acc159(st);
            for (zf::Arcs it156(st, t152); it156.next();) {
              rt.tick();
              const zf::Label h157 = it156.label;
              const zf::S t158 = it156.target;
              zf::S s161;
              zf::Key k197(-1770076970);
              k197.add(-1577314039);
              k197.add(t158);
              k197.add(p191);
              if (!rt.look(k197, s161)) {
                zf::Acc acc165(st);
                for (zf::Arcs it162(st, t158); it162.next();) {
                  rt.tick();
                  const zf::Label h163 = it162.label;
                  const zf::S t164 = it162.target;
                  zf::S s167;
                  zf::Key k196(968880000);
                  k196.add(857026739);
                  k196.add(t164);
                  k196.add(p191);
                  if (!rt.look(k196, s167)) {
                    zf::Acc acc171(st);
                    for (zf::Arcs it168(st, t164); it168.next();) {
                      rt.tick();
                      const zf::Label h169 = it168.label;
                      const zf::S t170 = it168.target;
                      zf::S s173;
                      zf::Key k195(-531603563);
                      k195.add(641284363);
                      k195.add(t170);
                      k195.add(p191);
                      if (!rt.look(k195, s173)) {
                        zf::Acc acc177(st);
                        for (zf::Arcs it174(st, t170); it174.next();) {
                          rt.tick();
                          const zf::Label h175 = it174.label;
                          const zf::S t176 = it174.target;
                          zf::S s179;
                          zf::Key k194(-1064631249);
                          k194.add(437894833);
                          k194.add(t176);
                          k194.add(p191);
                          if (!rt.look(k194, s179)) {
                            zf::Acc acc183(st);
                            for (zf::Arcs it180(st, t176); it180.next();) {
                              rt.tick();
                              const zf::Label h181 = it180.label;
                              const zf::S t182 = it180.target;
                              zf::S s185;
                              zf::Key k193(1408716678);
                              k193.add(-2132948795);
                              k193.add(t182);
                              k193.add(p191);
                              if (!rt.look(k193, s185)) {
                                zf::Acc acc189(st);
                                for (zf::Arcs it186(st, t182); it186.next();) {
                                  rt.tick();
                                  const zf::Label h187 = it186.label;
                                  const zf::S t188 = it186.target;
                                  const zf::S s192 = r5(rt, p191, t188);
                                  const zf::S r190 = s192;
                                  acc189.add(r190);
                                }
                                s185 = acc189.done();
                                rt.keep(k193, s185);
                              }
                              const zf::S r184 = s185;
                              acc183.add(r184);
                            }
                            s179 = acc183.done();
                            rt.keep(k194, s179);
                          }
                          const zf::S r178 = s179;
                          acc177.add(r178);
                        }
                        s173 = acc177.done();
                        rt.keep(k195, s173);
                      }
                      const zf::S r172 = s173;
                      acc171.add(r172);
                    }
                    s167 = acc171.done();
                    rt.keep(k196, s167);
                  }
                  const zf::S r166 = s167;
                  acc165.add(r166);
                }
                s161 = acc165.done();
                rt.keep(k197, s161);
              }
              const zf::S r160 = s161;
              acc159.add(r160);
            }
            s155 = acc159.done();
            rt.keep(k198, s155);
          }
          const zf::S r154 = s155;
          acc153.add(r154);
        }
        s149 = acc153.done();
        rt.keep(k199, s149);
      }
      const zf::S r148 = s149;
      acc147.add(r148);
    }
    s142 = acc147.done();
  }
  const zf::S s201 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s200;
  {
    zf::Acc acc205(st);
    for (zf::Arcs it202(st, s201); it202.next();) {
      rt.tick();
      const zf::Label h203 = it202.label;
      const zf::S t204 = it202.target;
      const zf::Path hp249 = zf::Path::one(h203);
      zf::S s207;
      zf::Key k272(-72653040);
      k272.add(1500960671);
      k272.add(t204);
      k272.add(hp249);
      k272.add(a0);
      if (!rt.look(k272, s207)) {
        zf::Acc acc211(st);
        for (zf::Arcs it208(st, t204); it208.next();) {
          rt.tick();
          const zf::Label h209 = it208.label;
          const zf::S t210 = it208.target;
          const zf::Path hp250 = zf::Path::one(h209);
          const zf::Path p251 = zf::Path::cat(hp249, hp250);
          zf::S s213;
          zf::Key k271(-1211389559);
          k271.add(2090813181);
          k271.add(t210);
          k271.add(p251);
          k271.add(a0);
          if (!rt.look(k271, s213)) {
            zf::Acc acc217(st);
            for (zf::Arcs it214(st, t210); it214.next();) {
              rt.tick();
              const zf::Label h215 = it214.label;
              const zf::S t216 = it214.target;
              const zf::Path hp252 = zf::Path::one(h215);
              const zf::Path p253 = zf::Path::cat(p251, hp252);
              zf::S s219;
              zf::Key k270(-686651835);
              k270.add(-1588555556);
              k270.add(t216);
              k270.add(p253);
              k270.add(a0);
              if (!rt.look(k270, s219)) {
                zf::Acc acc223(st);
                for (zf::Arcs it220(st, t216); it220.next();) {
                  rt.tick();
                  const zf::Label h221 = it220.label;
                  const zf::S t222 = it220.target;
                  const zf::Path hp254 = zf::Path::one(h221);
                  const zf::Path p255 = zf::Path::cat(p253, hp254);
                  zf::S s225;
                  zf::Key k269(-707453563);
                  k269.add(1960153287);
                  k269.add(t222);
                  k269.add(p255);
                  k269.add(a0);
                  if (!rt.look(k269, s225)) {
                    zf::Acc acc229(st);
                    for (zf::Arcs it226(st, t222); it226.next();) {
                      rt.tick();
                      const zf::Label h227 = it226.label;
                      const zf::S t228 = it226.target;
                      const zf::Path hp256 = zf::Path::one(h227);
                      const zf::Path p257 = zf::Path::cat(p255, hp256);
                      zf::S s231;
                      zf::Key k268(-844350356);
                      k268.add(1861217202);
                      k268.add(t228);
                      k268.add(p257);
                      k268.add(a0);
                      if (!rt.look(k268, s231)) {
                        zf::Acc acc235(st);
                        for (zf::Arcs it232(st, t228); it232.next();) {
                          rt.tick();
                          const zf::Label h233 = it232.label;
                          const zf::S t234 = it232.target;
                          const zf::Path hp258 = zf::Path::one(h233);
                          const zf::Path p259 = zf::Path::cat(p257, hp258);
                          zf::S s237;
                          zf::Key k267(-264930280);
                          k267.add(1930618033);
                          k267.add(t234);
                          k267.add(p259);
                          k267.add(a0);
                          if (!rt.look(k267, s237)) {
                            zf::Acc acc241(st);
                            for (zf::Arcs it238(st, t234); it238.next();) {
                              rt.tick();
                              const zf::Label h239 = it238.label;
                              const zf::S t240 = it238.target;
                              const zf::Path hp260 = zf::Path::one(h239);
                              const zf::Path p261 = zf::Path::cat(p259, hp260);
                              zf::S s243;
                              zf::Key k266(-630597468);
                              k266.add(-1675593048);
                              k266.add(t240);
                              k266.add(p261);
                              k266.add(a0);
                              if (!rt.look(k266, s243)) {
                                zf::Acc acc247(st);
                                for (zf::Arcs it244(st, t240); it244.next();) {
                                  rt.tick();
                                  const zf::Label h245 = it244.label;
                                  const zf::S t246 = it244.target;
                                  const zf::Path hp262 = zf::Path::one(h245);
                                  const zf::Path p263 = zf::Path::cat(p261, hp262);
                                  const zf::Path p264 = zf::Path::cat(a0, p263);
                                  const zf::S s265 = r1(rt, p264, t246);
                                  const zf::S r248 = s265;
                                  acc247.add(r248);
                                }
                                s243 = acc247.done();
                                rt.keep(k266, s243);
                              }
                              const zf::S r242 = s243;
                              acc241.add(r242);
                            }
                            s237 = acc241.done();
                            rt.keep(k267, s237);
                          }
                          const zf::S r236 = s237;
                          acc235.add(r236);
                        }
                        s231 = acc235.done();
                        rt.keep(k268, s231);
                      }
                      const zf::S r230 = s231;
                      acc229.add(r230);
                    }
                    s225 = acc229.done();
                    rt.keep(k269, s225);
                  }
                  const zf::S r224 = s225;
                  acc223.add(r224);
                }
                s219 = acc223.done();
                rt.keep(k270, s219);
              }
              const zf::S r218 = s219;
              acc217.add(r218);
            }
            s213 = acc217.done();
            rt.keep(k271, s213);
          }
          const zf::S r212 = s213;
          acc211.add(r212);
        }
        s207 = acc211.done();
        rt.keep(k272, s207);
      }
      const zf::S r206 = s207;
      acc205.add(r206);
    }
    s200 = acc205.done();
  }
  res141 = zf::mat(st, zf::uni(zf::base(s142), zf::base(s200)));
  rt.keep(k140, res141);
  return res141;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k273(-3);
  k273.add(a0);
  k273.add(b0);
  zf::S res274;
  if (rt.look(k273, res274)) return res274;
  const zf::S s276 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p324 = zf::Path::cat(a0, K[3]);
  zf::S s275;
  {
    zf::Acc acc280(st);
    for (zf::Arcs it277(st, s276); it277.next();) {
      rt.tick();
      const zf::Label h278 = it277.label;
      const zf::S t279 = it277.target;
      zf::S s282;
      zf::Key k332(2065623435);
      k332.add(629570189);
      k332.add(t279);
      k332.add(p324);
      if (!rt.look(k332, s282)) {
        zf::Acc acc286(st);
        for (zf::Arcs it283(st, t279); it283.next();) {
          rt.tick();
          const zf::Label h284 = it283.label;
          const zf::S t285 = it283.target;
          zf::S s288;
          zf::Key k331(-165549127);
          k331.add(-236482012);
          k331.add(t285);
          k331.add(p324);
          if (!rt.look(k331, s288)) {
            zf::Acc acc292(st);
            for (zf::Arcs it289(st, t285); it289.next();) {
              rt.tick();
              const zf::Label h290 = it289.label;
              const zf::S t291 = it289.target;
              zf::S s294;
              zf::Key k330(-474068994);
              k330.add(-668864287);
              k330.add(t291);
              k330.add(p324);
              if (!rt.look(k330, s294)) {
                zf::Acc acc298(st);
                for (zf::Arcs it295(st, t291); it295.next();) {
                  rt.tick();
                  const zf::Label h296 = it295.label;
                  const zf::S t297 = it295.target;
                  zf::S s300;
                  zf::Key k329(166922555);
                  k329.add(1541447844);
                  k329.add(t297);
                  k329.add(p324);
                  if (!rt.look(k329, s300)) {
                    zf::Acc acc304(st);
                    for (zf::Arcs it301(st, t297); it301.next();) {
                      rt.tick();
                      const zf::Label h302 = it301.label;
                      const zf::S t303 = it301.target;
                      zf::S s306;
                      zf::Key k328(577120483);
                      k328.add(1707586509);
                      k328.add(t303);
                      k328.add(p324);
                      if (!rt.look(k328, s306)) {
                        zf::Acc acc310(st);
                        for (zf::Arcs it307(st, t303); it307.next();) {
                          rt.tick();
                          const zf::Label h308 = it307.label;
                          const zf::S t309 = it307.target;
                          zf::S s312;
                          zf::Key k327(-1960316888);
                          k327.add(-1995324100);
                          k327.add(t309);
                          k327.add(p324);
                          if (!rt.look(k327, s312)) {
                            zf::Acc acc316(st);
                            for (zf::Arcs it313(st, t309); it313.next();) {
                              rt.tick();
                              const zf::Label h314 = it313.label;
                              const zf::S t315 = it313.target;
                              zf::S s318;
                              zf::Key k326(-834189037);
                              k326.add(-1959831471);
                              k326.add(t315);
                              k326.add(p324);
                              if (!rt.look(k326, s318)) {
                                zf::Acc acc322(st);
                                for (zf::Arcs it319(st, t315); it319.next();) {
                                  rt.tick();
                                  const zf::Label h320 = it319.label;
                                  const zf::S t321 = it319.target;
                                  const zf::S s325 = r6(rt, p324, t321);
                                  const zf::S r323 = s325;
                                  acc322.add(r323);
                                }
                                s318 = acc322.done();
                                rt.keep(k326, s318);
                              }
                              const zf::S r317 = s318;
                              acc316.add(r317);
                            }
                            s312 = acc316.done();
                            rt.keep(k327, s312);
                          }
                          const zf::S r311 = s312;
                          acc310.add(r311);
                        }
                        s306 = acc310.done();
                        rt.keep(k328, s306);
                      }
                      const zf::S r305 = s306;
                      acc304.add(r305);
                    }
                    s300 = acc304.done();
                    rt.keep(k329, s300);
                  }
                  const zf::S r299 = s300;
                  acc298.add(r299);
                }
                s294 = acc298.done();
                rt.keep(k330, s294);
              }
              const zf::S r293 = s294;
              acc292.add(r293);
            }
            s288 = acc292.done();
            rt.keep(k331, s288);
          }
          const zf::S r287 = s288;
          acc286.add(r287);
        }
        s282 = acc286.done();
        rt.keep(k332, s282);
      }
      const zf::S r281 = s282;
      acc280.add(r281);
    }
    s275 = acc280.done();
  }
  const zf::S s334 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s333;
  {
    zf::Acc acc338(st);
    for (zf::Arcs it335(st, s334); it335.next();) {
      rt.tick();
      const zf::Label h336 = it335.label;
      const zf::S t337 = it335.target;
      const zf::Path hp382 = zf::Path::one(h336);
      zf::S s340;
      zf::Key k405(-1531088821);
      k405.add(-1466966129);
      k405.add(t337);
      k405.add(hp382);
      k405.add(a0);
      if (!rt.look(k405, s340)) {
        zf::Acc acc344(st);
        for (zf::Arcs it341(st, t337); it341.next();) {
          rt.tick();
          const zf::Label h342 = it341.label;
          const zf::S t343 = it341.target;
          const zf::Path hp383 = zf::Path::one(h342);
          const zf::Path p384 = zf::Path::cat(hp382, hp383);
          zf::S s346;
          zf::Key k404(-1904634975);
          k404.add(-1443059328);
          k404.add(t343);
          k404.add(p384);
          k404.add(a0);
          if (!rt.look(k404, s346)) {
            zf::Acc acc350(st);
            for (zf::Arcs it347(st, t343); it347.next();) {
              rt.tick();
              const zf::Label h348 = it347.label;
              const zf::S t349 = it347.target;
              const zf::Path hp385 = zf::Path::one(h348);
              const zf::Path p386 = zf::Path::cat(p384, hp385);
              zf::S s352;
              zf::Key k403(-642668979);
              k403.add(1977322499);
              k403.add(t349);
              k403.add(p386);
              k403.add(a0);
              if (!rt.look(k403, s352)) {
                zf::Acc acc356(st);
                for (zf::Arcs it353(st, t349); it353.next();) {
                  rt.tick();
                  const zf::Label h354 = it353.label;
                  const zf::S t355 = it353.target;
                  const zf::Path hp387 = zf::Path::one(h354);
                  const zf::Path p388 = zf::Path::cat(p386, hp387);
                  zf::S s358;
                  zf::Key k402(-2030861090);
                  k402.add(1644664474);
                  k402.add(t355);
                  k402.add(p388);
                  k402.add(a0);
                  if (!rt.look(k402, s358)) {
                    zf::Acc acc362(st);
                    for (zf::Arcs it359(st, t355); it359.next();) {
                      rt.tick();
                      const zf::Label h360 = it359.label;
                      const zf::S t361 = it359.target;
                      const zf::Path hp389 = zf::Path::one(h360);
                      const zf::Path p390 = zf::Path::cat(p388, hp389);
                      zf::S s364;
                      zf::Key k401(1834911912);
                      k401.add(-1595515210);
                      k401.add(t361);
                      k401.add(p390);
                      k401.add(a0);
                      if (!rt.look(k401, s364)) {
                        zf::Acc acc368(st);
                        for (zf::Arcs it365(st, t361); it365.next();) {
                          rt.tick();
                          const zf::Label h366 = it365.label;
                          const zf::S t367 = it365.target;
                          const zf::Path hp391 = zf::Path::one(h366);
                          const zf::Path p392 = zf::Path::cat(p390, hp391);
                          zf::S s370;
                          zf::Key k400(93182800);
                          k400.add(-1724603390);
                          k400.add(t367);
                          k400.add(p392);
                          k400.add(a0);
                          if (!rt.look(k400, s370)) {
                            zf::Acc acc374(st);
                            for (zf::Arcs it371(st, t367); it371.next();) {
                              rt.tick();
                              const zf::Label h372 = it371.label;
                              const zf::S t373 = it371.target;
                              const zf::Path hp393 = zf::Path::one(h372);
                              const zf::Path p394 = zf::Path::cat(p392, hp393);
                              zf::S s376;
                              zf::Key k399(296591933);
                              k399.add(243087312);
                              k399.add(t373);
                              k399.add(p394);
                              k399.add(a0);
                              if (!rt.look(k399, s376)) {
                                zf::Acc acc380(st);
                                for (zf::Arcs it377(st, t373); it377.next();) {
                                  rt.tick();
                                  const zf::Label h378 = it377.label;
                                  const zf::S t379 = it377.target;
                                  const zf::Path hp395 = zf::Path::one(h378);
                                  const zf::Path p396 = zf::Path::cat(p394, hp395);
                                  const zf::Path p397 = zf::Path::cat(a0, p396);
                                  const zf::S s398 = r2(rt, p397, t379);
                                  const zf::S r381 = s398;
                                  acc380.add(r381);
                                }
                                s376 = acc380.done();
                                rt.keep(k399, s376);
                              }
                              const zf::S r375 = s376;
                              acc374.add(r375);
                            }
                            s370 = acc374.done();
                            rt.keep(k400, s370);
                          }
                          const zf::S r369 = s370;
                          acc368.add(r369);
                        }
                        s364 = acc368.done();
                        rt.keep(k401, s364);
                      }
                      const zf::S r363 = s364;
                      acc362.add(r363);
                    }
                    s358 = acc362.done();
                    rt.keep(k402, s358);
                  }
                  const zf::S r357 = s358;
                  acc356.add(r357);
                }
                s352 = acc356.done();
                rt.keep(k403, s352);
              }
              const zf::S r351 = s352;
              acc350.add(r351);
            }
            s346 = acc350.done();
            rt.keep(k404, s346);
          }
          const zf::S r345 = s346;
          acc344.add(r345);
        }
        s340 = acc344.done();
        rt.keep(k405, s340);
      }
      const zf::S r339 = s340;
      acc338.add(r339);
    }
    s333 = acc338.done();
  }
  res274 = zf::mat(st, zf::uni(zf::base(s275), zf::base(s333)));
  rt.keep(k273, res274);
  return res274;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k406(-4);
  k406.add(a0);
  k406.add(b0);
  zf::S res407;
  if (rt.look(k406, res407)) return res407;
  const zf::S s409 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p416 = zf::Path::cat(a0, K[3]);
  zf::S s408;
  {
    zf::Acc acc413(st);
    for (zf::Arcs it410(st, s409); it410.next();) {
      rt.tick();
      const zf::Label h411 = it410.label;
      const zf::S t412 = it410.target;
      zf::Key k415(1430472359);
      k415.add(-1784599715);
      k415.add(h411);
      k415.add(t412);
      k415.add(p416);
      zf::S r414;
      if (!rt.look(k415, r414)) {
        zf::S s417;
        zf::Key k473(-237562016);
        k473.add(1535192445);
        k473.add(t412);
        k473.add(p416);
        if (!rt.look(k473, s417)) {
          zf::Acc acc421(st);
          for (zf::Arcs it418(st, t412); it418.next();) {
            rt.tick();
            const zf::Label h419 = it418.label;
            const zf::S t420 = it418.target;
            zf::Key k423(-237562016);
            k423.add(-1535192446);
            k423.add(h419);
            k423.add(t420);
            k423.add(p416);
            zf::S r422;
            if (!rt.look(k423, r422)) {
              zf::S s424;
              zf::Key k472(-293655620);
              k472.add(-1539022645);
              k472.add(t420);
              k472.add(p416);
              if (!rt.look(k472, s424)) {
                zf::Acc acc428(st);
                for (zf::Arcs it425(st, t420); it425.next();) {
                  rt.tick();
                  const zf::Label h426 = it425.label;
                  const zf::S t427 = it425.target;
                  zf::Key k430(-293655620);
                  k430.add(1539022644);
                  k430.add(h426);
                  k430.add(t427);
                  k430.add(p416);
                  zf::S r429;
                  if (!rt.look(k430, r429)) {
                    zf::S s431;
                    zf::Key k471(-1542302852);
                    k471.add(2023744007);
                    k471.add(t427);
                    k471.add(p416);
                    if (!rt.look(k471, s431)) {
                      zf::Acc acc435(st);
                      for (zf::Arcs it432(st, t427); it432.next();) {
                        rt.tick();
                        const zf::Label h433 = it432.label;
                        const zf::S t434 = it432.target;
                        zf::Key k437(-1542302852);
                        k437.add(-2023744008);
                        k437.add(h433);
                        k437.add(t434);
                        k437.add(p416);
                        zf::S r436;
                        if (!rt.look(k437, r436)) {
                          zf::S s438;
                          zf::Key k470(1166446417);
                          k470.add(1089806545);
                          k470.add(t434);
                          k470.add(p416);
                          if (!rt.look(k470, s438)) {
                            zf::Acc acc442(st);
                            for (zf::Arcs it439(st, t434); it439.next();) {
                              rt.tick();
                              const zf::Label h440 = it439.label;
                              const zf::S t441 = it439.target;
                              zf::Key k444(1166446417);
                              k444.add(-1089806546);
                              k444.add(h440);
                              k444.add(t441);
                              k444.add(p416);
                              zf::S r443;
                              if (!rt.look(k444, r443)) {
                                zf::S s445;
                                zf::Key k469(-454802034);
                                k469.add(522749769);
                                k469.add(t441);
                                k469.add(p416);
                                if (!rt.look(k469, s445)) {
                                  zf::Acc acc449(st);
                                  for (zf::Arcs it446(st, t441); it446.next();) {
                                    rt.tick();
                                    const zf::Label h447 = it446.label;
                                    const zf::S t448 = it446.target;
                                    zf::Key k451(-454802034);
                                    k451.add(-522749770);
                                    k451.add(h447);
                                    k451.add(t448);
                                    k451.add(p416);
                                    zf::S r450;
                                    if (!rt.look(k451, r450)) {
                                      zf::S s452;
                                      zf::Key k468(-1062968942);
                                      k468.add(-411670001);
                                      k468.add(t448);
                                      k468.add(p416);
                                      if (!rt.look(k468, s452)) {
                                        zf::Acc acc456(st);
                                        for (zf::Arcs it453(st, t448); it453.next();) {
                                          rt.tick();
                                          const zf::Label h454 = it453.label;
                                          const zf::S t455 = it453.target;
                                          zf::Key k458(-1062968942);
                                          k458.add(411670000);
                                          k458.add(h454);
                                          k458.add(t455);
                                          k458.add(p416);
                                          zf::S r457;
                                          if (!rt.look(k458, r457)) {
                                            zf::S s459;
                                            zf::Key k467(-933486177);
                                            k467.add(30824515);
                                            k467.add(t455);
                                            k467.add(p416);
                                            if (!rt.look(k467, s459)) {
                                              zf::Acc acc463(st);
                                              for (zf::Arcs it460(st, t455); it460.next();) {
                                                rt.tick();
                                                const zf::Label h461 = it460.label;
                                                const zf::S t462 = it460.target;
                                                zf::Key k465(-933486177);
                                                k465.add(-30824516);
                                                k465.add(h461);
                                                k465.add(t462);
                                                k465.add(p416);
                                                zf::S r464;
                                                if (!rt.look(k465, r464)) {
                                                const zf::S s466 = r7(rt, p416, t462);
                                                  r464 = s466;
                                                  rt.keep(k465, r464);
                                                }
                                                acc463.add(r464);
                                              }
                                              s459 = acc463.done();
                                              rt.keep(k467, s459);
                                            }
                                            r457 = s459;
                                            rt.keep(k458, r457);
                                          }
                                          acc456.add(r457);
                                        }
                                        s452 = acc456.done();
                                        rt.keep(k468, s452);
                                      }
                                      r450 = s452;
                                      rt.keep(k451, r450);
                                    }
                                    acc449.add(r450);
                                  }
                                  s445 = acc449.done();
                                  rt.keep(k469, s445);
                                }
                                r443 = s445;
                                rt.keep(k444, r443);
                              }
                              acc442.add(r443);
                            }
                            s438 = acc442.done();
                            rt.keep(k470, s438);
                          }
                          r436 = s438;
                          rt.keep(k437, r436);
                        }
                        acc435.add(r436);
                      }
                      s431 = acc435.done();
                      rt.keep(k471, s431);
                    }
                    r429 = s431;
                    rt.keep(k430, r429);
                  }
                  acc428.add(r429);
                }
                s424 = acc428.done();
                rt.keep(k472, s424);
              }
              r422 = s424;
              rt.keep(k423, r422);
            }
            acc421.add(r422);
          }
          s417 = acc421.done();
          rt.keep(k473, s417);
        }
        r414 = s417;
        rt.keep(k415, r414);
      }
      acc413.add(r414);
    }
    s408 = acc413.done();
  }
  const zf::S s475 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s474;
  {
    zf::Acc acc479(st);
    for (zf::Arcs it476(st, s475); it476.next();) {
      rt.tick();
      const zf::Label h477 = it476.label;
      const zf::S t478 = it476.target;
      zf::Key k481(1364131671);
      k481.add(1490085632);
      k481.add(h477);
      k481.add(t478);
      k481.add(a0);
      zf::S r480;
      if (!rt.look(k481, r480)) {
        const zf::Path hp489 = zf::Path::one(h477);
        zf::S s482;
        zf::Key k554(1817862150);
        k554.add(-336228456);
        k554.add(t478);
        k554.add(hp489);
        k554.add(a0);
        if (!rt.look(k554, s482)) {
          zf::Acc acc486(st);
          for (zf::Arcs it483(st, t478); it483.next();) {
            rt.tick();
            const zf::Label h484 = it483.label;
            const zf::S t485 = it483.target;
            zf::Key k488(1817862150);
            k488.add(336228455);
            k488.add(h484);
            k488.add(t485);
            k488.add(hp489);
            k488.add(a0);
            zf::S r487;
            if (!rt.look(k488, r487)) {
              const zf::Path hp497 = zf::Path::one(h484);
              const zf::Path p498 = zf::Path::cat(hp489, hp497);
              zf::S s490;
              zf::Key k553(1259466444);
              k553.add(1946490089);
              k553.add(t485);
              k553.add(p498);
              k553.add(a0);
              if (!rt.look(k553, s490)) {
                zf::Acc acc494(st);
                for (zf::Arcs it491(st, t485); it491.next();) {
                  rt.tick();
                  const zf::Label h492 = it491.label;
                  const zf::S t493 = it491.target;
                  zf::Key k496(1259466444);
                  k496.add(-1946490090);
                  k496.add(h492);
                  k496.add(t493);
                  k496.add(p498);
                  k496.add(a0);
                  zf::S r495;
                  if (!rt.look(k496, r495)) {
                    const zf::Path hp506 = zf::Path::one(h492);
                    const zf::Path p507 = zf::Path::cat(p498, hp506);
                    zf::S s499;
                    zf::Key k552(688370733);
                    k552.add(-803439732);
                    k552.add(t493);
                    k552.add(p507);
                    k552.add(a0);
                    if (!rt.look(k552, s499)) {
                      zf::Acc acc503(st);
                      for (zf::Arcs it500(st, t493); it500.next();) {
                        rt.tick();
                        const zf::Label h501 = it500.label;
                        const zf::S t502 = it500.target;
                        zf::Key k505(688370733);
                        k505.add(803439731);
                        k505.add(h501);
                        k505.add(t502);
                        k505.add(p507);
                        k505.add(a0);
                        zf::S r504;
                        if (!rt.look(k505, r504)) {
                          const zf::Path hp515 = zf::Path::one(h501);
                          const zf::Path p516 = zf::Path::cat(p507, hp515);
                          zf::S s508;
                          zf::Key k551(-366580678);
                          k551.add(-1950127997);
                          k551.add(t502);
                          k551.add(p516);
                          k551.add(a0);
                          if (!rt.look(k551, s508)) {
                            zf::Acc acc512(st);
                            for (zf::Arcs it509(st, t502); it509.next();) {
                              rt.tick();
                              const zf::Label h510 = it509.label;
                              const zf::S t511 = it509.target;
                              zf::Key k514(-366580678);
                              k514.add(1950127996);
                              k514.add(h510);
                              k514.add(t511);
                              k514.add(p516);
                              k514.add(a0);
                              zf::S r513;
                              if (!rt.look(k514, r513)) {
                                const zf::Path hp524 = zf::Path::one(h510);
                                const zf::Path p525 = zf::Path::cat(p516, hp524);
                                zf::S s517;
                                zf::Key k550(457600609);
                                k550.add(-534187310);
                                k550.add(t511);
                                k550.add(p525);
                                k550.add(a0);
                                if (!rt.look(k550, s517)) {
                                  zf::Acc acc521(st);
                                  for (zf::Arcs it518(st, t511); it518.next();) {
                                    rt.tick();
                                    const zf::Label h519 = it518.label;
                                    const zf::S t520 = it518.target;
                                    zf::Key k523(457600609);
                                    k523.add(534187309);
                                    k523.add(h519);
                                    k523.add(t520);
                                    k523.add(p525);
                                    k523.add(a0);
                                    zf::S r522;
                                    if (!rt.look(k523, r522)) {
                                      const zf::Path hp533 = zf::Path::one(h519);
                                      const zf::Path p534 = zf::Path::cat(p525, hp533);
                                      zf::S s526;
                                      zf::Key k549(1229996750);
                                      k549.add(436362941);
                                      k549.add(t520);
                                      k549.add(p534);
                                      k549.add(a0);
                                      if (!rt.look(k549, s526)) {
                                        zf::Acc acc530(st);
                                        for (zf::Arcs it527(st, t520); it527.next();) {
                                          rt.tick();
                                          const zf::Label h528 = it527.label;
                                          const zf::S t529 = it527.target;
                                          zf::Key k532(1229996750);
                                          k532.add(-436362942);
                                          k532.add(h528);
                                          k532.add(t529);
                                          k532.add(p534);
                                          k532.add(a0);
                                          zf::S r531;
                                          if (!rt.look(k532, r531)) {
                                            const zf::Path hp542 = zf::Path::one(h528);
                                            const zf::Path p543 = zf::Path::cat(p534, hp542);
                                            zf::S s535;
                                            zf::Key k548(-469789958);
                                            k548.add(1682325432);
                                            k548.add(t529);
                                            k548.add(p543);
                                            k548.add(a0);
                                            if (!rt.look(k548, s535)) {
                                              zf::Acc acc539(st);
                                              for (zf::Arcs it536(st, t529); it536.next();) {
                                                rt.tick();
                                                const zf::Label h537 = it536.label;
                                                const zf::S t538 = it536.target;
                                                zf::Key k541(-469789958);
                                                k541.add(-1682325433);
                                                k541.add(h537);
                                                k541.add(t538);
                                                k541.add(p543);
                                                k541.add(a0);
                                                zf::S r540;
                                                if (!rt.look(k541, r540)) {
                                                const zf::Path hp544 = zf::Path::one(h537);
                                                const zf::Path p545 = zf::Path::cat(p543, hp544);
                                                const zf::Path p546 = zf::Path::cat(a0, p545);
                                                const zf::S s547 = r3(rt, p546, t538);
                                                  r540 = s547;
                                                  rt.keep(k541, r540);
                                                }
                                                acc539.add(r540);
                                              }
                                              s535 = acc539.done();
                                              rt.keep(k548, s535);
                                            }
                                            r531 = s535;
                                            rt.keep(k532, r531);
                                          }
                                          acc530.add(r531);
                                        }
                                        s526 = acc530.done();
                                        rt.keep(k549, s526);
                                      }
                                      r522 = s526;
                                      rt.keep(k523, r522);
                                    }
                                    acc521.add(r522);
                                  }
                                  s517 = acc521.done();
                                  rt.keep(k550, s517);
                                }
                                r513 = s517;
                                rt.keep(k514, r513);
                              }
                              acc512.add(r513);
                            }
                            s508 = acc512.done();
                            rt.keep(k551, s508);
                          }
                          r504 = s508;
                          rt.keep(k505, r504);
                        }
                        acc503.add(r504);
                      }
                      s499 = acc503.done();
                      rt.keep(k552, s499);
                    }
                    r495 = s499;
                    rt.keep(k496, r495);
                  }
                  acc494.add(r495);
                }
                s490 = acc494.done();
                rt.keep(k553, s490);
              }
              r487 = s490;
              rt.keep(k488, r487);
            }
            acc486.add(r487);
          }
          s482 = acc486.done();
          rt.keep(k554, s482);
        }
        r480 = s482;
        rt.keep(k481, r480);
      }
      acc479.add(r480);
    }
    s474 = acc479.done();
  }
  res407 = zf::mat(st, zf::uni(zf::base(s408), zf::base(s474)));
  rt.keep(k406, res407);
  return res407;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k555(-5);
  k555.add(a0);
  k555.add(b0);
  zf::S res556;
  if (rt.look(k555, res556)) return res556;
  const zf::S s557 = r8(rt, a0, K[2], K[1]);
  res556 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s557), zf::base(zf::kEmpty)), K[0]), a0));
  rt.keep(k555, res556);
  return res556;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k558(-6);
  k558.add(a0);
  k558.add(b0);
  zf::S res559;
  if (rt.look(k558, res559)) return res559;
  const zf::S s560 = st.unwrap(L[0], K[1]);
  const zf::S s561 = st.unwrap(b0, K[4]);
  const zf::S s562 = r9(rt, K[0], a0, zf::mat(st, zf::sub(zf::base(s560), zf::base(s561))), b0);
  res559 = s562;
  rt.keep(k558, res559);
  return res559;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k563(-7);
  k563.add(a0);
  k563.add(b0);
  zf::S res564;
  if (rt.look(k563, res564)) return res564;
  const zf::S s565 = r10(rt, K[0], a0, b0);
  res564 = s565;
  rt.keep(k563, res564);
  return res564;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k566(-8);
  k566.add(a0);
  k566.add(b0);
  zf::S res567;
  if (rt.look(k566, res567)) return res567;
  const zf::S s568 = r11(rt, K[0], a0, b0);
  res567 = s568;
  rt.keep(k566, res567);
  return res567;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k569(-9);
  k569.add(a0);
  k569.add(a1);
  k569.add(a2);
  zf::S res570;
  if (rt.look(k569, res570)) return res570;
  const zf::S s571 = st.unwrap(L[0], a2);
  const zf::S s572 = r12(rt, K[0], a1, a0, s571);
  res570 = zf::mat(st, zf::inter(zf::base(s572), zf::cat(zf::base(s571), s571)));
  rt.keep(k569, res570);
  return res570;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k573(-10);
  k573.add(a0);
  k573.add(a1);
  k573.add(b0);
  k573.add(b1);
  zf::S res574;
  if (rt.look(k573, res574)) return res574;
  const zf::S s576 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p624 = zf::Path::cat(a0, K[3]);
  zf::S s575;
  {
    zf::Acc acc580(st);
    for (zf::Arcs it577(st, s576); it577.next();) {
      rt.tick();
      const zf::Label h578 = it577.label;
      const zf::S t579 = it577.target;
      zf::S s582;
      zf::Key k632(418819785);
      k632.add(1422393496);
      k632.add(t579);
      k632.add(p624);
      k632.add(a1);
      k632.add(b1);
      if (!rt.look(k632, s582)) {
        zf::Acc acc586(st);
        for (zf::Arcs it583(st, t579); it583.next();) {
          rt.tick();
          const zf::Label h584 = it583.label;
          const zf::S t585 = it583.target;
          zf::S s588;
          zf::Key k631(-1017935495);
          k631.add(-1570366788);
          k631.add(t585);
          k631.add(p624);
          k631.add(a1);
          k631.add(b1);
          if (!rt.look(k631, s588)) {
            zf::Acc acc592(st);
            for (zf::Arcs it589(st, t585); it589.next();) {
              rt.tick();
              const zf::Label h590 = it589.label;
              const zf::S t591 = it589.target;
              zf::S s594;
              zf::Key k630(-715217591);
              k630.add(694528126);
              k630.add(t591);
              k630.add(p624);
              k630.add(a1);
              k630.add(b1);
              if (!rt.look(k630, s594)) {
                zf::Acc acc598(st);
                for (zf::Arcs it595(st, t591); it595.next();) {
                  rt.tick();
                  const zf::Label h596 = it595.label;
                  const zf::S t597 = it595.target;
                  zf::S s600;
                  zf::Key k629(1500872276);
                  k629.add(-1267062530);
                  k629.add(t597);
                  k629.add(p624);
                  k629.add(a1);
                  k629.add(b1);
                  if (!rt.look(k629, s600)) {
                    zf::Acc acc604(st);
                    for (zf::Arcs it601(st, t597); it601.next();) {
                      rt.tick();
                      const zf::Label h602 = it601.label;
                      const zf::S t603 = it601.target;
                      zf::S s606;
                      zf::Key k628(-2101360395);
                      k628.add(-163139108);
                      k628.add(t603);
                      k628.add(p624);
                      k628.add(a1);
                      k628.add(b1);
                      if (!rt.look(k628, s606)) {
                        zf::Acc acc610(st);
                        for (zf::Arcs it607(st, t603); it607.next();) {
                          rt.tick();
                          const zf::Label h608 = it607.label;
                          const zf::S t609 = it607.target;
                          zf::S s612;
                          zf::Key k627(-2032998952);
                          k627.add(-236110024);
                          k627.add(t609);
                          k627.add(p624);
                          k627.add(a1);
                          k627.add(b1);
                          if (!rt.look(k627, s612)) {
                            zf::Acc acc616(st);
                            for (zf::Arcs it613(st, t609); it613.next();) {
                              rt.tick();
                              const zf::Label h614 = it613.label;
                              const zf::S t615 = it613.target;
                              zf::S s618;
                              zf::Key k626(-1528440407);
                              k626.add(253715378);
                              k626.add(t615);
                              k626.add(p624);
                              k626.add(a1);
                              k626.add(b1);
                              if (!rt.look(k626, s618)) {
                                zf::Acc acc622(st);
                                for (zf::Arcs it619(st, t615); it619.next();) {
                                  rt.tick();
                                  const zf::Label h620 = it619.label;
                                  const zf::S t621 = it619.target;
                                  const zf::S s625 = r13(rt, p624, a1, t621, b1);
                                  const zf::S r623 = s625;
                                  acc622.add(r623);
                                }
                                s618 = acc622.done();
                                rt.keep(k626, s618);
                              }
                              const zf::S r617 = s618;
                              acc616.add(r617);
                            }
                            s612 = acc616.done();
                            rt.keep(k627, s612);
                          }
                          const zf::S r611 = s612;
                          acc610.add(r611);
                        }
                        s606 = acc610.done();
                        rt.keep(k628, s606);
                      }
                      const zf::S r605 = s606;
                      acc604.add(r605);
                    }
                    s600 = acc604.done();
                    rt.keep(k629, s600);
                  }
                  const zf::S r599 = s600;
                  acc598.add(r599);
                }
                s594 = acc598.done();
                rt.keep(k630, s594);
              }
              const zf::S r593 = s594;
              acc592.add(r593);
            }
            s588 = acc592.done();
            rt.keep(k631, s588);
          }
          const zf::S r587 = s588;
          acc586.add(r587);
        }
        s582 = acc586.done();
        rt.keep(k632, s582);
      }
      const zf::S r581 = s582;
      acc580.add(r581);
    }
    s575 = acc580.done();
  }
  const zf::S s634 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s633;
  {
    zf::Acc acc638(st);
    for (zf::Arcs it635(st, s634); it635.next();) {
      rt.tick();
      const zf::Label h636 = it635.label;
      const zf::S t637 = it635.target;
      const zf::Path hp682 = zf::Path::one(h636);
      zf::S s640;
      zf::Key k705(1805153032);
      k705.add(-654577026);
      k705.add(t637);
      k705.add(hp682);
      k705.add(a0);
      k705.add(a1);
      k705.add(b1);
      if (!rt.look(k705, s640)) {
        zf::Acc acc644(st);
        for (zf::Arcs it641(st, t637); it641.next();) {
          rt.tick();
          const zf::Label h642 = it641.label;
          const zf::S t643 = it641.target;
          const zf::Path hp683 = zf::Path::one(h642);
          const zf::Path p684 = zf::Path::cat(hp682, hp683);
          zf::S s646;
          zf::Key k704(-112912618);
          k704.add(-901783270);
          k704.add(t643);
          k704.add(p684);
          k704.add(a0);
          k704.add(a1);
          k704.add(b1);
          if (!rt.look(k704, s646)) {
            zf::Acc acc650(st);
            for (zf::Arcs it647(st, t643); it647.next();) {
              rt.tick();
              const zf::Label h648 = it647.label;
              const zf::S t649 = it647.target;
              const zf::Path hp685 = zf::Path::one(h648);
              const zf::Path p686 = zf::Path::cat(p684, hp685);
              zf::S s652;
              zf::Key k703(1704595455);
              k703.add(1509275107);
              k703.add(t649);
              k703.add(p686);
              k703.add(a0);
              k703.add(a1);
              k703.add(b1);
              if (!rt.look(k703, s652)) {
                zf::Acc acc656(st);
                for (zf::Arcs it653(st, t649); it653.next();) {
                  rt.tick();
                  const zf::Label h654 = it653.label;
                  const zf::S t655 = it653.target;
                  const zf::Path hp687 = zf::Path::one(h654);
                  const zf::Path p688 = zf::Path::cat(p686, hp687);
                  zf::S s658;
                  zf::Key k702(2006378761);
                  k702.add(-305018676);
                  k702.add(t655);
                  k702.add(p688);
                  k702.add(a0);
                  k702.add(a1);
                  k702.add(b1);
                  if (!rt.look(k702, s658)) {
                    zf::Acc acc662(st);
                    for (zf::Arcs it659(st, t655); it659.next();) {
                      rt.tick();
                      const zf::Label h660 = it659.label;
                      const zf::S t661 = it659.target;
                      const zf::Path hp689 = zf::Path::one(h660);
                      const zf::Path p690 = zf::Path::cat(p688, hp689);
                      zf::S s664;
                      zf::Key k701(1325383217);
                      k701.add(1095840113);
                      k701.add(t661);
                      k701.add(p690);
                      k701.add(a0);
                      k701.add(a1);
                      k701.add(b1);
                      if (!rt.look(k701, s664)) {
                        zf::Acc acc668(st);
                        for (zf::Arcs it665(st, t661); it665.next();) {
                          rt.tick();
                          const zf::Label h666 = it665.label;
                          const zf::S t667 = it665.target;
                          const zf::Path hp691 = zf::Path::one(h666);
                          const zf::Path p692 = zf::Path::cat(p690, hp691);
                          zf::S s670;
                          zf::Key k700(1971146521);
                          k700.add(1785351134);
                          k700.add(t667);
                          k700.add(p692);
                          k700.add(a0);
                          k700.add(a1);
                          k700.add(b1);
                          if (!rt.look(k700, s670)) {
                            zf::Acc acc674(st);
                            for (zf::Arcs it671(st, t667); it671.next();) {
                              rt.tick();
                              const zf::Label h672 = it671.label;
                              const zf::S t673 = it671.target;
                              const zf::Path hp693 = zf::Path::one(h672);
                              const zf::Path p694 = zf::Path::cat(p692, hp693);
                              zf::S s676;
                              zf::Key k699(1463680635);
                              k699.add(-1269916449);
                              k699.add(t673);
                              k699.add(p694);
                              k699.add(a0);
                              k699.add(a1);
                              k699.add(b1);
                              if (!rt.look(k699, s676)) {
                                zf::Acc acc680(st);
                                for (zf::Arcs it677(st, t673); it677.next();) {
                                  rt.tick();
                                  const zf::Label h678 = it677.label;
                                  const zf::S t679 = it677.target;
                                  const zf::Path hp695 = zf::Path::one(h678);
                                  const zf::Path p696 = zf::Path::cat(p694, hp695);
                                  const zf::Path p697 = zf::Path::cat(a0, p696);
                                  const zf::S s698 = r9(rt, p697, a1, t679, b1);
                                  const zf::S r681 = s698;
                                  acc680.add(r681);
                                }
                                s676 = acc680.done();
                                rt.keep(k699, s676);
                              }
                              const zf::S r675 = s676;
                              acc674.add(r675);
                            }
                            s670 = acc674.done();
                            rt.keep(k700, s670);
                          }
                          const zf::S r669 = s670;
                          acc668.add(r669);
                        }
                        s664 = acc668.done();
                        rt.keep(k701, s664);
                      }
                      const zf::S r663 = s664;
                      acc662.add(r663);
                    }
                    s658 = acc662.done();
                    rt.keep(k702, s658);
                  }
                  const zf::S r657 = s658;
                  acc656.add(r657);
                }
                s652 = acc656.done();
                rt.keep(k703, s652);
              }
              const zf::S r651 = s652;
              acc650.add(r651);
            }
            s646 = acc650.done();
            rt.keep(k704, s646);
          }
          const zf::S r645 = s646;
          acc644.add(r645);
        }
        s640 = acc644.done();
        rt.keep(k705, s640);
      }
      const zf::S r639 = s640;
      acc638.add(r639);
    }
    s633 = acc638.done();
  }
  res574 = zf::mat(st, zf::uni(zf::base(s575), zf::base(s633)));
  rt.keep(k573, res574);
  return res574;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k706(-11);
  k706.add(a0);
  k706.add(a1);
  k706.add(b0);
  zf::S res707;
  if (rt.look(k706, res707)) return res707;
  const zf::S s709 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p757 = zf::Path::cat(a0, K[3]);
  zf::S s708;
  {
    zf::Acc acc713(st);
    for (zf::Arcs it710(st, s709); it710.next();) {
      rt.tick();
      const zf::Label h711 = it710.label;
      const zf::S t712 = it710.target;
      zf::S s715;
      zf::Key k765(-350962034);
      k765.add(1525543311);
      k765.add(t712);
      k765.add(p757);
      k765.add(a1);
      if (!rt.look(k765, s715)) {
        zf::Acc acc719(st);
        for (zf::Arcs it716(st, t712); it716.next();) {
          rt.tick();
          const zf::Label h717 = it716.label;
          const zf::S t718 = it716.target;
          zf::S s721;
          zf::Key k764(-413654551);
          k764.add(-1163638570);
          k764.add(t718);
          k764.add(p757);
          k764.add(a1);
          if (!rt.look(k764, s721)) {
            zf::Acc acc725(st);
            for (zf::Arcs it722(st, t718); it722.next();) {
              rt.tick();
              const zf::Label h723 = it722.label;
              const zf::S t724 = it722.target;
              zf::S s727;
              zf::Key k763(-317388072);
              k763.add(705356211);
              k763.add(t724);
              k763.add(p757);
              k763.add(a1);
              if (!rt.look(k763, s727)) {
                zf::Acc acc731(st);
                for (zf::Arcs it728(st, t724); it728.next();) {
                  rt.tick();
                  const zf::Label h729 = it728.label;
                  const zf::S t730 = it728.target;
                  zf::S s733;
                  zf::Key k762(592134119);
                  k762.add(-536483724);
                  k762.add(t730);
                  k762.add(p757);
                  k762.add(a1);
                  if (!rt.look(k762, s733)) {
                    zf::Acc acc737(st);
                    for (zf::Arcs it734(st, t730); it734.next();) {
                      rt.tick();
                      const zf::Label h735 = it734.label;
                      const zf::S t736 = it734.target;
                      zf::S s739;
                      zf::Key k761(147626996);
                      k761.add(851048603);
                      k761.add(t736);
                      k761.add(p757);
                      k761.add(a1);
                      if (!rt.look(k761, s739)) {
                        zf::Acc acc743(st);
                        for (zf::Arcs it740(st, t736); it740.next();) {
                          rt.tick();
                          const zf::Label h741 = it740.label;
                          const zf::S t742 = it740.target;
                          zf::S s745;
                          zf::Key k760(1830345356);
                          k760.add(1352408456);
                          k760.add(t742);
                          k760.add(p757);
                          k760.add(a1);
                          if (!rt.look(k760, s745)) {
                            zf::Acc acc749(st);
                            for (zf::Arcs it746(st, t742); it746.next();) {
                              rt.tick();
                              const zf::Label h747 = it746.label;
                              const zf::S t748 = it746.target;
                              zf::S s751;
                              zf::Key k759(-1340360499);
                              k759.add(967197467);
                              k759.add(t748);
                              k759.add(p757);
                              k759.add(a1);
                              if (!rt.look(k759, s751)) {
                                zf::Acc acc755(st);
                                for (zf::Arcs it752(st, t748); it752.next();) {
                                  rt.tick();
                                  const zf::Label h753 = it752.label;
                                  const zf::S t754 = it752.target;
                                  const zf::S s758 = r14(rt, p757, a1, t754);
                                  const zf::S r756 = s758;
                                  acc755.add(r756);
                                }
                                s751 = acc755.done();
                                rt.keep(k759, s751);
                              }
                              const zf::S r750 = s751;
                              acc749.add(r750);
                            }
                            s745 = acc749.done();
                            rt.keep(k760, s745);
                          }
                          const zf::S r744 = s745;
                          acc743.add(r744);
                        }
                        s739 = acc743.done();
                        rt.keep(k761, s739);
                      }
                      const zf::S r738 = s739;
                      acc737.add(r738);
                    }
                    s733 = acc737.done();
                    rt.keep(k762, s733);
                  }
                  const zf::S r732 = s733;
                  acc731.add(r732);
                }
                s727 = acc731.done();
                rt.keep(k763, s727);
              }
              const zf::S r726 = s727;
              acc725.add(r726);
            }
            s721 = acc725.done();
            rt.keep(k764, s721);
          }
          const zf::S r720 = s721;
          acc719.add(r720);
        }
        s715 = acc719.done();
        rt.keep(k765, s715);
      }
      const zf::S r714 = s715;
      acc713.add(r714);
    }
    s708 = acc713.done();
  }
  const zf::S s767 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s766;
  {
    zf::Acc acc771(st);
    for (zf::Arcs it768(st, s767); it768.next();) {
      rt.tick();
      const zf::Label h769 = it768.label;
      const zf::S t770 = it768.target;
      const zf::Path hp815 = zf::Path::one(h769);
      zf::S s773;
      zf::Key k838(-1380286907);
      k838.add(196608268);
      k838.add(t770);
      k838.add(hp815);
      k838.add(a0);
      k838.add(a1);
      if (!rt.look(k838, s773)) {
        zf::Acc acc777(st);
        for (zf::Arcs it774(st, t770); it774.next();) {
          rt.tick();
          const zf::Label h775 = it774.label;
          const zf::S t776 = it774.target;
          const zf::Path hp816 = zf::Path::one(h775);
          const zf::Path p817 = zf::Path::cat(hp815, hp816);
          zf::S s779;
          zf::Key k837(-2139495484);
          k837.add(800051687);
          k837.add(t776);
          k837.add(p817);
          k837.add(a0);
          k837.add(a1);
          if (!rt.look(k837, s779)) {
            zf::Acc acc783(st);
            for (zf::Arcs it780(st, t776); it780.next();) {
              rt.tick();
              const zf::Label h781 = it780.label;
              const zf::S t782 = it780.target;
              const zf::Path hp818 = zf::Path::one(h781);
              const zf::Path p819 = zf::Path::cat(p817, hp818);
              zf::S s785;
              zf::Key k836(-1792577225);
              k836.add(-739218936);
              k836.add(t782);
              k836.add(p819);
              k836.add(a0);
              k836.add(a1);
              if (!rt.look(k836, s785)) {
                zf::Acc acc789(st);
                for (zf::Arcs it786(st, t782); it786.next();) {
                  rt.tick();
                  const zf::Label h787 = it786.label;
                  const zf::S t788 = it786.target;
                  const zf::Path hp820 = zf::Path::one(h787);
                  const zf::Path p821 = zf::Path::cat(p819, hp820);
                  zf::S s791;
                  zf::Key k835(-1171100502);
                  k835.add(2098149129);
                  k835.add(t788);
                  k835.add(p821);
                  k835.add(a0);
                  k835.add(a1);
                  if (!rt.look(k835, s791)) {
                    zf::Acc acc795(st);
                    for (zf::Arcs it792(st, t788); it792.next();) {
                      rt.tick();
                      const zf::Label h793 = it792.label;
                      const zf::S t794 = it792.target;
                      const zf::Path hp822 = zf::Path::one(h793);
                      const zf::Path p823 = zf::Path::cat(p821, hp822);
                      zf::S s797;
                      zf::Key k834(-1211551153);
                      k834.add(1968577574);
                      k834.add(t794);
                      k834.add(p823);
                      k834.add(a0);
                      k834.add(a1);
                      if (!rt.look(k834, s797)) {
                        zf::Acc acc801(st);
                        for (zf::Arcs it798(st, t794); it798.next();) {
                          rt.tick();
                          const zf::Label h799 = it798.label;
                          const zf::S t800 = it798.target;
                          const zf::Path hp824 = zf::Path::one(h799);
                          const zf::Path p825 = zf::Path::cat(p823, hp824);
                          zf::S s803;
                          zf::Key k833(-1852573905);
                          k833.add(-808894325);
                          k833.add(t800);
                          k833.add(p825);
                          k833.add(a0);
                          k833.add(a1);
                          if (!rt.look(k833, s803)) {
                            zf::Acc acc807(st);
                            for (zf::Arcs it804(st, t800); it804.next();) {
                              rt.tick();
                              const zf::Label h805 = it804.label;
                              const zf::S t806 = it804.target;
                              const zf::Path hp826 = zf::Path::one(h805);
                              const zf::Path p827 = zf::Path::cat(p825, hp826);
                              zf::S s809;
                              zf::Key k832(1904883521);
                              k832.add(1467665217);
                              k832.add(t806);
                              k832.add(p827);
                              k832.add(a0);
                              k832.add(a1);
                              if (!rt.look(k832, s809)) {
                                zf::Acc acc813(st);
                                for (zf::Arcs it810(st, t806); it810.next();) {
                                  rt.tick();
                                  const zf::Label h811 = it810.label;
                                  const zf::S t812 = it810.target;
                                  const zf::Path hp828 = zf::Path::one(h811);
                                  const zf::Path p829 = zf::Path::cat(p827, hp828);
                                  const zf::Path p830 = zf::Path::cat(a0, p829);
                                  const zf::S s831 = r10(rt, p830, a1, t812);
                                  const zf::S r814 = s831;
                                  acc813.add(r814);
                                }
                                s809 = acc813.done();
                                rt.keep(k832, s809);
                              }
                              const zf::S r808 = s809;
                              acc807.add(r808);
                            }
                            s803 = acc807.done();
                            rt.keep(k833, s803);
                          }
                          const zf::S r802 = s803;
                          acc801.add(r802);
                        }
                        s797 = acc801.done();
                        rt.keep(k834, s797);
                      }
                      const zf::S r796 = s797;
                      acc795.add(r796);
                    }
                    s791 = acc795.done();
                    rt.keep(k835, s791);
                  }
                  const zf::S r790 = s791;
                  acc789.add(r790);
                }
                s785 = acc789.done();
                rt.keep(k836, s785);
              }
              const zf::S r784 = s785;
              acc783.add(r784);
            }
            s779 = acc783.done();
            rt.keep(k837, s779);
          }
          const zf::S r778 = s779;
          acc777.add(r778);
        }
        s773 = acc777.done();
        rt.keep(k838, s773);
      }
      const zf::S r772 = s773;
      acc771.add(r772);
    }
    s766 = acc771.done();
  }
  res707 = zf::mat(st, zf::uni(zf::base(s708), zf::base(s766)));
  rt.keep(k706, res707);
  return res707;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k839(-12);
  k839.add(a0);
  k839.add(a1);
  k839.add(b0);
  zf::S res840;
  if (rt.look(k839, res840)) return res840;
  const zf::S s842 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p849 = zf::Path::cat(a0, K[3]);
  zf::S s841;
  {
    zf::Acc acc846(st);
    for (zf::Arcs it843(st, s842); it843.next();) {
      rt.tick();
      const zf::Label h844 = it843.label;
      const zf::S t845 = it843.target;
      zf::Key k848(11877728);
      k848.add(-440971184);
      k848.add(h844);
      k848.add(t845);
      k848.add(p849);
      k848.add(a1);
      zf::S r847;
      if (!rt.look(k848, r847)) {
        zf::S s850;
        zf::Key k906(288485148);
        k906.add(-113365276);
        k906.add(t845);
        k906.add(p849);
        k906.add(a1);
        if (!rt.look(k906, s850)) {
          zf::Acc acc854(st);
          for (zf::Arcs it851(st, t845); it851.next();) {
            rt.tick();
            const zf::Label h852 = it851.label;
            const zf::S t853 = it851.target;
            zf::Key k856(288485148);
            k856.add(113365275);
            k856.add(h852);
            k856.add(t853);
            k856.add(p849);
            k856.add(a1);
            zf::S r855;
            if (!rt.look(k856, r855)) {
              zf::S s857;
              zf::Key k905(913821709);
              k905.add(912899083);
              k905.add(t853);
              k905.add(p849);
              k905.add(a1);
              if (!rt.look(k905, s857)) {
                zf::Acc acc861(st);
                for (zf::Arcs it858(st, t853); it858.next();) {
                  rt.tick();
                  const zf::Label h859 = it858.label;
                  const zf::S t860 = it858.target;
                  zf::Key k863(913821709);
                  k863.add(-912899084);
                  k863.add(h859);
                  k863.add(t860);
                  k863.add(p849);
                  k863.add(a1);
                  zf::S r862;
                  if (!rt.look(k863, r862)) {
                    zf::S s864;
                    zf::Key k904(-615364055);
                    k904.add(2021190600);
                    k904.add(t860);
                    k904.add(p849);
                    k904.add(a1);
                    if (!rt.look(k904, s864)) {
                      zf::Acc acc868(st);
                      for (zf::Arcs it865(st, t860); it865.next();) {
                        rt.tick();
                        const zf::Label h866 = it865.label;
                        const zf::S t867 = it865.target;
                        zf::Key k870(-615364055);
                        k870.add(-2021190601);
                        k870.add(h866);
                        k870.add(t867);
                        k870.add(p849);
                        k870.add(a1);
                        zf::S r869;
                        if (!rt.look(k870, r869)) {
                          zf::S s871;
                          zf::Key k903(-297654772);
                          k903.add(-1168130821);
                          k903.add(t867);
                          k903.add(p849);
                          k903.add(a1);
                          if (!rt.look(k903, s871)) {
                            zf::Acc acc875(st);
                            for (zf::Arcs it872(st, t867); it872.next();) {
                              rt.tick();
                              const zf::Label h873 = it872.label;
                              const zf::S t874 = it872.target;
                              zf::Key k877(-297654772);
                              k877.add(1168130820);
                              k877.add(h873);
                              k877.add(t874);
                              k877.add(p849);
                              k877.add(a1);
                              zf::S r876;
                              if (!rt.look(k877, r876)) {
                                zf::S s878;
                                zf::Key k902(-823558935);
                                k902.add(1182305028);
                                k902.add(t874);
                                k902.add(p849);
                                k902.add(a1);
                                if (!rt.look(k902, s878)) {
                                  zf::Acc acc882(st);
                                  for (zf::Arcs it879(st, t874); it879.next();) {
                                    rt.tick();
                                    const zf::Label h880 = it879.label;
                                    const zf::S t881 = it879.target;
                                    zf::Key k884(-823558935);
                                    k884.add(-1182305029);
                                    k884.add(h880);
                                    k884.add(t881);
                                    k884.add(p849);
                                    k884.add(a1);
                                    zf::S r883;
                                    if (!rt.look(k884, r883)) {
                                      zf::S s885;
                                      zf::Key k901(1269861217);
                                      k901.add(-1148140670);
                                      k901.add(t881);
                                      k901.add(p849);
                                      k901.add(a1);
                                      if (!rt.look(k901, s885)) {
                                        zf::Acc acc889(st);
                                        for (zf::Arcs it886(st, t881); it886.next();) {
                                          rt.tick();
                                          const zf::Label h887 = it886.label;
                                          const zf::S t888 = it886.target;
                                          zf::Key k891(1269861217);
                                          k891.add(1148140669);
                                          k891.add(h887);
                                          k891.add(t888);
                                          k891.add(p849);
                                          k891.add(a1);
                                          zf::S r890;
                                          if (!rt.look(k891, r890)) {
                                            zf::S s892;
                                            zf::Key k900(326371296);
                                            k900.add(-2054498402);
                                            k900.add(t888);
                                            k900.add(p849);
                                            k900.add(a1);
                                            if (!rt.look(k900, s892)) {
                                              zf::Acc acc896(st);
                                              for (zf::Arcs it893(st, t888); it893.next();) {
                                                rt.tick();
                                                const zf::Label h894 = it893.label;
                                                const zf::S t895 = it893.target;
                                                zf::Key k898(326371296);
                                                k898.add(2054498401);
                                                k898.add(h894);
                                                k898.add(t895);
                                                k898.add(p849);
                                                k898.add(a1);
                                                zf::S r897;
                                                if (!rt.look(k898, r897)) {
                                                const zf::S s899 = r15(rt, p849, a1, t895);
                                                  r897 = s899;
                                                  rt.keep(k898, r897);
                                                }
                                                acc896.add(r897);
                                              }
                                              s892 = acc896.done();
                                              rt.keep(k900, s892);
                                            }
                                            r890 = s892;
                                            rt.keep(k891, r890);
                                          }
                                          acc889.add(r890);
                                        }
                                        s885 = acc889.done();
                                        rt.keep(k901, s885);
                                      }
                                      r883 = s885;
                                      rt.keep(k884, r883);
                                    }
                                    acc882.add(r883);
                                  }
                                  s878 = acc882.done();
                                  rt.keep(k902, s878);
                                }
                                r876 = s878;
                                rt.keep(k877, r876);
                              }
                              acc875.add(r876);
                            }
                            s871 = acc875.done();
                            rt.keep(k903, s871);
                          }
                          r869 = s871;
                          rt.keep(k870, r869);
                        }
                        acc868.add(r869);
                      }
                      s864 = acc868.done();
                      rt.keep(k904, s864);
                    }
                    r862 = s864;
                    rt.keep(k863, r862);
                  }
                  acc861.add(r862);
                }
                s857 = acc861.done();
                rt.keep(k905, s857);
              }
              r855 = s857;
              rt.keep(k856, r855);
            }
            acc854.add(r855);
          }
          s850 = acc854.done();
          rt.keep(k906, s850);
        }
        r847 = s850;
        rt.keep(k848, r847);
      }
      acc846.add(r847);
    }
    s841 = acc846.done();
  }
  const zf::S s908 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s907;
  {
    zf::Acc acc912(st);
    for (zf::Arcs it909(st, s908); it909.next();) {
      rt.tick();
      const zf::Label h910 = it909.label;
      const zf::S t911 = it909.target;
      zf::Key k914(497902805);
      k914.add(783073506);
      k914.add(h910);
      k914.add(t911);
      k914.add(a0);
      k914.add(a1);
      zf::S r913;
      if (!rt.look(k914, r913)) {
        const zf::Path hp922 = zf::Path::one(h910);
        zf::S s915;
        zf::Key k987(339674031);
        k987.add(460316548);
        k987.add(t911);
        k987.add(hp922);
        k987.add(a0);
        k987.add(a1);
        if (!rt.look(k987, s915)) {
          zf::Acc acc919(st);
          for (zf::Arcs it916(st, t911); it916.next();) {
            rt.tick();
            const zf::Label h917 = it916.label;
            const zf::S t918 = it916.target;
            zf::Key k921(339674031);
            k921.add(-460316549);
            k921.add(h917);
            k921.add(t918);
            k921.add(hp922);
            k921.add(a0);
            k921.add(a1);
            zf::S r920;
            if (!rt.look(k921, r920)) {
              const zf::Path hp930 = zf::Path::one(h917);
              const zf::Path p931 = zf::Path::cat(hp922, hp930);
              zf::S s923;
              zf::Key k986(2003855521);
              k986.add(1820872714);
              k986.add(t918);
              k986.add(p931);
              k986.add(a0);
              k986.add(a1);
              if (!rt.look(k986, s923)) {
                zf::Acc acc927(st);
                for (zf::Arcs it924(st, t918); it924.next();) {
                  rt.tick();
                  const zf::Label h925 = it924.label;
                  const zf::S t926 = it924.target;
                  zf::Key k929(2003855521);
                  k929.add(-1820872715);
                  k929.add(h925);
                  k929.add(t926);
                  k929.add(p931);
                  k929.add(a0);
                  k929.add(a1);
                  zf::S r928;
                  if (!rt.look(k929, r928)) {
                    const zf::Path hp939 = zf::Path::one(h925);
                    const zf::Path p940 = zf::Path::cat(p931, hp939);
                    zf::S s932;
                    zf::Key k985(-1144188998);
                    k985.add(239749308);
                    k985.add(t926);
                    k985.add(p940);
                    k985.add(a0);
                    k985.add(a1);
                    if (!rt.look(k985, s932)) {
                      zf::Acc acc936(st);
                      for (zf::Arcs it933(st, t926); it933.next();) {
                        rt.tick();
                        const zf::Label h934 = it933.label;
                        const zf::S t935 = it933.target;
                        zf::Key k938(-1144188998);
                        k938.add(-239749309);
                        k938.add(h934);
                        k938.add(t935);
                        k938.add(p940);
                        k938.add(a0);
                        k938.add(a1);
                        zf::S r937;
                        if (!rt.look(k938, r937)) {
                          const zf::Path hp948 = zf::Path::one(h934);
                          const zf::Path p949 = zf::Path::cat(p940, hp948);
                          zf::S s941;
                          zf::Key k984(2110017367);
                          k984.add(-1485906966);
                          k984.add(t935);
                          k984.add(p949);
                          k984.add(a0);
                          k984.add(a1);
                          if (!rt.look(k984, s941)) {
                            zf::Acc acc945(st);
                            for (zf::Arcs it942(st, t935); it942.next();) {
                              rt.tick();
                              const zf::Label h943 = it942.label;
                              const zf::S t944 = it942.target;
                              zf::Key k947(2110017367);
                              k947.add(1485906965);
                              k947.add(h943);
                              k947.add(t944);
                              k947.add(p949);
                              k947.add(a0);
                              k947.add(a1);
                              zf::S r946;
                              if (!rt.look(k947, r946)) {
                                const zf::Path hp957 = zf::Path::one(h943);
                                const zf::Path p958 = zf::Path::cat(p949, hp957);
                                zf::S s950;
                                zf::Key k983(-2091272748);
                                k983.add(1465218686);
                                k983.add(t944);
                                k983.add(p958);
                                k983.add(a0);
                                k983.add(a1);
                                if (!rt.look(k983, s950)) {
                                  zf::Acc acc954(st);
                                  for (zf::Arcs it951(st, t944); it951.next();) {
                                    rt.tick();
                                    const zf::Label h952 = it951.label;
                                    const zf::S t953 = it951.target;
                                    zf::Key k956(-2091272748);
                                    k956.add(-1465218687);
                                    k956.add(h952);
                                    k956.add(t953);
                                    k956.add(p958);
                                    k956.add(a0);
                                    k956.add(a1);
                                    zf::S r955;
                                    if (!rt.look(k956, r955)) {
                                      const zf::Path hp966 = zf::Path::one(h952);
                                      const zf::Path p967 = zf::Path::cat(p958, hp966);
                                      zf::S s959;
                                      zf::Key k982(-1690039660);
                                      k982.add(-71325416);
                                      k982.add(t953);
                                      k982.add(p967);
                                      k982.add(a0);
                                      k982.add(a1);
                                      if (!rt.look(k982, s959)) {
                                        zf::Acc acc963(st);
                                        for (zf::Arcs it960(st, t953); it960.next();) {
                                          rt.tick();
                                          const zf::Label h961 = it960.label;
                                          const zf::S t962 = it960.target;
                                          zf::Key k965(-1690039660);
                                          k965.add(71325415);
                                          k965.add(h961);
                                          k965.add(t962);
                                          k965.add(p967);
                                          k965.add(a0);
                                          k965.add(a1);
                                          zf::S r964;
                                          if (!rt.look(k965, r964)) {
                                            const zf::Path hp975 = zf::Path::one(h961);
                                            const zf::Path p976 = zf::Path::cat(p967, hp975);
                                            zf::S s968;
                                            zf::Key k981(-336858475);
                                            k981.add(344561344);
                                            k981.add(t962);
                                            k981.add(p976);
                                            k981.add(a0);
                                            k981.add(a1);
                                            if (!rt.look(k981, s968)) {
                                              zf::Acc acc972(st);
                                              for (zf::Arcs it969(st, t962); it969.next();) {
                                                rt.tick();
                                                const zf::Label h970 = it969.label;
                                                const zf::S t971 = it969.target;
                                                zf::Key k974(-336858475);
                                                k974.add(-344561345);
                                                k974.add(h970);
                                                k974.add(t971);
                                                k974.add(p976);
                                                k974.add(a0);
                                                k974.add(a1);
                                                zf::S r973;
                                                if (!rt.look(k974, r973)) {
                                                const zf::Path hp977 = zf::Path::one(h970);
                                                const zf::Path p978 = zf::Path::cat(p976, hp977);
                                                const zf::Path p979 = zf::Path::cat(a0, p978);
                                                const zf::S s980 = r11(rt, p979, a1, t971);
                                                  r973 = s980;
                                                  rt.keep(k974, r973);
                                                }
                                                acc972.add(r973);
                                              }
                                              s968 = acc972.done();
                                              rt.keep(k981, s968);
                                            }
                                            r964 = s968;
                                            rt.keep(k965, r964);
                                          }
                                          acc963.add(r964);
                                        }
                                        s959 = acc963.done();
                                        rt.keep(k982, s959);
                                      }
                                      r955 = s959;
                                      rt.keep(k956, r955);
                                    }
                                    acc954.add(r955);
                                  }
                                  s950 = acc954.done();
                                  rt.keep(k983, s950);
                                }
                                r946 = s950;
                                rt.keep(k947, r946);
                              }
                              acc945.add(r946);
                            }
                            s941 = acc945.done();
                            rt.keep(k984, s941);
                          }
                          r937 = s941;
                          rt.keep(k938, r937);
                        }
                        acc936.add(r937);
                      }
                      s932 = acc936.done();
                      rt.keep(k985, s932);
                    }
                    r928 = s932;
                    rt.keep(k929, r928);
                  }
                  acc927.add(r928);
                }
                s923 = acc927.done();
                rt.keep(k986, s923);
              }
              r920 = s923;
              rt.keep(k921, r920);
            }
            acc919.add(r920);
          }
          s915 = acc919.done();
          rt.keep(k987, s915);
        }
        r913 = s915;
        rt.keep(k914, r913);
      }
      acc912.add(r913);
    }
    s907 = acc912.done();
  }
  res840 = zf::mat(st, zf::uni(zf::base(s841), zf::base(s907)));
  rt.keep(k839, res840);
  return res840;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k988(-13);
  k988.add(a0);
  k988.add(a1);
  k988.add(a2);
  k988.add(b0);
  zf::S res989;
  if (rt.look(k988, res989)) return res989;
  const zf::S s991 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p998 = zf::Path::cat(a0, K[3]);
  zf::S s990;
  {
    zf::Acc acc995(st);
    for (zf::Arcs it992(st, s991); it992.next();) {
      rt.tick();
      const zf::Label h993 = it992.label;
      const zf::S t994 = it992.target;
      zf::Key k997(665706456);
      k997.add(-365379435);
      k997.add(h993);
      k997.add(t994);
      k997.add(p998);
      k997.add(a1);
      k997.add(a2);
      zf::S r996;
      if (!rt.look(k997, r996)) {
        zf::S s999;
        zf::Key k1055(345935740);
        k1055.add(1920412454);
        k1055.add(t994);
        k1055.add(p998);
        k1055.add(a1);
        k1055.add(a2);
        if (!rt.look(k1055, s999)) {
          zf::Acc acc1003(st);
          for (zf::Arcs it1000(st, t994); it1000.next();) {
            rt.tick();
            const zf::Label h1001 = it1000.label;
            const zf::S t1002 = it1000.target;
            zf::Key k1005(345935740);
            k1005.add(-1920412455);
            k1005.add(h1001);
            k1005.add(t1002);
            k1005.add(p998);
            k1005.add(a1);
            k1005.add(a2);
            zf::S r1004;
            if (!rt.look(k1005, r1004)) {
              zf::S s1006;
              zf::Key k1054(1082013526);
              k1054.add(-681771109);
              k1054.add(t1002);
              k1054.add(p998);
              k1054.add(a1);
              k1054.add(a2);
              if (!rt.look(k1054, s1006)) {
                zf::Acc acc1010(st);
                for (zf::Arcs it1007(st, t1002); it1007.next();) {
                  rt.tick();
                  const zf::Label h1008 = it1007.label;
                  const zf::S t1009 = it1007.target;
                  zf::Key k1012(1082013526);
                  k1012.add(681771108);
                  k1012.add(h1008);
                  k1012.add(t1009);
                  k1012.add(p998);
                  k1012.add(a1);
                  k1012.add(a2);
                  zf::S r1011;
                  if (!rt.look(k1012, r1011)) {
                    zf::S s1013;
                    zf::Key k1053(-2141253928);
                    k1053.add(732794022);
                    k1053.add(t1009);
                    k1053.add(p998);
                    k1053.add(a1);
                    k1053.add(a2);
                    if (!rt.look(k1053, s1013)) {
                      zf::Acc acc1017(st);
                      for (zf::Arcs it1014(st, t1009); it1014.next();) {
                        rt.tick();
                        const zf::Label h1015 = it1014.label;
                        const zf::S t1016 = it1014.target;
                        zf::Key k1019(-2141253928);
                        k1019.add(-732794023);
                        k1019.add(h1015);
                        k1019.add(t1016);
                        k1019.add(p998);
                        k1019.add(a1);
                        k1019.add(a2);
                        zf::S r1018;
                        if (!rt.look(k1019, r1018)) {
                          zf::S s1020;
                          zf::Key k1052(-46277132);
                          k1052.add(-504517209);
                          k1052.add(t1016);
                          k1052.add(p998);
                          k1052.add(a1);
                          k1052.add(a2);
                          if (!rt.look(k1052, s1020)) {
                            zf::Acc acc1024(st);
                            for (zf::Arcs it1021(st, t1016); it1021.next();) {
                              rt.tick();
                              const zf::Label h1022 = it1021.label;
                              const zf::S t1023 = it1021.target;
                              zf::Key k1026(-46277132);
                              k1026.add(504517208);
                              k1026.add(h1022);
                              k1026.add(t1023);
                              k1026.add(p998);
                              k1026.add(a1);
                              k1026.add(a2);
                              zf::S r1025;
                              if (!rt.look(k1026, r1025)) {
                                zf::S s1027;
                                zf::Key k1051(1846806573);
                                k1051.add(1751700094);
                                k1051.add(t1023);
                                k1051.add(p998);
                                k1051.add(a1);
                                k1051.add(a2);
                                if (!rt.look(k1051, s1027)) {
                                  zf::Acc acc1031(st);
                                  for (zf::Arcs it1028(st, t1023); it1028.next();) {
                                    rt.tick();
                                    const zf::Label h1029 = it1028.label;
                                    const zf::S t1030 = it1028.target;
                                    zf::Key k1033(1846806573);
                                    k1033.add(-1751700095);
                                    k1033.add(h1029);
                                    k1033.add(t1030);
                                    k1033.add(p998);
                                    k1033.add(a1);
                                    k1033.add(a2);
                                    zf::S r1032;
                                    if (!rt.look(k1033, r1032)) {
                                      zf::S s1034;
                                      zf::Key k1050(-1123940549);
                                      k1050.add(-1677343294);
                                      k1050.add(t1030);
                                      k1050.add(p998);
                                      k1050.add(a1);
                                      k1050.add(a2);
                                      if (!rt.look(k1050, s1034)) {
                                        zf::Acc acc1038(st);
                                        for (zf::Arcs it1035(st, t1030); it1035.next();) {
                                          rt.tick();
                                          const zf::Label h1036 = it1035.label;
                                          const zf::S t1037 = it1035.target;
                                          zf::Key k1040(-1123940549);
                                          k1040.add(1677343293);
                                          k1040.add(h1036);
                                          k1040.add(t1037);
                                          k1040.add(p998);
                                          k1040.add(a1);
                                          k1040.add(a2);
                                          zf::S r1039;
                                          if (!rt.look(k1040, r1039)) {
                                            zf::S s1041;
                                            zf::Key k1049(67555427);
                                            k1049.add(-498979612);
                                            k1049.add(t1037);
                                            k1049.add(p998);
                                            k1049.add(a1);
                                            k1049.add(a2);
                                            if (!rt.look(k1049, s1041)) {
                                              zf::Acc acc1045(st);
                                              for (zf::Arcs it1042(st, t1037); it1042.next();) {
                                                rt.tick();
                                                const zf::Label h1043 = it1042.label;
                                                const zf::S t1044 = it1042.target;
                                                zf::Key k1047(67555427);
                                                k1047.add(498979611);
                                                k1047.add(h1043);
                                                k1047.add(t1044);
                                                k1047.add(p998);
                                                k1047.add(a1);
                                                k1047.add(a2);
                                                zf::S r1046;
                                                if (!rt.look(k1047, r1046)) {
                                                const zf::S s1048 = r16(rt, p998, a1, a2, t1044);
                                                  r1046 = s1048;
                                                  rt.keep(k1047, r1046);
                                                }
                                                acc1045.add(r1046);
                                              }
                                              s1041 = acc1045.done();
                                              rt.keep(k1049, s1041);
                                            }
                                            r1039 = s1041;
                                            rt.keep(k1040, r1039);
                                          }
                                          acc1038.add(r1039);
                                        }
                                        s1034 = acc1038.done();
                                        rt.keep(k1050, s1034);
                                      }
                                      r1032 = s1034;
                                      rt.keep(k1033, r1032);
                                    }
                                    acc1031.add(r1032);
                                  }
                                  s1027 = acc1031.done();
                                  rt.keep(k1051, s1027);
                                }
                                r1025 = s1027;
                                rt.keep(k1026, r1025);
                              }
                              acc1024.add(r1025);
                            }
                            s1020 = acc1024.done();
                            rt.keep(k1052, s1020);
                          }
                          r1018 = s1020;
                          rt.keep(k1019, r1018);
                        }
                        acc1017.add(r1018);
                      }
                      s1013 = acc1017.done();
                      rt.keep(k1053, s1013);
                    }
                    r1011 = s1013;
                    rt.keep(k1012, r1011);
                  }
                  acc1010.add(r1011);
                }
                s1006 = acc1010.done();
                rt.keep(k1054, s1006);
              }
              r1004 = s1006;
              rt.keep(k1005, r1004);
            }
            acc1003.add(r1004);
          }
          s999 = acc1003.done();
          rt.keep(k1055, s999);
        }
        r996 = s999;
        rt.keep(k997, r996);
      }
      acc995.add(r996);
    }
    s990 = acc995.done();
  }
  const zf::S s1057 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s1056;
  {
    zf::Acc acc1061(st);
    for (zf::Arcs it1058(st, s1057); it1058.next();) {
      rt.tick();
      const zf::Label h1059 = it1058.label;
      const zf::S t1060 = it1058.target;
      zf::Key k1063(502596674);
      k1063.add(1694799034);
      k1063.add(h1059);
      k1063.add(t1060);
      k1063.add(a0);
      k1063.add(a1);
      k1063.add(a2);
      zf::S r1062;
      if (!rt.look(k1063, r1062)) {
        const zf::Path hp1071 = zf::Path::one(h1059);
        zf::S s1064;
        zf::Key k1136(29735873);
        k1136.add(-982855445);
        k1136.add(t1060);
        k1136.add(hp1071);
        k1136.add(a0);
        k1136.add(a1);
        k1136.add(a2);
        if (!rt.look(k1136, s1064)) {
          zf::Acc acc1068(st);
          for (zf::Arcs it1065(st, t1060); it1065.next();) {
            rt.tick();
            const zf::Label h1066 = it1065.label;
            const zf::S t1067 = it1065.target;
            zf::Key k1070(29735873);
            k1070.add(982855444);
            k1070.add(h1066);
            k1070.add(t1067);
            k1070.add(hp1071);
            k1070.add(a0);
            k1070.add(a1);
            k1070.add(a2);
            zf::S r1069;
            if (!rt.look(k1070, r1069)) {
              const zf::Path hp1079 = zf::Path::one(h1066);
              const zf::Path p1080 = zf::Path::cat(hp1071, hp1079);
              zf::S s1072;
              zf::Key k1135(844619790);
              k1135.add(2019585663);
              k1135.add(t1067);
              k1135.add(p1080);
              k1135.add(a0);
              k1135.add(a1);
              k1135.add(a2);
              if (!rt.look(k1135, s1072)) {
                zf::Acc acc1076(st);
                for (zf::Arcs it1073(st, t1067); it1073.next();) {
                  rt.tick();
                  const zf::Label h1074 = it1073.label;
                  const zf::S t1075 = it1073.target;
                  zf::Key k1078(844619790);
                  k1078.add(-2019585664);
                  k1078.add(h1074);
                  k1078.add(t1075);
                  k1078.add(p1080);
                  k1078.add(a0);
                  k1078.add(a1);
                  k1078.add(a2);
                  zf::S r1077;
                  if (!rt.look(k1078, r1077)) {
                    const zf::Path hp1088 = zf::Path::one(h1074);
                    const zf::Path p1089 = zf::Path::cat(p1080, hp1088);
                    zf::S s1081;
                    zf::Key k1134(753397049);
                    k1134.add(-1603348485);
                    k1134.add(t1075);
                    k1134.add(p1089);
                    k1134.add(a0);
                    k1134.add(a1);
                    k1134.add(a2);
                    if (!rt.look(k1134, s1081)) {
                      zf::Acc acc1085(st);
                      for (zf::Arcs it1082(st, t1075); it1082.next();) {
                        rt.tick();
                        const zf::Label h1083 = it1082.label;
                        const zf::S t1084 = it1082.target;
                        zf::Key k1087(753397049);
                        k1087.add(1603348484);
                        k1087.add(h1083);
                        k1087.add(t1084);
                        k1087.add(p1089);
                        k1087.add(a0);
                        k1087.add(a1);
                        k1087.add(a2);
                        zf::S r1086;
                        if (!rt.look(k1087, r1086)) {
                          const zf::Path hp1097 = zf::Path::one(h1083);
                          const zf::Path p1098 = zf::Path::cat(p1089, hp1097);
                          zf::S s1090;
                          zf::Key k1133(-1256295254);
                          k1133.add(1188543015);
                          k1133.add(t1084);
                          k1133.add(p1098);
                          k1133.add(a0);
                          k1133.add(a1);
                          k1133.add(a2);
                          if (!rt.look(k1133, s1090)) {
                            zf::Acc acc1094(st);
                            for (zf::Arcs it1091(st, t1084); it1091.next();) {
                              rt.tick();
                              const zf::Label h1092 = it1091.label;
                              const zf::S t1093 = it1091.target;
                              zf::Key k1096(-1256295254);
                              k1096.add(-1188543016);
                              k1096.add(h1092);
                              k1096.add(t1093);
                              k1096.add(p1098);
                              k1096.add(a0);
                              k1096.add(a1);
                              k1096.add(a2);
                              zf::S r1095;
                              if (!rt.look(k1096, r1095)) {
                                const zf::Path hp1106 = zf::Path::one(h1092);
                                const zf::Path p1107 = zf::Path::cat(p1098, hp1106);
                                zf::S s1099;
                                zf::Key k1132(1825264475);
                                k1132.add(1786817189);
                                k1132.add(t1093);
                                k1132.add(p1107);
                                k1132.add(a0);
                                k1132.add(a1);
                                k1132.add(a2);
                                if (!rt.look(k1132, s1099)) {
                                  zf::Acc acc1103(st);
                                  for (zf::Arcs it1100(st, t1093); it1100.next();) {
                                    rt.tick();
                                    const zf::Label h1101 = it1100.label;
                                    const zf::S t1102 = it1100.target;
                                    zf::Key k1105(1825264475);
                                    k1105.add(-1786817190);
                                    k1105.add(h1101);
                                    k1105.add(t1102);
                                    k1105.add(p1107);
                                    k1105.add(a0);
                                    k1105.add(a1);
                                    k1105.add(a2);
                                    zf::S r1104;
                                    if (!rt.look(k1105, r1104)) {
                                      const zf::Path hp1115 = zf::Path::one(h1101);
                                      const zf::Path p1116 = zf::Path::cat(p1107, hp1115);
                                      zf::S s1108;
                                      zf::Key k1131(-1560354280);
                                      k1131.add(530372045);
                                      k1131.add(t1102);
                                      k1131.add(p1116);
                                      k1131.add(a0);
                                      k1131.add(a1);
                                      k1131.add(a2);
                                      if (!rt.look(k1131, s1108)) {
                                        zf::Acc acc1112(st);
                                        for (zf::Arcs it1109(st, t1102); it1109.next();) {
                                          rt.tick();
                                          const zf::Label h1110 = it1109.label;
                                          const zf::S t1111 = it1109.target;
                                          zf::Key k1114(-1560354280);
                                          k1114.add(-530372046);
                                          k1114.add(h1110);
                                          k1114.add(t1111);
                                          k1114.add(p1116);
                                          k1114.add(a0);
                                          k1114.add(a1);
                                          k1114.add(a2);
                                          zf::S r1113;
                                          if (!rt.look(k1114, r1113)) {
                                            const zf::Path hp1124 = zf::Path::one(h1110);
                                            const zf::Path p1125 = zf::Path::cat(p1116, hp1124);
                                            zf::S s1117;
                                            zf::Key k1130(48132540);
                                            k1130.add(-471935601);
                                            k1130.add(t1111);
                                            k1130.add(p1125);
                                            k1130.add(a0);
                                            k1130.add(a1);
                                            k1130.add(a2);
                                            if (!rt.look(k1130, s1117)) {
                                              zf::Acc acc1121(st);
                                              for (zf::Arcs it1118(st, t1111); it1118.next();) {
                                                rt.tick();
                                                const zf::Label h1119 = it1118.label;
                                                const zf::S t1120 = it1118.target;
                                                zf::Key k1123(48132540);
                                                k1123.add(471935600);
                                                k1123.add(h1119);
                                                k1123.add(t1120);
                                                k1123.add(p1125);
                                                k1123.add(a0);
                                                k1123.add(a1);
                                                k1123.add(a2);
                                                zf::S r1122;
                                                if (!rt.look(k1123, r1122)) {
                                                const zf::Path hp1126 = zf::Path::one(h1119);
                                                const zf::Path p1127 = zf::Path::cat(p1125, hp1126);
                                                const zf::Path p1128 = zf::Path::cat(a0, p1127);
                                                const zf::S s1129 = r12(rt, p1128, a1, a2, t1120);
                                                  r1122 = s1129;
                                                  rt.keep(k1123, r1122);
                                                }
                                                acc1121.add(r1122);
                                              }
                                              s1117 = acc1121.done();
                                              rt.keep(k1130, s1117);
                                            }
                                            r1113 = s1117;
                                            rt.keep(k1114, r1113);
                                          }
                                          acc1112.add(r1113);
                                        }
                                        s1108 = acc1112.done();
                                        rt.keep(k1131, s1108);
                                      }
                                      r1104 = s1108;
                                      rt.keep(k1105, r1104);
                                    }
                                    acc1103.add(r1104);
                                  }
                                  s1099 = acc1103.done();
                                  rt.keep(k1132, s1099);
                                }
                                r1095 = s1099;
                                rt.keep(k1096, r1095);
                              }
                              acc1094.add(r1095);
                            }
                            s1090 = acc1094.done();
                            rt.keep(k1133, s1090);
                          }
                          r1086 = s1090;
                          rt.keep(k1087, r1086);
                        }
                        acc1085.add(r1086);
                      }
                      s1081 = acc1085.done();
                      rt.keep(k1134, s1081);
                    }
                    r1077 = s1081;
                    rt.keep(k1078, r1077);
                  }
                  acc1076.add(r1077);
                }
                s1072 = acc1076.done();
                rt.keep(k1135, s1072);
              }
              r1069 = s1072;
              rt.keep(k1070, r1069);
            }
            acc1068.add(r1069);
          }
          s1064 = acc1068.done();
          rt.keep(k1136, s1064);
        }
        r1062 = s1064;
        rt.keep(k1063, r1062);
      }
      acc1061.add(r1062);
    }
    s1056 = acc1061.done();
  }
  res989 = zf::mat(st, zf::uni(zf::base(s990), zf::base(s1056)));
  rt.keep(k988, res989);
  return res989;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1137(-14);
  k1137.add(a0);
  k1137.add(a1);
  k1137.add(b0);
  k1137.add(b1);
  zf::S res1138;
  if (rt.look(k1137, res1138)) return res1138;
  const zf::S s1139 = r8(rt, a0, K[4], K[1]);
  res1138 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s1139), zf::base(b1)), a1), a0));
  rt.keep(k1137, res1138);
  return res1138;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1140(-15);
  k1140.add(a0);
  k1140.add(a1);
  k1140.add(b0);
  zf::S res1141;
  if (rt.look(k1140, res1141)) return res1141;
  const zf::S s1142 = st.unwrap(L[0], K[1]);
  const zf::S s1143 = st.unwrap(b0, K[5]);
  const zf::S s1144 = r17(rt, K[0], a1, a0, zf::mat(st, zf::sub(zf::base(s1142), zf::base(s1143))), b0);
  res1141 = s1144;
  rt.keep(k1140, res1141);
  return res1141;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1145(-16);
  k1145.add(a0);
  k1145.add(a1);
  k1145.add(b0);
  zf::S res1146;
  if (rt.look(k1145, res1146)) return res1146;
  const zf::S s1147 = r18(rt, K[0], a1, a0, b0);
  res1146 = s1147;
  rt.keep(k1145, res1146);
  return res1146;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1148(-17);
  k1148.add(a0);
  k1148.add(a1);
  k1148.add(a2);
  k1148.add(b0);
  zf::S res1149;
  if (rt.look(k1148, res1149)) return res1149;
  const zf::S s1150 = st.unwrap(L[2], a1);
  const zf::S s1151 = st.unwrap(s1150, a0);
  const zf::S s1152 = st.unwrap(L[2], a2);
  const zf::S s1153 = st.unwrap(s1152, a0);
  const zf::S s1154 = st.unwrap(L[3], a2);
  const zf::S s1155 = st.unwrap(s1154, a0);
  const zf::S s1156 = st.unwrap(L[3], a1);
  const zf::S s1157 = st.unwrap(s1156, a0);
  res1149 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, a0), a1)), zf::mat(st, zf::wrap(zf::single(st, a2), a0)), zf::mat(st, zf::cat(zf::base(s1151), s1153)), zf::mat(st, zf::cat(zf::base(s1151), s1155)), zf::mat(st, zf::cat(zf::base(s1157), s1153)), zf::mat(st, zf::cat(zf::base(s1157), s1155))}));
  rt.keep(k1148, res1149);
  return res1149;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1158(-18);
  k1158.add(a0);
  k1158.add(a1);
  k1158.add(a2);
  k1158.add(b0);
  k1158.add(b1);
  zf::S res1159;
  if (rt.look(k1158, res1159)) return res1159;
  const zf::S s1161 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1209 = zf::Path::cat(a0, K[3]);
  zf::S s1160;
  {
    zf::Acc acc1165(st);
    for (zf::Arcs it1162(st, s1161); it1162.next();) {
      rt.tick();
      const zf::Label h1163 = it1162.label;
      const zf::S t1164 = it1162.target;
      zf::S s1167;
      zf::Key k1217(-849632381);
      k1217.add(-1447613732);
      k1217.add(t1164);
      k1217.add(p1209);
      k1217.add(a1);
      k1217.add(a2);
      k1217.add(b1);
      if (!rt.look(k1217, s1167)) {
        zf::Acc acc1171(st);
        for (zf::Arcs it1168(st, t1164); it1168.next();) {
          rt.tick();
          const zf::Label h1169 = it1168.label;
          const zf::S t1170 = it1168.target;
          zf::S s1173;
          zf::Key k1216(-392028505);
          k1216.add(517817780);
          k1216.add(t1170);
          k1216.add(p1209);
          k1216.add(a1);
          k1216.add(a2);
          k1216.add(b1);
          if (!rt.look(k1216, s1173)) {
            zf::Acc acc1177(st);
            for (zf::Arcs it1174(st, t1170); it1174.next();) {
              rt.tick();
              const zf::Label h1175 = it1174.label;
              const zf::S t1176 = it1174.target;
              zf::S s1179;
              zf::Key k1215(-77126011);
              k1215.add(2074218362);
              k1215.add(t1176);
              k1215.add(p1209);
              k1215.add(a1);
              k1215.add(a2);
              k1215.add(b1);
              if (!rt.look(k1215, s1179)) {
                zf::Acc acc1183(st);
                for (zf::Arcs it1180(st, t1176); it1180.next();) {
                  rt.tick();
                  const zf::Label h1181 = it1180.label;
                  const zf::S t1182 = it1180.target;
                  zf::S s1185;
                  zf::Key k1214(-18259313);
                  k1214.add(586102094);
                  k1214.add(t1182);
                  k1214.add(p1209);
                  k1214.add(a1);
                  k1214.add(a2);
                  k1214.add(b1);
                  if (!rt.look(k1214, s1185)) {
                    zf::Acc acc1189(st);
                    for (zf::Arcs it1186(st, t1182); it1186.next();) {
                      rt.tick();
                      const zf::Label h1187 = it1186.label;
                      const zf::S t1188 = it1186.target;
                      zf::S s1191;
                      zf::Key k1213(-1120383245);
                      k1213.add(1179633360);
                      k1213.add(t1188);
                      k1213.add(p1209);
                      k1213.add(a1);
                      k1213.add(a2);
                      k1213.add(b1);
                      if (!rt.look(k1213, s1191)) {
                        zf::Acc acc1195(st);
                        for (zf::Arcs it1192(st, t1188); it1192.next();) {
                          rt.tick();
                          const zf::Label h1193 = it1192.label;
                          const zf::S t1194 = it1192.target;
                          zf::S s1197;
                          zf::Key k1212(1210816957);
                          k1212.add(-2061810144);
                          k1212.add(t1194);
                          k1212.add(p1209);
                          k1212.add(a1);
                          k1212.add(a2);
                          k1212.add(b1);
                          if (!rt.look(k1212, s1197)) {
                            zf::Acc acc1201(st);
                            for (zf::Arcs it1198(st, t1194); it1198.next();) {
                              rt.tick();
                              const zf::Label h1199 = it1198.label;
                              const zf::S t1200 = it1198.target;
                              zf::S s1203;
                              zf::Key k1211(1039463853);
                              k1211.add(-1814882338);
                              k1211.add(t1200);
                              k1211.add(p1209);
                              k1211.add(a1);
                              k1211.add(a2);
                              k1211.add(b1);
                              if (!rt.look(k1211, s1203)) {
                                zf::Acc acc1207(st);
                                for (zf::Arcs it1204(st, t1200); it1204.next();) {
                                  rt.tick();
                                  const zf::Label h1205 = it1204.label;
                                  const zf::S t1206 = it1204.target;
                                  const zf::S s1210 = r19(rt, p1209, a1, a2, t1206, b1);
                                  const zf::S r1208 = s1210;
                                  acc1207.add(r1208);
                                }
                                s1203 = acc1207.done();
                                rt.keep(k1211, s1203);
                              }
                              const zf::S r1202 = s1203;
                              acc1201.add(r1202);
                            }
                            s1197 = acc1201.done();
                            rt.keep(k1212, s1197);
                          }
                          const zf::S r1196 = s1197;
                          acc1195.add(r1196);
                        }
                        s1191 = acc1195.done();
                        rt.keep(k1213, s1191);
                      }
                      const zf::S r1190 = s1191;
                      acc1189.add(r1190);
                    }
                    s1185 = acc1189.done();
                    rt.keep(k1214, s1185);
                  }
                  const zf::S r1184 = s1185;
                  acc1183.add(r1184);
                }
                s1179 = acc1183.done();
                rt.keep(k1215, s1179);
              }
              const zf::S r1178 = s1179;
              acc1177.add(r1178);
            }
            s1173 = acc1177.done();
            rt.keep(k1216, s1173);
          }
          const zf::S r1172 = s1173;
          acc1171.add(r1172);
        }
        s1167 = acc1171.done();
        rt.keep(k1217, s1167);
      }
      const zf::S r1166 = s1167;
      acc1165.add(r1166);
    }
    s1160 = acc1165.done();
  }
  const zf::S s1219 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s1218;
  {
    zf::Acc acc1223(st);
    for (zf::Arcs it1220(st, s1219); it1220.next();) {
      rt.tick();
      const zf::Label h1221 = it1220.label;
      const zf::S t1222 = it1220.target;
      const zf::Path hp1267 = zf::Path::one(h1221);
      zf::S s1225;
      zf::Key k1290(83410248);
      k1290.add(1113756118);
      k1290.add(t1222);
      k1290.add(hp1267);
      k1290.add(a0);
      k1290.add(a1);
      k1290.add(a2);
      k1290.add(b1);
      if (!rt.look(k1290, s1225)) {
        zf::Acc acc1229(st);
        for (zf::Arcs it1226(st, t1222); it1226.next();) {
          rt.tick();
          const zf::Label h1227 = it1226.label;
          const zf::S t1228 = it1226.target;
          const zf::Path hp1268 = zf::Path::one(h1227);
          const zf::Path p1269 = zf::Path::cat(hp1267, hp1268);
          zf::S s1231;
          zf::Key k1289(1579249668);
          k1289.add(227676721);
          k1289.add(t1228);
          k1289.add(p1269);
          k1289.add(a0);
          k1289.add(a1);
          k1289.add(a2);
          k1289.add(b1);
          if (!rt.look(k1289, s1231)) {
            zf::Acc acc1235(st);
            for (zf::Arcs it1232(st, t1228); it1232.next();) {
              rt.tick();
              const zf::Label h1233 = it1232.label;
              const zf::S t1234 = it1232.target;
              const zf::Path hp1270 = zf::Path::one(h1233);
              const zf::Path p1271 = zf::Path::cat(p1269, hp1270);
              zf::S s1237;
              zf::Key k1288(357354960);
              k1288.add(-1875423022);
              k1288.add(t1234);
              k1288.add(p1271);
              k1288.add(a0);
              k1288.add(a1);
              k1288.add(a2);
              k1288.add(b1);
              if (!rt.look(k1288, s1237)) {
                zf::Acc acc1241(st);
                for (zf::Arcs it1238(st, t1234); it1238.next();) {
                  rt.tick();
                  const zf::Label h1239 = it1238.label;
                  const zf::S t1240 = it1238.target;
                  const zf::Path hp1272 = zf::Path::one(h1239);
                  const zf::Path p1273 = zf::Path::cat(p1271, hp1272);
                  zf::S s1243;
                  zf::Key k1287(-312009589);
                  k1287.add(1591266739);
                  k1287.add(t1240);
                  k1287.add(p1273);
                  k1287.add(a0);
                  k1287.add(a1);
                  k1287.add(a2);
                  k1287.add(b1);
                  if (!rt.look(k1287, s1243)) {
                    zf::Acc acc1247(st);
                    for (zf::Arcs it1244(st, t1240); it1244.next();) {
                      rt.tick();
                      const zf::Label h1245 = it1244.label;
                      const zf::S t1246 = it1244.target;
                      const zf::Path hp1274 = zf::Path::one(h1245);
                      const zf::Path p1275 = zf::Path::cat(p1273, hp1274);
                      zf::S s1249;
                      zf::Key k1286(-1127829047);
                      k1286.add(721255312);
                      k1286.add(t1246);
                      k1286.add(p1275);
                      k1286.add(a0);
                      k1286.add(a1);
                      k1286.add(a2);
                      k1286.add(b1);
                      if (!rt.look(k1286, s1249)) {
                        zf::Acc acc1253(st);
                        for (zf::Arcs it1250(st, t1246); it1250.next();) {
                          rt.tick();
                          const zf::Label h1251 = it1250.label;
                          const zf::S t1252 = it1250.target;
                          const zf::Path hp1276 = zf::Path::one(h1251);
                          const zf::Path p1277 = zf::Path::cat(p1275, hp1276);
                          zf::S s1255;
                          zf::Key k1285(-491941513);
                          k1285.add(-1037184619);
                          k1285.add(t1252);
                          k1285.add(p1277);
                          k1285.add(a0);
                          k1285.add(a1);
                          k1285.add(a2);
                          k1285.add(b1);
                          if (!rt.look(k1285, s1255)) {
                            zf::Acc acc1259(st);
                            for (zf::Arcs it1256(st, t1252); it1256.next();) {
                              rt.tick();
                              const zf::Label h1257 = it1256.label;
                              const zf::S t1258 = it1256.target;
                              const zf::Path hp1278 = zf::Path::one(h1257);
                              const zf::Path p1279 = zf::Path::cat(p1277, hp1278);
                              zf::S s1261;
                              zf::Key k1284(-453773051);
                              k1284.add(-1268741330);
                              k1284.add(t1258);
                              k1284.add(p1279);
                              k1284.add(a0);
                              k1284.add(a1);
                              k1284.add(a2);
                              k1284.add(b1);
                              if (!rt.look(k1284, s1261)) {
                                zf::Acc acc1265(st);
                                for (zf::Arcs it1262(st, t1258); it1262.next();) {
                                  rt.tick();
                                  const zf::Label h1263 = it1262.label;
                                  const zf::S t1264 = it1262.target;
                                  const zf::Path hp1280 = zf::Path::one(h1263);
                                  const zf::Path p1281 = zf::Path::cat(p1279, hp1280);
                                  const zf::Path p1282 = zf::Path::cat(a0, p1281);
                                  const zf::S s1283 = r17(rt, p1282, a1, a2, t1264, b1);
                                  const zf::S r1266 = s1283;
                                  acc1265.add(r1266);
                                }
                                s1261 = acc1265.done();
                                rt.keep(k1284, s1261);
                              }
                              const zf::S r1260 = s1261;
                              acc1259.add(r1260);
                            }
                            s1255 = acc1259.done();
                            rt.keep(k1285, s1255);
                          }
                          const zf::S r1254 = s1255;
                          acc1253.add(r1254);
                        }
                        s1249 = acc1253.done();
                        rt.keep(k1286, s1249);
                      }
                      const zf::S r1248 = s1249;
                      acc1247.add(r1248);
                    }
                    s1243 = acc1247.done();
                    rt.keep(k1287, s1243);
                  }
                  const zf::S r1242 = s1243;
                  acc1241.add(r1242);
                }
                s1237 = acc1241.done();
                rt.keep(k1288, s1237);
              }
              const zf::S r1236 = s1237;
              acc1235.add(r1236);
            }
            s1231 = acc1235.done();
            rt.keep(k1289, s1231);
          }
          const zf::S r1230 = s1231;
          acc1229.add(r1230);
        }
        s1225 = acc1229.done();
        rt.keep(k1290, s1225);
      }
      const zf::S r1224 = s1225;
      acc1223.add(r1224);
    }
    s1218 = acc1223.done();
  }
  res1159 = zf::mat(st, zf::uni(zf::base(s1160), zf::base(s1218)));
  rt.keep(k1158, res1159);
  return res1159;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1291(-19);
  k1291.add(a0);
  k1291.add(a1);
  k1291.add(a2);
  k1291.add(b0);
  zf::S res1292;
  if (rt.look(k1291, res1292)) return res1292;
  const zf::S s1294 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1301 = zf::Path::cat(a0, K[3]);
  zf::S s1293;
  {
    zf::Acc acc1298(st);
    for (zf::Arcs it1295(st, s1294); it1295.next();) {
      rt.tick();
      const zf::Label h1296 = it1295.label;
      const zf::S t1297 = it1295.target;
      zf::Key k1300(817603823);
      k1300.add(1731300700);
      k1300.add(h1296);
      k1300.add(t1297);
      k1300.add(p1301);
      k1300.add(a1);
      k1300.add(a2);
      zf::S r1299;
      if (!rt.look(k1300, r1299)) {
        zf::S s1302;
        zf::Key k1358(-851867116);
        k1358.add(-1170011917);
        k1358.add(t1297);
        k1358.add(p1301);
        k1358.add(a1);
        k1358.add(a2);
        if (!rt.look(k1358, s1302)) {
          zf::Acc acc1306(st);
          for (zf::Arcs it1303(st, t1297); it1303.next();) {
            rt.tick();
            const zf::Label h1304 = it1303.label;
            const zf::S t1305 = it1303.target;
            zf::Key k1308(-851867116);
            k1308.add(1170011916);
            k1308.add(h1304);
            k1308.add(t1305);
            k1308.add(p1301);
            k1308.add(a1);
            k1308.add(a2);
            zf::S r1307;
            if (!rt.look(k1308, r1307)) {
              zf::S s1309;
              zf::Key k1357(611537189);
              k1357.add(1498933596);
              k1357.add(t1305);
              k1357.add(p1301);
              k1357.add(a1);
              k1357.add(a2);
              if (!rt.look(k1357, s1309)) {
                zf::Acc acc1313(st);
                for (zf::Arcs it1310(st, t1305); it1310.next();) {
                  rt.tick();
                  const zf::Label h1311 = it1310.label;
                  const zf::S t1312 = it1310.target;
                  zf::Key k1315(611537189);
                  k1315.add(-1498933597);
                  k1315.add(h1311);
                  k1315.add(t1312);
                  k1315.add(p1301);
                  k1315.add(a1);
                  k1315.add(a2);
                  zf::S r1314;
                  if (!rt.look(k1315, r1314)) {
                    zf::S s1316;
                    zf::Key k1356(-1662017950);
                    k1356.add(1528178875);
                    k1356.add(t1312);
                    k1356.add(p1301);
                    k1356.add(a1);
                    k1356.add(a2);
                    if (!rt.look(k1356, s1316)) {
                      zf::Acc acc1320(st);
                      for (zf::Arcs it1317(st, t1312); it1317.next();) {
                        rt.tick();
                        const zf::Label h1318 = it1317.label;
                        const zf::S t1319 = it1317.target;
                        zf::Key k1322(-1662017950);
                        k1322.add(-1528178876);
                        k1322.add(h1318);
                        k1322.add(t1319);
                        k1322.add(p1301);
                        k1322.add(a1);
                        k1322.add(a2);
                        zf::S r1321;
                        if (!rt.look(k1322, r1321)) {
                          zf::S s1323;
                          zf::Key k1355(-586864920);
                          k1355.add(1379481943);
                          k1355.add(t1319);
                          k1355.add(p1301);
                          k1355.add(a1);
                          k1355.add(a2);
                          if (!rt.look(k1355, s1323)) {
                            zf::Acc acc1327(st);
                            for (zf::Arcs it1324(st, t1319); it1324.next();) {
                              rt.tick();
                              const zf::Label h1325 = it1324.label;
                              const zf::S t1326 = it1324.target;
                              zf::Key k1329(-586864920);
                              k1329.add(-1379481944);
                              k1329.add(h1325);
                              k1329.add(t1326);
                              k1329.add(p1301);
                              k1329.add(a1);
                              k1329.add(a2);
                              zf::S r1328;
                              if (!rt.look(k1329, r1328)) {
                                zf::S s1330;
                                zf::Key k1354(776717062);
                                k1354.add(-333528207);
                                k1354.add(t1326);
                                k1354.add(p1301);
                                k1354.add(a1);
                                k1354.add(a2);
                                if (!rt.look(k1354, s1330)) {
                                  zf::Acc acc1334(st);
                                  for (zf::Arcs it1331(st, t1326); it1331.next();) {
                                    rt.tick();
                                    const zf::Label h1332 = it1331.label;
                                    const zf::S t1333 = it1331.target;
                                    zf::Key k1336(776717062);
                                    k1336.add(333528206);
                                    k1336.add(h1332);
                                    k1336.add(t1333);
                                    k1336.add(p1301);
                                    k1336.add(a1);
                                    k1336.add(a2);
                                    zf::S r1335;
                                    if (!rt.look(k1336, r1335)) {
                                      zf::S s1337;
                                      zf::Key k1353(163443934);
                                      k1353.add(77900329);
                                      k1353.add(t1333);
                                      k1353.add(p1301);
                                      k1353.add(a1);
                                      k1353.add(a2);
                                      if (!rt.look(k1353, s1337)) {
                                        zf::Acc acc1341(st);
                                        for (zf::Arcs it1338(st, t1333); it1338.next();) {
                                          rt.tick();
                                          const zf::Label h1339 = it1338.label;
                                          const zf::S t1340 = it1338.target;
                                          zf::Key k1343(163443934);
                                          k1343.add(-77900330);
                                          k1343.add(h1339);
                                          k1343.add(t1340);
                                          k1343.add(p1301);
                                          k1343.add(a1);
                                          k1343.add(a2);
                                          zf::S r1342;
                                          if (!rt.look(k1343, r1342)) {
                                            zf::S s1344;
                                            zf::Key k1352(2116447482);
                                            k1352.add(-1574588641);
                                            k1352.add(t1340);
                                            k1352.add(p1301);
                                            k1352.add(a1);
                                            k1352.add(a2);
                                            if (!rt.look(k1352, s1344)) {
                                              zf::Acc acc1348(st);
                                              for (zf::Arcs it1345(st, t1340); it1345.next();) {
                                                rt.tick();
                                                const zf::Label h1346 = it1345.label;
                                                const zf::S t1347 = it1345.target;
                                                zf::Key k1350(2116447482);
                                                k1350.add(1574588640);
                                                k1350.add(h1346);
                                                k1350.add(t1347);
                                                k1350.add(p1301);
                                                k1350.add(a1);
                                                k1350.add(a2);
                                                zf::S r1349;
                                                if (!rt.look(k1350, r1349)) {
                                                const zf::S s1351 = r20(rt, p1301, a1, a2, t1347);
                                                  r1349 = s1351;
                                                  rt.keep(k1350, r1349);
                                                }
                                                acc1348.add(r1349);
                                              }
                                              s1344 = acc1348.done();
                                              rt.keep(k1352, s1344);
                                            }
                                            r1342 = s1344;
                                            rt.keep(k1343, r1342);
                                          }
                                          acc1341.add(r1342);
                                        }
                                        s1337 = acc1341.done();
                                        rt.keep(k1353, s1337);
                                      }
                                      r1335 = s1337;
                                      rt.keep(k1336, r1335);
                                    }
                                    acc1334.add(r1335);
                                  }
                                  s1330 = acc1334.done();
                                  rt.keep(k1354, s1330);
                                }
                                r1328 = s1330;
                                rt.keep(k1329, r1328);
                              }
                              acc1327.add(r1328);
                            }
                            s1323 = acc1327.done();
                            rt.keep(k1355, s1323);
                          }
                          r1321 = s1323;
                          rt.keep(k1322, r1321);
                        }
                        acc1320.add(r1321);
                      }
                      s1316 = acc1320.done();
                      rt.keep(k1356, s1316);
                    }
                    r1314 = s1316;
                    rt.keep(k1315, r1314);
                  }
                  acc1313.add(r1314);
                }
                s1309 = acc1313.done();
                rt.keep(k1357, s1309);
              }
              r1307 = s1309;
              rt.keep(k1308, r1307);
            }
            acc1306.add(r1307);
          }
          s1302 = acc1306.done();
          rt.keep(k1358, s1302);
        }
        r1299 = s1302;
        rt.keep(k1300, r1299);
      }
      acc1298.add(r1299);
    }
    s1293 = acc1298.done();
  }
  const zf::S s1360 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s1359;
  {
    zf::Acc acc1364(st);
    for (zf::Arcs it1361(st, s1360); it1361.next();) {
      rt.tick();
      const zf::Label h1362 = it1361.label;
      const zf::S t1363 = it1361.target;
      zf::Key k1366(1437330610);
      k1366.add(186589610);
      k1366.add(h1362);
      k1366.add(t1363);
      k1366.add(a0);
      k1366.add(a1);
      k1366.add(a2);
      zf::S r1365;
      if (!rt.look(k1366, r1365)) {
        const zf::Path hp1374 = zf::Path::one(h1362);
        zf::S s1367;
        zf::Key k1439(1885092499);
        k1439.add(-1710938107);
        k1439.add(t1363);
        k1439.add(hp1374);
        k1439.add(a0);
        k1439.add(a1);
        k1439.add(a2);
        if (!rt.look(k1439, s1367)) {
          zf::Acc acc1371(st);
          for (zf::Arcs it1368(st, t1363); it1368.next();) {
            rt.tick();
            const zf::Label h1369 = it1368.label;
            const zf::S t1370 = it1368.target;
            zf::Key k1373(1885092499);
            k1373.add(1710938106);
            k1373.add(h1369);
            k1373.add(t1370);
            k1373.add(hp1374);
            k1373.add(a0);
            k1373.add(a1);
            k1373.add(a2);
            zf::S r1372;
            if (!rt.look(k1373, r1372)) {
              const zf::Path hp1382 = zf::Path::one(h1369);
              const zf::Path p1383 = zf::Path::cat(hp1374, hp1382);
              zf::S s1375;
              zf::Key k1438(-1763089052);
              k1438.add(-2043083693);
              k1438.add(t1370);
              k1438.add(p1383);
              k1438.add(a0);
              k1438.add(a1);
              k1438.add(a2);
              if (!rt.look(k1438, s1375)) {
                zf::Acc acc1379(st);
                for (zf::Arcs it1376(st, t1370); it1376.next();) {
                  rt.tick();
                  const zf::Label h1377 = it1376.label;
                  const zf::S t1378 = it1376.target;
                  zf::Key k1381(-1763089052);
                  k1381.add(2043083692);
                  k1381.add(h1377);
                  k1381.add(t1378);
                  k1381.add(p1383);
                  k1381.add(a0);
                  k1381.add(a1);
                  k1381.add(a2);
                  zf::S r1380;
                  if (!rt.look(k1381, r1380)) {
                    const zf::Path hp1391 = zf::Path::one(h1377);
                    const zf::Path p1392 = zf::Path::cat(p1383, hp1391);
                    zf::S s1384;
                    zf::Key k1437(-1192305090);
                    k1437.add(362090973);
                    k1437.add(t1378);
                    k1437.add(p1392);
                    k1437.add(a0);
                    k1437.add(a1);
                    k1437.add(a2);
                    if (!rt.look(k1437, s1384)) {
                      zf::Acc acc1388(st);
                      for (zf::Arcs it1385(st, t1378); it1385.next();) {
                        rt.tick();
                        const zf::Label h1386 = it1385.label;
                        const zf::S t1387 = it1385.target;
                        zf::Key k1390(-1192305090);
                        k1390.add(-362090974);
                        k1390.add(h1386);
                        k1390.add(t1387);
                        k1390.add(p1392);
                        k1390.add(a0);
                        k1390.add(a1);
                        k1390.add(a2);
                        zf::S r1389;
                        if (!rt.look(k1390, r1389)) {
                          const zf::Path hp1400 = zf::Path::one(h1386);
                          const zf::Path p1401 = zf::Path::cat(p1392, hp1400);
                          zf::S s1393;
                          zf::Key k1436(-1588911899);
                          k1436.add(-1816459335);
                          k1436.add(t1387);
                          k1436.add(p1401);
                          k1436.add(a0);
                          k1436.add(a1);
                          k1436.add(a2);
                          if (!rt.look(k1436, s1393)) {
                            zf::Acc acc1397(st);
                            for (zf::Arcs it1394(st, t1387); it1394.next();) {
                              rt.tick();
                              const zf::Label h1395 = it1394.label;
                              const zf::S t1396 = it1394.target;
                              zf::Key k1399(-1588911899);
                              k1399.add(1816459334);
                              k1399.add(h1395);
                              k1399.add(t1396);
                              k1399.add(p1401);
                              k1399.add(a0);
                              k1399.add(a1);
                              k1399.add(a2);
                              zf::S r1398;
                              if (!rt.look(k1399, r1398)) {
                                const zf::Path hp1409 = zf::Path::one(h1395);
                                const zf::Path p1410 = zf::Path::cat(p1401, hp1409);
                                zf::S s1402;
                                zf::Key k1435(-1282766483);
                                k1435.add(-1916240825);
                                k1435.add(t1396);
                                k1435.add(p1410);
                                k1435.add(a0);
                                k1435.add(a1);
                                k1435.add(a2);
                                if (!rt.look(k1435, s1402)) {
                                  zf::Acc acc1406(st);
                                  for (zf::Arcs it1403(st, t1396); it1403.next();) {
                                    rt.tick();
                                    const zf::Label h1404 = it1403.label;
                                    const zf::S t1405 = it1403.target;
                                    zf::Key k1408(-1282766483);
                                    k1408.add(1916240824);
                                    k1408.add(h1404);
                                    k1408.add(t1405);
                                    k1408.add(p1410);
                                    k1408.add(a0);
                                    k1408.add(a1);
                                    k1408.add(a2);
                                    zf::S r1407;
                                    if (!rt.look(k1408, r1407)) {
                                      const zf::Path hp1418 = zf::Path::one(h1404);
                                      const zf::Path p1419 = zf::Path::cat(p1410, hp1418);
                                      zf::S s1411;
                                      zf::Key k1434(-1821424009);
                                      k1434.add(-1500496225);
                                      k1434.add(t1405);
                                      k1434.add(p1419);
                                      k1434.add(a0);
                                      k1434.add(a1);
                                      k1434.add(a2);
                                      if (!rt.look(k1434, s1411)) {
                                        zf::Acc acc1415(st);
                                        for (zf::Arcs it1412(st, t1405); it1412.next();) {
                                          rt.tick();
                                          const zf::Label h1413 = it1412.label;
                                          const zf::S t1414 = it1412.target;
                                          zf::Key k1417(-1821424009);
                                          k1417.add(1500496224);
                                          k1417.add(h1413);
                                          k1417.add(t1414);
                                          k1417.add(p1419);
                                          k1417.add(a0);
                                          k1417.add(a1);
                                          k1417.add(a2);
                                          zf::S r1416;
                                          if (!rt.look(k1417, r1416)) {
                                            const zf::Path hp1427 = zf::Path::one(h1413);
                                            const zf::Path p1428 = zf::Path::cat(p1419, hp1427);
                                            zf::S s1420;
                                            zf::Key k1433(-1993527608);
                                            k1433.add(-1563075210);
                                            k1433.add(t1414);
                                            k1433.add(p1428);
                                            k1433.add(a0);
                                            k1433.add(a1);
                                            k1433.add(a2);
                                            if (!rt.look(k1433, s1420)) {
                                              zf::Acc acc1424(st);
                                              for (zf::Arcs it1421(st, t1414); it1421.next();) {
                                                rt.tick();
                                                const zf::Label h1422 = it1421.label;
                                                const zf::S t1423 = it1421.target;
                                                zf::Key k1426(-1993527608);
                                                k1426.add(1563075209);
                                                k1426.add(h1422);
                                                k1426.add(t1423);
                                                k1426.add(p1428);
                                                k1426.add(a0);
                                                k1426.add(a1);
                                                k1426.add(a2);
                                                zf::S r1425;
                                                if (!rt.look(k1426, r1425)) {
                                                const zf::Path hp1429 = zf::Path::one(h1422);
                                                const zf::Path p1430 = zf::Path::cat(p1428, hp1429);
                                                const zf::Path p1431 = zf::Path::cat(a0, p1430);
                                                const zf::S s1432 = r18(rt, p1431, a1, a2, t1423);
                                                  r1425 = s1432;
                                                  rt.keep(k1426, r1425);
                                                }
                                                acc1424.add(r1425);
                                              }
                                              s1420 = acc1424.done();
                                              rt.keep(k1433, s1420);
                                            }
                                            r1416 = s1420;
                                            rt.keep(k1417, r1416);
                                          }
                                          acc1415.add(r1416);
                                        }
                                        s1411 = acc1415.done();
                                        rt.keep(k1434, s1411);
                                      }
                                      r1407 = s1411;
                                      rt.keep(k1408, r1407);
                                    }
                                    acc1406.add(r1407);
                                  }
                                  s1402 = acc1406.done();
                                  rt.keep(k1435, s1402);
                                }
                                r1398 = s1402;
                                rt.keep(k1399, r1398);
                              }
                              acc1397.add(r1398);
                            }
                            s1393 = acc1397.done();
                            rt.keep(k1436, s1393);
                          }
                          r1389 = s1393;
                          rt.keep(k1390, r1389);
                        }
                        acc1388.add(r1389);
                      }
                      s1384 = acc1388.done();
                      rt.keep(k1437, s1384);
                    }
                    r1380 = s1384;
                    rt.keep(k1381, r1380);
                  }
                  acc1379.add(r1380);
                }
                s1375 = acc1379.done();
                rt.keep(k1438, s1375);
              }
              r1372 = s1375;
              rt.keep(k1373, r1372);
            }
            acc1371.add(r1372);
          }
          s1367 = acc1371.done();
          rt.keep(k1439, s1367);
        }
        r1365 = s1367;
        rt.keep(k1366, r1365);
      }
      acc1364.add(r1365);
    }
    s1359 = acc1364.done();
  }
  res1292 = zf::mat(st, zf::uni(zf::base(s1293), zf::base(s1359)));
  rt.keep(k1291, res1292);
  return res1292;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1440(-20);
  k1440.add(a0);
  k1440.add(a1);
  k1440.add(a2);
  k1440.add(b0);
  k1440.add(b1);
  zf::S res1441;
  if (rt.look(k1440, res1441)) return res1441;
  const zf::S s1442 = r8(rt, a0, K[5], K[1]);
  const zf::Path p1443 = zf::Path::cat(a1, a2);
  res1441 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s1442), zf::base(b1)), p1443), a0));
  rt.keep(k1440, res1441);
  return res1441;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1444(-21);
  k1444.add(a0);
  k1444.add(a1);
  k1444.add(a2);
  k1444.add(b0);
  zf::S res1445;
  if (rt.look(k1444, res1445)) return res1445;
  const zf::S s1446 = st.unwrap(L[0], K[1]);
  const zf::S s1447 = st.unwrap(b0, K[1]);
  const zf::S s1448 = r21(rt, K[0], a1, a2, a0, zf::mat(st, zf::sub(zf::base(s1446), zf::base(s1447))), b0);
  res1445 = s1448;
  rt.keep(k1444, res1445);
  return res1445;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1449(-22);
  k1449.add(a0);
  k1449.add(a1);
  k1449.add(a2);
  k1449.add(a3);
  k1449.add(b0);
  k1449.add(b1);
  zf::S res1450;
  if (rt.look(k1449, res1450)) return res1450;
  const zf::S s1452 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[3])));
  const zf::Path p1459 = zf::Path::cat(a0, K[3]);
  zf::S s1451;
  {
    zf::Acc acc1456(st);
    for (zf::Arcs it1453(st, s1452); it1453.next();) {
      rt.tick();
      const zf::Label h1454 = it1453.label;
      const zf::S t1455 = it1453.target;
      zf::Key k1458(-370255110);
      k1458.add(-155383942);
      k1458.add(h1454);
      k1458.add(t1455);
      k1458.add(p1459);
      k1458.add(a1);
      k1458.add(a2);
      k1458.add(a3);
      k1458.add(b1);
      zf::S r1457;
      if (!rt.look(k1458, r1457)) {
        zf::S s1460;
        zf::Key k1516(199960744);
        k1516.add(-526702910);
        k1516.add(t1455);
        k1516.add(p1459);
        k1516.add(a1);
        k1516.add(a2);
        k1516.add(a3);
        k1516.add(b1);
        if (!rt.look(k1516, s1460)) {
          zf::Acc acc1464(st);
          for (zf::Arcs it1461(st, t1455); it1461.next();) {
            rt.tick();
            const zf::Label h1462 = it1461.label;
            const zf::S t1463 = it1461.target;
            zf::Key k1466(199960744);
            k1466.add(526702909);
            k1466.add(h1462);
            k1466.add(t1463);
            k1466.add(p1459);
            k1466.add(a1);
            k1466.add(a2);
            k1466.add(a3);
            k1466.add(b1);
            zf::S r1465;
            if (!rt.look(k1466, r1465)) {
              zf::S s1467;
              zf::Key k1515(-1772896230);
              k1515.add(-150552386);
              k1515.add(t1463);
              k1515.add(p1459);
              k1515.add(a1);
              k1515.add(a2);
              k1515.add(a3);
              k1515.add(b1);
              if (!rt.look(k1515, s1467)) {
                zf::Acc acc1471(st);
                for (zf::Arcs it1468(st, t1463); it1468.next();) {
                  rt.tick();
                  const zf::Label h1469 = it1468.label;
                  const zf::S t1470 = it1468.target;
                  zf::Key k1473(-1772896230);
                  k1473.add(150552385);
                  k1473.add(h1469);
                  k1473.add(t1470);
                  k1473.add(p1459);
                  k1473.add(a1);
                  k1473.add(a2);
                  k1473.add(a3);
                  k1473.add(b1);
                  zf::S r1472;
                  if (!rt.look(k1473, r1472)) {
                    zf::S s1474;
                    zf::Key k1514(869169712);
                    k1514.add(-1525245704);
                    k1514.add(t1470);
                    k1514.add(p1459);
                    k1514.add(a1);
                    k1514.add(a2);
                    k1514.add(a3);
                    k1514.add(b1);
                    if (!rt.look(k1514, s1474)) {
                      zf::Acc acc1478(st);
                      for (zf::Arcs it1475(st, t1470); it1475.next();) {
                        rt.tick();
                        const zf::Label h1476 = it1475.label;
                        const zf::S t1477 = it1475.target;
                        zf::Key k1480(869169712);
                        k1480.add(1525245703);
                        k1480.add(h1476);
                        k1480.add(t1477);
                        k1480.add(p1459);
                        k1480.add(a1);
                        k1480.add(a2);
                        k1480.add(a3);
                        k1480.add(b1);
                        zf::S r1479;
                        if (!rt.look(k1480, r1479)) {
                          zf::S s1481;
                          zf::Key k1513(-1956421746);
                          k1513.add(57943463);
                          k1513.add(t1477);
                          k1513.add(p1459);
                          k1513.add(a1);
                          k1513.add(a2);
                          k1513.add(a3);
                          k1513.add(b1);
                          if (!rt.look(k1513, s1481)) {
                            zf::Acc acc1485(st);
                            for (zf::Arcs it1482(st, t1477); it1482.next();) {
                              rt.tick();
                              const zf::Label h1483 = it1482.label;
                              const zf::S t1484 = it1482.target;
                              zf::Key k1487(-1956421746);
                              k1487.add(-57943464);
                              k1487.add(h1483);
                              k1487.add(t1484);
                              k1487.add(p1459);
                              k1487.add(a1);
                              k1487.add(a2);
                              k1487.add(a3);
                              k1487.add(b1);
                              zf::S r1486;
                              if (!rt.look(k1487, r1486)) {
                                zf::S s1488;
                                zf::Key k1512(-136327164);
                                k1512.add(1397709084);
                                k1512.add(t1484);
                                k1512.add(p1459);
                                k1512.add(a1);
                                k1512.add(a2);
                                k1512.add(a3);
                                k1512.add(b1);
                                if (!rt.look(k1512, s1488)) {
                                  zf::Acc acc1492(st);
                                  for (zf::Arcs it1489(st, t1484); it1489.next();) {
                                    rt.tick();
                                    const zf::Label h1490 = it1489.label;
                                    const zf::S t1491 = it1489.target;
                                    zf::Key k1494(-136327164);
                                    k1494.add(-1397709085);
                                    k1494.add(h1490);
                                    k1494.add(t1491);
                                    k1494.add(p1459);
                                    k1494.add(a1);
                                    k1494.add(a2);
                                    k1494.add(a3);
                                    k1494.add(b1);
                                    zf::S r1493;
                                    if (!rt.look(k1494, r1493)) {
                                      zf::S s1495;
                                      zf::Key k1511(-1018200527);
                                      k1511.add(802266423);
                                      k1511.add(t1491);
                                      k1511.add(p1459);
                                      k1511.add(a1);
                                      k1511.add(a2);
                                      k1511.add(a3);
                                      k1511.add(b1);
                                      if (!rt.look(k1511, s1495)) {
                                        zf::Acc acc1499(st);
                                        for (zf::Arcs it1496(st, t1491); it1496.next();) {
                                          rt.tick();
                                          const zf::Label h1497 = it1496.label;
                                          const zf::S t1498 = it1496.target;
                                          zf::Key k1501(-1018200527);
                                          k1501.add(-802266424);
                                          k1501.add(h1497);
                                          k1501.add(t1498);
                                          k1501.add(p1459);
                                          k1501.add(a1);
                                          k1501.add(a2);
                                          k1501.add(a3);
                                          k1501.add(b1);
                                          zf::S r1500;
                                          if (!rt.look(k1501, r1500)) {
                                            zf::S s1502;
                                            zf::Key k1510(529848972);
                                            k1510.add(-1252361128);
                                            k1510.add(t1498);
                                            k1510.add(p1459);
                                            k1510.add(a1);
                                            k1510.add(a2);
                                            k1510.add(a3);
                                            k1510.add(b1);
                                            if (!rt.look(k1510, s1502)) {
                                              zf::Acc acc1506(st);
                                              for (zf::Arcs it1503(st, t1498); it1503.next();) {
                                                rt.tick();
                                                const zf::Label h1504 = it1503.label;
                                                const zf::S t1505 = it1503.target;
                                                zf::Key k1508(529848972);
                                                k1508.add(1252361127);
                                                k1508.add(h1504);
                                                k1508.add(t1505);
                                                k1508.add(p1459);
                                                k1508.add(a1);
                                                k1508.add(a2);
                                                k1508.add(a3);
                                                k1508.add(b1);
                                                zf::S r1507;
                                                if (!rt.look(k1508, r1507)) {
                                                const zf::S s1509 = r22(rt, p1459, a1, a2, a3, t1505, b1);
                                                  r1507 = s1509;
                                                  rt.keep(k1508, r1507);
                                                }
                                                acc1506.add(r1507);
                                              }
                                              s1502 = acc1506.done();
                                              rt.keep(k1510, s1502);
                                            }
                                            r1500 = s1502;
                                            rt.keep(k1501, r1500);
                                          }
                                          acc1499.add(r1500);
                                        }
                                        s1495 = acc1499.done();
                                        rt.keep(k1511, s1495);
                                      }
                                      r1493 = s1495;
                                      rt.keep(k1494, r1493);
                                    }
                                    acc1492.add(r1493);
                                  }
                                  s1488 = acc1492.done();
                                  rt.keep(k1512, s1488);
                                }
                                r1486 = s1488;
                                rt.keep(k1487, r1486);
                              }
                              acc1485.add(r1486);
                            }
                            s1481 = acc1485.done();
                            rt.keep(k1513, s1481);
                          }
                          r1479 = s1481;
                          rt.keep(k1480, r1479);
                        }
                        acc1478.add(r1479);
                      }
                      s1474 = acc1478.done();
                      rt.keep(k1514, s1474);
                    }
                    r1472 = s1474;
                    rt.keep(k1473, r1472);
                  }
                  acc1471.add(r1472);
                }
                s1467 = acc1471.done();
                rt.keep(k1515, s1467);
              }
              r1465 = s1467;
              rt.keep(k1466, r1465);
            }
            acc1464.add(r1465);
          }
          s1460 = acc1464.done();
          rt.keep(k1516, s1460);
        }
        r1457 = s1460;
        rt.keep(k1458, r1457);
      }
      acc1456.add(r1457);
    }
    s1451 = acc1456.done();
  }
  const zf::S s1518 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[1])));
  zf::S s1517;
  {
    zf::Acc acc1522(st);
    for (zf::Arcs it1519(st, s1518); it1519.next();) {
      rt.tick();
      const zf::Label h1520 = it1519.label;
      const zf::S t1521 = it1519.target;
      zf::Key k1524(-1400675170);
      k1524.add(-1349914576);
      k1524.add(h1520);
      k1524.add(t1521);
      k1524.add(a0);
      k1524.add(a1);
      k1524.add(a2);
      k1524.add(a3);
      k1524.add(b1);
      zf::S r1523;
      if (!rt.look(k1524, r1523)) {
        const zf::Path hp1532 = zf::Path::one(h1520);
        zf::S s1525;
        zf::Key k1597(-2068382276);
        k1597.add(-502491620);
        k1597.add(t1521);
        k1597.add(hp1532);
        k1597.add(a0);
        k1597.add(a1);
        k1597.add(a2);
        k1597.add(a3);
        k1597.add(b1);
        if (!rt.look(k1597, s1525)) {
          zf::Acc acc1529(st);
          for (zf::Arcs it1526(st, t1521); it1526.next();) {
            rt.tick();
            const zf::Label h1527 = it1526.label;
            const zf::S t1528 = it1526.target;
            zf::Key k1531(-2068382276);
            k1531.add(502491619);
            k1531.add(h1527);
            k1531.add(t1528);
            k1531.add(hp1532);
            k1531.add(a0);
            k1531.add(a1);
            k1531.add(a2);
            k1531.add(a3);
            k1531.add(b1);
            zf::S r1530;
            if (!rt.look(k1531, r1530)) {
              const zf::Path hp1540 = zf::Path::one(h1527);
              const zf::Path p1541 = zf::Path::cat(hp1532, hp1540);
              zf::S s1533;
              zf::Key k1596(2043952055);
              k1596.add(-291296643);
              k1596.add(t1528);
              k1596.add(p1541);
              k1596.add(a0);
              k1596.add(a1);
              k1596.add(a2);
              k1596.add(a3);
              k1596.add(b1);
              if (!rt.look(k1596, s1533)) {
                zf::Acc acc1537(st);
                for (zf::Arcs it1534(st, t1528); it1534.next();) {
                  rt.tick();
                  const zf::Label h1535 = it1534.label;
                  const zf::S t1536 = it1534.target;
                  zf::Key k1539(2043952055);
                  k1539.add(291296642);
                  k1539.add(h1535);
                  k1539.add(t1536);
                  k1539.add(p1541);
                  k1539.add(a0);
                  k1539.add(a1);
                  k1539.add(a2);
                  k1539.add(a3);
                  k1539.add(b1);
                  zf::S r1538;
                  if (!rt.look(k1539, r1538)) {
                    const zf::Path hp1549 = zf::Path::one(h1535);
                    const zf::Path p1550 = zf::Path::cat(p1541, hp1549);
                    zf::S s1542;
                    zf::Key k1595(-2071851288);
                    k1595.add(-1144833712);
                    k1595.add(t1536);
                    k1595.add(p1550);
                    k1595.add(a0);
                    k1595.add(a1);
                    k1595.add(a2);
                    k1595.add(a3);
                    k1595.add(b1);
                    if (!rt.look(k1595, s1542)) {
                      zf::Acc acc1546(st);
                      for (zf::Arcs it1543(st, t1536); it1543.next();) {
                        rt.tick();
                        const zf::Label h1544 = it1543.label;
                        const zf::S t1545 = it1543.target;
                        zf::Key k1548(-2071851288);
                        k1548.add(1144833711);
                        k1548.add(h1544);
                        k1548.add(t1545);
                        k1548.add(p1550);
                        k1548.add(a0);
                        k1548.add(a1);
                        k1548.add(a2);
                        k1548.add(a3);
                        k1548.add(b1);
                        zf::S r1547;
                        if (!rt.look(k1548, r1547)) {
                          const zf::Path hp1558 = zf::Path::one(h1544);
                          const zf::Path p1559 = zf::Path::cat(p1550, hp1558);
                          zf::S s1551;
                          zf::Key k1594(-1862321305);
                          k1594.add(65888407);
                          k1594.add(t1545);
                          k1594.add(p1559);
                          k1594.add(a0);
                          k1594.add(a1);
                          k1594.add(a2);
                          k1594.add(a3);
                          k1594.add(b1);
                          if (!rt.look(k1594, s1551)) {
                            zf::Acc acc1555(st);
                            for (zf::Arcs it1552(st, t1545); it1552.next();) {
                              rt.tick();
                              const zf::Label h1553 = it1552.label;
                              const zf::S t1554 = it1552.target;
                              zf::Key k1557(-1862321305);
                              k1557.add(-65888408);
                              k1557.add(h1553);
                              k1557.add(t1554);
                              k1557.add(p1559);
                              k1557.add(a0);
                              k1557.add(a1);
                              k1557.add(a2);
                              k1557.add(a3);
                              k1557.add(b1);
                              zf::S r1556;
                              if (!rt.look(k1557, r1556)) {
                                const zf::Path hp1567 = zf::Path::one(h1553);
                                const zf::Path p1568 = zf::Path::cat(p1559, hp1567);
                                zf::S s1560;
                                zf::Key k1593(709597943);
                                k1593.add(-1088284906);
                                k1593.add(t1554);
                                k1593.add(p1568);
                                k1593.add(a0);
                                k1593.add(a1);
                                k1593.add(a2);
                                k1593.add(a3);
                                k1593.add(b1);
                                if (!rt.look(k1593, s1560)) {
                                  zf::Acc acc1564(st);
                                  for (zf::Arcs it1561(st, t1554); it1561.next();) {
                                    rt.tick();
                                    const zf::Label h1562 = it1561.label;
                                    const zf::S t1563 = it1561.target;
                                    zf::Key k1566(709597943);
                                    k1566.add(1088284905);
                                    k1566.add(h1562);
                                    k1566.add(t1563);
                                    k1566.add(p1568);
                                    k1566.add(a0);
                                    k1566.add(a1);
                                    k1566.add(a2);
                                    k1566.add(a3);
                                    k1566.add(b1);
                                    zf::S r1565;
                                    if (!rt.look(k1566, r1565)) {
                                      const zf::Path hp1576 = zf::Path::one(h1562);
                                      const zf::Path p1577 = zf::Path::cat(p1568, hp1576);
                                      zf::S s1569;
                                      zf::Key k1592(-195651884);
                                      k1592.add(-1086331055);
                                      k1592.add(t1563);
                                      k1592.add(p1577);
                                      k1592.add(a0);
                                      k1592.add(a1);
                                      k1592.add(a2);
                                      k1592.add(a3);
                                      k1592.add(b1);
                                      if (!rt.look(k1592, s1569)) {
                                        zf::Acc acc1573(st);
                                        for (zf::Arcs it1570(st, t1563); it1570.next();) {
                                          rt.tick();
                                          const zf::Label h1571 = it1570.label;
                                          const zf::S t1572 = it1570.target;
                                          zf::Key k1575(-195651884);
                                          k1575.add(1086331054);
                                          k1575.add(h1571);
                                          k1575.add(t1572);
                                          k1575.add(p1577);
                                          k1575.add(a0);
                                          k1575.add(a1);
                                          k1575.add(a2);
                                          k1575.add(a3);
                                          k1575.add(b1);
                                          zf::S r1574;
                                          if (!rt.look(k1575, r1574)) {
                                            const zf::Path hp1585 = zf::Path::one(h1571);
                                            const zf::Path p1586 = zf::Path::cat(p1577, hp1585);
                                            zf::S s1578;
                                            zf::Key k1591(1161466737);
                                            k1591.add(1303641489);
                                            k1591.add(t1572);
                                            k1591.add(p1586);
                                            k1591.add(a0);
                                            k1591.add(a1);
                                            k1591.add(a2);
                                            k1591.add(a3);
                                            k1591.add(b1);
                                            if (!rt.look(k1591, s1578)) {
                                              zf::Acc acc1582(st);
                                              for (zf::Arcs it1579(st, t1572); it1579.next();) {
                                                rt.tick();
                                                const zf::Label h1580 = it1579.label;
                                                const zf::S t1581 = it1579.target;
                                                zf::Key k1584(1161466737);
                                                k1584.add(-1303641490);
                                                k1584.add(h1580);
                                                k1584.add(t1581);
                                                k1584.add(p1586);
                                                k1584.add(a0);
                                                k1584.add(a1);
                                                k1584.add(a2);
                                                k1584.add(a3);
                                                k1584.add(b1);
                                                zf::S r1583;
                                                if (!rt.look(k1584, r1583)) {
                                                const zf::Path hp1587 = zf::Path::one(h1580);
                                                const zf::Path p1588 = zf::Path::cat(p1586, hp1587);
                                                const zf::Path p1589 = zf::Path::cat(a0, p1588);
                                                const zf::S s1590 = r21(rt, p1589, a1, a2, a3, t1581, b1);
                                                  r1583 = s1590;
                                                  rt.keep(k1584, r1583);
                                                }
                                                acc1582.add(r1583);
                                              }
                                              s1578 = acc1582.done();
                                              rt.keep(k1591, s1578);
                                            }
                                            r1574 = s1578;
                                            rt.keep(k1575, r1574);
                                          }
                                          acc1573.add(r1574);
                                        }
                                        s1569 = acc1573.done();
                                        rt.keep(k1592, s1569);
                                      }
                                      r1565 = s1569;
                                      rt.keep(k1566, r1565);
                                    }
                                    acc1564.add(r1565);
                                  }
                                  s1560 = acc1564.done();
                                  rt.keep(k1593, s1560);
                                }
                                r1556 = s1560;
                                rt.keep(k1557, r1556);
                              }
                              acc1555.add(r1556);
                            }
                            s1551 = acc1555.done();
                            rt.keep(k1594, s1551);
                          }
                          r1547 = s1551;
                          rt.keep(k1548, r1547);
                        }
                        acc1546.add(r1547);
                      }
                      s1542 = acc1546.done();
                      rt.keep(k1595, s1542);
                    }
                    r1538 = s1542;
                    rt.keep(k1539, r1538);
                  }
                  acc1537.add(r1538);
                }
                s1533 = acc1537.done();
                rt.keep(k1596, s1533);
              }
              r1530 = s1533;
              rt.keep(k1531, r1530);
            }
            acc1529.add(r1530);
          }
          s1525 = acc1529.done();
          rt.keep(k1597, s1525);
        }
        r1523 = s1525;
        rt.keep(k1524, r1523);
      }
      acc1522.add(r1523);
    }
    s1517 = acc1522.done();
  }
  res1450 = zf::mat(st, zf::uni(zf::base(s1451), zf::base(s1517)));
  rt.keep(k1449, res1450);
  return res1450;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1598(-23);
  k1598.add(a0);
  k1598.add(a1);
  k1598.add(a2);
  k1598.add(a3);
  k1598.add(b0);
  k1598.add(b1);
  zf::S res1599;
  if (rt.look(k1598, res1599)) return res1599;
  const zf::S s1600 = st.unwrap(L[0], K[1]);
  const zf::S s1601 = r12(rt, K[0], K[1], a0, s1600);
  const zf::Path p1602 = zf::Path::cat(a1, a2);
  const zf::Path p1603 = zf::Path::cat(p1602, a3);
  res1599 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::inter(zf::base(s1601), zf::cat(zf::base(s1600), s1600)), zf::base(b1)), p1603), a0));
  rt.keep(k1598, res1599);
  return res1599;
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
  {"2e43137b7e2fca6941a7", &p0::run, 6, 4, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
