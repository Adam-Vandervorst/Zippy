// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key f1becaa764c6c6da63f8
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.04"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k141(-1);
  k141.add(b0);
  k141.add(b1);
  k141.add(b2);
  zf::S res142;
  if (rt.look(k141, res142)) return res142;
  const zf::S s144 = st.range(b2, 1, 2);
  zf::S s143;
  {
    zf::Acc acc148(st);
    for (zf::Arcs it145(st, s144); it145.next();) {
      rt.tick();
      const zf::Label h146 = it145.label;
      const zf::S t147 = it145.target;
      zf::Key k150(1188405394);
      k150.add(-2074204878);
      k150.add(h146);
      k150.add(t147);
      k150.add(b0);
      k150.add(b2);
      k150.add(b1);
      zf::S r149;
      if (!rt.look(k150, r149)) {
        const zf::Path hp158 = zf::Path::one(h146);
        zf::S s151;
        zf::Key k187(1092713808);
        k187.add(477254688);
        k187.add(t147);
        k187.add(hp158);
        k187.add(b0);
        k187.add(b2);
        k187.add(b1);
        if (!rt.look(k187, s151)) {
          zf::Acc acc155(st);
          for (zf::Arcs it152(st, t147); it152.next();) {
            rt.tick();
            const zf::Label h153 = it152.label;
            const zf::S t154 = it152.target;
            zf::Key k157(1092713808);
            k157.add(-477254689);
            k157.add(h153);
            k157.add(t154);
            k157.add(hp158);
            k157.add(b0);
            k157.add(b2);
            k157.add(b1);
            zf::S r156;
            if (!rt.look(k157, r156)) {
              const zf::Path hp166 = zf::Path::one(h153);
              const zf::Path p167 = zf::Path::cat(hp158, hp166);
              zf::S s159;
              zf::Key k186(-1820821261);
              k186.add(-639931256);
              k186.add(t154);
              k186.add(p167);
              k186.add(b0);
              k186.add(b2);
              k186.add(b1);
              if (!rt.look(k186, s159)) {
                zf::Acc acc163(st);
                for (zf::Arcs it160(st, t154); it160.next();) {
                  rt.tick();
                  const zf::Label h161 = it160.label;
                  const zf::S t162 = it160.target;
                  zf::Key k165(-1820821261);
                  k165.add(639931255);
                  k165.add(h161);
                  k165.add(t162);
                  k165.add(p167);
                  k165.add(b0);
                  k165.add(b2);
                  k165.add(b1);
                  zf::S r164;
                  if (!rt.look(k165, r164)) {
                    const zf::Path hp175 = zf::Path::one(h161);
                    const zf::Path p176 = zf::Path::cat(p167, hp175);
                    zf::S s168;
                    zf::Key k185(2074918425);
                    k185.add(1532842048);
                    k185.add(t162);
                    k185.add(p176);
                    k185.add(b0);
                    k185.add(b2);
                    k185.add(b1);
                    if (!rt.look(k185, s168)) {
                      zf::Acc acc172(st);
                      for (zf::Arcs it169(st, t162); it169.next();) {
                        rt.tick();
                        const zf::Label h170 = it169.label;
                        const zf::S t171 = it169.target;
                        zf::Key k174(2074918425);
                        k174.add(-1532842049);
                        k174.add(h170);
                        k174.add(t171);
                        k174.add(p176);
                        k174.add(b0);
                        k174.add(b2);
                        k174.add(b1);
                        zf::S r173;
                        if (!rt.look(k174, r173)) {
                          const zf::Path hp177 = zf::Path::one(h170);
                          const zf::Path p178 = zf::Path::cat(p176, hp177);
                          const zf::S s179 = zf::mat(st, zf::single(st, p178));
                          const zf::S s180 = r1(rt, b0, b2, s179);
                          const zf::S s181 = r1(rt, b1, b2, s179);
                          const zf::S s182 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s180), zf::base(s181))));
                          const zf::S s183 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::base(s181), zf::base(s180))));
                          const zf::S s184 = r0(rt, b0, b1, zf::mat(st, zf::sub(zf::sub(zf::base(b2), zf::base(s180)), zf::base(s181))));
                          r173 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s180), zf::base(s181)), zf::base(s179)), p178)), s182, s183, s184}));
                          rt.keep(k174, r173);
                        }
                        acc172.add(r173);
                      }
                      s168 = acc172.done();
                      rt.keep(k185, s168);
                    }
                    r164 = s168;
                    rt.keep(k165, r164);
                  }
                  acc163.add(r164);
                }
                s159 = acc163.done();
                rt.keep(k186, s159);
              }
              r156 = s159;
              rt.keep(k157, r156);
            }
            acc155.add(r156);
          }
          s151 = acc155.done();
          rt.keep(k187, s151);
        }
        r149 = s151;
        rt.keep(k150, r149);
      }
      acc148.add(r149);
    }
    s143 = acc148.done();
  }
  res142 = s143;
  rt.keep(k141, res142);
  return res142;
}
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k188(-2);
  k188.add(b0);
  k188.add(b1);
  k188.add(b2);
  zf::S res189;
  if (rt.look(k188, res189)) return res189;
  zf::S s190;
  {
    zf::S cur191 = b2;
    for (;;) {
      rt.tick();
      const zf::S nx192 = st.uni(cur191, zf::mat(st, zf::inter(zf::uni(zf::base(cur191), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::inter(zf::base(cur191), zf::base(b1)))))))), zf::base(b1))));
      if (nx192 == cur191) break;
      cur191 = nx192;
    }
    s190 = cur191;
  }
  res189 = s190;
  rt.keep(k188, res189);
  return res189;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[0]);
  zf::S s2;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s1); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp57 = zf::Path::one(h4);
      zf::S s8;
      zf::Key k71(1982591278);
      k71.add(659036371);
      k71.add(t5);
      k71.add(hp57);
      if (!rt.look(k71, s8)) {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp58 = zf::Path::one(h10);
          const zf::Path p59 = zf::Path::cat(hp57, hp58);
          zf::S s14;
          zf::Key k70(-1993430355);
          k70.add(-460842399);
          k70.add(t11);
          k70.add(p59);
          if (!rt.look(k70, s14)) {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp60 = zf::Path::one(h16);
              const zf::Path p61 = zf::Path::cat(p59, hp60);
              zf::S s20;
              zf::Key k69(75637521);
              k69.add(-681512367);
              k69.add(t17);
              k69.add(p61);
              if (!rt.look(k69, s20)) {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp62 = zf::Path::one(h22);
                  const zf::Path p63 = zf::Path::cat(p61, hp62);
                  zf::S s26;
                  zf::Key k68(1845498907);
                  k68.add(-774946913);
                  k68.add(t23);
                  k68.add(p63);
                  if (!rt.look(k68, s26)) {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp50 = zf::Path::one(h28);
                      zf::S s32;
                      zf::Key k67(516775219);
                      k67.add(99081493);
                      k67.add(t29);
                      k67.add(hp50);
                      k67.add(p63);
                      if (!rt.look(k67, s32)) {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp51 = zf::Path::one(h34);
                          const zf::Path p52 = zf::Path::cat(hp50, hp51);
                          zf::S s38;
                          zf::Key k66(-1866670589);
                          k66.add(-1722693518);
                          k66.add(t35);
                          k66.add(p52);
                          k66.add(p63);
                          if (!rt.look(k66, s38)) {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp53 = zf::Path::one(h40);
                              const zf::Path p54 = zf::Path::cat(p52, hp53);
                              zf::S s44;
                              zf::Key k65(-136193196);
                              k65.add(1358893433);
                              k65.add(t41);
                              k65.add(p54);
                              k65.add(p63);
                              if (!rt.look(k65, s44)) {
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
                                rt.keep(k65, s44);
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                            rt.keep(k66, s38);
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                        rt.keep(k67, s32);
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                    rt.keep(k68, s26);
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
                rt.keep(k69, s20);
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
            rt.keep(k70, s14);
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
        rt.keep(k71, s8);
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  zf::S s72;
  {
    zf::Acc acc76(st);
    for (zf::Arcs it73(st, s1); it73.next();) {
      rt.tick();
      const zf::Label h74 = it73.label;
      const zf::S t75 = it73.target;
      const zf::Path hp96 = zf::Path::one(h74);
      zf::S s78;
      zf::Key k105(915391319);
      k105.add(1260389043);
      k105.add(t75);
      k105.add(hp96);
      if (!rt.look(k105, s78)) {
        zf::Acc acc82(st);
        for (zf::Arcs it79(st, t75); it79.next();) {
          rt.tick();
          const zf::Label h80 = it79.label;
          const zf::S t81 = it79.target;
          const zf::Path hp97 = zf::Path::one(h80);
          const zf::Path p98 = zf::Path::cat(hp96, hp97);
          zf::S s84;
          zf::Key k104(41959769);
          k104.add(456646393);
          k104.add(t81);
          k104.add(p98);
          if (!rt.look(k104, s84)) {
            zf::Acc acc88(st);
            for (zf::Arcs it85(st, t81); it85.next();) {
              rt.tick();
              const zf::Label h86 = it85.label;
              const zf::S t87 = it85.target;
              const zf::Path hp99 = zf::Path::one(h86);
              const zf::Path p100 = zf::Path::cat(p98, hp99);
              zf::S s90;
              zf::Key k103(-283519245);
              k103.add(-1810191125);
              k103.add(t87);
              k103.add(p100);
              if (!rt.look(k103, s90)) {
                zf::Acc acc94(st);
                for (zf::Arcs it91(st, t87); it91.next();) {
                  rt.tick();
                  const zf::Label h92 = it91.label;
                  const zf::S t93 = it91.target;
                  const zf::Path hp101 = zf::Path::one(h92);
                  const zf::Path p102 = zf::Path::cat(p100, hp101);
                  const zf::S r95 = zf::mat(st, zf::single(st, p102));
                  acc94.add(r95);
                }
                s90 = acc94.done();
                rt.keep(k103, s90);
              }
              const zf::S r89 = s90;
              acc88.add(r89);
            }
            s84 = acc88.done();
            rt.keep(k104, s84);
          }
          const zf::S r83 = s84;
          acc82.add(r83);
        }
        s78 = acc82.done();
        rt.keep(k105, s78);
      }
      const zf::S r77 = s78;
      acc76.add(r77);
    }
    s72 = acc76.done();
  }
  zf::S s106;
  {
    zf::Acc acc110(st);
    for (zf::Arcs it107(st, s2); it107.next();) {
      rt.tick();
      const zf::Label h108 = it107.label;
      const zf::S t109 = it107.target;
      const zf::Path hp130 = zf::Path::one(h108);
      zf::S s112;
      zf::Key k139(312528564);
      k139.add(-643799146);
      k139.add(t109);
      k139.add(hp130);
      if (!rt.look(k139, s112)) {
        zf::Acc acc116(st);
        for (zf::Arcs it113(st, t109); it113.next();) {
          rt.tick();
          const zf::Label h114 = it113.label;
          const zf::S t115 = it113.target;
          const zf::Path hp131 = zf::Path::one(h114);
          const zf::Path p132 = zf::Path::cat(hp130, hp131);
          zf::S s118;
          zf::Key k138(-1928189844);
          k138.add(1115246039);
          k138.add(t115);
          k138.add(p132);
          if (!rt.look(k138, s118)) {
            zf::Acc acc122(st);
            for (zf::Arcs it119(st, t115); it119.next();) {
              rt.tick();
              const zf::Label h120 = it119.label;
              const zf::S t121 = it119.target;
              const zf::Path hp133 = zf::Path::one(h120);
              const zf::Path p134 = zf::Path::cat(p132, hp133);
              zf::S s124;
              zf::Key k137(1894857431);
              k137.add(-395308470);
              k137.add(t121);
              k137.add(p134);
              if (!rt.look(k137, s124)) {
                zf::Acc acc128(st);
                for (zf::Arcs it125(st, t121); it125.next();) {
                  rt.tick();
                  const zf::Label h126 = it125.label;
                  const zf::S t127 = it125.target;
                  const zf::Path hp135 = zf::Path::one(h126);
                  const zf::Path p136 = zf::Path::cat(p134, hp135);
                  const zf::S r129 = zf::mat(st, zf::single(st, p136));
                  acc128.add(r129);
                }
                s124 = acc128.done();
                rt.keep(k137, s124);
              }
              const zf::S r123 = s124;
              acc122.add(r123);
            }
            s118 = acc122.done();
            rt.keep(k138, s118);
          }
          const zf::S r117 = s118;
          acc116.add(r117);
        }
        s112 = acc116.done();
        rt.keep(k139, s112);
      }
      const zf::S r111 = s112;
      acc110.add(r111);
    }
    s106 = acc110.done();
  }
  const zf::S s140 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s72), zf::base(s106))));
  return s140;
}
}

static const zf::Program programs[] = {
  {"f1becaa764c6c6da63f8", &p0::run, 1, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
