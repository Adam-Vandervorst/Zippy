// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key ae45560d3829694b0082
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1};
static const zf::Path K1{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 2};
static const zf::Path K2{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 2};
static const zf::Path K3{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2};
static zf::S f169(zf::Rt& rt, zf::S q121, const zf::Path& q129, const zf::Path& q161, zf::S q162, zf::S q164, zf::S q166, zf::S q168);
static zf::S f169(zf::Rt& rt, zf::S q121, const zf::Path& q129, const zf::Path& q161, zf::S q162, zf::S q164, zf::S q166, zf::S q168) {
  zf::Store& st = rt.st;
  zf::S s170;
  {
    zf::Acc acc174(st);
    for (zf::Arcs it171(st, q121); it171.next();) {
      rt.tick();
      const zf::Label h172 = it171.label;
      const zf::S t173 = it171.target;
      const zf::Path hp242 = zf::Path::one(h172);
      const zf::Path p243 = zf::Path::cat(q129, hp242);
      zf::S s176;
      {
        zf::Acc acc180(st);
        for (zf::Arcs it177(st, t173); it177.next();) {
          rt.tick();
          const zf::Label h178 = it177.label;
          const zf::S t179 = it177.target;
          const zf::Path hp244 = zf::Path::one(h178);
          const zf::Path p245 = zf::Path::cat(p243, hp244);
          zf::S s182;
          {
            zf::Acc acc186(st);
            for (zf::Arcs it183(st, t179); it183.next();) {
              rt.tick();
              const zf::Label h184 = it183.label;
              const zf::S t185 = it183.target;
              const zf::Path hp246 = zf::Path::one(h184);
              const zf::Path p247 = zf::Path::cat(p245, hp246);
              zf::S s188;
              {
                zf::Acc acc192(st);
                for (zf::Arcs it189(st, t185); it189.next();) {
                  rt.tick();
                  const zf::Label h190 = it189.label;
                  const zf::S t191 = it189.target;
                  const zf::Path hp248 = zf::Path::one(h190);
                  const zf::Path p249 = zf::Path::cat(p247, hp248);
                  const zf::Path p250 = zf::Path::cat(q161, p249);
                  zf::S s194;
                  {
                    zf::Acc acc198(st);
                    for (zf::Arcs it195(st, t191); it195.next();) {
                      rt.tick();
                      const zf::Label h196 = it195.label;
                      const zf::S t197 = it195.target;
                      const zf::Path hp251 = zf::Path::one(h196);
                      zf::S s200;
                      {
                        zf::Acc acc204(st);
                        for (zf::Arcs it201(st, t197); it201.next();) {
                          rt.tick();
                          const zf::Label h202 = it201.label;
                          const zf::S t203 = it201.target;
                          const zf::Path hp252 = zf::Path::one(h202);
                          const zf::Path p253 = zf::Path::cat(hp251, hp252);
                          zf::S s206;
                          {
                            zf::Acc acc210(st);
                            for (zf::Arcs it207(st, t203); it207.next();) {
                              rt.tick();
                              const zf::Label h208 = it207.label;
                              const zf::S t209 = it207.target;
                              const zf::Path hp254 = zf::Path::one(h208);
                              const zf::Path p255 = zf::Path::cat(p253, hp254);
                              zf::S s212;
                              {
                                zf::Acc acc216(st);
                                for (zf::Arcs it213(st, t209); it213.next();) {
                                  rt.tick();
                                  const zf::Label h214 = it213.label;
                                  const zf::S t215 = it213.target;
                                  const zf::Path hp256 = zf::Path::one(h214);
                                  const zf::Path p257 = zf::Path::cat(p255, hp256);
                                  zf::S s218;
                                  {
                                    zf::Acc acc222(st);
                                    for (zf::Arcs it219(st, t215); it219.next();) {
                                      rt.tick();
                                      const zf::Label h220 = it219.label;
                                      const zf::S t221 = it219.target;
                                      const zf::Path hp258 = zf::Path::one(h220);
                                      const zf::Path p259 = zf::Path::cat(p257, hp258);
                                      zf::S s224;
                                      {
                                        zf::Acc acc228(st);
                                        for (zf::Arcs it225(st, t221); it225.next();) {
                                          rt.tick();
                                          const zf::Label h226 = it225.label;
                                          const zf::S t227 = it225.target;
                                          const zf::Path hp260 = zf::Path::one(h226);
                                          const zf::Path p261 = zf::Path::cat(p259, hp260);
                                          zf::S s230;
                                          {
                                            zf::Acc acc234(st);
                                            for (zf::Arcs it231(st, t227); it231.next();) {
                                              rt.tick();
                                              const zf::Label h232 = it231.label;
                                              const zf::S t233 = it231.target;
                                              const zf::Path hp262 = zf::Path::one(h232);
                                              const zf::Path p263 = zf::Path::cat(p261, hp262);
                                              zf::S s236;
                                              {
                                                zf::Acc acc240(st);
                                                for (zf::Arcs it237(st, t233); it237.next();) {
                                                rt.tick();
                                                const zf::Label h238 = it237.label;
                                                const zf::S t239 = it237.target;
                                                const zf::Path hp264 = zf::Path::one(h238);
                                                const zf::Path p265 = zf::Path::cat(p263, hp264);
                                                const zf::Path p266 = zf::Path::cat(p250, p265);
                                                const zf::Path p267 = zf::Path::cat(K0, p266);
                                                const zf::S s268 = st.unwrap(q162, p267);
                                                const zf::S s269 = zf::mat(st, zf::inter(zf::sub(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q166), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q164), zf::base(s268))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))), zf::base(s268)), zf::base(q168)));
                                                const zf::S r241 = zf::mat(st, zf::wrap(zf::base(s269), p266));
                                                acc240.add(r241);
                                                }
                                                s236 = acc240.done();
                                              }
                                              const zf::S r235 = s236;
                                              acc234.add(r235);
                                            }
                                            s230 = acc234.done();
                                          }
                                          const zf::S r229 = s230;
                                          acc228.add(r229);
                                        }
                                        s224 = acc228.done();
                                      }
                                      const zf::S r223 = s224;
                                      acc222.add(r223);
                                    }
                                    s218 = acc222.done();
                                  }
                                  const zf::S r217 = s218;
                                  acc216.add(r217);
                                }
                                s212 = acc216.done();
                              }
                              const zf::S r211 = s212;
                              acc210.add(r211);
                            }
                            s206 = acc210.done();
                          }
                          const zf::S r205 = s206;
                          acc204.add(r205);
                        }
                        s200 = acc204.done();
                      }
                      const zf::S r199 = s200;
                      acc198.add(r199);
                    }
                    s194 = acc198.done();
                  }
                  const zf::S r193 = s194;
                  acc192.add(r193);
                }
                s188 = acc192.done();
              }
              const zf::S r187 = s188;
              acc186.add(r187);
            }
            s182 = acc186.done();
          }
          const zf::S r181 = s182;
          acc180.add(r181);
        }
        s176 = acc180.done();
      }
      const zf::S r175 = s176;
      acc174.add(r175);
    }
    s170 = acc174.done();
  }
  return s170;
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s163 = st.unwrap(M[1], K0);
  const zf::S s165 = st.unwrap(M[1], K1);
  const zf::S s167 = st.unwrap(M[1], K2);
  zf::S s1;
  {
    zf::Acc acc5(st);
    for (zf::Arcs it2(st, M[0]); it2.next();) {
      rt.tick();
      const zf::Label h3 = it2.label;
      const zf::S t4 = it2.target;
      const zf::Path hp130 = zf::Path::one(h3);
      zf::S s7;
      {
        zf::Acc acc11(st);
        for (zf::Arcs it8(st, t4); it8.next();) {
          rt.tick();
          const zf::Label h9 = it8.label;
          const zf::S t10 = it8.target;
          const zf::Path hp131 = zf::Path::one(h9);
          const zf::Path p132 = zf::Path::cat(hp130, hp131);
          zf::S s13;
          {
            zf::Acc acc17(st);
            for (zf::Arcs it14(st, t10); it14.next();) {
              rt.tick();
              const zf::Label h15 = it14.label;
              const zf::S t16 = it14.target;
              const zf::Path hp133 = zf::Path::one(h15);
              const zf::Path p134 = zf::Path::cat(p132, hp133);
              zf::S s19;
              {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t16); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  const zf::Path hp135 = zf::Path::one(h21);
                  const zf::Path p136 = zf::Path::cat(p134, hp135);
                  zf::S s25;
                  {
                    zf::Acc acc29(st);
                    for (zf::Arcs it26(st, t22); it26.next();) {
                      rt.tick();
                      const zf::Label h27 = it26.label;
                      const zf::S t28 = it26.target;
                      const zf::Path hp137 = zf::Path::one(h27);
                      const zf::Path p138 = zf::Path::cat(p136, hp137);
                      zf::S s31;
                      {
                        zf::Acc acc35(st);
                        for (zf::Arcs it32(st, t28); it32.next();) {
                          rt.tick();
                          const zf::Label h33 = it32.label;
                          const zf::S t34 = it32.target;
                          const zf::Path hp139 = zf::Path::one(h33);
                          const zf::Path p140 = zf::Path::cat(p138, hp139);
                          zf::S s37;
                          {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t34); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              const zf::Path hp141 = zf::Path::one(h39);
                              const zf::Path p142 = zf::Path::cat(p140, hp141);
                              zf::S s43;
                              {
                                zf::Acc acc47(st);
                                for (zf::Arcs it44(st, t40); it44.next();) {
                                  rt.tick();
                                  const zf::Label h45 = it44.label;
                                  const zf::S t46 = it44.target;
                                  const zf::Path hp143 = zf::Path::one(h45);
                                  const zf::Path p144 = zf::Path::cat(p142, hp143);
                                  zf::S s49;
                                  {
                                    zf::Acc acc53(st);
                                    for (zf::Arcs it50(st, t46); it50.next();) {
                                      rt.tick();
                                      const zf::Label h51 = it50.label;
                                      const zf::S t52 = it50.target;
                                      const zf::Path hp145 = zf::Path::one(h51);
                                      zf::S s55;
                                      {
                                        zf::Acc acc59(st);
                                        for (zf::Arcs it56(st, t52); it56.next();) {
                                          rt.tick();
                                          const zf::Label h57 = it56.label;
                                          const zf::S t58 = it56.target;
                                          const zf::Path hp146 = zf::Path::one(h57);
                                          const zf::Path p147 = zf::Path::cat(hp145, hp146);
                                          zf::S s61;
                                          {
                                            zf::Acc acc65(st);
                                            for (zf::Arcs it62(st, t58); it62.next();) {
                                              rt.tick();
                                              const zf::Label h63 = it62.label;
                                              const zf::S t64 = it62.target;
                                              const zf::Path hp148 = zf::Path::one(h63);
                                              const zf::Path p149 = zf::Path::cat(p147, hp148);
                                              zf::S s67;
                                              {
                                                zf::Acc acc71(st);
                                                for (zf::Arcs it68(st, t64); it68.next();) {
                                                rt.tick();
                                                const zf::Label h69 = it68.label;
                                                const zf::S t70 = it68.target;
                                                const zf::Path hp150 = zf::Path::one(h69);
                                                const zf::Path p151 = zf::Path::cat(p149, hp150);
                                                zf::S s73;
                                                {
                                                zf::Acc acc77(st);
                                                for (zf::Arcs it74(st, t70); it74.next();) {
                                                rt.tick();
                                                const zf::Label h75 = it74.label;
                                                const zf::S t76 = it74.target;
                                                const zf::Path hp152 = zf::Path::one(h75);
                                                const zf::Path p153 = zf::Path::cat(p151, hp152);
                                                zf::S s79;
                                                {
                                                zf::Acc acc83(st);
                                                for (zf::Arcs it80(st, t76); it80.next();) {
                                                rt.tick();
                                                const zf::Label h81 = it80.label;
                                                const zf::S t82 = it80.target;
                                                const zf::Path hp154 = zf::Path::one(h81);
                                                const zf::Path p155 = zf::Path::cat(p153, hp154);
                                                zf::S s85;
                                                {
                                                zf::Acc acc89(st);
                                                for (zf::Arcs it86(st, t82); it86.next();) {
                                                rt.tick();
                                                const zf::Label h87 = it86.label;
                                                const zf::S t88 = it86.target;
                                                const zf::Path hp156 = zf::Path::one(h87);
                                                const zf::Path p157 = zf::Path::cat(p155, hp156);
                                                zf::S s91;
                                                {
                                                zf::Acc acc95(st);
                                                for (zf::Arcs it92(st, t88); it92.next();) {
                                                rt.tick();
                                                const zf::Label h93 = it92.label;
                                                const zf::S t94 = it92.target;
                                                const zf::Path hp158 = zf::Path::one(h93);
                                                const zf::Path p159 = zf::Path::cat(p157, hp158);
                                                const zf::Path p160 = zf::Path::cat(p144, p159);
                                                zf::S s97;
                                                {
                                                zf::Acc acc101(st);
                                                for (zf::Arcs it98(st, t94); it98.next();) {
                                                rt.tick();
                                                const zf::Label h99 = it98.label;
                                                const zf::S t100 = it98.target;
                                                const zf::Path hp122 = zf::Path::one(h99);
                                                zf::S s103;
                                                {
                                                zf::Acc acc107(st);
                                                for (zf::Arcs it104(st, t100); it104.next();) {
                                                rt.tick();
                                                const zf::Label h105 = it104.label;
                                                const zf::S t106 = it104.target;
                                                const zf::Path hp123 = zf::Path::one(h105);
                                                const zf::Path p124 = zf::Path::cat(hp122, hp123);
                                                zf::S s109;
                                                {
                                                zf::Acc acc113(st);
                                                for (zf::Arcs it110(st, t106); it110.next();) {
                                                rt.tick();
                                                const zf::Label h111 = it110.label;
                                                const zf::S t112 = it110.target;
                                                const zf::Path hp125 = zf::Path::one(h111);
                                                const zf::Path p126 = zf::Path::cat(p124, hp125);
                                                zf::S s115;
                                                {
                                                zf::Acc acc119(st);
                                                for (zf::Arcs it116(st, t112); it116.next();) {
                                                rt.tick();
                                                const zf::Label h117 = it116.label;
                                                const zf::S t118 = it116.target;
                                                const zf::Path hp127 = zf::Path::one(h117);
                                                const zf::Path p128 = zf::Path::cat(p126, hp127);
                                                const zf::S s270 = f169(rt, t118, p128, p160, M[1], s163, s165, s167);
                                                const zf::S r120 = s270;
                                                acc119.add(r120);
                                                }
                                                s115 = acc119.done();
                                                }
                                                const zf::S r114 = s115;
                                                acc113.add(r114);
                                                }
                                                s109 = acc113.done();
                                                }
                                                const zf::S r108 = s109;
                                                acc107.add(r108);
                                                }
                                                s103 = acc107.done();
                                                }
                                                const zf::S r102 = s103;
                                                acc101.add(r102);
                                                }
                                                s97 = acc101.done();
                                                }
                                                const zf::S r96 = s97;
                                                acc95.add(r96);
                                                }
                                                s91 = acc95.done();
                                                }
                                                const zf::S r90 = s91;
                                                acc89.add(r90);
                                                }
                                                s85 = acc89.done();
                                                }
                                                const zf::S r84 = s85;
                                                acc83.add(r84);
                                                }
                                                s79 = acc83.done();
                                                }
                                                const zf::S r78 = s79;
                                                acc77.add(r78);
                                                }
                                                s73 = acc77.done();
                                                }
                                                const zf::S r72 = s73;
                                                acc71.add(r72);
                                                }
                                                s67 = acc71.done();
                                              }
                                              const zf::S r66 = s67;
                                              acc65.add(r66);
                                            }
                                            s61 = acc65.done();
                                          }
                                          const zf::S r60 = s61;
                                          acc59.add(r60);
                                        }
                                        s55 = acc59.done();
                                      }
                                      const zf::S r54 = s55;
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
        s7 = acc11.done();
      }
      const zf::S r6 = s7;
      acc5.add(r6);
    }
    s1 = acc5.done();
  }
  return zf::mat(st, zf::wrap(zf::base(s1), K3));
}
}

static const zf::Program programs[] = {
  {"ae45560d3829694b0082", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
