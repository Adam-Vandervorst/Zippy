// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 6712f3b0b6d4e7584317
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04.00.01.02"
//   K[1] = "04"
//   K[2] = "05"
//   K[3] = "06"
//   K[4] = "07"
//   K[5] = "04.06"
//   K[6] = "04.05"
//   K[7] = "05.07"
//   K[8] = "05.04"
//   K[9] = "06.04"
//   K[10] = "06.07"
//   K[11] = "07.05"
//   K[12] = "07.06"
//   K[13] = "04.03"
//   K[14] = ""
//   K[15] = "05.03"
//   K[16] = "06.03"
//   K[17] = "07.03"
//   L[0] = a literal, 2 paths
//   L[1] = a literal, 2 paths
//   L[2] = a literal, 2 paths
//   L[3] = a literal, 2 paths
//   L[4] = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 07-interned1.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = zf::mat(st, zf::single(st, K[0]));
  const zf::S s12 = zf::mat(st, zf::single(st, K[1]));
  const zf::S s13 = zf::mat(st, zf::single(st, K[2]));
  const zf::S s14 = zf::mat(st, zf::single(st, K[3]));
  const zf::S s15 = zf::mat(st, zf::single(st, K[4]));
  const zf::S s17 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[0]), K[5])), zf::mat(st, zf::wrap(zf::base(L[1]), K[6])), zf::mat(st, zf::wrap(zf::base(L[2]), K[7])), zf::mat(st, zf::wrap(zf::base(L[1]), K[8])), zf::mat(st, zf::wrap(zf::base(L[0]), K[9])), zf::mat(st, zf::wrap(zf::base(L[3]), K[10])), zf::mat(st, zf::wrap(zf::base(L[2]), K[11])), zf::mat(st, zf::wrap(zf::base(L[3]), K[12]))}));
  zf::S s16;
  {
    zf::Acc acc21(st);
    for (zf::Arcs it18(st, s17); it18.next();) {
      rt.tick();
      const zf::Label h19 = it18.label;
      const zf::S t20 = it18.target;
      const zf::Path hp37 = zf::Path::one(h19);
      zf::S s23;
      zf::Key k40(916720639);
      k40.add(-1638721512);
      k40.add(t20);
      k40.add(hp37);
      if (!rt.look(k40, s23)) {
        zf::Acc acc27(st);
        for (zf::Arcs it24(st, t20); it24.next();) {
          rt.tick();
          const zf::Label h25 = it24.label;
          const zf::S t26 = it24.target;
          zf::S s29;
          zf::Key k36(527364176);
          k36.add(1061315603);
          k36.add(t26);
          if (!rt.look(k36, s29)) {
            zf::Acc acc33(st);
            for (zf::Arcs it30(st, t26); it30.next();) {
              rt.tick();
              const zf::Label h31 = it30.label;
              const zf::S t32 = it30.target;
              const zf::Path hp35 = zf::Path::one(h31);
              const zf::S r34 = zf::mat(st, zf::single(st, hp35));
              acc33.add(r34);
            }
            s29 = acc33.done();
            rt.keep(k36, s29);
          }
          const zf::Path hp38 = zf::Path::one(h25);
          const zf::Path p39 = zf::Path::cat(hp37, hp38);
          const zf::S r28 = zf::mat(st, zf::wrap(zf::uni(zf::raf(st, zf::base(L[4]), zf::base(s29)), zf::base(t26)), p39));
          acc27.add(r28);
        }
        s23 = acc27.done();
        rt.keep(k40, s23);
      }
      const zf::S r22 = s23;
      acc21.add(r22);
    }
    s16 = acc21.done();
  }
  const zf::S s41 = zf::mat(st, zf::single(st, K[13]));
  const zf::S s42 = zf::mat(st, zf::single(st, K[15]));
  const zf::S s43 = zf::mat(st, zf::single(st, K[16]));
  const zf::S s44 = zf::mat(st, zf::single(st, K[17]));
  zf::S s1;
  {
    zf::S cur3 = s2;
    for (;;) {
      rt.tick();
      zf::S s5;
      zf::Key k280(-1472180582);
      k280.add(219660635);
      k280.add(cur3);
      k280.add(s12);
      k280.add(s13);
      k280.add(s14);
      k280.add(s15);
      k280.add(s16);
      k280.add(s41);
      k280.add(s42);
      k280.add(s43);
      k280.add(s44);
      if (!rt.look(k280, s5)) {
        zf::Acc acc9(st);
        for (zf::Arcs it6(st, cur3); it6.next();) {
          rt.tick();
          const zf::Label h7 = it6.label;
          const zf::S t8 = it6.target;
          zf::Key k11(-1472180582);
          k11.add(-219660636);
          k11.add(h7);
          k11.add(t8);
          k11.add(s12);
          k11.add(s13);
          k11.add(s14);
          k11.add(s15);
          k11.add(s16);
          k11.add(s41);
          k11.add(s42);
          k11.add(s43);
          k11.add(s44);
          zf::S r10;
          if (!rt.look(k11, r10)) {
            const zf::Path hp52 = zf::Path::one(h7);
            const zf::S s53 = zf::mat(st, zf::single(st, hp52));
            const zf::S s54 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s53), zf::base(s12))));
            const zf::S s55 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s53), zf::base(s13))));
            const zf::S s56 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s53), zf::base(s14))));
            const zf::S s57 = zf::mat(st, zf::tails_union(st, zf::inter(zf::base(s53), zf::base(s15))));
            const zf::S s58 = st.unwrap(s16, hp52);
            zf::S s45;
            zf::Key k279(-933209792);
            k279.add(-772322472);
            k279.add(t8);
            k279.add(s41);
            k279.add(s54);
            k279.add(s42);
            k279.add(s55);
            k279.add(s43);
            k279.add(s56);
            k279.add(s44);
            k279.add(s57);
            k279.add(s58);
            k279.add(hp52);
            k279.add(s16);
            k279.add(s12);
            k279.add(s13);
            k279.add(s14);
            k279.add(s15);
            if (!rt.look(k279, s45)) {
              zf::Acc acc49(st);
              for (zf::Arcs it46(st, t8); it46.next();) {
                rt.tick();
                const zf::Label h47 = it46.label;
                const zf::S t48 = it46.target;
                zf::Key k51(-933209792);
                k51.add(772322471);
                k51.add(h47);
                k51.add(t48);
                k51.add(s41);
                k51.add(s54);
                k51.add(s42);
                k51.add(s55);
                k51.add(s43);
                k51.add(s56);
                k51.add(s44);
                k51.add(s57);
                k51.add(s58);
                k51.add(hp52);
                k51.add(s16);
                k51.add(s12);
                k51.add(s13);
                k51.add(s14);
                k51.add(s15);
                zf::S r50;
                if (!rt.look(k51, r50)) {
                  const zf::Path hp66 = zf::Path::one(h47);
                  zf::S s59;
                  zf::Key k278(1183185609);
                  k278.add(-1515154840);
                  k278.add(t48);
                  k278.add(hp66);
                  k278.add(s41);
                  k278.add(s54);
                  k278.add(s42);
                  k278.add(s55);
                  k278.add(s43);
                  k278.add(s56);
                  k278.add(s44);
                  k278.add(s57);
                  k278.add(s58);
                  k278.add(hp52);
                  k278.add(s16);
                  k278.add(s12);
                  k278.add(s13);
                  k278.add(s14);
                  k278.add(s15);
                  if (!rt.look(k278, s59)) {
                    zf::Acc acc63(st);
                    for (zf::Arcs it60(st, t48); it60.next();) {
                      rt.tick();
                      const zf::Label h61 = it60.label;
                      const zf::S t62 = it60.target;
                      zf::Key k65(1183185609);
                      k65.add(1515154839);
                      k65.add(h61);
                      k65.add(t62);
                      k65.add(hp66);
                      k65.add(s41);
                      k65.add(s54);
                      k65.add(s42);
                      k65.add(s55);
                      k65.add(s43);
                      k65.add(s56);
                      k65.add(s44);
                      k65.add(s57);
                      k65.add(s58);
                      k65.add(hp52);
                      k65.add(s16);
                      k65.add(s12);
                      k65.add(s13);
                      k65.add(s14);
                      k65.add(s15);
                      zf::S r64;
                      if (!rt.look(k65, r64)) {
                        const zf::Path hp74 = zf::Path::one(h61);
                        const zf::Path p75 = zf::Path::cat(hp66, hp74);
                        zf::S s67;
                        zf::Key k277(779059406);
                        k277.add(-1582594799);
                        k277.add(t62);
                        k277.add(p75);
                        k277.add(s41);
                        k277.add(s54);
                        k277.add(s42);
                        k277.add(s55);
                        k277.add(s43);
                        k277.add(s56);
                        k277.add(s44);
                        k277.add(s57);
                        k277.add(s58);
                        k277.add(hp52);
                        k277.add(s16);
                        k277.add(s12);
                        k277.add(s13);
                        k277.add(s14);
                        k277.add(s15);
                        if (!rt.look(k277, s67)) {
                          zf::Acc acc71(st);
                          for (zf::Arcs it68(st, t62); it68.next();) {
                            rt.tick();
                            const zf::Label h69 = it68.label;
                            const zf::S t70 = it68.target;
                            zf::Key k73(779059406);
                            k73.add(1582594798);
                            k73.add(h69);
                            k73.add(t70);
                            k73.add(p75);
                            k73.add(s41);
                            k73.add(s54);
                            k73.add(s42);
                            k73.add(s55);
                            k73.add(s43);
                            k73.add(s56);
                            k73.add(s44);
                            k73.add(s57);
                            k73.add(s58);
                            k73.add(hp52);
                            k73.add(s16);
                            k73.add(s12);
                            k73.add(s13);
                            k73.add(s14);
                            k73.add(s15);
                            zf::S r72;
                            if (!rt.look(k73, r72)) {
                              const zf::Path hp79 = zf::Path::one(h69);
                              const zf::Path p80 = zf::Path::cat(p75, hp79);
                              const zf::S s81 = zf::mat(st, zf::single(st, p80));
                              zf::S s78;
                              zf::Key k117(1882532071);
                              k117.add(348365392);
                              k117.add(s81);
                              k117.add(s41);
                              if (!rt.look(k117, s78)) {
                                zf::Acc acc85(st);
                                for (zf::Arcs it82(st, s81); it82.next();) {
                                  rt.tick();
                                  const zf::Label h83 = it82.label;
                                  const zf::S t84 = it82.target;
                                  zf::Key k87(1882532071);
                                  k87.add(-348365393);
                                  k87.add(h83);
                                  k87.add(t84);
                                  k87.add(s41);
                                  zf::S r86;
                                  if (!rt.look(k87, r86)) {
                                    const zf::Path hp95 = zf::Path::one(h83);
                                    const zf::S s96 = zf::mat(st, zf::uni(zf::base(s41), zf::wrap(zf::single(st, hp95), K[2])));
                                    zf::S s88;
                                    zf::Key k116(1356395641);
                                    k116.add(-1916772478);
                                    k116.add(t84);
                                    k116.add(s96);
                                    if (!rt.look(k116, s88)) {
                                      zf::Acc acc92(st);
                                      for (zf::Arcs it89(st, t84); it89.next();) {
                                        rt.tick();
                                        const zf::Label h90 = it89.label;
                                        const zf::S t91 = it89.target;
                                        zf::Key k94(1356395641);
                                        k94.add(1916772477);
                                        k94.add(h90);
                                        k94.add(t91);
                                        k94.add(s96);
                                        zf::S r93;
                                        if (!rt.look(k94, r93)) {
                                          zf::S s97;
                                          zf::Key k105(570931615);
                                          k105.add(-1063496484);
                                          k105.add(t91);
                                          if (!rt.look(k105, s97)) {
                                            zf::Acc acc101(st);
                                            for (zf::Arcs it98(st, t91); it98.next();) {
                                              rt.tick();
                                              const zf::Label h99 = it98.label;
                                              const zf::S t100 = it98.target;
                                              zf::Key k103(570931615);
                                              k103.add(1063496483);
                                              k103.add(h99);
                                              k103.add(t100);
                                              zf::S r102;
                                              if (!rt.look(k103, r102)) {
                                                const zf::Path hp104 = zf::Path::one(h99);
                                                r102 = zf::mat(st, zf::wrap(zf::single(st, hp104), K[4]));
                                                rt.keep(k103, r102);
                                              }
                                              acc101.add(r102);
                                            }
                                            s97 = acc101.done();
                                            rt.keep(k105, s97);
                                          }
                                          const zf::S s107 = st.range(t91, -1, 0);
                                          zf::S s106;
                                          zf::Key k114(2009170433);
                                          k114.add(-1400416045);
                                          k114.add(s107);
                                          if (!rt.look(k114, s106)) {
                                            zf::Acc acc111(st);
                                            for (zf::Arcs it108(st, s107); it108.next();) {
                                              rt.tick();
                                              const zf::Label h109 = it108.label;
                                              const zf::S t110 = it108.target;
                                              zf::Key k113(2009170433);
                                              k113.add(1400416044);
                                              k113.add(h109);
                                              k113.add(t110);
                                              zf::S r112;
                                              if (!rt.look(k113, r112)) {
                                                r112 = zf::mat(st, zf::single(st, K[14]));
                                                rt.keep(k113, r112);
                                              }
                                              acc111.add(r112);
                                            }
                                            s106 = acc111.done();
                                            rt.keep(k114, s106);
                                          }
                                          const zf::Path hp115 = zf::Path::one(h90);
                                          r93 = zf::mat(st, zf::uni(zf::base(s97), zf::cat(zf::base(s106), zf::mat(st, zf::uni(zf::base(s96), zf::wrap(zf::single(st, hp115), K[3]))))));
                                          rt.keep(k94, r93);
                                        }
                                        acc92.add(r93);
                                      }
                                      s88 = acc92.done();
                                      rt.keep(k116, s88);
                                    }
                                    r86 = s88;
                                    rt.keep(k87, r86);
                                  }
                                  acc85.add(r86);
                                }
                                s78 = acc85.done();
                                rt.keep(k117, s78);
                              }
                              zf::S s118;
                              zf::Key k154(809850711);
                              k154.add(541336550);
                              k154.add(s81);
                              k154.add(s42);
                              if (!rt.look(k154, s118)) {
                                zf::Acc acc122(st);
                                for (zf::Arcs it119(st, s81); it119.next();) {
                                  rt.tick();
                                  const zf::Label h120 = it119.label;
                                  const zf::S t121 = it119.target;
                                  zf::Key k124(809850711);
                                  k124.add(-541336551);
                                  k124.add(h120);
                                  k124.add(t121);
                                  k124.add(s42);
                                  zf::S r123;
                                  if (!rt.look(k124, r123)) {
                                    const zf::Path hp132 = zf::Path::one(h120);
                                    const zf::S s133 = zf::mat(st, zf::uni(zf::base(s42), zf::wrap(zf::single(st, hp132), K[1])));
                                    zf::S s125;
                                    zf::Key k153(-1353983483);
                                    k153.add(-1204097403);
                                    k153.add(t121);
                                    k153.add(s133);
                                    if (!rt.look(k153, s125)) {
                                      zf::Acc acc129(st);
                                      for (zf::Arcs it126(st, t121); it126.next();) {
                                        rt.tick();
                                        const zf::Label h127 = it126.label;
                                        const zf::S t128 = it126.target;
                                        zf::Key k131(-1353983483);
                                        k131.add(1204097402);
                                        k131.add(h127);
                                        k131.add(t128);
                                        k131.add(s133);
                                        zf::S r130;
                                        if (!rt.look(k131, r130)) {
                                          zf::S s134;
                                          zf::Key k142(1719580363);
                                          k142.add(-514408714);
                                          k142.add(t128);
                                          if (!rt.look(k142, s134)) {
                                            zf::Acc acc138(st);
                                            for (zf::Arcs it135(st, t128); it135.next();) {
                                              rt.tick();
                                              const zf::Label h136 = it135.label;
                                              const zf::S t137 = it135.target;
                                              zf::Key k140(1719580363);
                                              k140.add(514408713);
                                              k140.add(h136);
                                              k140.add(t137);
                                              zf::S r139;
                                              if (!rt.look(k140, r139)) {
                                                const zf::Path hp141 = zf::Path::one(h136);
                                                r139 = zf::mat(st, zf::wrap(zf::single(st, hp141), K[4]));
                                                rt.keep(k140, r139);
                                              }
                                              acc138.add(r139);
                                            }
                                            s134 = acc138.done();
                                            rt.keep(k142, s134);
                                          }
                                          const zf::S s144 = st.range(t128, -1, 0);
                                          zf::S s143;
                                          zf::Key k151(2009170433);
                                          k151.add(-1400416045);
                                          k151.add(s144);
                                          if (!rt.look(k151, s143)) {
                                            zf::Acc acc148(st);
                                            for (zf::Arcs it145(st, s144); it145.next();) {
                                              rt.tick();
                                              const zf::Label h146 = it145.label;
                                              const zf::S t147 = it145.target;
                                              zf::Key k150(2009170433);
                                              k150.add(1400416044);
                                              k150.add(h146);
                                              k150.add(t147);
                                              zf::S r149;
                                              if (!rt.look(k150, r149)) {
                                                r149 = zf::mat(st, zf::single(st, K[14]));
                                                rt.keep(k150, r149);
                                              }
                                              acc148.add(r149);
                                            }
                                            s143 = acc148.done();
                                            rt.keep(k151, s143);
                                          }
                                          const zf::Path hp152 = zf::Path::one(h127);
                                          r130 = zf::mat(st, zf::uni(zf::base(s134), zf::cat(zf::base(s143), zf::mat(st, zf::uni(zf::base(s133), zf::wrap(zf::single(st, hp152), K[3]))))));
                                          rt.keep(k131, r130);
                                        }
                                        acc129.add(r130);
                                      }
                                      s125 = acc129.done();
                                      rt.keep(k153, s125);
                                    }
                                    r123 = s125;
                                    rt.keep(k124, r123);
                                  }
                                  acc122.add(r123);
                                }
                                s118 = acc122.done();
                                rt.keep(k154, s118);
                              }
                              zf::S s155;
                              zf::Key k191(1503044386);
                              k191.add(1212815942);
                              k191.add(s81);
                              k191.add(s43);
                              if (!rt.look(k191, s155)) {
                                zf::Acc acc159(st);
                                for (zf::Arcs it156(st, s81); it156.next();) {
                                  rt.tick();
                                  const zf::Label h157 = it156.label;
                                  const zf::S t158 = it156.target;
                                  zf::Key k161(1503044386);
                                  k161.add(-1212815943);
                                  k161.add(h157);
                                  k161.add(t158);
                                  k161.add(s43);
                                  zf::S r160;
                                  if (!rt.look(k161, r160)) {
                                    const zf::Path hp169 = zf::Path::one(h157);
                                    const zf::S s170 = zf::mat(st, zf::uni(zf::base(s43), zf::wrap(zf::single(st, hp169), K[1])));
                                    zf::S s162;
                                    zf::Key k190(1494800172);
                                    k190.add(-1518192574);
                                    k190.add(t158);
                                    k190.add(s170);
                                    if (!rt.look(k190, s162)) {
                                      zf::Acc acc166(st);
                                      for (zf::Arcs it163(st, t158); it163.next();) {
                                        rt.tick();
                                        const zf::Label h164 = it163.label;
                                        const zf::S t165 = it163.target;
                                        zf::Key k168(1494800172);
                                        k168.add(1518192573);
                                        k168.add(h164);
                                        k168.add(t165);
                                        k168.add(s170);
                                        zf::S r167;
                                        if (!rt.look(k168, r167)) {
                                          zf::S s171;
                                          zf::Key k179(-1426738186);
                                          k179.add(34679056);
                                          k179.add(t165);
                                          if (!rt.look(k179, s171)) {
                                            zf::Acc acc175(st);
                                            for (zf::Arcs it172(st, t165); it172.next();) {
                                              rt.tick();
                                              const zf::Label h173 = it172.label;
                                              const zf::S t174 = it172.target;
                                              zf::Key k177(-1426738186);
                                              k177.add(-34679057);
                                              k177.add(h173);
                                              k177.add(t174);
                                              zf::S r176;
                                              if (!rt.look(k177, r176)) {
                                                const zf::Path hp178 = zf::Path::one(h173);
                                                r176 = zf::mat(st, zf::wrap(zf::single(st, hp178), K[4]));
                                                rt.keep(k177, r176);
                                              }
                                              acc175.add(r176);
                                            }
                                            s171 = acc175.done();
                                            rt.keep(k179, s171);
                                          }
                                          const zf::S s181 = st.range(t165, -1, 0);
                                          zf::S s180;
                                          zf::Key k188(2009170433);
                                          k188.add(-1400416045);
                                          k188.add(s181);
                                          if (!rt.look(k188, s180)) {
                                            zf::Acc acc185(st);
                                            for (zf::Arcs it182(st, s181); it182.next();) {
                                              rt.tick();
                                              const zf::Label h183 = it182.label;
                                              const zf::S t184 = it182.target;
                                              zf::Key k187(2009170433);
                                              k187.add(1400416044);
                                              k187.add(h183);
                                              k187.add(t184);
                                              zf::S r186;
                                              if (!rt.look(k187, r186)) {
                                                r186 = zf::mat(st, zf::single(st, K[14]));
                                                rt.keep(k187, r186);
                                              }
                                              acc185.add(r186);
                                            }
                                            s180 = acc185.done();
                                            rt.keep(k188, s180);
                                          }
                                          const zf::Path hp189 = zf::Path::one(h164);
                                          r167 = zf::mat(st, zf::uni(zf::base(s171), zf::cat(zf::base(s180), zf::mat(st, zf::uni(zf::base(s170), zf::wrap(zf::single(st, hp189), K[2]))))));
                                          rt.keep(k168, r167);
                                        }
                                        acc166.add(r167);
                                      }
                                      s162 = acc166.done();
                                      rt.keep(k190, s162);
                                    }
                                    r160 = s162;
                                    rt.keep(k161, r160);
                                  }
                                  acc159.add(r160);
                                }
                                s155 = acc159.done();
                                rt.keep(k191, s155);
                              }
                              zf::S s192;
                              zf::Key k228(959290798);
                              k228.add(617586148);
                              k228.add(s81);
                              k228.add(s44);
                              if (!rt.look(k228, s192)) {
                                zf::Acc acc196(st);
                                for (zf::Arcs it193(st, s81); it193.next();) {
                                  rt.tick();
                                  const zf::Label h194 = it193.label;
                                  const zf::S t195 = it193.target;
                                  zf::Key k198(959290798);
                                  k198.add(-617586149);
                                  k198.add(h194);
                                  k198.add(t195);
                                  k198.add(s44);
                                  zf::S r197;
                                  if (!rt.look(k198, r197)) {
                                    const zf::Path hp206 = zf::Path::one(h194);
                                    const zf::S s207 = zf::mat(st, zf::uni(zf::base(s44), zf::wrap(zf::single(st, hp206), K[1])));
                                    zf::S s199;
                                    zf::Key k227(-1677221177);
                                    k227.add(-562368012);
                                    k227.add(t195);
                                    k227.add(s207);
                                    if (!rt.look(k227, s199)) {
                                      zf::Acc acc203(st);
                                      for (zf::Arcs it200(st, t195); it200.next();) {
                                        rt.tick();
                                        const zf::Label h201 = it200.label;
                                        const zf::S t202 = it200.target;
                                        zf::Key k205(-1677221177);
                                        k205.add(562368011);
                                        k205.add(h201);
                                        k205.add(t202);
                                        k205.add(s207);
                                        zf::S r204;
                                        if (!rt.look(k205, r204)) {
                                          zf::S s208;
                                          zf::Key k216(-183023416);
                                          k216.add(-1548126821);
                                          k216.add(t202);
                                          if (!rt.look(k216, s208)) {
                                            zf::Acc acc212(st);
                                            for (zf::Arcs it209(st, t202); it209.next();) {
                                              rt.tick();
                                              const zf::Label h210 = it209.label;
                                              const zf::S t211 = it209.target;
                                              zf::Key k214(-183023416);
                                              k214.add(1548126820);
                                              k214.add(h210);
                                              k214.add(t211);
                                              zf::S r213;
                                              if (!rt.look(k214, r213)) {
                                                const zf::Path hp215 = zf::Path::one(h210);
                                                r213 = zf::mat(st, zf::wrap(zf::single(st, hp215), K[3]));
                                                rt.keep(k214, r213);
                                              }
                                              acc212.add(r213);
                                            }
                                            s208 = acc212.done();
                                            rt.keep(k216, s208);
                                          }
                                          const zf::S s218 = st.range(t202, -1, 0);
                                          zf::S s217;
                                          zf::Key k225(2009170433);
                                          k225.add(-1400416045);
                                          k225.add(s218);
                                          if (!rt.look(k225, s217)) {
                                            zf::Acc acc222(st);
                                            for (zf::Arcs it219(st, s218); it219.next();) {
                                              rt.tick();
                                              const zf::Label h220 = it219.label;
                                              const zf::S t221 = it219.target;
                                              zf::Key k224(2009170433);
                                              k224.add(1400416044);
                                              k224.add(h220);
                                              k224.add(t221);
                                              zf::S r223;
                                              if (!rt.look(k224, r223)) {
                                                r223 = zf::mat(st, zf::single(st, K[14]));
                                                rt.keep(k224, r223);
                                              }
                                              acc222.add(r223);
                                            }
                                            s217 = acc222.done();
                                            rt.keep(k225, s217);
                                          }
                                          const zf::Path hp226 = zf::Path::one(h201);
                                          r204 = zf::mat(st, zf::uni(zf::base(s208), zf::cat(zf::base(s217), zf::mat(st, zf::uni(zf::base(s207), zf::wrap(zf::single(st, hp226), K[2]))))));
                                          rt.keep(k205, r204);
                                        }
                                        acc203.add(r204);
                                      }
                                      s199 = acc203.done();
                                      rt.keep(k227, s199);
                                    }
                                    r197 = s199;
                                    rt.keep(k198, r197);
                                  }
                                  acc196.add(r197);
                                }
                                s192 = acc196.done();
                                rt.keep(k228, s192);
                              }
                              const zf::S s229 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s54), s78)), zf::mat(st, zf::cat(zf::base(s55), s118)), zf::mat(st, zf::cat(zf::base(s56), s155)), zf::mat(st, zf::cat(zf::base(s57), s192))}));
                              zf::S s77;
                              zf::Key k246(409584537);
                              k246.add(-1611332699);
                              k246.add(s229);
                              k246.add(s58);
                              if (!rt.look(k246, s77)) {
                                zf::Acc acc233(st);
                                for (zf::Arcs it230(st, s229); it230.next();) {
                                  rt.tick();
                                  const zf::Label h231 = it230.label;
                                  const zf::S t232 = it230.target;
                                  zf::Key k235(409584537);
                                  k235.add(1611332698);
                                  k235.add(h231);
                                  k235.add(t232);
                                  k235.add(s58);
                                  zf::S r234;
                                  if (!rt.look(k235, r234)) {
                                    const zf::Path hp243 = zf::Path::one(h231);
                                    zf::S s236;
                                    zf::Key k245(-585492768);
                                    k245.add(221694837);
                                    k245.add(s58);
                                    k245.add(hp243);
                                    if (!rt.look(k245, s236)) {
                                      zf::Acc acc240(st);
                                      for (zf::Arcs it237(st, s58); it237.next();) {
                                        rt.tick();
                                        const zf::Label h238 = it237.label;
                                        const zf::S t239 = it237.target;
                                        zf::Key k242(-585492768);
                                        k242.add(-221694838);
                                        k242.add(h238);
                                        k242.add(t239);
                                        k242.add(hp243);
                                        zf::S r241;
                                        if (!rt.look(k242, r241)) {
                                          const zf::S s244 = st.unwrap(t239, hp243);
                                          r241 = s244;
                                          rt.keep(k242, r241);
                                        }
                                        acc240.arc(h238, r241);
                                      }
                                      s236 = acc240.done();
                                      rt.keep(k245, s236);
                                    }
                                    r234 = zf::mat(st, zf::cat(zf::base(s236), t232));
                                    rt.keep(k235, r234);
                                  }
                                  acc233.add(r234);
                                }
                                s77 = acc233.done();
                                rt.keep(k246, s77);
                              }
                              zf::S s76;
                              zf::Key k276(1436557704);
                              k276.add(-1721664033);
                              k276.add(s77);
                              k276.add(hp52);
                              k276.add(s16);
                              k276.add(s12);
                              k276.add(s13);
                              k276.add(s14);
                              k276.add(s15);
                              if (!rt.look(k276, s76)) {
                                zf::Acc acc250(st);
                                for (zf::Arcs it247(st, s77); it247.next();) {
                                  rt.tick();
                                  const zf::Label h248 = it247.label;
                                  const zf::S t249 = it247.target;
                                  zf::Key k252(1436557704);
                                  k252.add(1721664032);
                                  k252.add(h248);
                                  k252.add(t249);
                                  k252.add(hp52);
                                  k252.add(s16);
                                  k252.add(s12);
                                  k252.add(s13);
                                  k252.add(s14);
                                  k252.add(s15);
                                  zf::S r251;
                                  if (!rt.look(k252, r251)) {
                                    const zf::Path hp254 = zf::Path::one(h248);
                                    const zf::Path p255 = zf::Path::cat(hp52, hp254);
                                    const zf::Path p256 = zf::Path::cat(p255, hp52);
                                    const zf::S s257 = st.unwrap(s16, p256);
                                    const zf::S s264 = st.unwrap(t249, K[2]);
                                    const zf::S s265 = st.unwrap(t249, K[3]);
                                    const zf::S s266 = st.unwrap(t249, K[4]);
                                    const zf::S s267 = zf::mat(st, zf::cat(zf::cat(zf::base(s264), s265), s266));
                                    const zf::S s268 = st.unwrap(t249, K[1]);
                                    const zf::S s269 = zf::mat(st, zf::cat(zf::cat(zf::base(s268), s265), s266));
                                    const zf::S s270 = zf::mat(st, zf::cat(zf::base(s268), s264));
                                    const zf::S s271 = zf::mat(st, zf::cat(zf::base(s270), s266));
                                    const zf::S s272 = zf::mat(st, zf::cat(zf::base(s270), s265));
                                    zf::S s253;
                                    zf::Key k275(1259829762);
                                    k275.add(1358224862);
                                    k275.add(s257);
                                    k275.add(s12);
                                    k275.add(s267);
                                    k275.add(s13);
                                    k275.add(s269);
                                    k275.add(s14);
                                    k275.add(s271);
                                    k275.add(s15);
                                    k275.add(s272);
                                    if (!rt.look(k275, s253)) {
                                      zf::Acc acc261(st);
                                      for (zf::Arcs it258(st, s257); it258.next();) {
                                        rt.tick();
                                        const zf::Label h259 = it258.label;
                                        const zf::S t260 = it258.target;
                                        zf::Key k263(1259829762);
                                        k263.add(-1358224863);
                                        k263.add(h259);
                                        k263.add(t260);
                                        k263.add(s12);
                                        k263.add(s267);
                                        k263.add(s13);
                                        k263.add(s269);
                                        k263.add(s14);
                                        k263.add(s271);
                                        k263.add(s15);
                                        k263.add(s272);
                                        zf::S r262;
                                        if (!rt.look(k263, r262)) {
                                          const zf::Path hp273 = zf::Path::one(h259);
                                          const zf::S s274 = zf::mat(st, zf::single(st, hp273));
                                          r262 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s274), zf::base(s12)), s267)), zf::mat(st, zf::cat(zf::inter(zf::base(s274), zf::base(s13)), s269)), zf::mat(st, zf::cat(zf::inter(zf::base(s274), zf::base(s14)), s271)), zf::mat(st, zf::cat(zf::inter(zf::base(s274), zf::base(s15)), s272))}));
                                          rt.keep(k263, r262);
                                        }
                                        acc261.add(r262);
                                      }
                                      s253 = acc261.done();
                                      rt.keep(k275, s253);
                                    }
                                    r251 = s253;
                                    rt.keep(k252, r251);
                                  }
                                  acc250.add(r251);
                                }
                                s76 = acc250.done();
                                rt.keep(k276, s76);
                              }
                              r72 = s76;
                              rt.keep(k73, r72);
                            }
                            acc71.add(r72);
                          }
                          s67 = acc71.done();
                          rt.keep(k277, s67);
                        }
                        r64 = s67;
                        rt.keep(k65, r64);
                      }
                      acc63.add(r64);
                    }
                    s59 = acc63.done();
                    rt.keep(k278, s59);
                  }
                  r50 = s59;
                  rt.keep(k51, r50);
                }
                acc49.add(r50);
              }
              s45 = acc49.done();
              rt.keep(k279, s45);
            }
            r10 = s45;
            rt.keep(k11, r10);
          }
          acc9.add(r10);
        }
        s5 = acc9.done();
        rt.keep(k280, s5);
      }
      const zf::S nx4 = st.uni(cur3, zf::mat(st, zf::uni(zf::base(cur3), zf::base(s5))));
      if (nx4 == cur3) break;
      cur3 = nx4;
    }
    s1 = cur3;
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"6712f3b0b6d4e7584317", &p0::run, 18, 5, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
