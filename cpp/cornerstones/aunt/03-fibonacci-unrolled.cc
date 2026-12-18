// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 32b709b4f24aba1d1f10
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 03-fibonacci-unrolled.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1};
static const zf::Path K1{1, 1, 2, 1};
static const zf::Path K2{2, 1, 2, 2};
static const zf::Path K3{2, 1, 1, 1, 2, 2};
static const zf::Path K4{2, 1, 1, 1, 2, 2, 1, 1, 2, 2};
static const zf::Path K5{2, 1, 1, 2, 2};
static const zf::Path K6{1, 1, 2, 2};
static const zf::Path K7{1, 2, 1};
static const zf::Path K8{2, 1, 1, 1, 2, 2, 1, 2, 2};
static const zf::Path K9{1, 2, 2};
static const zf::Path K10{2, 1, 1};
static const zf::Path K11{2, 1, 2, 1};
static const zf::Path K12{2, 1, 1, 1, 2, 2, 2, 1, 2, 2};
static const zf::Path K13{2, 1, 1, 1, 2, 2, 2, 2};
static const zf::Path K14{2, 2};
static const zf::Path K15{1, 1, 1, 1, 2, 2};
static const zf::Path K16{1};
static const zf::Label L0d[] = {0};
static const uint32_t L0e[] = {0};
static zf::S L0 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r3(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s108;
  {
    zf::Acc acc112(st);
    for (zf::Arcs it109(st, b0); it109.next();) {
      if (!(it109.label == 1)) continue;
      rt.tick();
      const zf::Label h110 = it109.label;
      const zf::S t111 = it109.target;
      const zf::Path p114 = zf::Path::cat(a0, K16);
      const zf::S s115 = r1(rt, p114, t111, b1);
      const zf::S r113 = s115;
      acc112.add(r113);
    }
    s108 = acc112.done();
  }
  zf::S s116;
  {
    zf::Acc acc120(st);
    for (zf::Arcs it117(st, b0); it117.next();) {
      if (!(it117.label == 2)) continue;
      rt.tick();
      const zf::Label h118 = it117.label;
      const zf::S t119 = it117.target;
      zf::S s122;
      {
        zf::Acc acc126(st);
        for (zf::Arcs it123(st, t119); it123.next();) {
          if (!(it123.label == 1)) continue;
          rt.tick();
          const zf::Label h124 = it123.label;
          const zf::S t125 = it123.target;
          zf::S s128;
          {
            zf::Acc acc132(st);
            for (zf::Arcs it129(st, t125); it129.next();) {
              if (!(it129.label == 2)) continue;
              rt.tick();
              const zf::Label h130 = it129.label;
              const zf::S t131 = it129.target;
              const zf::S s134 = zf::has_depth_in(st, t131, 1, {2}, true) ? L0 : zf::kEmpty;
              const zf::S r133 = s134;
              acc132.add(r133);
            }
            s128 = acc132.done();
          }
          const zf::S r127 = s128;
          acc126.add(r127);
        }
        s122 = acc126.done();
      }
      const zf::S s135 = st.unwrap(b1, K2);
      const zf::S s136 = st.unwrap(b1, K3);
      const zf::Path p137 = zf::Path::cat(a0, K2);
      const zf::Path p138 = zf::Path::cat(K3, p137);
      const zf::S s139 = st.unwrap(b1, p138);
      const zf::S s140 = r2(rt, zf::mat(st, zf::res(st, zf::base(s136), zf::base(s139))));
      const zf::S s141 = r2(rt, zf::mat(st, zf::res(st, zf::base(s135), zf::base(s140))));
      const zf::S s142 = st.unwrap(b1, K5);
      const zf::S s143 = zf::mat(st, zf::inter(zf::sub(zf::base(s141), zf::base(s139)), zf::base(s142)));
      zf::S s144 = zf::kEmpty;
      if (zf::has_depth_in(st, t119, 1, {2}, true)) {
        const zf::Path p145 = zf::Path::cat(a0, K14);
        const zf::Path p146 = zf::Path::cat(K3, p145);
        const zf::S s147 = st.unwrap(b1, p146);
        const zf::S s148 = r2(rt, zf::mat(st, zf::res(st, zf::base(s136), zf::base(s147))));
        const zf::S s149 = r2(rt, zf::mat(st, zf::res(st, zf::base(s135), zf::base(s148))));
        const zf::S s150 = zf::mat(st, zf::inter(zf::sub(zf::base(s149), zf::base(s147)), zf::base(s142)));
        s144 = zf::mat(st, zf::wrap(zf::base(s150), p145));
      }
      const zf::S r121 = zf::mat(st, zf::uni(zf::cat(zf::base(s122), zf::mat(st, zf::wrap(zf::base(s143), p137))), zf::base(s144)));
      acc120.add(r121);
    }
    s116 = acc120.done();
  }
  return zf::mat(st, zf::uni(zf::base(s108), zf::base(s116)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s151;
  {
    zf::Acc acc155(st);
    for (zf::Arcs it152(st, b0); it152.next();) {
      if (!(it152.label == 1)) continue;
      rt.tick();
      const zf::Label h153 = it152.label;
      const zf::S t154 = it152.target;
      zf::S s157;
      {
        zf::Acc acc161(st);
        for (zf::Arcs it158(st, t154); it158.next();) {
          if (!(it158.label == 2)) continue;
          rt.tick();
          const zf::Label h159 = it158.label;
          const zf::S t160 = it158.target;
          const zf::S s163 = zf::has_depth_in(st, t160, 1, {2}, true) ? L0 : zf::kEmpty;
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
  const zf::S s164 = st.unwrap(b1, K2);
  const zf::S s165 = st.unwrap(b1, K3);
  const zf::Path p166 = zf::Path::cat(a0, K9);
  const zf::Path p167 = zf::Path::cat(K3, p166);
  const zf::S s168 = st.unwrap(b1, p167);
  const zf::S s169 = r2(rt, zf::mat(st, zf::res(st, zf::base(s165), zf::base(s168))));
  const zf::S s170 = r2(rt, zf::mat(st, zf::res(st, zf::base(s164), zf::base(s169))));
  const zf::S s171 = st.unwrap(b1, K5);
  const zf::S s172 = zf::mat(st, zf::inter(zf::sub(zf::base(s170), zf::base(s168)), zf::base(s171)));
  zf::S s173;
  {
    zf::Acc acc177(st);
    for (zf::Arcs it174(st, b0); it174.next();) {
      if (!(it174.label == 2)) continue;
      rt.tick();
      const zf::Label h175 = it174.label;
      const zf::S t176 = it174.target;
      const zf::S s179 = zf::has_depth_in(st, t176, 1, {2}, true) ? L0 : zf::kEmpty;
      const zf::S r178 = s179;
      acc177.add(r178);
    }
    s173 = acc177.done();
  }
  const zf::Path p180 = zf::Path::cat(a0, K14);
  const zf::Path p181 = zf::Path::cat(K3, p180);
  const zf::S s182 = st.unwrap(b1, p181);
  const zf::S s183 = r2(rt, zf::mat(st, zf::res(st, zf::base(s165), zf::base(s182))));
  const zf::S s184 = r2(rt, zf::mat(st, zf::res(st, zf::base(s164), zf::base(s183))));
  const zf::S s185 = zf::mat(st, zf::inter(zf::sub(zf::base(s184), zf::base(s182)), zf::base(s171)));
  return zf::mat(st, zf::uni(zf::cat(zf::base(s151), zf::mat(st, zf::wrap(zf::base(s172), p166))), zf::cat(zf::base(s173), zf::mat(st, zf::wrap(zf::base(s185), p180)))));
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s186;
  {
    zf::Acc acc190(st);
    for (zf::Arcs it187(st, b0); it187.next();) {
      if (!(it187.label == 1)) continue;
      rt.tick();
      const zf::Label h188 = it187.label;
      const zf::S t189 = it187.target;
      zf::S s192;
      {
        zf::Acc acc196(st);
        for (zf::Arcs it193(st, t189); it193.next();) {
          if (!(it193.label == 1)) continue;
          rt.tick();
          const zf::Label h194 = it193.label;
          const zf::S t195 = it193.target;
          zf::S s198;
          {
            zf::Acc acc202(st);
            for (zf::Arcs it199(st, t195); it199.next();) {
              if (!(it199.label == 1)) continue;
              rt.tick();
              const zf::Label h200 = it199.label;
              const zf::S t201 = it199.target;
              const zf::S s204 = r3(rt, t201);
              const zf::S r203 = s204;
              acc202.add(r203);
            }
            s198 = acc202.done();
          }
          zf::S s205;
          {
            zf::Acc acc209(st);
            for (zf::Arcs it206(st, t195); it206.next();) {
              if (!(it206.label == 2)) continue;
              rt.tick();
              const zf::Label h207 = it206.label;
              const zf::S t208 = it206.target;
              zf::S s211;
              {
                zf::Acc acc215(st);
                for (zf::Arcs it212(st, t208); it212.next();) {
                  if (!(it212.label == 1)) continue;
                  rt.tick();
                  const zf::Label h213 = it212.label;
                  const zf::S t214 = it212.target;
                  zf::S s217;
                  {
                    zf::Acc acc221(st);
                    for (zf::Arcs it218(st, t214); it218.next();) {
                      if (!(it218.label == 1)) continue;
                      rt.tick();
                      const zf::Label h219 = it218.label;
                      const zf::S t220 = it218.target;
                      zf::S s223;
                      {
                        zf::Acc acc227(st);
                        for (zf::Arcs it224(st, t220); it224.next();) {
                          if (!(it224.label == 2)) continue;
                          rt.tick();
                          const zf::Label h225 = it224.label;
                          const zf::S t226 = it224.target;
                          zf::S s229;
                          {
                            zf::Acc acc233(st);
                            for (zf::Arcs it230(st, t226); it230.next();) {
                              if (!(it230.label == 2)) continue;
                              rt.tick();
                              const zf::Label h231 = it230.label;
                              const zf::S t232 = it230.target;
                              const zf::S r234 = t232;
                              acc233.add(r234);
                            }
                            s229 = acc233.done();
                          }
                          const zf::S r228 = s229;
                          acc227.add(r228);
                        }
                        s223 = acc227.done();
                      }
                      const zf::S r222 = s223;
                      acc221.add(r222);
                    }
                    s217 = acc221.done();
                  }
                  zf::S s235;
                  {
                    zf::Acc acc239(st);
                    for (zf::Arcs it236(st, t214); it236.next();) {
                      if (!(it236.label == 2)) continue;
                      rt.tick();
                      const zf::Label h237 = it236.label;
                      const zf::S t238 = it236.target;
                      zf::S s241;
                      {
                        zf::Acc acc245(st);
                        for (zf::Arcs it242(st, t238); it242.next();) {
                          if (!(it242.label == 2)) continue;
                          rt.tick();
                          const zf::Label h243 = it242.label;
                          const zf::S t244 = it242.target;
                          const zf::S r246 = t244;
                          acc245.add(r246);
                        }
                        s241 = acc245.done();
                      }
                      const zf::S r240 = s241;
                      acc239.add(r240);
                    }
                    s235 = acc239.done();
                  }
                  const zf::S r216 = zf::mat(st, zf::uni(zf::base(s217), zf::base(s235)));
                  acc215.add(r216);
                }
                s211 = acc215.done();
              }
              zf::S s247;
              {
                zf::Acc acc251(st);
                for (zf::Arcs it248(st, t208); it248.next();) {
                  if (!(it248.label == 2)) continue;
                  rt.tick();
                  const zf::Label h249 = it248.label;
                  const zf::S t250 = it248.target;
                  const zf::S r252 = t250;
                  acc251.add(r252);
                }
                s247 = acc251.done();
              }
              const zf::S r210 = zf::mat(st, zf::uni(zf::base(s211), zf::base(s247)));
              acc209.add(r210);
            }
            s205 = acc209.done();
          }
          const zf::S r197 = zf::mat(st, zf::uni(zf::base(s198), zf::base(s205)));
          acc196.add(r197);
        }
        s192 = acc196.done();
      }
      zf::S s253;
      {
        zf::Acc acc257(st);
        for (zf::Arcs it254(st, t189); it254.next();) {
          if (!(it254.label == 2)) continue;
          rt.tick();
          const zf::Label h255 = it254.label;
          const zf::S t256 = it254.target;
          zf::S s259;
          {
            zf::Acc acc263(st);
            for (zf::Arcs it260(st, t256); it260.next();) {
              if (!(it260.label == 1)) continue;
              rt.tick();
              const zf::Label h261 = it260.label;
              const zf::S t262 = it260.target;
              const zf::S s265 = r3(rt, t262);
              const zf::S r264 = s265;
              acc263.add(r264);
            }
            s259 = acc263.done();
          }
          zf::S s266;
          {
            zf::Acc acc270(st);
            for (zf::Arcs it267(st, t256); it267.next();) {
              if (!(it267.label == 2)) continue;
              rt.tick();
              const zf::Label h268 = it267.label;
              const zf::S t269 = it267.target;
              const zf::S r271 = t269;
              acc270.add(r271);
            }
            s266 = acc270.done();
          }
          const zf::S r258 = zf::mat(st, zf::uni(zf::base(s259), zf::base(s266)));
          acc257.add(r258);
        }
        s253 = acc257.done();
      }
      const zf::S r191 = zf::mat(st, zf::uni(zf::base(s192), zf::base(s253)));
      acc190.add(r191);
    }
    s186 = acc190.done();
  }
  zf::S s272;
  {
    zf::Acc acc276(st);
    for (zf::Arcs it273(st, b0); it273.next();) {
      if (!(it273.label == 2)) continue;
      rt.tick();
      const zf::Label h274 = it273.label;
      const zf::S t275 = it273.target;
      zf::S s278;
      {
        zf::Acc acc282(st);
        for (zf::Arcs it279(st, t275); it279.next();) {
          if (!(it279.label == 1)) continue;
          rt.tick();
          const zf::Label h280 = it279.label;
          const zf::S t281 = it279.target;
          zf::S s284;
          {
            zf::Acc acc288(st);
            for (zf::Arcs it285(st, t281); it285.next();) {
              if (!(it285.label == 1)) continue;
              rt.tick();
              const zf::Label h286 = it285.label;
              const zf::S t287 = it285.target;
              const zf::S s290 = r3(rt, t287);
              const zf::S r289 = s290;
              acc288.add(r289);
            }
            s284 = acc288.done();
          }
          zf::S s291;
          {
            zf::Acc acc295(st);
            for (zf::Arcs it292(st, t281); it292.next();) {
              if (!(it292.label == 2)) continue;
              rt.tick();
              const zf::Label h293 = it292.label;
              const zf::S t294 = it292.target;
              zf::S s297;
              {
                zf::Acc acc301(st);
                for (zf::Arcs it298(st, t294); it298.next();) {
                  if (!(it298.label == 1)) continue;
                  rt.tick();
                  const zf::Label h299 = it298.label;
                  const zf::S t300 = it298.target;
                  zf::S s303;
                  {
                    zf::Acc acc307(st);
                    for (zf::Arcs it304(st, t300); it304.next();) {
                      if (!(it304.label == 1)) continue;
                      rt.tick();
                      const zf::Label h305 = it304.label;
                      const zf::S t306 = it304.target;
                      zf::S s309;
                      {
                        zf::Acc acc313(st);
                        for (zf::Arcs it310(st, t306); it310.next();) {
                          if (!(it310.label == 2)) continue;
                          rt.tick();
                          const zf::Label h311 = it310.label;
                          const zf::S t312 = it310.target;
                          zf::S s315;
                          {
                            zf::Acc acc319(st);
                            for (zf::Arcs it316(st, t312); it316.next();) {
                              if (!(it316.label == 2)) continue;
                              rt.tick();
                              const zf::Label h317 = it316.label;
                              const zf::S t318 = it316.target;
                              const zf::S r320 = t318;
                              acc319.add(r320);
                            }
                            s315 = acc319.done();
                          }
                          const zf::S r314 = s315;
                          acc313.add(r314);
                        }
                        s309 = acc313.done();
                      }
                      const zf::S r308 = s309;
                      acc307.add(r308);
                    }
                    s303 = acc307.done();
                  }
                  zf::S s321;
                  {
                    zf::Acc acc325(st);
                    for (zf::Arcs it322(st, t300); it322.next();) {
                      if (!(it322.label == 2)) continue;
                      rt.tick();
                      const zf::Label h323 = it322.label;
                      const zf::S t324 = it322.target;
                      zf::S s327;
                      {
                        zf::Acc acc331(st);
                        for (zf::Arcs it328(st, t324); it328.next();) {
                          if (!(it328.label == 2)) continue;
                          rt.tick();
                          const zf::Label h329 = it328.label;
                          const zf::S t330 = it328.target;
                          const zf::S r332 = t330;
                          acc331.add(r332);
                        }
                        s327 = acc331.done();
                      }
                      const zf::S r326 = s327;
                      acc325.add(r326);
                    }
                    s321 = acc325.done();
                  }
                  const zf::S r302 = zf::mat(st, zf::uni(zf::base(s303), zf::base(s321)));
                  acc301.add(r302);
                }
                s297 = acc301.done();
              }
              zf::S s333;
              {
                zf::Acc acc337(st);
                for (zf::Arcs it334(st, t294); it334.next();) {
                  if (!(it334.label == 2)) continue;
                  rt.tick();
                  const zf::Label h335 = it334.label;
                  const zf::S t336 = it334.target;
                  const zf::S r338 = t336;
                  acc337.add(r338);
                }
                s333 = acc337.done();
              }
              const zf::S r296 = zf::mat(st, zf::uni(zf::base(s297), zf::base(s333)));
              acc295.add(r296);
            }
            s291 = acc295.done();
          }
          const zf::S r283 = zf::mat(st, zf::uni(zf::base(s284), zf::base(s291)));
          acc282.add(r283);
        }
        s278 = acc282.done();
      }
      zf::S s339;
      {
        zf::Acc acc343(st);
        for (zf::Arcs it340(st, t275); it340.next();) {
          if (!(it340.label == 2)) continue;
          rt.tick();
          const zf::Label h341 = it340.label;
          const zf::S t342 = it340.target;
          const zf::S r344 = t342;
          acc343.add(r344);
        }
        s339 = acc343.done();
      }
      const zf::S r277 = zf::mat(st, zf::uni(zf::base(s278), zf::base(s339)));
      acc276.add(r277);
    }
    s272 = acc276.done();
  }
  return zf::mat(st, zf::uni(zf::base(s186), zf::base(s272)));
}
static zf::S r3(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  zf::S s345;
  {
    zf::Acc acc349(st);
    for (zf::Arcs it346(st, b0); it346.next();) {
      if (!(it346.label == 1)) continue;
      rt.tick();
      const zf::Label h347 = it346.label;
      const zf::S t348 = it346.target;
      zf::S s351;
      {
        zf::Acc acc355(st);
        for (zf::Arcs it352(st, t348); it352.next();) {
          if (!(it352.label == 1)) continue;
          rt.tick();
          const zf::Label h353 = it352.label;
          const zf::S t354 = it352.target;
          zf::S s357;
          {
            zf::Acc acc361(st);
            for (zf::Arcs it358(st, t354); it358.next();) {
              if (!(it358.label == 2)) continue;
              rt.tick();
              const zf::Label h359 = it358.label;
              const zf::S t360 = it358.target;
              zf::S s363;
              {
                zf::Acc acc367(st);
                for (zf::Arcs it364(st, t360); it364.next();) {
                  if (!(it364.label == 2)) continue;
                  rt.tick();
                  const zf::Label h365 = it364.label;
                  const zf::S t366 = it364.target;
                  const zf::S r368 = t366;
                  acc367.add(r368);
                }
                s363 = acc367.done();
              }
              const zf::S r362 = s363;
              acc361.add(r362);
            }
            s357 = acc361.done();
          }
          const zf::S r356 = s357;
          acc355.add(r356);
        }
        s351 = acc355.done();
      }
      zf::S s369;
      {
        zf::Acc acc373(st);
        for (zf::Arcs it370(st, t348); it370.next();) {
          if (!(it370.label == 2)) continue;
          rt.tick();
          const zf::Label h371 = it370.label;
          const zf::S t372 = it370.target;
          zf::S s375;
          {
            zf::Acc acc379(st);
            for (zf::Arcs it376(st, t372); it376.next();) {
              if (!(it376.label == 2)) continue;
              rt.tick();
              const zf::Label h377 = it376.label;
              const zf::S t378 = it376.target;
              const zf::S r380 = t378;
              acc379.add(r380);
            }
            s375 = acc379.done();
          }
          const zf::S r374 = s375;
          acc373.add(r374);
        }
        s369 = acc373.done();
      }
      const zf::S r350 = zf::mat(st, zf::uni(zf::base(s351), zf::base(s369)));
      acc349.add(r350);
    }
    s345 = acc349.done();
  }
  zf::S s381;
  {
    zf::Acc acc385(st);
    for (zf::Arcs it382(st, b0); it382.next();) {
      if (!(it382.label == 2)) continue;
      rt.tick();
      const zf::Label h383 = it382.label;
      const zf::S t384 = it382.target;
      zf::S s387;
      {
        zf::Acc acc391(st);
        for (zf::Arcs it388(st, t384); it388.next();) {
          if (!(it388.label == 1)) continue;
          rt.tick();
          const zf::Label h389 = it388.label;
          const zf::S t390 = it388.target;
          zf::S s393;
          {
            zf::Acc acc397(st);
            for (zf::Arcs it394(st, t390); it394.next();) {
              if (!(it394.label == 2)) continue;
              rt.tick();
              const zf::Label h395 = it394.label;
              const zf::S t396 = it394.target;
              zf::S s399;
              {
                zf::Acc acc403(st);
                for (zf::Arcs it400(st, t396); it400.next();) {
                  if (!(it400.label == 2)) continue;
                  rt.tick();
                  const zf::Label h401 = it400.label;
                  const zf::S t402 = it400.target;
                  const zf::S r404 = t402;
                  acc403.add(r404);
                }
                s399 = acc403.done();
              }
              const zf::S r398 = s399;
              acc397.add(r398);
            }
            s393 = acc397.done();
          }
          const zf::S r392 = s393;
          acc391.add(r392);
        }
        s387 = acc391.done();
      }
      zf::S s405;
      {
        zf::Acc acc409(st);
        for (zf::Arcs it406(st, t384); it406.next();) {
          if (!(it406.label == 2)) continue;
          rt.tick();
          const zf::Label h407 = it406.label;
          const zf::S t408 = it406.target;
          const zf::S r410 = t408;
          acc409.add(r410);
        }
        s405 = acc409.done();
      }
      const zf::S r386 = zf::mat(st, zf::uni(zf::base(s387), zf::base(s405)));
      acc385.add(r386);
    }
    s381 = acc385.done();
  }
  return zf::mat(st, zf::uni(zf::base(s345), zf::base(s381)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S m34 = zf::kUnset;
  auto mk35 = [&]() -> zf::S {
    const zf::S s36 = st.unwrap(M[1], K2);
    return s36;
  };
  zf::S m37 = zf::kUnset;
  auto mk38 = [&]() -> zf::S {
    const zf::S s39 = st.unwrap(M[1], K3);
    return s39;
  };
  zf::S m43 = zf::kUnset;
  auto mk44 = [&]() -> zf::S {
    const zf::S s45 = st.unwrap(M[1], K5);
    return s45;
  };
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      if (!(it2.label == 1)) continue;
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      zf::S s7;
      {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          if (!(it8.label == 1)) continue;
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          zf::S s13;
          {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              if (!(it14.label == 1)) continue;
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::S s19 = r0(rt, K0, t16, M[1]);
              const zf::S r18 = s19;
              acc17.add(r18);
            }
            s13 = acc17.done();
          }
          zf::S s20;
          {
            zf::Acc acc24(st);
            for (zf::Arcs it21(st, t10); it21.next();) {
              if (!(it21.label == 2)) continue;
              rt.tick();
              const zf::Label h22 = it21.label;
              const zf::S t23 = it21.target;
              zf::S s26;
              {
                zf::Acc acc30(st);
                for (zf::Arcs it27(st, t23); it27.next();) {
                  if (!(it27.label == 1)) continue;
                  rt.tick();
                  const zf::Label h28 = it27.label;
                  const zf::S t29 = it27.target;
                  const zf::S s32 = r1(rt, K1, t29, M[1]);
                  const zf::S r31 = s32;
                  acc30.add(r31);
                }
                s26 = acc30.done();
              }
              zf::S s33 = zf::kEmpty;
              if (zf::has_depth_in(st, t23, 1, {2}, true)) {
                if (m34 == zf::kUnset) m34 = mk35();
                if (m37 == zf::kUnset) m37 = mk38();
                const zf::S s40 = st.unwrap(M[1], K4);
                const zf::S s41 = r2(rt, zf::mat(st, zf::res(st, zf::base(m37), zf::base(s40))));
                const zf::S s42 = r2(rt, zf::mat(st, zf::res(st, zf::base(m34), zf::base(s41))));
                if (m43 == zf::kUnset) m43 = mk44();
                const zf::S s46 = zf::mat(st, zf::inter(zf::sub(zf::base(s42), zf::base(s40)), zf::base(m43)));
                s33 = zf::mat(st, zf::wrap(zf::base(s46), K6));
              }
              const zf::S r25 = zf::mat(st, zf::uni(zf::base(s26), zf::base(s33)));
              acc24.add(r25);
            }
            s20 = acc24.done();
          }
          const zf::S r12 = zf::mat(st, zf::uni(zf::base(s13), zf::base(s20)));
          acc11.add(r12);
        }
        s7 = acc11.done();
      }
      zf::S s47;
      {
        zf::Acc acc51(st);
        for (zf::Arcs it48(st, t4); it48.next();) {
          if (!(it48.label == 2)) continue;
          rt.tick();
          const zf::Label h49 = it48.label;
          const zf::S t50 = it48.target;
          zf::S s53;
          {
            zf::Acc acc57(st);
            for (zf::Arcs it54(st, t50); it54.next();) {
              if (!(it54.label == 1)) continue;
              rt.tick();
              const zf::Label h55 = it54.label;
              const zf::S t56 = it54.target;
              const zf::S s59 = r0(rt, K7, t56, M[1]);
              const zf::S r58 = s59;
              acc57.add(r58);
            }
            s53 = acc57.done();
          }
          zf::S s60 = zf::kEmpty;
          if (zf::has_depth_in(st, t50, 1, {2}, true)) {
            if (m34 == zf::kUnset) m34 = mk35();
            if (m37 == zf::kUnset) m37 = mk38();
            const zf::S s61 = st.unwrap(M[1], K8);
            const zf::S s62 = r2(rt, zf::mat(st, zf::res(st, zf::base(m37), zf::base(s61))));
            const zf::S s63 = r2(rt, zf::mat(st, zf::res(st, zf::base(m34), zf::base(s62))));
            if (m43 == zf::kUnset) m43 = mk44();
            const zf::S s64 = zf::mat(st, zf::inter(zf::sub(zf::base(s63), zf::base(s61)), zf::base(m43)));
            s60 = zf::mat(st, zf::wrap(zf::base(s64), K9));
          }
          const zf::S r52 = zf::mat(st, zf::uni(zf::base(s53), zf::base(s60)));
          acc51.add(r52);
        }
        s47 = acc51.done();
      }
      const zf::S r6 = zf::mat(st, zf::uni(zf::base(s7), zf::base(s47)));
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  zf::S s65;
  {
    zf::Acc acc69(st);
    for (zf::Arcs it66(st, M[0]); it66.next();) {
      if (!(it66.label == 2)) continue;
      rt.tick();
      const zf::Label h67 = it66.label;
      const zf::S t68 = it66.target;
      zf::S s71;
      {
        zf::Acc acc75(st);
        for (zf::Arcs it72(st, t68); it72.next();) {
          if (!(it72.label == 1)) continue;
          rt.tick();
          const zf::Label h73 = it72.label;
          const zf::S t74 = it72.target;
          zf::S s77;
          {
            zf::Acc acc81(st);
            for (zf::Arcs it78(st, t74); it78.next();) {
              if (!(it78.label == 1)) continue;
              rt.tick();
              const zf::Label h79 = it78.label;
              const zf::S t80 = it78.target;
              const zf::S s83 = r0(rt, K10, t80, M[1]);
              const zf::S r82 = s83;
              acc81.add(r82);
            }
            s77 = acc81.done();
          }
          zf::S s84;
          {
            zf::Acc acc88(st);
            for (zf::Arcs it85(st, t74); it85.next();) {
              if (!(it85.label == 2)) continue;
              rt.tick();
              const zf::Label h86 = it85.label;
              const zf::S t87 = it85.target;
              zf::S s90;
              {
                zf::Acc acc94(st);
                for (zf::Arcs it91(st, t87); it91.next();) {
                  if (!(it91.label == 1)) continue;
                  rt.tick();
                  const zf::Label h92 = it91.label;
                  const zf::S t93 = it91.target;
                  const zf::S s96 = r1(rt, K11, t93, M[1]);
                  const zf::S r95 = s96;
                  acc94.add(r95);
                }
                s90 = acc94.done();
              }
              zf::S s97 = zf::kEmpty;
              if (zf::has_depth_in(st, t87, 1, {2}, true)) {
                if (m34 == zf::kUnset) m34 = mk35();
                if (m37 == zf::kUnset) m37 = mk38();
                const zf::S s98 = st.unwrap(M[1], K12);
                const zf::S s99 = r2(rt, zf::mat(st, zf::res(st, zf::base(m37), zf::base(s98))));
                const zf::S s100 = r2(rt, zf::mat(st, zf::res(st, zf::base(m34), zf::base(s99))));
                if (m43 == zf::kUnset) m43 = mk44();
                const zf::S s101 = zf::mat(st, zf::inter(zf::sub(zf::base(s100), zf::base(s98)), zf::base(m43)));
                s97 = zf::mat(st, zf::wrap(zf::base(s101), K2));
              }
              const zf::S r89 = zf::mat(st, zf::uni(zf::base(s90), zf::base(s97)));
              acc88.add(r89);
            }
            s84 = acc88.done();
          }
          const zf::S r76 = zf::mat(st, zf::uni(zf::base(s77), zf::base(s84)));
          acc75.add(r76);
        }
        s71 = acc75.done();
      }
      zf::S s102 = zf::kEmpty;
      if (zf::has_depth_in(st, t68, 1, {2}, true)) {
        if (m34 == zf::kUnset) m34 = mk35();
        if (m37 == zf::kUnset) m37 = mk38();
        const zf::S s103 = st.unwrap(M[1], K13);
        const zf::S s104 = r2(rt, zf::mat(st, zf::res(st, zf::base(m37), zf::base(s103))));
        const zf::S s105 = r2(rt, zf::mat(st, zf::res(st, zf::base(m34), zf::base(s104))));
        if (m43 == zf::kUnset) m43 = mk44();
        const zf::S s106 = zf::mat(st, zf::inter(zf::sub(zf::base(s105), zf::base(s103)), zf::base(m43)));
        s102 = zf::mat(st, zf::wrap(zf::base(s106), K14));
      }
      const zf::S r70 = zf::mat(st, zf::uni(zf::base(s71), zf::base(s102)));
      acc69.add(r70);
    }
    s65 = acc69.done();
  }
  const zf::S s107 = zf::mat(st, zf::uni(zf::base(s1), zf::base(s65)));
  return zf::mat(st, zf::wrap(zf::base(s107), K15));
}
}

static const zf::Program programs[] = {
  {"32b709b4f24aba1d1f10", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
