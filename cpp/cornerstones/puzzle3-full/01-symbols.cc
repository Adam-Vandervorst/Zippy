// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 63a393dbb39063c972e9
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 01-symbols.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{8};
static const zf::Path K1{6};
static const zf::Path K2{7};
static const zf::Path K3{5};
static const zf::Label L0d[] = {5, 1, 2, 3};
static const uint32_t L0e[] = {4};
static zf::S L0 = zf::kEmpty;
static const zf::Label L1d[] = {5};
static const uint32_t L1e[] = {1};
static zf::S L1 = zf::kEmpty;
static const zf::Label L2d[] = {5, 4};
static const uint32_t L2e[] = {2};
static zf::S L2 = zf::kEmpty;
static const zf::Label L3d[] = {6};
static const uint32_t L3e[] = {1};
static zf::S L3 = zf::kEmpty;
static const zf::Label L4d[] = {6, 4};
static const uint32_t L4e[] = {2};
static zf::S L4 = zf::kEmpty;
static const zf::Label L5d[] = {7};
static const uint32_t L5e[] = {1};
static zf::S L5 = zf::kEmpty;
static const zf::Label L6d[] = {7, 4};
static const uint32_t L6e[] = {2};
static zf::S L6 = zf::kEmpty;
static const zf::Label L7d[] = {8};
static const uint32_t L7e[] = {1};
static zf::S L7 = zf::kEmpty;
static const zf::Label L8d[] = {8, 4};
static const uint32_t L8e[] = {2};
static zf::S L8 = zf::kEmpty;
static const zf::Label L9d[] = {5, 6, 5, 6, 5, 6, 6, 5, 5, 7, 5, 7, 5, 7, 7, 5, 6, 5, 5, 6, 6, 5, 6, 5, 6, 8, 6, 8, 6, 8, 8, 6, 7, 5, 5, 7, 7, 5, 7, 5, 7, 8, 7, 8, 7, 8, 8, 7, 8, 6, 6, 8, 8, 6, 8, 6, 8, 7, 7, 8, 8, 7, 8, 7};
static const uint32_t L9e[] = {4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64};
static zf::S L9 = zf::kEmpty;
static const zf::Label L10d[] = {5, 5, 6, 6, 7, 7, 8, 8};
static const uint32_t L10e[] = {2, 4, 6, 8};
static zf::S L10 = zf::kEmpty;
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
  L1 = rt.st.lit(L1d, L1e, 1);
  L2 = rt.st.lit(L2d, L2e, 1);
  L3 = rt.st.lit(L3d, L3e, 1);
  L4 = rt.st.lit(L4d, L4e, 1);
  L5 = rt.st.lit(L5d, L5e, 1);
  L6 = rt.st.lit(L6d, L6e, 1);
  L7 = rt.st.lit(L7d, L7e, 1);
  L8 = rt.st.lit(L8d, L8e, 1);
  L9 = rt.st.lit(L9d, L9e, 16);
  L10 = rt.st.lit(L10d, L10e, 4);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  zf::S s154;
  {
    zf::Acc acc158(st);
    for (zf::Arcs it155(st, L9); it155.next();) {
      rt.tick();
      const zf::Label h156 = it155.label;
      const zf::S t157 = it155.target;
      const zf::Path hp168 = zf::Path::one(h156);
      zf::S s160;
      {
        zf::Acc acc164(st);
        for (zf::Arcs it161(st, t157); it161.next();) {
          rt.tick();
          const zf::Label h162 = it161.label;
          const zf::S t163 = it161.target;
          const zf::S s166 = st.heads(t163);
          const zf::S s167 = zf::mat(st, zf::uni(zf::raf(st, zf::base(L10), zf::base(s166)), zf::base(t163)));
          const zf::Path hp169 = zf::Path::one(h162);
          const zf::Path p170 = zf::Path::cat(hp168, hp169);
          const zf::S r165 = zf::mat(st, zf::wrap(zf::base(s167), p170));
          acc164.add(r165);
        }
        s160 = acc164.done();
      }
      const zf::S r159 = s160;
      acc158.add(r159);
    }
    s154 = acc158.done();
  }
  zf::S s1;
  {
    zf::S cur2 = L0;
    zf::S delta3 = L0;
    for (;;) {
      rt.tick();
      zf::S s5;
      {
        zf::Acc acc9(st);
        for (zf::Arcs it6(st, delta3); it6.next();) {
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          const zf::Path hp31 = zf::Path::one(h7);
          const zf::S s32 = zf::mat(st, zf::single(st, hp31));
          const zf::S s33 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s32), zf::base(L1))));
          const zf::S s66 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s32), zf::base(L3))));
          const zf::S s93 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s32), zf::base(L5))));
          const zf::S s120 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s32), zf::base(L7))));
          const zf::S s171 = st.unwrap(s154, hp31);
          zf::S s11;
          {
            zf::Acc acc15(st);
            for (zf::Arcs it12(st, t8); it12.next();) {
              rt.tick();
              const zf::Label h13 = it12.label;
              const zf::S t14 = it12.target;
              const zf::Path hp35 = zf::Path::one(h13);
              zf::S s17;
              {
                zf::Acc acc21(st);
                for (zf::Arcs it18(st, t14); it18.next();) {
                  rt.tick();
                  const zf::Label h19 = it18.label;
                  const zf::S t20 = it18.target;
                  const zf::Path hp36 = zf::Path::one(h19);
                  const zf::Path p37 = zf::Path::cat(hp35, hp36);
                  zf::S s23;
                  {
                    zf::Acc acc27(st);
                    for (zf::Arcs it24(st, t20); it24.next();) {
                      rt.tick();
                      const zf::Label h25 = it24.label;
                      const zf::S t26 = it24.target;
                      const zf::Path hp38 = zf::Path::one(h25);
                      const zf::Path p39 = zf::Path::cat(p37, hp38);
                      const zf::S s40 = zf::mat(st, zf::single(st, p39));
                      zf::S s34;
                      {
                        zf::Acc acc44(st);
                        for (zf::Arcs it41(st, s40); it41.next();) {
                          rt.tick();
                          const zf::Label h42 = it41.label;
                          const zf::S t43 = it41.target;
                          const zf::Path hp61 = zf::Path::one(h42);
                          const zf::Path p62 = zf::Path::cat(K1, hp61);
                          const zf::S s63 = zf::mat(st, zf::uni(zf::base(L2), zf::single(st, p62)));
                          zf::S s46;
                          {
                            zf::Acc acc50(st);
                            for (zf::Arcs it47(st, t43); it47.next();) {
                              rt.tick();
                              const zf::Label h48 = it47.label;
                              const zf::S t49 = it47.target;
                              zf::S s52;
                              {
                                zf::Acc acc56(st);
                                for (zf::Arcs it53(st, t49); it53.next();) {
                                  rt.tick();
                                  const zf::Label h54 = it53.label;
                                  const zf::S t55 = it53.target;
                                  const zf::Path hp58 = zf::Path::one(h54);
                                  const zf::Path p59 = zf::Path::cat(K0, hp58);
                                  const zf::S r57 = zf::mat(st, zf::single(st, p59));
                                  acc56.add(r57);
                                }
                                s52 = acc56.done();
                              }
                              const zf::Path hp64 = zf::Path::one(h48);
                              zf::S s60 = zf::kEmpty;
                              if (zf::has_groups(st, t49)) {
                                const zf::Path p65 = zf::Path::cat(K2, hp64);
                                s60 = zf::mat(st, zf::uni(zf::base(s63), zf::single(st, p65)));
                              }
                              const zf::S r51 = zf::mat(st, zf::uni(zf::base(s52), zf::base(s60)));
                              acc50.add(r51);
                            }
                            s46 = acc50.done();
                          }
                          const zf::S r45 = s46;
                          acc44.add(r45);
                        }
                        s34 = acc44.done();
                      }
                      zf::S s67;
                      {
                        zf::Acc acc71(st);
                        for (zf::Arcs it68(st, s40); it68.next();) {
                          rt.tick();
                          const zf::Label h69 = it68.label;
                          const zf::S t70 = it68.target;
                          const zf::Path hp88 = zf::Path::one(h69);
                          const zf::Path p89 = zf::Path::cat(K3, hp88);
                          const zf::S s90 = zf::mat(st, zf::uni(zf::base(L4), zf::single(st, p89)));
                          zf::S s73;
                          {
                            zf::Acc acc77(st);
                            for (zf::Arcs it74(st, t70); it74.next();) {
                              rt.tick();
                              const zf::Label h75 = it74.label;
                              const zf::S t76 = it74.target;
                              zf::S s79;
                              {
                                zf::Acc acc83(st);
                                for (zf::Arcs it80(st, t76); it80.next();) {
                                  rt.tick();
                                  const zf::Label h81 = it80.label;
                                  const zf::S t82 = it80.target;
                                  const zf::Path hp85 = zf::Path::one(h81);
                                  const zf::Path p86 = zf::Path::cat(K0, hp85);
                                  const zf::S r84 = zf::mat(st, zf::single(st, p86));
                                  acc83.add(r84);
                                }
                                s79 = acc83.done();
                              }
                              const zf::Path hp91 = zf::Path::one(h75);
                              zf::S s87 = zf::kEmpty;
                              if (zf::has_groups(st, t76)) {
                                const zf::Path p92 = zf::Path::cat(K2, hp91);
                                s87 = zf::mat(st, zf::uni(zf::base(s90), zf::single(st, p92)));
                              }
                              const zf::S r78 = zf::mat(st, zf::uni(zf::base(s79), zf::base(s87)));
                              acc77.add(r78);
                            }
                            s73 = acc77.done();
                          }
                          const zf::S r72 = s73;
                          acc71.add(r72);
                        }
                        s67 = acc71.done();
                      }
                      zf::S s94;
                      {
                        zf::Acc acc98(st);
                        for (zf::Arcs it95(st, s40); it95.next();) {
                          rt.tick();
                          const zf::Label h96 = it95.label;
                          const zf::S t97 = it95.target;
                          const zf::Path hp115 = zf::Path::one(h96);
                          const zf::Path p116 = zf::Path::cat(K3, hp115);
                          const zf::S s117 = zf::mat(st, zf::uni(zf::base(L6), zf::single(st, p116)));
                          zf::S s100;
                          {
                            zf::Acc acc104(st);
                            for (zf::Arcs it101(st, t97); it101.next();) {
                              rt.tick();
                              const zf::Label h102 = it101.label;
                              const zf::S t103 = it101.target;
                              zf::S s106;
                              {
                                zf::Acc acc110(st);
                                for (zf::Arcs it107(st, t103); it107.next();) {
                                  rt.tick();
                                  const zf::Label h108 = it107.label;
                                  const zf::S t109 = it107.target;
                                  const zf::Path hp112 = zf::Path::one(h108);
                                  const zf::Path p113 = zf::Path::cat(K0, hp112);
                                  const zf::S r111 = zf::mat(st, zf::single(st, p113));
                                  acc110.add(r111);
                                }
                                s106 = acc110.done();
                              }
                              const zf::Path hp118 = zf::Path::one(h102);
                              zf::S s114 = zf::kEmpty;
                              if (zf::has_groups(st, t103)) {
                                const zf::Path p119 = zf::Path::cat(K1, hp118);
                                s114 = zf::mat(st, zf::uni(zf::base(s117), zf::single(st, p119)));
                              }
                              const zf::S r105 = zf::mat(st, zf::uni(zf::base(s106), zf::base(s114)));
                              acc104.add(r105);
                            }
                            s100 = acc104.done();
                          }
                          const zf::S r99 = s100;
                          acc98.add(r99);
                        }
                        s94 = acc98.done();
                      }
                      zf::S s121;
                      {
                        zf::Acc acc125(st);
                        for (zf::Arcs it122(st, s40); it122.next();) {
                          rt.tick();
                          const zf::Label h123 = it122.label;
                          const zf::S t124 = it122.target;
                          const zf::Path hp142 = zf::Path::one(h123);
                          const zf::Path p143 = zf::Path::cat(K3, hp142);
                          const zf::S s144 = zf::mat(st, zf::uni(zf::base(L8), zf::single(st, p143)));
                          zf::S s127;
                          {
                            zf::Acc acc131(st);
                            for (zf::Arcs it128(st, t124); it128.next();) {
                              rt.tick();
                              const zf::Label h129 = it128.label;
                              const zf::S t130 = it128.target;
                              zf::S s133;
                              {
                                zf::Acc acc137(st);
                                for (zf::Arcs it134(st, t130); it134.next();) {
                                  rt.tick();
                                  const zf::Label h135 = it134.label;
                                  const zf::S t136 = it134.target;
                                  const zf::Path hp139 = zf::Path::one(h135);
                                  const zf::Path p140 = zf::Path::cat(K2, hp139);
                                  const zf::S r138 = zf::mat(st, zf::single(st, p140));
                                  acc137.add(r138);
                                }
                                s133 = acc137.done();
                              }
                              const zf::Path hp145 = zf::Path::one(h129);
                              zf::S s141 = zf::kEmpty;
                              if (zf::has_groups(st, t130)) {
                                const zf::Path p146 = zf::Path::cat(K1, hp145);
                                s141 = zf::mat(st, zf::uni(zf::base(s144), zf::single(st, p146)));
                              }
                              const zf::S r132 = zf::mat(st, zf::uni(zf::base(s133), zf::base(s141)));
                              acc131.add(r132);
                            }
                            s127 = acc131.done();
                          }
                          const zf::S r126 = s127;
                          acc125.add(r126);
                        }
                        s121 = acc125.done();
                      }
                      const zf::S s147 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s33), s34)), zf::mat(st, zf::cat(zf::base(s66), s67)), zf::mat(st, zf::cat(zf::base(s93), s94)), zf::mat(st, zf::cat(zf::base(s120), s121))}));
                      zf::S s30;
                      {
                        zf::Acc acc151(st);
                        for (zf::Arcs it148(st, s147); it148.next();) {
                          rt.tick();
                          const zf::Label h149 = it148.label;
                          const zf::S t150 = it148.target;
                          const zf::Path hp177 = zf::Path::one(h149);
                          zf::S s153;
                          {
                            zf::Acc acc175(st);
                            for (zf::Arcs it172(st, s171); it172.next();) {
                              rt.tick();
                              const zf::Label h173 = it172.label;
                              const zf::S t174 = it172.target;
                              const zf::S s178 = st.unwrap(t174, hp177);
                              const zf::S r176 = s178;
                              acc175.arc(h173, r176);
                            }
                            s153 = acc175.done();
                          }
                          const zf::S r152 = zf::mat(st, zf::cat(zf::base(s153), t150));
                          acc151.add(r152);
                        }
                        s30 = acc151.done();
                      }
                      zf::S s29;
                      {
                        zf::Acc acc182(st);
                        for (zf::Arcs it179(st, s30); it179.next();) {
                          rt.tick();
                          const zf::Label h180 = it179.label;
                          const zf::S t181 = it179.target;
                          const zf::Path hp185 = zf::Path::one(h180);
                          const zf::Path p186 = zf::Path::cat(hp31, hp185);
                          const zf::Path p187 = zf::Path::cat(p186, hp31);
                          const zf::S s188 = st.unwrap(s154, p187);
                          const zf::S s196 = st.unwrap(t181, K1);
                          const zf::S s197 = st.unwrap(t181, K2);
                          const zf::S s198 = st.unwrap(t181, K0);
                          const zf::S s199 = zf::mat(st, zf::cat(zf::cat(zf::base(s196), s197), s198));
                          const zf::S s200 = st.unwrap(t181, K3);
                          const zf::S s201 = zf::mat(st, zf::cat(zf::cat(zf::base(s200), s197), s198));
                          const zf::S s202 = zf::mat(st, zf::cat(zf::base(s200), s196));
                          const zf::S s203 = zf::mat(st, zf::cat(zf::base(s202), s198));
                          const zf::S s204 = zf::mat(st, zf::cat(zf::base(s202), s197));
                          zf::S s184;
                          {
                            zf::Acc acc192(st);
                            for (zf::Arcs it189(st, s188); it189.next();) {
                              rt.tick();
                              const zf::Label h190 = it189.label;
                              const zf::S t191 = it189.target;
                              const zf::Path hp194 = zf::Path::one(h190);
                              const zf::S s195 = zf::mat(st, zf::single(st, hp194));
                              const zf::S r193 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s195), zf::base(L1)), s199)), zf::mat(st, zf::cat(zf::inter(zf::base(s195), zf::base(L3)), s201)), zf::mat(st, zf::cat(zf::inter(zf::base(s195), zf::base(L5)), s203)), zf::mat(st, zf::cat(zf::inter(zf::base(s195), zf::base(L7)), s204))}));
                              acc192.add(r193);
                            }
                            s184 = acc192.done();
                          }
                          const zf::S r183 = s184;
                          acc182.add(r183);
                        }
                        s29 = acc182.done();
                      }
                      const zf::S r28 = s29;
                      acc27.add(r28);
                    }
                    s23 = acc27.done();
                  }
                  const zf::S r22 = s23;
                  acc21.add(r22);
                }
                s17 = acc21.done();
              }
              const zf::S r16 = s17;
              acc15.add(r16);
            }
            s11 = acc15.done();
          }
          const zf::S r10 = s11;
          acc9.add(r10);
        }
        s5 = acc9.done();
      }
      const zf::S step4 = zf::mat(st, zf::uni(zf::base(delta3), zf::base(s5)));
      delta3 = st.sub(step4, cur2);
      if (delta3 == zf::kEmpty) break;
      cur2 = st.uni(cur2, delta3);
    }
    s1 = cur2;
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"63a393dbb39063c972e9", &p0::init, &p0::run, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
