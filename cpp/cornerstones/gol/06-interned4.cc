// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 8911a53a40d5a2e72efb
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 8};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1, 1, 3, 1, 1, 1, 5, 1, 1, 1, 4, 1, 1, 1, 6, 1, 1, 1, 5, 1, 1, 1, 7, 1, 1, 1, 6};
static const uint32_t L0e[] = {8, 16, 24, 32, 40, 48};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 3, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 7, 1, 1, 1, 7};
static const uint32_t L1e[] = {8, 16, 24, 32, 40, 48, 56};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {1, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 4, 1, 1, 1, 4, 1, 1, 1, 5, 1, 1, 1, 5, 1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 7};
static const uint32_t L2e[] = {8, 16, 24, 32, 40, 48};
static zf::S L2 = zf::kEmpty;
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 6);
  L1 = rt.st.lit(L1d, L1e, 7);
  L2 = rt.st.lit(L2d, L2e, 6);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K0);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp50 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp51 = zf::Path::one(h10);
          const zf::Path p52 = zf::Path::cat(hp50, hp51);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp53 = zf::Path::one(h16);
              const zf::Path p54 = zf::Path::cat(p52, hp53);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp55 = zf::Path::one(h22);
                  const zf::Path p56 = zf::Path::cat(p54, hp55);
                  const zf::S s57 = st.unwrap(L0, p56);
                  const zf::S s58 = st.unwrap(L1, p56);
                  const zf::S s59 = st.unwrap(L2, p56);
                  const zf::S s60 = zf::mat(st, zf::union_of({s57, s58, s59}));
                  zf::S s26;
                  {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp61 = zf::Path::one(h28);
                      zf::S s32;
                      {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp62 = zf::Path::one(h34);
                          const zf::Path p63 = zf::Path::cat(hp61, hp62);
                          zf::S s38;
                          {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp64 = zf::Path::one(h40);
                              const zf::Path p65 = zf::Path::cat(p63, hp64);
                              zf::S s44;
                              {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp66 = zf::Path::one(h46);
                                  const zf::Path p67 = zf::Path::cat(p65, hp66);
                                  const zf::S s68 = st.unwrap(L0, p67);
                                  const zf::S s69 = st.unwrap(L1, p67);
                                  const zf::S s70 = st.unwrap(L2, p67);
                                  const zf::S s71 = zf::mat(st, zf::single(st, p67));
                                  const zf::S s72 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(s60), zf::mat(st, zf::union_of({s68, s69, s70}))), zf::wrap(zf::base(s71), p56)), zf::base(s2)));
                                  const zf::S s73 = st.take(s72, 1, 2u);
                                  const zf::Path p74 = zf::Path::cat(p56, p67);
                                  const zf::S s75 = zf::mat(st, zf::single(st, p74));
                                  const zf::S s76 = zf::has_groups(st, s73) ? s75 : zf::kEmpty;
                                  const zf::S s77 = st.take(s72, 2, 3u);
                                  const zf::S s78 = zf::has_groups(st, s77) ? s75 : zf::kEmpty;
                                  const zf::S r49 = zf::mat(st, zf::sub(zf::base(s76), zf::base(s78)));
                                  acc48.add(r49);
                                }
                                s44 = acc48.done();
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s80;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s2); it81.next();) {
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      const zf::Path hp128 = zf::Path::one(h82);
      zf::S s86;
      {
        zf::Acc acc90(st);
        for (zf::Arcs it87(st, t83); it87.next();) {
          rt.tick();
          const zf::Label h88 = it87.label;
          const zf::S t89 = it87.target;
          const zf::Path hp129 = zf::Path::one(h88);
          const zf::Path p130 = zf::Path::cat(hp128, hp129);
          zf::S s92;
          {
            zf::Acc acc96(st);
            for (zf::Arcs it93(st, t89); it93.next();) {
              rt.tick();
              const zf::Label h94 = it93.label;
              const zf::S t95 = it93.target;
              const zf::Path hp131 = zf::Path::one(h94);
              const zf::Path p132 = zf::Path::cat(p130, hp131);
              zf::S s98;
              {
                zf::Acc acc102(st);
                for (zf::Arcs it99(st, t95); it99.next();) {
                  rt.tick();
                  const zf::Label h100 = it99.label;
                  const zf::S t101 = it99.target;
                  const zf::Path hp133 = zf::Path::one(h100);
                  const zf::Path p134 = zf::Path::cat(p132, hp133);
                  const zf::S s135 = st.unwrap(L0, p134);
                  const zf::S s136 = st.unwrap(L1, p134);
                  const zf::S s137 = st.unwrap(L2, p134);
                  const zf::S s138 = zf::mat(st, zf::union_of({s135, s136, s137}));
                  zf::S s104;
                  {
                    zf::Acc acc108(st);
                    for (zf::Arcs it105(st, t101); it105.next();) {
                      rt.tick();
                      const zf::Label h106 = it105.label;
                      const zf::S t107 = it105.target;
                      const zf::Path hp139 = zf::Path::one(h106);
                      zf::S s110;
                      {
                        zf::Acc acc114(st);
                        for (zf::Arcs it111(st, t107); it111.next();) {
                          rt.tick();
                          const zf::Label h112 = it111.label;
                          const zf::S t113 = it111.target;
                          const zf::Path hp140 = zf::Path::one(h112);
                          const zf::Path p141 = zf::Path::cat(hp139, hp140);
                          zf::S s116;
                          {
                            zf::Acc acc120(st);
                            for (zf::Arcs it117(st, t113); it117.next();) {
                              rt.tick();
                              const zf::Label h118 = it117.label;
                              const zf::S t119 = it117.target;
                              const zf::Path hp142 = zf::Path::one(h118);
                              const zf::Path p143 = zf::Path::cat(p141, hp142);
                              zf::S s122;
                              {
                                zf::Acc acc126(st);
                                for (zf::Arcs it123(st, t119); it123.next();) {
                                  rt.tick();
                                  const zf::Label h124 = it123.label;
                                  const zf::S t125 = it123.target;
                                  const zf::Path hp144 = zf::Path::one(h124);
                                  const zf::Path p145 = zf::Path::cat(p143, hp144);
                                  const zf::S s146 = st.unwrap(L0, p145);
                                  const zf::S s147 = st.unwrap(L1, p145);
                                  const zf::S s148 = st.unwrap(L2, p145);
                                  const zf::S s149 = zf::mat(st, zf::single(st, p145));
                                  const zf::S r127 = zf::mat(st, zf::sub(zf::cat(zf::base(s138), zf::mat(st, zf::union_of({s146, s147, s148}))), zf::wrap(zf::base(s149), p134)));
                                  acc126.add(r127);
                                }
                                s122 = acc126.done();
                              }
                              const zf::S r121 = s122;
                              acc120.add(r121);
                            }
                            s116 = acc120.done();
                          }
                          const zf::S r115 = s116;
                          acc114.add(r115);
                        }
                        s110 = acc114.done();
                      }
                      const zf::S r109 = s110;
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
  zf::S s79;
  {
    zf::Acc acc153(st);
    for (zf::Arcs it150(st, s80); it150.next();) {
      rt.tick();
      const zf::Label h151 = it150.label;
      const zf::S t152 = it150.target;
      const zf::Path hp197 = zf::Path::one(h151);
      zf::S s155;
      {
        zf::Acc acc159(st);
        for (zf::Arcs it156(st, t152); it156.next();) {
          rt.tick();
          const zf::Label h157 = it156.label;
          const zf::S t158 = it156.target;
          const zf::Path hp198 = zf::Path::one(h157);
          const zf::Path p199 = zf::Path::cat(hp197, hp198);
          zf::S s161;
          {
            zf::Acc acc165(st);
            for (zf::Arcs it162(st, t158); it162.next();) {
              rt.tick();
              const zf::Label h163 = it162.label;
              const zf::S t164 = it162.target;
              const zf::Path hp200 = zf::Path::one(h163);
              const zf::Path p201 = zf::Path::cat(p199, hp200);
              zf::S s167;
              {
                zf::Acc acc171(st);
                for (zf::Arcs it168(st, t164); it168.next();) {
                  rt.tick();
                  const zf::Label h169 = it168.label;
                  const zf::S t170 = it168.target;
                  const zf::Path hp202 = zf::Path::one(h169);
                  const zf::Path p203 = zf::Path::cat(p201, hp202);
                  const zf::S s204 = st.unwrap(L0, p203);
                  const zf::S s205 = st.unwrap(L1, p203);
                  const zf::S s206 = st.unwrap(L2, p203);
                  const zf::S s207 = zf::mat(st, zf::union_of({s204, s205, s206}));
                  zf::S s173;
                  {
                    zf::Acc acc177(st);
                    for (zf::Arcs it174(st, t170); it174.next();) {
                      rt.tick();
                      const zf::Label h175 = it174.label;
                      const zf::S t176 = it174.target;
                      const zf::Path hp208 = zf::Path::one(h175);
                      zf::S s179;
                      {
                        zf::Acc acc183(st);
                        for (zf::Arcs it180(st, t176); it180.next();) {
                          rt.tick();
                          const zf::Label h181 = it180.label;
                          const zf::S t182 = it180.target;
                          const zf::Path hp209 = zf::Path::one(h181);
                          const zf::Path p210 = zf::Path::cat(hp208, hp209);
                          zf::S s185;
                          {
                            zf::Acc acc189(st);
                            for (zf::Arcs it186(st, t182); it186.next();) {
                              rt.tick();
                              const zf::Label h187 = it186.label;
                              const zf::S t188 = it186.target;
                              const zf::Path hp211 = zf::Path::one(h187);
                              const zf::Path p212 = zf::Path::cat(p210, hp211);
                              zf::S s191;
                              {
                                zf::Acc acc195(st);
                                for (zf::Arcs it192(st, t188); it192.next();) {
                                  rt.tick();
                                  const zf::Label h193 = it192.label;
                                  const zf::S t194 = it192.target;
                                  const zf::Path hp213 = zf::Path::one(h193);
                                  const zf::Path p214 = zf::Path::cat(p212, hp213);
                                  const zf::S s215 = st.unwrap(L0, p214);
                                  const zf::S s216 = st.unwrap(L1, p214);
                                  const zf::S s217 = st.unwrap(L2, p214);
                                  const zf::S s218 = zf::mat(st, zf::single(st, p214));
                                  const zf::S s219 = zf::mat(st, zf::inter(zf::sub(zf::cat(zf::base(s207), zf::mat(st, zf::union_of({s215, s216, s217}))), zf::wrap(zf::base(s218), p203)), zf::base(s2)));
                                  const zf::S s220 = st.take(s219, 2, 3u);
                                  const zf::Path p221 = zf::Path::cat(p203, p214);
                                  const zf::S s222 = zf::mat(st, zf::single(st, p221));
                                  const zf::S s223 = zf::has_groups(st, s220) ? s222 : zf::kEmpty;
                                  const zf::S s224 = st.take(s219, 3, 4u);
                                  const zf::S s225 = zf::has_groups(st, s224) ? s222 : zf::kEmpty;
                                  const zf::S r196 = zf::mat(st, zf::sub(zf::base(s223), zf::base(s225)));
                                  acc195.add(r196);
                                }
                                s191 = acc195.done();
                              }
                              const zf::S r190 = s191;
                              acc189.add(r190);
                            }
                            s185 = acc189.done();
                          }
                          const zf::S r184 = s185;
                          acc183.add(r184);
                        }
                        s179 = acc183.done();
                      }
                      const zf::S r178 = s179;
                      acc177.add(r178);
                    }
                    s173 = acc177.done();
                  }
                  const zf::S r172 = s173;
                  acc171.add(r172);
                }
                s167 = acc171.done();
              }
              const zf::S r166 = s167;
              acc165.add(r166);
            }
            s161 = acc165.done();
          }
          const zf::S r160 = s161;
          acc159.add(r160);
        }
        s155 = acc159.done();
      }
      const zf::S r154 = s155;
      acc153.add(r154);
    }
    s79 = acc153.done();
  }
  const zf::S s226 = zf::mat(st, zf::uni(zf::base(s1), zf::base(s79)));
  return zf::mat(st, zf::wrap(zf::base(s226), K0));
}
}

static const zf::Program programs[] = {
  {"8911a53a40d5a2e72efb", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
