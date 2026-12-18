// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key feaf9443d23586ff8c02
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{};
static const zf::Path K1{1, 1, 1, 1, 1, 1, 1, 1};
static const zf::Label L0d[] = {1, 1, 1, 1, 1, 1, 1, 1};
static const uint32_t L0e[] = {8};
static zf::S L0 = zf::kEmpty;
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s2 = r1(rt, K0, b2, b0);
  const zf::S s3 = zf::mat(st, zf::sub(zf::base(s2), zf::base(b1)));
  const zf::S s4 = (zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))) == b1 && s3 == b2) ? zf::kEmpty : r0(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s3))), s3);
  return zf::mat(st, zf::uni(zf::base(b1), zf::base(s4)));
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s6 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s5;
  {
    zf::Acc acc10(st);
    for (zf::Arcs it7(st, s6); it7.next();) {
      rt.tick();
      const zf::Label h8 = it7.label;
      const zf::S t9 = it7.target;
      const zf::Path p55 = zf::Path::cat(a0, K1);
      zf::S s12;
      {
        zf::Acc acc16(st);
        for (zf::Arcs it13(st, t9); it13.next();) {
          rt.tick();
          const zf::Label h14 = it13.label;
          const zf::S t15 = it13.target;
          zf::S s18;
          {
            zf::Acc acc22(st);
            for (zf::Arcs it19(st, t15); it19.next();) {
              rt.tick();
              const zf::Label h20 = it19.label;
              const zf::S t21 = it19.target;
              zf::S s24;
              {
                zf::Acc acc28(st);
                for (zf::Arcs it25(st, t21); it25.next();) {
                  rt.tick();
                  const zf::Label h26 = it25.label;
                  const zf::S t27 = it25.target;
                  zf::S s30;
                  {
                    zf::Acc acc34(st);
                    for (zf::Arcs it31(st, t27); it31.next();) {
                      rt.tick();
                      const zf::Label h32 = it31.label;
                      const zf::S t33 = it31.target;
                      zf::S s36;
                      {
                        zf::Acc acc40(st);
                        for (zf::Arcs it37(st, t33); it37.next();) {
                          rt.tick();
                          const zf::Label h38 = it37.label;
                          const zf::S t39 = it37.target;
                          zf::S s42;
                          {
                            zf::Acc acc46(st);
                            for (zf::Arcs it43(st, t39); it43.next();) {
                              rt.tick();
                              const zf::Label h44 = it43.label;
                              const zf::S t45 = it43.target;
                              zf::S s48;
                              {
                                zf::Acc acc52(st);
                                for (zf::Arcs it49(st, t45); it49.next();) {
                                  rt.tick();
                                  const zf::Label h50 = it49.label;
                                  const zf::S t51 = it49.target;
                                  const zf::S s54 = r2(rt, zf::mat(st, zf::res(st, zf::base(b1), zf::base(t51))));
                                  const zf::S r53 = zf::mat(st, zf::wrap(zf::base(s54), p55));
                                  acc52.add(r53);
                                }
                                s48 = acc52.done();
                              }
                              const zf::S r47 = s48;
                              acc46.add(r47);
                            }
                            s42 = acc46.done();
                          }
                          const zf::S r41 = s42;
                          acc40.add(r41);
                        }
                        s36 = acc40.done();
                      }
                      const zf::S r35 = s36;
                      acc34.add(r35);
                    }
                    s30 = acc34.done();
                  }
                  const zf::S r29 = s30;
                  acc28.add(r29);
                }
                s24 = acc28.done();
              }
              const zf::S r23 = s24;
              acc22.add(r23);
            }
            s18 = acc22.done();
          }
          const zf::S r17 = s18;
          acc16.add(r17);
        }
        s12 = acc16.done();
      }
      const zf::S r11 = s12;
      acc10.add(r11);
    }
    s5 = acc10.done();
  }
  const zf::S s57 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s56;
  {
    zf::Acc acc61(st);
    for (zf::Arcs it58(st, s57); it58.next();) {
      rt.tick();
      const zf::Label h59 = it58.label;
      const zf::S t60 = it58.target;
      const zf::Path hp105 = zf::Path::one(h59);
      zf::S s63;
      {
        zf::Acc acc67(st);
        for (zf::Arcs it64(st, t60); it64.next();) {
          rt.tick();
          const zf::Label h65 = it64.label;
          const zf::S t66 = it64.target;
          const zf::Path hp106 = zf::Path::one(h65);
          const zf::Path p107 = zf::Path::cat(hp105, hp106);
          zf::S s69;
          {
            zf::Acc acc73(st);
            for (zf::Arcs it70(st, t66); it70.next();) {
              rt.tick();
              const zf::Label h71 = it70.label;
              const zf::S t72 = it70.target;
              const zf::Path hp108 = zf::Path::one(h71);
              const zf::Path p109 = zf::Path::cat(p107, hp108);
              zf::S s75;
              {
                zf::Acc acc79(st);
                for (zf::Arcs it76(st, t72); it76.next();) {
                  rt.tick();
                  const zf::Label h77 = it76.label;
                  const zf::S t78 = it76.target;
                  const zf::Path hp110 = zf::Path::one(h77);
                  const zf::Path p111 = zf::Path::cat(p109, hp110);
                  zf::S s81;
                  {
                    zf::Acc acc85(st);
                    for (zf::Arcs it82(st, t78); it82.next();) {
                      rt.tick();
                      const zf::Label h83 = it82.label;
                      const zf::S t84 = it82.target;
                      const zf::Path hp112 = zf::Path::one(h83);
                      const zf::Path p113 = zf::Path::cat(p111, hp112);
                      zf::S s87;
                      {
                        zf::Acc acc91(st);
                        for (zf::Arcs it88(st, t84); it88.next();) {
                          rt.tick();
                          const zf::Label h89 = it88.label;
                          const zf::S t90 = it88.target;
                          const zf::Path hp114 = zf::Path::one(h89);
                          const zf::Path p115 = zf::Path::cat(p113, hp114);
                          zf::S s93;
                          {
                            zf::Acc acc97(st);
                            for (zf::Arcs it94(st, t90); it94.next();) {
                              rt.tick();
                              const zf::Label h95 = it94.label;
                              const zf::S t96 = it94.target;
                              const zf::Path hp116 = zf::Path::one(h95);
                              const zf::Path p117 = zf::Path::cat(p115, hp116);
                              zf::S s99;
                              {
                                zf::Acc acc103(st);
                                for (zf::Arcs it100(st, t96); it100.next();) {
                                  rt.tick();
                                  const zf::Label h101 = it100.label;
                                  const zf::S t102 = it100.target;
                                  const zf::Path hp118 = zf::Path::one(h101);
                                  const zf::Path p119 = zf::Path::cat(p117, hp118);
                                  const zf::Path p120 = zf::Path::cat(a0, p119);
                                  const zf::S s121 = r1(rt, p120, t102, b1);
                                  const zf::S r104 = s121;
                                  acc103.add(r104);
                                }
                                s99 = acc103.done();
                              }
                              const zf::S r98 = s99;
                              acc97.add(r98);
                            }
                            s93 = acc97.done();
                          }
                          const zf::S r92 = s93;
                          acc91.add(r92);
                        }
                        s87 = acc91.done();
                      }
                      const zf::S r86 = s87;
                      acc85.add(r86);
                    }
                    s81 = acc85.done();
                  }
                  const zf::S r80 = s81;
                  acc79.add(r80);
                }
                s75 = acc79.done();
              }
              const zf::S r74 = s75;
              acc73.add(r74);
            }
            s69 = acc73.done();
          }
          const zf::S r68 = s69;
          acc67.add(r68);
        }
        s63 = acc67.done();
      }
      const zf::S r62 = s63;
      acc61.add(r62);
    }
    s56 = acc61.done();
  }
  return zf::mat(st, zf::uni(zf::base(s5), zf::base(s56)));
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s123 = zf::mat(st, zf::res(st, zf::base(b0), zf::base(L0)));
  zf::S s122;
  {
    zf::Acc acc127(st);
    for (zf::Arcs it124(st, s123); it124.next();) {
      rt.tick();
      const zf::Label h125 = it124.label;
      const zf::S t126 = it124.target;
      zf::S s129;
      {
        zf::Acc acc133(st);
        for (zf::Arcs it130(st, t126); it130.next();) {
          rt.tick();
          const zf::Label h131 = it130.label;
          const zf::S t132 = it130.target;
          zf::S s135;
          {
            zf::Acc acc139(st);
            for (zf::Arcs it136(st, t132); it136.next();) {
              rt.tick();
              const zf::Label h137 = it136.label;
              const zf::S t138 = it136.target;
              zf::S s141;
              {
                zf::Acc acc145(st);
                for (zf::Arcs it142(st, t138); it142.next();) {
                  rt.tick();
                  const zf::Label h143 = it142.label;
                  const zf::S t144 = it142.target;
                  zf::S s147;
                  {
                    zf::Acc acc151(st);
                    for (zf::Arcs it148(st, t144); it148.next();) {
                      rt.tick();
                      const zf::Label h149 = it148.label;
                      const zf::S t150 = it148.target;
                      zf::S s153;
                      {
                        zf::Acc acc157(st);
                        for (zf::Arcs it154(st, t150); it154.next();) {
                          rt.tick();
                          const zf::Label h155 = it154.label;
                          const zf::S t156 = it154.target;
                          zf::S s159;
                          {
                            zf::Acc acc163(st);
                            for (zf::Arcs it160(st, t156); it160.next();) {
                              rt.tick();
                              const zf::Label h161 = it160.label;
                              const zf::S t162 = it160.target;
                              const zf::S s165 = zf::mat(st, zf::tails_union(st, zf::base(t162)));
                              const zf::S r164 = s165;
                              acc163.add(r164);
                            }
                            s159 = acc163.done();
                          }
                          const zf::S r158 = s159;
                          acc157.add(r158);
                        }
                        s153 = acc157.done();
                      }
                      const zf::S r152 = s153;
                      acc151.add(r152);
                    }
                    s147 = acc151.done();
                  }
                  const zf::S r146 = s147;
                  acc145.add(r146);
                }
                s141 = acc145.done();
              }
              const zf::S r140 = s141;
              acc139.add(r140);
            }
            s135 = acc139.done();
          }
          const zf::S r134 = s135;
          acc133.add(r134);
        }
        s129 = acc133.done();
      }
      const zf::S r128 = s129;
      acc127.add(r128);
    }
    s122 = acc127.done();
  }
  const zf::S s167 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L0)));
  zf::S s166;
  {
    zf::Acc acc171(st);
    for (zf::Arcs it168(st, s167); it168.next();) {
      rt.tick();
      const zf::Label h169 = it168.label;
      const zf::S t170 = it168.target;
      zf::S s173;
      {
        zf::Acc acc177(st);
        for (zf::Arcs it174(st, t170); it174.next();) {
          rt.tick();
          const zf::Label h175 = it174.label;
          const zf::S t176 = it174.target;
          zf::S s179;
          {
            zf::Acc acc183(st);
            for (zf::Arcs it180(st, t176); it180.next();) {
              rt.tick();
              const zf::Label h181 = it180.label;
              const zf::S t182 = it180.target;
              zf::S s185;
              {
                zf::Acc acc189(st);
                for (zf::Arcs it186(st, t182); it186.next();) {
                  rt.tick();
                  const zf::Label h187 = it186.label;
                  const zf::S t188 = it186.target;
                  zf::S s191;
                  {
                    zf::Acc acc195(st);
                    for (zf::Arcs it192(st, t188); it192.next();) {
                      rt.tick();
                      const zf::Label h193 = it192.label;
                      const zf::S t194 = it192.target;
                      zf::S s197;
                      {
                        zf::Acc acc201(st);
                        for (zf::Arcs it198(st, t194); it198.next();) {
                          rt.tick();
                          const zf::Label h199 = it198.label;
                          const zf::S t200 = it198.target;
                          zf::S s203;
                          {
                            zf::Acc acc207(st);
                            for (zf::Arcs it204(st, t200); it204.next();) {
                              rt.tick();
                              const zf::Label h205 = it204.label;
                              const zf::S t206 = it204.target;
                              zf::S s209;
                              {
                                zf::Acc acc213(st);
                                for (zf::Arcs it210(st, t206); it210.next();) {
                                  rt.tick();
                                  const zf::Label h211 = it210.label;
                                  const zf::S t212 = it210.target;
                                  const zf::S s215 = r2(rt, t212);
                                  const zf::S r214 = s215;
                                  acc213.add(r214);
                                }
                                s209 = acc213.done();
                              }
                              const zf::S r208 = s209;
                              acc207.add(r208);
                            }
                            s203 = acc207.done();
                          }
                          const zf::S r202 = s203;
                          acc201.add(r202);
                        }
                        s197 = acc201.done();
                      }
                      const zf::S r196 = s197;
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
    s166 = acc171.done();
  }
  return zf::mat(st, zf::uni(zf::base(s122), zf::base(s166)));
}
void init(zf::Rt& rt) {
  L0 = rt.st.lit(L0d, L0e, 1);
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"feaf9443d23586ff8c02", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
