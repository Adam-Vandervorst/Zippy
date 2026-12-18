// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 01841e7b31ea713fed30
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 2, 2, 1, 1, 2, 1, 2, 1, 2, 2, 1, 1, 2, 1, 1, 1, 2, 2, 1, 1, 2, 2, 2, 1, 2, 2, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K1{};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {8};
static zf::S L0 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r7(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s7 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s6;
  {
    zf::Acc acc11(st);
    for (zf::Arcs it8(st, s7); it8.next();) {
      rt.tick();
      const zf::Label h9 = it8.label;
      const zf::S t10 = it8.target;
      const zf::Path p55 = zf::Path::cat(a0, K2);
      zf::S s13;
      {
        zf::Acc acc17(st);
        for (zf::Arcs it14(st, t10); it14.next();) {
          rt.tick();
          const zf::Label h15 = it14.label;
          const zf::S t16 = it14.target;
          zf::S s19;
          {
            zf::Acc acc23(st);
            for (zf::Arcs it20(st, t16); it20.next();) {
              rt.tick();
              const zf::Label h21 = it20.label;
              const zf::S t22 = it20.target;
              zf::S s25;
              {
                zf::Acc acc29(st);
                for (zf::Arcs it26(st, t22); it26.next();) {
                  rt.tick();
                  const zf::Label h27 = it26.label;
                  const zf::S t28 = it26.target;
                  zf::S s31;
                  {
                    zf::Acc acc35(st);
                    for (zf::Arcs it32(st, t28); it32.next();) {
                      rt.tick();
                      const zf::Label h33 = it32.label;
                      const zf::S t34 = it32.target;
                      zf::S s37;
                      {
                        zf::Acc acc41(st);
                        for (zf::Arcs it38(st, t34); it38.next();) {
                          rt.tick();
                          const zf::Label h39 = it38.label;
                          const zf::S t40 = it38.target;
                          zf::S s43;
                          {
                            zf::Acc acc47(st);
                            for (zf::Arcs it44(st, t40); it44.next();) {
                              rt.tick();
                              const zf::Label h45 = it44.label;
                              const zf::S t46 = it44.target;
                              zf::S s49;
                              {
                                zf::Acc acc53(st);
                                for (zf::Arcs it50(st, t46); it50.next();) {
                                  rt.tick();
                                  const zf::Label h51 = it50.label;
                                  const zf::S t52 = it50.target;
                                  const zf::S s56 = r4(rt, K1, p55, t52);
                                  const zf::S r54 = s56;
                                  acc53.add(r54);
                                }
                                s49 = acc53.done();
                              }
                              const zf::S r48 = s49;
                              acc47.add(r48);
                            }
                            s43 = acc47.done();
                          }
                          const zf::S r42 = s43;
                          acc41.add(r42);
                        }
                        s37 = acc41.done();
                      }
                      const zf::S r36 = s37;
                      acc35.add(r36);
                    }
                    s31 = acc35.done();
                  }
                  const zf::S r30 = s31;
                  acc29.add(r30);
                }
                s25 = acc29.done();
              }
              const zf::S r24 = s25;
              acc23.add(r24);
            }
            s19 = acc23.done();
          }
          const zf::S r18 = s19;
          acc17.add(r18);
        }
        s13 = acc17.done();
      }
      const zf::S r12 = s13;
      acc11.add(r12);
    }
    s6 = acc11.done();
  }
  const zf::S s58 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s57;
  {
    zf::Acc acc62(st);
    for (zf::Arcs it59(st, s58); it59.next();) {
      rt.tick();
      const zf::Label h60 = it59.label;
      const zf::S t61 = it59.target;
      const zf::Path hp106 = zf::Path::one(h60);
      zf::S s64;
      {
        zf::Acc acc68(st);
        for (zf::Arcs it65(st, t61); it65.next();) {
          rt.tick();
          const zf::Label h66 = it65.label;
          const zf::S t67 = it65.target;
          const zf::Path hp107 = zf::Path::one(h66);
          const zf::Path p108 = zf::Path::cat(hp106, hp107);
          zf::S s70;
          {
            zf::Acc acc74(st);
            for (zf::Arcs it71(st, t67); it71.next();) {
              rt.tick();
              const zf::Label h72 = it71.label;
              const zf::S t73 = it71.target;
              const zf::Path hp109 = zf::Path::one(h72);
              const zf::Path p110 = zf::Path::cat(p108, hp109);
              zf::S s76;
              {
                zf::Acc acc80(st);
                for (zf::Arcs it77(st, t73); it77.next();) {
                  rt.tick();
                  const zf::Label h78 = it77.label;
                  const zf::S t79 = it77.target;
                  const zf::Path hp111 = zf::Path::one(h78);
                  const zf::Path p112 = zf::Path::cat(p110, hp111);
                  zf::S s82;
                  {
                    zf::Acc acc86(st);
                    for (zf::Arcs it83(st, t79); it83.next();) {
                      rt.tick();
                      const zf::Label h84 = it83.label;
                      const zf::S t85 = it83.target;
                      const zf::Path hp113 = zf::Path::one(h84);
                      const zf::Path p114 = zf::Path::cat(p112, hp113);
                      zf::S s88;
                      {
                        zf::Acc acc92(st);
                        for (zf::Arcs it89(st, t85); it89.next();) {
                          rt.tick();
                          const zf::Label h90 = it89.label;
                          const zf::S t91 = it89.target;
                          const zf::Path hp115 = zf::Path::one(h90);
                          const zf::Path p116 = zf::Path::cat(p114, hp115);
                          zf::S s94;
                          {
                            zf::Acc acc98(st);
                            for (zf::Arcs it95(st, t91); it95.next();) {
                              rt.tick();
                              const zf::Label h96 = it95.label;
                              const zf::S t97 = it95.target;
                              const zf::Path hp117 = zf::Path::one(h96);
                              const zf::Path p118 = zf::Path::cat(p116, hp117);
                              zf::S s100;
                              {
                                zf::Acc acc104(st);
                                for (zf::Arcs it101(st, t97); it101.next();) {
                                  rt.tick();
                                  const zf::Label h102 = it101.label;
                                  const zf::S t103 = it101.target;
                                  const zf::Path hp119 = zf::Path::one(h102);
                                  const zf::Path p120 = zf::Path::cat(p118, hp119);
                                  const zf::Path p121 = zf::Path::cat(a0, p120);
                                  const zf::S s122 = r0(rt, p121, t103);
                                  const zf::S r105 = s122;
                                  acc104.add(r105);
                                }
                                s100 = acc104.done();
                              }
                              const zf::S r99 = s100;
                              acc98.add(r99);
                            }
                            s94 = acc98.done();
                          }
                          const zf::S r93 = s94;
                          acc92.add(r93);
                        }
                        s88 = acc92.done();
                      }
                      const zf::S r87 = s88;
                      acc86.add(r87);
                    }
                    s82 = acc86.done();
                  }
                  const zf::S r81 = s82;
                  acc80.add(r81);
                }
                s76 = acc80.done();
              }
              const zf::S r75 = s76;
              acc74.add(r75);
            }
            s70 = acc74.done();
          }
          const zf::S r69 = s70;
          acc68.add(r69);
        }
        s64 = acc68.done();
      }
      const zf::S r63 = s64;
      acc62.add(r63);
    }
    s57 = acc62.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s57)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s123 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s124 = zf::kEmpty;
  if (zf::has_groups(st, s123)) {
    const zf::Path p125 = zf::Path::cat(a0, K2);
    s124 = zf::mat(st, zf::single(st, p125));
  }
  const zf::S s127 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s126;
  {
    zf::Acc acc131(st);
    for (zf::Arcs it128(st, s127); it128.next();) {
      rt.tick();
      const zf::Label h129 = it128.label;
      const zf::S t130 = it128.target;
      const zf::Path hp175 = zf::Path::one(h129);
      zf::S s133;
      {
        zf::Acc acc137(st);
        for (zf::Arcs it134(st, t130); it134.next();) {
          rt.tick();
          const zf::Label h135 = it134.label;
          const zf::S t136 = it134.target;
          const zf::Path hp176 = zf::Path::one(h135);
          const zf::Path p177 = zf::Path::cat(hp175, hp176);
          zf::S s139;
          {
            zf::Acc acc143(st);
            for (zf::Arcs it140(st, t136); it140.next();) {
              rt.tick();
              const zf::Label h141 = it140.label;
              const zf::S t142 = it140.target;
              const zf::Path hp178 = zf::Path::one(h141);
              const zf::Path p179 = zf::Path::cat(p177, hp178);
              zf::S s145;
              {
                zf::Acc acc149(st);
                for (zf::Arcs it146(st, t142); it146.next();) {
                  rt.tick();
                  const zf::Label h147 = it146.label;
                  const zf::S t148 = it146.target;
                  const zf::Path hp180 = zf::Path::one(h147);
                  const zf::Path p181 = zf::Path::cat(p179, hp180);
                  zf::S s151;
                  {
                    zf::Acc acc155(st);
                    for (zf::Arcs it152(st, t148); it152.next();) {
                      rt.tick();
                      const zf::Label h153 = it152.label;
                      const zf::S t154 = it152.target;
                      const zf::Path hp182 = zf::Path::one(h153);
                      const zf::Path p183 = zf::Path::cat(p181, hp182);
                      zf::S s157;
                      {
                        zf::Acc acc161(st);
                        for (zf::Arcs it158(st, t154); it158.next();) {
                          rt.tick();
                          const zf::Label h159 = it158.label;
                          const zf::S t160 = it158.target;
                          const zf::Path hp184 = zf::Path::one(h159);
                          const zf::Path p185 = zf::Path::cat(p183, hp184);
                          zf::S s163;
                          {
                            zf::Acc acc167(st);
                            for (zf::Arcs it164(st, t160); it164.next();) {
                              rt.tick();
                              const zf::Label h165 = it164.label;
                              const zf::S t166 = it164.target;
                              const zf::Path hp186 = zf::Path::one(h165);
                              const zf::Path p187 = zf::Path::cat(p185, hp186);
                              zf::S s169;
                              {
                                zf::Acc acc173(st);
                                for (zf::Arcs it170(st, t166); it170.next();) {
                                  rt.tick();
                                  const zf::Label h171 = it170.label;
                                  const zf::S t172 = it170.target;
                                  const zf::Path hp188 = zf::Path::one(h171);
                                  const zf::Path p189 = zf::Path::cat(p187, hp188);
                                  const zf::Path p190 = zf::Path::cat(a0, p189);
                                  const zf::S s191 = r1(rt, p190, t172);
                                  const zf::S r174 = s191;
                                  acc173.add(r174);
                                }
                                s169 = acc173.done();
                              }
                              const zf::S r168 = s169;
                              acc167.add(r168);
                            }
                            s163 = acc167.done();
                          }
                          const zf::S r162 = s163;
                          acc161.add(r162);
                        }
                        s157 = acc161.done();
                      }
                      const zf::S r156 = s157;
                      acc155.add(r156);
                    }
                    s151 = acc155.done();
                  }
                  const zf::S r150 = s151;
                  acc149.add(r150);
                }
                s145 = acc149.done();
              }
              const zf::S r144 = s145;
              acc143.add(r144);
            }
            s139 = acc143.done();
          }
          const zf::S r138 = s139;
          acc137.add(r138);
        }
        s133 = acc137.done();
      }
      const zf::S r132 = s133;
      acc131.add(r132);
    }
    s126 = acc131.done();
  }
  return zf::mat(st, zf::uni(zf::base(s124), zf::base(s126)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s192 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s193 = zf::kEmpty;
  if (zf::has_groups(st, s192)) {
    const zf::Path p194 = zf::Path::cat(a0, K2);
    s193 = zf::mat(st, zf::single(st, p194));
  }
  const zf::S s196 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s195;
  {
    zf::Acc acc200(st);
    for (zf::Arcs it197(st, s196); it197.next();) {
      rt.tick();
      const zf::Label h198 = it197.label;
      const zf::S t199 = it197.target;
      const zf::Path hp244 = zf::Path::one(h198);
      zf::S s202;
      {
        zf::Acc acc206(st);
        for (zf::Arcs it203(st, t199); it203.next();) {
          rt.tick();
          const zf::Label h204 = it203.label;
          const zf::S t205 = it203.target;
          const zf::Path hp245 = zf::Path::one(h204);
          const zf::Path p246 = zf::Path::cat(hp244, hp245);
          zf::S s208;
          {
            zf::Acc acc212(st);
            for (zf::Arcs it209(st, t205); it209.next();) {
              rt.tick();
              const zf::Label h210 = it209.label;
              const zf::S t211 = it209.target;
              const zf::Path hp247 = zf::Path::one(h210);
              const zf::Path p248 = zf::Path::cat(p246, hp247);
              zf::S s214;
              {
                zf::Acc acc218(st);
                for (zf::Arcs it215(st, t211); it215.next();) {
                  rt.tick();
                  const zf::Label h216 = it215.label;
                  const zf::S t217 = it215.target;
                  const zf::Path hp249 = zf::Path::one(h216);
                  const zf::Path p250 = zf::Path::cat(p248, hp249);
                  zf::S s220;
                  {
                    zf::Acc acc224(st);
                    for (zf::Arcs it221(st, t217); it221.next();) {
                      rt.tick();
                      const zf::Label h222 = it221.label;
                      const zf::S t223 = it221.target;
                      const zf::Path hp251 = zf::Path::one(h222);
                      const zf::Path p252 = zf::Path::cat(p250, hp251);
                      zf::S s226;
                      {
                        zf::Acc acc230(st);
                        for (zf::Arcs it227(st, t223); it227.next();) {
                          rt.tick();
                          const zf::Label h228 = it227.label;
                          const zf::S t229 = it227.target;
                          const zf::Path hp253 = zf::Path::one(h228);
                          const zf::Path p254 = zf::Path::cat(p252, hp253);
                          zf::S s232;
                          {
                            zf::Acc acc236(st);
                            for (zf::Arcs it233(st, t229); it233.next();) {
                              rt.tick();
                              const zf::Label h234 = it233.label;
                              const zf::S t235 = it233.target;
                              const zf::Path hp255 = zf::Path::one(h234);
                              const zf::Path p256 = zf::Path::cat(p254, hp255);
                              zf::S s238;
                              {
                                zf::Acc acc242(st);
                                for (zf::Arcs it239(st, t235); it239.next();) {
                                  rt.tick();
                                  const zf::Label h240 = it239.label;
                                  const zf::S t241 = it239.target;
                                  const zf::Path hp257 = zf::Path::one(h240);
                                  const zf::Path p258 = zf::Path::cat(p256, hp257);
                                  const zf::Path p259 = zf::Path::cat(a0, p258);
                                  const zf::S s260 = r2(rt, p259, t241);
                                  const zf::S r243 = s260;
                                  acc242.add(r243);
                                }
                                s238 = acc242.done();
                              }
                              const zf::S r237 = s238;
                              acc236.add(r237);
                            }
                            s232 = acc236.done();
                          }
                          const zf::S r231 = s232;
                          acc230.add(r231);
                        }
                        s226 = acc230.done();
                      }
                      const zf::S r225 = s226;
                      acc224.add(r225);
                    }
                    s220 = acc224.done();
                  }
                  const zf::S r219 = s220;
                  acc218.add(r219);
                }
                s214 = acc218.done();
              }
              const zf::S r213 = s214;
              acc212.add(r213);
            }
            s208 = acc212.done();
          }
          const zf::S r207 = s208;
          acc206.add(r207);
        }
        s202 = acc206.done();
      }
      const zf::S r201 = s202;
      acc200.add(r201);
    }
    s195 = acc200.done();
  }
  return zf::mat(st, zf::uni(zf::base(s193), zf::base(s195)));
}
static zf::S r3(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s261 = st.take(b2, 0, 1u);
  const zf::S s262 = r5(rt, K1, s261, b1, b0, b2);
  return s262;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s263 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s264 = zf::kEmpty;
  if (zf::has_groups(st, s263)) {
    const zf::Path p265 = zf::Path::cat(a0, K2);
    const zf::Path p266 = zf::Path::cat(p265, a1);
    s264 = zf::mat(st, zf::single(st, p266));
  }
  const zf::S s268 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s267;
  {
    zf::Acc acc272(st);
    for (zf::Arcs it269(st, s268); it269.next();) {
      rt.tick();
      const zf::Label h270 = it269.label;
      const zf::S t271 = it269.target;
      const zf::Path hp316 = zf::Path::one(h270);
      zf::S s274;
      {
        zf::Acc acc278(st);
        for (zf::Arcs it275(st, t271); it275.next();) {
          rt.tick();
          const zf::Label h276 = it275.label;
          const zf::S t277 = it275.target;
          const zf::Path hp317 = zf::Path::one(h276);
          const zf::Path p318 = zf::Path::cat(hp316, hp317);
          zf::S s280;
          {
            zf::Acc acc284(st);
            for (zf::Arcs it281(st, t277); it281.next();) {
              rt.tick();
              const zf::Label h282 = it281.label;
              const zf::S t283 = it281.target;
              const zf::Path hp319 = zf::Path::one(h282);
              const zf::Path p320 = zf::Path::cat(p318, hp319);
              zf::S s286;
              {
                zf::Acc acc290(st);
                for (zf::Arcs it287(st, t283); it287.next();) {
                  rt.tick();
                  const zf::Label h288 = it287.label;
                  const zf::S t289 = it287.target;
                  const zf::Path hp321 = zf::Path::one(h288);
                  const zf::Path p322 = zf::Path::cat(p320, hp321);
                  zf::S s292;
                  {
                    zf::Acc acc296(st);
                    for (zf::Arcs it293(st, t289); it293.next();) {
                      rt.tick();
                      const zf::Label h294 = it293.label;
                      const zf::S t295 = it293.target;
                      const zf::Path hp323 = zf::Path::one(h294);
                      const zf::Path p324 = zf::Path::cat(p322, hp323);
                      zf::S s298;
                      {
                        zf::Acc acc302(st);
                        for (zf::Arcs it299(st, t295); it299.next();) {
                          rt.tick();
                          const zf::Label h300 = it299.label;
                          const zf::S t301 = it299.target;
                          const zf::Path hp325 = zf::Path::one(h300);
                          const zf::Path p326 = zf::Path::cat(p324, hp325);
                          zf::S s304;
                          {
                            zf::Acc acc308(st);
                            for (zf::Arcs it305(st, t301); it305.next();) {
                              rt.tick();
                              const zf::Label h306 = it305.label;
                              const zf::S t307 = it305.target;
                              const zf::Path hp327 = zf::Path::one(h306);
                              const zf::Path p328 = zf::Path::cat(p326, hp327);
                              zf::S s310;
                              {
                                zf::Acc acc314(st);
                                for (zf::Arcs it311(st, t307); it311.next();) {
                                  rt.tick();
                                  const zf::Label h312 = it311.label;
                                  const zf::S t313 = it311.target;
                                  const zf::Path hp329 = zf::Path::one(h312);
                                  const zf::Path p330 = zf::Path::cat(p328, hp329);
                                  const zf::Path p331 = zf::Path::cat(a0, p330);
                                  const zf::S s332 = r4(rt, p331, a1, t313);
                                  const zf::S r315 = s332;
                                  acc314.add(r315);
                                }
                                s310 = acc314.done();
                              }
                              const zf::S r309 = s310;
                              acc308.add(r309);
                            }
                            s304 = acc308.done();
                          }
                          const zf::S r303 = s304;
                          acc302.add(r303);
                        }
                        s298 = acc302.done();
                      }
                      const zf::S r297 = s298;
                      acc296.add(r297);
                    }
                    s292 = acc296.done();
                  }
                  const zf::S r291 = s292;
                  acc290.add(r291);
                }
                s286 = acc290.done();
              }
              const zf::S r285 = s286;
              acc284.add(r285);
            }
            s280 = acc284.done();
          }
          const zf::S r279 = s280;
          acc278.add(r279);
        }
        s274 = acc278.done();
      }
      const zf::S r273 = s274;
      acc272.add(r273);
    }
    s267 = acc272.done();
  }
  return zf::mat(st, zf::uni(zf::base(s264), zf::base(s267)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s334 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s333;
  {
    zf::Acc acc338(st);
    for (zf::Arcs it335(st, s334); it335.next();) {
      rt.tick();
      const zf::Label h336 = it335.label;
      const zf::S t337 = it335.target;
      const zf::Path p382 = zf::Path::cat(a0, K2);
      zf::S s340;
      {
        zf::Acc acc344(st);
        for (zf::Arcs it341(st, t337); it341.next();) {
          rt.tick();
          const zf::Label h342 = it341.label;
          const zf::S t343 = it341.target;
          zf::S s346;
          {
            zf::Acc acc350(st);
            for (zf::Arcs it347(st, t343); it347.next();) {
              rt.tick();
              const zf::Label h348 = it347.label;
              const zf::S t349 = it347.target;
              zf::S s352;
              {
                zf::Acc acc356(st);
                for (zf::Arcs it353(st, t349); it353.next();) {
                  rt.tick();
                  const zf::Label h354 = it353.label;
                  const zf::S t355 = it353.target;
                  zf::S s358;
                  {
                    zf::Acc acc362(st);
                    for (zf::Arcs it359(st, t355); it359.next();) {
                      rt.tick();
                      const zf::Label h360 = it359.label;
                      const zf::S t361 = it359.target;
                      zf::S s364;
                      {
                        zf::Acc acc368(st);
                        for (zf::Arcs it365(st, t361); it365.next();) {
                          rt.tick();
                          const zf::Label h366 = it365.label;
                          const zf::S t367 = it365.target;
                          zf::S s370;
                          {
                            zf::Acc acc374(st);
                            for (zf::Arcs it371(st, t367); it371.next();) {
                              rt.tick();
                              const zf::Label h372 = it371.label;
                              const zf::S t373 = it371.target;
                              zf::S s376;
                              {
                                zf::Acc acc380(st);
                                for (zf::Arcs it377(st, t373); it377.next();) {
                                  rt.tick();
                                  const zf::Label h378 = it377.label;
                                  const zf::S t379 = it377.target;
                                  const zf::S s383 = r6(rt, p382, t379, b1, b2, b3);
                                  const zf::S r381 = s383;
                                  acc380.add(r381);
                                }
                                s376 = acc380.done();
                              }
                              const zf::S r375 = s376;
                              acc374.add(r375);
                            }
                            s370 = acc374.done();
                          }
                          const zf::S r369 = s370;
                          acc368.add(r369);
                        }
                        s364 = acc368.done();
                      }
                      const zf::S r363 = s364;
                      acc362.add(r363);
                    }
                    s358 = acc362.done();
                  }
                  const zf::S r357 = s358;
                  acc356.add(r357);
                }
                s352 = acc356.done();
              }
              const zf::S r351 = s352;
              acc350.add(r351);
            }
            s346 = acc350.done();
          }
          const zf::S r345 = s346;
          acc344.add(r345);
        }
        s340 = acc344.done();
      }
      const zf::S r339 = s340;
      acc338.add(r339);
    }
    s333 = acc338.done();
  }
  const zf::S s385 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s384;
  {
    zf::Acc acc389(st);
    for (zf::Arcs it386(st, s385); it386.next();) {
      rt.tick();
      const zf::Label h387 = it386.label;
      const zf::S t388 = it386.target;
      const zf::Path hp433 = zf::Path::one(h387);
      zf::S s391;
      {
        zf::Acc acc395(st);
        for (zf::Arcs it392(st, t388); it392.next();) {
          rt.tick();
          const zf::Label h393 = it392.label;
          const zf::S t394 = it392.target;
          const zf::Path hp434 = zf::Path::one(h393);
          const zf::Path p435 = zf::Path::cat(hp433, hp434);
          zf::S s397;
          {
            zf::Acc acc401(st);
            for (zf::Arcs it398(st, t394); it398.next();) {
              rt.tick();
              const zf::Label h399 = it398.label;
              const zf::S t400 = it398.target;
              const zf::Path hp436 = zf::Path::one(h399);
              const zf::Path p437 = zf::Path::cat(p435, hp436);
              zf::S s403;
              {
                zf::Acc acc407(st);
                for (zf::Arcs it404(st, t400); it404.next();) {
                  rt.tick();
                  const zf::Label h405 = it404.label;
                  const zf::S t406 = it404.target;
                  const zf::Path hp438 = zf::Path::one(h405);
                  const zf::Path p439 = zf::Path::cat(p437, hp438);
                  zf::S s409;
                  {
                    zf::Acc acc413(st);
                    for (zf::Arcs it410(st, t406); it410.next();) {
                      rt.tick();
                      const zf::Label h411 = it410.label;
                      const zf::S t412 = it410.target;
                      const zf::Path hp440 = zf::Path::one(h411);
                      const zf::Path p441 = zf::Path::cat(p439, hp440);
                      zf::S s415;
                      {
                        zf::Acc acc419(st);
                        for (zf::Arcs it416(st, t412); it416.next();) {
                          rt.tick();
                          const zf::Label h417 = it416.label;
                          const zf::S t418 = it416.target;
                          const zf::Path hp442 = zf::Path::one(h417);
                          const zf::Path p443 = zf::Path::cat(p441, hp442);
                          zf::S s421;
                          {
                            zf::Acc acc425(st);
                            for (zf::Arcs it422(st, t418); it422.next();) {
                              rt.tick();
                              const zf::Label h423 = it422.label;
                              const zf::S t424 = it422.target;
                              const zf::Path hp444 = zf::Path::one(h423);
                              const zf::Path p445 = zf::Path::cat(p443, hp444);
                              zf::S s427;
                              {
                                zf::Acc acc431(st);
                                for (zf::Arcs it428(st, t424); it428.next();) {
                                  rt.tick();
                                  const zf::Label h429 = it428.label;
                                  const zf::S t430 = it428.target;
                                  const zf::Path hp446 = zf::Path::one(h429);
                                  const zf::Path p447 = zf::Path::cat(p445, hp446);
                                  const zf::Path p448 = zf::Path::cat(a0, p447);
                                  const zf::S s449 = r5(rt, p448, t430, b1, b2, b3);
                                  const zf::S r432 = s449;
                                  acc431.add(r432);
                                }
                                s427 = acc431.done();
                              }
                              const zf::S r426 = s427;
                              acc425.add(r426);
                            }
                            s421 = acc425.done();
                          }
                          const zf::S r420 = s421;
                          acc419.add(r420);
                        }
                        s415 = acc419.done();
                      }
                      const zf::S r414 = s415;
                      acc413.add(r414);
                    }
                    s409 = acc413.done();
                  }
                  const zf::S r408 = s409;
                  acc407.add(r408);
                }
                s403 = acc407.done();
              }
              const zf::S r402 = s403;
              acc401.add(r402);
            }
            s397 = acc401.done();
          }
          const zf::S r396 = s397;
          acc395.add(r396);
        }
        s391 = acc395.done();
      }
      const zf::S r390 = s391;
      acc389.add(r390);
    }
    s384 = acc389.done();
  }
  return zf::mat(st, zf::uni(zf::base(s333), zf::base(s384)));
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s451 = zf::mat(st, zf::single(st, a0));
  zf::S s450;
  {
    zf::S cur452 = s451;
    zf::S delta453 = s451;
    for (;;) {
      rt.tick();
      const zf::S s455 = r7(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::inter(zf::base(delta453), zf::base(b3)))));
      const zf::S step454 = zf::mat(st, zf::inter(zf::uni(zf::base(delta453), zf::base(s455)), zf::base(b3)));
      delta453 = st.sub(step454, cur452);
      if (delta453 == zf::kEmpty) break;
      cur452 = st.uni(cur452, delta453);
    }
    s450 = cur452;
  }
  zf::S s456;
  {
    zf::S cur457 = s451;
    zf::S delta458 = s451;
    for (;;) {
      rt.tick();
      const zf::S s460 = r7(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::inter(zf::base(delta458), zf::base(b3)))));
      const zf::S step459 = zf::mat(st, zf::inter(zf::uni(zf::base(delta458), zf::base(s460)), zf::base(b3)));
      delta458 = st.sub(step459, cur457);
      if (delta458 == zf::kEmpty) break;
      cur457 = st.uni(cur457, delta458);
    }
    s456 = cur457;
  }
  const zf::S s461 = zf::mat(st, zf::sub(zf::inter(zf::base(s450), zf::base(s456)), zf::base(s451)));
  const zf::S s462 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s450), zf::base(s456))));
  const zf::S s463 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::base(s456), zf::base(s450))));
  const zf::S s464 = r3(rt, b2, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b3), zf::base(s450)), zf::base(s456))));
  return zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s461), a0)), s462, s463, s464}));
}
static zf::S r7(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s466 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s465;
  {
    zf::Acc acc470(st);
    for (zf::Arcs it467(st, s466); it467.next();) {
      rt.tick();
      const zf::Label h468 = it467.label;
      const zf::S t469 = it467.target;
      zf::S s472;
      {
        zf::Acc acc476(st);
        for (zf::Arcs it473(st, t469); it473.next();) {
          rt.tick();
          const zf::Label h474 = it473.label;
          const zf::S t475 = it473.target;
          zf::S s478;
          {
            zf::Acc acc482(st);
            for (zf::Arcs it479(st, t475); it479.next();) {
              rt.tick();
              const zf::Label h480 = it479.label;
              const zf::S t481 = it479.target;
              zf::S s484;
              {
                zf::Acc acc488(st);
                for (zf::Arcs it485(st, t481); it485.next();) {
                  rt.tick();
                  const zf::Label h486 = it485.label;
                  const zf::S t487 = it485.target;
                  zf::S s490;
                  {
                    zf::Acc acc494(st);
                    for (zf::Arcs it491(st, t487); it491.next();) {
                      rt.tick();
                      const zf::Label h492 = it491.label;
                      const zf::S t493 = it491.target;
                      zf::S s496;
                      {
                        zf::Acc acc500(st);
                        for (zf::Arcs it497(st, t493); it497.next();) {
                          rt.tick();
                          const zf::Label h498 = it497.label;
                          const zf::S t499 = it497.target;
                          zf::S s502;
                          {
                            zf::Acc acc506(st);
                            for (zf::Arcs it503(st, t499); it503.next();) {
                              rt.tick();
                              const zf::Label h504 = it503.label;
                              const zf::S t505 = it503.target;
                              const zf::S s508 = zf::mat(st, zf::tails_union(st, zf::base(t505)));
                              const zf::S r507 = s508;
                              acc506.add(r507);
                            }
                            s502 = acc506.done();
                          }
                          const zf::S r501 = s502;
                          acc500.add(r501);
                        }
                        s496 = acc500.done();
                      }
                      const zf::S r495 = s496;
                      acc494.add(r495);
                    }
                    s490 = acc494.done();
                  }
                  const zf::S r489 = s490;
                  acc488.add(r489);
                }
                s484 = acc488.done();
              }
              const zf::S r483 = s484;
              acc482.add(r483);
            }
            s478 = acc482.done();
          }
          const zf::S r477 = s478;
          acc476.add(r477);
        }
        s472 = acc476.done();
      }
      const zf::S r471 = s472;
      acc470.add(r471);
    }
    s465 = acc470.done();
  }
  const zf::S s510 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s509;
  {
    zf::Acc acc514(st);
    for (zf::Arcs it511(st, s510); it511.next();) {
      rt.tick();
      const zf::Label h512 = it511.label;
      const zf::S t513 = it511.target;
      zf::S s516;
      {
        zf::Acc acc520(st);
        for (zf::Arcs it517(st, t513); it517.next();) {
          rt.tick();
          const zf::Label h518 = it517.label;
          const zf::S t519 = it517.target;
          zf::S s522;
          {
            zf::Acc acc526(st);
            for (zf::Arcs it523(st, t519); it523.next();) {
              rt.tick();
              const zf::Label h524 = it523.label;
              const zf::S t525 = it523.target;
              zf::S s528;
              {
                zf::Acc acc532(st);
                for (zf::Arcs it529(st, t525); it529.next();) {
                  rt.tick();
                  const zf::Label h530 = it529.label;
                  const zf::S t531 = it529.target;
                  zf::S s534;
                  {
                    zf::Acc acc538(st);
                    for (zf::Arcs it535(st, t531); it535.next();) {
                      rt.tick();
                      const zf::Label h536 = it535.label;
                      const zf::S t537 = it535.target;
                      zf::S s540;
                      {
                        zf::Acc acc544(st);
                        for (zf::Arcs it541(st, t537); it541.next();) {
                          rt.tick();
                          const zf::Label h542 = it541.label;
                          const zf::S t543 = it541.target;
                          zf::S s546;
                          {
                            zf::Acc acc550(st);
                            for (zf::Arcs it547(st, t543); it547.next();) {
                              rt.tick();
                              const zf::Label h548 = it547.label;
                              const zf::S t549 = it547.target;
                              zf::S s552;
                              {
                                zf::Acc acc556(st);
                                for (zf::Arcs it553(st, t549); it553.next();) {
                                  rt.tick();
                                  const zf::Label h554 = it553.label;
                                  const zf::S t555 = it553.target;
                                  const zf::S s558 = r7(rt, t555);
                                  const zf::S r557 = s558;
                                  acc556.add(r557);
                                }
                                s552 = acc556.done();
                              }
                              const zf::S r551 = s552;
                              acc550.add(r551);
                            }
                            s546 = acc550.done();
                          }
                          const zf::S r545 = s546;
                          acc544.add(r545);
                        }
                        s540 = acc544.done();
                      }
                      const zf::S r539 = s540;
                      acc538.add(r539);
                    }
                    s534 = acc538.done();
                  }
                  const zf::S r533 = s534;
                  acc532.add(r533);
                }
                s528 = acc532.done();
              }
              const zf::S r527 = s528;
              acc526.add(r527);
            }
            s522 = acc526.done();
          }
          const zf::S r521 = s522;
          acc520.add(r521);
        }
        s516 = acc520.done();
      }
      const zf::S r515 = s516;
      acc514.add(r515);
    }
    s509 = acc514.done();
  }
  return zf::mat(st, zf::uni(zf::base(s465), zf::base(s509)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  const zf::S s2 = r0(rt, K1, s1);
  const zf::S s3 = r1(rt, K1, s1);
  const zf::S s4 = r2(rt, K1, s2);
  const zf::S s5 = r3(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s3), zf::base(s4))));
  return s5;
}
}

static const zf::Program programs[] = {
  {"01841e7b31ea713fed30", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
