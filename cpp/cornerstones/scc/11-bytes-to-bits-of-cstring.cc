// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 65ab96c939fe57f8ee14
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.1.1.0.0.1.0.1.0.1.1.0.0.1.0.0.0.1.1.0.0.1.1.1.0.1.1.0.0.1.0.1.0.0.0.0.0.0.0.0"
//   K[1] = ""
//   K[2] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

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
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, zf::S b0);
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
  const zf::Path p57 = zf::Path::cat(a0, K[2]);
  zf::S s8;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s9); it10.next();) {
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      zf::S s15;
      zf::Key k65(940044066);
      k65.add(2011856777);
      k65.add(t12);
      k65.add(p57);
      if (!rt.look(k65, s15)) {
        zf::Acc acc19(st);
        for (zf::Arcs it16(st, t12); it16.next();) {
          rt.tick();
          const zf::Label h17 = it16.label;
          const zf::S t18 = it16.target;
          zf::S s21;
          zf::Key k64(385234366);
          k64.add(836127225);
          k64.add(t18);
          k64.add(p57);
          if (!rt.look(k64, s21)) {
            zf::Acc acc25(st);
            for (zf::Arcs it22(st, t18); it22.next();) {
              rt.tick();
              const zf::Label h23 = it22.label;
              const zf::S t24 = it22.target;
              zf::S s27;
              zf::Key k63(1481043621);
              k63.add(850565191);
              k63.add(t24);
              k63.add(p57);
              if (!rt.look(k63, s27)) {
                zf::Acc acc31(st);
                for (zf::Arcs it28(st, t24); it28.next();) {
                  rt.tick();
                  const zf::Label h29 = it28.label;
                  const zf::S t30 = it28.target;
                  zf::S s33;
                  zf::Key k62(-12556148);
                  k62.add(1082143379);
                  k62.add(t30);
                  k62.add(p57);
                  if (!rt.look(k62, s33)) {
                    zf::Acc acc37(st);
                    for (zf::Arcs it34(st, t30); it34.next();) {
                      rt.tick();
                      const zf::Label h35 = it34.label;
                      const zf::S t36 = it34.target;
                      zf::S s39;
                      zf::Key k61(-1997021907);
                      k61.add(-2039948804);
                      k61.add(t36);
                      k61.add(p57);
                      if (!rt.look(k61, s39)) {
                        zf::Acc acc43(st);
                        for (zf::Arcs it40(st, t36); it40.next();) {
                          rt.tick();
                          const zf::Label h41 = it40.label;
                          const zf::S t42 = it40.target;
                          zf::S s45;
                          zf::Key k60(-471794935);
                          k60.add(-840057429);
                          k60.add(t42);
                          k60.add(p57);
                          if (!rt.look(k60, s45)) {
                            zf::Acc acc49(st);
                            for (zf::Arcs it46(st, t42); it46.next();) {
                              rt.tick();
                              const zf::Label h47 = it46.label;
                              const zf::S t48 = it46.target;
                              zf::S s51;
                              zf::Key k59(-170347621);
                              k59.add(-1382649600);
                              k59.add(t48);
                              k59.add(p57);
                              if (!rt.look(k59, s51)) {
                                zf::Acc acc55(st);
                                for (zf::Arcs it52(st, t48); it52.next();) {
                                  rt.tick();
                                  const zf::Label h53 = it52.label;
                                  const zf::S t54 = it52.target;
                                  const zf::S s58 = r4(rt, p57, t54);
                                  const zf::S r56 = s58;
                                  acc55.add(r56);
                                }
                                s51 = acc55.done();
                                rt.keep(k59, s51);
                              }
                              const zf::S r50 = s51;
                              acc49.add(r50);
                            }
                            s45 = acc49.done();
                            rt.keep(k60, s45);
                          }
                          const zf::S r44 = s45;
                          acc43.add(r44);
                        }
                        s39 = acc43.done();
                        rt.keep(k61, s39);
                      }
                      const zf::S r38 = s39;
                      acc37.add(r38);
                    }
                    s33 = acc37.done();
                    rt.keep(k62, s33);
                  }
                  const zf::S r32 = s33;
                  acc31.add(r32);
                }
                s27 = acc31.done();
                rt.keep(k63, s27);
              }
              const zf::S r26 = s27;
              acc25.add(r26);
            }
            s21 = acc25.done();
            rt.keep(k64, s21);
          }
          const zf::S r20 = s21;
          acc19.add(r20);
        }
        s15 = acc19.done();
        rt.keep(k65, s15);
      }
      const zf::S r14 = s15;
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s67 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s66;
  {
    zf::Acc acc71(st);
    for (zf::Arcs it68(st, s67); it68.next();) {
      rt.tick();
      const zf::Label h69 = it68.label;
      const zf::S t70 = it68.target;
      const zf::Path hp115 = zf::Path::one(h69);
      zf::S s73;
      zf::Key k138(-1406847434);
      k138.add(1626656303);
      k138.add(t70);
      k138.add(hp115);
      k138.add(a0);
      if (!rt.look(k138, s73)) {
        zf::Acc acc77(st);
        for (zf::Arcs it74(st, t70); it74.next();) {
          rt.tick();
          const zf::Label h75 = it74.label;
          const zf::S t76 = it74.target;
          const zf::Path hp116 = zf::Path::one(h75);
          const zf::Path p117 = zf::Path::cat(hp115, hp116);
          zf::S s79;
          zf::Key k137(-1420635056);
          k137.add(675719010);
          k137.add(t76);
          k137.add(p117);
          k137.add(a0);
          if (!rt.look(k137, s79)) {
            zf::Acc acc83(st);
            for (zf::Arcs it80(st, t76); it80.next();) {
              rt.tick();
              const zf::Label h81 = it80.label;
              const zf::S t82 = it80.target;
              const zf::Path hp118 = zf::Path::one(h81);
              const zf::Path p119 = zf::Path::cat(p117, hp118);
              zf::S s85;
              zf::Key k136(2123135611);
              k136.add(20618507);
              k136.add(t82);
              k136.add(p119);
              k136.add(a0);
              if (!rt.look(k136, s85)) {
                zf::Acc acc89(st);
                for (zf::Arcs it86(st, t82); it86.next();) {
                  rt.tick();
                  const zf::Label h87 = it86.label;
                  const zf::S t88 = it86.target;
                  const zf::Path hp120 = zf::Path::one(h87);
                  const zf::Path p121 = zf::Path::cat(p119, hp120);
                  zf::S s91;
                  zf::Key k135(1633587375);
                  k135.add(668779316);
                  k135.add(t88);
                  k135.add(p121);
                  k135.add(a0);
                  if (!rt.look(k135, s91)) {
                    zf::Acc acc95(st);
                    for (zf::Arcs it92(st, t88); it92.next();) {
                      rt.tick();
                      const zf::Label h93 = it92.label;
                      const zf::S t94 = it92.target;
                      const zf::Path hp122 = zf::Path::one(h93);
                      const zf::Path p123 = zf::Path::cat(p121, hp122);
                      zf::S s97;
                      zf::Key k134(-1563904412);
                      k134.add(97219449);
                      k134.add(t94);
                      k134.add(p123);
                      k134.add(a0);
                      if (!rt.look(k134, s97)) {
                        zf::Acc acc101(st);
                        for (zf::Arcs it98(st, t94); it98.next();) {
                          rt.tick();
                          const zf::Label h99 = it98.label;
                          const zf::S t100 = it98.target;
                          const zf::Path hp124 = zf::Path::one(h99);
                          const zf::Path p125 = zf::Path::cat(p123, hp124);
                          zf::S s103;
                          zf::Key k133(-748822910);
                          k133.add(-1201249690);
                          k133.add(t100);
                          k133.add(p125);
                          k133.add(a0);
                          if (!rt.look(k133, s103)) {
                            zf::Acc acc107(st);
                            for (zf::Arcs it104(st, t100); it104.next();) {
                              rt.tick();
                              const zf::Label h105 = it104.label;
                              const zf::S t106 = it104.target;
                              const zf::Path hp126 = zf::Path::one(h105);
                              const zf::Path p127 = zf::Path::cat(p125, hp126);
                              zf::S s109;
                              zf::Key k132(896459173);
                              k132.add(1227310535);
                              k132.add(t106);
                              k132.add(p127);
                              k132.add(a0);
                              if (!rt.look(k132, s109)) {
                                zf::Acc acc113(st);
                                for (zf::Arcs it110(st, t106); it110.next();) {
                                  rt.tick();
                                  const zf::Label h111 = it110.label;
                                  const zf::S t112 = it110.target;
                                  const zf::Path hp128 = zf::Path::one(h111);
                                  const zf::Path p129 = zf::Path::cat(p127, hp128);
                                  const zf::Path p130 = zf::Path::cat(a0, p129);
                                  const zf::S s131 = r0(rt, p130, t112);
                                  const zf::S r114 = s131;
                                  acc113.add(r114);
                                }
                                s109 = acc113.done();
                                rt.keep(k132, s109);
                              }
                              const zf::S r108 = s109;
                              acc107.add(r108);
                            }
                            s103 = acc107.done();
                            rt.keep(k133, s103);
                          }
                          const zf::S r102 = s103;
                          acc101.add(r102);
                        }
                        s97 = acc101.done();
                        rt.keep(k134, s97);
                      }
                      const zf::S r96 = s97;
                      acc95.add(r96);
                    }
                    s91 = acc95.done();
                    rt.keep(k135, s91);
                  }
                  const zf::S r90 = s91;
                  acc89.add(r90);
                }
                s85 = acc89.done();
                rt.keep(k136, s85);
              }
              const zf::S r84 = s85;
              acc83.add(r84);
            }
            s79 = acc83.done();
            rt.keep(k137, s79);
          }
          const zf::S r78 = s79;
          acc77.add(r78);
        }
        s73 = acc77.done();
        rt.keep(k138, s73);
      }
      const zf::S r72 = s73;
      acc71.add(r72);
    }
    s66 = acc71.done();
  }
  res7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s66)));
  rt.keep(k6, res7);
  return res7;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k139(-2);
  k139.add(a0);
  k139.add(b0);
  zf::S res140;
  if (rt.look(k139, res140)) return res140;
  const zf::S s142 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p190 = zf::Path::cat(a0, K[2]);
  zf::S s141;
  {
    zf::Acc acc146(st);
    for (zf::Arcs it143(st, s142); it143.next();) {
      rt.tick();
      const zf::Label h144 = it143.label;
      const zf::S t145 = it143.target;
      zf::S s148;
      zf::Key k198(-1772457507);
      k198.add(-324255269);
      k198.add(t145);
      k198.add(p190);
      if (!rt.look(k198, s148)) {
        zf::Acc acc152(st);
        for (zf::Arcs it149(st, t145); it149.next();) {
          rt.tick();
          const zf::Label h150 = it149.label;
          const zf::S t151 = it149.target;
          zf::S s154;
          zf::Key k197(181308250);
          k197.add(-890306124);
          k197.add(t151);
          k197.add(p190);
          if (!rt.look(k197, s154)) {
            zf::Acc acc158(st);
            for (zf::Arcs it155(st, t151); it155.next();) {
              rt.tick();
              const zf::Label h156 = it155.label;
              const zf::S t157 = it155.target;
              zf::S s160;
              zf::Key k196(-520726193);
              k196.add(39462307);
              k196.add(t157);
              k196.add(p190);
              if (!rt.look(k196, s160)) {
                zf::Acc acc164(st);
                for (zf::Arcs it161(st, t157); it161.next();) {
                  rt.tick();
                  const zf::Label h162 = it161.label;
                  const zf::S t163 = it161.target;
                  zf::S s166;
                  zf::Key k195(182675913);
                  k195.add(47011848);
                  k195.add(t163);
                  k195.add(p190);
                  if (!rt.look(k195, s166)) {
                    zf::Acc acc170(st);
                    for (zf::Arcs it167(st, t163); it167.next();) {
                      rt.tick();
                      const zf::Label h168 = it167.label;
                      const zf::S t169 = it167.target;
                      zf::S s172;
                      zf::Key k194(-1652753);
                      k194.add(-1790179389);
                      k194.add(t169);
                      k194.add(p190);
                      if (!rt.look(k194, s172)) {
                        zf::Acc acc176(st);
                        for (zf::Arcs it173(st, t169); it173.next();) {
                          rt.tick();
                          const zf::Label h174 = it173.label;
                          const zf::S t175 = it173.target;
                          zf::S s178;
                          zf::Key k193(-18279385);
                          k193.add(-639170508);
                          k193.add(t175);
                          k193.add(p190);
                          if (!rt.look(k193, s178)) {
                            zf::Acc acc182(st);
                            for (zf::Arcs it179(st, t175); it179.next();) {
                              rt.tick();
                              const zf::Label h180 = it179.label;
                              const zf::S t181 = it179.target;
                              zf::S s184;
                              zf::Key k192(-1064052147);
                              k192.add(1424573578);
                              k192.add(t181);
                              k192.add(p190);
                              if (!rt.look(k192, s184)) {
                                zf::Acc acc188(st);
                                for (zf::Arcs it185(st, t181); it185.next();) {
                                  rt.tick();
                                  const zf::Label h186 = it185.label;
                                  const zf::S t187 = it185.target;
                                  const zf::S s191 = r5(rt, p190, t187);
                                  const zf::S r189 = s191;
                                  acc188.add(r189);
                                }
                                s184 = acc188.done();
                                rt.keep(k192, s184);
                              }
                              const zf::S r183 = s184;
                              acc182.add(r183);
                            }
                            s178 = acc182.done();
                            rt.keep(k193, s178);
                          }
                          const zf::S r177 = s178;
                          acc176.add(r177);
                        }
                        s172 = acc176.done();
                        rt.keep(k194, s172);
                      }
                      const zf::S r171 = s172;
                      acc170.add(r171);
                    }
                    s166 = acc170.done();
                    rt.keep(k195, s166);
                  }
                  const zf::S r165 = s166;
                  acc164.add(r165);
                }
                s160 = acc164.done();
                rt.keep(k196, s160);
              }
              const zf::S r159 = s160;
              acc158.add(r159);
            }
            s154 = acc158.done();
            rt.keep(k197, s154);
          }
          const zf::S r153 = s154;
          acc152.add(r153);
        }
        s148 = acc152.done();
        rt.keep(k198, s148);
      }
      const zf::S r147 = s148;
      acc146.add(r147);
    }
    s141 = acc146.done();
  }
  const zf::S s200 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s199;
  {
    zf::Acc acc204(st);
    for (zf::Arcs it201(st, s200); it201.next();) {
      rt.tick();
      const zf::Label h202 = it201.label;
      const zf::S t203 = it201.target;
      const zf::Path hp248 = zf::Path::one(h202);
      zf::S s206;
      zf::Key k271(-114416241);
      k271.add(52871657);
      k271.add(t203);
      k271.add(hp248);
      k271.add(a0);
      if (!rt.look(k271, s206)) {
        zf::Acc acc210(st);
        for (zf::Arcs it207(st, t203); it207.next();) {
          rt.tick();
          const zf::Label h208 = it207.label;
          const zf::S t209 = it207.target;
          const zf::Path hp249 = zf::Path::one(h208);
          const zf::Path p250 = zf::Path::cat(hp248, hp249);
          zf::S s212;
          zf::Key k270(636986503);
          k270.add(-1464011345);
          k270.add(t209);
          k270.add(p250);
          k270.add(a0);
          if (!rt.look(k270, s212)) {
            zf::Acc acc216(st);
            for (zf::Arcs it213(st, t209); it213.next();) {
              rt.tick();
              const zf::Label h214 = it213.label;
              const zf::S t215 = it213.target;
              const zf::Path hp251 = zf::Path::one(h214);
              const zf::Path p252 = zf::Path::cat(p250, hp251);
              zf::S s218;
              zf::Key k269(-1382116269);
              k269.add(1296899105);
              k269.add(t215);
              k269.add(p252);
              k269.add(a0);
              if (!rt.look(k269, s218)) {
                zf::Acc acc222(st);
                for (zf::Arcs it219(st, t215); it219.next();) {
                  rt.tick();
                  const zf::Label h220 = it219.label;
                  const zf::S t221 = it219.target;
                  const zf::Path hp253 = zf::Path::one(h220);
                  const zf::Path p254 = zf::Path::cat(p252, hp253);
                  zf::S s224;
                  zf::Key k268(419515906);
                  k268.add(128336079);
                  k268.add(t221);
                  k268.add(p254);
                  k268.add(a0);
                  if (!rt.look(k268, s224)) {
                    zf::Acc acc228(st);
                    for (zf::Arcs it225(st, t221); it225.next();) {
                      rt.tick();
                      const zf::Label h226 = it225.label;
                      const zf::S t227 = it225.target;
                      const zf::Path hp255 = zf::Path::one(h226);
                      const zf::Path p256 = zf::Path::cat(p254, hp255);
                      zf::S s230;
                      zf::Key k267(1868811804);
                      k267.add(-559354861);
                      k267.add(t227);
                      k267.add(p256);
                      k267.add(a0);
                      if (!rt.look(k267, s230)) {
                        zf::Acc acc234(st);
                        for (zf::Arcs it231(st, t227); it231.next();) {
                          rt.tick();
                          const zf::Label h232 = it231.label;
                          const zf::S t233 = it231.target;
                          const zf::Path hp257 = zf::Path::one(h232);
                          const zf::Path p258 = zf::Path::cat(p256, hp257);
                          zf::S s236;
                          zf::Key k266(362744117);
                          k266.add(-2056313011);
                          k266.add(t233);
                          k266.add(p258);
                          k266.add(a0);
                          if (!rt.look(k266, s236)) {
                            zf::Acc acc240(st);
                            for (zf::Arcs it237(st, t233); it237.next();) {
                              rt.tick();
                              const zf::Label h238 = it237.label;
                              const zf::S t239 = it237.target;
                              const zf::Path hp259 = zf::Path::one(h238);
                              const zf::Path p260 = zf::Path::cat(p258, hp259);
                              zf::S s242;
                              zf::Key k265(-1717864774);
                              k265.add(1651181701);
                              k265.add(t239);
                              k265.add(p260);
                              k265.add(a0);
                              if (!rt.look(k265, s242)) {
                                zf::Acc acc246(st);
                                for (zf::Arcs it243(st, t239); it243.next();) {
                                  rt.tick();
                                  const zf::Label h244 = it243.label;
                                  const zf::S t245 = it243.target;
                                  const zf::Path hp261 = zf::Path::one(h244);
                                  const zf::Path p262 = zf::Path::cat(p260, hp261);
                                  const zf::Path p263 = zf::Path::cat(a0, p262);
                                  const zf::S s264 = r1(rt, p263, t245);
                                  const zf::S r247 = s264;
                                  acc246.add(r247);
                                }
                                s242 = acc246.done();
                                rt.keep(k265, s242);
                              }
                              const zf::S r241 = s242;
                              acc240.add(r241);
                            }
                            s236 = acc240.done();
                            rt.keep(k266, s236);
                          }
                          const zf::S r235 = s236;
                          acc234.add(r235);
                        }
                        s230 = acc234.done();
                        rt.keep(k267, s230);
                      }
                      const zf::S r229 = s230;
                      acc228.add(r229);
                    }
                    s224 = acc228.done();
                    rt.keep(k268, s224);
                  }
                  const zf::S r223 = s224;
                  acc222.add(r223);
                }
                s218 = acc222.done();
                rt.keep(k269, s218);
              }
              const zf::S r217 = s218;
              acc216.add(r217);
            }
            s212 = acc216.done();
            rt.keep(k270, s212);
          }
          const zf::S r211 = s212;
          acc210.add(r211);
        }
        s206 = acc210.done();
        rt.keep(k271, s206);
      }
      const zf::S r205 = s206;
      acc204.add(r205);
    }
    s199 = acc204.done();
  }
  res140 = zf::mat(st, zf::uni(zf::base(s141), zf::base(s199)));
  rt.keep(k139, res140);
  return res140;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k272(-3);
  k272.add(a0);
  k272.add(b0);
  zf::S res273;
  if (rt.look(k272, res273)) return res273;
  const zf::S s275 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p323 = zf::Path::cat(a0, K[2]);
  zf::S s274;
  {
    zf::Acc acc279(st);
    for (zf::Arcs it276(st, s275); it276.next();) {
      rt.tick();
      const zf::Label h277 = it276.label;
      const zf::S t278 = it276.target;
      zf::S s281;
      zf::Key k331(2067624873);
      k331.add(2031342715);
      k331.add(t278);
      k331.add(p323);
      if (!rt.look(k331, s281)) {
        zf::Acc acc285(st);
        for (zf::Arcs it282(st, t278); it282.next();) {
          rt.tick();
          const zf::Label h283 = it282.label;
          const zf::S t284 = it282.target;
          zf::S s287;
          zf::Key k330(-1899177579);
          k330.add(-421110445);
          k330.add(t284);
          k330.add(p323);
          if (!rt.look(k330, s287)) {
            zf::Acc acc291(st);
            for (zf::Arcs it288(st, t284); it288.next();) {
              rt.tick();
              const zf::Label h289 = it288.label;
              const zf::S t290 = it288.target;
              zf::S s293;
              zf::Key k329(-257823178);
              k329.add(-1825684791);
              k329.add(t290);
              k329.add(p323);
              if (!rt.look(k329, s293)) {
                zf::Acc acc297(st);
                for (zf::Arcs it294(st, t290); it294.next();) {
                  rt.tick();
                  const zf::Label h295 = it294.label;
                  const zf::S t296 = it294.target;
                  zf::S s299;
                  zf::Key k328(1913252905);
                  k328.add(-410441987);
                  k328.add(t296);
                  k328.add(p323);
                  if (!rt.look(k328, s299)) {
                    zf::Acc acc303(st);
                    for (zf::Arcs it300(st, t296); it300.next();) {
                      rt.tick();
                      const zf::Label h301 = it300.label;
                      const zf::S t302 = it300.target;
                      zf::S s305;
                      zf::Key k327(-1318627956);
                      k327.add(-742600049);
                      k327.add(t302);
                      k327.add(p323);
                      if (!rt.look(k327, s305)) {
                        zf::Acc acc309(st);
                        for (zf::Arcs it306(st, t302); it306.next();) {
                          rt.tick();
                          const zf::Label h307 = it306.label;
                          const zf::S t308 = it306.target;
                          zf::S s311;
                          zf::Key k326(-564327787);
                          k326.add(432850079);
                          k326.add(t308);
                          k326.add(p323);
                          if (!rt.look(k326, s311)) {
                            zf::Acc acc315(st);
                            for (zf::Arcs it312(st, t308); it312.next();) {
                              rt.tick();
                              const zf::Label h313 = it312.label;
                              const zf::S t314 = it312.target;
                              zf::S s317;
                              zf::Key k325(210104259);
                              k325.add(1883841229);
                              k325.add(t314);
                              k325.add(p323);
                              if (!rt.look(k325, s317)) {
                                zf::Acc acc321(st);
                                for (zf::Arcs it318(st, t314); it318.next();) {
                                  rt.tick();
                                  const zf::Label h319 = it318.label;
                                  const zf::S t320 = it318.target;
                                  const zf::S s324 = r6(rt, p323, t320);
                                  const zf::S r322 = s324;
                                  acc321.add(r322);
                                }
                                s317 = acc321.done();
                                rt.keep(k325, s317);
                              }
                              const zf::S r316 = s317;
                              acc315.add(r316);
                            }
                            s311 = acc315.done();
                            rt.keep(k326, s311);
                          }
                          const zf::S r310 = s311;
                          acc309.add(r310);
                        }
                        s305 = acc309.done();
                        rt.keep(k327, s305);
                      }
                      const zf::S r304 = s305;
                      acc303.add(r304);
                    }
                    s299 = acc303.done();
                    rt.keep(k328, s299);
                  }
                  const zf::S r298 = s299;
                  acc297.add(r298);
                }
                s293 = acc297.done();
                rt.keep(k329, s293);
              }
              const zf::S r292 = s293;
              acc291.add(r292);
            }
            s287 = acc291.done();
            rt.keep(k330, s287);
          }
          const zf::S r286 = s287;
          acc285.add(r286);
        }
        s281 = acc285.done();
        rt.keep(k331, s281);
      }
      const zf::S r280 = s281;
      acc279.add(r280);
    }
    s274 = acc279.done();
  }
  const zf::S s333 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s332;
  {
    zf::Acc acc337(st);
    for (zf::Arcs it334(st, s333); it334.next();) {
      rt.tick();
      const zf::Label h335 = it334.label;
      const zf::S t336 = it334.target;
      const zf::Path hp381 = zf::Path::one(h335);
      zf::S s339;
      zf::Key k404(-719681119);
      k404.add(1850362334);
      k404.add(t336);
      k404.add(hp381);
      k404.add(a0);
      if (!rt.look(k404, s339)) {
        zf::Acc acc343(st);
        for (zf::Arcs it340(st, t336); it340.next();) {
          rt.tick();
          const zf::Label h341 = it340.label;
          const zf::S t342 = it340.target;
          const zf::Path hp382 = zf::Path::one(h341);
          const zf::Path p383 = zf::Path::cat(hp381, hp382);
          zf::S s345;
          zf::Key k403(-231195672);
          k403.add(-880137172);
          k403.add(t342);
          k403.add(p383);
          k403.add(a0);
          if (!rt.look(k403, s345)) {
            zf::Acc acc349(st);
            for (zf::Arcs it346(st, t342); it346.next();) {
              rt.tick();
              const zf::Label h347 = it346.label;
              const zf::S t348 = it346.target;
              const zf::Path hp384 = zf::Path::one(h347);
              const zf::Path p385 = zf::Path::cat(p383, hp384);
              zf::S s351;
              zf::Key k402(-1758061487);
              k402.add(200997814);
              k402.add(t348);
              k402.add(p385);
              k402.add(a0);
              if (!rt.look(k402, s351)) {
                zf::Acc acc355(st);
                for (zf::Arcs it352(st, t348); it352.next();) {
                  rt.tick();
                  const zf::Label h353 = it352.label;
                  const zf::S t354 = it352.target;
                  const zf::Path hp386 = zf::Path::one(h353);
                  const zf::Path p387 = zf::Path::cat(p385, hp386);
                  zf::S s357;
                  zf::Key k401(-464502657);
                  k401.add(1713181713);
                  k401.add(t354);
                  k401.add(p387);
                  k401.add(a0);
                  if (!rt.look(k401, s357)) {
                    zf::Acc acc361(st);
                    for (zf::Arcs it358(st, t354); it358.next();) {
                      rt.tick();
                      const zf::Label h359 = it358.label;
                      const zf::S t360 = it358.target;
                      const zf::Path hp388 = zf::Path::one(h359);
                      const zf::Path p389 = zf::Path::cat(p387, hp388);
                      zf::S s363;
                      zf::Key k400(-1432478116);
                      k400.add(955663692);
                      k400.add(t360);
                      k400.add(p389);
                      k400.add(a0);
                      if (!rt.look(k400, s363)) {
                        zf::Acc acc367(st);
                        for (zf::Arcs it364(st, t360); it364.next();) {
                          rt.tick();
                          const zf::Label h365 = it364.label;
                          const zf::S t366 = it364.target;
                          const zf::Path hp390 = zf::Path::one(h365);
                          const zf::Path p391 = zf::Path::cat(p389, hp390);
                          zf::S s369;
                          zf::Key k399(788203706);
                          k399.add(-1293854661);
                          k399.add(t366);
                          k399.add(p391);
                          k399.add(a0);
                          if (!rt.look(k399, s369)) {
                            zf::Acc acc373(st);
                            for (zf::Arcs it370(st, t366); it370.next();) {
                              rt.tick();
                              const zf::Label h371 = it370.label;
                              const zf::S t372 = it370.target;
                              const zf::Path hp392 = zf::Path::one(h371);
                              const zf::Path p393 = zf::Path::cat(p391, hp392);
                              zf::S s375;
                              zf::Key k398(-621603590);
                              k398.add(-645017342);
                              k398.add(t372);
                              k398.add(p393);
                              k398.add(a0);
                              if (!rt.look(k398, s375)) {
                                zf::Acc acc379(st);
                                for (zf::Arcs it376(st, t372); it376.next();) {
                                  rt.tick();
                                  const zf::Label h377 = it376.label;
                                  const zf::S t378 = it376.target;
                                  const zf::Path hp394 = zf::Path::one(h377);
                                  const zf::Path p395 = zf::Path::cat(p393, hp394);
                                  const zf::Path p396 = zf::Path::cat(a0, p395);
                                  const zf::S s397 = r2(rt, p396, t378);
                                  const zf::S r380 = s397;
                                  acc379.add(r380);
                                }
                                s375 = acc379.done();
                                rt.keep(k398, s375);
                              }
                              const zf::S r374 = s375;
                              acc373.add(r374);
                            }
                            s369 = acc373.done();
                            rt.keep(k399, s369);
                          }
                          const zf::S r368 = s369;
                          acc367.add(r368);
                        }
                        s363 = acc367.done();
                        rt.keep(k400, s363);
                      }
                      const zf::S r362 = s363;
                      acc361.add(r362);
                    }
                    s357 = acc361.done();
                    rt.keep(k401, s357);
                  }
                  const zf::S r356 = s357;
                  acc355.add(r356);
                }
                s351 = acc355.done();
                rt.keep(k402, s351);
              }
              const zf::S r350 = s351;
              acc349.add(r350);
            }
            s345 = acc349.done();
            rt.keep(k403, s345);
          }
          const zf::S r344 = s345;
          acc343.add(r344);
        }
        s339 = acc343.done();
        rt.keep(k404, s339);
      }
      const zf::S r338 = s339;
      acc337.add(r338);
    }
    s332 = acc337.done();
  }
  res273 = zf::mat(st, zf::uni(zf::base(s274), zf::base(s332)));
  rt.keep(k272, res273);
  return res273;
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k405(-4);
  k405.add(b0);
  k405.add(b1);
  k405.add(b2);
  zf::S res406;
  if (rt.look(k405, res406)) return res406;
  const zf::S s407 = st.range(b2, 1, 2);
  const zf::S s408 = r7(rt, K[1], s407, b1, b0, b2);
  res406 = s408;
  rt.keep(k405, res406);
  return res406;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k409(-5);
  k409.add(a0);
  k409.add(b0);
  zf::S res410;
  if (rt.look(k409, res410)) return res410;
  const zf::S s411 = r8(rt, K[1], a0, b0);
  res410 = s411;
  rt.keep(k409, res410);
  return res410;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k412(-6);
  k412.add(a0);
  k412.add(b0);
  zf::S res413;
  if (rt.look(k412, res413)) return res413;
  res413 = zf::mat(st, zf::single(st, a0));
  rt.keep(k412, res413);
  return res413;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k414(-7);
  k414.add(a0);
  k414.add(b0);
  zf::S res415;
  if (rt.look(k414, res415)) return res415;
  res415 = zf::mat(st, zf::single(st, a0));
  rt.keep(k414, res415);
  return res415;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k416(-8);
  k416.add(a0);
  k416.add(b0);
  k416.add(b1);
  k416.add(b2);
  k416.add(b3);
  zf::S res417;
  if (rt.look(k416, res417)) return res417;
  const zf::S s419 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p426 = zf::Path::cat(a0, K[2]);
  zf::S s418;
  {
    zf::Acc acc423(st);
    for (zf::Arcs it420(st, s419); it420.next();) {
      rt.tick();
      const zf::Label h421 = it420.label;
      const zf::S t422 = it420.target;
      zf::Key k425(1512910631);
      k425.add(563881486);
      k425.add(h421);
      k425.add(t422);
      k425.add(p426);
      k425.add(b1);
      k425.add(b2);
      k425.add(b3);
      zf::S r424;
      if (!rt.look(k425, r424)) {
        zf::S s427;
        zf::Key k483(-1097942279);
        k483.add(786285752);
        k483.add(t422);
        k483.add(p426);
        k483.add(b1);
        k483.add(b2);
        k483.add(b3);
        if (!rt.look(k483, s427)) {
          zf::Acc acc431(st);
          for (zf::Arcs it428(st, t422); it428.next();) {
            rt.tick();
            const zf::Label h429 = it428.label;
            const zf::S t430 = it428.target;
            zf::Key k433(-1097942279);
            k433.add(-786285753);
            k433.add(h429);
            k433.add(t430);
            k433.add(p426);
            k433.add(b1);
            k433.add(b2);
            k433.add(b3);
            zf::S r432;
            if (!rt.look(k433, r432)) {
              zf::S s434;
              zf::Key k482(610749978);
              k482.add(-1219751089);
              k482.add(t430);
              k482.add(p426);
              k482.add(b1);
              k482.add(b2);
              k482.add(b3);
              if (!rt.look(k482, s434)) {
                zf::Acc acc438(st);
                for (zf::Arcs it435(st, t430); it435.next();) {
                  rt.tick();
                  const zf::Label h436 = it435.label;
                  const zf::S t437 = it435.target;
                  zf::Key k440(610749978);
                  k440.add(1219751088);
                  k440.add(h436);
                  k440.add(t437);
                  k440.add(p426);
                  k440.add(b1);
                  k440.add(b2);
                  k440.add(b3);
                  zf::S r439;
                  if (!rt.look(k440, r439)) {
                    zf::S s441;
                    zf::Key k481(1492855946);
                    k481.add(962417500);
                    k481.add(t437);
                    k481.add(p426);
                    k481.add(b1);
                    k481.add(b2);
                    k481.add(b3);
                    if (!rt.look(k481, s441)) {
                      zf::Acc acc445(st);
                      for (zf::Arcs it442(st, t437); it442.next();) {
                        rt.tick();
                        const zf::Label h443 = it442.label;
                        const zf::S t444 = it442.target;
                        zf::Key k447(1492855946);
                        k447.add(-962417501);
                        k447.add(h443);
                        k447.add(t444);
                        k447.add(p426);
                        k447.add(b1);
                        k447.add(b2);
                        k447.add(b3);
                        zf::S r446;
                        if (!rt.look(k447, r446)) {
                          zf::S s448;
                          zf::Key k480(-564654113);
                          k480.add(-1025910337);
                          k480.add(t444);
                          k480.add(p426);
                          k480.add(b1);
                          k480.add(b2);
                          k480.add(b3);
                          if (!rt.look(k480, s448)) {
                            zf::Acc acc452(st);
                            for (zf::Arcs it449(st, t444); it449.next();) {
                              rt.tick();
                              const zf::Label h450 = it449.label;
                              const zf::S t451 = it449.target;
                              zf::Key k454(-564654113);
                              k454.add(1025910336);
                              k454.add(h450);
                              k454.add(t451);
                              k454.add(p426);
                              k454.add(b1);
                              k454.add(b2);
                              k454.add(b3);
                              zf::S r453;
                              if (!rt.look(k454, r453)) {
                                zf::S s455;
                                zf::Key k479(-1313748745);
                                k479.add(1876049880);
                                k479.add(t451);
                                k479.add(p426);
                                k479.add(b1);
                                k479.add(b2);
                                k479.add(b3);
                                if (!rt.look(k479, s455)) {
                                  zf::Acc acc459(st);
                                  for (zf::Arcs it456(st, t451); it456.next();) {
                                    rt.tick();
                                    const zf::Label h457 = it456.label;
                                    const zf::S t458 = it456.target;
                                    zf::Key k461(-1313748745);
                                    k461.add(-1876049881);
                                    k461.add(h457);
                                    k461.add(t458);
                                    k461.add(p426);
                                    k461.add(b1);
                                    k461.add(b2);
                                    k461.add(b3);
                                    zf::S r460;
                                    if (!rt.look(k461, r460)) {
                                      zf::S s462;
                                      zf::Key k478(220162230);
                                      k478.add(295854983);
                                      k478.add(t458);
                                      k478.add(p426);
                                      k478.add(b1);
                                      k478.add(b2);
                                      k478.add(b3);
                                      if (!rt.look(k478, s462)) {
                                        zf::Acc acc466(st);
                                        for (zf::Arcs it463(st, t458); it463.next();) {
                                          rt.tick();
                                          const zf::Label h464 = it463.label;
                                          const zf::S t465 = it463.target;
                                          zf::Key k468(220162230);
                                          k468.add(-295854984);
                                          k468.add(h464);
                                          k468.add(t465);
                                          k468.add(p426);
                                          k468.add(b1);
                                          k468.add(b2);
                                          k468.add(b3);
                                          zf::S r467;
                                          if (!rt.look(k468, r467)) {
                                            zf::S s469;
                                            zf::Key k477(1241295736);
                                            k477.add(-1351661780);
                                            k477.add(t465);
                                            k477.add(p426);
                                            k477.add(b1);
                                            k477.add(b2);
                                            k477.add(b3);
                                            if (!rt.look(k477, s469)) {
                                              zf::Acc acc473(st);
                                              for (zf::Arcs it470(st, t465); it470.next();) {
                                                rt.tick();
                                                const zf::Label h471 = it470.label;
                                                const zf::S t472 = it470.target;
                                                zf::Key k475(1241295736);
                                                k475.add(1351661779);
                                                k475.add(h471);
                                                k475.add(t472);
                                                k475.add(p426);
                                                k475.add(b1);
                                                k475.add(b2);
                                                k475.add(b3);
                                                zf::S r474;
                                                if (!rt.look(k475, r474)) {
                                                const zf::S s476 = r9(rt, p426, t472, b1, b2, b3);
                                                  r474 = s476;
                                                  rt.keep(k475, r474);
                                                }
                                                acc473.add(r474);
                                              }
                                              s469 = acc473.done();
                                              rt.keep(k477, s469);
                                            }
                                            r467 = s469;
                                            rt.keep(k468, r467);
                                          }
                                          acc466.add(r467);
                                        }
                                        s462 = acc466.done();
                                        rt.keep(k478, s462);
                                      }
                                      r460 = s462;
                                      rt.keep(k461, r460);
                                    }
                                    acc459.add(r460);
                                  }
                                  s455 = acc459.done();
                                  rt.keep(k479, s455);
                                }
                                r453 = s455;
                                rt.keep(k454, r453);
                              }
                              acc452.add(r453);
                            }
                            s448 = acc452.done();
                            rt.keep(k480, s448);
                          }
                          r446 = s448;
                          rt.keep(k447, r446);
                        }
                        acc445.add(r446);
                      }
                      s441 = acc445.done();
                      rt.keep(k481, s441);
                    }
                    r439 = s441;
                    rt.keep(k440, r439);
                  }
                  acc438.add(r439);
                }
                s434 = acc438.done();
                rt.keep(k482, s434);
              }
              r432 = s434;
              rt.keep(k433, r432);
            }
            acc431.add(r432);
          }
          s427 = acc431.done();
          rt.keep(k483, s427);
        }
        r424 = s427;
        rt.keep(k425, r424);
      }
      acc423.add(r424);
    }
    s418 = acc423.done();
  }
  const zf::S s485 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s484;
  {
    zf::Acc acc489(st);
    for (zf::Arcs it486(st, s485); it486.next();) {
      rt.tick();
      const zf::Label h487 = it486.label;
      const zf::S t488 = it486.target;
      zf::Key k491(438725785);
      k491.add(-792512671);
      k491.add(h487);
      k491.add(t488);
      k491.add(a0);
      k491.add(b1);
      k491.add(b2);
      k491.add(b3);
      zf::S r490;
      if (!rt.look(k491, r490)) {
        const zf::Path hp499 = zf::Path::one(h487);
        zf::S s492;
        zf::Key k564(-1389404974);
        k564.add(-1233127854);
        k564.add(t488);
        k564.add(hp499);
        k564.add(a0);
        k564.add(b1);
        k564.add(b2);
        k564.add(b3);
        if (!rt.look(k564, s492)) {
          zf::Acc acc496(st);
          for (zf::Arcs it493(st, t488); it493.next();) {
            rt.tick();
            const zf::Label h494 = it493.label;
            const zf::S t495 = it493.target;
            zf::Key k498(-1389404974);
            k498.add(1233127853);
            k498.add(h494);
            k498.add(t495);
            k498.add(hp499);
            k498.add(a0);
            k498.add(b1);
            k498.add(b2);
            k498.add(b3);
            zf::S r497;
            if (!rt.look(k498, r497)) {
              const zf::Path hp507 = zf::Path::one(h494);
              const zf::Path p508 = zf::Path::cat(hp499, hp507);
              zf::S s500;
              zf::Key k563(2008598076);
              k563.add(-411461974);
              k563.add(t495);
              k563.add(p508);
              k563.add(a0);
              k563.add(b1);
              k563.add(b2);
              k563.add(b3);
              if (!rt.look(k563, s500)) {
                zf::Acc acc504(st);
                for (zf::Arcs it501(st, t495); it501.next();) {
                  rt.tick();
                  const zf::Label h502 = it501.label;
                  const zf::S t503 = it501.target;
                  zf::Key k506(2008598076);
                  k506.add(411461973);
                  k506.add(h502);
                  k506.add(t503);
                  k506.add(p508);
                  k506.add(a0);
                  k506.add(b1);
                  k506.add(b2);
                  k506.add(b3);
                  zf::S r505;
                  if (!rt.look(k506, r505)) {
                    const zf::Path hp516 = zf::Path::one(h502);
                    const zf::Path p517 = zf::Path::cat(p508, hp516);
                    zf::S s509;
                    zf::Key k562(-369917126);
                    k562.add(-1063807182);
                    k562.add(t503);
                    k562.add(p517);
                    k562.add(a0);
                    k562.add(b1);
                    k562.add(b2);
                    k562.add(b3);
                    if (!rt.look(k562, s509)) {
                      zf::Acc acc513(st);
                      for (zf::Arcs it510(st, t503); it510.next();) {
                        rt.tick();
                        const zf::Label h511 = it510.label;
                        const zf::S t512 = it510.target;
                        zf::Key k515(-369917126);
                        k515.add(1063807181);
                        k515.add(h511);
                        k515.add(t512);
                        k515.add(p517);
                        k515.add(a0);
                        k515.add(b1);
                        k515.add(b2);
                        k515.add(b3);
                        zf::S r514;
                        if (!rt.look(k515, r514)) {
                          const zf::Path hp525 = zf::Path::one(h511);
                          const zf::Path p526 = zf::Path::cat(p517, hp525);
                          zf::S s518;
                          zf::Key k561(-953589766);
                          k561.add(1701483672);
                          k561.add(t512);
                          k561.add(p526);
                          k561.add(a0);
                          k561.add(b1);
                          k561.add(b2);
                          k561.add(b3);
                          if (!rt.look(k561, s518)) {
                            zf::Acc acc522(st);
                            for (zf::Arcs it519(st, t512); it519.next();) {
                              rt.tick();
                              const zf::Label h520 = it519.label;
                              const zf::S t521 = it519.target;
                              zf::Key k524(-953589766);
                              k524.add(-1701483673);
                              k524.add(h520);
                              k524.add(t521);
                              k524.add(p526);
                              k524.add(a0);
                              k524.add(b1);
                              k524.add(b2);
                              k524.add(b3);
                              zf::S r523;
                              if (!rt.look(k524, r523)) {
                                const zf::Path hp534 = zf::Path::one(h520);
                                const zf::Path p535 = zf::Path::cat(p526, hp534);
                                zf::S s527;
                                zf::Key k560(-1603525489);
                                k560.add(-1699470476);
                                k560.add(t521);
                                k560.add(p535);
                                k560.add(a0);
                                k560.add(b1);
                                k560.add(b2);
                                k560.add(b3);
                                if (!rt.look(k560, s527)) {
                                  zf::Acc acc531(st);
                                  for (zf::Arcs it528(st, t521); it528.next();) {
                                    rt.tick();
                                    const zf::Label h529 = it528.label;
                                    const zf::S t530 = it528.target;
                                    zf::Key k533(-1603525489);
                                    k533.add(1699470475);
                                    k533.add(h529);
                                    k533.add(t530);
                                    k533.add(p535);
                                    k533.add(a0);
                                    k533.add(b1);
                                    k533.add(b2);
                                    k533.add(b3);
                                    zf::S r532;
                                    if (!rt.look(k533, r532)) {
                                      const zf::Path hp543 = zf::Path::one(h529);
                                      const zf::Path p544 = zf::Path::cat(p535, hp543);
                                      zf::S s536;
                                      zf::Key k559(-1911268985);
                                      k559.add(-2036820026);
                                      k559.add(t530);
                                      k559.add(p544);
                                      k559.add(a0);
                                      k559.add(b1);
                                      k559.add(b2);
                                      k559.add(b3);
                                      if (!rt.look(k559, s536)) {
                                        zf::Acc acc540(st);
                                        for (zf::Arcs it537(st, t530); it537.next();) {
                                          rt.tick();
                                          const zf::Label h538 = it537.label;
                                          const zf::S t539 = it537.target;
                                          zf::Key k542(-1911268985);
                                          k542.add(2036820025);
                                          k542.add(h538);
                                          k542.add(t539);
                                          k542.add(p544);
                                          k542.add(a0);
                                          k542.add(b1);
                                          k542.add(b2);
                                          k542.add(b3);
                                          zf::S r541;
                                          if (!rt.look(k542, r541)) {
                                            const zf::Path hp552 = zf::Path::one(h538);
                                            const zf::Path p553 = zf::Path::cat(p544, hp552);
                                            zf::S s545;
                                            zf::Key k558(-1597676324);
                                            k558.add(-245816010);
                                            k558.add(t539);
                                            k558.add(p553);
                                            k558.add(a0);
                                            k558.add(b1);
                                            k558.add(b2);
                                            k558.add(b3);
                                            if (!rt.look(k558, s545)) {
                                              zf::Acc acc549(st);
                                              for (zf::Arcs it546(st, t539); it546.next();) {
                                                rt.tick();
                                                const zf::Label h547 = it546.label;
                                                const zf::S t548 = it546.target;
                                                zf::Key k551(-1597676324);
                                                k551.add(245816009);
                                                k551.add(h547);
                                                k551.add(t548);
                                                k551.add(p553);
                                                k551.add(a0);
                                                k551.add(b1);
                                                k551.add(b2);
                                                k551.add(b3);
                                                zf::S r550;
                                                if (!rt.look(k551, r550)) {
                                                const zf::Path hp554 = zf::Path::one(h547);
                                                const zf::Path p555 = zf::Path::cat(p553, hp554);
                                                const zf::Path p556 = zf::Path::cat(a0, p555);
                                                const zf::S s557 = r7(rt, p556, t548, b1, b2, b3);
                                                  r550 = s557;
                                                  rt.keep(k551, r550);
                                                }
                                                acc549.add(r550);
                                              }
                                              s545 = acc549.done();
                                              rt.keep(k558, s545);
                                            }
                                            r541 = s545;
                                            rt.keep(k542, r541);
                                          }
                                          acc540.add(r541);
                                        }
                                        s536 = acc540.done();
                                        rt.keep(k559, s536);
                                      }
                                      r532 = s536;
                                      rt.keep(k533, r532);
                                    }
                                    acc531.add(r532);
                                  }
                                  s527 = acc531.done();
                                  rt.keep(k560, s527);
                                }
                                r523 = s527;
                                rt.keep(k524, r523);
                              }
                              acc522.add(r523);
                            }
                            s518 = acc522.done();
                            rt.keep(k561, s518);
                          }
                          r514 = s518;
                          rt.keep(k515, r514);
                        }
                        acc513.add(r514);
                      }
                      s509 = acc513.done();
                      rt.keep(k562, s509);
                    }
                    r505 = s509;
                    rt.keep(k506, r505);
                  }
                  acc504.add(r505);
                }
                s500 = acc504.done();
                rt.keep(k563, s500);
              }
              r497 = s500;
              rt.keep(k498, r497);
            }
            acc496.add(r497);
          }
          s492 = acc496.done();
          rt.keep(k564, s492);
        }
        r490 = s492;
        rt.keep(k491, r490);
      }
      acc489.add(r490);
    }
    s484 = acc489.done();
  }
  res417 = zf::mat(st, zf::uni(zf::base(s418), zf::base(s484)));
  rt.keep(k416, res417);
  return res417;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k565(-9);
  k565.add(a0);
  k565.add(a1);
  k565.add(b0);
  zf::S res566;
  if (rt.look(k565, res566)) return res566;
  const zf::S s568 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p616 = zf::Path::cat(a0, K[2]);
  zf::S s567;
  {
    zf::Acc acc572(st);
    for (zf::Arcs it569(st, s568); it569.next();) {
      rt.tick();
      const zf::Label h570 = it569.label;
      const zf::S t571 = it569.target;
      zf::S s574;
      zf::Key k624(204849513);
      k624.add(1336716021);
      k624.add(t571);
      k624.add(p616);
      k624.add(a1);
      if (!rt.look(k624, s574)) {
        zf::Acc acc578(st);
        for (zf::Arcs it575(st, t571); it575.next();) {
          rt.tick();
          const zf::Label h576 = it575.label;
          const zf::S t577 = it575.target;
          zf::S s580;
          zf::Key k623(1903859229);
          k623.add(-1557206485);
          k623.add(t577);
          k623.add(p616);
          k623.add(a1);
          if (!rt.look(k623, s580)) {
            zf::Acc acc584(st);
            for (zf::Arcs it581(st, t577); it581.next();) {
              rt.tick();
              const zf::Label h582 = it581.label;
              const zf::S t583 = it581.target;
              zf::S s586;
              zf::Key k622(-1118961067);
              k622.add(-1703283713);
              k622.add(t583);
              k622.add(p616);
              k622.add(a1);
              if (!rt.look(k622, s586)) {
                zf::Acc acc590(st);
                for (zf::Arcs it587(st, t583); it587.next();) {
                  rt.tick();
                  const zf::Label h588 = it587.label;
                  const zf::S t589 = it587.target;
                  zf::S s592;
                  zf::Key k621(1671954972);
                  k621.add(1430684433);
                  k621.add(t589);
                  k621.add(p616);
                  k621.add(a1);
                  if (!rt.look(k621, s592)) {
                    zf::Acc acc596(st);
                    for (zf::Arcs it593(st, t589); it593.next();) {
                      rt.tick();
                      const zf::Label h594 = it593.label;
                      const zf::S t595 = it593.target;
                      zf::S s598;
                      zf::Key k620(-799621453);
                      k620.add(-2061504383);
                      k620.add(t595);
                      k620.add(p616);
                      k620.add(a1);
                      if (!rt.look(k620, s598)) {
                        zf::Acc acc602(st);
                        for (zf::Arcs it599(st, t595); it599.next();) {
                          rt.tick();
                          const zf::Label h600 = it599.label;
                          const zf::S t601 = it599.target;
                          zf::S s604;
                          zf::Key k619(-131639991);
                          k619.add(1823482863);
                          k619.add(t601);
                          k619.add(p616);
                          k619.add(a1);
                          if (!rt.look(k619, s604)) {
                            zf::Acc acc608(st);
                            for (zf::Arcs it605(st, t601); it605.next();) {
                              rt.tick();
                              const zf::Label h606 = it605.label;
                              const zf::S t607 = it605.target;
                              zf::S s610;
                              zf::Key k618(-382408632);
                              k618.add(2012597186);
                              k618.add(t607);
                              k618.add(p616);
                              k618.add(a1);
                              if (!rt.look(k618, s610)) {
                                zf::Acc acc614(st);
                                for (zf::Arcs it611(st, t607); it611.next();) {
                                  rt.tick();
                                  const zf::Label h612 = it611.label;
                                  const zf::S t613 = it611.target;
                                  const zf::S s617 = r10(rt, p616, a1, t613);
                                  const zf::S r615 = s617;
                                  acc614.add(r615);
                                }
                                s610 = acc614.done();
                                rt.keep(k618, s610);
                              }
                              const zf::S r609 = s610;
                              acc608.add(r609);
                            }
                            s604 = acc608.done();
                            rt.keep(k619, s604);
                          }
                          const zf::S r603 = s604;
                          acc602.add(r603);
                        }
                        s598 = acc602.done();
                        rt.keep(k620, s598);
                      }
                      const zf::S r597 = s598;
                      acc596.add(r597);
                    }
                    s592 = acc596.done();
                    rt.keep(k621, s592);
                  }
                  const zf::S r591 = s592;
                  acc590.add(r591);
                }
                s586 = acc590.done();
                rt.keep(k622, s586);
              }
              const zf::S r585 = s586;
              acc584.add(r585);
            }
            s580 = acc584.done();
            rt.keep(k623, s580);
          }
          const zf::S r579 = s580;
          acc578.add(r579);
        }
        s574 = acc578.done();
        rt.keep(k624, s574);
      }
      const zf::S r573 = s574;
      acc572.add(r573);
    }
    s567 = acc572.done();
  }
  const zf::S s626 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s625;
  {
    zf::Acc acc630(st);
    for (zf::Arcs it627(st, s626); it627.next();) {
      rt.tick();
      const zf::Label h628 = it627.label;
      const zf::S t629 = it627.target;
      const zf::Path hp674 = zf::Path::one(h628);
      zf::S s632;
      zf::Key k697(-1115626750);
      k697.add(1499767572);
      k697.add(t629);
      k697.add(hp674);
      k697.add(a0);
      k697.add(a1);
      if (!rt.look(k697, s632)) {
        zf::Acc acc636(st);
        for (zf::Arcs it633(st, t629); it633.next();) {
          rt.tick();
          const zf::Label h634 = it633.label;
          const zf::S t635 = it633.target;
          const zf::Path hp675 = zf::Path::one(h634);
          const zf::Path p676 = zf::Path::cat(hp674, hp675);
          zf::S s638;
          zf::Key k696(-72793417);
          k696.add(-477120731);
          k696.add(t635);
          k696.add(p676);
          k696.add(a0);
          k696.add(a1);
          if (!rt.look(k696, s638)) {
            zf::Acc acc642(st);
            for (zf::Arcs it639(st, t635); it639.next();) {
              rt.tick();
              const zf::Label h640 = it639.label;
              const zf::S t641 = it639.target;
              const zf::Path hp677 = zf::Path::one(h640);
              const zf::Path p678 = zf::Path::cat(p676, hp677);
              zf::S s644;
              zf::Key k695(-670356417);
              k695.add(1354057224);
              k695.add(t641);
              k695.add(p678);
              k695.add(a0);
              k695.add(a1);
              if (!rt.look(k695, s644)) {
                zf::Acc acc648(st);
                for (zf::Arcs it645(st, t641); it645.next();) {
                  rt.tick();
                  const zf::Label h646 = it645.label;
                  const zf::S t647 = it645.target;
                  const zf::Path hp679 = zf::Path::one(h646);
                  const zf::Path p680 = zf::Path::cat(p678, hp679);
                  zf::S s650;
                  zf::Key k694(-1956452680);
                  k694.add(-564263761);
                  k694.add(t647);
                  k694.add(p680);
                  k694.add(a0);
                  k694.add(a1);
                  if (!rt.look(k694, s650)) {
                    zf::Acc acc654(st);
                    for (zf::Arcs it651(st, t647); it651.next();) {
                      rt.tick();
                      const zf::Label h652 = it651.label;
                      const zf::S t653 = it651.target;
                      const zf::Path hp681 = zf::Path::one(h652);
                      const zf::Path p682 = zf::Path::cat(p680, hp681);
                      zf::S s656;
                      zf::Key k693(-715506424);
                      k693.add(663001310);
                      k693.add(t653);
                      k693.add(p682);
                      k693.add(a0);
                      k693.add(a1);
                      if (!rt.look(k693, s656)) {
                        zf::Acc acc660(st);
                        for (zf::Arcs it657(st, t653); it657.next();) {
                          rt.tick();
                          const zf::Label h658 = it657.label;
                          const zf::S t659 = it657.target;
                          const zf::Path hp683 = zf::Path::one(h658);
                          const zf::Path p684 = zf::Path::cat(p682, hp683);
                          zf::S s662;
                          zf::Key k692(789120302);
                          k692.add(-973244001);
                          k692.add(t659);
                          k692.add(p684);
                          k692.add(a0);
                          k692.add(a1);
                          if (!rt.look(k692, s662)) {
                            zf::Acc acc666(st);
                            for (zf::Arcs it663(st, t659); it663.next();) {
                              rt.tick();
                              const zf::Label h664 = it663.label;
                              const zf::S t665 = it663.target;
                              const zf::Path hp685 = zf::Path::one(h664);
                              const zf::Path p686 = zf::Path::cat(p684, hp685);
                              zf::S s668;
                              zf::Key k691(695678608);
                              k691.add(-1995827060);
                              k691.add(t665);
                              k691.add(p686);
                              k691.add(a0);
                              k691.add(a1);
                              if (!rt.look(k691, s668)) {
                                zf::Acc acc672(st);
                                for (zf::Arcs it669(st, t665); it669.next();) {
                                  rt.tick();
                                  const zf::Label h670 = it669.label;
                                  const zf::S t671 = it669.target;
                                  const zf::Path hp687 = zf::Path::one(h670);
                                  const zf::Path p688 = zf::Path::cat(p686, hp687);
                                  const zf::Path p689 = zf::Path::cat(a0, p688);
                                  const zf::S s690 = r8(rt, p689, a1, t671);
                                  const zf::S r673 = s690;
                                  acc672.add(r673);
                                }
                                s668 = acc672.done();
                                rt.keep(k691, s668);
                              }
                              const zf::S r667 = s668;
                              acc666.add(r667);
                            }
                            s662 = acc666.done();
                            rt.keep(k692, s662);
                          }
                          const zf::S r661 = s662;
                          acc660.add(r661);
                        }
                        s656 = acc660.done();
                        rt.keep(k693, s656);
                      }
                      const zf::S r655 = s656;
                      acc654.add(r655);
                    }
                    s650 = acc654.done();
                    rt.keep(k694, s650);
                  }
                  const zf::S r649 = s650;
                  acc648.add(r649);
                }
                s644 = acc648.done();
                rt.keep(k695, s644);
              }
              const zf::S r643 = s644;
              acc642.add(r643);
            }
            s638 = acc642.done();
            rt.keep(k696, s638);
          }
          const zf::S r637 = s638;
          acc636.add(r637);
        }
        s632 = acc636.done();
        rt.keep(k697, s632);
      }
      const zf::S r631 = s632;
      acc630.add(r631);
    }
    s625 = acc630.done();
  }
  res566 = zf::mat(st, zf::uni(zf::base(s567), zf::base(s625)));
  rt.keep(k565, res566);
  return res566;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k698(-10);
  k698.add(a0);
  k698.add(b0);
  k698.add(b1);
  k698.add(b2);
  k698.add(b3);
  zf::S res699;
  if (rt.look(k698, res699)) return res699;
  const zf::S s701 = zf::mat(st, zf::single(st, a0));
  zf::S s700;
  {
    zf::S cur702 = s701;
    for (;;) {
      rt.tick();
      const zf::S s704 = r11(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(cur702), zf::base(b3)))));
      const zf::S nx703 = st.uni(cur702, zf::mat(st, zf::inter(zf::uni(zf::base(cur702), zf::base(s704)), zf::base(b3))));
      if (nx703 == cur702) break;
      cur702 = nx703;
    }
    s700 = cur702;
  }
  zf::S s705;
  {
    zf::S cur706 = s701;
    for (;;) {
      rt.tick();
      const zf::S s708 = r11(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(cur706), zf::base(b3)))));
      const zf::S nx707 = st.uni(cur706, zf::mat(st, zf::inter(zf::uni(zf::base(cur706), zf::base(s708)), zf::base(b3))));
      if (nx707 == cur706) break;
      cur706 = nx707;
    }
    s705 = cur706;
  }
  const zf::S s709 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s700), zf::base(s705))));
  const zf::S s710 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s705), zf::base(s700))));
  const zf::S s711 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s700)), zf::base(s705))));
  res699 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s700), zf::base(s705)), zf::base(s701)), a0)), s709, s710, s711}));
  rt.keep(k698, res699);
  return res699;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k712(-11);
  k712.add(a0);
  k712.add(a1);
  k712.add(b0);
  zf::S res713;
  if (rt.look(k712, res713)) return res713;
  const zf::Path p714 = zf::Path::cat(a0, a1);
  res713 = zf::mat(st, zf::single(st, p714));
  rt.keep(k712, res713);
  return res713;
}
static zf::S r11(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k715(-12);
  k715.add(b0);
  zf::S res716;
  if (rt.look(k715, res716)) return res716;
  const zf::S s718 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s717;
  {
    zf::Acc acc722(st);
    for (zf::Arcs it719(st, s718); it719.next();) {
      rt.tick();
      const zf::Label h720 = it719.label;
      const zf::S t721 = it719.target;
      zf::S s724;
      zf::Key k772(-126531112);
      k772.add(871718324);
      k772.add(t721);
      if (!rt.look(k772, s724)) {
        zf::Acc acc728(st);
        for (zf::Arcs it725(st, t721); it725.next();) {
          rt.tick();
          const zf::Label h726 = it725.label;
          const zf::S t727 = it725.target;
          zf::S s730;
          zf::Key k771(2049923367);
          k771.add(1149061761);
          k771.add(t727);
          if (!rt.look(k771, s730)) {
            zf::Acc acc734(st);
            for (zf::Arcs it731(st, t727); it731.next();) {
              rt.tick();
              const zf::Label h732 = it731.label;
              const zf::S t733 = it731.target;
              zf::S s736;
              zf::Key k770(-1561347447);
              k770.add(-705134731);
              k770.add(t733);
              if (!rt.look(k770, s736)) {
                zf::Acc acc740(st);
                for (zf::Arcs it737(st, t733); it737.next();) {
                  rt.tick();
                  const zf::Label h738 = it737.label;
                  const zf::S t739 = it737.target;
                  zf::S s742;
                  zf::Key k769(1598749184);
                  k769.add(-1799591549);
                  k769.add(t739);
                  if (!rt.look(k769, s742)) {
                    zf::Acc acc746(st);
                    for (zf::Arcs it743(st, t739); it743.next();) {
                      rt.tick();
                      const zf::Label h744 = it743.label;
                      const zf::S t745 = it743.target;
                      zf::S s748;
                      zf::Key k768(-1496251794);
                      k768.add(-93077493);
                      k768.add(t745);
                      if (!rt.look(k768, s748)) {
                        zf::Acc acc752(st);
                        for (zf::Arcs it749(st, t745); it749.next();) {
                          rt.tick();
                          const zf::Label h750 = it749.label;
                          const zf::S t751 = it749.target;
                          zf::S s754;
                          zf::Key k767(-96415877);
                          k767.add(585223661);
                          k767.add(t751);
                          if (!rt.look(k767, s754)) {
                            zf::Acc acc758(st);
                            for (zf::Arcs it755(st, t751); it755.next();) {
                              rt.tick();
                              const zf::Label h756 = it755.label;
                              const zf::S t757 = it755.target;
                              zf::S s760;
                              zf::Key k766(865584154);
                              k766.add(1925505417);
                              k766.add(t757);
                              if (!rt.look(k766, s760)) {
                                zf::Acc acc764(st);
                                for (zf::Arcs it761(st, t757); it761.next();) {
                                  rt.tick();
                                  const zf::Label h762 = it761.label;
                                  const zf::S t763 = it761.target;
                                  const zf::S r765 = t763;
                                  acc764.add(r765);
                                }
                                s760 = acc764.done();
                                rt.keep(k766, s760);
                              }
                              const zf::S r759 = s760;
                              acc758.add(r759);
                            }
                            s754 = acc758.done();
                            rt.keep(k767, s754);
                          }
                          const zf::S r753 = s754;
                          acc752.add(r753);
                        }
                        s748 = acc752.done();
                        rt.keep(k768, s748);
                      }
                      const zf::S r747 = s748;
                      acc746.add(r747);
                    }
                    s742 = acc746.done();
                    rt.keep(k769, s742);
                  }
                  const zf::S r741 = s742;
                  acc740.add(r741);
                }
                s736 = acc740.done();
                rt.keep(k770, s736);
              }
              const zf::S r735 = s736;
              acc734.add(r735);
            }
            s730 = acc734.done();
            rt.keep(k771, s730);
          }
          const zf::S r729 = s730;
          acc728.add(r729);
        }
        s724 = acc728.done();
        rt.keep(k772, s724);
      }
      const zf::S r723 = s724;
      acc722.add(r723);
    }
    s717 = acc722.done();
  }
  const zf::S s774 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s773;
  {
    zf::Acc acc778(st);
    for (zf::Arcs it775(st, s774); it775.next();) {
      rt.tick();
      const zf::Label h776 = it775.label;
      const zf::S t777 = it775.target;
      zf::S s780;
      zf::Key k829(-341121032);
      k829.add(-1833463014);
      k829.add(t777);
      if (!rt.look(k829, s780)) {
        zf::Acc acc784(st);
        for (zf::Arcs it781(st, t777); it781.next();) {
          rt.tick();
          const zf::Label h782 = it781.label;
          const zf::S t783 = it781.target;
          zf::S s786;
          zf::Key k828(1064478354);
          k828.add(-1592211011);
          k828.add(t783);
          if (!rt.look(k828, s786)) {
            zf::Acc acc790(st);
            for (zf::Arcs it787(st, t783); it787.next();) {
              rt.tick();
              const zf::Label h788 = it787.label;
              const zf::S t789 = it787.target;
              zf::S s792;
              zf::Key k827(-1643688306);
              k827.add(751436982);
              k827.add(t789);
              if (!rt.look(k827, s792)) {
                zf::Acc acc796(st);
                for (zf::Arcs it793(st, t789); it793.next();) {
                  rt.tick();
                  const zf::Label h794 = it793.label;
                  const zf::S t795 = it793.target;
                  zf::S s798;
                  zf::Key k826(-1352330705);
                  k826.add(1649551333);
                  k826.add(t795);
                  if (!rt.look(k826, s798)) {
                    zf::Acc acc802(st);
                    for (zf::Arcs it799(st, t795); it799.next();) {
                      rt.tick();
                      const zf::Label h800 = it799.label;
                      const zf::S t801 = it799.target;
                      zf::S s804;
                      zf::Key k825(-1897340487);
                      k825.add(1148498858);
                      k825.add(t801);
                      if (!rt.look(k825, s804)) {
                        zf::Acc acc808(st);
                        for (zf::Arcs it805(st, t801); it805.next();) {
                          rt.tick();
                          const zf::Label h806 = it805.label;
                          const zf::S t807 = it805.target;
                          zf::S s810;
                          zf::Key k824(498205817);
                          k824.add(997923060);
                          k824.add(t807);
                          if (!rt.look(k824, s810)) {
                            zf::Acc acc814(st);
                            for (zf::Arcs it811(st, t807); it811.next();) {
                              rt.tick();
                              const zf::Label h812 = it811.label;
                              const zf::S t813 = it811.target;
                              zf::S s816;
                              zf::Key k823(1152536957);
                              k823.add(1638249756);
                              k823.add(t813);
                              if (!rt.look(k823, s816)) {
                                zf::Acc acc820(st);
                                for (zf::Arcs it817(st, t813); it817.next();) {
                                  rt.tick();
                                  const zf::Label h818 = it817.label;
                                  const zf::S t819 = it817.target;
                                  const zf::S s822 = r11(rt, t819);
                                  const zf::S r821 = s822;
                                  acc820.add(r821);
                                }
                                s816 = acc820.done();
                                rt.keep(k823, s816);
                              }
                              const zf::S r815 = s816;
                              acc814.add(r815);
                            }
                            s810 = acc814.done();
                            rt.keep(k824, s810);
                          }
                          const zf::S r809 = s810;
                          acc808.add(r809);
                        }
                        s804 = acc808.done();
                        rt.keep(k825, s804);
                      }
                      const zf::S r803 = s804;
                      acc802.add(r803);
                    }
                    s798 = acc802.done();
                    rt.keep(k826, s798);
                  }
                  const zf::S r797 = s798;
                  acc796.add(r797);
                }
                s792 = acc796.done();
                rt.keep(k827, s792);
              }
              const zf::S r791 = s792;
              acc790.add(r791);
            }
            s786 = acc790.done();
            rt.keep(k828, s786);
          }
          const zf::S r785 = s786;
          acc784.add(r785);
        }
        s780 = acc784.done();
        rt.keep(k829, s780);
      }
      const zf::S r779 = s780;
      acc778.add(r779);
    }
    s773 = acc778.done();
  }
  res716 = zf::mat(st, zf::uni(zf::base(s717), zf::base(s773)));
  rt.keep(k715, res716);
  return res716;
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
  {"65ab96c939fe57f8ee14", &p0::run, 3, 1, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
