// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key a27a13c3f875ec0ab5e6
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 2, 2, 2, 1, 1, 1, 1, 1, 2, 2, 1, 1, 1, 1, 2, 1, 2, 2, 2, 1, 1, 2, 1, 1, 2, 2, 1, 1, 2, 1, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K2{1, 2, 2, 1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K3{1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 1, 2, 1, 2, 2, 1, 2, 2, 1, 2, 1, 2, 2, 1, 1, 1, 1, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 2, 2, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K4{1, 2, 1, 1, 1, 1, 1, 2, 1, 2, 2, 2, 1, 2, 1, 2, 1, 2, 2, 1, 2, 2, 2, 1, 1, 2, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Path K5{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {8};
static zf::S L0 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4);
static zf::S r1(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1, zf::S b2, zf::S b3, zf::S b4) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s5 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s6 = zf::kEmpty;
  if (zf::has_groups(st, s5)) {
    const zf::Path p7 = zf::Path::cat(a0, K5);
    const zf::Path p8 = zf::Path::cat(K2, p7);
    const zf::S s9 = st.unwrap(b1, p8);
    const zf::S s10 = r1(rt, zf::mat(st, zf::res(st, zf::base(b3), zf::base(s9))));
    const zf::S s11 = r1(rt, zf::mat(st, zf::res(st, zf::base(b2), zf::base(s10))));
    const zf::S s12 = zf::mat(st, zf::inter(zf::sub(zf::base(s11), zf::base(s9)), zf::base(b4)));
    s6 = zf::mat(st, zf::wrap(zf::base(s12), p7));
  }
  const zf::S s14 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s13;
  {
    zf::Acc acc18(st);
    for (zf::Arcs it15(st, s14); it15.next();) {
      rt.tick();
      const zf::Label h16 = it15.label;
      const zf::S t17 = it15.target;
      const zf::Path hp62 = zf::Path::one(h16);
      zf::S s20;
      {
        zf::Acc acc24(st);
        for (zf::Arcs it21(st, t17); it21.next();) {
          rt.tick();
          const zf::Label h22 = it21.label;
          const zf::S t23 = it21.target;
          const zf::Path hp63 = zf::Path::one(h22);
          const zf::Path p64 = zf::Path::cat(hp62, hp63);
          zf::S s26;
          {
            zf::Acc acc30(st);
            for (zf::Arcs it27(st, t23); it27.next();) {
              rt.tick();
              const zf::Label h28 = it27.label;
              const zf::S t29 = it27.target;
              const zf::Path hp65 = zf::Path::one(h28);
              const zf::Path p66 = zf::Path::cat(p64, hp65);
              zf::S s32;
              {
                zf::Acc acc36(st);
                for (zf::Arcs it33(st, t29); it33.next();) {
                  rt.tick();
                  const zf::Label h34 = it33.label;
                  const zf::S t35 = it33.target;
                  const zf::Path hp67 = zf::Path::one(h34);
                  const zf::Path p68 = zf::Path::cat(p66, hp67);
                  zf::S s38;
                  {
                    zf::Acc acc42(st);
                    for (zf::Arcs it39(st, t35); it39.next();) {
                      rt.tick();
                      const zf::Label h40 = it39.label;
                      const zf::S t41 = it39.target;
                      const zf::Path hp69 = zf::Path::one(h40);
                      const zf::Path p70 = zf::Path::cat(p68, hp69);
                      zf::S s44;
                      {
                        zf::Acc acc48(st);
                        for (zf::Arcs it45(st, t41); it45.next();) {
                          rt.tick();
                          const zf::Label h46 = it45.label;
                          const zf::S t47 = it45.target;
                          const zf::Path hp71 = zf::Path::one(h46);
                          const zf::Path p72 = zf::Path::cat(p70, hp71);
                          zf::S s50;
                          {
                            zf::Acc acc54(st);
                            for (zf::Arcs it51(st, t47); it51.next();) {
                              rt.tick();
                              const zf::Label h52 = it51.label;
                              const zf::S t53 = it51.target;
                              const zf::Path hp73 = zf::Path::one(h52);
                              const zf::Path p74 = zf::Path::cat(p72, hp73);
                              zf::S s56;
                              {
                                zf::Acc acc60(st);
                                for (zf::Arcs it57(st, t53); it57.next();) {
                                  rt.tick();
                                  const zf::Label h58 = it57.label;
                                  const zf::S t59 = it57.target;
                                  const zf::Path hp75 = zf::Path::one(h58);
                                  const zf::Path p76 = zf::Path::cat(p74, hp75);
                                  const zf::Path p77 = zf::Path::cat(a0, p76);
                                  const zf::S s78 = r0(rt, p77, t59, b1, b2, b3, b4);
                                  const zf::S r61 = s78;
                                  acc60.add(r61);
                                }
                                s56 = acc60.done();
                              }
                              const zf::S r55 = s56;
                              acc54.add(r55);
                            }
                            s50 = acc54.done();
                          }
                          const zf::S r49 = s50;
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
    s13 = acc18.done();
  }
  return zf::mat(st, zf::uni(zf::base(s6), zf::base(s13)));
}
static zf::S r1(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s80 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s79;
  {
    zf::Acc acc84(st);
    for (zf::Arcs it81(st, s80); it81.next();) {
      rt.tick();
      const zf::Label h82 = it81.label;
      const zf::S t83 = it81.target;
      zf::S s86;
      {
        zf::Acc acc90(st);
        for (zf::Arcs it87(st, t83); it87.next();) {
          rt.tick();
          const zf::Label h88 = it87.label;
          const zf::S t89 = it87.target;
          zf::S s92;
          {
            zf::Acc acc96(st);
            for (zf::Arcs it93(st, t89); it93.next();) {
              rt.tick();
              const zf::Label h94 = it93.label;
              const zf::S t95 = it93.target;
              zf::S s98;
              {
                zf::Acc acc102(st);
                for (zf::Arcs it99(st, t95); it99.next();) {
                  rt.tick();
                  const zf::Label h100 = it99.label;
                  const zf::S t101 = it99.target;
                  zf::S s104;
                  {
                    zf::Acc acc108(st);
                    for (zf::Arcs it105(st, t101); it105.next();) {
                      rt.tick();
                      const zf::Label h106 = it105.label;
                      const zf::S t107 = it105.target;
                      zf::S s110;
                      {
                        zf::Acc acc114(st);
                        for (zf::Arcs it111(st, t107); it111.next();) {
                          rt.tick();
                          const zf::Label h112 = it111.label;
                          const zf::S t113 = it111.target;
                          zf::S s116;
                          {
                            zf::Acc acc120(st);
                            for (zf::Arcs it117(st, t113); it117.next();) {
                              rt.tick();
                              const zf::Label h118 = it117.label;
                              const zf::S t119 = it117.target;
                              const zf::S s122 = zf::mat(st, zf::tails_union(st, zf::base(t119)));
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
    s79 = acc84.done();
  }
  const zf::S s124 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s123;
  {
    zf::Acc acc128(st);
    for (zf::Arcs it125(st, s124); it125.next();) {
      rt.tick();
      const zf::Label h126 = it125.label;
      const zf::S t127 = it125.target;
      zf::S s130;
      {
        zf::Acc acc134(st);
        for (zf::Arcs it131(st, t127); it131.next();) {
          rt.tick();
          const zf::Label h132 = it131.label;
          const zf::S t133 = it131.target;
          zf::S s136;
          {
            zf::Acc acc140(st);
            for (zf::Arcs it137(st, t133); it137.next();) {
              rt.tick();
              const zf::Label h138 = it137.label;
              const zf::S t139 = it137.target;
              zf::S s142;
              {
                zf::Acc acc146(st);
                for (zf::Arcs it143(st, t139); it143.next();) {
                  rt.tick();
                  const zf::Label h144 = it143.label;
                  const zf::S t145 = it143.target;
                  zf::S s148;
                  {
                    zf::Acc acc152(st);
                    for (zf::Arcs it149(st, t145); it149.next();) {
                      rt.tick();
                      const zf::Label h150 = it149.label;
                      const zf::S t151 = it149.target;
                      zf::S s154;
                      {
                        zf::Acc acc158(st);
                        for (zf::Arcs it155(st, t151); it155.next();) {
                          rt.tick();
                          const zf::Label h156 = it155.label;
                          const zf::S t157 = it155.target;
                          zf::S s160;
                          {
                            zf::Acc acc164(st);
                            for (zf::Arcs it161(st, t157); it161.next();) {
                              rt.tick();
                              const zf::Label h162 = it161.label;
                              const zf::S t163 = it161.target;
                              zf::S s166;
                              {
                                zf::Acc acc170(st);
                                for (zf::Arcs it167(st, t163); it167.next();) {
                                  rt.tick();
                                  const zf::Label h168 = it167.label;
                                  const zf::S t169 = it167.target;
                                  const zf::S s172 = r1(rt, t169);
                                  const zf::S r171 = s172;
                                  acc170.add(r171);
                                }
                                s166 = acc170.done();
                              }
                              const zf::S r165 = s166;
                              acc164.add(r165);
                            }
                            s160 = acc164.done();
                          }
                          const zf::S r159 = s160;
                          acc158.add(r159);
                        }
                        s154 = acc158.done();
                      }
                      const zf::S r153 = s154;
                      acc152.add(r153);
                    }
                    s148 = acc152.done();
                  }
                  const zf::S r147 = s148;
                  acc146.add(r147);
                }
                s142 = acc146.done();
              }
              const zf::S r141 = s142;
              acc140.add(r141);
            }
            s136 = acc140.done();
          }
          const zf::S r135 = s136;
          acc134.add(r135);
        }
        s130 = acc134.done();
      }
      const zf::S r129 = s130;
      acc128.add(r129);
    }
    s123 = acc128.done();
  }
  return zf::mat(st, zf::uni(zf::base(s79), zf::base(s123)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[1], K1);
  const zf::S s2 = st.unwrap(M[1], K2);
  const zf::S s3 = st.unwrap(M[1], K3);
  const zf::S s4 = r0(rt, K0, M[0], M[1], s1, s2, s3);
  return zf::mat(st, zf::wrap(zf::base(s4), K4));
}
}

static const zf::Program programs[] = {
  {"a27a13c3f875ec0ab5e6", &p0::init, &p0::run, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
