// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key dbae69881b83899cb03c
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f186(zf::Rt& rt, zf::S q180, const zf::Path& q183, const zf::Path& q184, zf::S q185);
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f515(zf::Rt& rt, zf::S q509, const zf::Path& q512, const zf::Path& q513, zf::S q514);
static zf::S f839(zf::Rt& rt, zf::S q833, const zf::Path& q836, const zf::Path& q837, zf::S q838);
static zf::S f186(zf::Rt& rt, zf::S q180, const zf::Path& q183, const zf::Path& q184, zf::S q185) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s187;
  zf::Key k307(1037084676);
  k307.add(-502105753);
  k307.add(q180);
  k307.add(q183);
  k307.add(q184);
  k307.add(q185);
  if (!rt.look(k307, s187)) {
    zf::Acc acc191(st);
    for (zf::Arcs it188(st, q180); it188.next();) {
      rt.tick();
      const zf::Label h189 = it188.label;
      const zf::S t190 = it188.target;
      zf::Key k193(1037084676);
      k193.add(502105752);
      k193.add(h189);
      k193.add(t190);
      k193.add(q183);
      k193.add(q184);
      k193.add(q185);
      zf::S r192;
      if (!rt.look(k193, r192)) {
        const zf::Path hp201 = zf::Path::one(h189);
        const zf::Path p202 = zf::Path::cat(q183, hp201);
        zf::S s194;
        zf::Key k306(322275390);
        k306.add(-1292208064);
        k306.add(t190);
        k306.add(p202);
        k306.add(q184);
        k306.add(q185);
        if (!rt.look(k306, s194)) {
          zf::Acc acc198(st);
          for (zf::Arcs it195(st, t190); it195.next();) {
            rt.tick();
            const zf::Label h196 = it195.label;
            const zf::S t197 = it195.target;
            zf::Key k200(322275390);
            k200.add(1292208063);
            k200.add(h196);
            k200.add(t197);
            k200.add(p202);
            k200.add(q184);
            k200.add(q185);
            zf::S r199;
            if (!rt.look(k200, r199)) {
              const zf::Path hp210 = zf::Path::one(h196);
              const zf::Path p211 = zf::Path::cat(p202, hp210);
              zf::S s203;
              zf::Key k305(-488962855);
              k305.add(875139973);
              k305.add(t197);
              k305.add(p211);
              k305.add(q184);
              k305.add(q185);
              if (!rt.look(k305, s203)) {
                zf::Acc acc207(st);
                for (zf::Arcs it204(st, t197); it204.next();) {
                  rt.tick();
                  const zf::Label h205 = it204.label;
                  const zf::S t206 = it204.target;
                  zf::Key k209(-488962855);
                  k209.add(-875139974);
                  k209.add(h205);
                  k209.add(t206);
                  k209.add(p211);
                  k209.add(q184);
                  k209.add(q185);
                  zf::S r208;
                  if (!rt.look(k209, r208)) {
                    const zf::Path hp219 = zf::Path::one(h205);
                    const zf::Path p220 = zf::Path::cat(p211, hp219);
                    zf::S s212;
                    zf::Key k304(494755522);
                    k304.add(217448514);
                    k304.add(t206);
                    k304.add(p220);
                    k304.add(q184);
                    k304.add(q185);
                    if (!rt.look(k304, s212)) {
                      zf::Acc acc216(st);
                      for (zf::Arcs it213(st, t206); it213.next();) {
                        rt.tick();
                        const zf::Label h214 = it213.label;
                        const zf::S t215 = it213.target;
                        zf::Key k218(494755522);
                        k218.add(-217448515);
                        k218.add(h214);
                        k218.add(t215);
                        k218.add(p220);
                        k218.add(q184);
                        k218.add(q185);
                        zf::S r217;
                        if (!rt.look(k218, r217)) {
                          const zf::Path hp228 = zf::Path::one(h214);
                          const zf::Path p229 = zf::Path::cat(p220, hp228);
                          const zf::Path p230 = zf::Path::cat(q184, p229);
                          zf::S s221;
                          zf::Key k303(-1568081495);
                          k303.add(565230018);
                          k303.add(t215);
                          k303.add(q185);
                          k303.add(p230);
                          if (!rt.look(k303, s221)) {
                            zf::Acc acc225(st);
                            for (zf::Arcs it222(st, t215); it222.next();) {
                              rt.tick();
                              const zf::Label h223 = it222.label;
                              const zf::S t224 = it222.target;
                              zf::Key k227(-1568081495);
                              k227.add(-565230019);
                              k227.add(h223);
                              k227.add(t224);
                              k227.add(q185);
                              k227.add(p230);
                              zf::S r226;
                              if (!rt.look(k227, r226)) {
                                const zf::Path hp238 = zf::Path::one(h223);
                                zf::S s231;
                                zf::Key k302(1132321126);
                                k302.add(1189294632);
                                k302.add(t224);
                                k302.add(hp238);
                                k302.add(q185);
                                k302.add(p230);
                                if (!rt.look(k302, s231)) {
                                  zf::Acc acc235(st);
                                  for (zf::Arcs it232(st, t224); it232.next();) {
                                    rt.tick();
                                    const zf::Label h233 = it232.label;
                                    const zf::S t234 = it232.target;
                                    zf::Key k237(1132321126);
                                    k237.add(-1189294633);
                                    k237.add(h233);
                                    k237.add(t234);
                                    k237.add(hp238);
                                    k237.add(q185);
                                    k237.add(p230);
                                    zf::S r236;
                                    if (!rt.look(k237, r236)) {
                                      const zf::Path hp246 = zf::Path::one(h233);
                                      const zf::Path p247 = zf::Path::cat(hp238, hp246);
                                      zf::S s239;
                                      zf::Key k301(-420261711);
                                      k301.add(1930088547);
                                      k301.add(t234);
                                      k301.add(p247);
                                      k301.add(q185);
                                      k301.add(p230);
                                      if (!rt.look(k301, s239)) {
                                        zf::Acc acc243(st);
                                        for (zf::Arcs it240(st, t234); it240.next();) {
                                          rt.tick();
                                          const zf::Label h241 = it240.label;
                                          const zf::S t242 = it240.target;
                                          zf::Key k245(-420261711);
                                          k245.add(-1930088548);
                                          k245.add(h241);
                                          k245.add(t242);
                                          k245.add(p247);
                                          k245.add(q185);
                                          k245.add(p230);
                                          zf::S r244;
                                          if (!rt.look(k245, r244)) {
                                            const zf::Path hp255 = zf::Path::one(h241);
                                            const zf::Path p256 = zf::Path::cat(p247, hp255);
                                            zf::S s248;
                                            zf::Key k300(-150883387);
                                            k300.add(1273266340);
                                            k300.add(t242);
                                            k300.add(p256);
                                            k300.add(q185);
                                            k300.add(p230);
                                            if (!rt.look(k300, s248)) {
                                              zf::Acc acc252(st);
                                              for (zf::Arcs it249(st, t242); it249.next();) {
                                                rt.tick();
                                                const zf::Label h250 = it249.label;
                                                const zf::S t251 = it249.target;
                                                zf::Key k254(-150883387);
                                                k254.add(-1273266341);
                                                k254.add(h250);
                                                k254.add(t251);
                                                k254.add(p256);
                                                k254.add(q185);
                                                k254.add(p230);
                                                zf::S r253;
                                                if (!rt.look(k254, r253)) {
                                                const zf::Path hp264 = zf::Path::one(h250);
                                                const zf::Path p265 = zf::Path::cat(p256, hp264);
                                                zf::S s257;
                                                zf::Key k299(-445570192);
                                                k299.add(-1324378671);
                                                k299.add(t251);
                                                k299.add(p265);
                                                k299.add(q185);
                                                k299.add(p230);
                                                if (!rt.look(k299, s257)) {
                                                zf::Acc acc261(st);
                                                for (zf::Arcs it258(st, t251); it258.next();) {
                                                rt.tick();
                                                const zf::Label h259 = it258.label;
                                                const zf::S t260 = it258.target;
                                                zf::Key k263(-445570192);
                                                k263.add(1324378670);
                                                k263.add(h259);
                                                k263.add(t260);
                                                k263.add(p265);
                                                k263.add(q185);
                                                k263.add(p230);
                                                zf::S r262;
                                                if (!rt.look(k263, r262)) {
                                                const zf::Path hp273 = zf::Path::one(h259);
                                                const zf::Path p274 = zf::Path::cat(p265, hp273);
                                                zf::S s266;
                                                zf::Key k298(137567243);
                                                k298.add(9030486);
                                                k298.add(t260);
                                                k298.add(p274);
                                                k298.add(q185);
                                                k298.add(p230);
                                                if (!rt.look(k298, s266)) {
                                                zf::Acc acc270(st);
                                                for (zf::Arcs it267(st, t260); it267.next();) {
                                                rt.tick();
                                                const zf::Label h268 = it267.label;
                                                const zf::S t269 = it267.target;
                                                zf::Key k272(137567243);
                                                k272.add(-9030487);
                                                k272.add(h268);
                                                k272.add(t269);
                                                k272.add(p274);
                                                k272.add(q185);
                                                k272.add(p230);
                                                zf::S r271;
                                                if (!rt.look(k272, r271)) {
                                                const zf::Path hp282 = zf::Path::one(h268);
                                                const zf::Path p283 = zf::Path::cat(p274, hp282);
                                                zf::S s275;
                                                zf::Key k297(1416567363);
                                                k297.add(-1430456801);
                                                k297.add(t269);
                                                k297.add(p283);
                                                k297.add(q185);
                                                k297.add(p230);
                                                if (!rt.look(k297, s275)) {
                                                zf::Acc acc279(st);
                                                for (zf::Arcs it276(st, t269); it276.next();) {
                                                rt.tick();
                                                const zf::Label h277 = it276.label;
                                                const zf::S t278 = it276.target;
                                                zf::Key k281(1416567363);
                                                k281.add(1430456800);
                                                k281.add(h277);
                                                k281.add(t278);
                                                k281.add(p283);
                                                k281.add(q185);
                                                k281.add(p230);
                                                zf::S r280;
                                                if (!rt.look(k281, r280)) {
                                                const zf::Path hp291 = zf::Path::one(h277);
                                                const zf::Path p292 = zf::Path::cat(p283, hp291);
                                                zf::S s284;
                                                zf::Key k296(-1430745134);
                                                k296.add(-874013106);
                                                k296.add(t278);
                                                k296.add(q185);
                                                k296.add(p292);
                                                k296.add(p230);
                                                if (!rt.look(k296, s284)) {
                                                zf::Acc acc288(st);
                                                for (zf::Arcs it285(st, t278); it285.next();) {
                                                rt.tick();
                                                const zf::Label h286 = it285.label;
                                                const zf::S t287 = it285.target;
                                                zf::Key k290(-1430745134);
                                                k290.add(874013105);
                                                k290.add(h286);
                                                k290.add(t287);
                                                k290.add(q185);
                                                k290.add(p292);
                                                k290.add(p230);
                                                zf::S r289;
                                                if (!rt.look(k290, r289)) {
                                                const zf::Path hp293 = zf::Path::one(h286);
                                                const zf::Path p294 = zf::Path::cat(p292, hp293);
                                                const zf::Path p295 = zf::Path::cat(p230, p294);
                                                  r289 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q185), zf::base(t287)))))))))))))))))))))))))))))))))), p295));
                                                  rt.keep(k290, r289);
                                                }
                                                acc288.add(r289);
                                                }
                                                s284 = acc288.done();
                                                  rt.keep(k296, s284);
                                                }
                                                  r280 = s284;
                                                  rt.keep(k281, r280);
                                                }
                                                acc279.add(r280);
                                                }
                                                s275 = acc279.done();
                                                  rt.keep(k297, s275);
                                                }
                                                  r271 = s275;
                                                  rt.keep(k272, r271);
                                                }
                                                acc270.add(r271);
                                                }
                                                s266 = acc270.done();
                                                  rt.keep(k298, s266);
                                                }
                                                  r262 = s266;
                                                  rt.keep(k263, r262);
                                                }
                                                acc261.add(r262);
                                                }
                                                s257 = acc261.done();
                                                  rt.keep(k299, s257);
                                                }
                                                  r253 = s257;
                                                  rt.keep(k254, r253);
                                                }
                                                acc252.add(r253);
                                              }
                                              s248 = acc252.done();
                                              rt.keep(k300, s248);
                                            }
                                            r244 = s248;
                                            rt.keep(k245, r244);
                                          }
                                          acc243.add(r244);
                                        }
                                        s239 = acc243.done();
                                        rt.keep(k301, s239);
                                      }
                                      r236 = s239;
                                      rt.keep(k237, r236);
                                    }
                                    acc235.add(r236);
                                  }
                                  s231 = acc235.done();
                                  rt.keep(k302, s231);
                                }
                                r226 = s231;
                                rt.keep(k227, r226);
                              }
                              acc225.add(r226);
                            }
                            s221 = acc225.done();
                            rt.keep(k303, s221);
                          }
                          r217 = s221;
                          rt.keep(k218, r217);
                        }
                        acc216.add(r217);
                      }
                      s212 = acc216.done();
                      rt.keep(k304, s212);
                    }
                    r208 = s212;
                    rt.keep(k209, r208);
                  }
                  acc207.add(r208);
                }
                s203 = acc207.done();
                rt.keep(k305, s203);
              }
              r199 = s203;
              rt.keep(k200, r199);
            }
            acc198.add(r199);
          }
          s194 = acc198.done();
          rt.keep(k306, s194);
        }
        r192 = s194;
        rt.keep(k193, r192);
      }
      acc191.add(r192);
    }
    s187 = acc191.done();
    rt.keep(k307, s187);
  }
  return s187;
}
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2(-1);
  k2.add(b0);
  k2.add(b1);
  k2.add(b2);
  zf::S res3;
  if (rt.look(k2, res3)) return res3;
  zf::S s4;
  {
    zf::Acc acc8(st);
    for (zf::Arcs it5(st, b2); it5.next();) {
      rt.tick();
      const zf::Label h6 = it5.label;
      const zf::S t7 = it5.target;
      zf::Key k10(-1051273147);
      k10.add(1277067306);
      k10.add(h6);
      k10.add(t7);
      k10.add(b0);
      zf::S r9;
      if (!rt.look(k10, r9)) {
        const zf::Path hp18 = zf::Path::one(h6);
        zf::S s11;
        zf::Key k327(928325282);
        k327.add(-1089102089);
        k327.add(t7);
        k327.add(hp18);
        k327.add(b0);
        if (!rt.look(k327, s11)) {
          zf::Acc acc15(st);
          for (zf::Arcs it12(st, t7); it12.next();) {
            rt.tick();
            const zf::Label h13 = it12.label;
            const zf::S t14 = it12.target;
            zf::Key k17(928325282);
            k17.add(1089102088);
            k17.add(h13);
            k17.add(t14);
            k17.add(hp18);
            k17.add(b0);
            zf::S r16;
            if (!rt.look(k17, r16)) {
              const zf::Path hp26 = zf::Path::one(h13);
              const zf::Path p27 = zf::Path::cat(hp18, hp26);
              zf::S s19;
              zf::Key k326(532613063);
              k326.add(-1044808049);
              k326.add(t14);
              k326.add(p27);
              k326.add(b0);
              if (!rt.look(k326, s19)) {
                zf::Acc acc23(st);
                for (zf::Arcs it20(st, t14); it20.next();) {
                  rt.tick();
                  const zf::Label h21 = it20.label;
                  const zf::S t22 = it20.target;
                  zf::Key k25(532613063);
                  k25.add(1044808048);
                  k25.add(h21);
                  k25.add(t22);
                  k25.add(p27);
                  k25.add(b0);
                  zf::S r24;
                  if (!rt.look(k25, r24)) {
                    const zf::Path hp35 = zf::Path::one(h21);
                    const zf::Path p36 = zf::Path::cat(p27, hp35);
                    zf::S s28;
                    zf::Key k325(1799046251);
                    k325.add(817680821);
                    k325.add(t22);
                    k325.add(p36);
                    k325.add(b0);
                    if (!rt.look(k325, s28)) {
                      zf::Acc acc32(st);
                      for (zf::Arcs it29(st, t22); it29.next();) {
                        rt.tick();
                        const zf::Label h30 = it29.label;
                        const zf::S t31 = it29.target;
                        zf::Key k34(1799046251);
                        k34.add(-817680822);
                        k34.add(h30);
                        k34.add(t31);
                        k34.add(p36);
                        k34.add(b0);
                        zf::S r33;
                        if (!rt.look(k34, r33)) {
                          const zf::Path hp44 = zf::Path::one(h30);
                          const zf::Path p45 = zf::Path::cat(p36, hp44);
                          zf::S s37;
                          zf::Key k324(-2048049126);
                          k324.add(-1363608571);
                          k324.add(t31);
                          k324.add(p45);
                          k324.add(b0);
                          if (!rt.look(k324, s37)) {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t31); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              zf::Key k43(-2048049126);
                              k43.add(1363608570);
                              k43.add(h39);
                              k43.add(t40);
                              k43.add(p45);
                              k43.add(b0);
                              zf::S r42;
                              if (!rt.look(k43, r42)) {
                                const zf::Path hp53 = zf::Path::one(h39);
                                const zf::Path p54 = zf::Path::cat(p45, hp53);
                                zf::S s46;
                                zf::Key k323(-11651069);
                                k323.add(770930895);
                                k323.add(t40);
                                k323.add(p54);
                                k323.add(b0);
                                if (!rt.look(k323, s46)) {
                                  zf::Acc acc50(st);
                                  for (zf::Arcs it47(st, t40); it47.next();) {
                                    rt.tick();
                                    const zf::Label h48 = it47.label;
                                    const zf::S t49 = it47.target;
                                    zf::Key k52(-11651069);
                                    k52.add(-770930896);
                                    k52.add(h48);
                                    k52.add(t49);
                                    k52.add(p54);
                                    k52.add(b0);
                                    zf::S r51;
                                    if (!rt.look(k52, r51)) {
                                      const zf::Path hp62 = zf::Path::one(h48);
                                      const zf::Path p63 = zf::Path::cat(p54, hp62);
                                      zf::S s55;
                                      zf::Key k322(-1405827341);
                                      k322.add(-154225541);
                                      k322.add(t49);
                                      k322.add(p63);
                                      k322.add(b0);
                                      if (!rt.look(k322, s55)) {
                                        zf::Acc acc59(st);
                                        for (zf::Arcs it56(st, t49); it56.next();) {
                                          rt.tick();
                                          const zf::Label h57 = it56.label;
                                          const zf::S t58 = it56.target;
                                          zf::Key k61(-1405827341);
                                          k61.add(154225540);
                                          k61.add(h57);
                                          k61.add(t58);
                                          k61.add(p63);
                                          k61.add(b0);
                                          zf::S r60;
                                          if (!rt.look(k61, r60)) {
                                            const zf::Path hp71 = zf::Path::one(h57);
                                            const zf::Path p72 = zf::Path::cat(p63, hp71);
                                            zf::S s64;
                                            zf::Key k321(101801192);
                                            k321.add(1860599614);
                                            k321.add(t58);
                                            k321.add(p72);
                                            k321.add(b0);
                                            if (!rt.look(k321, s64)) {
                                              zf::Acc acc68(st);
                                              for (zf::Arcs it65(st, t58); it65.next();) {
                                                rt.tick();
                                                const zf::Label h66 = it65.label;
                                                const zf::S t67 = it65.target;
                                                zf::Key k70(101801192);
                                                k70.add(-1860599615);
                                                k70.add(h66);
                                                k70.add(t67);
                                                k70.add(p72);
                                                k70.add(b0);
                                                zf::S r69;
                                                if (!rt.look(k70, r69)) {
                                                const zf::Path hp80 = zf::Path::one(h66);
                                                const zf::Path p81 = zf::Path::cat(p72, hp80);
                                                zf::S s73;
                                                zf::Key k320(-1818937403);
                                                k320.add(-53641655);
                                                k320.add(t67);
                                                k320.add(p81);
                                                k320.add(b0);
                                                if (!rt.look(k320, s73)) {
                                                zf::Acc acc77(st);
                                                for (zf::Arcs it74(st, t67); it74.next();) {
                                                rt.tick();
                                                const zf::Label h75 = it74.label;
                                                const zf::S t76 = it74.target;
                                                zf::Key k79(-1818937403);
                                                k79.add(53641654);
                                                k79.add(h75);
                                                k79.add(t76);
                                                k79.add(p81);
                                                k79.add(b0);
                                                zf::S r78;
                                                if (!rt.look(k79, r78)) {
                                                const zf::Path hp89 = zf::Path::one(h75);
                                                zf::S s82;
                                                zf::Key k319(-93626346);
                                                k319.add(545649648);
                                                k319.add(t76);
                                                k319.add(hp89);
                                                k319.add(p81);
                                                k319.add(b0);
                                                if (!rt.look(k319, s82)) {
                                                zf::Acc acc86(st);
                                                for (zf::Arcs it83(st, t76); it83.next();) {
                                                rt.tick();
                                                const zf::Label h84 = it83.label;
                                                const zf::S t85 = it83.target;
                                                zf::Key k88(-93626346);
                                                k88.add(-545649649);
                                                k88.add(h84);
                                                k88.add(t85);
                                                k88.add(hp89);
                                                k88.add(p81);
                                                k88.add(b0);
                                                zf::S r87;
                                                if (!rt.look(k88, r87)) {
                                                const zf::Path hp97 = zf::Path::one(h84);
                                                const zf::Path p98 = zf::Path::cat(hp89, hp97);
                                                zf::S s90;
                                                zf::Key k318(-904632090);
                                                k318.add(1894766596);
                                                k318.add(t85);
                                                k318.add(p98);
                                                k318.add(p81);
                                                k318.add(b0);
                                                if (!rt.look(k318, s90)) {
                                                zf::Acc acc94(st);
                                                for (zf::Arcs it91(st, t85); it91.next();) {
                                                rt.tick();
                                                const zf::Label h92 = it91.label;
                                                const zf::S t93 = it91.target;
                                                zf::Key k96(-904632090);
                                                k96.add(-1894766597);
                                                k96.add(h92);
                                                k96.add(t93);
                                                k96.add(p98);
                                                k96.add(p81);
                                                k96.add(b0);
                                                zf::S r95;
                                                if (!rt.look(k96, r95)) {
                                                const zf::Path hp106 = zf::Path::one(h92);
                                                const zf::Path p107 = zf::Path::cat(p98, hp106);
                                                zf::S s99;
                                                zf::Key k317(1293620106);
                                                k317.add(-917163264);
                                                k317.add(t93);
                                                k317.add(p107);
                                                k317.add(p81);
                                                k317.add(b0);
                                                if (!rt.look(k317, s99)) {
                                                zf::Acc acc103(st);
                                                for (zf::Arcs it100(st, t93); it100.next();) {
                                                rt.tick();
                                                const zf::Label h101 = it100.label;
                                                const zf::S t102 = it100.target;
                                                zf::Key k105(1293620106);
                                                k105.add(917163263);
                                                k105.add(h101);
                                                k105.add(t102);
                                                k105.add(p107);
                                                k105.add(p81);
                                                k105.add(b0);
                                                zf::S r104;
                                                if (!rt.look(k105, r104)) {
                                                const zf::Path hp115 = zf::Path::one(h101);
                                                const zf::Path p116 = zf::Path::cat(p107, hp115);
                                                zf::S s108;
                                                zf::Key k316(-2078241681);
                                                k316.add(1393523499);
                                                k316.add(t102);
                                                k316.add(p116);
                                                k316.add(p81);
                                                k316.add(b0);
                                                if (!rt.look(k316, s108)) {
                                                zf::Acc acc112(st);
                                                for (zf::Arcs it109(st, t102); it109.next();) {
                                                rt.tick();
                                                const zf::Label h110 = it109.label;
                                                const zf::S t111 = it109.target;
                                                zf::Key k114(-2078241681);
                                                k114.add(-1393523500);
                                                k114.add(h110);
                                                k114.add(t111);
                                                k114.add(p116);
                                                k114.add(p81);
                                                k114.add(b0);
                                                zf::S r113;
                                                if (!rt.look(k114, r113)) {
                                                const zf::Path hp124 = zf::Path::one(h110);
                                                const zf::Path p125 = zf::Path::cat(p116, hp124);
                                                zf::S s117;
                                                zf::Key k315(1302763647);
                                                k315.add(-849617718);
                                                k315.add(t111);
                                                k315.add(p125);
                                                k315.add(p81);
                                                k315.add(b0);
                                                if (!rt.look(k315, s117)) {
                                                zf::Acc acc121(st);
                                                for (zf::Arcs it118(st, t111); it118.next();) {
                                                rt.tick();
                                                const zf::Label h119 = it118.label;
                                                const zf::S t120 = it118.target;
                                                zf::Key k123(1302763647);
                                                k123.add(849617717);
                                                k123.add(h119);
                                                k123.add(t120);
                                                k123.add(p125);
                                                k123.add(p81);
                                                k123.add(b0);
                                                zf::S r122;
                                                if (!rt.look(k123, r122)) {
                                                const zf::Path hp133 = zf::Path::one(h119);
                                                const zf::Path p134 = zf::Path::cat(p125, hp133);
                                                zf::S s126;
                                                zf::Key k314(273853788);
                                                k314.add(1989641025);
                                                k314.add(t120);
                                                k314.add(p134);
                                                k314.add(p81);
                                                k314.add(b0);
                                                if (!rt.look(k314, s126)) {
                                                zf::Acc acc130(st);
                                                for (zf::Arcs it127(st, t120); it127.next();) {
                                                rt.tick();
                                                const zf::Label h128 = it127.label;
                                                const zf::S t129 = it127.target;
                                                zf::Key k132(273853788);
                                                k132.add(-1989641026);
                                                k132.add(h128);
                                                k132.add(t129);
                                                k132.add(p134);
                                                k132.add(p81);
                                                k132.add(b0);
                                                zf::S r131;
                                                if (!rt.look(k132, r131)) {
                                                const zf::Path hp142 = zf::Path::one(h128);
                                                const zf::Path p143 = zf::Path::cat(p134, hp142);
                                                zf::S s135;
                                                zf::Key k313(543637261);
                                                k313.add(-610396108);
                                                k313.add(t129);
                                                k313.add(p143);
                                                k313.add(p81);
                                                k313.add(b0);
                                                if (!rt.look(k313, s135)) {
                                                zf::Acc acc139(st);
                                                for (zf::Arcs it136(st, t129); it136.next();) {
                                                rt.tick();
                                                const zf::Label h137 = it136.label;
                                                const zf::S t138 = it136.target;
                                                zf::Key k141(543637261);
                                                k141.add(610396107);
                                                k141.add(h137);
                                                k141.add(t138);
                                                k141.add(p143);
                                                k141.add(p81);
                                                k141.add(b0);
                                                zf::S r140;
                                                if (!rt.look(k141, r140)) {
                                                const zf::Path hp151 = zf::Path::one(h137);
                                                const zf::Path p152 = zf::Path::cat(p143, hp151);
                                                const zf::Path p153 = zf::Path::cat(p81, p152);
                                                zf::S s144;
                                                zf::Key k312(1296397919);
                                                k312.add(-1864089024);
                                                k312.add(t138);
                                                k312.add(p153);
                                                k312.add(b0);
                                                if (!rt.look(k312, s144)) {
                                                zf::Acc acc148(st);
                                                for (zf::Arcs it145(st, t138); it145.next();) {
                                                rt.tick();
                                                const zf::Label h146 = it145.label;
                                                const zf::S t147 = it145.target;
                                                zf::Key k150(1296397919);
                                                k150.add(1864089023);
                                                k150.add(h146);
                                                k150.add(t147);
                                                k150.add(p153);
                                                k150.add(b0);
                                                zf::S r149;
                                                if (!rt.look(k150, r149)) {
                                                const zf::Path hp161 = zf::Path::one(h146);
                                                zf::S s154;
                                                zf::Key k311(-1384578038);
                                                k311.add(-1655767054);
                                                k311.add(t147);
                                                k311.add(hp161);
                                                k311.add(p153);
                                                k311.add(b0);
                                                if (!rt.look(k311, s154)) {
                                                zf::Acc acc158(st);
                                                for (zf::Arcs it155(st, t147); it155.next();) {
                                                rt.tick();
                                                const zf::Label h156 = it155.label;
                                                const zf::S t157 = it155.target;
                                                zf::Key k160(-1384578038);
                                                k160.add(1655767053);
                                                k160.add(h156);
                                                k160.add(t157);
                                                k160.add(hp161);
                                                k160.add(p153);
                                                k160.add(b0);
                                                zf::S r159;
                                                if (!rt.look(k160, r159)) {
                                                const zf::Path hp169 = zf::Path::one(h156);
                                                const zf::Path p170 = zf::Path::cat(hp161, hp169);
                                                zf::S s162;
                                                zf::Key k310(1288818073);
                                                k310.add(-881084247);
                                                k310.add(t157);
                                                k310.add(p170);
                                                k310.add(p153);
                                                k310.add(b0);
                                                if (!rt.look(k310, s162)) {
                                                zf::Acc acc166(st);
                                                for (zf::Arcs it163(st, t157); it163.next();) {
                                                rt.tick();
                                                const zf::Label h164 = it163.label;
                                                const zf::S t165 = it163.target;
                                                zf::Key k168(1288818073);
                                                k168.add(881084246);
                                                k168.add(h164);
                                                k168.add(t165);
                                                k168.add(p170);
                                                k168.add(p153);
                                                k168.add(b0);
                                                zf::S r167;
                                                if (!rt.look(k168, r167)) {
                                                const zf::Path hp178 = zf::Path::one(h164);
                                                const zf::Path p179 = zf::Path::cat(p170, hp178);
                                                zf::S s171;
                                                zf::Key k309(224235329);
                                                k309.add(1033108894);
                                                k309.add(t165);
                                                k309.add(p179);
                                                k309.add(p153);
                                                k309.add(b0);
                                                if (!rt.look(k309, s171)) {
                                                zf::Acc acc175(st);
                                                for (zf::Arcs it172(st, t165); it172.next();) {
                                                rt.tick();
                                                const zf::Label h173 = it172.label;
                                                const zf::S t174 = it172.target;
                                                zf::Key k177(224235329);
                                                k177.add(-1033108895);
                                                k177.add(h173);
                                                k177.add(t174);
                                                k177.add(p179);
                                                k177.add(p153);
                                                k177.add(b0);
                                                zf::S r176;
                                                if (!rt.look(k177, r176)) {
                                                const zf::Path hp181 = zf::Path::one(h173);
                                                const zf::Path p182 = zf::Path::cat(p179, hp181);
                                                const zf::S s308 = f186(rt, t174, p182, p153, b0);
                                                  r176 = s308;
                                                  rt.keep(k177, r176);
                                                }
                                                acc175.add(r176);
                                                }
                                                s171 = acc175.done();
                                                  rt.keep(k309, s171);
                                                }
                                                  r167 = s171;
                                                  rt.keep(k168, r167);
                                                }
                                                acc166.add(r167);
                                                }
                                                s162 = acc166.done();
                                                  rt.keep(k310, s162);
                                                }
                                                  r159 = s162;
                                                  rt.keep(k160, r159);
                                                }
                                                acc158.add(r159);
                                                }
                                                s154 = acc158.done();
                                                  rt.keep(k311, s154);
                                                }
                                                  r149 = s154;
                                                  rt.keep(k150, r149);
                                                }
                                                acc148.add(r149);
                                                }
                                                s144 = acc148.done();
                                                  rt.keep(k312, s144);
                                                }
                                                  r140 = s144;
                                                  rt.keep(k141, r140);
                                                }
                                                acc139.add(r140);
                                                }
                                                s135 = acc139.done();
                                                  rt.keep(k313, s135);
                                                }
                                                  r131 = s135;
                                                  rt.keep(k132, r131);
                                                }
                                                acc130.add(r131);
                                                }
                                                s126 = acc130.done();
                                                  rt.keep(k314, s126);
                                                }
                                                  r122 = s126;
                                                  rt.keep(k123, r122);
                                                }
                                                acc121.add(r122);
                                                }
                                                s117 = acc121.done();
                                                  rt.keep(k315, s117);
                                                }
                                                  r113 = s117;
                                                  rt.keep(k114, r113);
                                                }
                                                acc112.add(r113);
                                                }
                                                s108 = acc112.done();
                                                  rt.keep(k316, s108);
                                                }
                                                  r104 = s108;
                                                  rt.keep(k105, r104);
                                                }
                                                acc103.add(r104);
                                                }
                                                s99 = acc103.done();
                                                  rt.keep(k317, s99);
                                                }
                                                  r95 = s99;
                                                  rt.keep(k96, r95);
                                                }
                                                acc94.add(r95);
                                                }
                                                s90 = acc94.done();
                                                  rt.keep(k318, s90);
                                                }
                                                  r87 = s90;
                                                  rt.keep(k88, r87);
                                                }
                                                acc86.add(r87);
                                                }
                                                s82 = acc86.done();
                                                  rt.keep(k319, s82);
                                                }
                                                  r78 = s82;
                                                  rt.keep(k79, r78);
                                                }
                                                acc77.add(r78);
                                                }
                                                s73 = acc77.done();
                                                  rt.keep(k320, s73);
                                                }
                                                  r69 = s73;
                                                  rt.keep(k70, r69);
                                                }
                                                acc68.add(r69);
                                              }
                                              s64 = acc68.done();
                                              rt.keep(k321, s64);
                                            }
                                            r60 = s64;
                                            rt.keep(k61, r60);
                                          }
                                          acc59.add(r60);
                                        }
                                        s55 = acc59.done();
                                        rt.keep(k322, s55);
                                      }
                                      r51 = s55;
                                      rt.keep(k52, r51);
                                    }
                                    acc50.add(r51);
                                  }
                                  s46 = acc50.done();
                                  rt.keep(k323, s46);
                                }
                                r42 = s46;
                                rt.keep(k43, r42);
                              }
                              acc41.add(r42);
                            }
                            s37 = acc41.done();
                            rt.keep(k324, s37);
                          }
                          r33 = s37;
                          rt.keep(k34, r33);
                        }
                        acc32.add(r33);
                      }
                      s28 = acc32.done();
                      rt.keep(k325, s28);
                    }
                    r24 = s28;
                    rt.keep(k25, r24);
                  }
                  acc23.add(r24);
                }
                s19 = acc23.done();
                rt.keep(k326, s19);
              }
              r16 = s19;
              rt.keep(k17, r16);
            }
            acc15.add(r16);
          }
          s11 = acc15.done();
          rt.keep(k327, s11);
        }
        r9 = s11;
        rt.keep(k10, r9);
      }
      acc8.add(r9);
    }
    s4 = acc8.done();
  }
  const zf::S s328 = zf::mat(st, zf::sub(zf::base(s4), zf::base(b1)));
  const zf::S s329 = r1s(rt, b0, zf::mat(st, zf::uni(zf::base(b1), zf::base(s328))), s328);
  res3 = zf::mat(st, zf::uni(zf::base(b1), zf::base(s329)));
  rt.keep(k2, res3);
  return res3;
}
static zf::S f515(zf::Rt& rt, zf::S q509, const zf::Path& q512, const zf::Path& q513, zf::S q514) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s516;
  zf::Key k636(1037084676);
  k636.add(-502105753);
  k636.add(q509);
  k636.add(q512);
  k636.add(q513);
  k636.add(q514);
  if (!rt.look(k636, s516)) {
    zf::Acc acc520(st);
    for (zf::Arcs it517(st, q509); it517.next();) {
      rt.tick();
      const zf::Label h518 = it517.label;
      const zf::S t519 = it517.target;
      zf::Key k522(1037084676);
      k522.add(502105752);
      k522.add(h518);
      k522.add(t519);
      k522.add(q512);
      k522.add(q513);
      k522.add(q514);
      zf::S r521;
      if (!rt.look(k522, r521)) {
        const zf::Path hp530 = zf::Path::one(h518);
        const zf::Path p531 = zf::Path::cat(q512, hp530);
        zf::S s523;
        zf::Key k635(322275390);
        k635.add(-1292208064);
        k635.add(t519);
        k635.add(p531);
        k635.add(q513);
        k635.add(q514);
        if (!rt.look(k635, s523)) {
          zf::Acc acc527(st);
          for (zf::Arcs it524(st, t519); it524.next();) {
            rt.tick();
            const zf::Label h525 = it524.label;
            const zf::S t526 = it524.target;
            zf::Key k529(322275390);
            k529.add(1292208063);
            k529.add(h525);
            k529.add(t526);
            k529.add(p531);
            k529.add(q513);
            k529.add(q514);
            zf::S r528;
            if (!rt.look(k529, r528)) {
              const zf::Path hp539 = zf::Path::one(h525);
              const zf::Path p540 = zf::Path::cat(p531, hp539);
              zf::S s532;
              zf::Key k634(-488962855);
              k634.add(875139973);
              k634.add(t526);
              k634.add(p540);
              k634.add(q513);
              k634.add(q514);
              if (!rt.look(k634, s532)) {
                zf::Acc acc536(st);
                for (zf::Arcs it533(st, t526); it533.next();) {
                  rt.tick();
                  const zf::Label h534 = it533.label;
                  const zf::S t535 = it533.target;
                  zf::Key k538(-488962855);
                  k538.add(-875139974);
                  k538.add(h534);
                  k538.add(t535);
                  k538.add(p540);
                  k538.add(q513);
                  k538.add(q514);
                  zf::S r537;
                  if (!rt.look(k538, r537)) {
                    const zf::Path hp548 = zf::Path::one(h534);
                    const zf::Path p549 = zf::Path::cat(p540, hp548);
                    zf::S s541;
                    zf::Key k633(494755522);
                    k633.add(217448514);
                    k633.add(t535);
                    k633.add(p549);
                    k633.add(q513);
                    k633.add(q514);
                    if (!rt.look(k633, s541)) {
                      zf::Acc acc545(st);
                      for (zf::Arcs it542(st, t535); it542.next();) {
                        rt.tick();
                        const zf::Label h543 = it542.label;
                        const zf::S t544 = it542.target;
                        zf::Key k547(494755522);
                        k547.add(-217448515);
                        k547.add(h543);
                        k547.add(t544);
                        k547.add(p549);
                        k547.add(q513);
                        k547.add(q514);
                        zf::S r546;
                        if (!rt.look(k547, r546)) {
                          const zf::Path hp557 = zf::Path::one(h543);
                          const zf::Path p558 = zf::Path::cat(p549, hp557);
                          const zf::Path p559 = zf::Path::cat(q513, p558);
                          zf::S s550;
                          zf::Key k632(-1568081495);
                          k632.add(565230018);
                          k632.add(t544);
                          k632.add(q514);
                          k632.add(p559);
                          if (!rt.look(k632, s550)) {
                            zf::Acc acc554(st);
                            for (zf::Arcs it551(st, t544); it551.next();) {
                              rt.tick();
                              const zf::Label h552 = it551.label;
                              const zf::S t553 = it551.target;
                              zf::Key k556(-1568081495);
                              k556.add(-565230019);
                              k556.add(h552);
                              k556.add(t553);
                              k556.add(q514);
                              k556.add(p559);
                              zf::S r555;
                              if (!rt.look(k556, r555)) {
                                const zf::Path hp567 = zf::Path::one(h552);
                                zf::S s560;
                                zf::Key k631(1132321126);
                                k631.add(1189294632);
                                k631.add(t553);
                                k631.add(hp567);
                                k631.add(q514);
                                k631.add(p559);
                                if (!rt.look(k631, s560)) {
                                  zf::Acc acc564(st);
                                  for (zf::Arcs it561(st, t553); it561.next();) {
                                    rt.tick();
                                    const zf::Label h562 = it561.label;
                                    const zf::S t563 = it561.target;
                                    zf::Key k566(1132321126);
                                    k566.add(-1189294633);
                                    k566.add(h562);
                                    k566.add(t563);
                                    k566.add(hp567);
                                    k566.add(q514);
                                    k566.add(p559);
                                    zf::S r565;
                                    if (!rt.look(k566, r565)) {
                                      const zf::Path hp575 = zf::Path::one(h562);
                                      const zf::Path p576 = zf::Path::cat(hp567, hp575);
                                      zf::S s568;
                                      zf::Key k630(-420261711);
                                      k630.add(1930088547);
                                      k630.add(t563);
                                      k630.add(p576);
                                      k630.add(q514);
                                      k630.add(p559);
                                      if (!rt.look(k630, s568)) {
                                        zf::Acc acc572(st);
                                        for (zf::Arcs it569(st, t563); it569.next();) {
                                          rt.tick();
                                          const zf::Label h570 = it569.label;
                                          const zf::S t571 = it569.target;
                                          zf::Key k574(-420261711);
                                          k574.add(-1930088548);
                                          k574.add(h570);
                                          k574.add(t571);
                                          k574.add(p576);
                                          k574.add(q514);
                                          k574.add(p559);
                                          zf::S r573;
                                          if (!rt.look(k574, r573)) {
                                            const zf::Path hp584 = zf::Path::one(h570);
                                            const zf::Path p585 = zf::Path::cat(p576, hp584);
                                            zf::S s577;
                                            zf::Key k629(-150883387);
                                            k629.add(1273266340);
                                            k629.add(t571);
                                            k629.add(p585);
                                            k629.add(q514);
                                            k629.add(p559);
                                            if (!rt.look(k629, s577)) {
                                              zf::Acc acc581(st);
                                              for (zf::Arcs it578(st, t571); it578.next();) {
                                                rt.tick();
                                                const zf::Label h579 = it578.label;
                                                const zf::S t580 = it578.target;
                                                zf::Key k583(-150883387);
                                                k583.add(-1273266341);
                                                k583.add(h579);
                                                k583.add(t580);
                                                k583.add(p585);
                                                k583.add(q514);
                                                k583.add(p559);
                                                zf::S r582;
                                                if (!rt.look(k583, r582)) {
                                                const zf::Path hp593 = zf::Path::one(h579);
                                                const zf::Path p594 = zf::Path::cat(p585, hp593);
                                                zf::S s586;
                                                zf::Key k628(-445570192);
                                                k628.add(-1324378671);
                                                k628.add(t580);
                                                k628.add(p594);
                                                k628.add(q514);
                                                k628.add(p559);
                                                if (!rt.look(k628, s586)) {
                                                zf::Acc acc590(st);
                                                for (zf::Arcs it587(st, t580); it587.next();) {
                                                rt.tick();
                                                const zf::Label h588 = it587.label;
                                                const zf::S t589 = it587.target;
                                                zf::Key k592(-445570192);
                                                k592.add(1324378670);
                                                k592.add(h588);
                                                k592.add(t589);
                                                k592.add(p594);
                                                k592.add(q514);
                                                k592.add(p559);
                                                zf::S r591;
                                                if (!rt.look(k592, r591)) {
                                                const zf::Path hp602 = zf::Path::one(h588);
                                                const zf::Path p603 = zf::Path::cat(p594, hp602);
                                                zf::S s595;
                                                zf::Key k627(137567243);
                                                k627.add(9030486);
                                                k627.add(t589);
                                                k627.add(p603);
                                                k627.add(q514);
                                                k627.add(p559);
                                                if (!rt.look(k627, s595)) {
                                                zf::Acc acc599(st);
                                                for (zf::Arcs it596(st, t589); it596.next();) {
                                                rt.tick();
                                                const zf::Label h597 = it596.label;
                                                const zf::S t598 = it596.target;
                                                zf::Key k601(137567243);
                                                k601.add(-9030487);
                                                k601.add(h597);
                                                k601.add(t598);
                                                k601.add(p603);
                                                k601.add(q514);
                                                k601.add(p559);
                                                zf::S r600;
                                                if (!rt.look(k601, r600)) {
                                                const zf::Path hp611 = zf::Path::one(h597);
                                                const zf::Path p612 = zf::Path::cat(p603, hp611);
                                                zf::S s604;
                                                zf::Key k626(1416567363);
                                                k626.add(-1430456801);
                                                k626.add(t598);
                                                k626.add(p612);
                                                k626.add(q514);
                                                k626.add(p559);
                                                if (!rt.look(k626, s604)) {
                                                zf::Acc acc608(st);
                                                for (zf::Arcs it605(st, t598); it605.next();) {
                                                rt.tick();
                                                const zf::Label h606 = it605.label;
                                                const zf::S t607 = it605.target;
                                                zf::Key k610(1416567363);
                                                k610.add(1430456800);
                                                k610.add(h606);
                                                k610.add(t607);
                                                k610.add(p612);
                                                k610.add(q514);
                                                k610.add(p559);
                                                zf::S r609;
                                                if (!rt.look(k610, r609)) {
                                                const zf::Path hp620 = zf::Path::one(h606);
                                                const zf::Path p621 = zf::Path::cat(p612, hp620);
                                                zf::S s613;
                                                zf::Key k625(-1430745134);
                                                k625.add(-874013106);
                                                k625.add(t607);
                                                k625.add(q514);
                                                k625.add(p621);
                                                k625.add(p559);
                                                if (!rt.look(k625, s613)) {
                                                zf::Acc acc617(st);
                                                for (zf::Arcs it614(st, t607); it614.next();) {
                                                rt.tick();
                                                const zf::Label h615 = it614.label;
                                                const zf::S t616 = it614.target;
                                                zf::Key k619(-1430745134);
                                                k619.add(874013105);
                                                k619.add(h615);
                                                k619.add(t616);
                                                k619.add(q514);
                                                k619.add(p621);
                                                k619.add(p559);
                                                zf::S r618;
                                                if (!rt.look(k619, r618)) {
                                                const zf::Path hp622 = zf::Path::one(h615);
                                                const zf::Path p623 = zf::Path::cat(p621, hp622);
                                                const zf::Path p624 = zf::Path::cat(p559, p623);
                                                  r618 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q514), zf::base(t616)))))))))))))))))))))))))))))))))), p624));
                                                  rt.keep(k619, r618);
                                                }
                                                acc617.add(r618);
                                                }
                                                s613 = acc617.done();
                                                  rt.keep(k625, s613);
                                                }
                                                  r609 = s613;
                                                  rt.keep(k610, r609);
                                                }
                                                acc608.add(r609);
                                                }
                                                s604 = acc608.done();
                                                  rt.keep(k626, s604);
                                                }
                                                  r600 = s604;
                                                  rt.keep(k601, r600);
                                                }
                                                acc599.add(r600);
                                                }
                                                s595 = acc599.done();
                                                  rt.keep(k627, s595);
                                                }
                                                  r591 = s595;
                                                  rt.keep(k592, r591);
                                                }
                                                acc590.add(r591);
                                                }
                                                s586 = acc590.done();
                                                  rt.keep(k628, s586);
                                                }
                                                  r582 = s586;
                                                  rt.keep(k583, r582);
                                                }
                                                acc581.add(r582);
                                              }
                                              s577 = acc581.done();
                                              rt.keep(k629, s577);
                                            }
                                            r573 = s577;
                                            rt.keep(k574, r573);
                                          }
                                          acc572.add(r573);
                                        }
                                        s568 = acc572.done();
                                        rt.keep(k630, s568);
                                      }
                                      r565 = s568;
                                      rt.keep(k566, r565);
                                    }
                                    acc564.add(r565);
                                  }
                                  s560 = acc564.done();
                                  rt.keep(k631, s560);
                                }
                                r555 = s560;
                                rt.keep(k556, r555);
                              }
                              acc554.add(r555);
                            }
                            s550 = acc554.done();
                            rt.keep(k632, s550);
                          }
                          r546 = s550;
                          rt.keep(k547, r546);
                        }
                        acc545.add(r546);
                      }
                      s541 = acc545.done();
                      rt.keep(k633, s541);
                    }
                    r537 = s541;
                    rt.keep(k538, r537);
                  }
                  acc536.add(r537);
                }
                s532 = acc536.done();
                rt.keep(k634, s532);
              }
              r528 = s532;
              rt.keep(k529, r528);
            }
            acc527.add(r528);
          }
          s523 = acc527.done();
          rt.keep(k635, s523);
        }
        r521 = s523;
        rt.keep(k522, r521);
      }
      acc520.add(r521);
    }
    s516 = acc520.done();
    rt.keep(k636, s516);
  }
  return s516;
}
static zf::S f839(zf::Rt& rt, zf::S q833, const zf::Path& q836, const zf::Path& q837, zf::S q838) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s840;
  zf::Key k960(1037084676);
  k960.add(-502105753);
  k960.add(q833);
  k960.add(q836);
  k960.add(q837);
  k960.add(q838);
  if (!rt.look(k960, s840)) {
    zf::Acc acc844(st);
    for (zf::Arcs it841(st, q833); it841.next();) {
      rt.tick();
      const zf::Label h842 = it841.label;
      const zf::S t843 = it841.target;
      zf::Key k846(1037084676);
      k846.add(502105752);
      k846.add(h842);
      k846.add(t843);
      k846.add(q836);
      k846.add(q837);
      k846.add(q838);
      zf::S r845;
      if (!rt.look(k846, r845)) {
        const zf::Path hp854 = zf::Path::one(h842);
        const zf::Path p855 = zf::Path::cat(q836, hp854);
        zf::S s847;
        zf::Key k959(322275390);
        k959.add(-1292208064);
        k959.add(t843);
        k959.add(p855);
        k959.add(q837);
        k959.add(q838);
        if (!rt.look(k959, s847)) {
          zf::Acc acc851(st);
          for (zf::Arcs it848(st, t843); it848.next();) {
            rt.tick();
            const zf::Label h849 = it848.label;
            const zf::S t850 = it848.target;
            zf::Key k853(322275390);
            k853.add(1292208063);
            k853.add(h849);
            k853.add(t850);
            k853.add(p855);
            k853.add(q837);
            k853.add(q838);
            zf::S r852;
            if (!rt.look(k853, r852)) {
              const zf::Path hp863 = zf::Path::one(h849);
              const zf::Path p864 = zf::Path::cat(p855, hp863);
              zf::S s856;
              zf::Key k958(-488962855);
              k958.add(875139973);
              k958.add(t850);
              k958.add(p864);
              k958.add(q837);
              k958.add(q838);
              if (!rt.look(k958, s856)) {
                zf::Acc acc860(st);
                for (zf::Arcs it857(st, t850); it857.next();) {
                  rt.tick();
                  const zf::Label h858 = it857.label;
                  const zf::S t859 = it857.target;
                  zf::Key k862(-488962855);
                  k862.add(-875139974);
                  k862.add(h858);
                  k862.add(t859);
                  k862.add(p864);
                  k862.add(q837);
                  k862.add(q838);
                  zf::S r861;
                  if (!rt.look(k862, r861)) {
                    const zf::Path hp872 = zf::Path::one(h858);
                    const zf::Path p873 = zf::Path::cat(p864, hp872);
                    zf::S s865;
                    zf::Key k957(494755522);
                    k957.add(217448514);
                    k957.add(t859);
                    k957.add(p873);
                    k957.add(q837);
                    k957.add(q838);
                    if (!rt.look(k957, s865)) {
                      zf::Acc acc869(st);
                      for (zf::Arcs it866(st, t859); it866.next();) {
                        rt.tick();
                        const zf::Label h867 = it866.label;
                        const zf::S t868 = it866.target;
                        zf::Key k871(494755522);
                        k871.add(-217448515);
                        k871.add(h867);
                        k871.add(t868);
                        k871.add(p873);
                        k871.add(q837);
                        k871.add(q838);
                        zf::S r870;
                        if (!rt.look(k871, r870)) {
                          const zf::Path hp881 = zf::Path::one(h867);
                          const zf::Path p882 = zf::Path::cat(p873, hp881);
                          const zf::Path p883 = zf::Path::cat(q837, p882);
                          zf::S s874;
                          zf::Key k956(-1568081495);
                          k956.add(565230018);
                          k956.add(t868);
                          k956.add(q838);
                          k956.add(p883);
                          if (!rt.look(k956, s874)) {
                            zf::Acc acc878(st);
                            for (zf::Arcs it875(st, t868); it875.next();) {
                              rt.tick();
                              const zf::Label h876 = it875.label;
                              const zf::S t877 = it875.target;
                              zf::Key k880(-1568081495);
                              k880.add(-565230019);
                              k880.add(h876);
                              k880.add(t877);
                              k880.add(q838);
                              k880.add(p883);
                              zf::S r879;
                              if (!rt.look(k880, r879)) {
                                const zf::Path hp891 = zf::Path::one(h876);
                                zf::S s884;
                                zf::Key k955(1132321126);
                                k955.add(1189294632);
                                k955.add(t877);
                                k955.add(hp891);
                                k955.add(q838);
                                k955.add(p883);
                                if (!rt.look(k955, s884)) {
                                  zf::Acc acc888(st);
                                  for (zf::Arcs it885(st, t877); it885.next();) {
                                    rt.tick();
                                    const zf::Label h886 = it885.label;
                                    const zf::S t887 = it885.target;
                                    zf::Key k890(1132321126);
                                    k890.add(-1189294633);
                                    k890.add(h886);
                                    k890.add(t887);
                                    k890.add(hp891);
                                    k890.add(q838);
                                    k890.add(p883);
                                    zf::S r889;
                                    if (!rt.look(k890, r889)) {
                                      const zf::Path hp899 = zf::Path::one(h886);
                                      const zf::Path p900 = zf::Path::cat(hp891, hp899);
                                      zf::S s892;
                                      zf::Key k954(-420261711);
                                      k954.add(1930088547);
                                      k954.add(t887);
                                      k954.add(p900);
                                      k954.add(q838);
                                      k954.add(p883);
                                      if (!rt.look(k954, s892)) {
                                        zf::Acc acc896(st);
                                        for (zf::Arcs it893(st, t887); it893.next();) {
                                          rt.tick();
                                          const zf::Label h894 = it893.label;
                                          const zf::S t895 = it893.target;
                                          zf::Key k898(-420261711);
                                          k898.add(-1930088548);
                                          k898.add(h894);
                                          k898.add(t895);
                                          k898.add(p900);
                                          k898.add(q838);
                                          k898.add(p883);
                                          zf::S r897;
                                          if (!rt.look(k898, r897)) {
                                            const zf::Path hp908 = zf::Path::one(h894);
                                            const zf::Path p909 = zf::Path::cat(p900, hp908);
                                            zf::S s901;
                                            zf::Key k953(-150883387);
                                            k953.add(1273266340);
                                            k953.add(t895);
                                            k953.add(p909);
                                            k953.add(q838);
                                            k953.add(p883);
                                            if (!rt.look(k953, s901)) {
                                              zf::Acc acc905(st);
                                              for (zf::Arcs it902(st, t895); it902.next();) {
                                                rt.tick();
                                                const zf::Label h903 = it902.label;
                                                const zf::S t904 = it902.target;
                                                zf::Key k907(-150883387);
                                                k907.add(-1273266341);
                                                k907.add(h903);
                                                k907.add(t904);
                                                k907.add(p909);
                                                k907.add(q838);
                                                k907.add(p883);
                                                zf::S r906;
                                                if (!rt.look(k907, r906)) {
                                                const zf::Path hp917 = zf::Path::one(h903);
                                                const zf::Path p918 = zf::Path::cat(p909, hp917);
                                                zf::S s910;
                                                zf::Key k952(-445570192);
                                                k952.add(-1324378671);
                                                k952.add(t904);
                                                k952.add(p918);
                                                k952.add(q838);
                                                k952.add(p883);
                                                if (!rt.look(k952, s910)) {
                                                zf::Acc acc914(st);
                                                for (zf::Arcs it911(st, t904); it911.next();) {
                                                rt.tick();
                                                const zf::Label h912 = it911.label;
                                                const zf::S t913 = it911.target;
                                                zf::Key k916(-445570192);
                                                k916.add(1324378670);
                                                k916.add(h912);
                                                k916.add(t913);
                                                k916.add(p918);
                                                k916.add(q838);
                                                k916.add(p883);
                                                zf::S r915;
                                                if (!rt.look(k916, r915)) {
                                                const zf::Path hp926 = zf::Path::one(h912);
                                                const zf::Path p927 = zf::Path::cat(p918, hp926);
                                                zf::S s919;
                                                zf::Key k951(137567243);
                                                k951.add(9030486);
                                                k951.add(t913);
                                                k951.add(p927);
                                                k951.add(q838);
                                                k951.add(p883);
                                                if (!rt.look(k951, s919)) {
                                                zf::Acc acc923(st);
                                                for (zf::Arcs it920(st, t913); it920.next();) {
                                                rt.tick();
                                                const zf::Label h921 = it920.label;
                                                const zf::S t922 = it920.target;
                                                zf::Key k925(137567243);
                                                k925.add(-9030487);
                                                k925.add(h921);
                                                k925.add(t922);
                                                k925.add(p927);
                                                k925.add(q838);
                                                k925.add(p883);
                                                zf::S r924;
                                                if (!rt.look(k925, r924)) {
                                                const zf::Path hp935 = zf::Path::one(h921);
                                                const zf::Path p936 = zf::Path::cat(p927, hp935);
                                                zf::S s928;
                                                zf::Key k950(1416567363);
                                                k950.add(-1430456801);
                                                k950.add(t922);
                                                k950.add(p936);
                                                k950.add(q838);
                                                k950.add(p883);
                                                if (!rt.look(k950, s928)) {
                                                zf::Acc acc932(st);
                                                for (zf::Arcs it929(st, t922); it929.next();) {
                                                rt.tick();
                                                const zf::Label h930 = it929.label;
                                                const zf::S t931 = it929.target;
                                                zf::Key k934(1416567363);
                                                k934.add(1430456800);
                                                k934.add(h930);
                                                k934.add(t931);
                                                k934.add(p936);
                                                k934.add(q838);
                                                k934.add(p883);
                                                zf::S r933;
                                                if (!rt.look(k934, r933)) {
                                                const zf::Path hp944 = zf::Path::one(h930);
                                                const zf::Path p945 = zf::Path::cat(p936, hp944);
                                                zf::S s937;
                                                zf::Key k949(-1430745134);
                                                k949.add(-874013106);
                                                k949.add(t931);
                                                k949.add(q838);
                                                k949.add(p945);
                                                k949.add(p883);
                                                if (!rt.look(k949, s937)) {
                                                zf::Acc acc941(st);
                                                for (zf::Arcs it938(st, t931); it938.next();) {
                                                rt.tick();
                                                const zf::Label h939 = it938.label;
                                                const zf::S t940 = it938.target;
                                                zf::Key k943(-1430745134);
                                                k943.add(874013105);
                                                k943.add(h939);
                                                k943.add(t940);
                                                k943.add(q838);
                                                k943.add(p945);
                                                k943.add(p883);
                                                zf::S r942;
                                                if (!rt.look(k943, r942)) {
                                                const zf::Path hp946 = zf::Path::one(h939);
                                                const zf::Path p947 = zf::Path::cat(p945, hp946);
                                                const zf::Path p948 = zf::Path::cat(p883, p947);
                                                  r942 = zf::mat(st, zf::wrap(zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q838), zf::base(t940)))))))))))))))))))))))))))))))))), p948));
                                                  rt.keep(k943, r942);
                                                }
                                                acc941.add(r942);
                                                }
                                                s937 = acc941.done();
                                                  rt.keep(k949, s937);
                                                }
                                                  r933 = s937;
                                                  rt.keep(k934, r933);
                                                }
                                                acc932.add(r933);
                                                }
                                                s928 = acc932.done();
                                                  rt.keep(k950, s928);
                                                }
                                                  r924 = s928;
                                                  rt.keep(k925, r924);
                                                }
                                                acc923.add(r924);
                                                }
                                                s919 = acc923.done();
                                                  rt.keep(k951, s919);
                                                }
                                                  r915 = s919;
                                                  rt.keep(k916, r915);
                                                }
                                                acc914.add(r915);
                                                }
                                                s910 = acc914.done();
                                                  rt.keep(k952, s910);
                                                }
                                                  r906 = s910;
                                                  rt.keep(k907, r906);
                                                }
                                                acc905.add(r906);
                                              }
                                              s901 = acc905.done();
                                              rt.keep(k953, s901);
                                            }
                                            r897 = s901;
                                            rt.keep(k898, r897);
                                          }
                                          acc896.add(r897);
                                        }
                                        s892 = acc896.done();
                                        rt.keep(k954, s892);
                                      }
                                      r889 = s892;
                                      rt.keep(k890, r889);
                                    }
                                    acc888.add(r889);
                                  }
                                  s884 = acc888.done();
                                  rt.keep(k955, s884);
                                }
                                r879 = s884;
                                rt.keep(k880, r879);
                              }
                              acc878.add(r879);
                            }
                            s874 = acc878.done();
                            rt.keep(k956, s874);
                          }
                          r870 = s874;
                          rt.keep(k871, r870);
                        }
                        acc869.add(r870);
                      }
                      s865 = acc869.done();
                      rt.keep(k957, s865);
                    }
                    r861 = s865;
                    rt.keep(k862, r861);
                  }
                  acc860.add(r861);
                }
                s856 = acc860.done();
                rt.keep(k958, s856);
              }
              r852 = s856;
              rt.keep(k853, r852);
            }
            acc851.add(r852);
          }
          s847 = acc851.done();
          rt.keep(k959, s847);
        }
        r845 = s847;
        rt.keep(k846, r845);
      }
      acc844.add(r845);
    }
    s840 = acc844.done();
    rt.keep(k960, s840);
  }
  return s840;
}
static zf::S r1s(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k330(-2);
  k330.add(b0);
  k330.add(b1);
  k330.add(b2);
  zf::S res331;
  if (rt.look(k330, res331)) return res331;
  bool same332 = true;
  if (same332) {
    zf::S s333;
    {
      zf::Acc acc337(st);
      for (zf::Arcs it334(st, b2); it334.next();) {
        rt.tick();
        const zf::Label h335 = it334.label;
        const zf::S t336 = it334.target;
        zf::Key k339(-1051273147);
        k339.add(1277067306);
        k339.add(h335);
        k339.add(t336);
        k339.add(b0);
        zf::S r338;
        if (!rt.look(k339, r338)) {
          const zf::Path hp347 = zf::Path::one(h335);
          zf::S s340;
          zf::Key k656(928325282);
          k656.add(-1089102089);
          k656.add(t336);
          k656.add(hp347);
          k656.add(b0);
          if (!rt.look(k656, s340)) {
            zf::Acc acc344(st);
            for (zf::Arcs it341(st, t336); it341.next();) {
              rt.tick();
              const zf::Label h342 = it341.label;
              const zf::S t343 = it341.target;
              zf::Key k346(928325282);
              k346.add(1089102088);
              k346.add(h342);
              k346.add(t343);
              k346.add(hp347);
              k346.add(b0);
              zf::S r345;
              if (!rt.look(k346, r345)) {
                const zf::Path hp355 = zf::Path::one(h342);
                const zf::Path p356 = zf::Path::cat(hp347, hp355);
                zf::S s348;
                zf::Key k655(532613063);
                k655.add(-1044808049);
                k655.add(t343);
                k655.add(p356);
                k655.add(b0);
                if (!rt.look(k655, s348)) {
                  zf::Acc acc352(st);
                  for (zf::Arcs it349(st, t343); it349.next();) {
                    rt.tick();
                    const zf::Label h350 = it349.label;
                    const zf::S t351 = it349.target;
                    zf::Key k354(532613063);
                    k354.add(1044808048);
                    k354.add(h350);
                    k354.add(t351);
                    k354.add(p356);
                    k354.add(b0);
                    zf::S r353;
                    if (!rt.look(k354, r353)) {
                      const zf::Path hp364 = zf::Path::one(h350);
                      const zf::Path p365 = zf::Path::cat(p356, hp364);
                      zf::S s357;
                      zf::Key k654(1799046251);
                      k654.add(817680821);
                      k654.add(t351);
                      k654.add(p365);
                      k654.add(b0);
                      if (!rt.look(k654, s357)) {
                        zf::Acc acc361(st);
                        for (zf::Arcs it358(st, t351); it358.next();) {
                          rt.tick();
                          const zf::Label h359 = it358.label;
                          const zf::S t360 = it358.target;
                          zf::Key k363(1799046251);
                          k363.add(-817680822);
                          k363.add(h359);
                          k363.add(t360);
                          k363.add(p365);
                          k363.add(b0);
                          zf::S r362;
                          if (!rt.look(k363, r362)) {
                            const zf::Path hp373 = zf::Path::one(h359);
                            const zf::Path p374 = zf::Path::cat(p365, hp373);
                            zf::S s366;
                            zf::Key k653(-2048049126);
                            k653.add(-1363608571);
                            k653.add(t360);
                            k653.add(p374);
                            k653.add(b0);
                            if (!rt.look(k653, s366)) {
                              zf::Acc acc370(st);
                              for (zf::Arcs it367(st, t360); it367.next();) {
                                rt.tick();
                                const zf::Label h368 = it367.label;
                                const zf::S t369 = it367.target;
                                zf::Key k372(-2048049126);
                                k372.add(1363608570);
                                k372.add(h368);
                                k372.add(t369);
                                k372.add(p374);
                                k372.add(b0);
                                zf::S r371;
                                if (!rt.look(k372, r371)) {
                                  const zf::Path hp382 = zf::Path::one(h368);
                                  const zf::Path p383 = zf::Path::cat(p374, hp382);
                                  zf::S s375;
                                  zf::Key k652(-11651069);
                                  k652.add(770930895);
                                  k652.add(t369);
                                  k652.add(p383);
                                  k652.add(b0);
                                  if (!rt.look(k652, s375)) {
                                    zf::Acc acc379(st);
                                    for (zf::Arcs it376(st, t369); it376.next();) {
                                      rt.tick();
                                      const zf::Label h377 = it376.label;
                                      const zf::S t378 = it376.target;
                                      zf::Key k381(-11651069);
                                      k381.add(-770930896);
                                      k381.add(h377);
                                      k381.add(t378);
                                      k381.add(p383);
                                      k381.add(b0);
                                      zf::S r380;
                                      if (!rt.look(k381, r380)) {
                                        const zf::Path hp391 = zf::Path::one(h377);
                                        const zf::Path p392 = zf::Path::cat(p383, hp391);
                                        zf::S s384;
                                        zf::Key k651(-1405827341);
                                        k651.add(-154225541);
                                        k651.add(t378);
                                        k651.add(p392);
                                        k651.add(b0);
                                        if (!rt.look(k651, s384)) {
                                          zf::Acc acc388(st);
                                          for (zf::Arcs it385(st, t378); it385.next();) {
                                            rt.tick();
                                            const zf::Label h386 = it385.label;
                                            const zf::S t387 = it385.target;
                                            zf::Key k390(-1405827341);
                                            k390.add(154225540);
                                            k390.add(h386);
                                            k390.add(t387);
                                            k390.add(p392);
                                            k390.add(b0);
                                            zf::S r389;
                                            if (!rt.look(k390, r389)) {
                                              const zf::Path hp400 = zf::Path::one(h386);
                                              const zf::Path p401 = zf::Path::cat(p392, hp400);
                                              zf::S s393;
                                              zf::Key k650(101801192);
                                              k650.add(1860599614);
                                              k650.add(t387);
                                              k650.add(p401);
                                              k650.add(b0);
                                              if (!rt.look(k650, s393)) {
                                                zf::Acc acc397(st);
                                                for (zf::Arcs it394(st, t387); it394.next();) {
                                                rt.tick();
                                                const zf::Label h395 = it394.label;
                                                const zf::S t396 = it394.target;
                                                zf::Key k399(101801192);
                                                k399.add(-1860599615);
                                                k399.add(h395);
                                                k399.add(t396);
                                                k399.add(p401);
                                                k399.add(b0);
                                                zf::S r398;
                                                if (!rt.look(k399, r398)) {
                                                const zf::Path hp409 = zf::Path::one(h395);
                                                const zf::Path p410 = zf::Path::cat(p401, hp409);
                                                zf::S s402;
                                                zf::Key k649(-1818937403);
                                                k649.add(-53641655);
                                                k649.add(t396);
                                                k649.add(p410);
                                                k649.add(b0);
                                                if (!rt.look(k649, s402)) {
                                                zf::Acc acc406(st);
                                                for (zf::Arcs it403(st, t396); it403.next();) {
                                                rt.tick();
                                                const zf::Label h404 = it403.label;
                                                const zf::S t405 = it403.target;
                                                zf::Key k408(-1818937403);
                                                k408.add(53641654);
                                                k408.add(h404);
                                                k408.add(t405);
                                                k408.add(p410);
                                                k408.add(b0);
                                                zf::S r407;
                                                if (!rt.look(k408, r407)) {
                                                const zf::Path hp418 = zf::Path::one(h404);
                                                zf::S s411;
                                                zf::Key k648(-93626346);
                                                k648.add(545649648);
                                                k648.add(t405);
                                                k648.add(hp418);
                                                k648.add(p410);
                                                k648.add(b0);
                                                if (!rt.look(k648, s411)) {
                                                zf::Acc acc415(st);
                                                for (zf::Arcs it412(st, t405); it412.next();) {
                                                rt.tick();
                                                const zf::Label h413 = it412.label;
                                                const zf::S t414 = it412.target;
                                                zf::Key k417(-93626346);
                                                k417.add(-545649649);
                                                k417.add(h413);
                                                k417.add(t414);
                                                k417.add(hp418);
                                                k417.add(p410);
                                                k417.add(b0);
                                                zf::S r416;
                                                if (!rt.look(k417, r416)) {
                                                const zf::Path hp426 = zf::Path::one(h413);
                                                const zf::Path p427 = zf::Path::cat(hp418, hp426);
                                                zf::S s419;
                                                zf::Key k647(-904632090);
                                                k647.add(1894766596);
                                                k647.add(t414);
                                                k647.add(p427);
                                                k647.add(p410);
                                                k647.add(b0);
                                                if (!rt.look(k647, s419)) {
                                                zf::Acc acc423(st);
                                                for (zf::Arcs it420(st, t414); it420.next();) {
                                                rt.tick();
                                                const zf::Label h421 = it420.label;
                                                const zf::S t422 = it420.target;
                                                zf::Key k425(-904632090);
                                                k425.add(-1894766597);
                                                k425.add(h421);
                                                k425.add(t422);
                                                k425.add(p427);
                                                k425.add(p410);
                                                k425.add(b0);
                                                zf::S r424;
                                                if (!rt.look(k425, r424)) {
                                                const zf::Path hp435 = zf::Path::one(h421);
                                                const zf::Path p436 = zf::Path::cat(p427, hp435);
                                                zf::S s428;
                                                zf::Key k646(1293620106);
                                                k646.add(-917163264);
                                                k646.add(t422);
                                                k646.add(p436);
                                                k646.add(p410);
                                                k646.add(b0);
                                                if (!rt.look(k646, s428)) {
                                                zf::Acc acc432(st);
                                                for (zf::Arcs it429(st, t422); it429.next();) {
                                                rt.tick();
                                                const zf::Label h430 = it429.label;
                                                const zf::S t431 = it429.target;
                                                zf::Key k434(1293620106);
                                                k434.add(917163263);
                                                k434.add(h430);
                                                k434.add(t431);
                                                k434.add(p436);
                                                k434.add(p410);
                                                k434.add(b0);
                                                zf::S r433;
                                                if (!rt.look(k434, r433)) {
                                                const zf::Path hp444 = zf::Path::one(h430);
                                                const zf::Path p445 = zf::Path::cat(p436, hp444);
                                                zf::S s437;
                                                zf::Key k645(-2078241681);
                                                k645.add(1393523499);
                                                k645.add(t431);
                                                k645.add(p445);
                                                k645.add(p410);
                                                k645.add(b0);
                                                if (!rt.look(k645, s437)) {
                                                zf::Acc acc441(st);
                                                for (zf::Arcs it438(st, t431); it438.next();) {
                                                rt.tick();
                                                const zf::Label h439 = it438.label;
                                                const zf::S t440 = it438.target;
                                                zf::Key k443(-2078241681);
                                                k443.add(-1393523500);
                                                k443.add(h439);
                                                k443.add(t440);
                                                k443.add(p445);
                                                k443.add(p410);
                                                k443.add(b0);
                                                zf::S r442;
                                                if (!rt.look(k443, r442)) {
                                                const zf::Path hp453 = zf::Path::one(h439);
                                                const zf::Path p454 = zf::Path::cat(p445, hp453);
                                                zf::S s446;
                                                zf::Key k644(1302763647);
                                                k644.add(-849617718);
                                                k644.add(t440);
                                                k644.add(p454);
                                                k644.add(p410);
                                                k644.add(b0);
                                                if (!rt.look(k644, s446)) {
                                                zf::Acc acc450(st);
                                                for (zf::Arcs it447(st, t440); it447.next();) {
                                                rt.tick();
                                                const zf::Label h448 = it447.label;
                                                const zf::S t449 = it447.target;
                                                zf::Key k452(1302763647);
                                                k452.add(849617717);
                                                k452.add(h448);
                                                k452.add(t449);
                                                k452.add(p454);
                                                k452.add(p410);
                                                k452.add(b0);
                                                zf::S r451;
                                                if (!rt.look(k452, r451)) {
                                                const zf::Path hp462 = zf::Path::one(h448);
                                                const zf::Path p463 = zf::Path::cat(p454, hp462);
                                                zf::S s455;
                                                zf::Key k643(273853788);
                                                k643.add(1989641025);
                                                k643.add(t449);
                                                k643.add(p463);
                                                k643.add(p410);
                                                k643.add(b0);
                                                if (!rt.look(k643, s455)) {
                                                zf::Acc acc459(st);
                                                for (zf::Arcs it456(st, t449); it456.next();) {
                                                rt.tick();
                                                const zf::Label h457 = it456.label;
                                                const zf::S t458 = it456.target;
                                                zf::Key k461(273853788);
                                                k461.add(-1989641026);
                                                k461.add(h457);
                                                k461.add(t458);
                                                k461.add(p463);
                                                k461.add(p410);
                                                k461.add(b0);
                                                zf::S r460;
                                                if (!rt.look(k461, r460)) {
                                                const zf::Path hp471 = zf::Path::one(h457);
                                                const zf::Path p472 = zf::Path::cat(p463, hp471);
                                                zf::S s464;
                                                zf::Key k642(543637261);
                                                k642.add(-610396108);
                                                k642.add(t458);
                                                k642.add(p472);
                                                k642.add(p410);
                                                k642.add(b0);
                                                if (!rt.look(k642, s464)) {
                                                zf::Acc acc468(st);
                                                for (zf::Arcs it465(st, t458); it465.next();) {
                                                rt.tick();
                                                const zf::Label h466 = it465.label;
                                                const zf::S t467 = it465.target;
                                                zf::Key k470(543637261);
                                                k470.add(610396107);
                                                k470.add(h466);
                                                k470.add(t467);
                                                k470.add(p472);
                                                k470.add(p410);
                                                k470.add(b0);
                                                zf::S r469;
                                                if (!rt.look(k470, r469)) {
                                                const zf::Path hp480 = zf::Path::one(h466);
                                                const zf::Path p481 = zf::Path::cat(p472, hp480);
                                                const zf::Path p482 = zf::Path::cat(p410, p481);
                                                zf::S s473;
                                                zf::Key k641(1296397919);
                                                k641.add(-1864089024);
                                                k641.add(t467);
                                                k641.add(p482);
                                                k641.add(b0);
                                                if (!rt.look(k641, s473)) {
                                                zf::Acc acc477(st);
                                                for (zf::Arcs it474(st, t467); it474.next();) {
                                                rt.tick();
                                                const zf::Label h475 = it474.label;
                                                const zf::S t476 = it474.target;
                                                zf::Key k479(1296397919);
                                                k479.add(1864089023);
                                                k479.add(h475);
                                                k479.add(t476);
                                                k479.add(p482);
                                                k479.add(b0);
                                                zf::S r478;
                                                if (!rt.look(k479, r478)) {
                                                const zf::Path hp490 = zf::Path::one(h475);
                                                zf::S s483;
                                                zf::Key k640(-1384578038);
                                                k640.add(-1655767054);
                                                k640.add(t476);
                                                k640.add(hp490);
                                                k640.add(p482);
                                                k640.add(b0);
                                                if (!rt.look(k640, s483)) {
                                                zf::Acc acc487(st);
                                                for (zf::Arcs it484(st, t476); it484.next();) {
                                                rt.tick();
                                                const zf::Label h485 = it484.label;
                                                const zf::S t486 = it484.target;
                                                zf::Key k489(-1384578038);
                                                k489.add(1655767053);
                                                k489.add(h485);
                                                k489.add(t486);
                                                k489.add(hp490);
                                                k489.add(p482);
                                                k489.add(b0);
                                                zf::S r488;
                                                if (!rt.look(k489, r488)) {
                                                const zf::Path hp498 = zf::Path::one(h485);
                                                const zf::Path p499 = zf::Path::cat(hp490, hp498);
                                                zf::S s491;
                                                zf::Key k639(1288818073);
                                                k639.add(-881084247);
                                                k639.add(t486);
                                                k639.add(p499);
                                                k639.add(p482);
                                                k639.add(b0);
                                                if (!rt.look(k639, s491)) {
                                                zf::Acc acc495(st);
                                                for (zf::Arcs it492(st, t486); it492.next();) {
                                                rt.tick();
                                                const zf::Label h493 = it492.label;
                                                const zf::S t494 = it492.target;
                                                zf::Key k497(1288818073);
                                                k497.add(881084246);
                                                k497.add(h493);
                                                k497.add(t494);
                                                k497.add(p499);
                                                k497.add(p482);
                                                k497.add(b0);
                                                zf::S r496;
                                                if (!rt.look(k497, r496)) {
                                                const zf::Path hp507 = zf::Path::one(h493);
                                                const zf::Path p508 = zf::Path::cat(p499, hp507);
                                                zf::S s500;
                                                zf::Key k638(224235329);
                                                k638.add(1033108894);
                                                k638.add(t494);
                                                k638.add(p508);
                                                k638.add(p482);
                                                k638.add(b0);
                                                if (!rt.look(k638, s500)) {
                                                zf::Acc acc504(st);
                                                for (zf::Arcs it501(st, t494); it501.next();) {
                                                rt.tick();
                                                const zf::Label h502 = it501.label;
                                                const zf::S t503 = it501.target;
                                                zf::Key k506(224235329);
                                                k506.add(-1033108895);
                                                k506.add(h502);
                                                k506.add(t503);
                                                k506.add(p508);
                                                k506.add(p482);
                                                k506.add(b0);
                                                zf::S r505;
                                                if (!rt.look(k506, r505)) {
                                                const zf::Path hp510 = zf::Path::one(h502);
                                                const zf::Path p511 = zf::Path::cat(p508, hp510);
                                                const zf::S s637 = f515(rt, t503, p511, p482, b0);
                                                  r505 = s637;
                                                  rt.keep(k506, r505);
                                                }
                                                acc504.add(r505);
                                                }
                                                s500 = acc504.done();
                                                  rt.keep(k638, s500);
                                                }
                                                  r496 = s500;
                                                  rt.keep(k497, r496);
                                                }
                                                acc495.add(r496);
                                                }
                                                s491 = acc495.done();
                                                  rt.keep(k639, s491);
                                                }
                                                  r488 = s491;
                                                  rt.keep(k489, r488);
                                                }
                                                acc487.add(r488);
                                                }
                                                s483 = acc487.done();
                                                  rt.keep(k640, s483);
                                                }
                                                  r478 = s483;
                                                  rt.keep(k479, r478);
                                                }
                                                acc477.add(r478);
                                                }
                                                s473 = acc477.done();
                                                  rt.keep(k641, s473);
                                                }
                                                  r469 = s473;
                                                  rt.keep(k470, r469);
                                                }
                                                acc468.add(r469);
                                                }
                                                s464 = acc468.done();
                                                  rt.keep(k642, s464);
                                                }
                                                  r460 = s464;
                                                  rt.keep(k461, r460);
                                                }
                                                acc459.add(r460);
                                                }
                                                s455 = acc459.done();
                                                  rt.keep(k643, s455);
                                                }
                                                  r451 = s455;
                                                  rt.keep(k452, r451);
                                                }
                                                acc450.add(r451);
                                                }
                                                s446 = acc450.done();
                                                  rt.keep(k644, s446);
                                                }
                                                  r442 = s446;
                                                  rt.keep(k443, r442);
                                                }
                                                acc441.add(r442);
                                                }
                                                s437 = acc441.done();
                                                  rt.keep(k645, s437);
                                                }
                                                  r433 = s437;
                                                  rt.keep(k434, r433);
                                                }
                                                acc432.add(r433);
                                                }
                                                s428 = acc432.done();
                                                  rt.keep(k646, s428);
                                                }
                                                  r424 = s428;
                                                  rt.keep(k425, r424);
                                                }
                                                acc423.add(r424);
                                                }
                                                s419 = acc423.done();
                                                  rt.keep(k647, s419);
                                                }
                                                  r416 = s419;
                                                  rt.keep(k417, r416);
                                                }
                                                acc415.add(r416);
                                                }
                                                s411 = acc415.done();
                                                  rt.keep(k648, s411);
                                                }
                                                  r407 = s411;
                                                  rt.keep(k408, r407);
                                                }
                                                acc406.add(r407);
                                                }
                                                s402 = acc406.done();
                                                  rt.keep(k649, s402);
                                                }
                                                  r398 = s402;
                                                  rt.keep(k399, r398);
                                                }
                                                acc397.add(r398);
                                                }
                                                s393 = acc397.done();
                                                rt.keep(k650, s393);
                                              }
                                              r389 = s393;
                                              rt.keep(k390, r389);
                                            }
                                            acc388.add(r389);
                                          }
                                          s384 = acc388.done();
                                          rt.keep(k651, s384);
                                        }
                                        r380 = s384;
                                        rt.keep(k381, r380);
                                      }
                                      acc379.add(r380);
                                    }
                                    s375 = acc379.done();
                                    rt.keep(k652, s375);
                                  }
                                  r371 = s375;
                                  rt.keep(k372, r371);
                                }
                                acc370.add(r371);
                              }
                              s366 = acc370.done();
                              rt.keep(k653, s366);
                            }
                            r362 = s366;
                            rt.keep(k363, r362);
                          }
                          acc361.add(r362);
                        }
                        s357 = acc361.done();
                        rt.keep(k654, s357);
                      }
                      r353 = s357;
                      rt.keep(k354, r353);
                    }
                    acc352.add(r353);
                  }
                  s348 = acc352.done();
                  rt.keep(k655, s348);
                }
                r345 = s348;
                rt.keep(k346, r345);
              }
              acc344.add(r345);
            }
            s340 = acc344.done();
            rt.keep(k656, s340);
          }
          r338 = s340;
          rt.keep(k339, r338);
        }
        acc337.add(r338);
      }
      s333 = acc337.done();
    }
    same332 = zf::mat(st, zf::uni(zf::base(b1), zf::sub(zf::base(s333), zf::base(b1)))) == b1;
  }
  if (same332) {
    zf::S s657;
    {
      zf::Acc acc661(st);
      for (zf::Arcs it658(st, b2); it658.next();) {
        rt.tick();
        const zf::Label h659 = it658.label;
        const zf::S t660 = it658.target;
        zf::Key k663(-1051273147);
        k663.add(1277067306);
        k663.add(h659);
        k663.add(t660);
        k663.add(b0);
        zf::S r662;
        if (!rt.look(k663, r662)) {
          const zf::Path hp671 = zf::Path::one(h659);
          zf::S s664;
          zf::Key k980(928325282);
          k980.add(-1089102089);
          k980.add(t660);
          k980.add(hp671);
          k980.add(b0);
          if (!rt.look(k980, s664)) {
            zf::Acc acc668(st);
            for (zf::Arcs it665(st, t660); it665.next();) {
              rt.tick();
              const zf::Label h666 = it665.label;
              const zf::S t667 = it665.target;
              zf::Key k670(928325282);
              k670.add(1089102088);
              k670.add(h666);
              k670.add(t667);
              k670.add(hp671);
              k670.add(b0);
              zf::S r669;
              if (!rt.look(k670, r669)) {
                const zf::Path hp679 = zf::Path::one(h666);
                const zf::Path p680 = zf::Path::cat(hp671, hp679);
                zf::S s672;
                zf::Key k979(532613063);
                k979.add(-1044808049);
                k979.add(t667);
                k979.add(p680);
                k979.add(b0);
                if (!rt.look(k979, s672)) {
                  zf::Acc acc676(st);
                  for (zf::Arcs it673(st, t667); it673.next();) {
                    rt.tick();
                    const zf::Label h674 = it673.label;
                    const zf::S t675 = it673.target;
                    zf::Key k678(532613063);
                    k678.add(1044808048);
                    k678.add(h674);
                    k678.add(t675);
                    k678.add(p680);
                    k678.add(b0);
                    zf::S r677;
                    if (!rt.look(k678, r677)) {
                      const zf::Path hp688 = zf::Path::one(h674);
                      const zf::Path p689 = zf::Path::cat(p680, hp688);
                      zf::S s681;
                      zf::Key k978(1799046251);
                      k978.add(817680821);
                      k978.add(t675);
                      k978.add(p689);
                      k978.add(b0);
                      if (!rt.look(k978, s681)) {
                        zf::Acc acc685(st);
                        for (zf::Arcs it682(st, t675); it682.next();) {
                          rt.tick();
                          const zf::Label h683 = it682.label;
                          const zf::S t684 = it682.target;
                          zf::Key k687(1799046251);
                          k687.add(-817680822);
                          k687.add(h683);
                          k687.add(t684);
                          k687.add(p689);
                          k687.add(b0);
                          zf::S r686;
                          if (!rt.look(k687, r686)) {
                            const zf::Path hp697 = zf::Path::one(h683);
                            const zf::Path p698 = zf::Path::cat(p689, hp697);
                            zf::S s690;
                            zf::Key k977(-2048049126);
                            k977.add(-1363608571);
                            k977.add(t684);
                            k977.add(p698);
                            k977.add(b0);
                            if (!rt.look(k977, s690)) {
                              zf::Acc acc694(st);
                              for (zf::Arcs it691(st, t684); it691.next();) {
                                rt.tick();
                                const zf::Label h692 = it691.label;
                                const zf::S t693 = it691.target;
                                zf::Key k696(-2048049126);
                                k696.add(1363608570);
                                k696.add(h692);
                                k696.add(t693);
                                k696.add(p698);
                                k696.add(b0);
                                zf::S r695;
                                if (!rt.look(k696, r695)) {
                                  const zf::Path hp706 = zf::Path::one(h692);
                                  const zf::Path p707 = zf::Path::cat(p698, hp706);
                                  zf::S s699;
                                  zf::Key k976(-11651069);
                                  k976.add(770930895);
                                  k976.add(t693);
                                  k976.add(p707);
                                  k976.add(b0);
                                  if (!rt.look(k976, s699)) {
                                    zf::Acc acc703(st);
                                    for (zf::Arcs it700(st, t693); it700.next();) {
                                      rt.tick();
                                      const zf::Label h701 = it700.label;
                                      const zf::S t702 = it700.target;
                                      zf::Key k705(-11651069);
                                      k705.add(-770930896);
                                      k705.add(h701);
                                      k705.add(t702);
                                      k705.add(p707);
                                      k705.add(b0);
                                      zf::S r704;
                                      if (!rt.look(k705, r704)) {
                                        const zf::Path hp715 = zf::Path::one(h701);
                                        const zf::Path p716 = zf::Path::cat(p707, hp715);
                                        zf::S s708;
                                        zf::Key k975(-1405827341);
                                        k975.add(-154225541);
                                        k975.add(t702);
                                        k975.add(p716);
                                        k975.add(b0);
                                        if (!rt.look(k975, s708)) {
                                          zf::Acc acc712(st);
                                          for (zf::Arcs it709(st, t702); it709.next();) {
                                            rt.tick();
                                            const zf::Label h710 = it709.label;
                                            const zf::S t711 = it709.target;
                                            zf::Key k714(-1405827341);
                                            k714.add(154225540);
                                            k714.add(h710);
                                            k714.add(t711);
                                            k714.add(p716);
                                            k714.add(b0);
                                            zf::S r713;
                                            if (!rt.look(k714, r713)) {
                                              const zf::Path hp724 = zf::Path::one(h710);
                                              const zf::Path p725 = zf::Path::cat(p716, hp724);
                                              zf::S s717;
                                              zf::Key k974(101801192);
                                              k974.add(1860599614);
                                              k974.add(t711);
                                              k974.add(p725);
                                              k974.add(b0);
                                              if (!rt.look(k974, s717)) {
                                                zf::Acc acc721(st);
                                                for (zf::Arcs it718(st, t711); it718.next();) {
                                                rt.tick();
                                                const zf::Label h719 = it718.label;
                                                const zf::S t720 = it718.target;
                                                zf::Key k723(101801192);
                                                k723.add(-1860599615);
                                                k723.add(h719);
                                                k723.add(t720);
                                                k723.add(p725);
                                                k723.add(b0);
                                                zf::S r722;
                                                if (!rt.look(k723, r722)) {
                                                const zf::Path hp733 = zf::Path::one(h719);
                                                const zf::Path p734 = zf::Path::cat(p725, hp733);
                                                zf::S s726;
                                                zf::Key k973(-1818937403);
                                                k973.add(-53641655);
                                                k973.add(t720);
                                                k973.add(p734);
                                                k973.add(b0);
                                                if (!rt.look(k973, s726)) {
                                                zf::Acc acc730(st);
                                                for (zf::Arcs it727(st, t720); it727.next();) {
                                                rt.tick();
                                                const zf::Label h728 = it727.label;
                                                const zf::S t729 = it727.target;
                                                zf::Key k732(-1818937403);
                                                k732.add(53641654);
                                                k732.add(h728);
                                                k732.add(t729);
                                                k732.add(p734);
                                                k732.add(b0);
                                                zf::S r731;
                                                if (!rt.look(k732, r731)) {
                                                const zf::Path hp742 = zf::Path::one(h728);
                                                zf::S s735;
                                                zf::Key k972(-93626346);
                                                k972.add(545649648);
                                                k972.add(t729);
                                                k972.add(hp742);
                                                k972.add(p734);
                                                k972.add(b0);
                                                if (!rt.look(k972, s735)) {
                                                zf::Acc acc739(st);
                                                for (zf::Arcs it736(st, t729); it736.next();) {
                                                rt.tick();
                                                const zf::Label h737 = it736.label;
                                                const zf::S t738 = it736.target;
                                                zf::Key k741(-93626346);
                                                k741.add(-545649649);
                                                k741.add(h737);
                                                k741.add(t738);
                                                k741.add(hp742);
                                                k741.add(p734);
                                                k741.add(b0);
                                                zf::S r740;
                                                if (!rt.look(k741, r740)) {
                                                const zf::Path hp750 = zf::Path::one(h737);
                                                const zf::Path p751 = zf::Path::cat(hp742, hp750);
                                                zf::S s743;
                                                zf::Key k971(-904632090);
                                                k971.add(1894766596);
                                                k971.add(t738);
                                                k971.add(p751);
                                                k971.add(p734);
                                                k971.add(b0);
                                                if (!rt.look(k971, s743)) {
                                                zf::Acc acc747(st);
                                                for (zf::Arcs it744(st, t738); it744.next();) {
                                                rt.tick();
                                                const zf::Label h745 = it744.label;
                                                const zf::S t746 = it744.target;
                                                zf::Key k749(-904632090);
                                                k749.add(-1894766597);
                                                k749.add(h745);
                                                k749.add(t746);
                                                k749.add(p751);
                                                k749.add(p734);
                                                k749.add(b0);
                                                zf::S r748;
                                                if (!rt.look(k749, r748)) {
                                                const zf::Path hp759 = zf::Path::one(h745);
                                                const zf::Path p760 = zf::Path::cat(p751, hp759);
                                                zf::S s752;
                                                zf::Key k970(1293620106);
                                                k970.add(-917163264);
                                                k970.add(t746);
                                                k970.add(p760);
                                                k970.add(p734);
                                                k970.add(b0);
                                                if (!rt.look(k970, s752)) {
                                                zf::Acc acc756(st);
                                                for (zf::Arcs it753(st, t746); it753.next();) {
                                                rt.tick();
                                                const zf::Label h754 = it753.label;
                                                const zf::S t755 = it753.target;
                                                zf::Key k758(1293620106);
                                                k758.add(917163263);
                                                k758.add(h754);
                                                k758.add(t755);
                                                k758.add(p760);
                                                k758.add(p734);
                                                k758.add(b0);
                                                zf::S r757;
                                                if (!rt.look(k758, r757)) {
                                                const zf::Path hp768 = zf::Path::one(h754);
                                                const zf::Path p769 = zf::Path::cat(p760, hp768);
                                                zf::S s761;
                                                zf::Key k969(-2078241681);
                                                k969.add(1393523499);
                                                k969.add(t755);
                                                k969.add(p769);
                                                k969.add(p734);
                                                k969.add(b0);
                                                if (!rt.look(k969, s761)) {
                                                zf::Acc acc765(st);
                                                for (zf::Arcs it762(st, t755); it762.next();) {
                                                rt.tick();
                                                const zf::Label h763 = it762.label;
                                                const zf::S t764 = it762.target;
                                                zf::Key k767(-2078241681);
                                                k767.add(-1393523500);
                                                k767.add(h763);
                                                k767.add(t764);
                                                k767.add(p769);
                                                k767.add(p734);
                                                k767.add(b0);
                                                zf::S r766;
                                                if (!rt.look(k767, r766)) {
                                                const zf::Path hp777 = zf::Path::one(h763);
                                                const zf::Path p778 = zf::Path::cat(p769, hp777);
                                                zf::S s770;
                                                zf::Key k968(1302763647);
                                                k968.add(-849617718);
                                                k968.add(t764);
                                                k968.add(p778);
                                                k968.add(p734);
                                                k968.add(b0);
                                                if (!rt.look(k968, s770)) {
                                                zf::Acc acc774(st);
                                                for (zf::Arcs it771(st, t764); it771.next();) {
                                                rt.tick();
                                                const zf::Label h772 = it771.label;
                                                const zf::S t773 = it771.target;
                                                zf::Key k776(1302763647);
                                                k776.add(849617717);
                                                k776.add(h772);
                                                k776.add(t773);
                                                k776.add(p778);
                                                k776.add(p734);
                                                k776.add(b0);
                                                zf::S r775;
                                                if (!rt.look(k776, r775)) {
                                                const zf::Path hp786 = zf::Path::one(h772);
                                                const zf::Path p787 = zf::Path::cat(p778, hp786);
                                                zf::S s779;
                                                zf::Key k967(273853788);
                                                k967.add(1989641025);
                                                k967.add(t773);
                                                k967.add(p787);
                                                k967.add(p734);
                                                k967.add(b0);
                                                if (!rt.look(k967, s779)) {
                                                zf::Acc acc783(st);
                                                for (zf::Arcs it780(st, t773); it780.next();) {
                                                rt.tick();
                                                const zf::Label h781 = it780.label;
                                                const zf::S t782 = it780.target;
                                                zf::Key k785(273853788);
                                                k785.add(-1989641026);
                                                k785.add(h781);
                                                k785.add(t782);
                                                k785.add(p787);
                                                k785.add(p734);
                                                k785.add(b0);
                                                zf::S r784;
                                                if (!rt.look(k785, r784)) {
                                                const zf::Path hp795 = zf::Path::one(h781);
                                                const zf::Path p796 = zf::Path::cat(p787, hp795);
                                                zf::S s788;
                                                zf::Key k966(543637261);
                                                k966.add(-610396108);
                                                k966.add(t782);
                                                k966.add(p796);
                                                k966.add(p734);
                                                k966.add(b0);
                                                if (!rt.look(k966, s788)) {
                                                zf::Acc acc792(st);
                                                for (zf::Arcs it789(st, t782); it789.next();) {
                                                rt.tick();
                                                const zf::Label h790 = it789.label;
                                                const zf::S t791 = it789.target;
                                                zf::Key k794(543637261);
                                                k794.add(610396107);
                                                k794.add(h790);
                                                k794.add(t791);
                                                k794.add(p796);
                                                k794.add(p734);
                                                k794.add(b0);
                                                zf::S r793;
                                                if (!rt.look(k794, r793)) {
                                                const zf::Path hp804 = zf::Path::one(h790);
                                                const zf::Path p805 = zf::Path::cat(p796, hp804);
                                                const zf::Path p806 = zf::Path::cat(p734, p805);
                                                zf::S s797;
                                                zf::Key k965(1296397919);
                                                k965.add(-1864089024);
                                                k965.add(t791);
                                                k965.add(p806);
                                                k965.add(b0);
                                                if (!rt.look(k965, s797)) {
                                                zf::Acc acc801(st);
                                                for (zf::Arcs it798(st, t791); it798.next();) {
                                                rt.tick();
                                                const zf::Label h799 = it798.label;
                                                const zf::S t800 = it798.target;
                                                zf::Key k803(1296397919);
                                                k803.add(1864089023);
                                                k803.add(h799);
                                                k803.add(t800);
                                                k803.add(p806);
                                                k803.add(b0);
                                                zf::S r802;
                                                if (!rt.look(k803, r802)) {
                                                const zf::Path hp814 = zf::Path::one(h799);
                                                zf::S s807;
                                                zf::Key k964(-1384578038);
                                                k964.add(-1655767054);
                                                k964.add(t800);
                                                k964.add(hp814);
                                                k964.add(p806);
                                                k964.add(b0);
                                                if (!rt.look(k964, s807)) {
                                                zf::Acc acc811(st);
                                                for (zf::Arcs it808(st, t800); it808.next();) {
                                                rt.tick();
                                                const zf::Label h809 = it808.label;
                                                const zf::S t810 = it808.target;
                                                zf::Key k813(-1384578038);
                                                k813.add(1655767053);
                                                k813.add(h809);
                                                k813.add(t810);
                                                k813.add(hp814);
                                                k813.add(p806);
                                                k813.add(b0);
                                                zf::S r812;
                                                if (!rt.look(k813, r812)) {
                                                const zf::Path hp822 = zf::Path::one(h809);
                                                const zf::Path p823 = zf::Path::cat(hp814, hp822);
                                                zf::S s815;
                                                zf::Key k963(1288818073);
                                                k963.add(-881084247);
                                                k963.add(t810);
                                                k963.add(p823);
                                                k963.add(p806);
                                                k963.add(b0);
                                                if (!rt.look(k963, s815)) {
                                                zf::Acc acc819(st);
                                                for (zf::Arcs it816(st, t810); it816.next();) {
                                                rt.tick();
                                                const zf::Label h817 = it816.label;
                                                const zf::S t818 = it816.target;
                                                zf::Key k821(1288818073);
                                                k821.add(881084246);
                                                k821.add(h817);
                                                k821.add(t818);
                                                k821.add(p823);
                                                k821.add(p806);
                                                k821.add(b0);
                                                zf::S r820;
                                                if (!rt.look(k821, r820)) {
                                                const zf::Path hp831 = zf::Path::one(h817);
                                                const zf::Path p832 = zf::Path::cat(p823, hp831);
                                                zf::S s824;
                                                zf::Key k962(224235329);
                                                k962.add(1033108894);
                                                k962.add(t818);
                                                k962.add(p832);
                                                k962.add(p806);
                                                k962.add(b0);
                                                if (!rt.look(k962, s824)) {
                                                zf::Acc acc828(st);
                                                for (zf::Arcs it825(st, t818); it825.next();) {
                                                rt.tick();
                                                const zf::Label h826 = it825.label;
                                                const zf::S t827 = it825.target;
                                                zf::Key k830(224235329);
                                                k830.add(-1033108895);
                                                k830.add(h826);
                                                k830.add(t827);
                                                k830.add(p832);
                                                k830.add(p806);
                                                k830.add(b0);
                                                zf::S r829;
                                                if (!rt.look(k830, r829)) {
                                                const zf::Path hp834 = zf::Path::one(h826);
                                                const zf::Path p835 = zf::Path::cat(p832, hp834);
                                                const zf::S s961 = f839(rt, t827, p835, p806, b0);
                                                  r829 = s961;
                                                  rt.keep(k830, r829);
                                                }
                                                acc828.add(r829);
                                                }
                                                s824 = acc828.done();
                                                  rt.keep(k962, s824);
                                                }
                                                  r820 = s824;
                                                  rt.keep(k821, r820);
                                                }
                                                acc819.add(r820);
                                                }
                                                s815 = acc819.done();
                                                  rt.keep(k963, s815);
                                                }
                                                  r812 = s815;
                                                  rt.keep(k813, r812);
                                                }
                                                acc811.add(r812);
                                                }
                                                s807 = acc811.done();
                                                  rt.keep(k964, s807);
                                                }
                                                  r802 = s807;
                                                  rt.keep(k803, r802);
                                                }
                                                acc801.add(r802);
                                                }
                                                s797 = acc801.done();
                                                  rt.keep(k965, s797);
                                                }
                                                  r793 = s797;
                                                  rt.keep(k794, r793);
                                                }
                                                acc792.add(r793);
                                                }
                                                s788 = acc792.done();
                                                  rt.keep(k966, s788);
                                                }
                                                  r784 = s788;
                                                  rt.keep(k785, r784);
                                                }
                                                acc783.add(r784);
                                                }
                                                s779 = acc783.done();
                                                  rt.keep(k967, s779);
                                                }
                                                  r775 = s779;
                                                  rt.keep(k776, r775);
                                                }
                                                acc774.add(r775);
                                                }
                                                s770 = acc774.done();
                                                  rt.keep(k968, s770);
                                                }
                                                  r766 = s770;
                                                  rt.keep(k767, r766);
                                                }
                                                acc765.add(r766);
                                                }
                                                s761 = acc765.done();
                                                  rt.keep(k969, s761);
                                                }
                                                  r757 = s761;
                                                  rt.keep(k758, r757);
                                                }
                                                acc756.add(r757);
                                                }
                                                s752 = acc756.done();
                                                  rt.keep(k970, s752);
                                                }
                                                  r748 = s752;
                                                  rt.keep(k749, r748);
                                                }
                                                acc747.add(r748);
                                                }
                                                s743 = acc747.done();
                                                  rt.keep(k971, s743);
                                                }
                                                  r740 = s743;
                                                  rt.keep(k741, r740);
                                                }
                                                acc739.add(r740);
                                                }
                                                s735 = acc739.done();
                                                  rt.keep(k972, s735);
                                                }
                                                  r731 = s735;
                                                  rt.keep(k732, r731);
                                                }
                                                acc730.add(r731);
                                                }
                                                s726 = acc730.done();
                                                  rt.keep(k973, s726);
                                                }
                                                  r722 = s726;
                                                  rt.keep(k723, r722);
                                                }
                                                acc721.add(r722);
                                                }
                                                s717 = acc721.done();
                                                rt.keep(k974, s717);
                                              }
                                              r713 = s717;
                                              rt.keep(k714, r713);
                                            }
                                            acc712.add(r713);
                                          }
                                          s708 = acc712.done();
                                          rt.keep(k975, s708);
                                        }
                                        r704 = s708;
                                        rt.keep(k705, r704);
                                      }
                                      acc703.add(r704);
                                    }
                                    s699 = acc703.done();
                                    rt.keep(k976, s699);
                                  }
                                  r695 = s699;
                                  rt.keep(k696, r695);
                                }
                                acc694.add(r695);
                              }
                              s690 = acc694.done();
                              rt.keep(k977, s690);
                            }
                            r686 = s690;
                            rt.keep(k687, r686);
                          }
                          acc685.add(r686);
                        }
                        s681 = acc685.done();
                        rt.keep(k978, s681);
                      }
                      r677 = s681;
                      rt.keep(k678, r677);
                    }
                    acc676.add(r677);
                  }
                  s672 = acc676.done();
                  rt.keep(k979, s672);
                }
                r669 = s672;
                rt.keep(k670, r669);
              }
              acc668.add(r669);
            }
            s664 = acc668.done();
            rt.keep(k980, s664);
          }
          r662 = s664;
          rt.keep(k663, r662);
        }
        acc661.add(r662);
      }
      s657 = acc661.done();
    }
    same332 = zf::mat(st, zf::sub(zf::base(s657), zf::base(b1))) == b2;
  }
  if (same332) {
    res331 = b1;
  } else {
    res331 = r0(rt, b0, b1, b2);
  }
  rt.keep(k330, res331);
  return res331;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = r0(rt, M[0], M[0], M[0]);
  return s1;
}
}

static const zf::Program programs[] = {
  {"dbae69881b83899cb03c", &p0::run, 0, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
