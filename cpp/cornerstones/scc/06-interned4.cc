// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key a305d4db0c6f0de43f4c
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 5};
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s129 = st.take(b2, 0, 1u);
  zf::S s128;
  {
    zf::Acc acc133(st);
    for (zf::Arcs it130(st, s129); it130.next();) {
      rt.tick();
      const zf::Label h131 = it130.label;
      const zf::S t132 = it130.target;
      const zf::Path hp154 = zf::Path::one(h131);
      zf::S s135;
      {
        zf::Acc acc139(st);
        for (zf::Arcs it136(st, t132); it136.next();) {
          rt.tick();
          const zf::Label h137 = it136.label;
          const zf::S t138 = it136.target;
          const zf::Path hp155 = zf::Path::one(h137);
          const zf::Path p156 = zf::Path::cat(hp154, hp155);
          zf::S s141;
          {
            zf::Acc acc145(st);
            for (zf::Arcs it142(st, t138); it142.next();) {
              rt.tick();
              const zf::Label h143 = it142.label;
              const zf::S t144 = it142.target;
              const zf::Path hp157 = zf::Path::one(h143);
              const zf::Path p158 = zf::Path::cat(p156, hp157);
              zf::S s147;
              {
                zf::Acc acc151(st);
                for (zf::Arcs it148(st, t144); it148.next();) {
                  rt.tick();
                  const zf::Label h149 = it148.label;
                  const zf::S t150 = it148.target;
                  const zf::Path hp159 = zf::Path::one(h149);
                  const zf::Path p160 = zf::Path::cat(p158, hp159);
                  const zf::S s161 = zf::mat(st, zf::single(st, p160));
                  zf::S s153;
                  {
                    zf::S cur162 = s161;
                    zf::S delta163 = s161;
                    for (;;) {
                      rt.tick();
                      const zf::S step164 = zf::mat(st, zf::inter(zf::uni(zf::base(delta163), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::inter(zf::base(delta163), zf::base(b2)))))))), zf::base(b2)));
                      delta163 = st.sub(step164, cur162);
                      if (delta163 == zf::kEmpty) break;
                      cur162 = st.uni(cur162, delta163);
                    }
                    s153 = cur162;
                  }
                  zf::S s165;
                  {
                    zf::S cur166 = s161;
                    zf::S delta167 = s161;
                    for (;;) {
                      rt.tick();
                      const zf::S step168 = zf::mat(st, zf::inter(zf::uni(zf::base(delta167), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b1), zf::inter(zf::base(delta167), zf::base(b2)))))))), zf::base(b2)));
                      delta167 = st.sub(step168, cur166);
                      if (delta167 == zf::kEmpty) break;
                      cur166 = st.uni(cur166, delta167);
                    }
                    s165 = cur166;
                  }
                  const zf::S s169 = zf::mat(st, zf::sub(zf::inter(zf::base(s153), zf::base(s165)), zf::base(s161)));
                  const zf::S s170 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s153), zf::base(s165))));
                  const zf::S s171 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s165), zf::base(s153))));
                  const zf::S s172 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b2), zf::base(s153)), zf::base(s165))));
                  const zf::S r152 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s169), p160)), s170, s171, s172}));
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
    s128 = acc133.done();
  }
  return s128;
}
void init(zf::Rt& rt) {
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K0);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s1); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp57 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp58 = zf::Path::one(h10);
          const zf::Path p59 = zf::Path::cat(hp57, hp58);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp60 = zf::Path::one(h16);
              const zf::Path p61 = zf::Path::cat(p59, hp60);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp62 = zf::Path::one(h22);
                  const zf::Path p63 = zf::Path::cat(p61, hp62);
                  zf::S s26;
                  {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp50 = zf::Path::one(h28);
                      zf::S s32;
                      {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp51 = zf::Path::one(h34);
                          const zf::Path p52 = zf::Path::cat(hp50, hp51);
                          zf::S s38;
                          {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp53 = zf::Path::one(h40);
                              const zf::Path p54 = zf::Path::cat(p52, hp53);
                              zf::S s44;
                              {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp55 = zf::Path::one(h46);
                                  const zf::Path p56 = zf::Path::cat(p54, hp55);
                                  const zf::Path p64 = zf::Path::cat(p56, p63);
                                  const zf::S r49 = zf::mat(st, zf::single(st, p64));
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
    s2 = acc6.done();
  }
  zf::S s65;
  {
    zf::Acc acc69(st);
    for (zf::Arcs it66(st, s1); it66.next();) {
      rt.tick();
      const zf::Label h67 = it66.label;
      const zf::S t68 = it66.target;
      const zf::Path hp89 = zf::Path::one(h67);
      zf::S s71;
      {
        zf::Acc acc75(st);
        for (zf::Arcs it72(st, t68); it72.next();) {
          rt.tick();
          const zf::Label h73 = it72.label;
          const zf::S t74 = it72.target;
          const zf::Path hp90 = zf::Path::one(h73);
          const zf::Path p91 = zf::Path::cat(hp89, hp90);
          zf::S s77;
          {
            zf::Acc acc81(st);
            for (zf::Arcs it78(st, t74); it78.next();) {
              rt.tick();
              const zf::Label h79 = it78.label;
              const zf::S t80 = it78.target;
              const zf::Path hp92 = zf::Path::one(h79);
              const zf::Path p93 = zf::Path::cat(p91, hp92);
              zf::S s83;
              {
                zf::Acc acc87(st);
                for (zf::Arcs it84(st, t80); it84.next();) {
                  rt.tick();
                  const zf::Label h85 = it84.label;
                  const zf::S t86 = it84.target;
                  const zf::Path hp94 = zf::Path::one(h85);
                  const zf::Path p95 = zf::Path::cat(p93, hp94);
                  const zf::S r88 = zf::mat(st, zf::single(st, p95));
                  acc87.add(r88);
                }
                s83 = acc87.done();
              }
              const zf::S r82 = s83;
              acc81.add(r82);
            }
            s77 = acc81.done();
          }
          const zf::S r76 = s77;
          acc75.add(r76);
        }
        s71 = acc75.done();
      }
      const zf::S r70 = s71;
      acc69.add(r70);
    }
    s65 = acc69.done();
  }
  zf::S s96;
  {
    zf::Acc acc100(st);
    for (zf::Arcs it97(st, s2); it97.next();) {
      rt.tick();
      const zf::Label h98 = it97.label;
      const zf::S t99 = it97.target;
      const zf::Path hp120 = zf::Path::one(h98);
      zf::S s102;
      {
        zf::Acc acc106(st);
        for (zf::Arcs it103(st, t99); it103.next();) {
          rt.tick();
          const zf::Label h104 = it103.label;
          const zf::S t105 = it103.target;
          const zf::Path hp121 = zf::Path::one(h104);
          const zf::Path p122 = zf::Path::cat(hp120, hp121);
          zf::S s108;
          {
            zf::Acc acc112(st);
            for (zf::Arcs it109(st, t105); it109.next();) {
              rt.tick();
              const zf::Label h110 = it109.label;
              const zf::S t111 = it109.target;
              const zf::Path hp123 = zf::Path::one(h110);
              const zf::Path p124 = zf::Path::cat(p122, hp123);
              zf::S s114;
              {
                zf::Acc acc118(st);
                for (zf::Arcs it115(st, t111); it115.next();) {
                  rt.tick();
                  const zf::Label h116 = it115.label;
                  const zf::S t117 = it115.target;
                  const zf::Path hp125 = zf::Path::one(h116);
                  const zf::Path p126 = zf::Path::cat(p124, hp125);
                  const zf::S r119 = zf::mat(st, zf::single(st, p126));
                  acc118.add(r119);
                }
                s114 = acc118.done();
              }
              const zf::S r113 = s114;
              acc112.add(r113);
            }
            s108 = acc112.done();
          }
          const zf::S r107 = s108;
          acc106.add(r107);
        }
        s102 = acc106.done();
      }
      const zf::S r101 = s102;
      acc100.add(r101);
    }
    s96 = acc100.done();
  }
  const zf::S s127 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s65), zf::base(s96))));
  return s127;
}
}

static const zf::Program programs[] = {
  {"a305d4db0c6f0de43f4c", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
