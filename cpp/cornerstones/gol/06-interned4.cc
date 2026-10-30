// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key fd8b2131de048fb568c3
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.07"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k332(-1);
  k332.add(a0);
  k332.add(a1);
  zf::S res333;
  if (rt.look(k332, res333)) return res333;
  const zf::S s334 = st.unwrap(L[0], a0);
  const zf::S s335 = st.unwrap(L[0], a1);
  const zf::S s336 = st.unwrap(L[1], a1);
  const zf::S s337 = st.unwrap(L[2], a1);
  const zf::S s338 = st.unwrap(L[1], a0);
  const zf::S s339 = st.unwrap(L[2], a0);
  res333 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s334), s335)), zf::mat(st, zf::cat(zf::base(s334), s336)), zf::mat(st, zf::cat(zf::base(s334), s337)), zf::mat(st, zf::cat(zf::base(s338), s335)), zf::mat(st, zf::cat(zf::base(s338), s336)), zf::mat(st, zf::cat(zf::base(s338), s337)), zf::mat(st, zf::cat(zf::base(s339), s335)), zf::mat(st, zf::cat(zf::base(s339), s336)), zf::mat(st, zf::cat(zf::base(s339), s337))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k332, res333);
  return res333;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = st.unwrap(M[0], K[0]);
  zf::S s1;
  {
    zf::Acc acc6(st);
    for (zf::Arcs it3(st, s2); it3.next();) {
      rt.tick();
      const zf::Label h4 = it3.label;
      const zf::S t5 = it3.target;
      const zf::Path hp51 = zf::Path::one(h4);
      zf::S s8;
      zf::Key k131(11582014);
      k131.add(-1731261620);
      k131.add(t5);
      k131.add(hp51);
      k131.add(s2);
      if (!rt.look(k131, s8)) {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp52 = zf::Path::one(h10);
          const zf::Path p53 = zf::Path::cat(hp51, hp52);
          zf::S s14;
          zf::Key k130(-1692107280);
          k130.add(562311488);
          k130.add(t11);
          k130.add(p53);
          k130.add(s2);
          if (!rt.look(k130, s14)) {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp54 = zf::Path::one(h16);
              const zf::Path p55 = zf::Path::cat(p53, hp54);
              zf::S s20;
              zf::Key k129(335621916);
              k129.add(-1689433124);
              k129.add(t17);
              k129.add(p55);
              k129.add(s2);
              if (!rt.look(k129, s20)) {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp56 = zf::Path::one(h22);
                  const zf::Path p57 = zf::Path::cat(p55, hp56);
                  zf::S s26;
                  zf::Key k128(1986796713);
                  k128.add(-733666776);
                  k128.add(t23);
                  k128.add(p57);
                  k128.add(s2);
                  if (!rt.look(k128, s26)) {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp58 = zf::Path::one(h28);
                      zf::S s32;
                      zf::Key k127(-347353406);
                      k127.add(2119168807);
                      k127.add(t29);
                      k127.add(hp58);
                      k127.add(p57);
                      k127.add(s2);
                      if (!rt.look(k127, s32)) {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp59 = zf::Path::one(h34);
                          const zf::Path p60 = zf::Path::cat(hp58, hp59);
                          zf::S s38;
                          zf::Key k126(1623119617);
                          k126.add(-1676979643);
                          k126.add(t35);
                          k126.add(p60);
                          k126.add(p57);
                          k126.add(s2);
                          if (!rt.look(k126, s38)) {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp61 = zf::Path::one(h40);
                              const zf::Path p62 = zf::Path::cat(p60, hp61);
                              zf::S s44;
                              zf::Key k125(-2094506966);
                              k125.add(1690156863);
                              k125.add(t41);
                              k125.add(p62);
                              k125.add(p57);
                              k125.add(s2);
                              if (!rt.look(k125, s44)) {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp63 = zf::Path::one(h46);
                                  const zf::Path p64 = zf::Path::cat(p62, hp63);
                                  const zf::S s65 = r0(rt, p57, p64);
                                  const zf::S s66 = zf::mat(st, zf::inter(zf::base(s65), zf::base(s2)));
                                  const zf::S s67 = st.range(s66, 2, 3);
                                  const zf::Path p91 = zf::Path::cat(p57, p64);
                                  zf::S s50;
                                  zf::Key k95(-1595202942);
                                  k95.add(-1349321888);
                                  k95.add(s67);
                                  k95.add(p91);
                                  if (!rt.look(k95, s50)) {
                                    zf::Acc acc71(st);
                                    for (zf::Arcs it68(st, s67); it68.next();) {
                                      rt.tick();
                                      const zf::Label h69 = it68.label;
                                      const zf::S t70 = it68.target;
                                      zf::S s73;
                                      zf::Key k94(1510112278);
                                      k94.add(-1385678831);
                                      k94.add(t70);
                                      k94.add(p91);
                                      if (!rt.look(k94, s73)) {
                                        zf::Acc acc77(st);
                                        for (zf::Arcs it74(st, t70); it74.next();) {
                                          rt.tick();
                                          const zf::Label h75 = it74.label;
                                          const zf::S t76 = it74.target;
                                          zf::S s79;
                                          zf::Key k93(-803418817);
                                          k93.add(-1802641292);
                                          k93.add(t76);
                                          k93.add(p91);
                                          if (!rt.look(k93, s79)) {
                                            zf::Acc acc83(st);
                                            for (zf::Arcs it80(st, t76); it80.next();) {
                                              rt.tick();
                                              const zf::Label h81 = it80.label;
                                              const zf::S t82 = it80.target;
                                              zf::S s85;
                                              zf::Key k92(115991780);
                                              k92.add(-1055761811);
                                              k92.add(t82);
                                              k92.add(p91);
                                              if (!rt.look(k92, s85)) {
                                                zf::Acc acc89(st);
                                                for (zf::Arcs it86(st, t82); it86.next();) {
                                                rt.tick();
                                                const zf::Label h87 = it86.label;
                                                const zf::S t88 = it86.target;
                                                const zf::S r90 = zf::mat(st, zf::single(st, p91));
                                                acc89.add(r90);
                                                }
                                                s85 = acc89.done();
                                                rt.keep(k92, s85);
                                              }
                                              const zf::S r84 = s85;
                                              acc83.add(r84);
                                            }
                                            s79 = acc83.done();
                                            rt.keep(k93, s79);
                                          }
                                          const zf::S r78 = s79;
                                          acc77.add(r78);
                                        }
                                        s73 = acc77.done();
                                        rt.keep(k94, s73);
                                      }
                                      const zf::S r72 = s73;
                                      acc71.add(r72);
                                    }
                                    s50 = acc71.done();
                                    rt.keep(k95, s50);
                                  }
                                  const zf::S s97 = st.range(s66, 3, 4);
                                  zf::S s96;
                                  zf::Key k124(636086250);
                                  k124.add(231993362);
                                  k124.add(s97);
                                  k124.add(p91);
                                  if (!rt.look(k124, s96)) {
                                    zf::Acc acc101(st);
                                    for (zf::Arcs it98(st, s97); it98.next();) {
                                      rt.tick();
                                      const zf::Label h99 = it98.label;
                                      const zf::S t100 = it98.target;
                                      zf::S s103;
                                      zf::Key k123(-1472732020);
                                      k123.add(418655975);
                                      k123.add(t100);
                                      k123.add(p91);
                                      if (!rt.look(k123, s103)) {
                                        zf::Acc acc107(st);
                                        for (zf::Arcs it104(st, t100); it104.next();) {
                                          rt.tick();
                                          const zf::Label h105 = it104.label;
                                          const zf::S t106 = it104.target;
                                          zf::S s109;
                                          zf::Key k122(-1389671835);
                                          k122.add(1525420291);
                                          k122.add(t106);
                                          k122.add(p91);
                                          if (!rt.look(k122, s109)) {
                                            zf::Acc acc113(st);
                                            for (zf::Arcs it110(st, t106); it110.next();) {
                                              rt.tick();
                                              const zf::Label h111 = it110.label;
                                              const zf::S t112 = it110.target;
                                              zf::S s115;
                                              zf::Key k121(115991780);
                                              k121.add(-1055761811);
                                              k121.add(t112);
                                              k121.add(p91);
                                              if (!rt.look(k121, s115)) {
                                                zf::Acc acc119(st);
                                                for (zf::Arcs it116(st, t112); it116.next();) {
                                                rt.tick();
                                                const zf::Label h117 = it116.label;
                                                const zf::S t118 = it116.target;
                                                const zf::S r120 = zf::mat(st, zf::single(st, p91));
                                                acc119.add(r120);
                                                }
                                                s115 = acc119.done();
                                                rt.keep(k121, s115);
                                              }
                                              const zf::S r114 = s115;
                                              acc113.add(r114);
                                            }
                                            s109 = acc113.done();
                                            rt.keep(k122, s109);
                                          }
                                          const zf::S r108 = s109;
                                          acc107.add(r108);
                                        }
                                        s103 = acc107.done();
                                        rt.keep(k123, s103);
                                      }
                                      const zf::S r102 = s103;
                                      acc101.add(r102);
                                    }
                                    s96 = acc101.done();
                                    rt.keep(k124, s96);
                                  }
                                  const zf::S r49 = zf::mat(st, zf::sub(zf::base(s50), zf::base(s96)));
                                  acc48.add(r49);
                                }
                                s44 = acc48.done();
                                rt.keep(k125, s44);
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                            rt.keep(k126, s38);
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                        rt.keep(k127, s32);
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                    rt.keep(k128, s26);
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
                rt.keep(k129, s20);
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
            rt.keep(k130, s14);
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
        rt.keep(k131, s8);
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s1 = acc6.done();
  }
  zf::S s133;
  {
    zf::Acc acc137(st);
    for (zf::Arcs it134(st, s2); it134.next();) {
      rt.tick();
      const zf::Label h135 = it134.label;
      const zf::S t136 = it134.target;
      const zf::Path hp181 = zf::Path::one(h135);
      zf::S s139;
      zf::Key k202(-1969839952);
      k202.add(-521283271);
      k202.add(t136);
      k202.add(hp181);
      if (!rt.look(k202, s139)) {
        zf::Acc acc143(st);
        for (zf::Arcs it140(st, t136); it140.next();) {
          rt.tick();
          const zf::Label h141 = it140.label;
          const zf::S t142 = it140.target;
          const zf::Path hp182 = zf::Path::one(h141);
          const zf::Path p183 = zf::Path::cat(hp181, hp182);
          zf::S s145;
          zf::Key k201(-255135649);
          k201.add(-470634083);
          k201.add(t142);
          k201.add(p183);
          if (!rt.look(k201, s145)) {
            zf::Acc acc149(st);
            for (zf::Arcs it146(st, t142); it146.next();) {
              rt.tick();
              const zf::Label h147 = it146.label;
              const zf::S t148 = it146.target;
              const zf::Path hp184 = zf::Path::one(h147);
              const zf::Path p185 = zf::Path::cat(p183, hp184);
              zf::S s151;
              zf::Key k200(1324320713);
              k200.add(-2067615095);
              k200.add(t148);
              k200.add(p185);
              if (!rt.look(k200, s151)) {
                zf::Acc acc155(st);
                for (zf::Arcs it152(st, t148); it152.next();) {
                  rt.tick();
                  const zf::Label h153 = it152.label;
                  const zf::S t154 = it152.target;
                  const zf::Path hp186 = zf::Path::one(h153);
                  const zf::Path p187 = zf::Path::cat(p185, hp186);
                  zf::S s157;
                  zf::Key k199(383012868);
                  k199.add(-1890401549);
                  k199.add(t154);
                  k199.add(p187);
                  if (!rt.look(k199, s157)) {
                    zf::Acc acc161(st);
                    for (zf::Arcs it158(st, t154); it158.next();) {
                      rt.tick();
                      const zf::Label h159 = it158.label;
                      const zf::S t160 = it158.target;
                      const zf::Path hp188 = zf::Path::one(h159);
                      zf::S s163;
                      zf::Key k198(-1789598639);
                      k198.add(-558909167);
                      k198.add(t160);
                      k198.add(hp188);
                      k198.add(p187);
                      if (!rt.look(k198, s163)) {
                        zf::Acc acc167(st);
                        for (zf::Arcs it164(st, t160); it164.next();) {
                          rt.tick();
                          const zf::Label h165 = it164.label;
                          const zf::S t166 = it164.target;
                          const zf::Path hp189 = zf::Path::one(h165);
                          const zf::Path p190 = zf::Path::cat(hp188, hp189);
                          zf::S s169;
                          zf::Key k197(716673794);
                          k197.add(-834959708);
                          k197.add(t166);
                          k197.add(p190);
                          k197.add(p187);
                          if (!rt.look(k197, s169)) {
                            zf::Acc acc173(st);
                            for (zf::Arcs it170(st, t166); it170.next();) {
                              rt.tick();
                              const zf::Label h171 = it170.label;
                              const zf::S t172 = it170.target;
                              const zf::Path hp191 = zf::Path::one(h171);
                              const zf::Path p192 = zf::Path::cat(p190, hp191);
                              zf::S s175;
                              zf::Key k196(2033664657);
                              k196.add(-2123210589);
                              k196.add(t172);
                              k196.add(p192);
                              k196.add(p187);
                              if (!rt.look(k196, s175)) {
                                zf::Acc acc179(st);
                                for (zf::Arcs it176(st, t172); it176.next();) {
                                  rt.tick();
                                  const zf::Label h177 = it176.label;
                                  const zf::S t178 = it176.target;
                                  const zf::Path hp193 = zf::Path::one(h177);
                                  const zf::Path p194 = zf::Path::cat(p192, hp193);
                                  const zf::S s195 = r0(rt, p187, p194);
                                  const zf::S r180 = s195;
                                  acc179.add(r180);
                                }
                                s175 = acc179.done();
                                rt.keep(k196, s175);
                              }
                              const zf::S r174 = s175;
                              acc173.add(r174);
                            }
                            s169 = acc173.done();
                            rt.keep(k197, s169);
                          }
                          const zf::S r168 = s169;
                          acc167.add(r168);
                        }
                        s163 = acc167.done();
                        rt.keep(k198, s163);
                      }
                      const zf::S r162 = s163;
                      acc161.add(r162);
                    }
                    s157 = acc161.done();
                    rt.keep(k199, s157);
                  }
                  const zf::S r156 = s157;
                  acc155.add(r156);
                }
                s151 = acc155.done();
                rt.keep(k200, s151);
              }
              const zf::S r150 = s151;
              acc149.add(r150);
            }
            s145 = acc149.done();
            rt.keep(k201, s145);
          }
          const zf::S r144 = s145;
          acc143.add(r144);
        }
        s139 = acc143.done();
        rt.keep(k202, s139);
      }
      const zf::S r138 = s139;
      acc137.add(r138);
    }
    s133 = acc137.done();
  }
  zf::S s132;
  {
    zf::Acc acc206(st);
    for (zf::Arcs it203(st, s133); it203.next();) {
      rt.tick();
      const zf::Label h204 = it203.label;
      const zf::S t205 = it203.target;
      const zf::Path hp251 = zf::Path::one(h204);
      zf::S s208;
      zf::Key k331(766163819);
      k331.add(287743115);
      k331.add(t205);
      k331.add(hp251);
      k331.add(s2);
      if (!rt.look(k331, s208)) {
        zf::Acc acc212(st);
        for (zf::Arcs it209(st, t205); it209.next();) {
          rt.tick();
          const zf::Label h210 = it209.label;
          const zf::S t211 = it209.target;
          const zf::Path hp252 = zf::Path::one(h210);
          const zf::Path p253 = zf::Path::cat(hp251, hp252);
          zf::S s214;
          zf::Key k330(-92350498);
          k330.add(-1678489693);
          k330.add(t211);
          k330.add(p253);
          k330.add(s2);
          if (!rt.look(k330, s214)) {
            zf::Acc acc218(st);
            for (zf::Arcs it215(st, t211); it215.next();) {
              rt.tick();
              const zf::Label h216 = it215.label;
              const zf::S t217 = it215.target;
              const zf::Path hp254 = zf::Path::one(h216);
              const zf::Path p255 = zf::Path::cat(p253, hp254);
              zf::S s220;
              zf::Key k329(-1862002516);
              k329.add(691128939);
              k329.add(t217);
              k329.add(p255);
              k329.add(s2);
              if (!rt.look(k329, s220)) {
                zf::Acc acc224(st);
                for (zf::Arcs it221(st, t217); it221.next();) {
                  rt.tick();
                  const zf::Label h222 = it221.label;
                  const zf::S t223 = it221.target;
                  const zf::Path hp256 = zf::Path::one(h222);
                  const zf::Path p257 = zf::Path::cat(p255, hp256);
                  zf::S s226;
                  zf::Key k328(1651072372);
                  k328.add(160835959);
                  k328.add(t223);
                  k328.add(p257);
                  k328.add(s2);
                  if (!rt.look(k328, s226)) {
                    zf::Acc acc230(st);
                    for (zf::Arcs it227(st, t223); it227.next();) {
                      rt.tick();
                      const zf::Label h228 = it227.label;
                      const zf::S t229 = it227.target;
                      const zf::Path hp258 = zf::Path::one(h228);
                      zf::S s232;
                      zf::Key k327(801033479);
                      k327.add(297523857);
                      k327.add(t229);
                      k327.add(hp258);
                      k327.add(p257);
                      k327.add(s2);
                      if (!rt.look(k327, s232)) {
                        zf::Acc acc236(st);
                        for (zf::Arcs it233(st, t229); it233.next();) {
                          rt.tick();
                          const zf::Label h234 = it233.label;
                          const zf::S t235 = it233.target;
                          const zf::Path hp259 = zf::Path::one(h234);
                          const zf::Path p260 = zf::Path::cat(hp258, hp259);
                          zf::S s238;
                          zf::Key k326(343107359);
                          k326.add(511822706);
                          k326.add(t235);
                          k326.add(p260);
                          k326.add(p257);
                          k326.add(s2);
                          if (!rt.look(k326, s238)) {
                            zf::Acc acc242(st);
                            for (zf::Arcs it239(st, t235); it239.next();) {
                              rt.tick();
                              const zf::Label h240 = it239.label;
                              const zf::S t241 = it239.target;
                              const zf::Path hp261 = zf::Path::one(h240);
                              const zf::Path p262 = zf::Path::cat(p260, hp261);
                              zf::S s244;
                              zf::Key k325(1481162382);
                              k325.add(625917893);
                              k325.add(t241);
                              k325.add(p262);
                              k325.add(p257);
                              k325.add(s2);
                              if (!rt.look(k325, s244)) {
                                zf::Acc acc248(st);
                                for (zf::Arcs it245(st, t241); it245.next();) {
                                  rt.tick();
                                  const zf::Label h246 = it245.label;
                                  const zf::S t247 = it245.target;
                                  const zf::Path hp263 = zf::Path::one(h246);
                                  const zf::Path p264 = zf::Path::cat(p262, hp263);
                                  const zf::S s265 = r0(rt, p257, p264);
                                  const zf::S s266 = zf::mat(st, zf::inter(zf::base(s265), zf::base(s2)));
                                  const zf::S s267 = st.range(s266, 3, 4);
                                  const zf::Path p291 = zf::Path::cat(p257, p264);
                                  zf::S s250;
                                  zf::Key k295(1649891696);
                                  k295.add(1047459317);
                                  k295.add(s267);
                                  k295.add(p291);
                                  if (!rt.look(k295, s250)) {
                                    zf::Acc acc271(st);
                                    for (zf::Arcs it268(st, s267); it268.next();) {
                                      rt.tick();
                                      const zf::Label h269 = it268.label;
                                      const zf::S t270 = it268.target;
                                      zf::S s273;
                                      zf::Key k294(-1472732020);
                                      k294.add(418655975);
                                      k294.add(t270);
                                      k294.add(p291);
                                      if (!rt.look(k294, s273)) {
                                        zf::Acc acc277(st);
                                        for (zf::Arcs it274(st, t270); it274.next();) {
                                          rt.tick();
                                          const zf::Label h275 = it274.label;
                                          const zf::S t276 = it274.target;
                                          zf::S s279;
                                          zf::Key k293(-1389671835);
                                          k293.add(1525420291);
                                          k293.add(t276);
                                          k293.add(p291);
                                          if (!rt.look(k293, s279)) {
                                            zf::Acc acc283(st);
                                            for (zf::Arcs it280(st, t276); it280.next();) {
                                              rt.tick();
                                              const zf::Label h281 = it280.label;
                                              const zf::S t282 = it280.target;
                                              zf::S s285;
                                              zf::Key k292(115991780);
                                              k292.add(-1055761811);
                                              k292.add(t282);
                                              k292.add(p291);
                                              if (!rt.look(k292, s285)) {
                                                zf::Acc acc289(st);
                                                for (zf::Arcs it286(st, t282); it286.next();) {
                                                rt.tick();
                                                const zf::Label h287 = it286.label;
                                                const zf::S t288 = it286.target;
                                                const zf::S r290 = zf::mat(st, zf::single(st, p291));
                                                acc289.add(r290);
                                                }
                                                s285 = acc289.done();
                                                rt.keep(k292, s285);
                                              }
                                              const zf::S r284 = s285;
                                              acc283.add(r284);
                                            }
                                            s279 = acc283.done();
                                            rt.keep(k293, s279);
                                          }
                                          const zf::S r278 = s279;
                                          acc277.add(r278);
                                        }
                                        s273 = acc277.done();
                                        rt.keep(k294, s273);
                                      }
                                      const zf::S r272 = s273;
                                      acc271.add(r272);
                                    }
                                    s250 = acc271.done();
                                    rt.keep(k295, s250);
                                  }
                                  const zf::S s297 = st.range(s266, 4, 5);
                                  zf::S s296;
                                  zf::Key k324(-260979841);
                                  k324.add(2127246625);
                                  k324.add(s297);
                                  k324.add(p291);
                                  if (!rt.look(k324, s296)) {
                                    zf::Acc acc301(st);
                                    for (zf::Arcs it298(st, s297); it298.next();) {
                                      rt.tick();
                                      const zf::Label h299 = it298.label;
                                      const zf::S t300 = it298.target;
                                      zf::S s303;
                                      zf::Key k323(248099233);
                                      k323.add(1841465476);
                                      k323.add(t300);
                                      k323.add(p291);
                                      if (!rt.look(k323, s303)) {
                                        zf::Acc acc307(st);
                                        for (zf::Arcs it304(st, t300); it304.next();) {
                                          rt.tick();
                                          const zf::Label h305 = it304.label;
                                          const zf::S t306 = it304.target;
                                          zf::S s309;
                                          zf::Key k322(-1971484836);
                                          k322.add(-1370352706);
                                          k322.add(t306);
                                          k322.add(p291);
                                          if (!rt.look(k322, s309)) {
                                            zf::Acc acc313(st);
                                            for (zf::Arcs it310(st, t306); it310.next();) {
                                              rt.tick();
                                              const zf::Label h311 = it310.label;
                                              const zf::S t312 = it310.target;
                                              zf::S s315;
                                              zf::Key k321(115991780);
                                              k321.add(-1055761811);
                                              k321.add(t312);
                                              k321.add(p291);
                                              if (!rt.look(k321, s315)) {
                                                zf::Acc acc319(st);
                                                for (zf::Arcs it316(st, t312); it316.next();) {
                                                rt.tick();
                                                const zf::Label h317 = it316.label;
                                                const zf::S t318 = it316.target;
                                                const zf::S r320 = zf::mat(st, zf::single(st, p291));
                                                acc319.add(r320);
                                                }
                                                s315 = acc319.done();
                                                rt.keep(k321, s315);
                                              }
                                              const zf::S r314 = s315;
                                              acc313.add(r314);
                                            }
                                            s309 = acc313.done();
                                            rt.keep(k322, s309);
                                          }
                                          const zf::S r308 = s309;
                                          acc307.add(r308);
                                        }
                                        s303 = acc307.done();
                                        rt.keep(k323, s303);
                                      }
                                      const zf::S r302 = s303;
                                      acc301.add(r302);
                                    }
                                    s296 = acc301.done();
                                    rt.keep(k324, s296);
                                  }
                                  const zf::S r249 = zf::mat(st, zf::sub(zf::base(s250), zf::base(s296)));
                                  acc248.add(r249);
                                }
                                s244 = acc248.done();
                                rt.keep(k325, s244);
                              }
                              const zf::S r243 = s244;
                              acc242.add(r243);
                            }
                            s238 = acc242.done();
                            rt.keep(k326, s238);
                          }
                          const zf::S r237 = s238;
                          acc236.add(r237);
                        }
                        s232 = acc236.done();
                        rt.keep(k327, s232);
                      }
                      const zf::S r231 = s232;
                      acc230.add(r231);
                    }
                    s226 = acc230.done();
                    rt.keep(k328, s226);
                  }
                  const zf::S r225 = s226;
                  acc224.add(r225);
                }
                s220 = acc224.done();
                rt.keep(k329, s220);
              }
              const zf::S r219 = s220;
              acc218.add(r219);
            }
            s214 = acc218.done();
            rt.keep(k330, s214);
          }
          const zf::S r213 = s214;
          acc212.add(r213);
        }
        s208 = acc212.done();
        rt.keep(k331, s208);
      }
      const zf::S r207 = s208;
      acc206.add(r207);
    }
    s132 = acc206.done();
  }
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s1), zf::base(s132)), K[0]));
}
}

static const zf::Program programs[] = {
  {"fd8b2131de048fb568c3", &p0::run, 1, 3, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
