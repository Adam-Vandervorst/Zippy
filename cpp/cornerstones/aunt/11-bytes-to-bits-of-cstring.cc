// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 74cb096bdab785aca837
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.0.0.0.0.0.1.0.1.1.1.0.1.0.1.0.1.1.0.1.1.1.0.0.1.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.0.0.0.0.0.0"
//   K[3] = "0.1.1.1.0.0.0.0.0.1.1.0.0.0.0.1.0.1.1.1.0.0.1.0.0.1.1.0.0.1.0.1.0.1.1.0.1.1.1.0.0.1.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[4] = "0.1.1.0.0.0.1.1.0.1.1.0.1.0.0.0.0.1.1.0.1.0.0.1.0.1.1.0.1.1.0.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[5] = "0.1.1.0.0.1.1.0.0.1.1.0.0.1.0.1.0.1.1.0.1.1.0.1.0.1.1.0.0.0.0.1.0.1.1.0.1.1.0.0.0.1.1.0.0.1.0.1.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r2(zf::Rt& rt, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(a0);
  k2.add(b0);
  k2.add(b1);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  const zf::S s5 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p12 = zf::Path::cat(a0, K[2]);
  zf::S s4;
  {
    zf::Acc acc9(st);
    for (zf::Arcs it6(st, s5); it6.next();) {
      rt.tick();
      const zf::Label h7 = it6.label;
      const zf::S t8 = it6.target;
      zf::Key k11(-206250494);
      k11.add(1385911987);
      k11.add(h7);
      k11.add(t8);
      k11.add(p12);
      k11.add(b1);
      zf::S r10;
      if (!rt.look(k11, r10)) {
        zf::S s13;
        zf::Key k69(-310325475);
        k69.add(-686041105);
        k69.add(t8);
        k69.add(p12);
        k69.add(b1);
        if (!rt.look(k69, s13)) {
          zf::Acc acc17(st);
          for (zf::Arcs it14(st, t8); it14.next();) {
            rt.tick();
            const zf::Label h15 = it14.label;
            const zf::S t16 = it14.target;
            zf::Key k19(-310325475);
            k19.add(686041104);
            k19.add(h15);
            k19.add(t16);
            k19.add(p12);
            k19.add(b1);
            zf::S r18;
            if (!rt.look(k19, r18)) {
              zf::S s20;
              zf::Key k68(-1377627791);
              k68.add(274203443);
              k68.add(t16);
              k68.add(p12);
              k68.add(b1);
              if (!rt.look(k68, s20)) {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t16); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  zf::Key k26(-1377627791);
                  k26.add(-274203444);
                  k26.add(h22);
                  k26.add(t23);
                  k26.add(p12);
                  k26.add(b1);
                  zf::S r25;
                  if (!rt.look(k26, r25)) {
                    zf::S s27;
                    zf::Key k67(1021848768);
                    k67.add(-176483931);
                    k67.add(t23);
                    k67.add(p12);
                    k67.add(b1);
                    if (!rt.look(k67, s27)) {
                      zf::Acc acc31(st);
                      for (zf::Arcs it28(st, t23); it28.next();) {
                        rt.tick();
                        const zf::Label h29 = it28.label;
                        const zf::S t30 = it28.target;
                        zf::Key k33(1021848768);
                        k33.add(176483930);
                        k33.add(h29);
                        k33.add(t30);
                        k33.add(p12);
                        k33.add(b1);
                        zf::S r32;
                        if (!rt.look(k33, r32)) {
                          zf::S s34;
                          zf::Key k66(-579305361);
                          k66.add(761573733);
                          k66.add(t30);
                          k66.add(p12);
                          k66.add(b1);
                          if (!rt.look(k66, s34)) {
                            zf::Acc acc38(st);
                            for (zf::Arcs it35(st, t30); it35.next();) {
                              rt.tick();
                              const zf::Label h36 = it35.label;
                              const zf::S t37 = it35.target;
                              zf::Key k40(-579305361);
                              k40.add(-761573734);
                              k40.add(h36);
                              k40.add(t37);
                              k40.add(p12);
                              k40.add(b1);
                              zf::S r39;
                              if (!rt.look(k40, r39)) {
                                zf::S s41;
                                zf::Key k65(1950132432);
                                k65.add(-654978285);
                                k65.add(t37);
                                k65.add(p12);
                                k65.add(b1);
                                if (!rt.look(k65, s41)) {
                                  zf::Acc acc45(st);
                                  for (zf::Arcs it42(st, t37); it42.next();) {
                                    rt.tick();
                                    const zf::Label h43 = it42.label;
                                    const zf::S t44 = it42.target;
                                    zf::Key k47(1950132432);
                                    k47.add(654978284);
                                    k47.add(h43);
                                    k47.add(t44);
                                    k47.add(p12);
                                    k47.add(b1);
                                    zf::S r46;
                                    if (!rt.look(k47, r46)) {
                                      zf::S s48;
                                      zf::Key k64(-945943277);
                                      k64.add(580221391);
                                      k64.add(t44);
                                      k64.add(p12);
                                      k64.add(b1);
                                      if (!rt.look(k64, s48)) {
                                        zf::Acc acc52(st);
                                        for (zf::Arcs it49(st, t44); it49.next();) {
                                          rt.tick();
                                          const zf::Label h50 = it49.label;
                                          const zf::S t51 = it49.target;
                                          zf::Key k54(-945943277);
                                          k54.add(-580221392);
                                          k54.add(h50);
                                          k54.add(t51);
                                          k54.add(p12);
                                          k54.add(b1);
                                          zf::S r53;
                                          if (!rt.look(k54, r53)) {
                                            zf::S s55;
                                            zf::Key k63(624770525);
                                            k63.add(127134521);
                                            k63.add(t51);
                                            k63.add(p12);
                                            k63.add(b1);
                                            if (!rt.look(k63, s55)) {
                                              zf::Acc acc59(st);
                                              for (zf::Arcs it56(st, t51); it56.next();) {
                                                rt.tick();
                                                const zf::Label h57 = it56.label;
                                                const zf::S t58 = it56.target;
                                                zf::Key k61(624770525);
                                                k61.add(-127134522);
                                                k61.add(h57);
                                                k61.add(t58);
                                                k61.add(p12);
                                                k61.add(b1);
                                                zf::S r60;
                                                if (!rt.look(k61, r60)) {
                                                const zf::S s62 = r1(rt, p12, t58, b1);
                                                  r60 = s62;
                                                  rt.keep(k61, r60);
                                                }
                                                acc59.add(r60);
                                              }
                                              s55 = acc59.done();
                                              rt.keep(k63, s55);
                                            }
                                            r53 = s55;
                                            rt.keep(k54, r53);
                                          }
                                          acc52.add(r53);
                                        }
                                        s48 = acc52.done();
                                        rt.keep(k64, s48);
                                      }
                                      r46 = s48;
                                      rt.keep(k47, r46);
                                    }
                                    acc45.add(r46);
                                  }
                                  s41 = acc45.done();
                                  rt.keep(k65, s41);
                                }
                                r39 = s41;
                                rt.keep(k40, r39);
                              }
                              acc38.add(r39);
                            }
                            s34 = acc38.done();
                            rt.keep(k66, s34);
                          }
                          r32 = s34;
                          rt.keep(k33, r32);
                        }
                        acc31.add(r32);
                      }
                      s27 = acc31.done();
                      rt.keep(k67, s27);
                    }
                    r25 = s27;
                    rt.keep(k26, r25);
                  }
                  acc24.add(r25);
                }
                s20 = acc24.done();
                rt.keep(k68, s20);
              }
              r18 = s20;
              rt.keep(k19, r18);
            }
            acc17.add(r18);
          }
          s13 = acc17.done();
          rt.keep(k69, s13);
        }
        r10 = s13;
        rt.keep(k11, r10);
      }
      acc9.add(r10);
    }
    s4 = acc9.done();
  }
  const zf::S s71 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s70;
  {
    zf::Acc acc75(st);
    for (zf::Arcs it72(st, s71); it72.next();) {
      rt.tick();
      const zf::Label h73 = it72.label;
      const zf::S t74 = it72.target;
      zf::Key k77(-1318350732);
      k77.add(-1516368252);
      k77.add(h73);
      k77.add(t74);
      k77.add(a0);
      k77.add(b1);
      zf::S r76;
      if (!rt.look(k77, r76)) {
        const zf::Path hp85 = zf::Path::one(h73);
        zf::S s78;
        zf::Key k150(-594306025);
        k150.add(-2095500668);
        k150.add(t74);
        k150.add(hp85);
        k150.add(a0);
        k150.add(b1);
        if (!rt.look(k150, s78)) {
          zf::Acc acc82(st);
          for (zf::Arcs it79(st, t74); it79.next();) {
            rt.tick();
            const zf::Label h80 = it79.label;
            const zf::S t81 = it79.target;
            zf::Key k84(-594306025);
            k84.add(2095500667);
            k84.add(h80);
            k84.add(t81);
            k84.add(hp85);
            k84.add(a0);
            k84.add(b1);
            zf::S r83;
            if (!rt.look(k84, r83)) {
              const zf::Path hp93 = zf::Path::one(h80);
              const zf::Path p94 = zf::Path::cat(hp85, hp93);
              zf::S s86;
              zf::Key k149(-1259388501);
              k149.add(602893724);
              k149.add(t81);
              k149.add(p94);
              k149.add(a0);
              k149.add(b1);
              if (!rt.look(k149, s86)) {
                zf::Acc acc90(st);
                for (zf::Arcs it87(st, t81); it87.next();) {
                  rt.tick();
                  const zf::Label h88 = it87.label;
                  const zf::S t89 = it87.target;
                  zf::Key k92(-1259388501);
                  k92.add(-602893725);
                  k92.add(h88);
                  k92.add(t89);
                  k92.add(p94);
                  k92.add(a0);
                  k92.add(b1);
                  zf::S r91;
                  if (!rt.look(k92, r91)) {
                    const zf::Path hp102 = zf::Path::one(h88);
                    const zf::Path p103 = zf::Path::cat(p94, hp102);
                    zf::S s95;
                    zf::Key k148(1178784296);
                    k148.add(757969508);
                    k148.add(t89);
                    k148.add(p103);
                    k148.add(a0);
                    k148.add(b1);
                    if (!rt.look(k148, s95)) {
                      zf::Acc acc99(st);
                      for (zf::Arcs it96(st, t89); it96.next();) {
                        rt.tick();
                        const zf::Label h97 = it96.label;
                        const zf::S t98 = it96.target;
                        zf::Key k101(1178784296);
                        k101.add(-757969509);
                        k101.add(h97);
                        k101.add(t98);
                        k101.add(p103);
                        k101.add(a0);
                        k101.add(b1);
                        zf::S r100;
                        if (!rt.look(k101, r100)) {
                          const zf::Path hp111 = zf::Path::one(h97);
                          const zf::Path p112 = zf::Path::cat(p103, hp111);
                          zf::S s104;
                          zf::Key k147(1923362227);
                          k147.add(-1545788374);
                          k147.add(t98);
                          k147.add(p112);
                          k147.add(a0);
                          k147.add(b1);
                          if (!rt.look(k147, s104)) {
                            zf::Acc acc108(st);
                            for (zf::Arcs it105(st, t98); it105.next();) {
                              rt.tick();
                              const zf::Label h106 = it105.label;
                              const zf::S t107 = it105.target;
                              zf::Key k110(1923362227);
                              k110.add(1545788373);
                              k110.add(h106);
                              k110.add(t107);
                              k110.add(p112);
                              k110.add(a0);
                              k110.add(b1);
                              zf::S r109;
                              if (!rt.look(k110, r109)) {
                                const zf::Path hp120 = zf::Path::one(h106);
                                const zf::Path p121 = zf::Path::cat(p112, hp120);
                                zf::S s113;
                                zf::Key k146(687472909);
                                k146.add(-1342680869);
                                k146.add(t107);
                                k146.add(p121);
                                k146.add(a0);
                                k146.add(b1);
                                if (!rt.look(k146, s113)) {
                                  zf::Acc acc117(st);
                                  for (zf::Arcs it114(st, t107); it114.next();) {
                                    rt.tick();
                                    const zf::Label h115 = it114.label;
                                    const zf::S t116 = it114.target;
                                    zf::Key k119(687472909);
                                    k119.add(1342680868);
                                    k119.add(h115);
                                    k119.add(t116);
                                    k119.add(p121);
                                    k119.add(a0);
                                    k119.add(b1);
                                    zf::S r118;
                                    if (!rt.look(k119, r118)) {
                                      const zf::Path hp129 = zf::Path::one(h115);
                                      const zf::Path p130 = zf::Path::cat(p121, hp129);
                                      zf::S s122;
                                      zf::Key k145(-1384940725);
                                      k145.add(-241724996);
                                      k145.add(t116);
                                      k145.add(p130);
                                      k145.add(a0);
                                      k145.add(b1);
                                      if (!rt.look(k145, s122)) {
                                        zf::Acc acc126(st);
                                        for (zf::Arcs it123(st, t116); it123.next();) {
                                          rt.tick();
                                          const zf::Label h124 = it123.label;
                                          const zf::S t125 = it123.target;
                                          zf::Key k128(-1384940725);
                                          k128.add(241724995);
                                          k128.add(h124);
                                          k128.add(t125);
                                          k128.add(p130);
                                          k128.add(a0);
                                          k128.add(b1);
                                          zf::S r127;
                                          if (!rt.look(k128, r127)) {
                                            const zf::Path hp138 = zf::Path::one(h124);
                                            const zf::Path p139 = zf::Path::cat(p130, hp138);
                                            zf::S s131;
                                            zf::Key k144(-330574714);
                                            k144.add(-853547255);
                                            k144.add(t125);
                                            k144.add(p139);
                                            k144.add(a0);
                                            k144.add(b1);
                                            if (!rt.look(k144, s131)) {
                                              zf::Acc acc135(st);
                                              for (zf::Arcs it132(st, t125); it132.next();) {
                                                rt.tick();
                                                const zf::Label h133 = it132.label;
                                                const zf::S t134 = it132.target;
                                                zf::Key k137(-330574714);
                                                k137.add(853547254);
                                                k137.add(h133);
                                                k137.add(t134);
                                                k137.add(p139);
                                                k137.add(a0);
                                                k137.add(b1);
                                                zf::S r136;
                                                if (!rt.look(k137, r136)) {
                                                const zf::Path hp140 = zf::Path::one(h133);
                                                const zf::Path p141 = zf::Path::cat(p139, hp140);
                                                const zf::Path p142 = zf::Path::cat(a0, p141);
                                                const zf::S s143 = r0(rt, p142, t134, b1);
                                                  r136 = s143;
                                                  rt.keep(k137, r136);
                                                }
                                                acc135.add(r136);
                                              }
                                              s131 = acc135.done();
                                              rt.keep(k144, s131);
                                            }
                                            r127 = s131;
                                            rt.keep(k128, r127);
                                          }
                                          acc126.add(r127);
                                        }
                                        s122 = acc126.done();
                                        rt.keep(k145, s122);
                                      }
                                      r118 = s122;
                                      rt.keep(k119, r118);
                                    }
                                    acc117.add(r118);
                                  }
                                  s113 = acc117.done();
                                  rt.keep(k146, s113);
                                }
                                r109 = s113;
                                rt.keep(k110, r109);
                              }
                              acc108.add(r109);
                            }
                            s104 = acc108.done();
                            rt.keep(k147, s104);
                          }
                          r100 = s104;
                          rt.keep(k101, r100);
                        }
                        acc99.add(r100);
                      }
                      s95 = acc99.done();
                      rt.keep(k148, s95);
                    }
                    r91 = s95;
                    rt.keep(k92, r91);
                  }
                  acc90.add(r91);
                }
                s86 = acc90.done();
                rt.keep(k149, s86);
              }
              r83 = s86;
              rt.keep(k84, r83);
            }
            acc82.add(r83);
          }
          s78 = acc82.done();
          rt.keep(k150, s78);
        }
        r76 = s78;
        rt.keep(k77, r76);
      }
      acc75.add(r76);
    }
    s70 = acc75.done();
  }
  res3 = zf::mat(st, zf::uni(zf::base(s4), zf::base(s70)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k151(-2);
  k151.add(a0);
  k151.add(b0);
  k151.add(b1);
  zf::S res152;
  if (rt.look(k151, res152)) return res152;
  const zf::S s153 = st.unwrap(b1, K[3]);
  const zf::S s154 = st.unwrap(b1, K[4]);
  const zf::Path p155 = zf::Path::cat(K[4], a0);
  const zf::S s156 = st.unwrap(b1, p155);
  const zf::S s157 = r2(rt, zf::mat(st, zf::res(st, zf::base(s154), zf::base(s156))));
  const zf::S s158 = r2(rt, zf::mat(st, zf::res(st, zf::base(s153), zf::base(s157))));
  const zf::S s159 = st.unwrap(b1, K[5]);
  res152 = zf::mat(st, zf::wrap(zf::inter(zf::sub(zf::base(s158), zf::base(s156)), zf::base(s159)), a0));
  rt.keep(k151, res152);
  return res152;
}
static zf::S r2(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k160(-3);
  k160.add(b0);
  zf::S res161;
  if (rt.look(k160, res161)) return res161;
  const zf::S s163 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s162;
  {
    zf::Acc acc167(st);
    for (zf::Arcs it164(st, s163); it164.next();) {
      rt.tick();
      const zf::Label h165 = it164.label;
      const zf::S t166 = it164.target;
      zf::Key k169(-1168291549);
      k169.add(-2035978035);
      k169.add(h165);
      k169.add(t166);
      zf::S r168;
      if (!rt.look(k169, r168)) {
        zf::S s170;
        zf::Key k225(1657170035);
        k225.add(1613913340);
        k225.add(t166);
        if (!rt.look(k225, s170)) {
          zf::Acc acc174(st);
          for (zf::Arcs it171(st, t166); it171.next();) {
            rt.tick();
            const zf::Label h172 = it171.label;
            const zf::S t173 = it171.target;
            zf::Key k176(1657170035);
            k176.add(-1613913341);
            k176.add(h172);
            k176.add(t173);
            zf::S r175;
            if (!rt.look(k176, r175)) {
              zf::S s177;
              zf::Key k224(-1721155177);
              k224.add(1858741818);
              k224.add(t173);
              if (!rt.look(k224, s177)) {
                zf::Acc acc181(st);
                for (zf::Arcs it178(st, t173); it178.next();) {
                  rt.tick();
                  const zf::Label h179 = it178.label;
                  const zf::S t180 = it178.target;
                  zf::Key k183(-1721155177);
                  k183.add(-1858741819);
                  k183.add(h179);
                  k183.add(t180);
                  zf::S r182;
                  if (!rt.look(k183, r182)) {
                    zf::S s184;
                    zf::Key k223(-291007815);
                    k223.add(726909586);
                    k223.add(t180);
                    if (!rt.look(k223, s184)) {
                      zf::Acc acc188(st);
                      for (zf::Arcs it185(st, t180); it185.next();) {
                        rt.tick();
                        const zf::Label h186 = it185.label;
                        const zf::S t187 = it185.target;
                        zf::Key k190(-291007815);
                        k190.add(-726909587);
                        k190.add(h186);
                        k190.add(t187);
                        zf::S r189;
                        if (!rt.look(k190, r189)) {
                          zf::S s191;
                          zf::Key k222(1940224882);
                          k222.add(1469589220);
                          k222.add(t187);
                          if (!rt.look(k222, s191)) {
                            zf::Acc acc195(st);
                            for (zf::Arcs it192(st, t187); it192.next();) {
                              rt.tick();
                              const zf::Label h193 = it192.label;
                              const zf::S t194 = it192.target;
                              zf::Key k197(1940224882);
                              k197.add(-1469589221);
                              k197.add(h193);
                              k197.add(t194);
                              zf::S r196;
                              if (!rt.look(k197, r196)) {
                                zf::S s198;
                                zf::Key k221(-1769286871);
                                k221.add(1130365840);
                                k221.add(t194);
                                if (!rt.look(k221, s198)) {
                                  zf::Acc acc202(st);
                                  for (zf::Arcs it199(st, t194); it199.next();) {
                                    rt.tick();
                                    const zf::Label h200 = it199.label;
                                    const zf::S t201 = it199.target;
                                    zf::Key k204(-1769286871);
                                    k204.add(-1130365841);
                                    k204.add(h200);
                                    k204.add(t201);
                                    zf::S r203;
                                    if (!rt.look(k204, r203)) {
                                      zf::S s205;
                                      zf::Key k220(1710928618);
                                      k220.add(1081591129);
                                      k220.add(t201);
                                      if (!rt.look(k220, s205)) {
                                        zf::Acc acc209(st);
                                        for (zf::Arcs it206(st, t201); it206.next();) {
                                          rt.tick();
                                          const zf::Label h207 = it206.label;
                                          const zf::S t208 = it206.target;
                                          zf::Key k211(1710928618);
                                          k211.add(-1081591130);
                                          k211.add(h207);
                                          k211.add(t208);
                                          zf::S r210;
                                          if (!rt.look(k211, r210)) {
                                            zf::S s212;
                                            zf::Key k219(865583456);
                                            k219.add(-238634460);
                                            k219.add(t208);
                                            if (!rt.look(k219, s212)) {
                                              zf::Acc acc216(st);
                                              for (zf::Arcs it213(st, t208); it213.next();) {
                                                rt.tick();
                                                const zf::Label h214 = it213.label;
                                                const zf::S t215 = it213.target;
                                                zf::Key k218(865583456);
                                                k218.add(238634459);
                                                k218.add(h214);
                                                k218.add(t215);
                                                zf::S r217;
                                                if (!rt.look(k218, r217)) {
                                                  r217 = t215;
                                                  rt.keep(k218, r217);
                                                }
                                                acc216.add(r217);
                                              }
                                              s212 = acc216.done();
                                              rt.keep(k219, s212);
                                            }
                                            r210 = s212;
                                            rt.keep(k211, r210);
                                          }
                                          acc209.add(r210);
                                        }
                                        s205 = acc209.done();
                                        rt.keep(k220, s205);
                                      }
                                      r203 = s205;
                                      rt.keep(k204, r203);
                                    }
                                    acc202.add(r203);
                                  }
                                  s198 = acc202.done();
                                  rt.keep(k221, s198);
                                }
                                r196 = s198;
                                rt.keep(k197, r196);
                              }
                              acc195.add(r196);
                            }
                            s191 = acc195.done();
                            rt.keep(k222, s191);
                          }
                          r189 = s191;
                          rt.keep(k190, r189);
                        }
                        acc188.add(r189);
                      }
                      s184 = acc188.done();
                      rt.keep(k223, s184);
                    }
                    r182 = s184;
                    rt.keep(k183, r182);
                  }
                  acc181.add(r182);
                }
                s177 = acc181.done();
                rt.keep(k224, s177);
              }
              r175 = s177;
              rt.keep(k176, r175);
            }
            acc174.add(r175);
          }
          s170 = acc174.done();
          rt.keep(k225, s170);
        }
        r168 = s170;
        rt.keep(k169, r168);
      }
      acc167.add(r168);
    }
    s162 = acc167.done();
  }
  const zf::S s227 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s226;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, s227); it228.next();) {
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      zf::Key k233(620352258);
      k233.add(-216365965);
      k233.add(h229);
      k233.add(t230);
      zf::S r232;
      if (!rt.look(k233, r232)) {
        zf::S s234;
        zf::Key k290(1098470396);
        k290.add(-63961997);
        k290.add(t230);
        if (!rt.look(k290, s234)) {
          zf::Acc acc238(st);
          for (zf::Arcs it235(st, t230); it235.next();) {
            rt.tick();
            const zf::Label h236 = it235.label;
            const zf::S t237 = it235.target;
            zf::Key k240(1098470396);
            k240.add(63961996);
            k240.add(h236);
            k240.add(t237);
            zf::S r239;
            if (!rt.look(k240, r239)) {
              zf::S s241;
              zf::Key k289(-483320814);
              k289.add(-735668765);
              k289.add(t237);
              if (!rt.look(k289, s241)) {
                zf::Acc acc245(st);
                for (zf::Arcs it242(st, t237); it242.next();) {
                  rt.tick();
                  const zf::Label h243 = it242.label;
                  const zf::S t244 = it242.target;
                  zf::Key k247(-483320814);
                  k247.add(735668764);
                  k247.add(h243);
                  k247.add(t244);
                  zf::S r246;
                  if (!rt.look(k247, r246)) {
                    zf::S s248;
                    zf::Key k288(414193479);
                    k288.add(1947741889);
                    k288.add(t244);
                    if (!rt.look(k288, s248)) {
                      zf::Acc acc252(st);
                      for (zf::Arcs it249(st, t244); it249.next();) {
                        rt.tick();
                        const zf::Label h250 = it249.label;
                        const zf::S t251 = it249.target;
                        zf::Key k254(414193479);
                        k254.add(-1947741890);
                        k254.add(h250);
                        k254.add(t251);
                        zf::S r253;
                        if (!rt.look(k254, r253)) {
                          zf::S s255;
                          zf::Key k287(-350545748);
                          k287.add(469241389);
                          k287.add(t251);
                          if (!rt.look(k287, s255)) {
                            zf::Acc acc259(st);
                            for (zf::Arcs it256(st, t251); it256.next();) {
                              rt.tick();
                              const zf::Label h257 = it256.label;
                              const zf::S t258 = it256.target;
                              zf::Key k261(-350545748);
                              k261.add(-469241390);
                              k261.add(h257);
                              k261.add(t258);
                              zf::S r260;
                              if (!rt.look(k261, r260)) {
                                zf::S s262;
                                zf::Key k286(-1964176292);
                                k286.add(-80374329);
                                k286.add(t258);
                                if (!rt.look(k286, s262)) {
                                  zf::Acc acc266(st);
                                  for (zf::Arcs it263(st, t258); it263.next();) {
                                    rt.tick();
                                    const zf::Label h264 = it263.label;
                                    const zf::S t265 = it263.target;
                                    zf::Key k268(-1964176292);
                                    k268.add(80374328);
                                    k268.add(h264);
                                    k268.add(t265);
                                    zf::S r267;
                                    if (!rt.look(k268, r267)) {
                                      zf::S s269;
                                      zf::Key k285(-983092368);
                                      k285.add(470210991);
                                      k285.add(t265);
                                      if (!rt.look(k285, s269)) {
                                        zf::Acc acc273(st);
                                        for (zf::Arcs it270(st, t265); it270.next();) {
                                          rt.tick();
                                          const zf::Label h271 = it270.label;
                                          const zf::S t272 = it270.target;
                                          zf::Key k275(-983092368);
                                          k275.add(-470210992);
                                          k275.add(h271);
                                          k275.add(t272);
                                          zf::S r274;
                                          if (!rt.look(k275, r274)) {
                                            zf::S s276;
                                            zf::Key k284(-1386467652);
                                            k284.add(2025689221);
                                            k284.add(t272);
                                            if (!rt.look(k284, s276)) {
                                              zf::Acc acc280(st);
                                              for (zf::Arcs it277(st, t272); it277.next();) {
                                                rt.tick();
                                                const zf::Label h278 = it277.label;
                                                const zf::S t279 = it277.target;
                                                zf::Key k282(-1386467652);
                                                k282.add(-2025689222);
                                                k282.add(h278);
                                                k282.add(t279);
                                                zf::S r281;
                                                if (!rt.look(k282, r281)) {
                                                const zf::S s283 = r2(rt, t279);
                                                  r281 = s283;
                                                  rt.keep(k282, r281);
                                                }
                                                acc280.add(r281);
                                              }
                                              s276 = acc280.done();
                                              rt.keep(k284, s276);
                                            }
                                            r274 = s276;
                                            rt.keep(k275, r274);
                                          }
                                          acc273.add(r274);
                                        }
                                        s269 = acc273.done();
                                        rt.keep(k285, s269);
                                      }
                                      r267 = s269;
                                      rt.keep(k268, r267);
                                    }
                                    acc266.add(r267);
                                  }
                                  s262 = acc266.done();
                                  rt.keep(k286, s262);
                                }
                                r260 = s262;
                                rt.keep(k261, r260);
                              }
                              acc259.add(r260);
                            }
                            s255 = acc259.done();
                            rt.keep(k287, s255);
                          }
                          r253 = s255;
                          rt.keep(k254, r253);
                        }
                        acc252.add(r253);
                      }
                      s248 = acc252.done();
                      rt.keep(k288, s248);
                    }
                    r246 = s248;
                    rt.keep(k247, r246);
                  }
                  acc245.add(r246);
                }
                s241 = acc245.done();
                rt.keep(k289, s241);
              }
              r239 = s241;
              rt.keep(k240, r239);
            }
            acc238.add(r239);
          }
          s234 = acc238.done();
          rt.keep(k290, s234);
        }
        r232 = s234;
        rt.keep(k233, r232);
      }
      acc231.add(r232);
    }
    s226 = acc231.done();
  }
  res161 = zf::mat(st, zf::uni(zf::base(s162), zf::base(s226)));
  rt.keep(k160, res161);
  return res161;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, K[0], M[0], M[1]);
  return zf::mat(st, zf::wrap(zf::base(s1), K[1]));
}
}

static const zf::Program programs[] = {
  {"74cb096bdab785aca837", &p0::run, 6, 1, 0, 2},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
