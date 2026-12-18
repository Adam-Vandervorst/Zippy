// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 1ad1b2a8795807aa5a4a
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 2, 1, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {8};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L1e[] = {48, 88, 120, 152, 184, 216};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L2e[] = {48, 96, 128, 160, 192, 224, 256};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L3e[] = {40, 88, 120, 152, 184, 216};
static zf::S L3 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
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
      const zf::S s56 = st.unwrap(L1, p55);
      const zf::S s57 = st.unwrap(L2, p55);
      const zf::S s58 = st.unwrap(L3, p55);
      const zf::S s59 = zf::mat(st, zf::union_of({s56, s57, s58}));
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
                                  const zf::S s60 = r3(rt, K0, p55, t52, b1, s59, b2);
                                  const zf::S r54 = s60;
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
  const zf::S s62 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s61;
  {
    zf::Acc acc66(st);
    for (zf::Arcs it63(st, s62); it63.next();) {
      rt.tick();
      const zf::Label h64 = it63.label;
      const zf::S t65 = it63.target;
      const zf::Path hp110 = zf::Path::one(h64);
      zf::S s68;
      {
        zf::Acc acc72(st);
        for (zf::Arcs it69(st, t65); it69.next();) {
          rt.tick();
          const zf::Label h70 = it69.label;
          const zf::S t71 = it69.target;
          const zf::Path hp111 = zf::Path::one(h70);
          const zf::Path p112 = zf::Path::cat(hp110, hp111);
          zf::S s74;
          {
            zf::Acc acc78(st);
            for (zf::Arcs it75(st, t71); it75.next();) {
              rt.tick();
              const zf::Label h76 = it75.label;
              const zf::S t77 = it75.target;
              const zf::Path hp113 = zf::Path::one(h76);
              const zf::Path p114 = zf::Path::cat(p112, hp113);
              zf::S s80;
              {
                zf::Acc acc84(st);
                for (zf::Arcs it81(st, t77); it81.next();) {
                  rt.tick();
                  const zf::Label h82 = it81.label;
                  const zf::S t83 = it81.target;
                  const zf::Path hp115 = zf::Path::one(h82);
                  const zf::Path p116 = zf::Path::cat(p114, hp115);
                  zf::S s86;
                  {
                    zf::Acc acc90(st);
                    for (zf::Arcs it87(st, t83); it87.next();) {
                      rt.tick();
                      const zf::Label h88 = it87.label;
                      const zf::S t89 = it87.target;
                      const zf::Path hp117 = zf::Path::one(h88);
                      const zf::Path p118 = zf::Path::cat(p116, hp117);
                      zf::S s92;
                      {
                        zf::Acc acc96(st);
                        for (zf::Arcs it93(st, t89); it93.next();) {
                          rt.tick();
                          const zf::Label h94 = it93.label;
                          const zf::S t95 = it93.target;
                          const zf::Path hp119 = zf::Path::one(h94);
                          const zf::Path p120 = zf::Path::cat(p118, hp119);
                          zf::S s98;
                          {
                            zf::Acc acc102(st);
                            for (zf::Arcs it99(st, t95); it99.next();) {
                              rt.tick();
                              const zf::Label h100 = it99.label;
                              const zf::S t101 = it99.target;
                              const zf::Path hp121 = zf::Path::one(h100);
                              const zf::Path p122 = zf::Path::cat(p120, hp121);
                              zf::S s104;
                              {
                                zf::Acc acc108(st);
                                for (zf::Arcs it105(st, t101); it105.next();) {
                                  rt.tick();
                                  const zf::Label h106 = it105.label;
                                  const zf::S t107 = it105.target;
                                  const zf::Path hp123 = zf::Path::one(h106);
                                  const zf::Path p124 = zf::Path::cat(p122, hp123);
                                  const zf::Path p125 = zf::Path::cat(a0, p124);
                                  const zf::S s126 = r0(rt, p125, t107, b1, b2);
                                  const zf::S r109 = s126;
                                  acc108.add(r109);
                                }
                                s104 = acc108.done();
                              }
                              const zf::S r103 = s104;
                              acc102.add(r103);
                            }
                            s98 = acc102.done();
                          }
                          const zf::S r97 = s98;
                          acc96.add(r97);
                        }
                        s92 = acc96.done();
                      }
                      const zf::S r91 = s92;
                      acc90.add(r91);
                    }
                    s86 = acc90.done();
                  }
                  const zf::S r85 = s86;
                  acc84.add(r85);
                }
                s80 = acc84.done();
              }
              const zf::S r79 = s80;
              acc78.add(r79);
            }
            s74 = acc78.done();
          }
          const zf::S r73 = s74;
          acc72.add(r73);
        }
        s68 = acc72.done();
      }
      const zf::S r67 = s68;
      acc66.add(r67);
    }
    s61 = acc66.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s61)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s128 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s127;
  {
    zf::Acc acc132(st);
    for (zf::Arcs it129(st, s128); it129.next();) {
      rt.tick();
      const zf::Label h130 = it129.label;
      const zf::S t131 = it129.target;
      const zf::Path p176 = zf::Path::cat(a0, K2);
      const zf::S s177 = st.unwrap(L1, p176);
      const zf::S s178 = st.unwrap(L2, p176);
      const zf::S s179 = st.unwrap(L3, p176);
      const zf::S s180 = zf::mat(st, zf::union_of({s177, s178, s179}));
      zf::S s134;
      {
        zf::Acc acc138(st);
        for (zf::Arcs it135(st, t131); it135.next();) {
          rt.tick();
          const zf::Label h136 = it135.label;
          const zf::S t137 = it135.target;
          zf::S s140;
          {
            zf::Acc acc144(st);
            for (zf::Arcs it141(st, t137); it141.next();) {
              rt.tick();
              const zf::Label h142 = it141.label;
              const zf::S t143 = it141.target;
              zf::S s146;
              {
                zf::Acc acc150(st);
                for (zf::Arcs it147(st, t143); it147.next();) {
                  rt.tick();
                  const zf::Label h148 = it147.label;
                  const zf::S t149 = it147.target;
                  zf::S s152;
                  {
                    zf::Acc acc156(st);
                    for (zf::Arcs it153(st, t149); it153.next();) {
                      rt.tick();
                      const zf::Label h154 = it153.label;
                      const zf::S t155 = it153.target;
                      zf::S s158;
                      {
                        zf::Acc acc162(st);
                        for (zf::Arcs it159(st, t155); it159.next();) {
                          rt.tick();
                          const zf::Label h160 = it159.label;
                          const zf::S t161 = it159.target;
                          zf::S s164;
                          {
                            zf::Acc acc168(st);
                            for (zf::Arcs it165(st, t161); it165.next();) {
                              rt.tick();
                              const zf::Label h166 = it165.label;
                              const zf::S t167 = it165.target;
                              zf::S s170;
                              {
                                zf::Acc acc174(st);
                                for (zf::Arcs it171(st, t167); it171.next();) {
                                  rt.tick();
                                  const zf::Label h172 = it171.label;
                                  const zf::S t173 = it171.target;
                                  const zf::S s181 = r4(rt, K0, p176, t173, s180);
                                  const zf::S r175 = s181;
                                  acc174.add(r175);
                                }
                                s170 = acc174.done();
                              }
                              const zf::S r169 = s170;
                              acc168.add(r169);
                            }
                            s164 = acc168.done();
                          }
                          const zf::S r163 = s164;
                          acc162.add(r163);
                        }
                        s158 = acc162.done();
                      }
                      const zf::S r157 = s158;
                      acc156.add(r157);
                    }
                    s152 = acc156.done();
                  }
                  const zf::S r151 = s152;
                  acc150.add(r151);
                }
                s146 = acc150.done();
              }
              const zf::S r145 = s146;
              acc144.add(r145);
            }
            s140 = acc144.done();
          }
          const zf::S r139 = s140;
          acc138.add(r139);
        }
        s134 = acc138.done();
      }
      const zf::S r133 = s134;
      acc132.add(r133);
    }
    s127 = acc132.done();
  }
  const zf::S s183 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s182;
  {
    zf::Acc acc187(st);
    for (zf::Arcs it184(st, s183); it184.next();) {
      rt.tick();
      const zf::Label h185 = it184.label;
      const zf::S t186 = it184.target;
      const zf::Path hp231 = zf::Path::one(h185);
      zf::S s189;
      {
        zf::Acc acc193(st);
        for (zf::Arcs it190(st, t186); it190.next();) {
          rt.tick();
          const zf::Label h191 = it190.label;
          const zf::S t192 = it190.target;
          const zf::Path hp232 = zf::Path::one(h191);
          const zf::Path p233 = zf::Path::cat(hp231, hp232);
          zf::S s195;
          {
            zf::Acc acc199(st);
            for (zf::Arcs it196(st, t192); it196.next();) {
              rt.tick();
              const zf::Label h197 = it196.label;
              const zf::S t198 = it196.target;
              const zf::Path hp234 = zf::Path::one(h197);
              const zf::Path p235 = zf::Path::cat(p233, hp234);
              zf::S s201;
              {
                zf::Acc acc205(st);
                for (zf::Arcs it202(st, t198); it202.next();) {
                  rt.tick();
                  const zf::Label h203 = it202.label;
                  const zf::S t204 = it202.target;
                  const zf::Path hp236 = zf::Path::one(h203);
                  const zf::Path p237 = zf::Path::cat(p235, hp236);
                  zf::S s207;
                  {
                    zf::Acc acc211(st);
                    for (zf::Arcs it208(st, t204); it208.next();) {
                      rt.tick();
                      const zf::Label h209 = it208.label;
                      const zf::S t210 = it208.target;
                      const zf::Path hp238 = zf::Path::one(h209);
                      const zf::Path p239 = zf::Path::cat(p237, hp238);
                      zf::S s213;
                      {
                        zf::Acc acc217(st);
                        for (zf::Arcs it214(st, t210); it214.next();) {
                          rt.tick();
                          const zf::Label h215 = it214.label;
                          const zf::S t216 = it214.target;
                          const zf::Path hp240 = zf::Path::one(h215);
                          const zf::Path p241 = zf::Path::cat(p239, hp240);
                          zf::S s219;
                          {
                            zf::Acc acc223(st);
                            for (zf::Arcs it220(st, t216); it220.next();) {
                              rt.tick();
                              const zf::Label h221 = it220.label;
                              const zf::S t222 = it220.target;
                              const zf::Path hp242 = zf::Path::one(h221);
                              const zf::Path p243 = zf::Path::cat(p241, hp242);
                              zf::S s225;
                              {
                                zf::Acc acc229(st);
                                for (zf::Arcs it226(st, t222); it226.next();) {
                                  rt.tick();
                                  const zf::Label h227 = it226.label;
                                  const zf::S t228 = it226.target;
                                  const zf::Path hp244 = zf::Path::one(h227);
                                  const zf::Path p245 = zf::Path::cat(p243, hp244);
                                  const zf::Path p246 = zf::Path::cat(a0, p245);
                                  const zf::S s247 = r1(rt, p246, t228);
                                  const zf::S r230 = s247;
                                  acc229.add(r230);
                                }
                                s225 = acc229.done();
                              }
                              const zf::S r224 = s225;
                              acc223.add(r224);
                            }
                            s219 = acc223.done();
                          }
                          const zf::S r218 = s219;
                          acc217.add(r218);
                        }
                        s213 = acc217.done();
                      }
                      const zf::S r212 = s213;
                      acc211.add(r212);
                    }
                    s207 = acc211.done();
                  }
                  const zf::S r206 = s207;
                  acc205.add(r206);
                }
                s201 = acc205.done();
              }
              const zf::S r200 = s201;
              acc199.add(r200);
            }
            s195 = acc199.done();
          }
          const zf::S r194 = s195;
          acc193.add(r194);
        }
        s189 = acc193.done();
      }
      const zf::S r188 = s189;
      acc187.add(r188);
    }
    s182 = acc187.done();
  }
  return zf::mat(st, zf::uni(zf::base(s127), zf::base(s182)));
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s249 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s248;
  {
    zf::Acc acc253(st);
    for (zf::Arcs it250(st, s249); it250.next();) {
      rt.tick();
      const zf::Label h251 = it250.label;
      const zf::S t252 = it250.target;
      const zf::Path p297 = zf::Path::cat(a0, K2);
      const zf::S s298 = st.unwrap(L1, p297);
      const zf::S s299 = st.unwrap(L2, p297);
      const zf::S s300 = st.unwrap(L3, p297);
      const zf::S s301 = zf::mat(st, zf::union_of({s298, s299, s300}));
      zf::S s255;
      {
        zf::Acc acc259(st);
        for (zf::Arcs it256(st, t252); it256.next();) {
          rt.tick();
          const zf::Label h257 = it256.label;
          const zf::S t258 = it256.target;
          zf::S s261;
          {
            zf::Acc acc265(st);
            for (zf::Arcs it262(st, t258); it262.next();) {
              rt.tick();
              const zf::Label h263 = it262.label;
              const zf::S t264 = it262.target;
              zf::S s267;
              {
                zf::Acc acc271(st);
                for (zf::Arcs it268(st, t264); it268.next();) {
                  rt.tick();
                  const zf::Label h269 = it268.label;
                  const zf::S t270 = it268.target;
                  zf::S s273;
                  {
                    zf::Acc acc277(st);
                    for (zf::Arcs it274(st, t270); it274.next();) {
                      rt.tick();
                      const zf::Label h275 = it274.label;
                      const zf::S t276 = it274.target;
                      zf::S s279;
                      {
                        zf::Acc acc283(st);
                        for (zf::Arcs it280(st, t276); it280.next();) {
                          rt.tick();
                          const zf::Label h281 = it280.label;
                          const zf::S t282 = it280.target;
                          zf::S s285;
                          {
                            zf::Acc acc289(st);
                            for (zf::Arcs it286(st, t282); it286.next();) {
                              rt.tick();
                              const zf::Label h287 = it286.label;
                              const zf::S t288 = it286.target;
                              zf::S s291;
                              {
                                zf::Acc acc295(st);
                                for (zf::Arcs it292(st, t288); it292.next();) {
                                  rt.tick();
                                  const zf::Label h293 = it292.label;
                                  const zf::S t294 = it292.target;
                                  const zf::S s302 = r5(rt, K0, p297, t294, b1, s301, b2);
                                  const zf::S r296 = s302;
                                  acc295.add(r296);
                                }
                                s291 = acc295.done();
                              }
                              const zf::S r290 = s291;
                              acc289.add(r290);
                            }
                            s285 = acc289.done();
                          }
                          const zf::S r284 = s285;
                          acc283.add(r284);
                        }
                        s279 = acc283.done();
                      }
                      const zf::S r278 = s279;
                      acc277.add(r278);
                    }
                    s273 = acc277.done();
                  }
                  const zf::S r272 = s273;
                  acc271.add(r272);
                }
                s267 = acc271.done();
              }
              const zf::S r266 = s267;
              acc265.add(r266);
            }
            s261 = acc265.done();
          }
          const zf::S r260 = s261;
          acc259.add(r260);
        }
        s255 = acc259.done();
      }
      const zf::S r254 = s255;
      acc253.add(r254);
    }
    s248 = acc253.done();
  }
  const zf::S s304 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s303;
  {
    zf::Acc acc308(st);
    for (zf::Arcs it305(st, s304); it305.next();) {
      rt.tick();
      const zf::Label h306 = it305.label;
      const zf::S t307 = it305.target;
      const zf::Path hp352 = zf::Path::one(h306);
      zf::S s310;
      {
        zf::Acc acc314(st);
        for (zf::Arcs it311(st, t307); it311.next();) {
          rt.tick();
          const zf::Label h312 = it311.label;
          const zf::S t313 = it311.target;
          const zf::Path hp353 = zf::Path::one(h312);
          const zf::Path p354 = zf::Path::cat(hp352, hp353);
          zf::S s316;
          {
            zf::Acc acc320(st);
            for (zf::Arcs it317(st, t313); it317.next();) {
              rt.tick();
              const zf::Label h318 = it317.label;
              const zf::S t319 = it317.target;
              const zf::Path hp355 = zf::Path::one(h318);
              const zf::Path p356 = zf::Path::cat(p354, hp355);
              zf::S s322;
              {
                zf::Acc acc326(st);
                for (zf::Arcs it323(st, t319); it323.next();) {
                  rt.tick();
                  const zf::Label h324 = it323.label;
                  const zf::S t325 = it323.target;
                  const zf::Path hp357 = zf::Path::one(h324);
                  const zf::Path p358 = zf::Path::cat(p356, hp357);
                  zf::S s328;
                  {
                    zf::Acc acc332(st);
                    for (zf::Arcs it329(st, t325); it329.next();) {
                      rt.tick();
                      const zf::Label h330 = it329.label;
                      const zf::S t331 = it329.target;
                      const zf::Path hp359 = zf::Path::one(h330);
                      const zf::Path p360 = zf::Path::cat(p358, hp359);
                      zf::S s334;
                      {
                        zf::Acc acc338(st);
                        for (zf::Arcs it335(st, t331); it335.next();) {
                          rt.tick();
                          const zf::Label h336 = it335.label;
                          const zf::S t337 = it335.target;
                          const zf::Path hp361 = zf::Path::one(h336);
                          const zf::Path p362 = zf::Path::cat(p360, hp361);
                          zf::S s340;
                          {
                            zf::Acc acc344(st);
                            for (zf::Arcs it341(st, t337); it341.next();) {
                              rt.tick();
                              const zf::Label h342 = it341.label;
                              const zf::S t343 = it341.target;
                              const zf::Path hp363 = zf::Path::one(h342);
                              const zf::Path p364 = zf::Path::cat(p362, hp363);
                              zf::S s346;
                              {
                                zf::Acc acc350(st);
                                for (zf::Arcs it347(st, t343); it347.next();) {
                                  rt.tick();
                                  const zf::Label h348 = it347.label;
                                  const zf::S t349 = it347.target;
                                  const zf::Path hp365 = zf::Path::one(h348);
                                  const zf::Path p366 = zf::Path::cat(p364, hp365);
                                  const zf::Path p367 = zf::Path::cat(a0, p366);
                                  const zf::S s368 = r2(rt, p367, t349, b1, b2);
                                  const zf::S r351 = s368;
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
                        s334 = acc338.done();
                      }
                      const zf::S r333 = s334;
                      acc332.add(r333);
                    }
                    s328 = acc332.done();
                  }
                  const zf::S r327 = s328;
                  acc326.add(r327);
                }
                s322 = acc326.done();
              }
              const zf::S r321 = s322;
              acc320.add(r321);
            }
            s316 = acc320.done();
          }
          const zf::S r315 = s316;
          acc314.add(r315);
        }
        s310 = acc314.done();
      }
      const zf::S r309 = s310;
      acc308.add(r309);
    }
    s303 = acc308.done();
  }
  return zf::mat(st, zf::uni(zf::base(s248), zf::base(s303)));
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s369 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s370 = zf::kEmpty;
  if (zf::has_groups(st, s369)) {
    const zf::Path p371 = zf::Path::cat(a0, K2);
    const zf::S s372 = st.unwrap(L1, p371);
    const zf::S s373 = st.unwrap(L2, p371);
    const zf::S s374 = st.unwrap(L3, p371);
    const zf::S s375 = zf::mat(st, zf::single(st, p371));
    const zf::S s376 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s372, s373, s374}))), zf::wrap(zf::base(s375), a1)), zf::base(b3)));
    const zf::S s377 = st.take(s376, 1, 2u);
    const zf::Path p378 = zf::Path::cat(a1, p371);
    const zf::S s379 = zf::mat(st, zf::single(st, p378));
    const zf::S s380 = zf::has_groups(st, s377) ? s379 : zf::kEmpty;
    const zf::S s381 = st.take(s376, 2, 3u);
    const zf::S s382 = zf::has_groups(st, s381) ? s379 : zf::kEmpty;
    s370 = zf::mat(st, zf::sub(zf::base(s380), zf::base(s382)));
  }
  const zf::S s384 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s383;
  {
    zf::Acc acc388(st);
    for (zf::Arcs it385(st, s384); it385.next();) {
      rt.tick();
      const zf::Label h386 = it385.label;
      const zf::S t387 = it385.target;
      const zf::Path hp432 = zf::Path::one(h386);
      zf::S s390;
      {
        zf::Acc acc394(st);
        for (zf::Arcs it391(st, t387); it391.next();) {
          rt.tick();
          const zf::Label h392 = it391.label;
          const zf::S t393 = it391.target;
          const zf::Path hp433 = zf::Path::one(h392);
          const zf::Path p434 = zf::Path::cat(hp432, hp433);
          zf::S s396;
          {
            zf::Acc acc400(st);
            for (zf::Arcs it397(st, t393); it397.next();) {
              rt.tick();
              const zf::Label h398 = it397.label;
              const zf::S t399 = it397.target;
              const zf::Path hp435 = zf::Path::one(h398);
              const zf::Path p436 = zf::Path::cat(p434, hp435);
              zf::S s402;
              {
                zf::Acc acc406(st);
                for (zf::Arcs it403(st, t399); it403.next();) {
                  rt.tick();
                  const zf::Label h404 = it403.label;
                  const zf::S t405 = it403.target;
                  const zf::Path hp437 = zf::Path::one(h404);
                  const zf::Path p438 = zf::Path::cat(p436, hp437);
                  zf::S s408;
                  {
                    zf::Acc acc412(st);
                    for (zf::Arcs it409(st, t405); it409.next();) {
                      rt.tick();
                      const zf::Label h410 = it409.label;
                      const zf::S t411 = it409.target;
                      const zf::Path hp439 = zf::Path::one(h410);
                      const zf::Path p440 = zf::Path::cat(p438, hp439);
                      zf::S s414;
                      {
                        zf::Acc acc418(st);
                        for (zf::Arcs it415(st, t411); it415.next();) {
                          rt.tick();
                          const zf::Label h416 = it415.label;
                          const zf::S t417 = it415.target;
                          const zf::Path hp441 = zf::Path::one(h416);
                          const zf::Path p442 = zf::Path::cat(p440, hp441);
                          zf::S s420;
                          {
                            zf::Acc acc424(st);
                            for (zf::Arcs it421(st, t417); it421.next();) {
                              rt.tick();
                              const zf::Label h422 = it421.label;
                              const zf::S t423 = it421.target;
                              const zf::Path hp443 = zf::Path::one(h422);
                              const zf::Path p444 = zf::Path::cat(p442, hp443);
                              zf::S s426;
                              {
                                zf::Acc acc430(st);
                                for (zf::Arcs it427(st, t423); it427.next();) {
                                  rt.tick();
                                  const zf::Label h428 = it427.label;
                                  const zf::S t429 = it427.target;
                                  const zf::Path hp445 = zf::Path::one(h428);
                                  const zf::Path p446 = zf::Path::cat(p444, hp445);
                                  const zf::Path p447 = zf::Path::cat(a0, p446);
                                  const zf::S s448 = r3(rt, p447, a1, t429, b1, b2, b3);
                                  const zf::S r431 = s448;
                                  acc430.add(r431);
                                }
                                s426 = acc430.done();
                              }
                              const zf::S r425 = s426;
                              acc424.add(r425);
                            }
                            s420 = acc424.done();
                          }
                          const zf::S r419 = s420;
                          acc418.add(r419);
                        }
                        s414 = acc418.done();
                      }
                      const zf::S r413 = s414;
                      acc412.add(r413);
                    }
                    s408 = acc412.done();
                  }
                  const zf::S r407 = s408;
                  acc406.add(r407);
                }
                s402 = acc406.done();
              }
              const zf::S r401 = s402;
              acc400.add(r401);
            }
            s396 = acc400.done();
          }
          const zf::S r395 = s396;
          acc394.add(r395);
        }
        s390 = acc394.done();
      }
      const zf::S r389 = s390;
      acc388.add(r389);
    }
    s383 = acc388.done();
  }
  return zf::mat(st, zf::uni(zf::base(s370), zf::base(s383)));
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s449 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s450 = zf::kEmpty;
  if (zf::has_groups(st, s449)) {
    const zf::Path p451 = zf::Path::cat(a0, K2);
    const zf::S s452 = st.unwrap(L1, p451);
    const zf::S s453 = st.unwrap(L2, p451);
    const zf::S s454 = st.unwrap(L3, p451);
    const zf::S s455 = zf::mat(st, zf::single(st, p451));
    s450 = zf::mat(st, zf::sub(zf::cat(zf::base(b1), zf::mat(st, zf::union_of({s452, s453, s454}))), zf::wrap(zf::base(s455), a1)));
  }
  const zf::S s457 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s456;
  {
    zf::Acc acc461(st);
    for (zf::Arcs it458(st, s457); it458.next();) {
      rt.tick();
      const zf::Label h459 = it458.label;
      const zf::S t460 = it458.target;
      const zf::Path hp505 = zf::Path::one(h459);
      zf::S s463;
      {
        zf::Acc acc467(st);
        for (zf::Arcs it464(st, t460); it464.next();) {
          rt.tick();
          const zf::Label h465 = it464.label;
          const zf::S t466 = it464.target;
          const zf::Path hp506 = zf::Path::one(h465);
          const zf::Path p507 = zf::Path::cat(hp505, hp506);
          zf::S s469;
          {
            zf::Acc acc473(st);
            for (zf::Arcs it470(st, t466); it470.next();) {
              rt.tick();
              const zf::Label h471 = it470.label;
              const zf::S t472 = it470.target;
              const zf::Path hp508 = zf::Path::one(h471);
              const zf::Path p509 = zf::Path::cat(p507, hp508);
              zf::S s475;
              {
                zf::Acc acc479(st);
                for (zf::Arcs it476(st, t472); it476.next();) {
                  rt.tick();
                  const zf::Label h477 = it476.label;
                  const zf::S t478 = it476.target;
                  const zf::Path hp510 = zf::Path::one(h477);
                  const zf::Path p511 = zf::Path::cat(p509, hp510);
                  zf::S s481;
                  {
                    zf::Acc acc485(st);
                    for (zf::Arcs it482(st, t478); it482.next();) {
                      rt.tick();
                      const zf::Label h483 = it482.label;
                      const zf::S t484 = it482.target;
                      const zf::Path hp512 = zf::Path::one(h483);
                      const zf::Path p513 = zf::Path::cat(p511, hp512);
                      zf::S s487;
                      {
                        zf::Acc acc491(st);
                        for (zf::Arcs it488(st, t484); it488.next();) {
                          rt.tick();
                          const zf::Label h489 = it488.label;
                          const zf::S t490 = it488.target;
                          const zf::Path hp514 = zf::Path::one(h489);
                          const zf::Path p515 = zf::Path::cat(p513, hp514);
                          zf::S s493;
                          {
                            zf::Acc acc497(st);
                            for (zf::Arcs it494(st, t490); it494.next();) {
                              rt.tick();
                              const zf::Label h495 = it494.label;
                              const zf::S t496 = it494.target;
                              const zf::Path hp516 = zf::Path::one(h495);
                              const zf::Path p517 = zf::Path::cat(p515, hp516);
                              zf::S s499;
                              {
                                zf::Acc acc503(st);
                                for (zf::Arcs it500(st, t496); it500.next();) {
                                  rt.tick();
                                  const zf::Label h501 = it500.label;
                                  const zf::S t502 = it500.target;
                                  const zf::Path hp518 = zf::Path::one(h501);
                                  const zf::Path p519 = zf::Path::cat(p517, hp518);
                                  const zf::Path p520 = zf::Path::cat(a0, p519);
                                  const zf::S s521 = r4(rt, p520, a1, t502, b1);
                                  const zf::S r504 = s521;
                                  acc503.add(r504);
                                }
                                s499 = acc503.done();
                              }
                              const zf::S r498 = s499;
                              acc497.add(r498);
                            }
                            s493 = acc497.done();
                          }
                          const zf::S r492 = s493;
                          acc491.add(r492);
                        }
                        s487 = acc491.done();
                      }
                      const zf::S r486 = s487;
                      acc485.add(r486);
                    }
                    s481 = acc485.done();
                  }
                  const zf::S r480 = s481;
                  acc479.add(r480);
                }
                s475 = acc479.done();
              }
              const zf::S r474 = s475;
              acc473.add(r474);
            }
            s469 = acc473.done();
          }
          const zf::S r468 = s469;
          acc467.add(r468);
        }
        s463 = acc467.done();
      }
      const zf::S r462 = s463;
      acc461.add(r462);
    }
    s456 = acc461.done();
  }
  return zf::mat(st, zf::uni(zf::base(s450), zf::base(s456)));
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1, zf::S b2, zf::S b3) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s522 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s523 = zf::kEmpty;
  if (zf::has_groups(st, s522)) {
    const zf::Path p524 = zf::Path::cat(a0, K2);
    const zf::S s525 = st.unwrap(L1, p524);
    const zf::S s526 = st.unwrap(L2, p524);
    const zf::S s527 = st.unwrap(L3, p524);
    const zf::S s528 = zf::mat(st, zf::single(st, p524));
    const zf::S s529 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(b2), zf::mat(st, zf::union_of({s525, s526, s527}))), zf::wrap(zf::base(s528), a1)), zf::base(b3)));
    const zf::S s530 = st.take(s529, 2, 3u);
    const zf::Path p531 = zf::Path::cat(a1, p524);
    const zf::S s532 = zf::mat(st, zf::single(st, p531));
    const zf::S s533 = zf::has_groups(st, s530) ? s532 : zf::kEmpty;
    const zf::S s534 = st.take(s529, 3, 4u);
    const zf::S s535 = zf::has_groups(st, s534) ? s532 : zf::kEmpty;
    s523 = zf::mat(st, zf::sub(zf::base(s533), zf::base(s535)));
  }
  const zf::S s537 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s536;
  {
    zf::Acc acc541(st);
    for (zf::Arcs it538(st, s537); it538.next();) {
      rt.tick();
      const zf::Label h539 = it538.label;
      const zf::S t540 = it538.target;
      const zf::Path hp585 = zf::Path::one(h539);
      zf::S s543;
      {
        zf::Acc acc547(st);
        for (zf::Arcs it544(st, t540); it544.next();) {
          rt.tick();
          const zf::Label h545 = it544.label;
          const zf::S t546 = it544.target;
          const zf::Path hp586 = zf::Path::one(h545);
          const zf::Path p587 = zf::Path::cat(hp585, hp586);
          zf::S s549;
          {
            zf::Acc acc553(st);
            for (zf::Arcs it550(st, t546); it550.next();) {
              rt.tick();
              const zf::Label h551 = it550.label;
              const zf::S t552 = it550.target;
              const zf::Path hp588 = zf::Path::one(h551);
              const zf::Path p589 = zf::Path::cat(p587, hp588);
              zf::S s555;
              {
                zf::Acc acc559(st);
                for (zf::Arcs it556(st, t552); it556.next();) {
                  rt.tick();
                  const zf::Label h557 = it556.label;
                  const zf::S t558 = it556.target;
                  const zf::Path hp590 = zf::Path::one(h557);
                  const zf::Path p591 = zf::Path::cat(p589, hp590);
                  zf::S s561;
                  {
                    zf::Acc acc565(st);
                    for (zf::Arcs it562(st, t558); it562.next();) {
                      rt.tick();
                      const zf::Label h563 = it562.label;
                      const zf::S t564 = it562.target;
                      const zf::Path hp592 = zf::Path::one(h563);
                      const zf::Path p593 = zf::Path::cat(p591, hp592);
                      zf::S s567;
                      {
                        zf::Acc acc571(st);
                        for (zf::Arcs it568(st, t564); it568.next();) {
                          rt.tick();
                          const zf::Label h569 = it568.label;
                          const zf::S t570 = it568.target;
                          const zf::Path hp594 = zf::Path::one(h569);
                          const zf::Path p595 = zf::Path::cat(p593, hp594);
                          zf::S s573;
                          {
                            zf::Acc acc577(st);
                            for (zf::Arcs it574(st, t570); it574.next();) {
                              rt.tick();
                              const zf::Label h575 = it574.label;
                              const zf::S t576 = it574.target;
                              const zf::Path hp596 = zf::Path::one(h575);
                              const zf::Path p597 = zf::Path::cat(p595, hp596);
                              zf::S s579;
                              {
                                zf::Acc acc583(st);
                                for (zf::Arcs it580(st, t576); it580.next();) {
                                  rt.tick();
                                  const zf::Label h581 = it580.label;
                                  const zf::S t582 = it580.target;
                                  const zf::Path hp598 = zf::Path::one(h581);
                                  const zf::Path p599 = zf::Path::cat(p597, hp598);
                                  const zf::Path p600 = zf::Path::cat(a0, p599);
                                  const zf::S s601 = r5(rt, p600, a1, t582, b1, b2, b3);
                                  const zf::S r584 = s601;
                                  acc583.add(r584);
                                }
                                s579 = acc583.done();
                              }
                              const zf::S r578 = s579;
                              acc577.add(r578);
                            }
                            s573 = acc577.done();
                          }
                          const zf::S r572 = s573;
                          acc571.add(r572);
                        }
                        s567 = acc571.done();
                      }
                      const zf::S r566 = s567;
                      acc565.add(r566);
                    }
                    s561 = acc565.done();
                  }
                  const zf::S r560 = s561;
                  acc559.add(r560);
                }
                s555 = acc559.done();
              }
              const zf::S r554 = s555;
              acc553.add(r554);
            }
            s549 = acc553.done();
          }
          const zf::S r548 = s549;
          acc547.add(r548);
        }
        s543 = acc547.done();
      }
      const zf::S r542 = s543;
      acc541.add(r542);
    }
    s536 = acc541.done();
  }
  return zf::mat(st, zf::uni(zf::base(s523), zf::base(s536)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 6);
  L2 = rt.st.lit(L2d, L2e, 7);
  L3 = rt.st.lit(L3d, L3e, 6);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K1);
  const zf::S s2 = r0(rt, K0, s1, M[0], s1);
  const zf::S s3 = r1(rt, K0, s1);
  const zf::S s4 = r2(rt, K0, s3, M[0], s1);
  const zf::S s5 = zf::mat(st, zf::uni(zf::base(s2), zf::base(s4)));
  return zf::mat(st, zf::wrap(zf::base(s5), K1));
}
}

static const zf::Program programs[] = {
  {"1ad1b2a8795807aa5a4a", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
