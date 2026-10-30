// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 6b730315a8ad2ee4391c
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[1] = ""
//   K[2] = "0.0.0.0.0.0.0.0"
//   K[3] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   K[4] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[5] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[6] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[7] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[8] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[9] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[10] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   K[11] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   K[12] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[13] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[14] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[15] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.1.1.1.1.1.0.0.0.0.0.0.0.0"
//   K[16] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.1.0.1.1.1.1.1.0.0.0.0.0.0.0.0"
//   K[17] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.1.0.1.1.1.1.1.0.0.0.0.0.0.0.0"
//   K[18] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.1.0.1.1.1.1.1.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 2 paths
//   L[2] = a literal, 2 paths
//   L[3] = a literal, 2 paths
//   L[4] = a literal, 2 paths
//   L[5] = a literal, 4 paths
// value: 12 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0);
static zf::S r8(zf::Rt& rt, zf::S b0);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0);
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k6(-1);
  k6.add(a0);
  k6.add(b0);
  zf::S res7;
  if (rt.look(k6, res7)) return res7;
  const zf::S s9 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p16 = zf::Path::cat(a0, K[2]);
  zf::S s8;
  {
    zf::Acc acc13(st);
    for (zf::Arcs it10(st, s9); it10.next();) {
      rt.tick();
      const zf::Label h11 = it10.label;
      const zf::S t12 = it10.target;
      zf::Key k15(1521340797);
      k15.add(-1184054729);
      k15.add(h11);
      k15.add(t12);
      k15.add(p16);
      zf::S r14;
      if (!rt.look(k15, r14)) {
        zf::S s17;
        zf::Key k73(338955017);
        k73.add(-410757356);
        k73.add(t12);
        k73.add(p16);
        if (!rt.look(k73, s17)) {
          zf::Acc acc21(st);
          for (zf::Arcs it18(st, t12); it18.next();) {
            rt.tick();
            const zf::Label h19 = it18.label;
            const zf::S t20 = it18.target;
            zf::Key k23(338955017);
            k23.add(410757355);
            k23.add(h19);
            k23.add(t20);
            k23.add(p16);
            zf::S r22;
            if (!rt.look(k23, r22)) {
              zf::S s24;
              zf::Key k72(-1412595864);
              k72.add(-1041477941);
              k72.add(t20);
              k72.add(p16);
              if (!rt.look(k72, s24)) {
                zf::Acc acc28(st);
                for (zf::Arcs it25(st, t20); it25.next();) {
                  rt.tick();
                  const zf::Label h26 = it25.label;
                  const zf::S t27 = it25.target;
                  zf::Key k30(-1412595864);
                  k30.add(1041477940);
                  k30.add(h26);
                  k30.add(t27);
                  k30.add(p16);
                  zf::S r29;
                  if (!rt.look(k30, r29)) {
                    zf::S s31;
                    zf::Key k71(599852603);
                    k71.add(210664616);
                    k71.add(t27);
                    k71.add(p16);
                    if (!rt.look(k71, s31)) {
                      zf::Acc acc35(st);
                      for (zf::Arcs it32(st, t27); it32.next();) {
                        rt.tick();
                        const zf::Label h33 = it32.label;
                        const zf::S t34 = it32.target;
                        zf::Key k37(599852603);
                        k37.add(-210664617);
                        k37.add(h33);
                        k37.add(t34);
                        k37.add(p16);
                        zf::S r36;
                        if (!rt.look(k37, r36)) {
                          zf::S s38;
                          zf::Key k70(1519917155);
                          k70.add(324465291);
                          k70.add(t34);
                          k70.add(p16);
                          if (!rt.look(k70, s38)) {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t34); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              zf::Key k44(1519917155);
                              k44.add(-324465292);
                              k44.add(h40);
                              k44.add(t41);
                              k44.add(p16);
                              zf::S r43;
                              if (!rt.look(k44, r43)) {
                                zf::S s45;
                                zf::Key k69(667537495);
                                k69.add(-425817388);
                                k69.add(t41);
                                k69.add(p16);
                                if (!rt.look(k69, s45)) {
                                  zf::Acc acc49(st);
                                  for (zf::Arcs it46(st, t41); it46.next();) {
                                    rt.tick();
                                    const zf::Label h47 = it46.label;
                                    const zf::S t48 = it46.target;
                                    zf::Key k51(667537495);
                                    k51.add(425817387);
                                    k51.add(h47);
                                    k51.add(t48);
                                    k51.add(p16);
                                    zf::S r50;
                                    if (!rt.look(k51, r50)) {
                                      zf::S s52;
                                      zf::Key k68(-769753764);
                                      k68.add(-615880605);
                                      k68.add(t48);
                                      k68.add(p16);
                                      if (!rt.look(k68, s52)) {
                                        zf::Acc acc56(st);
                                        for (zf::Arcs it53(st, t48); it53.next();) {
                                          rt.tick();
                                          const zf::Label h54 = it53.label;
                                          const zf::S t55 = it53.target;
                                          zf::Key k58(-769753764);
                                          k58.add(615880604);
                                          k58.add(h54);
                                          k58.add(t55);
                                          k58.add(p16);
                                          zf::S r57;
                                          if (!rt.look(k58, r57)) {
                                            zf::S s59;
                                            zf::Key k67(-1687983688);
                                            k67.add(-1210231144);
                                            k67.add(t55);
                                            k67.add(p16);
                                            if (!rt.look(k67, s59)) {
                                              zf::Acc acc63(st);
                                              for (zf::Arcs it60(st, t55); it60.next();) {
                                                rt.tick();
                                                const zf::Label h61 = it60.label;
                                                const zf::S t62 = it60.target;
                                                zf::Key k65(-1687983688);
                                                k65.add(1210231143);
                                                k65.add(h61);
                                                k65.add(t62);
                                                k65.add(p16);
                                                zf::S r64;
                                                if (!rt.look(k65, r64)) {
                                                const zf::S s66 = r1(rt, p16, t62);
                                                  r64 = s66;
                                                  rt.keep(k65, r64);
                                                }
                                                acc63.add(r64);
                                              }
                                              s59 = acc63.done();
                                              rt.keep(k67, s59);
                                            }
                                            r57 = s59;
                                            rt.keep(k58, r57);
                                          }
                                          acc56.add(r57);
                                        }
                                        s52 = acc56.done();
                                        rt.keep(k68, s52);
                                      }
                                      r50 = s52;
                                      rt.keep(k51, r50);
                                    }
                                    acc49.add(r50);
                                  }
                                  s45 = acc49.done();
                                  rt.keep(k69, s45);
                                }
                                r43 = s45;
                                rt.keep(k44, r43);
                              }
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                            rt.keep(k70, s38);
                          }
                          r36 = s38;
                          rt.keep(k37, r36);
                        }
                        acc35.add(r36);
                      }
                      s31 = acc35.done();
                      rt.keep(k71, s31);
                    }
                    r29 = s31;
                    rt.keep(k30, r29);
                  }
                  acc28.add(r29);
                }
                s24 = acc28.done();
                rt.keep(k72, s24);
              }
              r22 = s24;
              rt.keep(k23, r22);
            }
            acc21.add(r22);
          }
          s17 = acc21.done();
          rt.keep(k73, s17);
        }
        r14 = s17;
        rt.keep(k15, r14);
      }
      acc13.add(r14);
    }
    s8 = acc13.done();
  }
  const zf::S s75 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s74;
  {
    zf::Acc acc79(st);
    for (zf::Arcs it76(st, s75); it76.next();) {
      rt.tick();
      const zf::Label h77 = it76.label;
      const zf::S t78 = it76.target;
      zf::Key k81(-91332839);
      k81.add(1748277443);
      k81.add(h77);
      k81.add(t78);
      k81.add(a0);
      zf::S r80;
      if (!rt.look(k81, r80)) {
        const zf::Path hp89 = zf::Path::one(h77);
        zf::S s82;
        zf::Key k154(-890229488);
        k154.add(-1991856009);
        k154.add(t78);
        k154.add(hp89);
        k154.add(a0);
        if (!rt.look(k154, s82)) {
          zf::Acc acc86(st);
          for (zf::Arcs it83(st, t78); it83.next();) {
            rt.tick();
            const zf::Label h84 = it83.label;
            const zf::S t85 = it83.target;
            zf::Key k88(-890229488);
            k88.add(1991856008);
            k88.add(h84);
            k88.add(t85);
            k88.add(hp89);
            k88.add(a0);
            zf::S r87;
            if (!rt.look(k88, r87)) {
              const zf::Path hp97 = zf::Path::one(h84);
              const zf::Path p98 = zf::Path::cat(hp89, hp97);
              zf::S s90;
              zf::Key k153(-1612168596);
              k153.add(1573102170);
              k153.add(t85);
              k153.add(p98);
              k153.add(a0);
              if (!rt.look(k153, s90)) {
                zf::Acc acc94(st);
                for (zf::Arcs it91(st, t85); it91.next();) {
                  rt.tick();
                  const zf::Label h92 = it91.label;
                  const zf::S t93 = it91.target;
                  zf::Key k96(-1612168596);
                  k96.add(-1573102171);
                  k96.add(h92);
                  k96.add(t93);
                  k96.add(p98);
                  k96.add(a0);
                  zf::S r95;
                  if (!rt.look(k96, r95)) {
                    const zf::Path hp106 = zf::Path::one(h92);
                    const zf::Path p107 = zf::Path::cat(p98, hp106);
                    zf::S s99;
                    zf::Key k152(1346266742);
                    k152.add(-1358062829);
                    k152.add(t93);
                    k152.add(p107);
                    k152.add(a0);
                    if (!rt.look(k152, s99)) {
                      zf::Acc acc103(st);
                      for (zf::Arcs it100(st, t93); it100.next();) {
                        rt.tick();
                        const zf::Label h101 = it100.label;
                        const zf::S t102 = it100.target;
                        zf::Key k105(1346266742);
                        k105.add(1358062828);
                        k105.add(h101);
                        k105.add(t102);
                        k105.add(p107);
                        k105.add(a0);
                        zf::S r104;
                        if (!rt.look(k105, r104)) {
                          const zf::Path hp115 = zf::Path::one(h101);
                          const zf::Path p116 = zf::Path::cat(p107, hp115);
                          zf::S s108;
                          zf::Key k151(-1029789455);
                          k151.add(973284716);
                          k151.add(t102);
                          k151.add(p116);
                          k151.add(a0);
                          if (!rt.look(k151, s108)) {
                            zf::Acc acc112(st);
                            for (zf::Arcs it109(st, t102); it109.next();) {
                              rt.tick();
                              const zf::Label h110 = it109.label;
                              const zf::S t111 = it109.target;
                              zf::Key k114(-1029789455);
                              k114.add(-973284717);
                              k114.add(h110);
                              k114.add(t111);
                              k114.add(p116);
                              k114.add(a0);
                              zf::S r113;
                              if (!rt.look(k114, r113)) {
                                const zf::Path hp124 = zf::Path::one(h110);
                                const zf::Path p125 = zf::Path::cat(p116, hp124);
                                zf::S s117;
                                zf::Key k150(381477958);
                                k150.add(-129326271);
                                k150.add(t111);
                                k150.add(p125);
                                k150.add(a0);
                                if (!rt.look(k150, s117)) {
                                  zf::Acc acc121(st);
                                  for (zf::Arcs it118(st, t111); it118.next();) {
                                    rt.tick();
                                    const zf::Label h119 = it118.label;
                                    const zf::S t120 = it118.target;
                                    zf::Key k123(381477958);
                                    k123.add(129326270);
                                    k123.add(h119);
                                    k123.add(t120);
                                    k123.add(p125);
                                    k123.add(a0);
                                    zf::S r122;
                                    if (!rt.look(k123, r122)) {
                                      const zf::Path hp133 = zf::Path::one(h119);
                                      const zf::Path p134 = zf::Path::cat(p125, hp133);
                                      zf::S s126;
                                      zf::Key k149(1947260028);
                                      k149.add(1489931742);
                                      k149.add(t120);
                                      k149.add(p134);
                                      k149.add(a0);
                                      if (!rt.look(k149, s126)) {
                                        zf::Acc acc130(st);
                                        for (zf::Arcs it127(st, t120); it127.next();) {
                                          rt.tick();
                                          const zf::Label h128 = it127.label;
                                          const zf::S t129 = it127.target;
                                          zf::Key k132(1947260028);
                                          k132.add(-1489931743);
                                          k132.add(h128);
                                          k132.add(t129);
                                          k132.add(p134);
                                          k132.add(a0);
                                          zf::S r131;
                                          if (!rt.look(k132, r131)) {
                                            const zf::Path hp142 = zf::Path::one(h128);
                                            const zf::Path p143 = zf::Path::cat(p134, hp142);
                                            zf::S s135;
                                            zf::Key k148(1673809174);
                                            k148.add(-1815663281);
                                            k148.add(t129);
                                            k148.add(p143);
                                            k148.add(a0);
                                            if (!rt.look(k148, s135)) {
                                              zf::Acc acc139(st);
                                              for (zf::Arcs it136(st, t129); it136.next();) {
                                                rt.tick();
                                                const zf::Label h137 = it136.label;
                                                const zf::S t138 = it136.target;
                                                zf::Key k141(1673809174);
                                                k141.add(1815663280);
                                                k141.add(h137);
                                                k141.add(t138);
                                                k141.add(p143);
                                                k141.add(a0);
                                                zf::S r140;
                                                if (!rt.look(k141, r140)) {
                                                const zf::Path hp144 = zf::Path::one(h137);
                                                const zf::Path p145 = zf::Path::cat(p143, hp144);
                                                const zf::Path p146 = zf::Path::cat(a0, p145);
                                                const zf::S s147 = r0(rt, p146, t138);
                                                  r140 = s147;
                                                  rt.keep(k141, r140);
                                                }
                                                acc139.add(r140);
                                              }
                                              s135 = acc139.done();
                                              rt.keep(k148, s135);
                                            }
                                            r131 = s135;
                                            rt.keep(k132, r131);
                                          }
                                          acc130.add(r131);
                                        }
                                        s126 = acc130.done();
                                        rt.keep(k149, s126);
                                      }
                                      r122 = s126;
                                      rt.keep(k123, r122);
                                    }
                                    acc121.add(r122);
                                  }
                                  s117 = acc121.done();
                                  rt.keep(k150, s117);
                                }
                                r113 = s117;
                                rt.keep(k114, r113);
                              }
                              acc112.add(r113);
                            }
                            s108 = acc112.done();
                            rt.keep(k151, s108);
                          }
                          r104 = s108;
                          rt.keep(k105, r104);
                        }
                        acc103.add(r104);
                      }
                      s99 = acc103.done();
                      rt.keep(k152, s99);
                    }
                    r95 = s99;
                    rt.keep(k96, r95);
                  }
                  acc94.add(r95);
                }
                s90 = acc94.done();
                rt.keep(k153, s90);
              }
              r87 = s90;
              rt.keep(k88, r87);
            }
            acc86.add(r87);
          }
          s82 = acc86.done();
          rt.keep(k154, s82);
        }
        r80 = s82;
        rt.keep(k81, r80);
      }
      acc79.add(r80);
    }
    s74 = acc79.done();
  }
  res7 = zf::mat(st, zf::uni(zf::base(s8), zf::base(s74)));
  rt.keep(k6, res7);
  return res7;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k155(-2);
  k155.add(a0);
  k155.add(b0);
  zf::S res156;
  if (rt.look(k155, res156)) return res156;
  const zf::S s157 = r2(rt, K[1], a0, b0);
  res156 = s157;
  rt.keep(k155, res156);
  return res156;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k158(-3);
  k158.add(a0);
  k158.add(a1);
  k158.add(b0);
  zf::S res159;
  if (rt.look(k158, res159)) return res159;
  const zf::S s161 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p168 = zf::Path::cat(a0, K[2]);
  zf::S s160;
  {
    zf::Acc acc165(st);
    for (zf::Arcs it162(st, s161); it162.next();) {
      rt.tick();
      const zf::Label h163 = it162.label;
      const zf::S t164 = it162.target;
      zf::Key k167(412316811);
      k167.add(814169840);
      k167.add(h163);
      k167.add(t164);
      k167.add(p168);
      k167.add(a1);
      zf::S r166;
      if (!rt.look(k167, r166)) {
        zf::S s169;
        zf::Key k225(1333744784);
        k225.add(-1705317298);
        k225.add(t164);
        k225.add(p168);
        k225.add(a1);
        if (!rt.look(k225, s169)) {
          zf::Acc acc173(st);
          for (zf::Arcs it170(st, t164); it170.next();) {
            rt.tick();
            const zf::Label h171 = it170.label;
            const zf::S t172 = it170.target;
            zf::Key k175(1333744784);
            k175.add(1705317297);
            k175.add(h171);
            k175.add(t172);
            k175.add(p168);
            k175.add(a1);
            zf::S r174;
            if (!rt.look(k175, r174)) {
              zf::S s176;
              zf::Key k224(116481147);
              k224.add(-832946129);
              k224.add(t172);
              k224.add(p168);
              k224.add(a1);
              if (!rt.look(k224, s176)) {
                zf::Acc acc180(st);
                for (zf::Arcs it177(st, t172); it177.next();) {
                  rt.tick();
                  const zf::Label h178 = it177.label;
                  const zf::S t179 = it177.target;
                  zf::Key k182(116481147);
                  k182.add(832946128);
                  k182.add(h178);
                  k182.add(t179);
                  k182.add(p168);
                  k182.add(a1);
                  zf::S r181;
                  if (!rt.look(k182, r181)) {
                    zf::S s183;
                    zf::Key k223(1077068959);
                    k223.add(-1861606442);
                    k223.add(t179);
                    k223.add(p168);
                    k223.add(a1);
                    if (!rt.look(k223, s183)) {
                      zf::Acc acc187(st);
                      for (zf::Arcs it184(st, t179); it184.next();) {
                        rt.tick();
                        const zf::Label h185 = it184.label;
                        const zf::S t186 = it184.target;
                        zf::Key k189(1077068959);
                        k189.add(1861606441);
                        k189.add(h185);
                        k189.add(t186);
                        k189.add(p168);
                        k189.add(a1);
                        zf::S r188;
                        if (!rt.look(k189, r188)) {
                          zf::S s190;
                          zf::Key k222(-1136519053);
                          k222.add(2026275986);
                          k222.add(t186);
                          k222.add(p168);
                          k222.add(a1);
                          if (!rt.look(k222, s190)) {
                            zf::Acc acc194(st);
                            for (zf::Arcs it191(st, t186); it191.next();) {
                              rt.tick();
                              const zf::Label h192 = it191.label;
                              const zf::S t193 = it191.target;
                              zf::Key k196(-1136519053);
                              k196.add(-2026275987);
                              k196.add(h192);
                              k196.add(t193);
                              k196.add(p168);
                              k196.add(a1);
                              zf::S r195;
                              if (!rt.look(k196, r195)) {
                                zf::S s197;
                                zf::Key k221(-974363541);
                                k221.add(1244848476);
                                k221.add(t193);
                                k221.add(p168);
                                k221.add(a1);
                                if (!rt.look(k221, s197)) {
                                  zf::Acc acc201(st);
                                  for (zf::Arcs it198(st, t193); it198.next();) {
                                    rt.tick();
                                    const zf::Label h199 = it198.label;
                                    const zf::S t200 = it198.target;
                                    zf::Key k203(-974363541);
                                    k203.add(-1244848477);
                                    k203.add(h199);
                                    k203.add(t200);
                                    k203.add(p168);
                                    k203.add(a1);
                                    zf::S r202;
                                    if (!rt.look(k203, r202)) {
                                      zf::S s204;
                                      zf::Key k220(366192231);
                                      k220.add(1270701140);
                                      k220.add(t200);
                                      k220.add(p168);
                                      k220.add(a1);
                                      if (!rt.look(k220, s204)) {
                                        zf::Acc acc208(st);
                                        for (zf::Arcs it205(st, t200); it205.next();) {
                                          rt.tick();
                                          const zf::Label h206 = it205.label;
                                          const zf::S t207 = it205.target;
                                          zf::Key k210(366192231);
                                          k210.add(-1270701141);
                                          k210.add(h206);
                                          k210.add(t207);
                                          k210.add(p168);
                                          k210.add(a1);
                                          zf::S r209;
                                          if (!rt.look(k210, r209)) {
                                            zf::S s211;
                                            zf::Key k219(1515393459);
                                            k219.add(-357244390);
                                            k219.add(t207);
                                            k219.add(p168);
                                            k219.add(a1);
                                            if (!rt.look(k219, s211)) {
                                              zf::Acc acc215(st);
                                              for (zf::Arcs it212(st, t207); it212.next();) {
                                                rt.tick();
                                                const zf::Label h213 = it212.label;
                                                const zf::S t214 = it212.target;
                                                zf::Key k217(1515393459);
                                                k217.add(357244389);
                                                k217.add(h213);
                                                k217.add(t214);
                                                k217.add(p168);
                                                k217.add(a1);
                                                zf::S r216;
                                                if (!rt.look(k217, r216)) {
                                                const zf::S s218 = r3(rt, p168, a1, t214);
                                                  r216 = s218;
                                                  rt.keep(k217, r216);
                                                }
                                                acc215.add(r216);
                                              }
                                              s211 = acc215.done();
                                              rt.keep(k219, s211);
                                            }
                                            r209 = s211;
                                            rt.keep(k210, r209);
                                          }
                                          acc208.add(r209);
                                        }
                                        s204 = acc208.done();
                                        rt.keep(k220, s204);
                                      }
                                      r202 = s204;
                                      rt.keep(k203, r202);
                                    }
                                    acc201.add(r202);
                                  }
                                  s197 = acc201.done();
                                  rt.keep(k221, s197);
                                }
                                r195 = s197;
                                rt.keep(k196, r195);
                              }
                              acc194.add(r195);
                            }
                            s190 = acc194.done();
                            rt.keep(k222, s190);
                          }
                          r188 = s190;
                          rt.keep(k189, r188);
                        }
                        acc187.add(r188);
                      }
                      s183 = acc187.done();
                      rt.keep(k223, s183);
                    }
                    r181 = s183;
                    rt.keep(k182, r181);
                  }
                  acc180.add(r181);
                }
                s176 = acc180.done();
                rt.keep(k224, s176);
              }
              r174 = s176;
              rt.keep(k175, r174);
            }
            acc173.add(r174);
          }
          s169 = acc173.done();
          rt.keep(k225, s169);
        }
        r166 = s169;
        rt.keep(k167, r166);
      }
      acc165.add(r166);
    }
    s160 = acc165.done();
  }
  const zf::S s227 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s226;
  {
    zf::Acc acc231(st);
    for (zf::Arcs it228(st, s227); it228.next();) {
      rt.tick();
      const zf::Label h229 = it228.label;
      const zf::S t230 = it228.target;
      zf::Key k233(700628285);
      k233.add(1521573881);
      k233.add(h229);
      k233.add(t230);
      k233.add(a0);
      k233.add(a1);
      zf::S r232;
      if (!rt.look(k233, r232)) {
        const zf::Path hp241 = zf::Path::one(h229);
        zf::S s234;
        zf::Key k306(-1988286126);
        k306.add(-693475751);
        k306.add(t230);
        k306.add(hp241);
        k306.add(a0);
        k306.add(a1);
        if (!rt.look(k306, s234)) {
          zf::Acc acc238(st);
          for (zf::Arcs it235(st, t230); it235.next();) {
            rt.tick();
            const zf::Label h236 = it235.label;
            const zf::S t237 = it235.target;
            zf::Key k240(-1988286126);
            k240.add(693475750);
            k240.add(h236);
            k240.add(t237);
            k240.add(hp241);
            k240.add(a0);
            k240.add(a1);
            zf::S r239;
            if (!rt.look(k240, r239)) {
              const zf::Path hp249 = zf::Path::one(h236);
              const zf::Path p250 = zf::Path::cat(hp241, hp249);
              zf::S s242;
              zf::Key k305(-629755761);
              k305.add(1137458469);
              k305.add(t237);
              k305.add(p250);
              k305.add(a0);
              k305.add(a1);
              if (!rt.look(k305, s242)) {
                zf::Acc acc246(st);
                for (zf::Arcs it243(st, t237); it243.next();) {
                  rt.tick();
                  const zf::Label h244 = it243.label;
                  const zf::S t245 = it243.target;
                  zf::Key k248(-629755761);
                  k248.add(-1137458470);
                  k248.add(h244);
                  k248.add(t245);
                  k248.add(p250);
                  k248.add(a0);
                  k248.add(a1);
                  zf::S r247;
                  if (!rt.look(k248, r247)) {
                    const zf::Path hp258 = zf::Path::one(h244);
                    const zf::Path p259 = zf::Path::cat(p250, hp258);
                    zf::S s251;
                    zf::Key k304(-663731156);
                    k304.add(970780873);
                    k304.add(t245);
                    k304.add(p259);
                    k304.add(a0);
                    k304.add(a1);
                    if (!rt.look(k304, s251)) {
                      zf::Acc acc255(st);
                      for (zf::Arcs it252(st, t245); it252.next();) {
                        rt.tick();
                        const zf::Label h253 = it252.label;
                        const zf::S t254 = it252.target;
                        zf::Key k257(-663731156);
                        k257.add(-970780874);
                        k257.add(h253);
                        k257.add(t254);
                        k257.add(p259);
                        k257.add(a0);
                        k257.add(a1);
                        zf::S r256;
                        if (!rt.look(k257, r256)) {
                          const zf::Path hp267 = zf::Path::one(h253);
                          const zf::Path p268 = zf::Path::cat(p259, hp267);
                          zf::S s260;
                          zf::Key k303(12847303);
                          k303.add(-118450589);
                          k303.add(t254);
                          k303.add(p268);
                          k303.add(a0);
                          k303.add(a1);
                          if (!rt.look(k303, s260)) {
                            zf::Acc acc264(st);
                            for (zf::Arcs it261(st, t254); it261.next();) {
                              rt.tick();
                              const zf::Label h262 = it261.label;
                              const zf::S t263 = it261.target;
                              zf::Key k266(12847303);
                              k266.add(118450588);
                              k266.add(h262);
                              k266.add(t263);
                              k266.add(p268);
                              k266.add(a0);
                              k266.add(a1);
                              zf::S r265;
                              if (!rt.look(k266, r265)) {
                                const zf::Path hp276 = zf::Path::one(h262);
                                const zf::Path p277 = zf::Path::cat(p268, hp276);
                                zf::S s269;
                                zf::Key k302(-1974624115);
                                k302.add(2106262139);
                                k302.add(t263);
                                k302.add(p277);
                                k302.add(a0);
                                k302.add(a1);
                                if (!rt.look(k302, s269)) {
                                  zf::Acc acc273(st);
                                  for (zf::Arcs it270(st, t263); it270.next();) {
                                    rt.tick();
                                    const zf::Label h271 = it270.label;
                                    const zf::S t272 = it270.target;
                                    zf::Key k275(-1974624115);
                                    k275.add(-2106262140);
                                    k275.add(h271);
                                    k275.add(t272);
                                    k275.add(p277);
                                    k275.add(a0);
                                    k275.add(a1);
                                    zf::S r274;
                                    if (!rt.look(k275, r274)) {
                                      const zf::Path hp285 = zf::Path::one(h271);
                                      const zf::Path p286 = zf::Path::cat(p277, hp285);
                                      zf::S s278;
                                      zf::Key k301(1983572123);
                                      k301.add(987989089);
                                      k301.add(t272);
                                      k301.add(p286);
                                      k301.add(a0);
                                      k301.add(a1);
                                      if (!rt.look(k301, s278)) {
                                        zf::Acc acc282(st);
                                        for (zf::Arcs it279(st, t272); it279.next();) {
                                          rt.tick();
                                          const zf::Label h280 = it279.label;
                                          const zf::S t281 = it279.target;
                                          zf::Key k284(1983572123);
                                          k284.add(-987989090);
                                          k284.add(h280);
                                          k284.add(t281);
                                          k284.add(p286);
                                          k284.add(a0);
                                          k284.add(a1);
                                          zf::S r283;
                                          if (!rt.look(k284, r283)) {
                                            const zf::Path hp294 = zf::Path::one(h280);
                                            const zf::Path p295 = zf::Path::cat(p286, hp294);
                                            zf::S s287;
                                            zf::Key k300(-1329117302);
                                            k300.add(1077716042);
                                            k300.add(t281);
                                            k300.add(p295);
                                            k300.add(a0);
                                            k300.add(a1);
                                            if (!rt.look(k300, s287)) {
                                              zf::Acc acc291(st);
                                              for (zf::Arcs it288(st, t281); it288.next();) {
                                                rt.tick();
                                                const zf::Label h289 = it288.label;
                                                const zf::S t290 = it288.target;
                                                zf::Key k293(-1329117302);
                                                k293.add(-1077716043);
                                                k293.add(h289);
                                                k293.add(t290);
                                                k293.add(p295);
                                                k293.add(a0);
                                                k293.add(a1);
                                                zf::S r292;
                                                if (!rt.look(k293, r292)) {
                                                const zf::Path hp296 = zf::Path::one(h289);
                                                const zf::Path p297 = zf::Path::cat(p295, hp296);
                                                const zf::Path p298 = zf::Path::cat(a0, p297);
                                                const zf::S s299 = r2(rt, p298, a1, t290);
                                                  r292 = s299;
                                                  rt.keep(k293, r292);
                                                }
                                                acc291.add(r292);
                                              }
                                              s287 = acc291.done();
                                              rt.keep(k300, s287);
                                            }
                                            r283 = s287;
                                            rt.keep(k284, r283);
                                          }
                                          acc282.add(r283);
                                        }
                                        s278 = acc282.done();
                                        rt.keep(k301, s278);
                                      }
                                      r274 = s278;
                                      rt.keep(k275, r274);
                                    }
                                    acc273.add(r274);
                                  }
                                  s269 = acc273.done();
                                  rt.keep(k302, s269);
                                }
                                r265 = s269;
                                rt.keep(k266, r265);
                              }
                              acc264.add(r265);
                            }
                            s260 = acc264.done();
                            rt.keep(k303, s260);
                          }
                          r256 = s260;
                          rt.keep(k257, r256);
                        }
                        acc255.add(r256);
                      }
                      s251 = acc255.done();
                      rt.keep(k304, s251);
                    }
                    r247 = s251;
                    rt.keep(k248, r247);
                  }
                  acc246.add(r247);
                }
                s242 = acc246.done();
                rt.keep(k305, s242);
              }
              r239 = s242;
              rt.keep(k240, r239);
            }
            acc238.add(r239);
          }
          s234 = acc238.done();
          rt.keep(k306, s234);
        }
        r232 = s234;
        rt.keep(k233, r232);
      }
      acc231.add(r232);
    }
    s226 = acc231.done();
  }
  res159 = zf::mat(st, zf::uni(zf::base(s160), zf::base(s226)));
  rt.keep(k158, res159);
  return res159;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k307(-4);
  k307.add(a0);
  k307.add(a1);
  k307.add(b0);
  zf::S res308;
  if (rt.look(k307, res308)) return res308;
  const zf::S s309 = r4(rt, K[1], a0, a1, b0);
  res308 = s309;
  rt.keep(k307, res308);
  return res308;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k310(-5);
  k310.add(a0);
  k310.add(a1);
  k310.add(a2);
  k310.add(b0);
  zf::S res311;
  if (rt.look(k310, res311)) return res311;
  const zf::S s313 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p320 = zf::Path::cat(a0, K[2]);
  zf::S s312;
  {
    zf::Acc acc317(st);
    for (zf::Arcs it314(st, s313); it314.next();) {
      rt.tick();
      const zf::Label h315 = it314.label;
      const zf::S t316 = it314.target;
      zf::Key k319(-1350382430);
      k319.add(-1652151903);
      k319.add(h315);
      k319.add(t316);
      k319.add(p320);
      k319.add(a1);
      k319.add(a2);
      zf::S r318;
      if (!rt.look(k319, r318)) {
        zf::S s321;
        zf::Key k377(1381852989);
        k377.add(-320961146);
        k377.add(t316);
        k377.add(p320);
        k377.add(a1);
        k377.add(a2);
        if (!rt.look(k377, s321)) {
          zf::Acc acc325(st);
          for (zf::Arcs it322(st, t316); it322.next();) {
            rt.tick();
            const zf::Label h323 = it322.label;
            const zf::S t324 = it322.target;
            zf::Key k327(1381852989);
            k327.add(320961145);
            k327.add(h323);
            k327.add(t324);
            k327.add(p320);
            k327.add(a1);
            k327.add(a2);
            zf::S r326;
            if (!rt.look(k327, r326)) {
              zf::S s328;
              zf::Key k376(-1051372333);
              k376.add(1963740167);
              k376.add(t324);
              k376.add(p320);
              k376.add(a1);
              k376.add(a2);
              if (!rt.look(k376, s328)) {
                zf::Acc acc332(st);
                for (zf::Arcs it329(st, t324); it329.next();) {
                  rt.tick();
                  const zf::Label h330 = it329.label;
                  const zf::S t331 = it329.target;
                  zf::Key k334(-1051372333);
                  k334.add(-1963740168);
                  k334.add(h330);
                  k334.add(t331);
                  k334.add(p320);
                  k334.add(a1);
                  k334.add(a2);
                  zf::S r333;
                  if (!rt.look(k334, r333)) {
                    zf::S s335;
                    zf::Key k375(-2120142083);
                    k375.add(1907307710);
                    k375.add(t331);
                    k375.add(p320);
                    k375.add(a1);
                    k375.add(a2);
                    if (!rt.look(k375, s335)) {
                      zf::Acc acc339(st);
                      for (zf::Arcs it336(st, t331); it336.next();) {
                        rt.tick();
                        const zf::Label h337 = it336.label;
                        const zf::S t338 = it336.target;
                        zf::Key k341(-2120142083);
                        k341.add(-1907307711);
                        k341.add(h337);
                        k341.add(t338);
                        k341.add(p320);
                        k341.add(a1);
                        k341.add(a2);
                        zf::S r340;
                        if (!rt.look(k341, r340)) {
                          zf::S s342;
                          zf::Key k374(-180249709);
                          k374.add(-971835406);
                          k374.add(t338);
                          k374.add(p320);
                          k374.add(a1);
                          k374.add(a2);
                          if (!rt.look(k374, s342)) {
                            zf::Acc acc346(st);
                            for (zf::Arcs it343(st, t338); it343.next();) {
                              rt.tick();
                              const zf::Label h344 = it343.label;
                              const zf::S t345 = it343.target;
                              zf::Key k348(-180249709);
                              k348.add(971835405);
                              k348.add(h344);
                              k348.add(t345);
                              k348.add(p320);
                              k348.add(a1);
                              k348.add(a2);
                              zf::S r347;
                              if (!rt.look(k348, r347)) {
                                zf::S s349;
                                zf::Key k373(591104532);
                                k373.add(352343012);
                                k373.add(t345);
                                k373.add(p320);
                                k373.add(a1);
                                k373.add(a2);
                                if (!rt.look(k373, s349)) {
                                  zf::Acc acc353(st);
                                  for (zf::Arcs it350(st, t345); it350.next();) {
                                    rt.tick();
                                    const zf::Label h351 = it350.label;
                                    const zf::S t352 = it350.target;
                                    zf::Key k355(591104532);
                                    k355.add(-352343013);
                                    k355.add(h351);
                                    k355.add(t352);
                                    k355.add(p320);
                                    k355.add(a1);
                                    k355.add(a2);
                                    zf::S r354;
                                    if (!rt.look(k355, r354)) {
                                      zf::S s356;
                                      zf::Key k372(254746396);
                                      k372.add(-195259980);
                                      k372.add(t352);
                                      k372.add(p320);
                                      k372.add(a1);
                                      k372.add(a2);
                                      if (!rt.look(k372, s356)) {
                                        zf::Acc acc360(st);
                                        for (zf::Arcs it357(st, t352); it357.next();) {
                                          rt.tick();
                                          const zf::Label h358 = it357.label;
                                          const zf::S t359 = it357.target;
                                          zf::Key k362(254746396);
                                          k362.add(195259979);
                                          k362.add(h358);
                                          k362.add(t359);
                                          k362.add(p320);
                                          k362.add(a1);
                                          k362.add(a2);
                                          zf::S r361;
                                          if (!rt.look(k362, r361)) {
                                            zf::S s363;
                                            zf::Key k371(2027973788);
                                            k371.add(-1977898750);
                                            k371.add(t359);
                                            k371.add(p320);
                                            k371.add(a1);
                                            k371.add(a2);
                                            if (!rt.look(k371, s363)) {
                                              zf::Acc acc367(st);
                                              for (zf::Arcs it364(st, t359); it364.next();) {
                                                rt.tick();
                                                const zf::Label h365 = it364.label;
                                                const zf::S t366 = it364.target;
                                                zf::Key k369(2027973788);
                                                k369.add(1977898749);
                                                k369.add(h365);
                                                k369.add(t366);
                                                k369.add(p320);
                                                k369.add(a1);
                                                k369.add(a2);
                                                zf::S r368;
                                                if (!rt.look(k369, r368)) {
                                                const zf::S s370 = r5(rt, p320, a1, a2, t366);
                                                  r368 = s370;
                                                  rt.keep(k369, r368);
                                                }
                                                acc367.add(r368);
                                              }
                                              s363 = acc367.done();
                                              rt.keep(k371, s363);
                                            }
                                            r361 = s363;
                                            rt.keep(k362, r361);
                                          }
                                          acc360.add(r361);
                                        }
                                        s356 = acc360.done();
                                        rt.keep(k372, s356);
                                      }
                                      r354 = s356;
                                      rt.keep(k355, r354);
                                    }
                                    acc353.add(r354);
                                  }
                                  s349 = acc353.done();
                                  rt.keep(k373, s349);
                                }
                                r347 = s349;
                                rt.keep(k348, r347);
                              }
                              acc346.add(r347);
                            }
                            s342 = acc346.done();
                            rt.keep(k374, s342);
                          }
                          r340 = s342;
                          rt.keep(k341, r340);
                        }
                        acc339.add(r340);
                      }
                      s335 = acc339.done();
                      rt.keep(k375, s335);
                    }
                    r333 = s335;
                    rt.keep(k334, r333);
                  }
                  acc332.add(r333);
                }
                s328 = acc332.done();
                rt.keep(k376, s328);
              }
              r326 = s328;
              rt.keep(k327, r326);
            }
            acc325.add(r326);
          }
          s321 = acc325.done();
          rt.keep(k377, s321);
        }
        r318 = s321;
        rt.keep(k319, r318);
      }
      acc317.add(r318);
    }
    s312 = acc317.done();
  }
  const zf::S s379 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s378;
  {
    zf::Acc acc383(st);
    for (zf::Arcs it380(st, s379); it380.next();) {
      rt.tick();
      const zf::Label h381 = it380.label;
      const zf::S t382 = it380.target;
      zf::Key k385(997845209);
      k385.add(1099325292);
      k385.add(h381);
      k385.add(t382);
      k385.add(a0);
      k385.add(a1);
      k385.add(a2);
      zf::S r384;
      if (!rt.look(k385, r384)) {
        const zf::Path hp393 = zf::Path::one(h381);
        zf::S s386;
        zf::Key k458(-212102818);
        k458.add(1913486457);
        k458.add(t382);
        k458.add(hp393);
        k458.add(a0);
        k458.add(a1);
        k458.add(a2);
        if (!rt.look(k458, s386)) {
          zf::Acc acc390(st);
          for (zf::Arcs it387(st, t382); it387.next();) {
            rt.tick();
            const zf::Label h388 = it387.label;
            const zf::S t389 = it387.target;
            zf::Key k392(-212102818);
            k392.add(-1913486458);
            k392.add(h388);
            k392.add(t389);
            k392.add(hp393);
            k392.add(a0);
            k392.add(a1);
            k392.add(a2);
            zf::S r391;
            if (!rt.look(k392, r391)) {
              const zf::Path hp401 = zf::Path::one(h388);
              const zf::Path p402 = zf::Path::cat(hp393, hp401);
              zf::S s394;
              zf::Key k457(93888013);
              k457.add(1650802903);
              k457.add(t389);
              k457.add(p402);
              k457.add(a0);
              k457.add(a1);
              k457.add(a2);
              if (!rt.look(k457, s394)) {
                zf::Acc acc398(st);
                for (zf::Arcs it395(st, t389); it395.next();) {
                  rt.tick();
                  const zf::Label h396 = it395.label;
                  const zf::S t397 = it395.target;
                  zf::Key k400(93888013);
                  k400.add(-1650802904);
                  k400.add(h396);
                  k400.add(t397);
                  k400.add(p402);
                  k400.add(a0);
                  k400.add(a1);
                  k400.add(a2);
                  zf::S r399;
                  if (!rt.look(k400, r399)) {
                    const zf::Path hp410 = zf::Path::one(h396);
                    const zf::Path p411 = zf::Path::cat(p402, hp410);
                    zf::S s403;
                    zf::Key k456(751471057);
                    k456.add(-1232088687);
                    k456.add(t397);
                    k456.add(p411);
                    k456.add(a0);
                    k456.add(a1);
                    k456.add(a2);
                    if (!rt.look(k456, s403)) {
                      zf::Acc acc407(st);
                      for (zf::Arcs it404(st, t397); it404.next();) {
                        rt.tick();
                        const zf::Label h405 = it404.label;
                        const zf::S t406 = it404.target;
                        zf::Key k409(751471057);
                        k409.add(1232088686);
                        k409.add(h405);
                        k409.add(t406);
                        k409.add(p411);
                        k409.add(a0);
                        k409.add(a1);
                        k409.add(a2);
                        zf::S r408;
                        if (!rt.look(k409, r408)) {
                          const zf::Path hp419 = zf::Path::one(h405);
                          const zf::Path p420 = zf::Path::cat(p411, hp419);
                          zf::S s412;
                          zf::Key k455(1346109803);
                          k455.add(-462339587);
                          k455.add(t406);
                          k455.add(p420);
                          k455.add(a0);
                          k455.add(a1);
                          k455.add(a2);
                          if (!rt.look(k455, s412)) {
                            zf::Acc acc416(st);
                            for (zf::Arcs it413(st, t406); it413.next();) {
                              rt.tick();
                              const zf::Label h414 = it413.label;
                              const zf::S t415 = it413.target;
                              zf::Key k418(1346109803);
                              k418.add(462339586);
                              k418.add(h414);
                              k418.add(t415);
                              k418.add(p420);
                              k418.add(a0);
                              k418.add(a1);
                              k418.add(a2);
                              zf::S r417;
                              if (!rt.look(k418, r417)) {
                                const zf::Path hp428 = zf::Path::one(h414);
                                const zf::Path p429 = zf::Path::cat(p420, hp428);
                                zf::S s421;
                                zf::Key k454(-1969833934);
                                k454.add(1854581051);
                                k454.add(t415);
                                k454.add(p429);
                                k454.add(a0);
                                k454.add(a1);
                                k454.add(a2);
                                if (!rt.look(k454, s421)) {
                                  zf::Acc acc425(st);
                                  for (zf::Arcs it422(st, t415); it422.next();) {
                                    rt.tick();
                                    const zf::Label h423 = it422.label;
                                    const zf::S t424 = it422.target;
                                    zf::Key k427(-1969833934);
                                    k427.add(-1854581052);
                                    k427.add(h423);
                                    k427.add(t424);
                                    k427.add(p429);
                                    k427.add(a0);
                                    k427.add(a1);
                                    k427.add(a2);
                                    zf::S r426;
                                    if (!rt.look(k427, r426)) {
                                      const zf::Path hp437 = zf::Path::one(h423);
                                      const zf::Path p438 = zf::Path::cat(p429, hp437);
                                      zf::S s430;
                                      zf::Key k453(1374615036);
                                      k453.add(1495850147);
                                      k453.add(t424);
                                      k453.add(p438);
                                      k453.add(a0);
                                      k453.add(a1);
                                      k453.add(a2);
                                      if (!rt.look(k453, s430)) {
                                        zf::Acc acc434(st);
                                        for (zf::Arcs it431(st, t424); it431.next();) {
                                          rt.tick();
                                          const zf::Label h432 = it431.label;
                                          const zf::S t433 = it431.target;
                                          zf::Key k436(1374615036);
                                          k436.add(-1495850148);
                                          k436.add(h432);
                                          k436.add(t433);
                                          k436.add(p438);
                                          k436.add(a0);
                                          k436.add(a1);
                                          k436.add(a2);
                                          zf::S r435;
                                          if (!rt.look(k436, r435)) {
                                            const zf::Path hp446 = zf::Path::one(h432);
                                            const zf::Path p447 = zf::Path::cat(p438, hp446);
                                            zf::S s439;
                                            zf::Key k452(190944100);
                                            k452.add(-1025095254);
                                            k452.add(t433);
                                            k452.add(p447);
                                            k452.add(a0);
                                            k452.add(a1);
                                            k452.add(a2);
                                            if (!rt.look(k452, s439)) {
                                              zf::Acc acc443(st);
                                              for (zf::Arcs it440(st, t433); it440.next();) {
                                                rt.tick();
                                                const zf::Label h441 = it440.label;
                                                const zf::S t442 = it440.target;
                                                zf::Key k445(190944100);
                                                k445.add(1025095253);
                                                k445.add(h441);
                                                k445.add(t442);
                                                k445.add(p447);
                                                k445.add(a0);
                                                k445.add(a1);
                                                k445.add(a2);
                                                zf::S r444;
                                                if (!rt.look(k445, r444)) {
                                                const zf::Path hp448 = zf::Path::one(h441);
                                                const zf::Path p449 = zf::Path::cat(p447, hp448);
                                                const zf::Path p450 = zf::Path::cat(a0, p449);
                                                const zf::S s451 = r4(rt, p450, a1, a2, t442);
                                                  r444 = s451;
                                                  rt.keep(k445, r444);
                                                }
                                                acc443.add(r444);
                                              }
                                              s439 = acc443.done();
                                              rt.keep(k452, s439);
                                            }
                                            r435 = s439;
                                            rt.keep(k436, r435);
                                          }
                                          acc434.add(r435);
                                        }
                                        s430 = acc434.done();
                                        rt.keep(k453, s430);
                                      }
                                      r426 = s430;
                                      rt.keep(k427, r426);
                                    }
                                    acc425.add(r426);
                                  }
                                  s421 = acc425.done();
                                  rt.keep(k454, s421);
                                }
                                r417 = s421;
                                rt.keep(k418, r417);
                              }
                              acc416.add(r417);
                            }
                            s412 = acc416.done();
                            rt.keep(k455, s412);
                          }
                          r408 = s412;
                          rt.keep(k409, r408);
                        }
                        acc407.add(r408);
                      }
                      s403 = acc407.done();
                      rt.keep(k456, s403);
                    }
                    r399 = s403;
                    rt.keep(k400, r399);
                  }
                  acc398.add(r399);
                }
                s394 = acc398.done();
                rt.keep(k457, s394);
              }
              r391 = s394;
              rt.keep(k392, r391);
            }
            acc390.add(r391);
          }
          s386 = acc390.done();
          rt.keep(k458, s386);
        }
        r384 = s386;
        rt.keep(k385, r384);
      }
      acc383.add(r384);
    }
    s378 = acc383.done();
  }
  res311 = zf::mat(st, zf::uni(zf::base(s312), zf::base(s378)));
  rt.keep(k310, res311);
  return res311;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k459(-6);
  k459.add(a0);
  k459.add(a1);
  k459.add(a2);
  k459.add(b0);
  zf::S res460;
  if (rt.look(k459, res460)) return res460;
  const zf::S s461 = r6(rt, K[1], a1, a0, a2, b0);
  res460 = s461;
  rt.keep(k459, res460);
  return res460;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k462(-7);
  k462.add(a0);
  k462.add(a1);
  k462.add(a2);
  k462.add(a3);
  k462.add(b0);
  zf::S res463;
  if (rt.look(k462, res463)) return res463;
  const zf::S s465 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p472 = zf::Path::cat(a0, K[2]);
  zf::S s464;
  {
    zf::Acc acc469(st);
    for (zf::Arcs it466(st, s465); it466.next();) {
      rt.tick();
      const zf::Label h467 = it466.label;
      const zf::S t468 = it466.target;
      zf::Key k471(140943896);
      k471.add(248472475);
      k471.add(h467);
      k471.add(t468);
      k471.add(p472);
      k471.add(a1);
      k471.add(a2);
      k471.add(a3);
      zf::S r470;
      if (!rt.look(k471, r470)) {
        zf::S s473;
        zf::Key k529(-1210716720);
        k529.add(891743101);
        k529.add(t468);
        k529.add(p472);
        k529.add(a1);
        k529.add(a2);
        k529.add(a3);
        if (!rt.look(k529, s473)) {
          zf::Acc acc477(st);
          for (zf::Arcs it474(st, t468); it474.next();) {
            rt.tick();
            const zf::Label h475 = it474.label;
            const zf::S t476 = it474.target;
            zf::Key k479(-1210716720);
            k479.add(-891743102);
            k479.add(h475);
            k479.add(t476);
            k479.add(p472);
            k479.add(a1);
            k479.add(a2);
            k479.add(a3);
            zf::S r478;
            if (!rt.look(k479, r478)) {
              zf::S s480;
              zf::Key k528(-1713312503);
              k528.add(238080726);
              k528.add(t476);
              k528.add(p472);
              k528.add(a1);
              k528.add(a2);
              k528.add(a3);
              if (!rt.look(k528, s480)) {
                zf::Acc acc484(st);
                for (zf::Arcs it481(st, t476); it481.next();) {
                  rt.tick();
                  const zf::Label h482 = it481.label;
                  const zf::S t483 = it481.target;
                  zf::Key k486(-1713312503);
                  k486.add(-238080727);
                  k486.add(h482);
                  k486.add(t483);
                  k486.add(p472);
                  k486.add(a1);
                  k486.add(a2);
                  k486.add(a3);
                  zf::S r485;
                  if (!rt.look(k486, r485)) {
                    zf::S s487;
                    zf::Key k527(1585756571);
                    k527.add(-1853553515);
                    k527.add(t483);
                    k527.add(p472);
                    k527.add(a1);
                    k527.add(a2);
                    k527.add(a3);
                    if (!rt.look(k527, s487)) {
                      zf::Acc acc491(st);
                      for (zf::Arcs it488(st, t483); it488.next();) {
                        rt.tick();
                        const zf::Label h489 = it488.label;
                        const zf::S t490 = it488.target;
                        zf::Key k493(1585756571);
                        k493.add(1853553514);
                        k493.add(h489);
                        k493.add(t490);
                        k493.add(p472);
                        k493.add(a1);
                        k493.add(a2);
                        k493.add(a3);
                        zf::S r492;
                        if (!rt.look(k493, r492)) {
                          zf::S s494;
                          zf::Key k526(315884200);
                          k526.add(1363187226);
                          k526.add(t490);
                          k526.add(p472);
                          k526.add(a1);
                          k526.add(a2);
                          k526.add(a3);
                          if (!rt.look(k526, s494)) {
                            zf::Acc acc498(st);
                            for (zf::Arcs it495(st, t490); it495.next();) {
                              rt.tick();
                              const zf::Label h496 = it495.label;
                              const zf::S t497 = it495.target;
                              zf::Key k500(315884200);
                              k500.add(-1363187227);
                              k500.add(h496);
                              k500.add(t497);
                              k500.add(p472);
                              k500.add(a1);
                              k500.add(a2);
                              k500.add(a3);
                              zf::S r499;
                              if (!rt.look(k500, r499)) {
                                zf::S s501;
                                zf::Key k525(-991746887);
                                k525.add(417504581);
                                k525.add(t497);
                                k525.add(p472);
                                k525.add(a1);
                                k525.add(a2);
                                k525.add(a3);
                                if (!rt.look(k525, s501)) {
                                  zf::Acc acc505(st);
                                  for (zf::Arcs it502(st, t497); it502.next();) {
                                    rt.tick();
                                    const zf::Label h503 = it502.label;
                                    const zf::S t504 = it502.target;
                                    zf::Key k507(-991746887);
                                    k507.add(-417504582);
                                    k507.add(h503);
                                    k507.add(t504);
                                    k507.add(p472);
                                    k507.add(a1);
                                    k507.add(a2);
                                    k507.add(a3);
                                    zf::S r506;
                                    if (!rt.look(k507, r506)) {
                                      zf::S s508;
                                      zf::Key k524(2028874082);
                                      k524.add(-576499594);
                                      k524.add(t504);
                                      k524.add(p472);
                                      k524.add(a1);
                                      k524.add(a2);
                                      k524.add(a3);
                                      if (!rt.look(k524, s508)) {
                                        zf::Acc acc512(st);
                                        for (zf::Arcs it509(st, t504); it509.next();) {
                                          rt.tick();
                                          const zf::Label h510 = it509.label;
                                          const zf::S t511 = it509.target;
                                          zf::Key k514(2028874082);
                                          k514.add(576499593);
                                          k514.add(h510);
                                          k514.add(t511);
                                          k514.add(p472);
                                          k514.add(a1);
                                          k514.add(a2);
                                          k514.add(a3);
                                          zf::S r513;
                                          if (!rt.look(k514, r513)) {
                                            zf::S s515;
                                            zf::Key k523(182955562);
                                            k523.add(-1684732275);
                                            k523.add(t511);
                                            k523.add(p472);
                                            k523.add(a1);
                                            k523.add(a2);
                                            k523.add(a3);
                                            if (!rt.look(k523, s515)) {
                                              zf::Acc acc519(st);
                                              for (zf::Arcs it516(st, t511); it516.next();) {
                                                rt.tick();
                                                const zf::Label h517 = it516.label;
                                                const zf::S t518 = it516.target;
                                                zf::Key k521(182955562);
                                                k521.add(1684732274);
                                                k521.add(h517);
                                                k521.add(t518);
                                                k521.add(p472);
                                                k521.add(a1);
                                                k521.add(a2);
                                                k521.add(a3);
                                                zf::S r520;
                                                if (!rt.look(k521, r520)) {
                                                const zf::S s522 = r7(rt, p472, a1, a2, a3, t518);
                                                  r520 = s522;
                                                  rt.keep(k521, r520);
                                                }
                                                acc519.add(r520);
                                              }
                                              s515 = acc519.done();
                                              rt.keep(k523, s515);
                                            }
                                            r513 = s515;
                                            rt.keep(k514, r513);
                                          }
                                          acc512.add(r513);
                                        }
                                        s508 = acc512.done();
                                        rt.keep(k524, s508);
                                      }
                                      r506 = s508;
                                      rt.keep(k507, r506);
                                    }
                                    acc505.add(r506);
                                  }
                                  s501 = acc505.done();
                                  rt.keep(k525, s501);
                                }
                                r499 = s501;
                                rt.keep(k500, r499);
                              }
                              acc498.add(r499);
                            }
                            s494 = acc498.done();
                            rt.keep(k526, s494);
                          }
                          r492 = s494;
                          rt.keep(k493, r492);
                        }
                        acc491.add(r492);
                      }
                      s487 = acc491.done();
                      rt.keep(k527, s487);
                    }
                    r485 = s487;
                    rt.keep(k486, r485);
                  }
                  acc484.add(r485);
                }
                s480 = acc484.done();
                rt.keep(k528, s480);
              }
              r478 = s480;
              rt.keep(k479, r478);
            }
            acc477.add(r478);
          }
          s473 = acc477.done();
          rt.keep(k529, s473);
        }
        r470 = s473;
        rt.keep(k471, r470);
      }
      acc469.add(r470);
    }
    s464 = acc469.done();
  }
  const zf::S s531 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s530;
  {
    zf::Acc acc535(st);
    for (zf::Arcs it532(st, s531); it532.next();) {
      rt.tick();
      const zf::Label h533 = it532.label;
      const zf::S t534 = it532.target;
      zf::Key k537(1493773857);
      k537.add(1708256279);
      k537.add(h533);
      k537.add(t534);
      k537.add(a0);
      k537.add(a1);
      k537.add(a2);
      k537.add(a3);
      zf::S r536;
      if (!rt.look(k537, r536)) {
        const zf::Path hp545 = zf::Path::one(h533);
        zf::S s538;
        zf::Key k610(2069777898);
        k610.add(-651082008);
        k610.add(t534);
        k610.add(hp545);
        k610.add(a0);
        k610.add(a1);
        k610.add(a2);
        k610.add(a3);
        if (!rt.look(k610, s538)) {
          zf::Acc acc542(st);
          for (zf::Arcs it539(st, t534); it539.next();) {
            rt.tick();
            const zf::Label h540 = it539.label;
            const zf::S t541 = it539.target;
            zf::Key k544(2069777898);
            k544.add(651082007);
            k544.add(h540);
            k544.add(t541);
            k544.add(hp545);
            k544.add(a0);
            k544.add(a1);
            k544.add(a2);
            k544.add(a3);
            zf::S r543;
            if (!rt.look(k544, r543)) {
              const zf::Path hp553 = zf::Path::one(h540);
              const zf::Path p554 = zf::Path::cat(hp545, hp553);
              zf::S s546;
              zf::Key k609(657851664);
              k609.add(-1249698051);
              k609.add(t541);
              k609.add(p554);
              k609.add(a0);
              k609.add(a1);
              k609.add(a2);
              k609.add(a3);
              if (!rt.look(k609, s546)) {
                zf::Acc acc550(st);
                for (zf::Arcs it547(st, t541); it547.next();) {
                  rt.tick();
                  const zf::Label h548 = it547.label;
                  const zf::S t549 = it547.target;
                  zf::Key k552(657851664);
                  k552.add(1249698050);
                  k552.add(h548);
                  k552.add(t549);
                  k552.add(p554);
                  k552.add(a0);
                  k552.add(a1);
                  k552.add(a2);
                  k552.add(a3);
                  zf::S r551;
                  if (!rt.look(k552, r551)) {
                    const zf::Path hp562 = zf::Path::one(h548);
                    const zf::Path p563 = zf::Path::cat(p554, hp562);
                    zf::S s555;
                    zf::Key k608(1366695862);
                    k608.add(1329729673);
                    k608.add(t549);
                    k608.add(p563);
                    k608.add(a0);
                    k608.add(a1);
                    k608.add(a2);
                    k608.add(a3);
                    if (!rt.look(k608, s555)) {
                      zf::Acc acc559(st);
                      for (zf::Arcs it556(st, t549); it556.next();) {
                        rt.tick();
                        const zf::Label h557 = it556.label;
                        const zf::S t558 = it556.target;
                        zf::Key k561(1366695862);
                        k561.add(-1329729674);
                        k561.add(h557);
                        k561.add(t558);
                        k561.add(p563);
                        k561.add(a0);
                        k561.add(a1);
                        k561.add(a2);
                        k561.add(a3);
                        zf::S r560;
                        if (!rt.look(k561, r560)) {
                          const zf::Path hp571 = zf::Path::one(h557);
                          const zf::Path p572 = zf::Path::cat(p563, hp571);
                          zf::S s564;
                          zf::Key k607(-604615394);
                          k607.add(1495182757);
                          k607.add(t558);
                          k607.add(p572);
                          k607.add(a0);
                          k607.add(a1);
                          k607.add(a2);
                          k607.add(a3);
                          if (!rt.look(k607, s564)) {
                            zf::Acc acc568(st);
                            for (zf::Arcs it565(st, t558); it565.next();) {
                              rt.tick();
                              const zf::Label h566 = it565.label;
                              const zf::S t567 = it565.target;
                              zf::Key k570(-604615394);
                              k570.add(-1495182758);
                              k570.add(h566);
                              k570.add(t567);
                              k570.add(p572);
                              k570.add(a0);
                              k570.add(a1);
                              k570.add(a2);
                              k570.add(a3);
                              zf::S r569;
                              if (!rt.look(k570, r569)) {
                                const zf::Path hp580 = zf::Path::one(h566);
                                const zf::Path p581 = zf::Path::cat(p572, hp580);
                                zf::S s573;
                                zf::Key k606(21483483);
                                k606.add(-1300635453);
                                k606.add(t567);
                                k606.add(p581);
                                k606.add(a0);
                                k606.add(a1);
                                k606.add(a2);
                                k606.add(a3);
                                if (!rt.look(k606, s573)) {
                                  zf::Acc acc577(st);
                                  for (zf::Arcs it574(st, t567); it574.next();) {
                                    rt.tick();
                                    const zf::Label h575 = it574.label;
                                    const zf::S t576 = it574.target;
                                    zf::Key k579(21483483);
                                    k579.add(1300635452);
                                    k579.add(h575);
                                    k579.add(t576);
                                    k579.add(p581);
                                    k579.add(a0);
                                    k579.add(a1);
                                    k579.add(a2);
                                    k579.add(a3);
                                    zf::S r578;
                                    if (!rt.look(k579, r578)) {
                                      const zf::Path hp589 = zf::Path::one(h575);
                                      const zf::Path p590 = zf::Path::cat(p581, hp589);
                                      zf::S s582;
                                      zf::Key k605(-1103364148);
                                      k605.add(-1880910021);
                                      k605.add(t576);
                                      k605.add(p590);
                                      k605.add(a0);
                                      k605.add(a1);
                                      k605.add(a2);
                                      k605.add(a3);
                                      if (!rt.look(k605, s582)) {
                                        zf::Acc acc586(st);
                                        for (zf::Arcs it583(st, t576); it583.next();) {
                                          rt.tick();
                                          const zf::Label h584 = it583.label;
                                          const zf::S t585 = it583.target;
                                          zf::Key k588(-1103364148);
                                          k588.add(1880910020);
                                          k588.add(h584);
                                          k588.add(t585);
                                          k588.add(p590);
                                          k588.add(a0);
                                          k588.add(a1);
                                          k588.add(a2);
                                          k588.add(a3);
                                          zf::S r587;
                                          if (!rt.look(k588, r587)) {
                                            const zf::Path hp598 = zf::Path::one(h584);
                                            const zf::Path p599 = zf::Path::cat(p590, hp598);
                                            zf::S s591;
                                            zf::Key k604(-421063713);
                                            k604.add(-1609097923);
                                            k604.add(t585);
                                            k604.add(p599);
                                            k604.add(a0);
                                            k604.add(a1);
                                            k604.add(a2);
                                            k604.add(a3);
                                            if (!rt.look(k604, s591)) {
                                              zf::Acc acc595(st);
                                              for (zf::Arcs it592(st, t585); it592.next();) {
                                                rt.tick();
                                                const zf::Label h593 = it592.label;
                                                const zf::S t594 = it592.target;
                                                zf::Key k597(-421063713);
                                                k597.add(1609097922);
                                                k597.add(h593);
                                                k597.add(t594);
                                                k597.add(p599);
                                                k597.add(a0);
                                                k597.add(a1);
                                                k597.add(a2);
                                                k597.add(a3);
                                                zf::S r596;
                                                if (!rt.look(k597, r596)) {
                                                const zf::Path hp600 = zf::Path::one(h593);
                                                const zf::Path p601 = zf::Path::cat(p599, hp600);
                                                const zf::Path p602 = zf::Path::cat(a0, p601);
                                                const zf::S s603 = r6(rt, p602, a1, a2, a3, t594);
                                                  r596 = s603;
                                                  rt.keep(k597, r596);
                                                }
                                                acc595.add(r596);
                                              }
                                              s591 = acc595.done();
                                              rt.keep(k604, s591);
                                            }
                                            r587 = s591;
                                            rt.keep(k588, r587);
                                          }
                                          acc586.add(r587);
                                        }
                                        s582 = acc586.done();
                                        rt.keep(k605, s582);
                                      }
                                      r578 = s582;
                                      rt.keep(k579, r578);
                                    }
                                    acc577.add(r578);
                                  }
                                  s573 = acc577.done();
                                  rt.keep(k606, s573);
                                }
                                r569 = s573;
                                rt.keep(k570, r569);
                              }
                              acc568.add(r569);
                            }
                            s564 = acc568.done();
                            rt.keep(k607, s564);
                          }
                          r560 = s564;
                          rt.keep(k561, r560);
                        }
                        acc559.add(r560);
                      }
                      s555 = acc559.done();
                      rt.keep(k608, s555);
                    }
                    r551 = s555;
                    rt.keep(k552, r551);
                  }
                  acc550.add(r551);
                }
                s546 = acc550.done();
                rt.keep(k609, s546);
              }
              r543 = s546;
              rt.keep(k544, r543);
            }
            acc542.add(r543);
          }
          s538 = acc542.done();
          rt.keep(k610, s538);
        }
        r536 = s538;
        rt.keep(k537, r536);
      }
      acc535.add(r536);
    }
    s530 = acc535.done();
  }
  res463 = zf::mat(st, zf::uni(zf::base(s464), zf::base(s530)));
  rt.keep(k462, res463);
  return res463;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, const zf::Path& a3, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k611(-8);
  k611.add(a0);
  k611.add(a1);
  k611.add(a2);
  k611.add(a3);
  k611.add(b0);
  zf::S res612;
  if (rt.look(k611, res612)) return res612;
  const zf::S s613 = zf::mat(st, zf::single(st, a3));
  const zf::S s614 = r8(rt, zf::mat(st, zf::inter(zf::base(s613), zf::single(st, K[3]))));
  const zf::Path p615 = zf::Path::cat(a1, a2);
  const zf::Path p616 = zf::Path::cat(p615, a0);
  const zf::S s617 = zf::mat(st, zf::single(st, p616));
  const zf::S s618 = r9(rt, K[1], s617);
  const zf::S s619 = r8(rt, zf::mat(st, zf::inter(zf::base(s613), zf::single(st, K[4]))));
  const zf::S s620 = r10(rt, K[1], s617);
  const zf::S s621 = r8(rt, zf::mat(st, zf::inter(zf::base(s613), zf::single(st, K[5]))));
  const zf::S s622 = r11(rt, K[1], s617);
  const zf::S s623 = r8(rt, zf::mat(st, zf::inter(zf::base(s613), zf::single(st, K[6]))));
  const zf::S s624 = r12(rt, K[1], s617);
  const zf::S s625 = r13(rt, K[1], a3, zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::base(s614), s618)), zf::mat(st, zf::cat(zf::base(s619), s620)), zf::mat(st, zf::cat(zf::base(s621), s622)), zf::mat(st, zf::cat(zf::base(s623), s624))})));
  const zf::S s626 = r14(rt, K[1], a3, s625);
  res612 = s626;
  rt.keep(k611, res612);
  return res612;
}
static zf::S r8(zf::Rt& rt, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k627(-9);
  k627.add(b0);
  zf::S res628;
  if (rt.look(k627, res628)) return res628;
  const zf::S s630 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  zf::S s629;
  {
    zf::Acc acc634(st);
    for (zf::Arcs it631(st, s630); it631.next();) {
      rt.tick();
      const zf::Label h632 = it631.label;
      const zf::S t633 = it631.target;
      zf::S s636;
      zf::Key k684(-981553816);
      k684.add(18088863);
      k684.add(t633);
      if (!rt.look(k684, s636)) {
        zf::Acc acc640(st);
        for (zf::Arcs it637(st, t633); it637.next();) {
          rt.tick();
          const zf::Label h638 = it637.label;
          const zf::S t639 = it637.target;
          zf::S s642;
          zf::Key k683(-832413367);
          k683.add(-68492551);
          k683.add(t639);
          if (!rt.look(k683, s642)) {
            zf::Acc acc646(st);
            for (zf::Arcs it643(st, t639); it643.next();) {
              rt.tick();
              const zf::Label h644 = it643.label;
              const zf::S t645 = it643.target;
              zf::S s648;
              zf::Key k682(-2092750211);
              k682.add(-126429555);
              k682.add(t645);
              if (!rt.look(k682, s648)) {
                zf::Acc acc652(st);
                for (zf::Arcs it649(st, t645); it649.next();) {
                  rt.tick();
                  const zf::Label h650 = it649.label;
                  const zf::S t651 = it649.target;
                  zf::S s654;
                  zf::Key k681(941855681);
                  k681.add(-1425130949);
                  k681.add(t651);
                  if (!rt.look(k681, s654)) {
                    zf::Acc acc658(st);
                    for (zf::Arcs it655(st, t651); it655.next();) {
                      rt.tick();
                      const zf::Label h656 = it655.label;
                      const zf::S t657 = it655.target;
                      zf::S s660;
                      zf::Key k680(1973778021);
                      k680.add(-995594909);
                      k680.add(t657);
                      if (!rt.look(k680, s660)) {
                        zf::Acc acc664(st);
                        for (zf::Arcs it661(st, t657); it661.next();) {
                          rt.tick();
                          const zf::Label h662 = it661.label;
                          const zf::S t663 = it661.target;
                          zf::S s666;
                          zf::Key k679(-756174091);
                          k679.add(-509861147);
                          k679.add(t663);
                          if (!rt.look(k679, s666)) {
                            zf::Acc acc670(st);
                            for (zf::Arcs it667(st, t663); it667.next();) {
                              rt.tick();
                              const zf::Label h668 = it667.label;
                              const zf::S t669 = it667.target;
                              zf::S s672;
                              zf::Key k678(2011618849);
                              k678.add(-219426527);
                              k678.add(t669);
                              if (!rt.look(k678, s672)) {
                                zf::Acc acc676(st);
                                for (zf::Arcs it673(st, t669); it673.next();) {
                                  rt.tick();
                                  const zf::Label h674 = it673.label;
                                  const zf::S t675 = it673.target;
                                  const zf::S r677 = t675;
                                  acc676.add(r677);
                                }
                                s672 = acc676.done();
                                rt.keep(k678, s672);
                              }
                              const zf::S r671 = s672;
                              acc670.add(r671);
                            }
                            s666 = acc670.done();
                            rt.keep(k679, s666);
                          }
                          const zf::S r665 = s666;
                          acc664.add(r665);
                        }
                        s660 = acc664.done();
                        rt.keep(k680, s660);
                      }
                      const zf::S r659 = s660;
                      acc658.add(r659);
                    }
                    s654 = acc658.done();
                    rt.keep(k681, s654);
                  }
                  const zf::S r653 = s654;
                  acc652.add(r653);
                }
                s648 = acc652.done();
                rt.keep(k682, s648);
              }
              const zf::S r647 = s648;
              acc646.add(r647);
            }
            s642 = acc646.done();
            rt.keep(k683, s642);
          }
          const zf::S r641 = s642;
          acc640.add(r641);
        }
        s636 = acc640.done();
        rt.keep(k684, s636);
      }
      const zf::S r635 = s636;
      acc634.add(r635);
    }
    s629 = acc634.done();
  }
  const zf::S s686 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s685;
  {
    zf::Acc acc690(st);
    for (zf::Arcs it687(st, s686); it687.next();) {
      rt.tick();
      const zf::Label h688 = it687.label;
      const zf::S t689 = it687.target;
      zf::S s692;
      zf::Key k741(-1528106174);
      k741.add(1045225846);
      k741.add(t689);
      if (!rt.look(k741, s692)) {
        zf::Acc acc696(st);
        for (zf::Arcs it693(st, t689); it693.next();) {
          rt.tick();
          const zf::Label h694 = it693.label;
          const zf::S t695 = it693.target;
          zf::S s698;
          zf::Key k740(1258202932);
          k740.add(-201944728);
          k740.add(t695);
          if (!rt.look(k740, s698)) {
            zf::Acc acc702(st);
            for (zf::Arcs it699(st, t695); it699.next();) {
              rt.tick();
              const zf::Label h700 = it699.label;
              const zf::S t701 = it699.target;
              zf::S s704;
              zf::Key k739(-455636252);
              k739.add(1261671352);
              k739.add(t701);
              if (!rt.look(k739, s704)) {
                zf::Acc acc708(st);
                for (zf::Arcs it705(st, t701); it705.next();) {
                  rt.tick();
                  const zf::Label h706 = it705.label;
                  const zf::S t707 = it705.target;
                  zf::S s710;
                  zf::Key k738(-989811114);
                  k738.add(-1530177530);
                  k738.add(t707);
                  if (!rt.look(k738, s710)) {
                    zf::Acc acc714(st);
                    for (zf::Arcs it711(st, t707); it711.next();) {
                      rt.tick();
                      const zf::Label h712 = it711.label;
                      const zf::S t713 = it711.target;
                      zf::S s716;
                      zf::Key k737(2101641120);
                      k737.add(879209586);
                      k737.add(t713);
                      if (!rt.look(k737, s716)) {
                        zf::Acc acc720(st);
                        for (zf::Arcs it717(st, t713); it717.next();) {
                          rt.tick();
                          const zf::Label h718 = it717.label;
                          const zf::S t719 = it717.target;
                          zf::S s722;
                          zf::Key k736(2034714360);
                          k736.add(1821339036);
                          k736.add(t719);
                          if (!rt.look(k736, s722)) {
                            zf::Acc acc726(st);
                            for (zf::Arcs it723(st, t719); it723.next();) {
                              rt.tick();
                              const zf::Label h724 = it723.label;
                              const zf::S t725 = it723.target;
                              zf::S s728;
                              zf::Key k735(-1835521019);
                              k735.add(1058707108);
                              k735.add(t725);
                              if (!rt.look(k735, s728)) {
                                zf::Acc acc732(st);
                                for (zf::Arcs it729(st, t725); it729.next();) {
                                  rt.tick();
                                  const zf::Label h730 = it729.label;
                                  const zf::S t731 = it729.target;
                                  const zf::S s734 = r8(rt, t731);
                                  const zf::S r733 = s734;
                                  acc732.add(r733);
                                }
                                s728 = acc732.done();
                                rt.keep(k735, s728);
                              }
                              const zf::S r727 = s728;
                              acc726.add(r727);
                            }
                            s722 = acc726.done();
                            rt.keep(k736, s722);
                          }
                          const zf::S r721 = s722;
                          acc720.add(r721);
                        }
                        s716 = acc720.done();
                        rt.keep(k737, s716);
                      }
                      const zf::S r715 = s716;
                      acc714.add(r715);
                    }
                    s710 = acc714.done();
                    rt.keep(k738, s710);
                  }
                  const zf::S r709 = s710;
                  acc708.add(r709);
                }
                s704 = acc708.done();
                rt.keep(k739, s704);
              }
              const zf::S r703 = s704;
              acc702.add(r703);
            }
            s698 = acc702.done();
            rt.keep(k740, s698);
          }
          const zf::S r697 = s698;
          acc696.add(r697);
        }
        s692 = acc696.done();
        rt.keep(k741, s692);
      }
      const zf::S r691 = s692;
      acc690.add(r691);
    }
    s685 = acc690.done();
  }
  res628 = zf::mat(st, zf::uni(zf::base(s629), zf::base(s685)));
  rt.keep(k627, res628);
  return res628;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k742(-10);
  k742.add(a0);
  k742.add(b0);
  zf::S res743;
  if (rt.look(k742, res743)) return res743;
  const zf::S s745 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p793 = zf::Path::cat(a0, K[2]);
  zf::S s744;
  {
    zf::Acc acc749(st);
    for (zf::Arcs it746(st, s745); it746.next();) {
      rt.tick();
      const zf::Label h747 = it746.label;
      const zf::S t748 = it746.target;
      zf::S s751;
      zf::Key k801(21208855);
      k801.add(-1894199496);
      k801.add(t748);
      k801.add(p793);
      if (!rt.look(k801, s751)) {
        zf::Acc acc755(st);
        for (zf::Arcs it752(st, t748); it752.next();) {
          rt.tick();
          const zf::Label h753 = it752.label;
          const zf::S t754 = it752.target;
          zf::S s757;
          zf::Key k800(-584362794);
          k800.add(-873849392);
          k800.add(t754);
          k800.add(p793);
          if (!rt.look(k800, s757)) {
            zf::Acc acc761(st);
            for (zf::Arcs it758(st, t754); it758.next();) {
              rt.tick();
              const zf::Label h759 = it758.label;
              const zf::S t760 = it758.target;
              zf::S s763;
              zf::Key k799(1058695791);
              k799.add(1028111110);
              k799.add(t760);
              k799.add(p793);
              if (!rt.look(k799, s763)) {
                zf::Acc acc767(st);
                for (zf::Arcs it764(st, t760); it764.next();) {
                  rt.tick();
                  const zf::Label h765 = it764.label;
                  const zf::S t766 = it764.target;
                  zf::S s769;
                  zf::Key k798(232013364);
                  k798.add(1830729978);
                  k798.add(t766);
                  k798.add(p793);
                  if (!rt.look(k798, s769)) {
                    zf::Acc acc773(st);
                    for (zf::Arcs it770(st, t766); it770.next();) {
                      rt.tick();
                      const zf::Label h771 = it770.label;
                      const zf::S t772 = it770.target;
                      zf::S s775;
                      zf::Key k797(-605203810);
                      k797.add(491835468);
                      k797.add(t772);
                      k797.add(p793);
                      if (!rt.look(k797, s775)) {
                        zf::Acc acc779(st);
                        for (zf::Arcs it776(st, t772); it776.next();) {
                          rt.tick();
                          const zf::Label h777 = it776.label;
                          const zf::S t778 = it776.target;
                          zf::S s781;
                          zf::Key k796(381399313);
                          k796.add(1059450908);
                          k796.add(t778);
                          k796.add(p793);
                          if (!rt.look(k796, s781)) {
                            zf::Acc acc785(st);
                            for (zf::Arcs it782(st, t778); it782.next();) {
                              rt.tick();
                              const zf::Label h783 = it782.label;
                              const zf::S t784 = it782.target;
                              zf::S s787;
                              zf::Key k795(1980511896);
                              k795.add(-1206440438);
                              k795.add(t784);
                              k795.add(p793);
                              if (!rt.look(k795, s787)) {
                                zf::Acc acc791(st);
                                for (zf::Arcs it788(st, t784); it788.next();) {
                                  rt.tick();
                                  const zf::Label h789 = it788.label;
                                  const zf::S t790 = it788.target;
                                  const zf::S s794 = r15(rt, p793, t790);
                                  const zf::S r792 = s794;
                                  acc791.add(r792);
                                }
                                s787 = acc791.done();
                                rt.keep(k795, s787);
                              }
                              const zf::S r786 = s787;
                              acc785.add(r786);
                            }
                            s781 = acc785.done();
                            rt.keep(k796, s781);
                          }
                          const zf::S r780 = s781;
                          acc779.add(r780);
                        }
                        s775 = acc779.done();
                        rt.keep(k797, s775);
                      }
                      const zf::S r774 = s775;
                      acc773.add(r774);
                    }
                    s769 = acc773.done();
                    rt.keep(k798, s769);
                  }
                  const zf::S r768 = s769;
                  acc767.add(r768);
                }
                s763 = acc767.done();
                rt.keep(k799, s763);
              }
              const zf::S r762 = s763;
              acc761.add(r762);
            }
            s757 = acc761.done();
            rt.keep(k800, s757);
          }
          const zf::S r756 = s757;
          acc755.add(r756);
        }
        s751 = acc755.done();
        rt.keep(k801, s751);
      }
      const zf::S r750 = s751;
      acc749.add(r750);
    }
    s744 = acc749.done();
  }
  const zf::S s803 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s802;
  {
    zf::Acc acc807(st);
    for (zf::Arcs it804(st, s803); it804.next();) {
      rt.tick();
      const zf::Label h805 = it804.label;
      const zf::S t806 = it804.target;
      const zf::Path hp851 = zf::Path::one(h805);
      zf::S s809;
      zf::Key k874(2033966858);
      k874.add(1656445123);
      k874.add(t806);
      k874.add(hp851);
      k874.add(a0);
      if (!rt.look(k874, s809)) {
        zf::Acc acc813(st);
        for (zf::Arcs it810(st, t806); it810.next();) {
          rt.tick();
          const zf::Label h811 = it810.label;
          const zf::S t812 = it810.target;
          const zf::Path hp852 = zf::Path::one(h811);
          const zf::Path p853 = zf::Path::cat(hp851, hp852);
          zf::S s815;
          zf::Key k873(-393120526);
          k873.add(-1474139884);
          k873.add(t812);
          k873.add(p853);
          k873.add(a0);
          if (!rt.look(k873, s815)) {
            zf::Acc acc819(st);
            for (zf::Arcs it816(st, t812); it816.next();) {
              rt.tick();
              const zf::Label h817 = it816.label;
              const zf::S t818 = it816.target;
              const zf::Path hp854 = zf::Path::one(h817);
              const zf::Path p855 = zf::Path::cat(p853, hp854);
              zf::S s821;
              zf::Key k872(1684360880);
              k872.add(1403781303);
              k872.add(t818);
              k872.add(p855);
              k872.add(a0);
              if (!rt.look(k872, s821)) {
                zf::Acc acc825(st);
                for (zf::Arcs it822(st, t818); it822.next();) {
                  rt.tick();
                  const zf::Label h823 = it822.label;
                  const zf::S t824 = it822.target;
                  const zf::Path hp856 = zf::Path::one(h823);
                  const zf::Path p857 = zf::Path::cat(p855, hp856);
                  zf::S s827;
                  zf::Key k871(1401551358);
                  k871.add(1193226414);
                  k871.add(t824);
                  k871.add(p857);
                  k871.add(a0);
                  if (!rt.look(k871, s827)) {
                    zf::Acc acc831(st);
                    for (zf::Arcs it828(st, t824); it828.next();) {
                      rt.tick();
                      const zf::Label h829 = it828.label;
                      const zf::S t830 = it828.target;
                      const zf::Path hp858 = zf::Path::one(h829);
                      const zf::Path p859 = zf::Path::cat(p857, hp858);
                      zf::S s833;
                      zf::Key k870(1763876409);
                      k870.add(-1208773635);
                      k870.add(t830);
                      k870.add(p859);
                      k870.add(a0);
                      if (!rt.look(k870, s833)) {
                        zf::Acc acc837(st);
                        for (zf::Arcs it834(st, t830); it834.next();) {
                          rt.tick();
                          const zf::Label h835 = it834.label;
                          const zf::S t836 = it834.target;
                          const zf::Path hp860 = zf::Path::one(h835);
                          const zf::Path p861 = zf::Path::cat(p859, hp860);
                          zf::S s839;
                          zf::Key k869(-1867684902);
                          k869.add(-1201489176);
                          k869.add(t836);
                          k869.add(p861);
                          k869.add(a0);
                          if (!rt.look(k869, s839)) {
                            zf::Acc acc843(st);
                            for (zf::Arcs it840(st, t836); it840.next();) {
                              rt.tick();
                              const zf::Label h841 = it840.label;
                              const zf::S t842 = it840.target;
                              const zf::Path hp862 = zf::Path::one(h841);
                              const zf::Path p863 = zf::Path::cat(p861, hp862);
                              zf::S s845;
                              zf::Key k868(-1672805602);
                              k868.add(441736419);
                              k868.add(t842);
                              k868.add(p863);
                              k868.add(a0);
                              if (!rt.look(k868, s845)) {
                                zf::Acc acc849(st);
                                for (zf::Arcs it846(st, t842); it846.next();) {
                                  rt.tick();
                                  const zf::Label h847 = it846.label;
                                  const zf::S t848 = it846.target;
                                  const zf::Path hp864 = zf::Path::one(h847);
                                  const zf::Path p865 = zf::Path::cat(p863, hp864);
                                  const zf::Path p866 = zf::Path::cat(a0, p865);
                                  const zf::S s867 = r9(rt, p866, t848);
                                  const zf::S r850 = s867;
                                  acc849.add(r850);
                                }
                                s845 = acc849.done();
                                rt.keep(k868, s845);
                              }
                              const zf::S r844 = s845;
                              acc843.add(r844);
                            }
                            s839 = acc843.done();
                            rt.keep(k869, s839);
                          }
                          const zf::S r838 = s839;
                          acc837.add(r838);
                        }
                        s833 = acc837.done();
                        rt.keep(k870, s833);
                      }
                      const zf::S r832 = s833;
                      acc831.add(r832);
                    }
                    s827 = acc831.done();
                    rt.keep(k871, s827);
                  }
                  const zf::S r826 = s827;
                  acc825.add(r826);
                }
                s821 = acc825.done();
                rt.keep(k872, s821);
              }
              const zf::S r820 = s821;
              acc819.add(r820);
            }
            s815 = acc819.done();
            rt.keep(k873, s815);
          }
          const zf::S r814 = s815;
          acc813.add(r814);
        }
        s809 = acc813.done();
        rt.keep(k874, s809);
      }
      const zf::S r808 = s809;
      acc807.add(r808);
    }
    s802 = acc807.done();
  }
  res743 = zf::mat(st, zf::uni(zf::base(s744), zf::base(s802)));
  rt.keep(k742, res743);
  return res743;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k875(-11);
  k875.add(a0);
  k875.add(b0);
  zf::S res876;
  if (rt.look(k875, res876)) return res876;
  const zf::S s878 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p926 = zf::Path::cat(a0, K[2]);
  zf::S s877;
  {
    zf::Acc acc882(st);
    for (zf::Arcs it879(st, s878); it879.next();) {
      rt.tick();
      const zf::Label h880 = it879.label;
      const zf::S t881 = it879.target;
      zf::S s884;
      zf::Key k934(-1295613873);
      k934.add(1572939468);
      k934.add(t881);
      k934.add(p926);
      if (!rt.look(k934, s884)) {
        zf::Acc acc888(st);
        for (zf::Arcs it885(st, t881); it885.next();) {
          rt.tick();
          const zf::Label h886 = it885.label;
          const zf::S t887 = it885.target;
          zf::S s890;
          zf::Key k933(-2085170295);
          k933.add(-2015725211);
          k933.add(t887);
          k933.add(p926);
          if (!rt.look(k933, s890)) {
            zf::Acc acc894(st);
            for (zf::Arcs it891(st, t887); it891.next();) {
              rt.tick();
              const zf::Label h892 = it891.label;
              const zf::S t893 = it891.target;
              zf::S s896;
              zf::Key k932(1787042242);
              k932.add(-238142956);
              k932.add(t893);
              k932.add(p926);
              if (!rt.look(k932, s896)) {
                zf::Acc acc900(st);
                for (zf::Arcs it897(st, t893); it897.next();) {
                  rt.tick();
                  const zf::Label h898 = it897.label;
                  const zf::S t899 = it897.target;
                  zf::S s902;
                  zf::Key k931(798196101);
                  k931.add(-1620655303);
                  k931.add(t899);
                  k931.add(p926);
                  if (!rt.look(k931, s902)) {
                    zf::Acc acc906(st);
                    for (zf::Arcs it903(st, t899); it903.next();) {
                      rt.tick();
                      const zf::Label h904 = it903.label;
                      const zf::S t905 = it903.target;
                      zf::S s908;
                      zf::Key k930(988406979);
                      k930.add(82097076);
                      k930.add(t905);
                      k930.add(p926);
                      if (!rt.look(k930, s908)) {
                        zf::Acc acc912(st);
                        for (zf::Arcs it909(st, t905); it909.next();) {
                          rt.tick();
                          const zf::Label h910 = it909.label;
                          const zf::S t911 = it909.target;
                          zf::S s914;
                          zf::Key k929(387336702);
                          k929.add(1091866341);
                          k929.add(t911);
                          k929.add(p926);
                          if (!rt.look(k929, s914)) {
                            zf::Acc acc918(st);
                            for (zf::Arcs it915(st, t911); it915.next();) {
                              rt.tick();
                              const zf::Label h916 = it915.label;
                              const zf::S t917 = it915.target;
                              zf::S s920;
                              zf::Key k928(47455036);
                              k928.add(-1047184212);
                              k928.add(t917);
                              k928.add(p926);
                              if (!rt.look(k928, s920)) {
                                zf::Acc acc924(st);
                                for (zf::Arcs it921(st, t917); it921.next();) {
                                  rt.tick();
                                  const zf::Label h922 = it921.label;
                                  const zf::S t923 = it921.target;
                                  const zf::S s927 = r16(rt, p926, t923);
                                  const zf::S r925 = s927;
                                  acc924.add(r925);
                                }
                                s920 = acc924.done();
                                rt.keep(k928, s920);
                              }
                              const zf::S r919 = s920;
                              acc918.add(r919);
                            }
                            s914 = acc918.done();
                            rt.keep(k929, s914);
                          }
                          const zf::S r913 = s914;
                          acc912.add(r913);
                        }
                        s908 = acc912.done();
                        rt.keep(k930, s908);
                      }
                      const zf::S r907 = s908;
                      acc906.add(r907);
                    }
                    s902 = acc906.done();
                    rt.keep(k931, s902);
                  }
                  const zf::S r901 = s902;
                  acc900.add(r901);
                }
                s896 = acc900.done();
                rt.keep(k932, s896);
              }
              const zf::S r895 = s896;
              acc894.add(r895);
            }
            s890 = acc894.done();
            rt.keep(k933, s890);
          }
          const zf::S r889 = s890;
          acc888.add(r889);
        }
        s884 = acc888.done();
        rt.keep(k934, s884);
      }
      const zf::S r883 = s884;
      acc882.add(r883);
    }
    s877 = acc882.done();
  }
  const zf::S s936 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s935;
  {
    zf::Acc acc940(st);
    for (zf::Arcs it937(st, s936); it937.next();) {
      rt.tick();
      const zf::Label h938 = it937.label;
      const zf::S t939 = it937.target;
      const zf::Path hp984 = zf::Path::one(h938);
      zf::S s942;
      zf::Key k1007(-1781488437);
      k1007.add(1010522962);
      k1007.add(t939);
      k1007.add(hp984);
      k1007.add(a0);
      if (!rt.look(k1007, s942)) {
        zf::Acc acc946(st);
        for (zf::Arcs it943(st, t939); it943.next();) {
          rt.tick();
          const zf::Label h944 = it943.label;
          const zf::S t945 = it943.target;
          const zf::Path hp985 = zf::Path::one(h944);
          const zf::Path p986 = zf::Path::cat(hp984, hp985);
          zf::S s948;
          zf::Key k1006(-1257716534);
          k1006.add(1962101761);
          k1006.add(t945);
          k1006.add(p986);
          k1006.add(a0);
          if (!rt.look(k1006, s948)) {
            zf::Acc acc952(st);
            for (zf::Arcs it949(st, t945); it949.next();) {
              rt.tick();
              const zf::Label h950 = it949.label;
              const zf::S t951 = it949.target;
              const zf::Path hp987 = zf::Path::one(h950);
              const zf::Path p988 = zf::Path::cat(p986, hp987);
              zf::S s954;
              zf::Key k1005(432812661);
              k1005.add(-1848019581);
              k1005.add(t951);
              k1005.add(p988);
              k1005.add(a0);
              if (!rt.look(k1005, s954)) {
                zf::Acc acc958(st);
                for (zf::Arcs it955(st, t951); it955.next();) {
                  rt.tick();
                  const zf::Label h956 = it955.label;
                  const zf::S t957 = it955.target;
                  const zf::Path hp989 = zf::Path::one(h956);
                  const zf::Path p990 = zf::Path::cat(p988, hp989);
                  zf::S s960;
                  zf::Key k1004(347936876);
                  k1004.add(-1333395871);
                  k1004.add(t957);
                  k1004.add(p990);
                  k1004.add(a0);
                  if (!rt.look(k1004, s960)) {
                    zf::Acc acc964(st);
                    for (zf::Arcs it961(st, t957); it961.next();) {
                      rt.tick();
                      const zf::Label h962 = it961.label;
                      const zf::S t963 = it961.target;
                      const zf::Path hp991 = zf::Path::one(h962);
                      const zf::Path p992 = zf::Path::cat(p990, hp991);
                      zf::S s966;
                      zf::Key k1003(2111024676);
                      k1003.add(1742829365);
                      k1003.add(t963);
                      k1003.add(p992);
                      k1003.add(a0);
                      if (!rt.look(k1003, s966)) {
                        zf::Acc acc970(st);
                        for (zf::Arcs it967(st, t963); it967.next();) {
                          rt.tick();
                          const zf::Label h968 = it967.label;
                          const zf::S t969 = it967.target;
                          const zf::Path hp993 = zf::Path::one(h968);
                          const zf::Path p994 = zf::Path::cat(p992, hp993);
                          zf::S s972;
                          zf::Key k1002(1355657559);
                          k1002.add(-1131368929);
                          k1002.add(t969);
                          k1002.add(p994);
                          k1002.add(a0);
                          if (!rt.look(k1002, s972)) {
                            zf::Acc acc976(st);
                            for (zf::Arcs it973(st, t969); it973.next();) {
                              rt.tick();
                              const zf::Label h974 = it973.label;
                              const zf::S t975 = it973.target;
                              const zf::Path hp995 = zf::Path::one(h974);
                              const zf::Path p996 = zf::Path::cat(p994, hp995);
                              zf::S s978;
                              zf::Key k1001(1651283026);
                              k1001.add(1136937831);
                              k1001.add(t975);
                              k1001.add(p996);
                              k1001.add(a0);
                              if (!rt.look(k1001, s978)) {
                                zf::Acc acc982(st);
                                for (zf::Arcs it979(st, t975); it979.next();) {
                                  rt.tick();
                                  const zf::Label h980 = it979.label;
                                  const zf::S t981 = it979.target;
                                  const zf::Path hp997 = zf::Path::one(h980);
                                  const zf::Path p998 = zf::Path::cat(p996, hp997);
                                  const zf::Path p999 = zf::Path::cat(a0, p998);
                                  const zf::S s1000 = r10(rt, p999, t981);
                                  const zf::S r983 = s1000;
                                  acc982.add(r983);
                                }
                                s978 = acc982.done();
                                rt.keep(k1001, s978);
                              }
                              const zf::S r977 = s978;
                              acc976.add(r977);
                            }
                            s972 = acc976.done();
                            rt.keep(k1002, s972);
                          }
                          const zf::S r971 = s972;
                          acc970.add(r971);
                        }
                        s966 = acc970.done();
                        rt.keep(k1003, s966);
                      }
                      const zf::S r965 = s966;
                      acc964.add(r965);
                    }
                    s960 = acc964.done();
                    rt.keep(k1004, s960);
                  }
                  const zf::S r959 = s960;
                  acc958.add(r959);
                }
                s954 = acc958.done();
                rt.keep(k1005, s954);
              }
              const zf::S r953 = s954;
              acc952.add(r953);
            }
            s948 = acc952.done();
            rt.keep(k1006, s948);
          }
          const zf::S r947 = s948;
          acc946.add(r947);
        }
        s942 = acc946.done();
        rt.keep(k1007, s942);
      }
      const zf::S r941 = s942;
      acc940.add(r941);
    }
    s935 = acc940.done();
  }
  res876 = zf::mat(st, zf::uni(zf::base(s877), zf::base(s935)));
  rt.keep(k875, res876);
  return res876;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1008(-12);
  k1008.add(a0);
  k1008.add(b0);
  zf::S res1009;
  if (rt.look(k1008, res1009)) return res1009;
  const zf::S s1011 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1059 = zf::Path::cat(a0, K[2]);
  zf::S s1010;
  {
    zf::Acc acc1015(st);
    for (zf::Arcs it1012(st, s1011); it1012.next();) {
      rt.tick();
      const zf::Label h1013 = it1012.label;
      const zf::S t1014 = it1012.target;
      zf::S s1017;
      zf::Key k1067(-1558970532);
      k1067.add(785682268);
      k1067.add(t1014);
      k1067.add(p1059);
      if (!rt.look(k1067, s1017)) {
        zf::Acc acc1021(st);
        for (zf::Arcs it1018(st, t1014); it1018.next();) {
          rt.tick();
          const zf::Label h1019 = it1018.label;
          const zf::S t1020 = it1018.target;
          zf::S s1023;
          zf::Key k1066(1969634189);
          k1066.add(7146078);
          k1066.add(t1020);
          k1066.add(p1059);
          if (!rt.look(k1066, s1023)) {
            zf::Acc acc1027(st);
            for (zf::Arcs it1024(st, t1020); it1024.next();) {
              rt.tick();
              const zf::Label h1025 = it1024.label;
              const zf::S t1026 = it1024.target;
              zf::S s1029;
              zf::Key k1065(-528539766);
              k1065.add(863812526);
              k1065.add(t1026);
              k1065.add(p1059);
              if (!rt.look(k1065, s1029)) {
                zf::Acc acc1033(st);
                for (zf::Arcs it1030(st, t1026); it1030.next();) {
                  rt.tick();
                  const zf::Label h1031 = it1030.label;
                  const zf::S t1032 = it1030.target;
                  zf::S s1035;
                  zf::Key k1064(-625894295);
                  k1064.add(34709484);
                  k1064.add(t1032);
                  k1064.add(p1059);
                  if (!rt.look(k1064, s1035)) {
                    zf::Acc acc1039(st);
                    for (zf::Arcs it1036(st, t1032); it1036.next();) {
                      rt.tick();
                      const zf::Label h1037 = it1036.label;
                      const zf::S t1038 = it1036.target;
                      zf::S s1041;
                      zf::Key k1063(-799845079);
                      k1063.add(1867630136);
                      k1063.add(t1038);
                      k1063.add(p1059);
                      if (!rt.look(k1063, s1041)) {
                        zf::Acc acc1045(st);
                        for (zf::Arcs it1042(st, t1038); it1042.next();) {
                          rt.tick();
                          const zf::Label h1043 = it1042.label;
                          const zf::S t1044 = it1042.target;
                          zf::S s1047;
                          zf::Key k1062(-210503858);
                          k1062.add(159998226);
                          k1062.add(t1044);
                          k1062.add(p1059);
                          if (!rt.look(k1062, s1047)) {
                            zf::Acc acc1051(st);
                            for (zf::Arcs it1048(st, t1044); it1048.next();) {
                              rt.tick();
                              const zf::Label h1049 = it1048.label;
                              const zf::S t1050 = it1048.target;
                              zf::S s1053;
                              zf::Key k1061(146752175);
                              k1061.add(1257127098);
                              k1061.add(t1050);
                              k1061.add(p1059);
                              if (!rt.look(k1061, s1053)) {
                                zf::Acc acc1057(st);
                                for (zf::Arcs it1054(st, t1050); it1054.next();) {
                                  rt.tick();
                                  const zf::Label h1055 = it1054.label;
                                  const zf::S t1056 = it1054.target;
                                  const zf::S s1060 = r17(rt, p1059, t1056);
                                  const zf::S r1058 = s1060;
                                  acc1057.add(r1058);
                                }
                                s1053 = acc1057.done();
                                rt.keep(k1061, s1053);
                              }
                              const zf::S r1052 = s1053;
                              acc1051.add(r1052);
                            }
                            s1047 = acc1051.done();
                            rt.keep(k1062, s1047);
                          }
                          const zf::S r1046 = s1047;
                          acc1045.add(r1046);
                        }
                        s1041 = acc1045.done();
                        rt.keep(k1063, s1041);
                      }
                      const zf::S r1040 = s1041;
                      acc1039.add(r1040);
                    }
                    s1035 = acc1039.done();
                    rt.keep(k1064, s1035);
                  }
                  const zf::S r1034 = s1035;
                  acc1033.add(r1034);
                }
                s1029 = acc1033.done();
                rt.keep(k1065, s1029);
              }
              const zf::S r1028 = s1029;
              acc1027.add(r1028);
            }
            s1023 = acc1027.done();
            rt.keep(k1066, s1023);
          }
          const zf::S r1022 = s1023;
          acc1021.add(r1022);
        }
        s1017 = acc1021.done();
        rt.keep(k1067, s1017);
      }
      const zf::S r1016 = s1017;
      acc1015.add(r1016);
    }
    s1010 = acc1015.done();
  }
  const zf::S s1069 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1068;
  {
    zf::Acc acc1073(st);
    for (zf::Arcs it1070(st, s1069); it1070.next();) {
      rt.tick();
      const zf::Label h1071 = it1070.label;
      const zf::S t1072 = it1070.target;
      const zf::Path hp1117 = zf::Path::one(h1071);
      zf::S s1075;
      zf::Key k1140(-1560351385);
      k1140.add(1478487487);
      k1140.add(t1072);
      k1140.add(hp1117);
      k1140.add(a0);
      if (!rt.look(k1140, s1075)) {
        zf::Acc acc1079(st);
        for (zf::Arcs it1076(st, t1072); it1076.next();) {
          rt.tick();
          const zf::Label h1077 = it1076.label;
          const zf::S t1078 = it1076.target;
          const zf::Path hp1118 = zf::Path::one(h1077);
          const zf::Path p1119 = zf::Path::cat(hp1117, hp1118);
          zf::S s1081;
          zf::Key k1139(-436246161);
          k1139.add(-656703785);
          k1139.add(t1078);
          k1139.add(p1119);
          k1139.add(a0);
          if (!rt.look(k1139, s1081)) {
            zf::Acc acc1085(st);
            for (zf::Arcs it1082(st, t1078); it1082.next();) {
              rt.tick();
              const zf::Label h1083 = it1082.label;
              const zf::S t1084 = it1082.target;
              const zf::Path hp1120 = zf::Path::one(h1083);
              const zf::Path p1121 = zf::Path::cat(p1119, hp1120);
              zf::S s1087;
              zf::Key k1138(1863002487);
              k1138.add(551718303);
              k1138.add(t1084);
              k1138.add(p1121);
              k1138.add(a0);
              if (!rt.look(k1138, s1087)) {
                zf::Acc acc1091(st);
                for (zf::Arcs it1088(st, t1084); it1088.next();) {
                  rt.tick();
                  const zf::Label h1089 = it1088.label;
                  const zf::S t1090 = it1088.target;
                  const zf::Path hp1122 = zf::Path::one(h1089);
                  const zf::Path p1123 = zf::Path::cat(p1121, hp1122);
                  zf::S s1093;
                  zf::Key k1137(-1427717986);
                  k1137.add(-162492299);
                  k1137.add(t1090);
                  k1137.add(p1123);
                  k1137.add(a0);
                  if (!rt.look(k1137, s1093)) {
                    zf::Acc acc1097(st);
                    for (zf::Arcs it1094(st, t1090); it1094.next();) {
                      rt.tick();
                      const zf::Label h1095 = it1094.label;
                      const zf::S t1096 = it1094.target;
                      const zf::Path hp1124 = zf::Path::one(h1095);
                      const zf::Path p1125 = zf::Path::cat(p1123, hp1124);
                      zf::S s1099;
                      zf::Key k1136(-465857651);
                      k1136.add(-680349263);
                      k1136.add(t1096);
                      k1136.add(p1125);
                      k1136.add(a0);
                      if (!rt.look(k1136, s1099)) {
                        zf::Acc acc1103(st);
                        for (zf::Arcs it1100(st, t1096); it1100.next();) {
                          rt.tick();
                          const zf::Label h1101 = it1100.label;
                          const zf::S t1102 = it1100.target;
                          const zf::Path hp1126 = zf::Path::one(h1101);
                          const zf::Path p1127 = zf::Path::cat(p1125, hp1126);
                          zf::S s1105;
                          zf::Key k1135(627981531);
                          k1135.add(147264007);
                          k1135.add(t1102);
                          k1135.add(p1127);
                          k1135.add(a0);
                          if (!rt.look(k1135, s1105)) {
                            zf::Acc acc1109(st);
                            for (zf::Arcs it1106(st, t1102); it1106.next();) {
                              rt.tick();
                              const zf::Label h1107 = it1106.label;
                              const zf::S t1108 = it1106.target;
                              const zf::Path hp1128 = zf::Path::one(h1107);
                              const zf::Path p1129 = zf::Path::cat(p1127, hp1128);
                              zf::S s1111;
                              zf::Key k1134(-775738242);
                              k1134.add(833394131);
                              k1134.add(t1108);
                              k1134.add(p1129);
                              k1134.add(a0);
                              if (!rt.look(k1134, s1111)) {
                                zf::Acc acc1115(st);
                                for (zf::Arcs it1112(st, t1108); it1112.next();) {
                                  rt.tick();
                                  const zf::Label h1113 = it1112.label;
                                  const zf::S t1114 = it1112.target;
                                  const zf::Path hp1130 = zf::Path::one(h1113);
                                  const zf::Path p1131 = zf::Path::cat(p1129, hp1130);
                                  const zf::Path p1132 = zf::Path::cat(a0, p1131);
                                  const zf::S s1133 = r11(rt, p1132, t1114);
                                  const zf::S r1116 = s1133;
                                  acc1115.add(r1116);
                                }
                                s1111 = acc1115.done();
                                rt.keep(k1134, s1111);
                              }
                              const zf::S r1110 = s1111;
                              acc1109.add(r1110);
                            }
                            s1105 = acc1109.done();
                            rt.keep(k1135, s1105);
                          }
                          const zf::S r1104 = s1105;
                          acc1103.add(r1104);
                        }
                        s1099 = acc1103.done();
                        rt.keep(k1136, s1099);
                      }
                      const zf::S r1098 = s1099;
                      acc1097.add(r1098);
                    }
                    s1093 = acc1097.done();
                    rt.keep(k1137, s1093);
                  }
                  const zf::S r1092 = s1093;
                  acc1091.add(r1092);
                }
                s1087 = acc1091.done();
                rt.keep(k1138, s1087);
              }
              const zf::S r1086 = s1087;
              acc1085.add(r1086);
            }
            s1081 = acc1085.done();
            rt.keep(k1139, s1081);
          }
          const zf::S r1080 = s1081;
          acc1079.add(r1080);
        }
        s1075 = acc1079.done();
        rt.keep(k1140, s1075);
      }
      const zf::S r1074 = s1075;
      acc1073.add(r1074);
    }
    s1068 = acc1073.done();
  }
  res1009 = zf::mat(st, zf::uni(zf::base(s1010), zf::base(s1068)));
  rt.keep(k1008, res1009);
  return res1009;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1141(-13);
  k1141.add(a0);
  k1141.add(b0);
  zf::S res1142;
  if (rt.look(k1141, res1142)) return res1142;
  const zf::S s1144 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1192 = zf::Path::cat(a0, K[2]);
  zf::S s1143;
  {
    zf::Acc acc1148(st);
    for (zf::Arcs it1145(st, s1144); it1145.next();) {
      rt.tick();
      const zf::Label h1146 = it1145.label;
      const zf::S t1147 = it1145.target;
      zf::S s1150;
      zf::Key k1200(853960023);
      k1200.add(-921242925);
      k1200.add(t1147);
      k1200.add(p1192);
      if (!rt.look(k1200, s1150)) {
        zf::Acc acc1154(st);
        for (zf::Arcs it1151(st, t1147); it1151.next();) {
          rt.tick();
          const zf::Label h1152 = it1151.label;
          const zf::S t1153 = it1151.target;
          zf::S s1156;
          zf::Key k1199(-1721988239);
          k1199.add(394738389);
          k1199.add(t1153);
          k1199.add(p1192);
          if (!rt.look(k1199, s1156)) {
            zf::Acc acc1160(st);
            for (zf::Arcs it1157(st, t1153); it1157.next();) {
              rt.tick();
              const zf::Label h1158 = it1157.label;
              const zf::S t1159 = it1157.target;
              zf::S s1162;
              zf::Key k1198(352380601);
              k1198.add(-1207316187);
              k1198.add(t1159);
              k1198.add(p1192);
              if (!rt.look(k1198, s1162)) {
                zf::Acc acc1166(st);
                for (zf::Arcs it1163(st, t1159); it1163.next();) {
                  rt.tick();
                  const zf::Label h1164 = it1163.label;
                  const zf::S t1165 = it1163.target;
                  zf::S s1168;
                  zf::Key k1197(1560536335);
                  k1197.add(1481110115);
                  k1197.add(t1165);
                  k1197.add(p1192);
                  if (!rt.look(k1197, s1168)) {
                    zf::Acc acc1172(st);
                    for (zf::Arcs it1169(st, t1165); it1169.next();) {
                      rt.tick();
                      const zf::Label h1170 = it1169.label;
                      const zf::S t1171 = it1169.target;
                      zf::S s1174;
                      zf::Key k1196(-633538591);
                      k1196.add(-729223761);
                      k1196.add(t1171);
                      k1196.add(p1192);
                      if (!rt.look(k1196, s1174)) {
                        zf::Acc acc1178(st);
                        for (zf::Arcs it1175(st, t1171); it1175.next();) {
                          rt.tick();
                          const zf::Label h1176 = it1175.label;
                          const zf::S t1177 = it1175.target;
                          zf::S s1180;
                          zf::Key k1195(1055948742);
                          k1195.add(1075991721);
                          k1195.add(t1177);
                          k1195.add(p1192);
                          if (!rt.look(k1195, s1180)) {
                            zf::Acc acc1184(st);
                            for (zf::Arcs it1181(st, t1177); it1181.next();) {
                              rt.tick();
                              const zf::Label h1182 = it1181.label;
                              const zf::S t1183 = it1181.target;
                              zf::S s1186;
                              zf::Key k1194(-631153000);
                              k1194.add(1543277425);
                              k1194.add(t1183);
                              k1194.add(p1192);
                              if (!rt.look(k1194, s1186)) {
                                zf::Acc acc1190(st);
                                for (zf::Arcs it1187(st, t1183); it1187.next();) {
                                  rt.tick();
                                  const zf::Label h1188 = it1187.label;
                                  const zf::S t1189 = it1187.target;
                                  const zf::S s1193 = r18(rt, p1192, t1189);
                                  const zf::S r1191 = s1193;
                                  acc1190.add(r1191);
                                }
                                s1186 = acc1190.done();
                                rt.keep(k1194, s1186);
                              }
                              const zf::S r1185 = s1186;
                              acc1184.add(r1185);
                            }
                            s1180 = acc1184.done();
                            rt.keep(k1195, s1180);
                          }
                          const zf::S r1179 = s1180;
                          acc1178.add(r1179);
                        }
                        s1174 = acc1178.done();
                        rt.keep(k1196, s1174);
                      }
                      const zf::S r1173 = s1174;
                      acc1172.add(r1173);
                    }
                    s1168 = acc1172.done();
                    rt.keep(k1197, s1168);
                  }
                  const zf::S r1167 = s1168;
                  acc1166.add(r1167);
                }
                s1162 = acc1166.done();
                rt.keep(k1198, s1162);
              }
              const zf::S r1161 = s1162;
              acc1160.add(r1161);
            }
            s1156 = acc1160.done();
            rt.keep(k1199, s1156);
          }
          const zf::S r1155 = s1156;
          acc1154.add(r1155);
        }
        s1150 = acc1154.done();
        rt.keep(k1200, s1150);
      }
      const zf::S r1149 = s1150;
      acc1148.add(r1149);
    }
    s1143 = acc1148.done();
  }
  const zf::S s1202 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1201;
  {
    zf::Acc acc1206(st);
    for (zf::Arcs it1203(st, s1202); it1203.next();) {
      rt.tick();
      const zf::Label h1204 = it1203.label;
      const zf::S t1205 = it1203.target;
      const zf::Path hp1250 = zf::Path::one(h1204);
      zf::S s1208;
      zf::Key k1273(-1949550684);
      k1273.add(-1588749501);
      k1273.add(t1205);
      k1273.add(hp1250);
      k1273.add(a0);
      if (!rt.look(k1273, s1208)) {
        zf::Acc acc1212(st);
        for (zf::Arcs it1209(st, t1205); it1209.next();) {
          rt.tick();
          const zf::Label h1210 = it1209.label;
          const zf::S t1211 = it1209.target;
          const zf::Path hp1251 = zf::Path::one(h1210);
          const zf::Path p1252 = zf::Path::cat(hp1250, hp1251);
          zf::S s1214;
          zf::Key k1272(-901753290);
          k1272.add(2146105839);
          k1272.add(t1211);
          k1272.add(p1252);
          k1272.add(a0);
          if (!rt.look(k1272, s1214)) {
            zf::Acc acc1218(st);
            for (zf::Arcs it1215(st, t1211); it1215.next();) {
              rt.tick();
              const zf::Label h1216 = it1215.label;
              const zf::S t1217 = it1215.target;
              const zf::Path hp1253 = zf::Path::one(h1216);
              const zf::Path p1254 = zf::Path::cat(p1252, hp1253);
              zf::S s1220;
              zf::Key k1271(-762562466);
              k1271.add(1808455475);
              k1271.add(t1217);
              k1271.add(p1254);
              k1271.add(a0);
              if (!rt.look(k1271, s1220)) {
                zf::Acc acc1224(st);
                for (zf::Arcs it1221(st, t1217); it1221.next();) {
                  rt.tick();
                  const zf::Label h1222 = it1221.label;
                  const zf::S t1223 = it1221.target;
                  const zf::Path hp1255 = zf::Path::one(h1222);
                  const zf::Path p1256 = zf::Path::cat(p1254, hp1255);
                  zf::S s1226;
                  zf::Key k1270(2080138662);
                  k1270.add(-1558287683);
                  k1270.add(t1223);
                  k1270.add(p1256);
                  k1270.add(a0);
                  if (!rt.look(k1270, s1226)) {
                    zf::Acc acc1230(st);
                    for (zf::Arcs it1227(st, t1223); it1227.next();) {
                      rt.tick();
                      const zf::Label h1228 = it1227.label;
                      const zf::S t1229 = it1227.target;
                      const zf::Path hp1257 = zf::Path::one(h1228);
                      const zf::Path p1258 = zf::Path::cat(p1256, hp1257);
                      zf::S s1232;
                      zf::Key k1269(-744038335);
                      k1269.add(-1623306046);
                      k1269.add(t1229);
                      k1269.add(p1258);
                      k1269.add(a0);
                      if (!rt.look(k1269, s1232)) {
                        zf::Acc acc1236(st);
                        for (zf::Arcs it1233(st, t1229); it1233.next();) {
                          rt.tick();
                          const zf::Label h1234 = it1233.label;
                          const zf::S t1235 = it1233.target;
                          const zf::Path hp1259 = zf::Path::one(h1234);
                          const zf::Path p1260 = zf::Path::cat(p1258, hp1259);
                          zf::S s1238;
                          zf::Key k1268(1665987975);
                          k1268.add(552391919);
                          k1268.add(t1235);
                          k1268.add(p1260);
                          k1268.add(a0);
                          if (!rt.look(k1268, s1238)) {
                            zf::Acc acc1242(st);
                            for (zf::Arcs it1239(st, t1235); it1239.next();) {
                              rt.tick();
                              const zf::Label h1240 = it1239.label;
                              const zf::S t1241 = it1239.target;
                              const zf::Path hp1261 = zf::Path::one(h1240);
                              const zf::Path p1262 = zf::Path::cat(p1260, hp1261);
                              zf::S s1244;
                              zf::Key k1267(879365540);
                              k1267.add(636490768);
                              k1267.add(t1241);
                              k1267.add(p1262);
                              k1267.add(a0);
                              if (!rt.look(k1267, s1244)) {
                                zf::Acc acc1248(st);
                                for (zf::Arcs it1245(st, t1241); it1245.next();) {
                                  rt.tick();
                                  const zf::Label h1246 = it1245.label;
                                  const zf::S t1247 = it1245.target;
                                  const zf::Path hp1263 = zf::Path::one(h1246);
                                  const zf::Path p1264 = zf::Path::cat(p1262, hp1263);
                                  const zf::Path p1265 = zf::Path::cat(a0, p1264);
                                  const zf::S s1266 = r12(rt, p1265, t1247);
                                  const zf::S r1249 = s1266;
                                  acc1248.add(r1249);
                                }
                                s1244 = acc1248.done();
                                rt.keep(k1267, s1244);
                              }
                              const zf::S r1243 = s1244;
                              acc1242.add(r1243);
                            }
                            s1238 = acc1242.done();
                            rt.keep(k1268, s1238);
                          }
                          const zf::S r1237 = s1238;
                          acc1236.add(r1237);
                        }
                        s1232 = acc1236.done();
                        rt.keep(k1269, s1232);
                      }
                      const zf::S r1231 = s1232;
                      acc1230.add(r1231);
                    }
                    s1226 = acc1230.done();
                    rt.keep(k1270, s1226);
                  }
                  const zf::S r1225 = s1226;
                  acc1224.add(r1225);
                }
                s1220 = acc1224.done();
                rt.keep(k1271, s1220);
              }
              const zf::S r1219 = s1220;
              acc1218.add(r1219);
            }
            s1214 = acc1218.done();
            rt.keep(k1272, s1214);
          }
          const zf::S r1213 = s1214;
          acc1212.add(r1213);
        }
        s1208 = acc1212.done();
        rt.keep(k1273, s1208);
      }
      const zf::S r1207 = s1208;
      acc1206.add(r1207);
    }
    s1201 = acc1206.done();
  }
  res1142 = zf::mat(st, zf::uni(zf::base(s1143), zf::base(s1201)));
  rt.keep(k1141, res1142);
  return res1142;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1274(-14);
  k1274.add(a0);
  k1274.add(a1);
  k1274.add(b0);
  zf::S res1275;
  if (rt.look(k1274, res1275)) return res1275;
  const zf::S s1277 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1325 = zf::Path::cat(a0, K[2]);
  zf::S s1276;
  {
    zf::Acc acc1281(st);
    for (zf::Arcs it1278(st, s1277); it1278.next();) {
      rt.tick();
      const zf::Label h1279 = it1278.label;
      const zf::S t1280 = it1278.target;
      zf::S s1283;
      zf::Key k1333(-342236964);
      k1333.add(74702410);
      k1333.add(t1280);
      k1333.add(p1325);
      k1333.add(a1);
      if (!rt.look(k1333, s1283)) {
        zf::Acc acc1287(st);
        for (zf::Arcs it1284(st, t1280); it1284.next();) {
          rt.tick();
          const zf::Label h1285 = it1284.label;
          const zf::S t1286 = it1284.target;
          zf::S s1289;
          zf::Key k1332(-58615235);
          k1332.add(-1830741735);
          k1332.add(t1286);
          k1332.add(p1325);
          k1332.add(a1);
          if (!rt.look(k1332, s1289)) {
            zf::Acc acc1293(st);
            for (zf::Arcs it1290(st, t1286); it1290.next();) {
              rt.tick();
              const zf::Label h1291 = it1290.label;
              const zf::S t1292 = it1290.target;
              zf::S s1295;
              zf::Key k1331(-481234965);
              k1331.add(-717769410);
              k1331.add(t1292);
              k1331.add(p1325);
              k1331.add(a1);
              if (!rt.look(k1331, s1295)) {
                zf::Acc acc1299(st);
                for (zf::Arcs it1296(st, t1292); it1296.next();) {
                  rt.tick();
                  const zf::Label h1297 = it1296.label;
                  const zf::S t1298 = it1296.target;
                  zf::S s1301;
                  zf::Key k1330(1940004369);
                  k1330.add(-2029102183);
                  k1330.add(t1298);
                  k1330.add(p1325);
                  k1330.add(a1);
                  if (!rt.look(k1330, s1301)) {
                    zf::Acc acc1305(st);
                    for (zf::Arcs it1302(st, t1298); it1302.next();) {
                      rt.tick();
                      const zf::Label h1303 = it1302.label;
                      const zf::S t1304 = it1302.target;
                      zf::S s1307;
                      zf::Key k1329(-369004344);
                      k1329.add(-1485323894);
                      k1329.add(t1304);
                      k1329.add(p1325);
                      k1329.add(a1);
                      if (!rt.look(k1329, s1307)) {
                        zf::Acc acc1311(st);
                        for (zf::Arcs it1308(st, t1304); it1308.next();) {
                          rt.tick();
                          const zf::Label h1309 = it1308.label;
                          const zf::S t1310 = it1308.target;
                          zf::S s1313;
                          zf::Key k1328(560849636);
                          k1328.add(1372334321);
                          k1328.add(t1310);
                          k1328.add(p1325);
                          k1328.add(a1);
                          if (!rt.look(k1328, s1313)) {
                            zf::Acc acc1317(st);
                            for (zf::Arcs it1314(st, t1310); it1314.next();) {
                              rt.tick();
                              const zf::Label h1315 = it1314.label;
                              const zf::S t1316 = it1314.target;
                              zf::S s1319;
                              zf::Key k1327(-517165071);
                              k1327.add(265535534);
                              k1327.add(t1316);
                              k1327.add(p1325);
                              k1327.add(a1);
                              if (!rt.look(k1327, s1319)) {
                                zf::Acc acc1323(st);
                                for (zf::Arcs it1320(st, t1316); it1320.next();) {
                                  rt.tick();
                                  const zf::Label h1321 = it1320.label;
                                  const zf::S t1322 = it1320.target;
                                  const zf::S s1326 = r19(rt, p1325, a1, t1322);
                                  const zf::S r1324 = s1326;
                                  acc1323.add(r1324);
                                }
                                s1319 = acc1323.done();
                                rt.keep(k1327, s1319);
                              }
                              const zf::S r1318 = s1319;
                              acc1317.add(r1318);
                            }
                            s1313 = acc1317.done();
                            rt.keep(k1328, s1313);
                          }
                          const zf::S r1312 = s1313;
                          acc1311.add(r1312);
                        }
                        s1307 = acc1311.done();
                        rt.keep(k1329, s1307);
                      }
                      const zf::S r1306 = s1307;
                      acc1305.add(r1306);
                    }
                    s1301 = acc1305.done();
                    rt.keep(k1330, s1301);
                  }
                  const zf::S r1300 = s1301;
                  acc1299.add(r1300);
                }
                s1295 = acc1299.done();
                rt.keep(k1331, s1295);
              }
              const zf::S r1294 = s1295;
              acc1293.add(r1294);
            }
            s1289 = acc1293.done();
            rt.keep(k1332, s1289);
          }
          const zf::S r1288 = s1289;
          acc1287.add(r1288);
        }
        s1283 = acc1287.done();
        rt.keep(k1333, s1283);
      }
      const zf::S r1282 = s1283;
      acc1281.add(r1282);
    }
    s1276 = acc1281.done();
  }
  const zf::S s1335 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1334;
  {
    zf::Acc acc1339(st);
    for (zf::Arcs it1336(st, s1335); it1336.next();) {
      rt.tick();
      const zf::Label h1337 = it1336.label;
      const zf::S t1338 = it1336.target;
      const zf::Path hp1383 = zf::Path::one(h1337);
      zf::S s1341;
      zf::Key k1406(-457765520);
      k1406.add(1698750839);
      k1406.add(t1338);
      k1406.add(hp1383);
      k1406.add(a0);
      k1406.add(a1);
      if (!rt.look(k1406, s1341)) {
        zf::Acc acc1345(st);
        for (zf::Arcs it1342(st, t1338); it1342.next();) {
          rt.tick();
          const zf::Label h1343 = it1342.label;
          const zf::S t1344 = it1342.target;
          const zf::Path hp1384 = zf::Path::one(h1343);
          const zf::Path p1385 = zf::Path::cat(hp1383, hp1384);
          zf::S s1347;
          zf::Key k1405(1902676828);
          k1405.add(-718884130);
          k1405.add(t1344);
          k1405.add(p1385);
          k1405.add(a0);
          k1405.add(a1);
          if (!rt.look(k1405, s1347)) {
            zf::Acc acc1351(st);
            for (zf::Arcs it1348(st, t1344); it1348.next();) {
              rt.tick();
              const zf::Label h1349 = it1348.label;
              const zf::S t1350 = it1348.target;
              const zf::Path hp1386 = zf::Path::one(h1349);
              const zf::Path p1387 = zf::Path::cat(p1385, hp1386);
              zf::S s1353;
              zf::Key k1404(1601933594);
              k1404.add(1591352547);
              k1404.add(t1350);
              k1404.add(p1387);
              k1404.add(a0);
              k1404.add(a1);
              if (!rt.look(k1404, s1353)) {
                zf::Acc acc1357(st);
                for (zf::Arcs it1354(st, t1350); it1354.next();) {
                  rt.tick();
                  const zf::Label h1355 = it1354.label;
                  const zf::S t1356 = it1354.target;
                  const zf::Path hp1388 = zf::Path::one(h1355);
                  const zf::Path p1389 = zf::Path::cat(p1387, hp1388);
                  zf::S s1359;
                  zf::Key k1403(-354217589);
                  k1403.add(770178128);
                  k1403.add(t1356);
                  k1403.add(p1389);
                  k1403.add(a0);
                  k1403.add(a1);
                  if (!rt.look(k1403, s1359)) {
                    zf::Acc acc1363(st);
                    for (zf::Arcs it1360(st, t1356); it1360.next();) {
                      rt.tick();
                      const zf::Label h1361 = it1360.label;
                      const zf::S t1362 = it1360.target;
                      const zf::Path hp1390 = zf::Path::one(h1361);
                      const zf::Path p1391 = zf::Path::cat(p1389, hp1390);
                      zf::S s1365;
                      zf::Key k1402(-1452038244);
                      k1402.add(1684979910);
                      k1402.add(t1362);
                      k1402.add(p1391);
                      k1402.add(a0);
                      k1402.add(a1);
                      if (!rt.look(k1402, s1365)) {
                        zf::Acc acc1369(st);
                        for (zf::Arcs it1366(st, t1362); it1366.next();) {
                          rt.tick();
                          const zf::Label h1367 = it1366.label;
                          const zf::S t1368 = it1366.target;
                          const zf::Path hp1392 = zf::Path::one(h1367);
                          const zf::Path p1393 = zf::Path::cat(p1391, hp1392);
                          zf::S s1371;
                          zf::Key k1401(1715855012);
                          k1401.add(-2117458842);
                          k1401.add(t1368);
                          k1401.add(p1393);
                          k1401.add(a0);
                          k1401.add(a1);
                          if (!rt.look(k1401, s1371)) {
                            zf::Acc acc1375(st);
                            for (zf::Arcs it1372(st, t1368); it1372.next();) {
                              rt.tick();
                              const zf::Label h1373 = it1372.label;
                              const zf::S t1374 = it1372.target;
                              const zf::Path hp1394 = zf::Path::one(h1373);
                              const zf::Path p1395 = zf::Path::cat(p1393, hp1394);
                              zf::S s1377;
                              zf::Key k1400(-461667306);
                              k1400.add(-1427861184);
                              k1400.add(t1374);
                              k1400.add(p1395);
                              k1400.add(a0);
                              k1400.add(a1);
                              if (!rt.look(k1400, s1377)) {
                                zf::Acc acc1381(st);
                                for (zf::Arcs it1378(st, t1374); it1378.next();) {
                                  rt.tick();
                                  const zf::Label h1379 = it1378.label;
                                  const zf::S t1380 = it1378.target;
                                  const zf::Path hp1396 = zf::Path::one(h1379);
                                  const zf::Path p1397 = zf::Path::cat(p1395, hp1396);
                                  const zf::Path p1398 = zf::Path::cat(a0, p1397);
                                  const zf::S s1399 = r13(rt, p1398, a1, t1380);
                                  const zf::S r1382 = s1399;
                                  acc1381.add(r1382);
                                }
                                s1377 = acc1381.done();
                                rt.keep(k1400, s1377);
                              }
                              const zf::S r1376 = s1377;
                              acc1375.add(r1376);
                            }
                            s1371 = acc1375.done();
                            rt.keep(k1401, s1371);
                          }
                          const zf::S r1370 = s1371;
                          acc1369.add(r1370);
                        }
                        s1365 = acc1369.done();
                        rt.keep(k1402, s1365);
                      }
                      const zf::S r1364 = s1365;
                      acc1363.add(r1364);
                    }
                    s1359 = acc1363.done();
                    rt.keep(k1403, s1359);
                  }
                  const zf::S r1358 = s1359;
                  acc1357.add(r1358);
                }
                s1353 = acc1357.done();
                rt.keep(k1404, s1353);
              }
              const zf::S r1352 = s1353;
              acc1351.add(r1352);
            }
            s1347 = acc1351.done();
            rt.keep(k1405, s1347);
          }
          const zf::S r1346 = s1347;
          acc1345.add(r1346);
        }
        s1341 = acc1345.done();
        rt.keep(k1406, s1341);
      }
      const zf::S r1340 = s1341;
      acc1339.add(r1340);
    }
    s1334 = acc1339.done();
  }
  res1275 = zf::mat(st, zf::uni(zf::base(s1276), zf::base(s1334)));
  rt.keep(k1274, res1275);
  return res1275;
}
static zf::S r14(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1407(-15);
  k1407.add(a0);
  k1407.add(a1);
  k1407.add(b0);
  zf::S res1408;
  if (rt.look(k1407, res1408)) return res1408;
  const zf::S s1410 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1417 = zf::Path::cat(a0, K[2]);
  zf::S s1409;
  {
    zf::Acc acc1414(st);
    for (zf::Arcs it1411(st, s1410); it1411.next();) {
      rt.tick();
      const zf::Label h1412 = it1411.label;
      const zf::S t1413 = it1411.target;
      zf::Key k1416(105952290);
      k1416.add(-1129809546);
      k1416.add(h1412);
      k1416.add(t1413);
      k1416.add(p1417);
      k1416.add(a1);
      zf::S r1415;
      if (!rt.look(k1416, r1415)) {
        zf::S s1418;
        zf::Key k1474(382559709);
        k1474.add(575473086);
        k1474.add(t1413);
        k1474.add(p1417);
        k1474.add(a1);
        if (!rt.look(k1474, s1418)) {
          zf::Acc acc1422(st);
          for (zf::Arcs it1419(st, t1413); it1419.next();) {
            rt.tick();
            const zf::Label h1420 = it1419.label;
            const zf::S t1421 = it1419.target;
            zf::Key k1424(382559709);
            k1424.add(-575473087);
            k1424.add(h1420);
            k1424.add(t1421);
            k1424.add(p1417);
            k1424.add(a1);
            zf::S r1423;
            if (!rt.look(k1424, r1423)) {
              zf::S s1425;
              zf::Key k1473(1007896271);
              k1473.add(1601737445);
              k1473.add(t1421);
              k1473.add(p1417);
              k1473.add(a1);
              if (!rt.look(k1473, s1425)) {
                zf::Acc acc1429(st);
                for (zf::Arcs it1426(st, t1421); it1426.next();) {
                  rt.tick();
                  const zf::Label h1427 = it1426.label;
                  const zf::S t1428 = it1426.target;
                  zf::Key k1431(1007896271);
                  k1431.add(-1601737446);
                  k1431.add(h1427);
                  k1431.add(t1428);
                  k1431.add(p1417);
                  k1431.add(a1);
                  zf::S r1430;
                  if (!rt.look(k1431, r1430)) {
                    zf::S s1432;
                    zf::Key k1472(-521289493);
                    k1472.add(-1584938334);
                    k1472.add(t1428);
                    k1472.add(p1417);
                    k1472.add(a1);
                    if (!rt.look(k1472, s1432)) {
                      zf::Acc acc1436(st);
                      for (zf::Arcs it1433(st, t1428); it1433.next();) {
                        rt.tick();
                        const zf::Label h1434 = it1433.label;
                        const zf::S t1435 = it1433.target;
                        zf::Key k1438(-521289493);
                        k1438.add(1584938333);
                        k1438.add(h1434);
                        k1438.add(t1435);
                        k1438.add(p1417);
                        k1438.add(a1);
                        zf::S r1437;
                        if (!rt.look(k1438, r1437)) {
                          zf::S s1439;
                          zf::Key k1471(-203580210);
                          k1471.add(-479292459);
                          k1471.add(t1435);
                          k1471.add(p1417);
                          k1471.add(a1);
                          if (!rt.look(k1471, s1439)) {
                            zf::Acc acc1443(st);
                            for (zf::Arcs it1440(st, t1435); it1440.next();) {
                              rt.tick();
                              const zf::Label h1441 = it1440.label;
                              const zf::S t1442 = it1440.target;
                              zf::Key k1445(-203580210);
                              k1445.add(479292458);
                              k1445.add(h1441);
                              k1445.add(t1442);
                              k1445.add(p1417);
                              k1445.add(a1);
                              zf::S r1444;
                              if (!rt.look(k1445, r1444)) {
                                zf::S s1446;
                                zf::Key k1470(-729484373);
                                k1470.add(1871143390);
                                k1470.add(t1442);
                                k1470.add(p1417);
                                k1470.add(a1);
                                if (!rt.look(k1470, s1446)) {
                                  zf::Acc acc1450(st);
                                  for (zf::Arcs it1447(st, t1442); it1447.next();) {
                                    rt.tick();
                                    const zf::Label h1448 = it1447.label;
                                    const zf::S t1449 = it1447.target;
                                    zf::Key k1452(-729484373);
                                    k1452.add(-1871143391);
                                    k1452.add(h1448);
                                    k1452.add(t1449);
                                    k1452.add(p1417);
                                    k1452.add(a1);
                                    zf::S r1451;
                                    if (!rt.look(k1452, r1451)) {
                                      zf::S s1453;
                                      zf::Key k1469(1363935779);
                                      k1469.add(-459302308);
                                      k1469.add(t1449);
                                      k1469.add(p1417);
                                      k1469.add(a1);
                                      if (!rt.look(k1469, s1453)) {
                                        zf::Acc acc1457(st);
                                        for (zf::Arcs it1454(st, t1449); it1454.next();) {
                                          rt.tick();
                                          const zf::Label h1455 = it1454.label;
                                          const zf::S t1456 = it1454.target;
                                          zf::Key k1459(1363935779);
                                          k1459.add(459302307);
                                          k1459.add(h1455);
                                          k1459.add(t1456);
                                          k1459.add(p1417);
                                          k1459.add(a1);
                                          zf::S r1458;
                                          if (!rt.look(k1459, r1458)) {
                                            zf::S s1460;
                                            zf::Key k1468(420445858);
                                            k1468.add(-1365660040);
                                            k1468.add(t1456);
                                            k1468.add(p1417);
                                            k1468.add(a1);
                                            if (!rt.look(k1468, s1460)) {
                                              zf::Acc acc1464(st);
                                              for (zf::Arcs it1461(st, t1456); it1461.next();) {
                                                rt.tick();
                                                const zf::Label h1462 = it1461.label;
                                                const zf::S t1463 = it1461.target;
                                                zf::Key k1466(420445858);
                                                k1466.add(1365660039);
                                                k1466.add(h1462);
                                                k1466.add(t1463);
                                                k1466.add(p1417);
                                                k1466.add(a1);
                                                zf::S r1465;
                                                if (!rt.look(k1466, r1465)) {
                                                const zf::S s1467 = r20(rt, p1417, a1, t1463);
                                                  r1465 = s1467;
                                                  rt.keep(k1466, r1465);
                                                }
                                                acc1464.add(r1465);
                                              }
                                              s1460 = acc1464.done();
                                              rt.keep(k1468, s1460);
                                            }
                                            r1458 = s1460;
                                            rt.keep(k1459, r1458);
                                          }
                                          acc1457.add(r1458);
                                        }
                                        s1453 = acc1457.done();
                                        rt.keep(k1469, s1453);
                                      }
                                      r1451 = s1453;
                                      rt.keep(k1452, r1451);
                                    }
                                    acc1450.add(r1451);
                                  }
                                  s1446 = acc1450.done();
                                  rt.keep(k1470, s1446);
                                }
                                r1444 = s1446;
                                rt.keep(k1445, r1444);
                              }
                              acc1443.add(r1444);
                            }
                            s1439 = acc1443.done();
                            rt.keep(k1471, s1439);
                          }
                          r1437 = s1439;
                          rt.keep(k1438, r1437);
                        }
                        acc1436.add(r1437);
                      }
                      s1432 = acc1436.done();
                      rt.keep(k1472, s1432);
                    }
                    r1430 = s1432;
                    rt.keep(k1431, r1430);
                  }
                  acc1429.add(r1430);
                }
                s1425 = acc1429.done();
                rt.keep(k1473, s1425);
              }
              r1423 = s1425;
              rt.keep(k1424, r1423);
            }
            acc1422.add(r1423);
          }
          s1418 = acc1422.done();
          rt.keep(k1474, s1418);
        }
        r1415 = s1418;
        rt.keep(k1416, r1415);
      }
      acc1414.add(r1415);
    }
    s1409 = acc1414.done();
  }
  const zf::S s1476 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1475;
  {
    zf::Acc acc1480(st);
    for (zf::Arcs it1477(st, s1476); it1477.next();) {
      rt.tick();
      const zf::Label h1478 = it1477.label;
      const zf::S t1479 = it1477.target;
      zf::Key k1482(-264513520);
      k1482.add(4172380);
      k1482.add(h1478);
      k1482.add(t1479);
      k1482.add(a0);
      k1482.add(a1);
      zf::S r1481;
      if (!rt.look(k1482, r1481)) {
        const zf::Path hp1490 = zf::Path::one(h1478);
        zf::S s1483;
        zf::Key k1555(-1151386127);
        k1555.add(-1408583064);
        k1555.add(t1479);
        k1555.add(hp1490);
        k1555.add(a0);
        k1555.add(a1);
        if (!rt.look(k1555, s1483)) {
          zf::Acc acc1487(st);
          for (zf::Arcs it1484(st, t1479); it1484.next();) {
            rt.tick();
            const zf::Label h1485 = it1484.label;
            const zf::S t1486 = it1484.target;
            zf::Key k1489(-1151386127);
            k1489.add(1408583063);
            k1489.add(h1485);
            k1489.add(t1486);
            k1489.add(hp1490);
            k1489.add(a0);
            k1489.add(a1);
            zf::S r1488;
            if (!rt.look(k1489, r1488)) {
              const zf::Path hp1498 = zf::Path::one(h1485);
              const zf::Path p1499 = zf::Path::cat(hp1490, hp1498);
              zf::S s1491;
              zf::Key k1554(-240254698);
              k1554.add(1828199772);
              k1554.add(t1486);
              k1554.add(p1499);
              k1554.add(a0);
              k1554.add(a1);
              if (!rt.look(k1554, s1491)) {
                zf::Acc acc1495(st);
                for (zf::Arcs it1492(st, t1486); it1492.next();) {
                  rt.tick();
                  const zf::Label h1493 = it1492.label;
                  const zf::S t1494 = it1492.target;
                  zf::Key k1497(-240254698);
                  k1497.add(-1828199773);
                  k1497.add(h1493);
                  k1497.add(t1494);
                  k1497.add(p1499);
                  k1497.add(a0);
                  k1497.add(a1);
                  zf::S r1496;
                  if (!rt.look(k1497, r1496)) {
                    const zf::Path hp1507 = zf::Path::one(h1493);
                    const zf::Path p1508 = zf::Path::cat(p1499, hp1507);
                    zf::S s1500;
                    zf::Key k1553(-96088835);
                    k1553.add(-834932488);
                    k1553.add(t1494);
                    k1553.add(p1508);
                    k1553.add(a0);
                    k1553.add(a1);
                    if (!rt.look(k1553, s1500)) {
                      zf::Acc acc1504(st);
                      for (zf::Arcs it1501(st, t1494); it1501.next();) {
                        rt.tick();
                        const zf::Label h1502 = it1501.label;
                        const zf::S t1503 = it1501.target;
                        zf::Key k1506(-96088835);
                        k1506.add(834932487);
                        k1506.add(h1502);
                        k1506.add(t1503);
                        k1506.add(p1508);
                        k1506.add(a0);
                        k1506.add(a1);
                        zf::S r1505;
                        if (!rt.look(k1506, r1505)) {
                          const zf::Path hp1516 = zf::Path::one(h1502);
                          const zf::Path p1517 = zf::Path::cat(p1508, hp1516);
                          zf::S s1509;
                          zf::Key k1552(622183562);
                          k1552.add(1313165562);
                          k1552.add(t1503);
                          k1552.add(p1517);
                          k1552.add(a0);
                          k1552.add(a1);
                          if (!rt.look(k1552, s1509)) {
                            zf::Acc acc1513(st);
                            for (zf::Arcs it1510(st, t1503); it1510.next();) {
                              rt.tick();
                              const zf::Label h1511 = it1510.label;
                              const zf::S t1512 = it1510.target;
                              zf::Key k1515(622183562);
                              k1515.add(-1313165563);
                              k1515.add(h1511);
                              k1515.add(t1512);
                              k1515.add(p1517);
                              k1515.add(a0);
                              k1515.add(a1);
                              zf::S r1514;
                              if (!rt.look(k1515, r1514)) {
                                const zf::Path hp1525 = zf::Path::one(h1511);
                                const zf::Path p1526 = zf::Path::cat(p1517, hp1525);
                                zf::S s1518;
                                zf::Key k1551(-1054590306);
                                k1551.add(-197774390);
                                k1551.add(t1512);
                                k1551.add(p1526);
                                k1551.add(a0);
                                k1551.add(a1);
                                if (!rt.look(k1551, s1518)) {
                                  zf::Acc acc1522(st);
                                  for (zf::Arcs it1519(st, t1512); it1519.next();) {
                                    rt.tick();
                                    const zf::Label h1520 = it1519.label;
                                    const zf::S t1521 = it1519.target;
                                    zf::Key k1524(-1054590306);
                                    k1524.add(197774389);
                                    k1524.add(h1520);
                                    k1524.add(t1521);
                                    k1524.add(p1526);
                                    k1524.add(a0);
                                    k1524.add(a1);
                                    zf::S r1523;
                                    if (!rt.look(k1524, r1523)) {
                                      const zf::Path hp1534 = zf::Path::one(h1520);
                                      const zf::Path p1535 = zf::Path::cat(p1526, hp1534);
                                      zf::S s1527;
                                      zf::Key k1550(1596364070);
                                      k1550.add(2072884914);
                                      k1550.add(t1521);
                                      k1550.add(p1535);
                                      k1550.add(a0);
                                      k1550.add(a1);
                                      if (!rt.look(k1550, s1527)) {
                                        zf::Acc acc1531(st);
                                        for (zf::Arcs it1528(st, t1521); it1528.next();) {
                                          rt.tick();
                                          const zf::Label h1529 = it1528.label;
                                          const zf::S t1530 = it1528.target;
                                          zf::Key k1533(1596364070);
                                          k1533.add(-2072884915);
                                          k1533.add(h1529);
                                          k1533.add(t1530);
                                          k1533.add(p1535);
                                          k1533.add(a0);
                                          k1533.add(a1);
                                          zf::S r1532;
                                          if (!rt.look(k1533, r1532)) {
                                            const zf::Path hp1543 = zf::Path::one(h1529);
                                            const zf::Path p1544 = zf::Path::cat(p1535, hp1543);
                                            zf::S s1536;
                                            zf::Key k1549(-680689381);
                                            k1549.add(-1244355868);
                                            k1549.add(t1530);
                                            k1549.add(p1544);
                                            k1549.add(a0);
                                            k1549.add(a1);
                                            if (!rt.look(k1549, s1536)) {
                                              zf::Acc acc1540(st);
                                              for (zf::Arcs it1537(st, t1530); it1537.next();) {
                                                rt.tick();
                                                const zf::Label h1538 = it1537.label;
                                                const zf::S t1539 = it1537.target;
                                                zf::Key k1542(-680689381);
                                                k1542.add(1244355867);
                                                k1542.add(h1538);
                                                k1542.add(t1539);
                                                k1542.add(p1544);
                                                k1542.add(a0);
                                                k1542.add(a1);
                                                zf::S r1541;
                                                if (!rt.look(k1542, r1541)) {
                                                const zf::Path hp1545 = zf::Path::one(h1538);
                                                const zf::Path p1546 = zf::Path::cat(p1544, hp1545);
                                                const zf::Path p1547 = zf::Path::cat(a0, p1546);
                                                const zf::S s1548 = r14(rt, p1547, a1, t1539);
                                                  r1541 = s1548;
                                                  rt.keep(k1542, r1541);
                                                }
                                                acc1540.add(r1541);
                                              }
                                              s1536 = acc1540.done();
                                              rt.keep(k1549, s1536);
                                            }
                                            r1532 = s1536;
                                            rt.keep(k1533, r1532);
                                          }
                                          acc1531.add(r1532);
                                        }
                                        s1527 = acc1531.done();
                                        rt.keep(k1550, s1527);
                                      }
                                      r1523 = s1527;
                                      rt.keep(k1524, r1523);
                                    }
                                    acc1522.add(r1523);
                                  }
                                  s1518 = acc1522.done();
                                  rt.keep(k1551, s1518);
                                }
                                r1514 = s1518;
                                rt.keep(k1515, r1514);
                              }
                              acc1513.add(r1514);
                            }
                            s1509 = acc1513.done();
                            rt.keep(k1552, s1509);
                          }
                          r1505 = s1509;
                          rt.keep(k1506, r1505);
                        }
                        acc1504.add(r1505);
                      }
                      s1500 = acc1504.done();
                      rt.keep(k1553, s1500);
                    }
                    r1496 = s1500;
                    rt.keep(k1497, r1496);
                  }
                  acc1495.add(r1496);
                }
                s1491 = acc1495.done();
                rt.keep(k1554, s1491);
              }
              r1488 = s1491;
              rt.keep(k1489, r1488);
            }
            acc1487.add(r1488);
          }
          s1483 = acc1487.done();
          rt.keep(k1555, s1483);
        }
        r1481 = s1483;
        rt.keep(k1482, r1481);
      }
      acc1480.add(r1481);
    }
    s1475 = acc1480.done();
  }
  res1408 = zf::mat(st, zf::uni(zf::base(s1409), zf::base(s1475)));
  rt.keep(k1407, res1408);
  return res1408;
}
static zf::S r15(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1556(-16);
  k1556.add(a0);
  k1556.add(b0);
  zf::S res1557;
  if (rt.look(k1556, res1557)) return res1557;
  const zf::S s1558 = r21(rt, K[1], a0, b0);
  res1557 = s1558;
  rt.keep(k1556, res1557);
  return res1557;
}
static zf::S r16(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1559(-17);
  k1559.add(a0);
  k1559.add(b0);
  zf::S res1560;
  if (rt.look(k1559, res1560)) return res1560;
  const zf::S s1561 = r22(rt, K[1], a0, b0);
  res1560 = s1561;
  rt.keep(k1559, res1560);
  return res1560;
}
static zf::S r17(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1562(-18);
  k1562.add(a0);
  k1562.add(b0);
  zf::S res1563;
  if (rt.look(k1562, res1563)) return res1563;
  const zf::S s1564 = r23(rt, K[1], a0, b0);
  res1563 = s1564;
  rt.keep(k1562, res1563);
  return res1563;
}
static zf::S r18(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1565(-19);
  k1565.add(a0);
  k1565.add(b0);
  zf::S res1566;
  if (rt.look(k1565, res1566)) return res1566;
  const zf::S s1567 = r24(rt, K[1], a0, b0);
  res1566 = s1567;
  rt.keep(k1565, res1566);
  return res1566;
}
static zf::S r19(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1568(-20);
  k1568.add(a0);
  k1568.add(a1);
  k1568.add(b0);
  zf::S res1569;
  if (rt.look(k1568, res1569)) return res1569;
  const zf::S s1570 = r25(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::S s1571 = st.unwrap(s1570, a1);
  const zf::S s1572 = r26(rt, K[1], a0, s1571, b0);
  res1569 = s1572;
  rt.keep(k1568, res1569);
  return res1569;
}
static zf::S r20(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1573(-21);
  k1573.add(a0);
  k1573.add(a1);
  k1573.add(b0);
  zf::S res1574;
  if (rt.look(k1573, res1574)) return res1574;
  const zf::S s1575 = r25(rt, K[1], zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(L[1]), K[7])), zf::mat(st, zf::wrap(zf::base(L[2]), K[8])), zf::mat(st, zf::wrap(zf::base(L[3]), K[9])), zf::mat(st, zf::wrap(zf::base(L[2]), K[10])), zf::mat(st, zf::wrap(zf::base(L[1]), K[11])), zf::mat(st, zf::wrap(zf::base(L[4]), K[12])), zf::mat(st, zf::wrap(zf::base(L[3]), K[13])), zf::mat(st, zf::wrap(zf::base(L[4]), K[14]))})));
  const zf::Path p1576 = zf::Path::cat(a1, a0);
  const zf::Path p1577 = zf::Path::cat(p1576, a1);
  const zf::S s1578 = st.unwrap(s1575, p1577);
  const zf::S s1579 = r27(rt, K[1], s1578, b0);
  res1574 = s1579;
  rt.keep(k1573, res1574);
  return res1574;
}
static zf::S r21(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1580(-22);
  k1580.add(a0);
  k1580.add(a1);
  k1580.add(b0);
  zf::S res1581;
  if (rt.look(k1580, res1581)) return res1581;
  const zf::S s1583 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1631 = zf::Path::cat(a0, K[2]);
  zf::S s1582;
  {
    zf::Acc acc1587(st);
    for (zf::Arcs it1584(st, s1583); it1584.next();) {
      rt.tick();
      const zf::Label h1585 = it1584.label;
      const zf::S t1586 = it1584.target;
      zf::S s1589;
      zf::Key k1639(1708693045);
      k1639.add(1952815848);
      k1639.add(t1586);
      k1639.add(p1631);
      k1639.add(a1);
      if (!rt.look(k1639, s1589)) {
        zf::Acc acc1593(st);
        for (zf::Arcs it1590(st, t1586); it1590.next();) {
          rt.tick();
          const zf::Label h1591 = it1590.label;
          const zf::S t1592 = it1590.target;
          zf::S s1595;
          zf::Key k1638(1637300435);
          k1638.add(333378165);
          k1638.add(t1592);
          k1638.add(p1631);
          k1638.add(a1);
          if (!rt.look(k1638, s1595)) {
            zf::Acc acc1599(st);
            for (zf::Arcs it1596(st, t1592); it1596.next();) {
              rt.tick();
              const zf::Label h1597 = it1596.label;
              const zf::S t1598 = it1596.target;
              zf::S s1601;
              zf::Key k1637(-1725174705);
              k1637.add(-622729624);
              k1637.add(t1598);
              k1637.add(p1631);
              k1637.add(a1);
              if (!rt.look(k1637, s1601)) {
                zf::Acc acc1605(st);
                for (zf::Arcs it1602(st, t1598); it1602.next();) {
                  rt.tick();
                  const zf::Label h1603 = it1602.label;
                  const zf::S t1604 = it1602.target;
                  zf::S s1607;
                  zf::Key k1636(748665658);
                  k1636.add(-1985761520);
                  k1636.add(t1604);
                  k1636.add(p1631);
                  k1636.add(a1);
                  if (!rt.look(k1636, s1607)) {
                    zf::Acc acc1611(st);
                    for (zf::Arcs it1608(st, t1604); it1608.next();) {
                      rt.tick();
                      const zf::Label h1609 = it1608.label;
                      const zf::S t1610 = it1608.target;
                      zf::S s1613;
                      zf::Key k1635(-957495588);
                      k1635.add(1441873510);
                      k1635.add(t1610);
                      k1635.add(p1631);
                      k1635.add(a1);
                      if (!rt.look(k1635, s1613)) {
                        zf::Acc acc1617(st);
                        for (zf::Arcs it1614(st, t1610); it1614.next();) {
                          rt.tick();
                          const zf::Label h1615 = it1614.label;
                          const zf::S t1616 = it1614.target;
                          zf::S s1619;
                          zf::Key k1634(-985590167);
                          k1634.add(-434302582);
                          k1634.add(t1616);
                          k1634.add(p1631);
                          k1634.add(a1);
                          if (!rt.look(k1634, s1619)) {
                            zf::Acc acc1623(st);
                            for (zf::Arcs it1620(st, t1616); it1620.next();) {
                              rt.tick();
                              const zf::Label h1621 = it1620.label;
                              const zf::S t1622 = it1620.target;
                              zf::S s1625;
                              zf::Key k1633(263370205);
                              k1633.add(1556748316);
                              k1633.add(t1622);
                              k1633.add(p1631);
                              k1633.add(a1);
                              if (!rt.look(k1633, s1625)) {
                                zf::Acc acc1629(st);
                                for (zf::Arcs it1626(st, t1622); it1626.next();) {
                                  rt.tick();
                                  const zf::Label h1627 = it1626.label;
                                  const zf::S t1628 = it1626.target;
                                  const zf::S s1632 = r28(rt, p1631, a1, t1628);
                                  const zf::S r1630 = s1632;
                                  acc1629.add(r1630);
                                }
                                s1625 = acc1629.done();
                                rt.keep(k1633, s1625);
                              }
                              const zf::S r1624 = s1625;
                              acc1623.add(r1624);
                            }
                            s1619 = acc1623.done();
                            rt.keep(k1634, s1619);
                          }
                          const zf::S r1618 = s1619;
                          acc1617.add(r1618);
                        }
                        s1613 = acc1617.done();
                        rt.keep(k1635, s1613);
                      }
                      const zf::S r1612 = s1613;
                      acc1611.add(r1612);
                    }
                    s1607 = acc1611.done();
                    rt.keep(k1636, s1607);
                  }
                  const zf::S r1606 = s1607;
                  acc1605.add(r1606);
                }
                s1601 = acc1605.done();
                rt.keep(k1637, s1601);
              }
              const zf::S r1600 = s1601;
              acc1599.add(r1600);
            }
            s1595 = acc1599.done();
            rt.keep(k1638, s1595);
          }
          const zf::S r1594 = s1595;
          acc1593.add(r1594);
        }
        s1589 = acc1593.done();
        rt.keep(k1639, s1589);
      }
      const zf::S r1588 = s1589;
      acc1587.add(r1588);
    }
    s1582 = acc1587.done();
  }
  const zf::S s1641 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1640;
  {
    zf::Acc acc1645(st);
    for (zf::Arcs it1642(st, s1641); it1642.next();) {
      rt.tick();
      const zf::Label h1643 = it1642.label;
      const zf::S t1644 = it1642.target;
      const zf::Path hp1689 = zf::Path::one(h1643);
      zf::S s1647;
      zf::Key k1712(1319664321);
      k1712.add(294010505);
      k1712.add(t1644);
      k1712.add(hp1689);
      k1712.add(a0);
      k1712.add(a1);
      if (!rt.look(k1712, s1647)) {
        zf::Acc acc1651(st);
        for (zf::Arcs it1648(st, t1644); it1648.next();) {
          rt.tick();
          const zf::Label h1649 = it1648.label;
          const zf::S t1650 = it1648.target;
          const zf::Path hp1690 = zf::Path::one(h1649);
          const zf::Path p1691 = zf::Path::cat(hp1689, hp1690);
          zf::S s1653;
          zf::Key k1711(1576294175);
          k1711.add(-750429293);
          k1711.add(t1650);
          k1711.add(p1691);
          k1711.add(a0);
          k1711.add(a1);
          if (!rt.look(k1711, s1653)) {
            zf::Acc acc1657(st);
            for (zf::Arcs it1654(st, t1650); it1654.next();) {
              rt.tick();
              const zf::Label h1655 = it1654.label;
              const zf::S t1656 = it1654.target;
              const zf::Path hp1692 = zf::Path::one(h1655);
              const zf::Path p1693 = zf::Path::cat(p1691, hp1692);
              zf::S s1659;
              zf::Key k1710(1523763622);
              k1710.add(-532626287);
              k1710.add(t1656);
              k1710.add(p1693);
              k1710.add(a0);
              k1710.add(a1);
              if (!rt.look(k1710, s1659)) {
                zf::Acc acc1663(st);
                for (zf::Arcs it1660(st, t1656); it1660.next();) {
                  rt.tick();
                  const zf::Label h1661 = it1660.label;
                  const zf::S t1662 = it1660.target;
                  const zf::Path hp1694 = zf::Path::one(h1661);
                  const zf::Path p1695 = zf::Path::cat(p1693, hp1694);
                  zf::S s1665;
                  zf::Key k1709(-462375184);
                  k1709.add(-235831271);
                  k1709.add(t1662);
                  k1709.add(p1695);
                  k1709.add(a0);
                  k1709.add(a1);
                  if (!rt.look(k1709, s1665)) {
                    zf::Acc acc1669(st);
                    for (zf::Arcs it1666(st, t1662); it1666.next();) {
                      rt.tick();
                      const zf::Label h1667 = it1666.label;
                      const zf::S t1668 = it1666.target;
                      const zf::Path hp1696 = zf::Path::one(h1667);
                      const zf::Path p1697 = zf::Path::cat(p1695, hp1696);
                      zf::S s1671;
                      zf::Key k1708(-51474006);
                      k1708.add(1320458651);
                      k1708.add(t1668);
                      k1708.add(p1697);
                      k1708.add(a0);
                      k1708.add(a1);
                      if (!rt.look(k1708, s1671)) {
                        zf::Acc acc1675(st);
                        for (zf::Arcs it1672(st, t1668); it1672.next();) {
                          rt.tick();
                          const zf::Label h1673 = it1672.label;
                          const zf::S t1674 = it1672.target;
                          const zf::Path hp1698 = zf::Path::one(h1673);
                          const zf::Path p1699 = zf::Path::cat(p1697, hp1698);
                          zf::S s1677;
                          zf::Key k1707(508095748);
                          k1707.add(938599583);
                          k1707.add(t1674);
                          k1707.add(p1699);
                          k1707.add(a0);
                          k1707.add(a1);
                          if (!rt.look(k1707, s1677)) {
                            zf::Acc acc1681(st);
                            for (zf::Arcs it1678(st, t1674); it1678.next();) {
                              rt.tick();
                              const zf::Label h1679 = it1678.label;
                              const zf::S t1680 = it1678.target;
                              const zf::Path hp1700 = zf::Path::one(h1679);
                              const zf::Path p1701 = zf::Path::cat(p1699, hp1700);
                              zf::S s1683;
                              zf::Key k1706(-1645013882);
                              k1706.add(1672199298);
                              k1706.add(t1680);
                              k1706.add(p1701);
                              k1706.add(a0);
                              k1706.add(a1);
                              if (!rt.look(k1706, s1683)) {
                                zf::Acc acc1687(st);
                                for (zf::Arcs it1684(st, t1680); it1684.next();) {
                                  rt.tick();
                                  const zf::Label h1685 = it1684.label;
                                  const zf::S t1686 = it1684.target;
                                  const zf::Path hp1702 = zf::Path::one(h1685);
                                  const zf::Path p1703 = zf::Path::cat(p1701, hp1702);
                                  const zf::Path p1704 = zf::Path::cat(a0, p1703);
                                  const zf::S s1705 = r21(rt, p1704, a1, t1686);
                                  const zf::S r1688 = s1705;
                                  acc1687.add(r1688);
                                }
                                s1683 = acc1687.done();
                                rt.keep(k1706, s1683);
                              }
                              const zf::S r1682 = s1683;
                              acc1681.add(r1682);
                            }
                            s1677 = acc1681.done();
                            rt.keep(k1707, s1677);
                          }
                          const zf::S r1676 = s1677;
                          acc1675.add(r1676);
                        }
                        s1671 = acc1675.done();
                        rt.keep(k1708, s1671);
                      }
                      const zf::S r1670 = s1671;
                      acc1669.add(r1670);
                    }
                    s1665 = acc1669.done();
                    rt.keep(k1709, s1665);
                  }
                  const zf::S r1664 = s1665;
                  acc1663.add(r1664);
                }
                s1659 = acc1663.done();
                rt.keep(k1710, s1659);
              }
              const zf::S r1658 = s1659;
              acc1657.add(r1658);
            }
            s1653 = acc1657.done();
            rt.keep(k1711, s1653);
          }
          const zf::S r1652 = s1653;
          acc1651.add(r1652);
        }
        s1647 = acc1651.done();
        rt.keep(k1712, s1647);
      }
      const zf::S r1646 = s1647;
      acc1645.add(r1646);
    }
    s1640 = acc1645.done();
  }
  res1581 = zf::mat(st, zf::uni(zf::base(s1582), zf::base(s1640)));
  rt.keep(k1580, res1581);
  return res1581;
}
static zf::S r22(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1713(-23);
  k1713.add(a0);
  k1713.add(a1);
  k1713.add(b0);
  zf::S res1714;
  if (rt.look(k1713, res1714)) return res1714;
  const zf::S s1716 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1764 = zf::Path::cat(a0, K[2]);
  zf::S s1715;
  {
    zf::Acc acc1720(st);
    for (zf::Arcs it1717(st, s1716); it1717.next();) {
      rt.tick();
      const zf::Label h1718 = it1717.label;
      const zf::S t1719 = it1717.target;
      zf::S s1722;
      zf::Key k1772(-534484969);
      k1772.add(-703267867);
      k1772.add(t1719);
      k1772.add(p1764);
      k1772.add(a1);
      if (!rt.look(k1772, s1722)) {
        zf::Acc acc1726(st);
        for (zf::Arcs it1723(st, t1719); it1723.next();) {
          rt.tick();
          const zf::Label h1724 = it1723.label;
          const zf::S t1725 = it1723.target;
          zf::S s1728;
          zf::Key k1771(-947592412);
          k1771.add(-959446758);
          k1771.add(t1725);
          k1771.add(p1764);
          k1771.add(a1);
          if (!rt.look(k1771, s1728)) {
            zf::Acc acc1732(st);
            for (zf::Arcs it1729(st, t1725); it1729.next();) {
              rt.tick();
              const zf::Label h1730 = it1729.label;
              const zf::S t1731 = it1729.target;
              zf::S s1734;
              zf::Key k1770(1091465777);
              k1770.add(-1910873739);
              k1770.add(t1731);
              k1770.add(p1764);
              k1770.add(a1);
              if (!rt.look(k1770, s1734)) {
                zf::Acc acc1738(st);
                for (zf::Arcs it1735(st, t1731); it1735.next();) {
                  rt.tick();
                  const zf::Label h1736 = it1735.label;
                  const zf::S t1737 = it1735.target;
                  zf::S s1740;
                  zf::Key k1769(1121916038);
                  k1769.add(47320918);
                  k1769.add(t1737);
                  k1769.add(p1764);
                  k1769.add(a1);
                  if (!rt.look(k1769, s1740)) {
                    zf::Acc acc1744(st);
                    for (zf::Arcs it1741(st, t1737); it1741.next();) {
                      rt.tick();
                      const zf::Label h1742 = it1741.label;
                      const zf::S t1743 = it1741.target;
                      zf::S s1746;
                      zf::Key k1768(-624943727);
                      k1768.add(-338559587);
                      k1768.add(t1743);
                      k1768.add(p1764);
                      k1768.add(a1);
                      if (!rt.look(k1768, s1746)) {
                        zf::Acc acc1750(st);
                        for (zf::Arcs it1747(st, t1743); it1747.next();) {
                          rt.tick();
                          const zf::Label h1748 = it1747.label;
                          const zf::S t1749 = it1747.target;
                          zf::S s1752;
                          zf::Key k1767(-1816604478);
                          k1767.add(-1321599062);
                          k1767.add(t1749);
                          k1767.add(p1764);
                          k1767.add(a1);
                          if (!rt.look(k1767, s1752)) {
                            zf::Acc acc1756(st);
                            for (zf::Arcs it1753(st, t1749); it1753.next();) {
                              rt.tick();
                              const zf::Label h1754 = it1753.label;
                              const zf::S t1755 = it1753.target;
                              zf::S s1758;
                              zf::Key k1766(-702168892);
                              k1766.add(469010781);
                              k1766.add(t1755);
                              k1766.add(p1764);
                              k1766.add(a1);
                              if (!rt.look(k1766, s1758)) {
                                zf::Acc acc1762(st);
                                for (zf::Arcs it1759(st, t1755); it1759.next();) {
                                  rt.tick();
                                  const zf::Label h1760 = it1759.label;
                                  const zf::S t1761 = it1759.target;
                                  const zf::S s1765 = r29(rt, p1764, a1, t1761);
                                  const zf::S r1763 = s1765;
                                  acc1762.add(r1763);
                                }
                                s1758 = acc1762.done();
                                rt.keep(k1766, s1758);
                              }
                              const zf::S r1757 = s1758;
                              acc1756.add(r1757);
                            }
                            s1752 = acc1756.done();
                            rt.keep(k1767, s1752);
                          }
                          const zf::S r1751 = s1752;
                          acc1750.add(r1751);
                        }
                        s1746 = acc1750.done();
                        rt.keep(k1768, s1746);
                      }
                      const zf::S r1745 = s1746;
                      acc1744.add(r1745);
                    }
                    s1740 = acc1744.done();
                    rt.keep(k1769, s1740);
                  }
                  const zf::S r1739 = s1740;
                  acc1738.add(r1739);
                }
                s1734 = acc1738.done();
                rt.keep(k1770, s1734);
              }
              const zf::S r1733 = s1734;
              acc1732.add(r1733);
            }
            s1728 = acc1732.done();
            rt.keep(k1771, s1728);
          }
          const zf::S r1727 = s1728;
          acc1726.add(r1727);
        }
        s1722 = acc1726.done();
        rt.keep(k1772, s1722);
      }
      const zf::S r1721 = s1722;
      acc1720.add(r1721);
    }
    s1715 = acc1720.done();
  }
  const zf::S s1774 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1773;
  {
    zf::Acc acc1778(st);
    for (zf::Arcs it1775(st, s1774); it1775.next();) {
      rt.tick();
      const zf::Label h1776 = it1775.label;
      const zf::S t1777 = it1775.target;
      const zf::Path hp1822 = zf::Path::one(h1776);
      zf::S s1780;
      zf::Key k1845(1803769228);
      k1845.add(1279128340);
      k1845.add(t1777);
      k1845.add(hp1822);
      k1845.add(a0);
      k1845.add(a1);
      if (!rt.look(k1845, s1780)) {
        zf::Acc acc1784(st);
        for (zf::Arcs it1781(st, t1777); it1781.next();) {
          rt.tick();
          const zf::Label h1782 = it1781.label;
          const zf::S t1783 = it1781.target;
          const zf::Path hp1823 = zf::Path::one(h1782);
          const zf::Path p1824 = zf::Path::cat(hp1822, hp1823);
          zf::S s1786;
          zf::Key k1844(-1654922543);
          k1844.add(-321251113);
          k1844.add(t1783);
          k1844.add(p1824);
          k1844.add(a0);
          k1844.add(a1);
          if (!rt.look(k1844, s1786)) {
            zf::Acc acc1790(st);
            for (zf::Arcs it1787(st, t1783); it1787.next();) {
              rt.tick();
              const zf::Label h1788 = it1787.label;
              const zf::S t1789 = it1787.target;
              const zf::Path hp1825 = zf::Path::one(h1788);
              const zf::Path p1826 = zf::Path::cat(p1824, hp1825);
              zf::S s1792;
              zf::Key k1843(-462539481);
              k1843.add(-823702531);
              k1843.add(t1789);
              k1843.add(p1826);
              k1843.add(a0);
              k1843.add(a1);
              if (!rt.look(k1843, s1792)) {
                zf::Acc acc1796(st);
                for (zf::Arcs it1793(st, t1789); it1793.next();) {
                  rt.tick();
                  const zf::Label h1794 = it1793.label;
                  const zf::S t1795 = it1793.target;
                  const zf::Path hp1827 = zf::Path::one(h1794);
                  const zf::Path p1828 = zf::Path::cat(p1826, hp1827);
                  zf::S s1798;
                  zf::Key k1842(-1436492362);
                  k1842.add(-2120659385);
                  k1842.add(t1795);
                  k1842.add(p1828);
                  k1842.add(a0);
                  k1842.add(a1);
                  if (!rt.look(k1842, s1798)) {
                    zf::Acc acc1802(st);
                    for (zf::Arcs it1799(st, t1795); it1799.next();) {
                      rt.tick();
                      const zf::Label h1800 = it1799.label;
                      const zf::S t1801 = it1799.target;
                      const zf::Path hp1829 = zf::Path::one(h1800);
                      const zf::Path p1830 = zf::Path::cat(p1828, hp1829);
                      zf::S s1804;
                      zf::Key k1841(-446637970);
                      k1841.add(1861372271);
                      k1841.add(t1801);
                      k1841.add(p1830);
                      k1841.add(a0);
                      k1841.add(a1);
                      if (!rt.look(k1841, s1804)) {
                        zf::Acc acc1808(st);
                        for (zf::Arcs it1805(st, t1801); it1805.next();) {
                          rt.tick();
                          const zf::Label h1806 = it1805.label;
                          const zf::S t1807 = it1805.target;
                          const zf::Path hp1831 = zf::Path::one(h1806);
                          const zf::Path p1832 = zf::Path::cat(p1830, hp1831);
                          zf::S s1810;
                          zf::Key k1840(760036133);
                          k1840.add(-769125499);
                          k1840.add(t1807);
                          k1840.add(p1832);
                          k1840.add(a0);
                          k1840.add(a1);
                          if (!rt.look(k1840, s1810)) {
                            zf::Acc acc1814(st);
                            for (zf::Arcs it1811(st, t1807); it1811.next();) {
                              rt.tick();
                              const zf::Label h1812 = it1811.label;
                              const zf::S t1813 = it1811.target;
                              const zf::Path hp1833 = zf::Path::one(h1812);
                              const zf::Path p1834 = zf::Path::cat(p1832, hp1833);
                              zf::S s1816;
                              zf::Key k1839(1699755678);
                              k1839.add(1181621473);
                              k1839.add(t1813);
                              k1839.add(p1834);
                              k1839.add(a0);
                              k1839.add(a1);
                              if (!rt.look(k1839, s1816)) {
                                zf::Acc acc1820(st);
                                for (zf::Arcs it1817(st, t1813); it1817.next();) {
                                  rt.tick();
                                  const zf::Label h1818 = it1817.label;
                                  const zf::S t1819 = it1817.target;
                                  const zf::Path hp1835 = zf::Path::one(h1818);
                                  const zf::Path p1836 = zf::Path::cat(p1834, hp1835);
                                  const zf::Path p1837 = zf::Path::cat(a0, p1836);
                                  const zf::S s1838 = r22(rt, p1837, a1, t1819);
                                  const zf::S r1821 = s1838;
                                  acc1820.add(r1821);
                                }
                                s1816 = acc1820.done();
                                rt.keep(k1839, s1816);
                              }
                              const zf::S r1815 = s1816;
                              acc1814.add(r1815);
                            }
                            s1810 = acc1814.done();
                            rt.keep(k1840, s1810);
                          }
                          const zf::S r1809 = s1810;
                          acc1808.add(r1809);
                        }
                        s1804 = acc1808.done();
                        rt.keep(k1841, s1804);
                      }
                      const zf::S r1803 = s1804;
                      acc1802.add(r1803);
                    }
                    s1798 = acc1802.done();
                    rt.keep(k1842, s1798);
                  }
                  const zf::S r1797 = s1798;
                  acc1796.add(r1797);
                }
                s1792 = acc1796.done();
                rt.keep(k1843, s1792);
              }
              const zf::S r1791 = s1792;
              acc1790.add(r1791);
            }
            s1786 = acc1790.done();
            rt.keep(k1844, s1786);
          }
          const zf::S r1785 = s1786;
          acc1784.add(r1785);
        }
        s1780 = acc1784.done();
        rt.keep(k1845, s1780);
      }
      const zf::S r1779 = s1780;
      acc1778.add(r1779);
    }
    s1773 = acc1778.done();
  }
  res1714 = zf::mat(st, zf::uni(zf::base(s1715), zf::base(s1773)));
  rt.keep(k1713, res1714);
  return res1714;
}
static zf::S r23(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1846(-24);
  k1846.add(a0);
  k1846.add(a1);
  k1846.add(b0);
  zf::S res1847;
  if (rt.look(k1846, res1847)) return res1847;
  const zf::S s1849 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p1897 = zf::Path::cat(a0, K[2]);
  zf::S s1848;
  {
    zf::Acc acc1853(st);
    for (zf::Arcs it1850(st, s1849); it1850.next();) {
      rt.tick();
      const zf::Label h1851 = it1850.label;
      const zf::S t1852 = it1850.target;
      zf::S s1855;
      zf::Key k1905(-1683820519);
      k1905.add(1041268758);
      k1905.add(t1852);
      k1905.add(p1897);
      k1905.add(a1);
      if (!rt.look(k1905, s1855)) {
        zf::Acc acc1859(st);
        for (zf::Arcs it1856(st, t1852); it1856.next();) {
          rt.tick();
          const zf::Label h1857 = it1856.label;
          const zf::S t1858 = it1856.target;
          zf::S s1861;
          zf::Key k1904(1839442374);
          k1904.add(-1468858188);
          k1904.add(t1858);
          k1904.add(p1897);
          k1904.add(a1);
          if (!rt.look(k1904, s1861)) {
            zf::Acc acc1865(st);
            for (zf::Arcs it1862(st, t1858); it1862.next();) {
              rt.tick();
              const zf::Label h1863 = it1862.label;
              const zf::S t1864 = it1862.target;
              zf::S s1867;
              zf::Key k1903(-381347162);
              k1903.add(710249648);
              k1903.add(t1864);
              k1903.add(p1897);
              k1903.add(a1);
              if (!rt.look(k1903, s1867)) {
                zf::Acc acc1871(st);
                for (zf::Arcs it1868(st, t1864); it1868.next();) {
                  rt.tick();
                  const zf::Label h1869 = it1868.label;
                  const zf::S t1870 = it1868.target;
                  zf::S s1873;
                  zf::Key k1902(-1915215073);
                  k1902.add(-1505331030);
                  k1902.add(t1870);
                  k1902.add(p1897);
                  k1902.add(a1);
                  if (!rt.look(k1902, s1873)) {
                    zf::Acc acc1877(st);
                    for (zf::Arcs it1874(st, t1870); it1874.next();) {
                      rt.tick();
                      const zf::Label h1875 = it1874.label;
                      const zf::S t1876 = it1874.target;
                      zf::S s1879;
                      zf::Key k1901(1894546580);
                      k1901.add(363653058);
                      k1901.add(t1876);
                      k1901.add(p1897);
                      k1901.add(a1);
                      if (!rt.look(k1901, s1879)) {
                        zf::Acc acc1883(st);
                        for (zf::Arcs it1880(st, t1876); it1880.next();) {
                          rt.tick();
                          const zf::Label h1881 = it1880.label;
                          const zf::S t1882 = it1880.target;
                          zf::S s1885;
                          zf::Key k1900(-1881268527);
                          k1900.add(1758149528);
                          k1900.add(t1882);
                          k1900.add(p1897);
                          k1900.add(a1);
                          if (!rt.look(k1900, s1885)) {
                            zf::Acc acc1889(st);
                            for (zf::Arcs it1886(st, t1882); it1886.next();) {
                              rt.tick();
                              const zf::Label h1887 = it1886.label;
                              const zf::S t1888 = it1886.target;
                              zf::S s1891;
                              zf::Key k1899(-891531872);
                              k1899.add(1172497484);
                              k1899.add(t1888);
                              k1899.add(p1897);
                              k1899.add(a1);
                              if (!rt.look(k1899, s1891)) {
                                zf::Acc acc1895(st);
                                for (zf::Arcs it1892(st, t1888); it1892.next();) {
                                  rt.tick();
                                  const zf::Label h1893 = it1892.label;
                                  const zf::S t1894 = it1892.target;
                                  const zf::S s1898 = r30(rt, p1897, a1, t1894);
                                  const zf::S r1896 = s1898;
                                  acc1895.add(r1896);
                                }
                                s1891 = acc1895.done();
                                rt.keep(k1899, s1891);
                              }
                              const zf::S r1890 = s1891;
                              acc1889.add(r1890);
                            }
                            s1885 = acc1889.done();
                            rt.keep(k1900, s1885);
                          }
                          const zf::S r1884 = s1885;
                          acc1883.add(r1884);
                        }
                        s1879 = acc1883.done();
                        rt.keep(k1901, s1879);
                      }
                      const zf::S r1878 = s1879;
                      acc1877.add(r1878);
                    }
                    s1873 = acc1877.done();
                    rt.keep(k1902, s1873);
                  }
                  const zf::S r1872 = s1873;
                  acc1871.add(r1872);
                }
                s1867 = acc1871.done();
                rt.keep(k1903, s1867);
              }
              const zf::S r1866 = s1867;
              acc1865.add(r1866);
            }
            s1861 = acc1865.done();
            rt.keep(k1904, s1861);
          }
          const zf::S r1860 = s1861;
          acc1859.add(r1860);
        }
        s1855 = acc1859.done();
        rt.keep(k1905, s1855);
      }
      const zf::S r1854 = s1855;
      acc1853.add(r1854);
    }
    s1848 = acc1853.done();
  }
  const zf::S s1907 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s1906;
  {
    zf::Acc acc1911(st);
    for (zf::Arcs it1908(st, s1907); it1908.next();) {
      rt.tick();
      const zf::Label h1909 = it1908.label;
      const zf::S t1910 = it1908.target;
      const zf::Path hp1955 = zf::Path::one(h1909);
      zf::S s1913;
      zf::Key k1978(-715397125);
      k1978.add(-1142825319);
      k1978.add(t1910);
      k1978.add(hp1955);
      k1978.add(a0);
      k1978.add(a1);
      if (!rt.look(k1978, s1913)) {
        zf::Acc acc1917(st);
        for (zf::Arcs it1914(st, t1910); it1914.next();) {
          rt.tick();
          const zf::Label h1915 = it1914.label;
          const zf::S t1916 = it1914.target;
          const zf::Path hp1956 = zf::Path::one(h1915);
          const zf::Path p1957 = zf::Path::cat(hp1955, hp1956);
          zf::S s1919;
          zf::Key k1977(-1648010092);
          k1977.add(780905115);
          k1977.add(t1916);
          k1977.add(p1957);
          k1977.add(a0);
          k1977.add(a1);
          if (!rt.look(k1977, s1919)) {
            zf::Acc acc1923(st);
            for (zf::Arcs it1920(st, t1916); it1920.next();) {
              rt.tick();
              const zf::Label h1921 = it1920.label;
              const zf::S t1922 = it1920.target;
              const zf::Path hp1958 = zf::Path::one(h1921);
              const zf::Path p1959 = zf::Path::cat(p1957, hp1958);
              zf::S s1925;
              zf::Key k1976(-1058935133);
              k1976.add(1734338510);
              k1976.add(t1922);
              k1976.add(p1959);
              k1976.add(a0);
              k1976.add(a1);
              if (!rt.look(k1976, s1925)) {
                zf::Acc acc1929(st);
                for (zf::Arcs it1926(st, t1922); it1926.next();) {
                  rt.tick();
                  const zf::Label h1927 = it1926.label;
                  const zf::S t1928 = it1926.target;
                  const zf::Path hp1960 = zf::Path::one(h1927);
                  const zf::Path p1961 = zf::Path::cat(p1959, hp1960);
                  zf::S s1931;
                  zf::Key k1975(-497791320);
                  k1975.add(2004718895);
                  k1975.add(t1928);
                  k1975.add(p1961);
                  k1975.add(a0);
                  k1975.add(a1);
                  if (!rt.look(k1975, s1931)) {
                    zf::Acc acc1935(st);
                    for (zf::Arcs it1932(st, t1928); it1932.next();) {
                      rt.tick();
                      const zf::Label h1933 = it1932.label;
                      const zf::S t1934 = it1932.target;
                      const zf::Path hp1962 = zf::Path::one(h1933);
                      const zf::Path p1963 = zf::Path::cat(p1961, hp1962);
                      zf::S s1937;
                      zf::Key k1974(-325403183);
                      k1974.add(-1527849620);
                      k1974.add(t1934);
                      k1974.add(p1963);
                      k1974.add(a0);
                      k1974.add(a1);
                      if (!rt.look(k1974, s1937)) {
                        zf::Acc acc1941(st);
                        for (zf::Arcs it1938(st, t1934); it1938.next();) {
                          rt.tick();
                          const zf::Label h1939 = it1938.label;
                          const zf::S t1940 = it1938.target;
                          const zf::Path hp1964 = zf::Path::one(h1939);
                          const zf::Path p1965 = zf::Path::cat(p1963, hp1964);
                          zf::S s1943;
                          zf::Key k1973(1930399702);
                          k1973.add(1548210481);
                          k1973.add(t1940);
                          k1973.add(p1965);
                          k1973.add(a0);
                          k1973.add(a1);
                          if (!rt.look(k1973, s1943)) {
                            zf::Acc acc1947(st);
                            for (zf::Arcs it1944(st, t1940); it1944.next();) {
                              rt.tick();
                              const zf::Label h1945 = it1944.label;
                              const zf::S t1946 = it1944.target;
                              const zf::Path hp1966 = zf::Path::one(h1945);
                              const zf::Path p1967 = zf::Path::cat(p1965, hp1966);
                              zf::S s1949;
                              zf::Key k1972(855484371);
                              k1972.add(1308789738);
                              k1972.add(t1946);
                              k1972.add(p1967);
                              k1972.add(a0);
                              k1972.add(a1);
                              if (!rt.look(k1972, s1949)) {
                                zf::Acc acc1953(st);
                                for (zf::Arcs it1950(st, t1946); it1950.next();) {
                                  rt.tick();
                                  const zf::Label h1951 = it1950.label;
                                  const zf::S t1952 = it1950.target;
                                  const zf::Path hp1968 = zf::Path::one(h1951);
                                  const zf::Path p1969 = zf::Path::cat(p1967, hp1968);
                                  const zf::Path p1970 = zf::Path::cat(a0, p1969);
                                  const zf::S s1971 = r23(rt, p1970, a1, t1952);
                                  const zf::S r1954 = s1971;
                                  acc1953.add(r1954);
                                }
                                s1949 = acc1953.done();
                                rt.keep(k1972, s1949);
                              }
                              const zf::S r1948 = s1949;
                              acc1947.add(r1948);
                            }
                            s1943 = acc1947.done();
                            rt.keep(k1973, s1943);
                          }
                          const zf::S r1942 = s1943;
                          acc1941.add(r1942);
                        }
                        s1937 = acc1941.done();
                        rt.keep(k1974, s1937);
                      }
                      const zf::S r1936 = s1937;
                      acc1935.add(r1936);
                    }
                    s1931 = acc1935.done();
                    rt.keep(k1975, s1931);
                  }
                  const zf::S r1930 = s1931;
                  acc1929.add(r1930);
                }
                s1925 = acc1929.done();
                rt.keep(k1976, s1925);
              }
              const zf::S r1924 = s1925;
              acc1923.add(r1924);
            }
            s1919 = acc1923.done();
            rt.keep(k1977, s1919);
          }
          const zf::S r1918 = s1919;
          acc1917.add(r1918);
        }
        s1913 = acc1917.done();
        rt.keep(k1978, s1913);
      }
      const zf::S r1912 = s1913;
      acc1911.add(r1912);
    }
    s1906 = acc1911.done();
  }
  res1847 = zf::mat(st, zf::uni(zf::base(s1848), zf::base(s1906)));
  rt.keep(k1846, res1847);
  return res1847;
}
static zf::S r24(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1979(-25);
  k1979.add(a0);
  k1979.add(a1);
  k1979.add(b0);
  zf::S res1980;
  if (rt.look(k1979, res1980)) return res1980;
  const zf::S s1982 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2030 = zf::Path::cat(a0, K[2]);
  zf::S s1981;
  {
    zf::Acc acc1986(st);
    for (zf::Arcs it1983(st, s1982); it1983.next();) {
      rt.tick();
      const zf::Label h1984 = it1983.label;
      const zf::S t1985 = it1983.target;
      zf::S s1988;
      zf::Key k2038(-38151645);
      k2038.add(300520387);
      k2038.add(t1985);
      k2038.add(p2030);
      k2038.add(a1);
      if (!rt.look(k2038, s1988)) {
        zf::Acc acc1992(st);
        for (zf::Arcs it1989(st, t1985); it1989.next();) {
          rt.tick();
          const zf::Label h1990 = it1989.label;
          const zf::S t1991 = it1989.target;
          zf::S s1994;
          zf::Key k2037(1400041204);
          k2037.add(-871509512);
          k2037.add(t1991);
          k2037.add(p2030);
          k2037.add(a1);
          if (!rt.look(k2037, s1994)) {
            zf::Acc acc1998(st);
            for (zf::Arcs it1995(st, t1991); it1995.next();) {
              rt.tick();
              const zf::Label h1996 = it1995.label;
              const zf::S t1997 = it1995.target;
              zf::S s2000;
              zf::Key k2036(113100141);
              k2036.add(-1155849389);
              k2036.add(t1997);
              k2036.add(p2030);
              k2036.add(a1);
              if (!rt.look(k2036, s2000)) {
                zf::Acc acc2004(st);
                for (zf::Arcs it2001(st, t1997); it2001.next();) {
                  rt.tick();
                  const zf::Label h2002 = it2001.label;
                  const zf::S t2003 = it2001.target;
                  zf::S s2006;
                  zf::Key k2035(576120307);
                  k2035.add(-2075805132);
                  k2035.add(t2003);
                  k2035.add(p2030);
                  k2035.add(a1);
                  if (!rt.look(k2035, s2006)) {
                    zf::Acc acc2010(st);
                    for (zf::Arcs it2007(st, t2003); it2007.next();) {
                      rt.tick();
                      const zf::Label h2008 = it2007.label;
                      const zf::S t2009 = it2007.target;
                      zf::S s2012;
                      zf::Key k2034(1698188283);
                      k2034.add(-1360213637);
                      k2034.add(t2009);
                      k2034.add(p2030);
                      k2034.add(a1);
                      if (!rt.look(k2034, s2012)) {
                        zf::Acc acc2016(st);
                        for (zf::Arcs it2013(st, t2009); it2013.next();) {
                          rt.tick();
                          const zf::Label h2014 = it2013.label;
                          const zf::S t2015 = it2013.target;
                          zf::S s2018;
                          zf::Key k2033(1011977752);
                          k2033.add(762471560);
                          k2033.add(t2015);
                          k2033.add(p2030);
                          k2033.add(a1);
                          if (!rt.look(k2033, s2018)) {
                            zf::Acc acc2022(st);
                            for (zf::Arcs it2019(st, t2015); it2019.next();) {
                              rt.tick();
                              const zf::Label h2020 = it2019.label;
                              const zf::S t2021 = it2019.target;
                              zf::S s2024;
                              zf::Key k2032(-1080894852);
                              k2032.add(1875984187);
                              k2032.add(t2021);
                              k2032.add(p2030);
                              k2032.add(a1);
                              if (!rt.look(k2032, s2024)) {
                                zf::Acc acc2028(st);
                                for (zf::Arcs it2025(st, t2021); it2025.next();) {
                                  rt.tick();
                                  const zf::Label h2026 = it2025.label;
                                  const zf::S t2027 = it2025.target;
                                  const zf::S s2031 = r31(rt, p2030, a1, t2027);
                                  const zf::S r2029 = s2031;
                                  acc2028.add(r2029);
                                }
                                s2024 = acc2028.done();
                                rt.keep(k2032, s2024);
                              }
                              const zf::S r2023 = s2024;
                              acc2022.add(r2023);
                            }
                            s2018 = acc2022.done();
                            rt.keep(k2033, s2018);
                          }
                          const zf::S r2017 = s2018;
                          acc2016.add(r2017);
                        }
                        s2012 = acc2016.done();
                        rt.keep(k2034, s2012);
                      }
                      const zf::S r2011 = s2012;
                      acc2010.add(r2011);
                    }
                    s2006 = acc2010.done();
                    rt.keep(k2035, s2006);
                  }
                  const zf::S r2005 = s2006;
                  acc2004.add(r2005);
                }
                s2000 = acc2004.done();
                rt.keep(k2036, s2000);
              }
              const zf::S r1999 = s2000;
              acc1998.add(r1999);
            }
            s1994 = acc1998.done();
            rt.keep(k2037, s1994);
          }
          const zf::S r1993 = s1994;
          acc1992.add(r1993);
        }
        s1988 = acc1992.done();
        rt.keep(k2038, s1988);
      }
      const zf::S r1987 = s1988;
      acc1986.add(r1987);
    }
    s1981 = acc1986.done();
  }
  const zf::S s2040 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2039;
  {
    zf::Acc acc2044(st);
    for (zf::Arcs it2041(st, s2040); it2041.next();) {
      rt.tick();
      const zf::Label h2042 = it2041.label;
      const zf::S t2043 = it2041.target;
      const zf::Path hp2088 = zf::Path::one(h2042);
      zf::S s2046;
      zf::Key k2111(1526001594);
      k2111.add(-1729454076);
      k2111.add(t2043);
      k2111.add(hp2088);
      k2111.add(a0);
      k2111.add(a1);
      if (!rt.look(k2111, s2046)) {
        zf::Acc acc2050(st);
        for (zf::Arcs it2047(st, t2043); it2047.next();) {
          rt.tick();
          const zf::Label h2048 = it2047.label;
          const zf::S t2049 = it2047.target;
          const zf::Path hp2089 = zf::Path::one(h2048);
          const zf::Path p2090 = zf::Path::cat(hp2088, hp2089);
          zf::S s2052;
          zf::Key k2110(814797562);
          k2110.add(1868398883);
          k2110.add(t2049);
          k2110.add(p2090);
          k2110.add(a0);
          k2110.add(a1);
          if (!rt.look(k2110, s2052)) {
            zf::Acc acc2056(st);
            for (zf::Arcs it2053(st, t2049); it2053.next();) {
              rt.tick();
              const zf::Label h2054 = it2053.label;
              const zf::S t2055 = it2053.target;
              const zf::Path hp2091 = zf::Path::one(h2054);
              const zf::Path p2092 = zf::Path::cat(p2090, hp2091);
              zf::S s2058;
              zf::Key k2109(1566535786);
              k2109.add(2086422736);
              k2109.add(t2055);
              k2109.add(p2092);
              k2109.add(a0);
              k2109.add(a1);
              if (!rt.look(k2109, s2058)) {
                zf::Acc acc2062(st);
                for (zf::Arcs it2059(st, t2055); it2059.next();) {
                  rt.tick();
                  const zf::Label h2060 = it2059.label;
                  const zf::S t2061 = it2059.target;
                  const zf::Path hp2093 = zf::Path::one(h2060);
                  const zf::Path p2094 = zf::Path::cat(p2092, hp2093);
                  zf::S s2064;
                  zf::Key k2108(-27159969);
                  k2108.add(1628095669);
                  k2108.add(t2061);
                  k2108.add(p2094);
                  k2108.add(a0);
                  k2108.add(a1);
                  if (!rt.look(k2108, s2064)) {
                    zf::Acc acc2068(st);
                    for (zf::Arcs it2065(st, t2061); it2065.next();) {
                      rt.tick();
                      const zf::Label h2066 = it2065.label;
                      const zf::S t2067 = it2065.target;
                      const zf::Path hp2095 = zf::Path::one(h2066);
                      const zf::Path p2096 = zf::Path::cat(p2094, hp2095);
                      zf::S s2070;
                      zf::Key k2107(1952805445);
                      k2107.add(-2132848365);
                      k2107.add(t2067);
                      k2107.add(p2096);
                      k2107.add(a0);
                      k2107.add(a1);
                      if (!rt.look(k2107, s2070)) {
                        zf::Acc acc2074(st);
                        for (zf::Arcs it2071(st, t2067); it2071.next();) {
                          rt.tick();
                          const zf::Label h2072 = it2071.label;
                          const zf::S t2073 = it2071.target;
                          const zf::Path hp2097 = zf::Path::one(h2072);
                          const zf::Path p2098 = zf::Path::cat(p2096, hp2097);
                          zf::S s2076;
                          zf::Key k2106(528413222);
                          k2106.add(1902156779);
                          k2106.add(t2073);
                          k2106.add(p2098);
                          k2106.add(a0);
                          k2106.add(a1);
                          if (!rt.look(k2106, s2076)) {
                            zf::Acc acc2080(st);
                            for (zf::Arcs it2077(st, t2073); it2077.next();) {
                              rt.tick();
                              const zf::Label h2078 = it2077.label;
                              const zf::S t2079 = it2077.target;
                              const zf::Path hp2099 = zf::Path::one(h2078);
                              const zf::Path p2100 = zf::Path::cat(p2098, hp2099);
                              zf::S s2082;
                              zf::Key k2105(632893703);
                              k2105.add(1273697517);
                              k2105.add(t2079);
                              k2105.add(p2100);
                              k2105.add(a0);
                              k2105.add(a1);
                              if (!rt.look(k2105, s2082)) {
                                zf::Acc acc2086(st);
                                for (zf::Arcs it2083(st, t2079); it2083.next();) {
                                  rt.tick();
                                  const zf::Label h2084 = it2083.label;
                                  const zf::S t2085 = it2083.target;
                                  const zf::Path hp2101 = zf::Path::one(h2084);
                                  const zf::Path p2102 = zf::Path::cat(p2100, hp2101);
                                  const zf::Path p2103 = zf::Path::cat(a0, p2102);
                                  const zf::S s2104 = r24(rt, p2103, a1, t2085);
                                  const zf::S r2087 = s2104;
                                  acc2086.add(r2087);
                                }
                                s2082 = acc2086.done();
                                rt.keep(k2105, s2082);
                              }
                              const zf::S r2081 = s2082;
                              acc2080.add(r2081);
                            }
                            s2076 = acc2080.done();
                            rt.keep(k2106, s2076);
                          }
                          const zf::S r2075 = s2076;
                          acc2074.add(r2075);
                        }
                        s2070 = acc2074.done();
                        rt.keep(k2107, s2070);
                      }
                      const zf::S r2069 = s2070;
                      acc2068.add(r2069);
                    }
                    s2064 = acc2068.done();
                    rt.keep(k2108, s2064);
                  }
                  const zf::S r2063 = s2064;
                  acc2062.add(r2063);
                }
                s2058 = acc2062.done();
                rt.keep(k2109, s2058);
              }
              const zf::S r2057 = s2058;
              acc2056.add(r2057);
            }
            s2052 = acc2056.done();
            rt.keep(k2110, s2052);
          }
          const zf::S r2051 = s2052;
          acc2050.add(r2051);
        }
        s2046 = acc2050.done();
        rt.keep(k2111, s2046);
      }
      const zf::S r2045 = s2046;
      acc2044.add(r2045);
    }
    s2039 = acc2044.done();
  }
  res1980 = zf::mat(st, zf::uni(zf::base(s1981), zf::base(s2039)));
  rt.keep(k1979, res1980);
  return res1980;
}
static zf::S r25(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2112(-26);
  k2112.add(a0);
  k2112.add(b0);
  zf::S res2113;
  if (rt.look(k2112, res2113)) return res2113;
  const zf::S s2115 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2163 = zf::Path::cat(a0, K[2]);
  zf::S s2114;
  {
    zf::Acc acc2119(st);
    for (zf::Arcs it2116(st, s2115); it2116.next();) {
      rt.tick();
      const zf::Label h2117 = it2116.label;
      const zf::S t2118 = it2116.target;
      zf::S s2121;
      zf::Key k2171(2124853627);
      k2171.add(-62174861);
      k2171.add(t2118);
      k2171.add(p2163);
      if (!rt.look(k2171, s2121)) {
        zf::Acc acc2125(st);
        for (zf::Arcs it2122(st, t2118); it2122.next();) {
          rt.tick();
          const zf::Label h2123 = it2122.label;
          const zf::S t2124 = it2122.target;
          zf::S s2127;
          zf::Key k2170(-1494860104);
          k2170.add(731643767);
          k2170.add(t2124);
          k2170.add(p2163);
          if (!rt.look(k2170, s2127)) {
            zf::Acc acc2131(st);
            for (zf::Arcs it2128(st, t2124); it2128.next();) {
              rt.tick();
              const zf::Label h2129 = it2128.label;
              const zf::S t2130 = it2128.target;
              zf::S s2133;
              zf::Key k2169(187698345);
              k2169.add(-496692551);
              k2169.add(t2130);
              k2169.add(p2163);
              if (!rt.look(k2169, s2133)) {
                zf::Acc acc2137(st);
                for (zf::Arcs it2134(st, t2130); it2134.next();) {
                  rt.tick();
                  const zf::Label h2135 = it2134.label;
                  const zf::S t2136 = it2134.target;
                  zf::S s2139;
                  zf::Key k2168(-702111342);
                  k2168.add(1967705104);
                  k2168.add(t2136);
                  k2168.add(p2163);
                  if (!rt.look(k2168, s2139)) {
                    zf::Acc acc2143(st);
                    for (zf::Arcs it2140(st, t2136); it2140.next();) {
                      rt.tick();
                      const zf::Label h2141 = it2140.label;
                      const zf::S t2142 = it2140.target;
                      zf::S s2145;
                      zf::Key k2167(-985504778);
                      k2167.add(139252269);
                      k2167.add(t2142);
                      k2167.add(p2163);
                      if (!rt.look(k2167, s2145)) {
                        zf::Acc acc2149(st);
                        for (zf::Arcs it2146(st, t2142); it2146.next();) {
                          rt.tick();
                          const zf::Label h2147 = it2146.label;
                          const zf::S t2148 = it2146.target;
                          zf::S s2151;
                          zf::Key k2166(-1300427129);
                          k2166.add(-1555053328);
                          k2166.add(t2148);
                          k2166.add(p2163);
                          if (!rt.look(k2166, s2151)) {
                            zf::Acc acc2155(st);
                            for (zf::Arcs it2152(st, t2148); it2152.next();) {
                              rt.tick();
                              const zf::Label h2153 = it2152.label;
                              const zf::S t2154 = it2152.target;
                              zf::S s2157;
                              zf::Key k2165(-39781651);
                              k2165.add(1518568633);
                              k2165.add(t2154);
                              k2165.add(p2163);
                              if (!rt.look(k2165, s2157)) {
                                zf::Acc acc2161(st);
                                for (zf::Arcs it2158(st, t2154); it2158.next();) {
                                  rt.tick();
                                  const zf::Label h2159 = it2158.label;
                                  const zf::S t2160 = it2158.target;
                                  const zf::S s2164 = r32(rt, p2163, t2160);
                                  const zf::S r2162 = s2164;
                                  acc2161.add(r2162);
                                }
                                s2157 = acc2161.done();
                                rt.keep(k2165, s2157);
                              }
                              const zf::S r2156 = s2157;
                              acc2155.add(r2156);
                            }
                            s2151 = acc2155.done();
                            rt.keep(k2166, s2151);
                          }
                          const zf::S r2150 = s2151;
                          acc2149.add(r2150);
                        }
                        s2145 = acc2149.done();
                        rt.keep(k2167, s2145);
                      }
                      const zf::S r2144 = s2145;
                      acc2143.add(r2144);
                    }
                    s2139 = acc2143.done();
                    rt.keep(k2168, s2139);
                  }
                  const zf::S r2138 = s2139;
                  acc2137.add(r2138);
                }
                s2133 = acc2137.done();
                rt.keep(k2169, s2133);
              }
              const zf::S r2132 = s2133;
              acc2131.add(r2132);
            }
            s2127 = acc2131.done();
            rt.keep(k2170, s2127);
          }
          const zf::S r2126 = s2127;
          acc2125.add(r2126);
        }
        s2121 = acc2125.done();
        rt.keep(k2171, s2121);
      }
      const zf::S r2120 = s2121;
      acc2119.add(r2120);
    }
    s2114 = acc2119.done();
  }
  const zf::S s2173 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2172;
  {
    zf::Acc acc2177(st);
    for (zf::Arcs it2174(st, s2173); it2174.next();) {
      rt.tick();
      const zf::Label h2175 = it2174.label;
      const zf::S t2176 = it2174.target;
      const zf::Path hp2221 = zf::Path::one(h2175);
      zf::S s2179;
      zf::Key k2244(2037249748);
      k2244.add(997884139);
      k2244.add(t2176);
      k2244.add(hp2221);
      k2244.add(a0);
      if (!rt.look(k2244, s2179)) {
        zf::Acc acc2183(st);
        for (zf::Arcs it2180(st, t2176); it2180.next();) {
          rt.tick();
          const zf::Label h2181 = it2180.label;
          const zf::S t2182 = it2180.target;
          const zf::Path hp2222 = zf::Path::one(h2181);
          const zf::Path p2223 = zf::Path::cat(hp2221, hp2222);
          zf::S s2185;
          zf::Key k2243(427928843);
          k2243.add(-327243926);
          k2243.add(t2182);
          k2243.add(p2223);
          k2243.add(a0);
          if (!rt.look(k2243, s2185)) {
            zf::Acc acc2189(st);
            for (zf::Arcs it2186(st, t2182); it2186.next();) {
              rt.tick();
              const zf::Label h2187 = it2186.label;
              const zf::S t2188 = it2186.target;
              const zf::Path hp2224 = zf::Path::one(h2187);
              const zf::Path p2225 = zf::Path::cat(p2223, hp2224);
              zf::S s2191;
              zf::Key k2242(-920475025);
              k2242.add(-1652680393);
              k2242.add(t2188);
              k2242.add(p2225);
              k2242.add(a0);
              if (!rt.look(k2242, s2191)) {
                zf::Acc acc2195(st);
                for (zf::Arcs it2192(st, t2188); it2192.next();) {
                  rt.tick();
                  const zf::Label h2193 = it2192.label;
                  const zf::S t2194 = it2192.target;
                  const zf::Path hp2226 = zf::Path::one(h2193);
                  const zf::Path p2227 = zf::Path::cat(p2225, hp2226);
                  zf::S s2197;
                  zf::Key k2241(793644491);
                  k2241.add(-1180476276);
                  k2241.add(t2194);
                  k2241.add(p2227);
                  k2241.add(a0);
                  if (!rt.look(k2241, s2197)) {
                    zf::Acc acc2201(st);
                    for (zf::Arcs it2198(st, t2194); it2198.next();) {
                      rt.tick();
                      const zf::Label h2199 = it2198.label;
                      const zf::S t2200 = it2198.target;
                      const zf::Path hp2228 = zf::Path::one(h2199);
                      const zf::Path p2229 = zf::Path::cat(p2227, hp2228);
                      zf::S s2203;
                      zf::Key k2240(1296828294);
                      k2240.add(-1816632683);
                      k2240.add(t2200);
                      k2240.add(p2229);
                      k2240.add(a0);
                      if (!rt.look(k2240, s2203)) {
                        zf::Acc acc2207(st);
                        for (zf::Arcs it2204(st, t2200); it2204.next();) {
                          rt.tick();
                          const zf::Label h2205 = it2204.label;
                          const zf::S t2206 = it2204.target;
                          const zf::Path hp2230 = zf::Path::one(h2205);
                          const zf::Path p2231 = zf::Path::cat(p2229, hp2230);
                          zf::S s2209;
                          zf::Key k2239(-2030773661);
                          k2239.add(-1921967730);
                          k2239.add(t2206);
                          k2239.add(p2231);
                          k2239.add(a0);
                          if (!rt.look(k2239, s2209)) {
                            zf::Acc acc2213(st);
                            for (zf::Arcs it2210(st, t2206); it2210.next();) {
                              rt.tick();
                              const zf::Label h2211 = it2210.label;
                              const zf::S t2212 = it2210.target;
                              const zf::Path hp2232 = zf::Path::one(h2211);
                              const zf::Path p2233 = zf::Path::cat(p2231, hp2232);
                              zf::S s2215;
                              zf::Key k2238(1698090920);
                              k2238.add(-575702456);
                              k2238.add(t2212);
                              k2238.add(p2233);
                              k2238.add(a0);
                              if (!rt.look(k2238, s2215)) {
                                zf::Acc acc2219(st);
                                for (zf::Arcs it2216(st, t2212); it2216.next();) {
                                  rt.tick();
                                  const zf::Label h2217 = it2216.label;
                                  const zf::S t2218 = it2216.target;
                                  const zf::Path hp2234 = zf::Path::one(h2217);
                                  const zf::Path p2235 = zf::Path::cat(p2233, hp2234);
                                  const zf::Path p2236 = zf::Path::cat(a0, p2235);
                                  const zf::S s2237 = r25(rt, p2236, t2218);
                                  const zf::S r2220 = s2237;
                                  acc2219.add(r2220);
                                }
                                s2215 = acc2219.done();
                                rt.keep(k2238, s2215);
                              }
                              const zf::S r2214 = s2215;
                              acc2213.add(r2214);
                            }
                            s2209 = acc2213.done();
                            rt.keep(k2239, s2209);
                          }
                          const zf::S r2208 = s2209;
                          acc2207.add(r2208);
                        }
                        s2203 = acc2207.done();
                        rt.keep(k2240, s2203);
                      }
                      const zf::S r2202 = s2203;
                      acc2201.add(r2202);
                    }
                    s2197 = acc2201.done();
                    rt.keep(k2241, s2197);
                  }
                  const zf::S r2196 = s2197;
                  acc2195.add(r2196);
                }
                s2191 = acc2195.done();
                rt.keep(k2242, s2191);
              }
              const zf::S r2190 = s2191;
              acc2189.add(r2190);
            }
            s2185 = acc2189.done();
            rt.keep(k2243, s2185);
          }
          const zf::S r2184 = s2185;
          acc2183.add(r2184);
        }
        s2179 = acc2183.done();
        rt.keep(k2244, s2179);
      }
      const zf::S r2178 = s2179;
      acc2177.add(r2178);
    }
    s2172 = acc2177.done();
  }
  res2113 = zf::mat(st, zf::uni(zf::base(s2114), zf::base(s2172)));
  rt.keep(k2112, res2113);
  return res2113;
}
static zf::S r26(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2245(-27);
  k2245.add(a0);
  k2245.add(a1);
  k2245.add(b0);
  k2245.add(b1);
  zf::S res2246;
  if (rt.look(k2245, res2246)) return res2246;
  const zf::S s2248 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2296 = zf::Path::cat(a0, K[2]);
  zf::S s2247;
  {
    zf::Acc acc2252(st);
    for (zf::Arcs it2249(st, s2248); it2249.next();) {
      rt.tick();
      const zf::Label h2250 = it2249.label;
      const zf::S t2251 = it2249.target;
      zf::S s2254;
      zf::Key k2304(1645657348);
      k2304.add(-587214566);
      k2304.add(t2251);
      k2304.add(p2296);
      k2304.add(a1);
      k2304.add(b1);
      if (!rt.look(k2304, s2254)) {
        zf::Acc acc2258(st);
        for (zf::Arcs it2255(st, t2251); it2255.next();) {
          rt.tick();
          const zf::Label h2256 = it2255.label;
          const zf::S t2257 = it2255.target;
          zf::S s2260;
          zf::Key k2303(-1779821781);
          k2303.add(-1819355704);
          k2303.add(t2257);
          k2303.add(p2296);
          k2303.add(a1);
          k2303.add(b1);
          if (!rt.look(k2303, s2260)) {
            zf::Acc acc2264(st);
            for (zf::Arcs it2261(st, t2257); it2261.next();) {
              rt.tick();
              const zf::Label h2262 = it2261.label;
              const zf::S t2263 = it2261.target;
              zf::S s2266;
              zf::Key k2302(-1881127916);
              k2302.add(1539650756);
              k2302.add(t2263);
              k2302.add(p2296);
              k2302.add(a1);
              k2302.add(b1);
              if (!rt.look(k2302, s2266)) {
                zf::Acc acc2270(st);
                for (zf::Arcs it2267(st, t2263); it2267.next();) {
                  rt.tick();
                  const zf::Label h2268 = it2267.label;
                  const zf::S t2269 = it2267.target;
                  zf::S s2272;
                  zf::Key k2301(-615831356);
                  k2301.add(-673194066);
                  k2301.add(t2269);
                  k2301.add(p2296);
                  k2301.add(a1);
                  k2301.add(b1);
                  if (!rt.look(k2301, s2272)) {
                    zf::Acc acc2276(st);
                    for (zf::Arcs it2273(st, t2269); it2273.next();) {
                      rt.tick();
                      const zf::Label h2274 = it2273.label;
                      const zf::S t2275 = it2273.target;
                      zf::S s2278;
                      zf::Key k2300(-1442632379);
                      k2300.add(-710505818);
                      k2300.add(t2275);
                      k2300.add(p2296);
                      k2300.add(a1);
                      k2300.add(b1);
                      if (!rt.look(k2300, s2278)) {
                        zf::Acc acc2282(st);
                        for (zf::Arcs it2279(st, t2275); it2279.next();) {
                          rt.tick();
                          const zf::Label h2280 = it2279.label;
                          const zf::S t2281 = it2279.target;
                          zf::S s2284;
                          zf::Key k2299(-2024161222);
                          k2299.add(1283981955);
                          k2299.add(t2281);
                          k2299.add(p2296);
                          k2299.add(a1);
                          k2299.add(b1);
                          if (!rt.look(k2299, s2284)) {
                            zf::Acc acc2288(st);
                            for (zf::Arcs it2285(st, t2281); it2285.next();) {
                              rt.tick();
                              const zf::Label h2286 = it2285.label;
                              const zf::S t2287 = it2285.target;
                              zf::S s2290;
                              zf::Key k2298(2028969396);
                              k2298.add(-388449034);
                              k2298.add(t2287);
                              k2298.add(p2296);
                              k2298.add(a1);
                              k2298.add(b1);
                              if (!rt.look(k2298, s2290)) {
                                zf::Acc acc2294(st);
                                for (zf::Arcs it2291(st, t2287); it2291.next();) {
                                  rt.tick();
                                  const zf::Label h2292 = it2291.label;
                                  const zf::S t2293 = it2291.target;
                                  const zf::S s2297 = r33(rt, p2296, a1, t2293, b1);
                                  const zf::S r2295 = s2297;
                                  acc2294.add(r2295);
                                }
                                s2290 = acc2294.done();
                                rt.keep(k2298, s2290);
                              }
                              const zf::S r2289 = s2290;
                              acc2288.add(r2289);
                            }
                            s2284 = acc2288.done();
                            rt.keep(k2299, s2284);
                          }
                          const zf::S r2283 = s2284;
                          acc2282.add(r2283);
                        }
                        s2278 = acc2282.done();
                        rt.keep(k2300, s2278);
                      }
                      const zf::S r2277 = s2278;
                      acc2276.add(r2277);
                    }
                    s2272 = acc2276.done();
                    rt.keep(k2301, s2272);
                  }
                  const zf::S r2271 = s2272;
                  acc2270.add(r2271);
                }
                s2266 = acc2270.done();
                rt.keep(k2302, s2266);
              }
              const zf::S r2265 = s2266;
              acc2264.add(r2265);
            }
            s2260 = acc2264.done();
            rt.keep(k2303, s2260);
          }
          const zf::S r2259 = s2260;
          acc2258.add(r2259);
        }
        s2254 = acc2258.done();
        rt.keep(k2304, s2254);
      }
      const zf::S r2253 = s2254;
      acc2252.add(r2253);
    }
    s2247 = acc2252.done();
  }
  const zf::S s2306 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2305;
  {
    zf::Acc acc2310(st);
    for (zf::Arcs it2307(st, s2306); it2307.next();) {
      rt.tick();
      const zf::Label h2308 = it2307.label;
      const zf::S t2309 = it2307.target;
      const zf::Path hp2354 = zf::Path::one(h2308);
      zf::S s2312;
      zf::Key k2377(2069535755);
      k2377.add(-255518039);
      k2377.add(t2309);
      k2377.add(hp2354);
      k2377.add(a0);
      k2377.add(a1);
      k2377.add(b1);
      if (!rt.look(k2377, s2312)) {
        zf::Acc acc2316(st);
        for (zf::Arcs it2313(st, t2309); it2313.next();) {
          rt.tick();
          const zf::Label h2314 = it2313.label;
          const zf::S t2315 = it2313.target;
          const zf::Path hp2355 = zf::Path::one(h2314);
          const zf::Path p2356 = zf::Path::cat(hp2354, hp2355);
          zf::S s2318;
          zf::Key k2376(188787930);
          k2376.add(-1774446458);
          k2376.add(t2315);
          k2376.add(p2356);
          k2376.add(a0);
          k2376.add(a1);
          k2376.add(b1);
          if (!rt.look(k2376, s2318)) {
            zf::Acc acc2322(st);
            for (zf::Arcs it2319(st, t2315); it2319.next();) {
              rt.tick();
              const zf::Label h2320 = it2319.label;
              const zf::S t2321 = it2319.target;
              const zf::Path hp2357 = zf::Path::one(h2320);
              const zf::Path p2358 = zf::Path::cat(p2356, hp2357);
              zf::S s2324;
              zf::Key k2375(1848140728);
              k2375.add(-1247762163);
              k2375.add(t2321);
              k2375.add(p2358);
              k2375.add(a0);
              k2375.add(a1);
              k2375.add(b1);
              if (!rt.look(k2375, s2324)) {
                zf::Acc acc2328(st);
                for (zf::Arcs it2325(st, t2321); it2325.next();) {
                  rt.tick();
                  const zf::Label h2326 = it2325.label;
                  const zf::S t2327 = it2325.target;
                  const zf::Path hp2359 = zf::Path::one(h2326);
                  const zf::Path p2360 = zf::Path::cat(p2358, hp2359);
                  zf::S s2330;
                  zf::Key k2374(330311363);
                  k2374.add(2063243728);
                  k2374.add(t2327);
                  k2374.add(p2360);
                  k2374.add(a0);
                  k2374.add(a1);
                  k2374.add(b1);
                  if (!rt.look(k2374, s2330)) {
                    zf::Acc acc2334(st);
                    for (zf::Arcs it2331(st, t2327); it2331.next();) {
                      rt.tick();
                      const zf::Label h2332 = it2331.label;
                      const zf::S t2333 = it2331.target;
                      const zf::Path hp2361 = zf::Path::one(h2332);
                      const zf::Path p2362 = zf::Path::cat(p2360, hp2361);
                      zf::S s2336;
                      zf::Key k2373(1370806597);
                      k2373.add(1723230691);
                      k2373.add(t2333);
                      k2373.add(p2362);
                      k2373.add(a0);
                      k2373.add(a1);
                      k2373.add(b1);
                      if (!rt.look(k2373, s2336)) {
                        zf::Acc acc2340(st);
                        for (zf::Arcs it2337(st, t2333); it2337.next();) {
                          rt.tick();
                          const zf::Label h2338 = it2337.label;
                          const zf::S t2339 = it2337.target;
                          const zf::Path hp2363 = zf::Path::one(h2338);
                          const zf::Path p2364 = zf::Path::cat(p2362, hp2363);
                          zf::S s2342;
                          zf::Key k2372(-550845464);
                          k2372.add(1433542244);
                          k2372.add(t2339);
                          k2372.add(p2364);
                          k2372.add(a0);
                          k2372.add(a1);
                          k2372.add(b1);
                          if (!rt.look(k2372, s2342)) {
                            zf::Acc acc2346(st);
                            for (zf::Arcs it2343(st, t2339); it2343.next();) {
                              rt.tick();
                              const zf::Label h2344 = it2343.label;
                              const zf::S t2345 = it2343.target;
                              const zf::Path hp2365 = zf::Path::one(h2344);
                              const zf::Path p2366 = zf::Path::cat(p2364, hp2365);
                              zf::S s2348;
                              zf::Key k2371(-320536131);
                              k2371.add(-1995949215);
                              k2371.add(t2345);
                              k2371.add(p2366);
                              k2371.add(a0);
                              k2371.add(a1);
                              k2371.add(b1);
                              if (!rt.look(k2371, s2348)) {
                                zf::Acc acc2352(st);
                                for (zf::Arcs it2349(st, t2345); it2349.next();) {
                                  rt.tick();
                                  const zf::Label h2350 = it2349.label;
                                  const zf::S t2351 = it2349.target;
                                  const zf::Path hp2367 = zf::Path::one(h2350);
                                  const zf::Path p2368 = zf::Path::cat(p2366, hp2367);
                                  const zf::Path p2369 = zf::Path::cat(a0, p2368);
                                  const zf::S s2370 = r26(rt, p2369, a1, t2351, b1);
                                  const zf::S r2353 = s2370;
                                  acc2352.add(r2353);
                                }
                                s2348 = acc2352.done();
                                rt.keep(k2371, s2348);
                              }
                              const zf::S r2347 = s2348;
                              acc2346.add(r2347);
                            }
                            s2342 = acc2346.done();
                            rt.keep(k2372, s2342);
                          }
                          const zf::S r2341 = s2342;
                          acc2340.add(r2341);
                        }
                        s2336 = acc2340.done();
                        rt.keep(k2373, s2336);
                      }
                      const zf::S r2335 = s2336;
                      acc2334.add(r2335);
                    }
                    s2330 = acc2334.done();
                    rt.keep(k2374, s2330);
                  }
                  const zf::S r2329 = s2330;
                  acc2328.add(r2329);
                }
                s2324 = acc2328.done();
                rt.keep(k2375, s2324);
              }
              const zf::S r2323 = s2324;
              acc2322.add(r2323);
            }
            s2318 = acc2322.done();
            rt.keep(k2376, s2318);
          }
          const zf::S r2317 = s2318;
          acc2316.add(r2317);
        }
        s2312 = acc2316.done();
        rt.keep(k2377, s2312);
      }
      const zf::S r2311 = s2312;
      acc2310.add(r2311);
    }
    s2305 = acc2310.done();
  }
  res2246 = zf::mat(st, zf::uni(zf::base(s2247), zf::base(s2305)));
  rt.keep(k2245, res2246);
  return res2246;
}
static zf::S r27(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2378(-28);
  k2378.add(a0);
  k2378.add(b0);
  k2378.add(b1);
  zf::S res2379;
  if (rt.look(k2378, res2379)) return res2379;
  const zf::S s2381 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2388 = zf::Path::cat(a0, K[2]);
  zf::S s2380;
  {
    zf::Acc acc2385(st);
    for (zf::Arcs it2382(st, s2381); it2382.next();) {
      rt.tick();
      const zf::Label h2383 = it2382.label;
      const zf::S t2384 = it2382.target;
      zf::Key k2387(-216190677);
      k2387.add(868734747);
      k2387.add(h2383);
      k2387.add(t2384);
      k2387.add(p2388);
      k2387.add(b1);
      zf::S r2386;
      if (!rt.look(k2387, r2386)) {
        zf::S s2389;
        zf::Key k2445(-888905238);
        k2445.add(1786894905);
        k2445.add(t2384);
        k2445.add(p2388);
        k2445.add(b1);
        if (!rt.look(k2445, s2389)) {
          zf::Acc acc2393(st);
          for (zf::Arcs it2390(st, t2384); it2390.next();) {
            rt.tick();
            const zf::Label h2391 = it2390.label;
            const zf::S t2392 = it2390.target;
            zf::Key k2395(-888905238);
            k2395.add(-1786894906);
            k2395.add(h2391);
            k2395.add(t2392);
            k2395.add(p2388);
            k2395.add(b1);
            zf::S r2394;
            if (!rt.look(k2395, r2394)) {
              zf::S s2396;
              zf::Key k2444(-246686549);
              k2444.add(2135398815);
              k2444.add(t2392);
              k2444.add(p2388);
              k2444.add(b1);
              if (!rt.look(k2444, s2396)) {
                zf::Acc acc2400(st);
                for (zf::Arcs it2397(st, t2392); it2397.next();) {
                  rt.tick();
                  const zf::Label h2398 = it2397.label;
                  const zf::S t2399 = it2397.target;
                  zf::Key k2402(-246686549);
                  k2402.add(-2135398816);
                  k2402.add(h2398);
                  k2402.add(t2399);
                  k2402.add(p2388);
                  k2402.add(b1);
                  zf::S r2401;
                  if (!rt.look(k2402, r2401)) {
                    zf::S s2403;
                    zf::Key k2443(-704425851);
                    k2443.add(117836323);
                    k2443.add(t2399);
                    k2443.add(p2388);
                    k2443.add(b1);
                    if (!rt.look(k2443, s2403)) {
                      zf::Acc acc2407(st);
                      for (zf::Arcs it2404(st, t2399); it2404.next();) {
                        rt.tick();
                        const zf::Label h2405 = it2404.label;
                        const zf::S t2406 = it2404.target;
                        zf::Key k2409(-704425851);
                        k2409.add(-117836324);
                        k2409.add(h2405);
                        k2409.add(t2406);
                        k2409.add(p2388);
                        k2409.add(b1);
                        zf::S r2408;
                        if (!rt.look(k2409, r2408)) {
                          zf::S s2410;
                          zf::Key k2442(-1013835639);
                          k2442.add(-1314688411);
                          k2442.add(t2406);
                          k2442.add(p2388);
                          k2442.add(b1);
                          if (!rt.look(k2442, s2410)) {
                            zf::Acc acc2414(st);
                            for (zf::Arcs it2411(st, t2406); it2411.next();) {
                              rt.tick();
                              const zf::Label h2412 = it2411.label;
                              const zf::S t2413 = it2411.target;
                              zf::Key k2416(-1013835639);
                              k2416.add(1314688410);
                              k2416.add(h2412);
                              k2416.add(t2413);
                              k2416.add(p2388);
                              k2416.add(b1);
                              zf::S r2415;
                              if (!rt.look(k2416, r2415)) {
                                zf::S s2417;
                                zf::Key k2441(-289531180);
                                k2441.add(1269192581);
                                k2441.add(t2413);
                                k2441.add(p2388);
                                k2441.add(b1);
                                if (!rt.look(k2441, s2417)) {
                                  zf::Acc acc2421(st);
                                  for (zf::Arcs it2418(st, t2413); it2418.next();) {
                                    rt.tick();
                                    const zf::Label h2419 = it2418.label;
                                    const zf::S t2420 = it2418.target;
                                    zf::Key k2423(-289531180);
                                    k2423.add(-1269192582);
                                    k2423.add(h2419);
                                    k2423.add(t2420);
                                    k2423.add(p2388);
                                    k2423.add(b1);
                                    zf::S r2422;
                                    if (!rt.look(k2423, r2422)) {
                                      zf::S s2424;
                                      zf::Key k2440(-1070490139);
                                      k2440.add(1749314851);
                                      k2440.add(t2420);
                                      k2440.add(p2388);
                                      k2440.add(b1);
                                      if (!rt.look(k2440, s2424)) {
                                        zf::Acc acc2428(st);
                                        for (zf::Arcs it2425(st, t2420); it2425.next();) {
                                          rt.tick();
                                          const zf::Label h2426 = it2425.label;
                                          const zf::S t2427 = it2425.target;
                                          zf::Key k2430(-1070490139);
                                          k2430.add(-1749314852);
                                          k2430.add(h2426);
                                          k2430.add(t2427);
                                          k2430.add(p2388);
                                          k2430.add(b1);
                                          zf::S r2429;
                                          if (!rt.look(k2430, r2429)) {
                                            zf::S s2431;
                                            zf::Key k2439(-2023805914);
                                            k2439.add(-1276189345);
                                            k2439.add(t2427);
                                            k2439.add(p2388);
                                            k2439.add(b1);
                                            if (!rt.look(k2439, s2431)) {
                                              zf::Acc acc2435(st);
                                              for (zf::Arcs it2432(st, t2427); it2432.next();) {
                                                rt.tick();
                                                const zf::Label h2433 = it2432.label;
                                                const zf::S t2434 = it2432.target;
                                                zf::Key k2437(-2023805914);
                                                k2437.add(1276189344);
                                                k2437.add(h2433);
                                                k2437.add(t2434);
                                                k2437.add(p2388);
                                                k2437.add(b1);
                                                zf::S r2436;
                                                if (!rt.look(k2437, r2436)) {
                                                const zf::S s2438 = r34(rt, p2388, t2434, b1);
                                                  r2436 = s2438;
                                                  rt.keep(k2437, r2436);
                                                }
                                                acc2435.add(r2436);
                                              }
                                              s2431 = acc2435.done();
                                              rt.keep(k2439, s2431);
                                            }
                                            r2429 = s2431;
                                            rt.keep(k2430, r2429);
                                          }
                                          acc2428.add(r2429);
                                        }
                                        s2424 = acc2428.done();
                                        rt.keep(k2440, s2424);
                                      }
                                      r2422 = s2424;
                                      rt.keep(k2423, r2422);
                                    }
                                    acc2421.add(r2422);
                                  }
                                  s2417 = acc2421.done();
                                  rt.keep(k2441, s2417);
                                }
                                r2415 = s2417;
                                rt.keep(k2416, r2415);
                              }
                              acc2414.add(r2415);
                            }
                            s2410 = acc2414.done();
                            rt.keep(k2442, s2410);
                          }
                          r2408 = s2410;
                          rt.keep(k2409, r2408);
                        }
                        acc2407.add(r2408);
                      }
                      s2403 = acc2407.done();
                      rt.keep(k2443, s2403);
                    }
                    r2401 = s2403;
                    rt.keep(k2402, r2401);
                  }
                  acc2400.add(r2401);
                }
                s2396 = acc2400.done();
                rt.keep(k2444, s2396);
              }
              r2394 = s2396;
              rt.keep(k2395, r2394);
            }
            acc2393.add(r2394);
          }
          s2389 = acc2393.done();
          rt.keep(k2445, s2389);
        }
        r2386 = s2389;
        rt.keep(k2387, r2386);
      }
      acc2385.add(r2386);
    }
    s2380 = acc2385.done();
  }
  const zf::S s2447 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2446;
  {
    zf::Acc acc2451(st);
    for (zf::Arcs it2448(st, s2447); it2448.next();) {
      rt.tick();
      const zf::Label h2449 = it2448.label;
      const zf::S t2450 = it2448.target;
      zf::Key k2453(1798126874);
      k2453.add(1254902310);
      k2453.add(h2449);
      k2453.add(t2450);
      k2453.add(a0);
      k2453.add(b1);
      zf::S r2452;
      if (!rt.look(k2453, r2452)) {
        const zf::Path hp2461 = zf::Path::one(h2449);
        zf::S s2454;
        zf::Key k2526(-1331122480);
        k2526.add(-1912597646);
        k2526.add(t2450);
        k2526.add(hp2461);
        k2526.add(a0);
        k2526.add(b1);
        if (!rt.look(k2526, s2454)) {
          zf::Acc acc2458(st);
          for (zf::Arcs it2455(st, t2450); it2455.next();) {
            rt.tick();
            const zf::Label h2456 = it2455.label;
            const zf::S t2457 = it2455.target;
            zf::Key k2460(-1331122480);
            k2460.add(1912597645);
            k2460.add(h2456);
            k2460.add(t2457);
            k2460.add(hp2461);
            k2460.add(a0);
            k2460.add(b1);
            zf::S r2459;
            if (!rt.look(k2460, r2459)) {
              const zf::Path hp2469 = zf::Path::one(h2456);
              const zf::Path p2470 = zf::Path::cat(hp2461, hp2469);
              zf::S s2462;
              zf::Key k2525(-1496758938);
              k2525.add(735592090);
              k2525.add(t2457);
              k2525.add(p2470);
              k2525.add(a0);
              k2525.add(b1);
              if (!rt.look(k2525, s2462)) {
                zf::Acc acc2466(st);
                for (zf::Arcs it2463(st, t2457); it2463.next();) {
                  rt.tick();
                  const zf::Label h2464 = it2463.label;
                  const zf::S t2465 = it2463.target;
                  zf::Key k2468(-1496758938);
                  k2468.add(-735592091);
                  k2468.add(h2464);
                  k2468.add(t2465);
                  k2468.add(p2470);
                  k2468.add(a0);
                  k2468.add(b1);
                  zf::S r2467;
                  if (!rt.look(k2468, r2467)) {
                    const zf::Path hp2478 = zf::Path::one(h2464);
                    const zf::Path p2479 = zf::Path::cat(p2470, hp2478);
                    zf::S s2471;
                    zf::Key k2524(-1194194068);
                    k2524.add(1589943954);
                    k2524.add(t2465);
                    k2524.add(p2479);
                    k2524.add(a0);
                    k2524.add(b1);
                    if (!rt.look(k2524, s2471)) {
                      zf::Acc acc2475(st);
                      for (zf::Arcs it2472(st, t2465); it2472.next();) {
                        rt.tick();
                        const zf::Label h2473 = it2472.label;
                        const zf::S t2474 = it2472.target;
                        zf::Key k2477(-1194194068);
                        k2477.add(-1589943955);
                        k2477.add(h2473);
                        k2477.add(t2474);
                        k2477.add(p2479);
                        k2477.add(a0);
                        k2477.add(b1);
                        zf::S r2476;
                        if (!rt.look(k2477, r2476)) {
                          const zf::Path hp2487 = zf::Path::one(h2473);
                          const zf::Path p2488 = zf::Path::cat(p2479, hp2487);
                          zf::S s2480;
                          zf::Key k2523(-390474648);
                          k2523.add(-798567704);
                          k2523.add(t2474);
                          k2523.add(p2488);
                          k2523.add(a0);
                          k2523.add(b1);
                          if (!rt.look(k2523, s2480)) {
                            zf::Acc acc2484(st);
                            for (zf::Arcs it2481(st, t2474); it2481.next();) {
                              rt.tick();
                              const zf::Label h2482 = it2481.label;
                              const zf::S t2483 = it2481.target;
                              zf::Key k2486(-390474648);
                              k2486.add(798567703);
                              k2486.add(h2482);
                              k2486.add(t2483);
                              k2486.add(p2488);
                              k2486.add(a0);
                              k2486.add(b1);
                              zf::S r2485;
                              if (!rt.look(k2486, r2485)) {
                                const zf::Path hp2496 = zf::Path::one(h2482);
                                const zf::Path p2497 = zf::Path::cat(p2488, hp2496);
                                zf::S s2489;
                                zf::Key k2522(-670829048);
                                k2522.add(-959100343);
                                k2522.add(t2483);
                                k2522.add(p2497);
                                k2522.add(a0);
                                k2522.add(b1);
                                if (!rt.look(k2522, s2489)) {
                                  zf::Acc acc2493(st);
                                  for (zf::Arcs it2490(st, t2483); it2490.next();) {
                                    rt.tick();
                                    const zf::Label h2491 = it2490.label;
                                    const zf::S t2492 = it2490.target;
                                    zf::Key k2495(-670829048);
                                    k2495.add(959100342);
                                    k2495.add(h2491);
                                    k2495.add(t2492);
                                    k2495.add(p2497);
                                    k2495.add(a0);
                                    k2495.add(b1);
                                    zf::S r2494;
                                    if (!rt.look(k2495, r2494)) {
                                      const zf::Path hp2505 = zf::Path::one(h2491);
                                      const zf::Path p2506 = zf::Path::cat(p2497, hp2505);
                                      zf::S s2498;
                                      zf::Key k2521(1447935425);
                                      k2521.add(-1878162374);
                                      k2521.add(t2492);
                                      k2521.add(p2506);
                                      k2521.add(a0);
                                      k2521.add(b1);
                                      if (!rt.look(k2521, s2498)) {
                                        zf::Acc acc2502(st);
                                        for (zf::Arcs it2499(st, t2492); it2499.next();) {
                                          rt.tick();
                                          const zf::Label h2500 = it2499.label;
                                          const zf::S t2501 = it2499.target;
                                          zf::Key k2504(1447935425);
                                          k2504.add(1878162373);
                                          k2504.add(h2500);
                                          k2504.add(t2501);
                                          k2504.add(p2506);
                                          k2504.add(a0);
                                          k2504.add(b1);
                                          zf::S r2503;
                                          if (!rt.look(k2504, r2503)) {
                                            const zf::Path hp2514 = zf::Path::one(h2500);
                                            const zf::Path p2515 = zf::Path::cat(p2506, hp2514);
                                            zf::S s2507;
                                            zf::Key k2520(1285047983);
                                            k2520.add(1001602999);
                                            k2520.add(t2501);
                                            k2520.add(p2515);
                                            k2520.add(a0);
                                            k2520.add(b1);
                                            if (!rt.look(k2520, s2507)) {
                                              zf::Acc acc2511(st);
                                              for (zf::Arcs it2508(st, t2501); it2508.next();) {
                                                rt.tick();
                                                const zf::Label h2509 = it2508.label;
                                                const zf::S t2510 = it2508.target;
                                                zf::Key k2513(1285047983);
                                                k2513.add(-1001603000);
                                                k2513.add(h2509);
                                                k2513.add(t2510);
                                                k2513.add(p2515);
                                                k2513.add(a0);
                                                k2513.add(b1);
                                                zf::S r2512;
                                                if (!rt.look(k2513, r2512)) {
                                                const zf::Path hp2516 = zf::Path::one(h2509);
                                                const zf::Path p2517 = zf::Path::cat(p2515, hp2516);
                                                const zf::Path p2518 = zf::Path::cat(a0, p2517);
                                                const zf::S s2519 = r27(rt, p2518, t2510, b1);
                                                  r2512 = s2519;
                                                  rt.keep(k2513, r2512);
                                                }
                                                acc2511.add(r2512);
                                              }
                                              s2507 = acc2511.done();
                                              rt.keep(k2520, s2507);
                                            }
                                            r2503 = s2507;
                                            rt.keep(k2504, r2503);
                                          }
                                          acc2502.add(r2503);
                                        }
                                        s2498 = acc2502.done();
                                        rt.keep(k2521, s2498);
                                      }
                                      r2494 = s2498;
                                      rt.keep(k2495, r2494);
                                    }
                                    acc2493.add(r2494);
                                  }
                                  s2489 = acc2493.done();
                                  rt.keep(k2522, s2489);
                                }
                                r2485 = s2489;
                                rt.keep(k2486, r2485);
                              }
                              acc2484.add(r2485);
                            }
                            s2480 = acc2484.done();
                            rt.keep(k2523, s2480);
                          }
                          r2476 = s2480;
                          rt.keep(k2477, r2476);
                        }
                        acc2475.add(r2476);
                      }
                      s2471 = acc2475.done();
                      rt.keep(k2524, s2471);
                    }
                    r2467 = s2471;
                    rt.keep(k2468, r2467);
                  }
                  acc2466.add(r2467);
                }
                s2462 = acc2466.done();
                rt.keep(k2525, s2462);
              }
              r2459 = s2462;
              rt.keep(k2460, r2459);
            }
            acc2458.add(r2459);
          }
          s2454 = acc2458.done();
          rt.keep(k2526, s2454);
        }
        r2452 = s2454;
        rt.keep(k2453, r2452);
      }
      acc2451.add(r2452);
    }
    s2446 = acc2451.done();
  }
  res2379 = zf::mat(st, zf::uni(zf::base(s2380), zf::base(s2446)));
  rt.keep(k2378, res2379);
  return res2379;
}
static zf::S r28(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2527(-29);
  k2527.add(a0);
  k2527.add(a1);
  k2527.add(b0);
  zf::S res2528;
  if (rt.look(k2527, res2528)) return res2528;
  const zf::S s2529 = r35(rt, K[1], a1, a0, b0);
  res2528 = s2529;
  rt.keep(k2527, res2528);
  return res2528;
}
static zf::S r29(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2530(-30);
  k2530.add(a0);
  k2530.add(a1);
  k2530.add(b0);
  zf::S res2531;
  if (rt.look(k2530, res2531)) return res2531;
  const zf::S s2532 = r36(rt, K[1], a1, a0, b0);
  res2531 = s2532;
  rt.keep(k2530, res2531);
  return res2531;
}
static zf::S r30(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2533(-31);
  k2533.add(a0);
  k2533.add(a1);
  k2533.add(b0);
  zf::S res2534;
  if (rt.look(k2533, res2534)) return res2534;
  const zf::S s2535 = r37(rt, K[1], a1, a0, b0);
  res2534 = s2535;
  rt.keep(k2533, res2534);
  return res2534;
}
static zf::S r31(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2536(-32);
  k2536.add(a0);
  k2536.add(a1);
  k2536.add(b0);
  zf::S res2537;
  if (rt.look(k2536, res2537)) return res2537;
  const zf::S s2538 = r38(rt, K[1], a0, a1, b0);
  res2537 = s2538;
  rt.keep(k2536, res2537);
  return res2537;
}
static zf::S r32(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2539(-33);
  k2539.add(a0);
  k2539.add(b0);
  zf::S res2540;
  if (rt.look(k2539, res2540)) return res2540;
  const zf::S s2541 = r39(rt, K[1], a0, b0);
  res2540 = s2541;
  rt.keep(k2539, res2540);
  return res2540;
}
static zf::S r33(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2542(-34);
  k2542.add(a0);
  k2542.add(a1);
  k2542.add(b0);
  k2542.add(b1);
  zf::S res2543;
  if (rt.look(k2542, res2543)) return res2543;
  const zf::S s2544 = st.unwrap(b0, a1);
  res2543 = zf::mat(st, zf::cat(zf::wrap(zf::base(s2544), a0), b1));
  rt.keep(k2542, res2543);
  return res2543;
}
static zf::S r34(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2545(-35);
  k2545.add(a0);
  k2545.add(b0);
  k2545.add(b1);
  zf::S res2546;
  if (rt.look(k2545, res2546)) return res2546;
  const zf::S s2547 = zf::mat(st, zf::single(st, a0));
  const zf::S s2548 = st.unwrap(b1, K[4]);
  const zf::S s2549 = st.unwrap(b1, K[5]);
  const zf::S s2550 = st.unwrap(b1, K[6]);
  const zf::S s2551 = st.unwrap(b1, K[3]);
  const zf::S s2552 = zf::mat(st, zf::cat(zf::base(s2551), s2548));
  res2546 = zf::mat(st, zf::union_of({zf::mat(st, zf::cat(zf::inter(zf::base(s2547), zf::single(st, K[3])), zf::mat(st, zf::cat(zf::cat(zf::base(s2548), s2549), s2550)))), zf::mat(st, zf::cat(zf::inter(zf::base(s2547), zf::single(st, K[4])), zf::mat(st, zf::cat(zf::cat(zf::base(s2551), s2549), s2550)))), zf::mat(st, zf::cat(zf::inter(zf::base(s2547), zf::single(st, K[5])), zf::mat(st, zf::cat(zf::base(s2552), s2550)))), zf::mat(st, zf::cat(zf::inter(zf::base(s2547), zf::single(st, K[6])), zf::mat(st, zf::cat(zf::base(s2552), s2549))))}));
  rt.keep(k2545, res2546);
  return res2546;
}
static zf::S r35(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2553(-36);
  k2553.add(a0);
  k2553.add(a1);
  k2553.add(a2);
  k2553.add(b0);
  zf::S res2554;
  if (rt.look(k2553, res2554)) return res2554;
  const zf::S s2556 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2604 = zf::Path::cat(a0, K[2]);
  zf::S s2555;
  {
    zf::Acc acc2560(st);
    for (zf::Arcs it2557(st, s2556); it2557.next();) {
      rt.tick();
      const zf::Label h2558 = it2557.label;
      const zf::S t2559 = it2557.target;
      zf::S s2562;
      zf::Key k2612(1704495300);
      k2612.add(1359926376);
      k2612.add(t2559);
      k2612.add(p2604);
      k2612.add(a1);
      k2612.add(a2);
      if (!rt.look(k2612, s2562)) {
        zf::Acc acc2566(st);
        for (zf::Arcs it2563(st, t2559); it2563.next();) {
          rt.tick();
          const zf::Label h2564 = it2563.label;
          const zf::S t2565 = it2563.target;
          zf::S s2568;
          zf::Key k2611(1168885956);
          k2611.add(908112699);
          k2611.add(t2565);
          k2611.add(p2604);
          k2611.add(a1);
          k2611.add(a2);
          if (!rt.look(k2611, s2568)) {
            zf::Acc acc2572(st);
            for (zf::Arcs it2569(st, t2565); it2569.next();) {
              rt.tick();
              const zf::Label h2570 = it2569.label;
              const zf::S t2571 = it2569.target;
              zf::S s2574;
              zf::Key k2610(107243283);
              k2610.add(447695028);
              k2610.add(t2571);
              k2610.add(p2604);
              k2610.add(a1);
              k2610.add(a2);
              if (!rt.look(k2610, s2574)) {
                zf::Acc acc2578(st);
                for (zf::Arcs it2575(st, t2571); it2575.next();) {
                  rt.tick();
                  const zf::Label h2576 = it2575.label;
                  const zf::S t2577 = it2575.target;
                  zf::S s2580;
                  zf::Key k2609(-647320407);
                  k2609.add(-801867853);
                  k2609.add(t2577);
                  k2609.add(p2604);
                  k2609.add(a1);
                  k2609.add(a2);
                  if (!rt.look(k2609, s2580)) {
                    zf::Acc acc2584(st);
                    for (zf::Arcs it2581(st, t2577); it2581.next();) {
                      rt.tick();
                      const zf::Label h2582 = it2581.label;
                      const zf::S t2583 = it2581.target;
                      zf::S s2586;
                      zf::Key k2608(1594207390);
                      k2608.add(732216216);
                      k2608.add(t2583);
                      k2608.add(p2604);
                      k2608.add(a1);
                      k2608.add(a2);
                      if (!rt.look(k2608, s2586)) {
                        zf::Acc acc2590(st);
                        for (zf::Arcs it2587(st, t2583); it2587.next();) {
                          rt.tick();
                          const zf::Label h2588 = it2587.label;
                          const zf::S t2589 = it2587.target;
                          zf::S s2592;
                          zf::Key k2607(1226104969);
                          k2607.add(-1398446013);
                          k2607.add(t2589);
                          k2607.add(p2604);
                          k2607.add(a1);
                          k2607.add(a2);
                          if (!rt.look(k2607, s2592)) {
                            zf::Acc acc2596(st);
                            for (zf::Arcs it2593(st, t2589); it2593.next();) {
                              rt.tick();
                              const zf::Label h2594 = it2593.label;
                              const zf::S t2595 = it2593.target;
                              zf::S s2598;
                              zf::Key k2606(899205291);
                              k2606.add(1133824532);
                              k2606.add(t2595);
                              k2606.add(p2604);
                              k2606.add(a1);
                              k2606.add(a2);
                              if (!rt.look(k2606, s2598)) {
                                zf::Acc acc2602(st);
                                for (zf::Arcs it2599(st, t2595); it2599.next();) {
                                  rt.tick();
                                  const zf::Label h2600 = it2599.label;
                                  const zf::S t2601 = it2599.target;
                                  const zf::S s2605 = r40(rt, p2604, a1, a2, t2601);
                                  const zf::S r2603 = s2605;
                                  acc2602.add(r2603);
                                }
                                s2598 = acc2602.done();
                                rt.keep(k2606, s2598);
                              }
                              const zf::S r2597 = s2598;
                              acc2596.add(r2597);
                            }
                            s2592 = acc2596.done();
                            rt.keep(k2607, s2592);
                          }
                          const zf::S r2591 = s2592;
                          acc2590.add(r2591);
                        }
                        s2586 = acc2590.done();
                        rt.keep(k2608, s2586);
                      }
                      const zf::S r2585 = s2586;
                      acc2584.add(r2585);
                    }
                    s2580 = acc2584.done();
                    rt.keep(k2609, s2580);
                  }
                  const zf::S r2579 = s2580;
                  acc2578.add(r2579);
                }
                s2574 = acc2578.done();
                rt.keep(k2610, s2574);
              }
              const zf::S r2573 = s2574;
              acc2572.add(r2573);
            }
            s2568 = acc2572.done();
            rt.keep(k2611, s2568);
          }
          const zf::S r2567 = s2568;
          acc2566.add(r2567);
        }
        s2562 = acc2566.done();
        rt.keep(k2612, s2562);
      }
      const zf::S r2561 = s2562;
      acc2560.add(r2561);
    }
    s2555 = acc2560.done();
  }
  const zf::S s2614 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2613;
  {
    zf::Acc acc2618(st);
    for (zf::Arcs it2615(st, s2614); it2615.next();) {
      rt.tick();
      const zf::Label h2616 = it2615.label;
      const zf::S t2617 = it2615.target;
      const zf::Path hp2662 = zf::Path::one(h2616);
      zf::S s2620;
      zf::Key k2685(-1755933875);
      k2685.add(1182048109);
      k2685.add(t2617);
      k2685.add(hp2662);
      k2685.add(a0);
      k2685.add(a1);
      k2685.add(a2);
      if (!rt.look(k2685, s2620)) {
        zf::Acc acc2624(st);
        for (zf::Arcs it2621(st, t2617); it2621.next();) {
          rt.tick();
          const zf::Label h2622 = it2621.label;
          const zf::S t2623 = it2621.target;
          const zf::Path hp2663 = zf::Path::one(h2622);
          const zf::Path p2664 = zf::Path::cat(hp2662, hp2663);
          zf::S s2626;
          zf::Key k2684(1451354007);
          k2684.add(521959354);
          k2684.add(t2623);
          k2684.add(p2664);
          k2684.add(a0);
          k2684.add(a1);
          k2684.add(a2);
          if (!rt.look(k2684, s2626)) {
            zf::Acc acc2630(st);
            for (zf::Arcs it2627(st, t2623); it2627.next();) {
              rt.tick();
              const zf::Label h2628 = it2627.label;
              const zf::S t2629 = it2627.target;
              const zf::Path hp2665 = zf::Path::one(h2628);
              const zf::Path p2666 = zf::Path::cat(p2664, hp2665);
              zf::S s2632;
              zf::Key k2683(-1233745409);
              k2683.add(402162833);
              k2683.add(t2629);
              k2683.add(p2666);
              k2683.add(a0);
              k2683.add(a1);
              k2683.add(a2);
              if (!rt.look(k2683, s2632)) {
                zf::Acc acc2636(st);
                for (zf::Arcs it2633(st, t2629); it2633.next();) {
                  rt.tick();
                  const zf::Label h2634 = it2633.label;
                  const zf::S t2635 = it2633.target;
                  const zf::Path hp2667 = zf::Path::one(h2634);
                  const zf::Path p2668 = zf::Path::cat(p2666, hp2667);
                  zf::S s2638;
                  zf::Key k2682(743545940);
                  k2682.add(-1410424508);
                  k2682.add(t2635);
                  k2682.add(p2668);
                  k2682.add(a0);
                  k2682.add(a1);
                  k2682.add(a2);
                  if (!rt.look(k2682, s2638)) {
                    zf::Acc acc2642(st);
                    for (zf::Arcs it2639(st, t2635); it2639.next();) {
                      rt.tick();
                      const zf::Label h2640 = it2639.label;
                      const zf::S t2641 = it2639.target;
                      const zf::Path hp2669 = zf::Path::one(h2640);
                      const zf::Path p2670 = zf::Path::cat(p2668, hp2669);
                      zf::S s2644;
                      zf::Key k2681(-280323272);
                      k2681.add(-2136411612);
                      k2681.add(t2641);
                      k2681.add(p2670);
                      k2681.add(a0);
                      k2681.add(a1);
                      k2681.add(a2);
                      if (!rt.look(k2681, s2644)) {
                        zf::Acc acc2648(st);
                        for (zf::Arcs it2645(st, t2641); it2645.next();) {
                          rt.tick();
                          const zf::Label h2646 = it2645.label;
                          const zf::S t2647 = it2645.target;
                          const zf::Path hp2671 = zf::Path::one(h2646);
                          const zf::Path p2672 = zf::Path::cat(p2670, hp2671);
                          zf::S s2650;
                          zf::Key k2680(-1465661522);
                          k2680.add(628189650);
                          k2680.add(t2647);
                          k2680.add(p2672);
                          k2680.add(a0);
                          k2680.add(a1);
                          k2680.add(a2);
                          if (!rt.look(k2680, s2650)) {
                            zf::Acc acc2654(st);
                            for (zf::Arcs it2651(st, t2647); it2651.next();) {
                              rt.tick();
                              const zf::Label h2652 = it2651.label;
                              const zf::S t2653 = it2651.target;
                              const zf::Path hp2673 = zf::Path::one(h2652);
                              const zf::Path p2674 = zf::Path::cat(p2672, hp2673);
                              zf::S s2656;
                              zf::Key k2679(973583022);
                              k2679.add(-1746001082);
                              k2679.add(t2653);
                              k2679.add(p2674);
                              k2679.add(a0);
                              k2679.add(a1);
                              k2679.add(a2);
                              if (!rt.look(k2679, s2656)) {
                                zf::Acc acc2660(st);
                                for (zf::Arcs it2657(st, t2653); it2657.next();) {
                                  rt.tick();
                                  const zf::Label h2658 = it2657.label;
                                  const zf::S t2659 = it2657.target;
                                  const zf::Path hp2675 = zf::Path::one(h2658);
                                  const zf::Path p2676 = zf::Path::cat(p2674, hp2675);
                                  const zf::Path p2677 = zf::Path::cat(a0, p2676);
                                  const zf::S s2678 = r35(rt, p2677, a1, a2, t2659);
                                  const zf::S r2661 = s2678;
                                  acc2660.add(r2661);
                                }
                                s2656 = acc2660.done();
                                rt.keep(k2679, s2656);
                              }
                              const zf::S r2655 = s2656;
                              acc2654.add(r2655);
                            }
                            s2650 = acc2654.done();
                            rt.keep(k2680, s2650);
                          }
                          const zf::S r2649 = s2650;
                          acc2648.add(r2649);
                        }
                        s2644 = acc2648.done();
                        rt.keep(k2681, s2644);
                      }
                      const zf::S r2643 = s2644;
                      acc2642.add(r2643);
                    }
                    s2638 = acc2642.done();
                    rt.keep(k2682, s2638);
                  }
                  const zf::S r2637 = s2638;
                  acc2636.add(r2637);
                }
                s2632 = acc2636.done();
                rt.keep(k2683, s2632);
              }
              const zf::S r2631 = s2632;
              acc2630.add(r2631);
            }
            s2626 = acc2630.done();
            rt.keep(k2684, s2626);
          }
          const zf::S r2625 = s2626;
          acc2624.add(r2625);
        }
        s2620 = acc2624.done();
        rt.keep(k2685, s2620);
      }
      const zf::S r2619 = s2620;
      acc2618.add(r2619);
    }
    s2613 = acc2618.done();
  }
  res2554 = zf::mat(st, zf::uni(zf::base(s2555), zf::base(s2613)));
  rt.keep(k2553, res2554);
  return res2554;
}
static zf::S r36(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2686(-37);
  k2686.add(a0);
  k2686.add(a1);
  k2686.add(a2);
  k2686.add(b0);
  zf::S res2687;
  if (rt.look(k2686, res2687)) return res2687;
  const zf::S s2689 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2737 = zf::Path::cat(a0, K[2]);
  zf::S s2688;
  {
    zf::Acc acc2693(st);
    for (zf::Arcs it2690(st, s2689); it2690.next();) {
      rt.tick();
      const zf::Label h2691 = it2690.label;
      const zf::S t2692 = it2690.target;
      zf::S s2695;
      zf::Key k2745(31198595);
      k2745.add(655454570);
      k2745.add(t2692);
      k2745.add(p2737);
      k2745.add(a1);
      k2745.add(a2);
      if (!rt.look(k2745, s2695)) {
        zf::Acc acc2699(st);
        for (zf::Arcs it2696(st, t2692); it2696.next();) {
          rt.tick();
          const zf::Label h2697 = it2696.label;
          const zf::S t2698 = it2696.target;
          zf::S s2701;
          zf::Key k2744(-459174);
          k2744.add(1177334121);
          k2744.add(t2698);
          k2744.add(p2737);
          k2744.add(a1);
          k2744.add(a2);
          if (!rt.look(k2744, s2701)) {
            zf::Acc acc2705(st);
            for (zf::Arcs it2702(st, t2698); it2702.next();) {
              rt.tick();
              const zf::Label h2703 = it2702.label;
              const zf::S t2704 = it2702.target;
              zf::S s2707;
              zf::Key k2743(1262595269);
              k2743.add(-1328281426);
              k2743.add(t2704);
              k2743.add(p2737);
              k2743.add(a1);
              k2743.add(a2);
              if (!rt.look(k2743, s2707)) {
                zf::Acc acc2711(st);
                for (zf::Arcs it2708(st, t2704); it2708.next();) {
                  rt.tick();
                  const zf::Label h2709 = it2708.label;
                  const zf::S t2710 = it2708.target;
                  zf::S s2713;
                  zf::Key k2742(-2065311415);
                  k2742.add(-1672543497);
                  k2742.add(t2710);
                  k2742.add(p2737);
                  k2742.add(a1);
                  k2742.add(a2);
                  if (!rt.look(k2742, s2713)) {
                    zf::Acc acc2717(st);
                    for (zf::Arcs it2714(st, t2710); it2714.next();) {
                      rt.tick();
                      const zf::Label h2715 = it2714.label;
                      const zf::S t2716 = it2714.target;
                      zf::S s2719;
                      zf::Key k2741(446040858);
                      k2741.add(-1080847658);
                      k2741.add(t2716);
                      k2741.add(p2737);
                      k2741.add(a1);
                      k2741.add(a2);
                      if (!rt.look(k2741, s2719)) {
                        zf::Acc acc2723(st);
                        for (zf::Arcs it2720(st, t2716); it2720.next();) {
                          rt.tick();
                          const zf::Label h2721 = it2720.label;
                          const zf::S t2722 = it2720.target;
                          zf::S s2725;
                          zf::Key k2740(-738717555);
                          k2740.add(-1623282005);
                          k2740.add(t2722);
                          k2740.add(p2737);
                          k2740.add(a1);
                          k2740.add(a2);
                          if (!rt.look(k2740, s2725)) {
                            zf::Acc acc2729(st);
                            for (zf::Arcs it2726(st, t2722); it2726.next();) {
                              rt.tick();
                              const zf::Label h2727 = it2726.label;
                              const zf::S t2728 = it2726.target;
                              zf::S s2731;
                              zf::Key k2739(1773628924);
                              k2739.add(-575147690);
                              k2739.add(t2728);
                              k2739.add(p2737);
                              k2739.add(a1);
                              k2739.add(a2);
                              if (!rt.look(k2739, s2731)) {
                                zf::Acc acc2735(st);
                                for (zf::Arcs it2732(st, t2728); it2732.next();) {
                                  rt.tick();
                                  const zf::Label h2733 = it2732.label;
                                  const zf::S t2734 = it2732.target;
                                  const zf::S s2738 = r41(rt, p2737, a1, a2, t2734);
                                  const zf::S r2736 = s2738;
                                  acc2735.add(r2736);
                                }
                                s2731 = acc2735.done();
                                rt.keep(k2739, s2731);
                              }
                              const zf::S r2730 = s2731;
                              acc2729.add(r2730);
                            }
                            s2725 = acc2729.done();
                            rt.keep(k2740, s2725);
                          }
                          const zf::S r2724 = s2725;
                          acc2723.add(r2724);
                        }
                        s2719 = acc2723.done();
                        rt.keep(k2741, s2719);
                      }
                      const zf::S r2718 = s2719;
                      acc2717.add(r2718);
                    }
                    s2713 = acc2717.done();
                    rt.keep(k2742, s2713);
                  }
                  const zf::S r2712 = s2713;
                  acc2711.add(r2712);
                }
                s2707 = acc2711.done();
                rt.keep(k2743, s2707);
              }
              const zf::S r2706 = s2707;
              acc2705.add(r2706);
            }
            s2701 = acc2705.done();
            rt.keep(k2744, s2701);
          }
          const zf::S r2700 = s2701;
          acc2699.add(r2700);
        }
        s2695 = acc2699.done();
        rt.keep(k2745, s2695);
      }
      const zf::S r2694 = s2695;
      acc2693.add(r2694);
    }
    s2688 = acc2693.done();
  }
  const zf::S s2747 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2746;
  {
    zf::Acc acc2751(st);
    for (zf::Arcs it2748(st, s2747); it2748.next();) {
      rt.tick();
      const zf::Label h2749 = it2748.label;
      const zf::S t2750 = it2748.target;
      const zf::Path hp2795 = zf::Path::one(h2749);
      zf::S s2753;
      zf::Key k2818(-718054884);
      k2818.add(-500011150);
      k2818.add(t2750);
      k2818.add(hp2795);
      k2818.add(a0);
      k2818.add(a1);
      k2818.add(a2);
      if (!rt.look(k2818, s2753)) {
        zf::Acc acc2757(st);
        for (zf::Arcs it2754(st, t2750); it2754.next();) {
          rt.tick();
          const zf::Label h2755 = it2754.label;
          const zf::S t2756 = it2754.target;
          const zf::Path hp2796 = zf::Path::one(h2755);
          const zf::Path p2797 = zf::Path::cat(hp2795, hp2796);
          zf::S s2759;
          zf::Key k2817(2127702095);
          k2817.add(1267381891);
          k2817.add(t2756);
          k2817.add(p2797);
          k2817.add(a0);
          k2817.add(a1);
          k2817.add(a2);
          if (!rt.look(k2817, s2759)) {
            zf::Acc acc2763(st);
            for (zf::Arcs it2760(st, t2756); it2760.next();) {
              rt.tick();
              const zf::Label h2761 = it2760.label;
              const zf::S t2762 = it2760.target;
              const zf::Path hp2798 = zf::Path::one(h2761);
              const zf::Path p2799 = zf::Path::cat(p2797, hp2798);
              zf::S s2765;
              zf::Key k2816(-848198789);
              k2816.add(371721830);
              k2816.add(t2762);
              k2816.add(p2799);
              k2816.add(a0);
              k2816.add(a1);
              k2816.add(a2);
              if (!rt.look(k2816, s2765)) {
                zf::Acc acc2769(st);
                for (zf::Arcs it2766(st, t2762); it2766.next();) {
                  rt.tick();
                  const zf::Label h2767 = it2766.label;
                  const zf::S t2768 = it2766.target;
                  const zf::Path hp2800 = zf::Path::one(h2767);
                  const zf::Path p2801 = zf::Path::cat(p2799, hp2800);
                  zf::S s2771;
                  zf::Key k2815(1244170337);
                  k2815.add(1112175741);
                  k2815.add(t2768);
                  k2815.add(p2801);
                  k2815.add(a0);
                  k2815.add(a1);
                  k2815.add(a2);
                  if (!rt.look(k2815, s2771)) {
                    zf::Acc acc2775(st);
                    for (zf::Arcs it2772(st, t2768); it2772.next();) {
                      rt.tick();
                      const zf::Label h2773 = it2772.label;
                      const zf::S t2774 = it2772.target;
                      const zf::Path hp2802 = zf::Path::one(h2773);
                      const zf::Path p2803 = zf::Path::cat(p2801, hp2802);
                      zf::S s2777;
                      zf::Key k2814(-1452475085);
                      k2814.add(1688139340);
                      k2814.add(t2774);
                      k2814.add(p2803);
                      k2814.add(a0);
                      k2814.add(a1);
                      k2814.add(a2);
                      if (!rt.look(k2814, s2777)) {
                        zf::Acc acc2781(st);
                        for (zf::Arcs it2778(st, t2774); it2778.next();) {
                          rt.tick();
                          const zf::Label h2779 = it2778.label;
                          const zf::S t2780 = it2778.target;
                          const zf::Path hp2804 = zf::Path::one(h2779);
                          const zf::Path p2805 = zf::Path::cat(p2803, hp2804);
                          zf::S s2783;
                          zf::Key k2813(-627446386);
                          k2813.add(1406087447);
                          k2813.add(t2780);
                          k2813.add(p2805);
                          k2813.add(a0);
                          k2813.add(a1);
                          k2813.add(a2);
                          if (!rt.look(k2813, s2783)) {
                            zf::Acc acc2787(st);
                            for (zf::Arcs it2784(st, t2780); it2784.next();) {
                              rt.tick();
                              const zf::Label h2785 = it2784.label;
                              const zf::S t2786 = it2784.target;
                              const zf::Path hp2806 = zf::Path::one(h2785);
                              const zf::Path p2807 = zf::Path::cat(p2805, hp2806);
                              zf::S s2789;
                              zf::Key k2812(-1824358282);
                              k2812.add(-1478302633);
                              k2812.add(t2786);
                              k2812.add(p2807);
                              k2812.add(a0);
                              k2812.add(a1);
                              k2812.add(a2);
                              if (!rt.look(k2812, s2789)) {
                                zf::Acc acc2793(st);
                                for (zf::Arcs it2790(st, t2786); it2790.next();) {
                                  rt.tick();
                                  const zf::Label h2791 = it2790.label;
                                  const zf::S t2792 = it2790.target;
                                  const zf::Path hp2808 = zf::Path::one(h2791);
                                  const zf::Path p2809 = zf::Path::cat(p2807, hp2808);
                                  const zf::Path p2810 = zf::Path::cat(a0, p2809);
                                  const zf::S s2811 = r36(rt, p2810, a1, a2, t2792);
                                  const zf::S r2794 = s2811;
                                  acc2793.add(r2794);
                                }
                                s2789 = acc2793.done();
                                rt.keep(k2812, s2789);
                              }
                              const zf::S r2788 = s2789;
                              acc2787.add(r2788);
                            }
                            s2783 = acc2787.done();
                            rt.keep(k2813, s2783);
                          }
                          const zf::S r2782 = s2783;
                          acc2781.add(r2782);
                        }
                        s2777 = acc2781.done();
                        rt.keep(k2814, s2777);
                      }
                      const zf::S r2776 = s2777;
                      acc2775.add(r2776);
                    }
                    s2771 = acc2775.done();
                    rt.keep(k2815, s2771);
                  }
                  const zf::S r2770 = s2771;
                  acc2769.add(r2770);
                }
                s2765 = acc2769.done();
                rt.keep(k2816, s2765);
              }
              const zf::S r2764 = s2765;
              acc2763.add(r2764);
            }
            s2759 = acc2763.done();
            rt.keep(k2817, s2759);
          }
          const zf::S r2758 = s2759;
          acc2757.add(r2758);
        }
        s2753 = acc2757.done();
        rt.keep(k2818, s2753);
      }
      const zf::S r2752 = s2753;
      acc2751.add(r2752);
    }
    s2746 = acc2751.done();
  }
  res2687 = zf::mat(st, zf::uni(zf::base(s2688), zf::base(s2746)));
  rt.keep(k2686, res2687);
  return res2687;
}
static zf::S r37(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2819(-38);
  k2819.add(a0);
  k2819.add(a1);
  k2819.add(a2);
  k2819.add(b0);
  zf::S res2820;
  if (rt.look(k2819, res2820)) return res2820;
  const zf::S s2822 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p2870 = zf::Path::cat(a0, K[2]);
  zf::S s2821;
  {
    zf::Acc acc2826(st);
    for (zf::Arcs it2823(st, s2822); it2823.next();) {
      rt.tick();
      const zf::Label h2824 = it2823.label;
      const zf::S t2825 = it2823.target;
      zf::S s2828;
      zf::Key k2878(1801158912);
      k2878.add(1108953809);
      k2878.add(t2825);
      k2878.add(p2870);
      k2878.add(a1);
      k2878.add(a2);
      if (!rt.look(k2878, s2828)) {
        zf::Acc acc2832(st);
        for (zf::Arcs it2829(st, t2825); it2829.next();) {
          rt.tick();
          const zf::Label h2830 = it2829.label;
          const zf::S t2831 = it2829.target;
          zf::S s2834;
          zf::Key k2877(2076730941);
          k2877.add(270693316);
          k2877.add(t2831);
          k2877.add(p2870);
          k2877.add(a1);
          k2877.add(a2);
          if (!rt.look(k2877, s2834)) {
            zf::Acc acc2838(st);
            for (zf::Arcs it2835(st, t2831); it2835.next();) {
              rt.tick();
              const zf::Label h2836 = it2835.label;
              const zf::S t2837 = it2835.target;
              zf::S s2840;
              zf::Key k2876(-147293485);
              k2876.add(-1630473635);
              k2876.add(t2837);
              k2876.add(p2870);
              k2876.add(a1);
              k2876.add(a2);
              if (!rt.look(k2876, s2840)) {
                zf::Acc acc2844(st);
                for (zf::Arcs it2841(st, t2837); it2841.next();) {
                  rt.tick();
                  const zf::Label h2842 = it2841.label;
                  const zf::S t2843 = it2841.target;
                  zf::S s2846;
                  zf::Key k2875(-482508157);
                  k2875.add(-1177931396);
                  k2875.add(t2843);
                  k2875.add(p2870);
                  k2875.add(a1);
                  k2875.add(a2);
                  if (!rt.look(k2875, s2846)) {
                    zf::Acc acc2850(st);
                    for (zf::Arcs it2847(st, t2843); it2847.next();) {
                      rt.tick();
                      const zf::Label h2848 = it2847.label;
                      const zf::S t2849 = it2847.target;
                      zf::S s2852;
                      zf::Key k2874(1515484560);
                      k2874.add(-1425148799);
                      k2874.add(t2849);
                      k2874.add(p2870);
                      k2874.add(a1);
                      k2874.add(a2);
                      if (!rt.look(k2874, s2852)) {
                        zf::Acc acc2856(st);
                        for (zf::Arcs it2853(st, t2849); it2853.next();) {
                          rt.tick();
                          const zf::Label h2854 = it2853.label;
                          const zf::S t2855 = it2853.target;
                          zf::S s2858;
                          zf::Key k2873(494752978);
                          k2873.add(-1957783732);
                          k2873.add(t2855);
                          k2873.add(p2870);
                          k2873.add(a1);
                          k2873.add(a2);
                          if (!rt.look(k2873, s2858)) {
                            zf::Acc acc2862(st);
                            for (zf::Arcs it2859(st, t2855); it2859.next();) {
                              rt.tick();
                              const zf::Label h2860 = it2859.label;
                              const zf::S t2861 = it2859.target;
                              zf::S s2864;
                              zf::Key k2872(1021700009);
                              k2872.add(1460350525);
                              k2872.add(t2861);
                              k2872.add(p2870);
                              k2872.add(a1);
                              k2872.add(a2);
                              if (!rt.look(k2872, s2864)) {
                                zf::Acc acc2868(st);
                                for (zf::Arcs it2865(st, t2861); it2865.next();) {
                                  rt.tick();
                                  const zf::Label h2866 = it2865.label;
                                  const zf::S t2867 = it2865.target;
                                  const zf::S s2871 = r42(rt, p2870, a1, a2, t2867);
                                  const zf::S r2869 = s2871;
                                  acc2868.add(r2869);
                                }
                                s2864 = acc2868.done();
                                rt.keep(k2872, s2864);
                              }
                              const zf::S r2863 = s2864;
                              acc2862.add(r2863);
                            }
                            s2858 = acc2862.done();
                            rt.keep(k2873, s2858);
                          }
                          const zf::S r2857 = s2858;
                          acc2856.add(r2857);
                        }
                        s2852 = acc2856.done();
                        rt.keep(k2874, s2852);
                      }
                      const zf::S r2851 = s2852;
                      acc2850.add(r2851);
                    }
                    s2846 = acc2850.done();
                    rt.keep(k2875, s2846);
                  }
                  const zf::S r2845 = s2846;
                  acc2844.add(r2845);
                }
                s2840 = acc2844.done();
                rt.keep(k2876, s2840);
              }
              const zf::S r2839 = s2840;
              acc2838.add(r2839);
            }
            s2834 = acc2838.done();
            rt.keep(k2877, s2834);
          }
          const zf::S r2833 = s2834;
          acc2832.add(r2833);
        }
        s2828 = acc2832.done();
        rt.keep(k2878, s2828);
      }
      const zf::S r2827 = s2828;
      acc2826.add(r2827);
    }
    s2821 = acc2826.done();
  }
  const zf::S s2880 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s2879;
  {
    zf::Acc acc2884(st);
    for (zf::Arcs it2881(st, s2880); it2881.next();) {
      rt.tick();
      const zf::Label h2882 = it2881.label;
      const zf::S t2883 = it2881.target;
      const zf::Path hp2928 = zf::Path::one(h2882);
      zf::S s2886;
      zf::Key k2951(921406258);
      k2951.add(612355842);
      k2951.add(t2883);
      k2951.add(hp2928);
      k2951.add(a0);
      k2951.add(a1);
      k2951.add(a2);
      if (!rt.look(k2951, s2886)) {
        zf::Acc acc2890(st);
        for (zf::Arcs it2887(st, t2883); it2887.next();) {
          rt.tick();
          const zf::Label h2888 = it2887.label;
          const zf::S t2889 = it2887.target;
          const zf::Path hp2929 = zf::Path::one(h2888);
          const zf::Path p2930 = zf::Path::cat(hp2928, hp2929);
          zf::S s2892;
          zf::Key k2950(434328679);
          k2950.add(-509167376);
          k2950.add(t2889);
          k2950.add(p2930);
          k2950.add(a0);
          k2950.add(a1);
          k2950.add(a2);
          if (!rt.look(k2950, s2892)) {
            zf::Acc acc2896(st);
            for (zf::Arcs it2893(st, t2889); it2893.next();) {
              rt.tick();
              const zf::Label h2894 = it2893.label;
              const zf::S t2895 = it2893.target;
              const zf::Path hp2931 = zf::Path::one(h2894);
              const zf::Path p2932 = zf::Path::cat(p2930, hp2931);
              zf::S s2898;
              zf::Key k2949(1141396640);
              k2949.add(1549389146);
              k2949.add(t2895);
              k2949.add(p2932);
              k2949.add(a0);
              k2949.add(a1);
              k2949.add(a2);
              if (!rt.look(k2949, s2898)) {
                zf::Acc acc2902(st);
                for (zf::Arcs it2899(st, t2895); it2899.next();) {
                  rt.tick();
                  const zf::Label h2900 = it2899.label;
                  const zf::S t2901 = it2899.target;
                  const zf::Path hp2933 = zf::Path::one(h2900);
                  const zf::Path p2934 = zf::Path::cat(p2932, hp2933);
                  zf::S s2904;
                  zf::Key k2948(-1759085327);
                  k2948.add(-1147203114);
                  k2948.add(t2901);
                  k2948.add(p2934);
                  k2948.add(a0);
                  k2948.add(a1);
                  k2948.add(a2);
                  if (!rt.look(k2948, s2904)) {
                    zf::Acc acc2908(st);
                    for (zf::Arcs it2905(st, t2901); it2905.next();) {
                      rt.tick();
                      const zf::Label h2906 = it2905.label;
                      const zf::S t2907 = it2905.target;
                      const zf::Path hp2935 = zf::Path::one(h2906);
                      const zf::Path p2936 = zf::Path::cat(p2934, hp2935);
                      zf::S s2910;
                      zf::Key k2947(-2023147884);
                      k2947.add(-165085116);
                      k2947.add(t2907);
                      k2947.add(p2936);
                      k2947.add(a0);
                      k2947.add(a1);
                      k2947.add(a2);
                      if (!rt.look(k2947, s2910)) {
                        zf::Acc acc2914(st);
                        for (zf::Arcs it2911(st, t2907); it2911.next();) {
                          rt.tick();
                          const zf::Label h2912 = it2911.label;
                          const zf::S t2913 = it2911.target;
                          const zf::Path hp2937 = zf::Path::one(h2912);
                          const zf::Path p2938 = zf::Path::cat(p2936, hp2937);
                          zf::S s2916;
                          zf::Key k2946(441088043);
                          k2946.add(1604024892);
                          k2946.add(t2913);
                          k2946.add(p2938);
                          k2946.add(a0);
                          k2946.add(a1);
                          k2946.add(a2);
                          if (!rt.look(k2946, s2916)) {
                            zf::Acc acc2920(st);
                            for (zf::Arcs it2917(st, t2913); it2917.next();) {
                              rt.tick();
                              const zf::Label h2918 = it2917.label;
                              const zf::S t2919 = it2917.target;
                              const zf::Path hp2939 = zf::Path::one(h2918);
                              const zf::Path p2940 = zf::Path::cat(p2938, hp2939);
                              zf::S s2922;
                              zf::Key k2945(-2110121086);
                              k2945.add(-2054630034);
                              k2945.add(t2919);
                              k2945.add(p2940);
                              k2945.add(a0);
                              k2945.add(a1);
                              k2945.add(a2);
                              if (!rt.look(k2945, s2922)) {
                                zf::Acc acc2926(st);
                                for (zf::Arcs it2923(st, t2919); it2923.next();) {
                                  rt.tick();
                                  const zf::Label h2924 = it2923.label;
                                  const zf::S t2925 = it2923.target;
                                  const zf::Path hp2941 = zf::Path::one(h2924);
                                  const zf::Path p2942 = zf::Path::cat(p2940, hp2941);
                                  const zf::Path p2943 = zf::Path::cat(a0, p2942);
                                  const zf::S s2944 = r37(rt, p2943, a1, a2, t2925);
                                  const zf::S r2927 = s2944;
                                  acc2926.add(r2927);
                                }
                                s2922 = acc2926.done();
                                rt.keep(k2945, s2922);
                              }
                              const zf::S r2921 = s2922;
                              acc2920.add(r2921);
                            }
                            s2916 = acc2920.done();
                            rt.keep(k2946, s2916);
                          }
                          const zf::S r2915 = s2916;
                          acc2914.add(r2915);
                        }
                        s2910 = acc2914.done();
                        rt.keep(k2947, s2910);
                      }
                      const zf::S r2909 = s2910;
                      acc2908.add(r2909);
                    }
                    s2904 = acc2908.done();
                    rt.keep(k2948, s2904);
                  }
                  const zf::S r2903 = s2904;
                  acc2902.add(r2903);
                }
                s2898 = acc2902.done();
                rt.keep(k2949, s2898);
              }
              const zf::S r2897 = s2898;
              acc2896.add(r2897);
            }
            s2892 = acc2896.done();
            rt.keep(k2950, s2892);
          }
          const zf::S r2891 = s2892;
          acc2890.add(r2891);
        }
        s2886 = acc2890.done();
        rt.keep(k2951, s2886);
      }
      const zf::S r2885 = s2886;
      acc2884.add(r2885);
    }
    s2879 = acc2884.done();
  }
  res2820 = zf::mat(st, zf::uni(zf::base(s2821), zf::base(s2879)));
  rt.keep(k2819, res2820);
  return res2820;
}
static zf::S r38(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k2952(-39);
  k2952.add(a0);
  k2952.add(a1);
  k2952.add(a2);
  k2952.add(b0);
  zf::S res2953;
  if (rt.look(k2952, res2953)) return res2953;
  const zf::S s2955 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p3003 = zf::Path::cat(a0, K[2]);
  zf::S s2954;
  {
    zf::Acc acc2959(st);
    for (zf::Arcs it2956(st, s2955); it2956.next();) {
      rt.tick();
      const zf::Label h2957 = it2956.label;
      const zf::S t2958 = it2956.target;
      zf::S s2961;
      zf::Key k3011(1208471610);
      k3011.add(-322628086);
      k3011.add(t2958);
      k3011.add(p3003);
      k3011.add(a1);
      k3011.add(a2);
      if (!rt.look(k3011, s2961)) {
        zf::Acc acc2965(st);
        for (zf::Arcs it2962(st, t2958); it2962.next();) {
          rt.tick();
          const zf::Label h2963 = it2962.label;
          const zf::S t2964 = it2962.target;
          zf::S s2967;
          zf::Key k3010(-1449271964);
          k3010.add(-383865042);
          k3010.add(t2964);
          k3010.add(p3003);
          k3010.add(a1);
          k3010.add(a2);
          if (!rt.look(k3010, s2967)) {
            zf::Acc acc2971(st);
            for (zf::Arcs it2968(st, t2964); it2968.next();) {
              rt.tick();
              const zf::Label h2969 = it2968.label;
              const zf::S t2970 = it2968.target;
              zf::S s2973;
              zf::Key k3009(-1741932699);
              k3009.add(-1694612496);
              k3009.add(t2970);
              k3009.add(p3003);
              k3009.add(a1);
              k3009.add(a2);
              if (!rt.look(k3009, s2973)) {
                zf::Acc acc2977(st);
                for (zf::Arcs it2974(st, t2970); it2974.next();) {
                  rt.tick();
                  const zf::Label h2975 = it2974.label;
                  const zf::S t2976 = it2974.target;
                  zf::S s2979;
                  zf::Key k3008(1677357835);
                  k3008.add(2075071344);
                  k3008.add(t2976);
                  k3008.add(p3003);
                  k3008.add(a1);
                  k3008.add(a2);
                  if (!rt.look(k3008, s2979)) {
                    zf::Acc acc2983(st);
                    for (zf::Arcs it2980(st, t2976); it2980.next();) {
                      rt.tick();
                      const zf::Label h2981 = it2980.label;
                      const zf::S t2982 = it2980.target;
                      zf::S s2985;
                      zf::Key k3007(824267417);
                      k3007.add(466481998);
                      k3007.add(t2982);
                      k3007.add(p3003);
                      k3007.add(a1);
                      k3007.add(a2);
                      if (!rt.look(k3007, s2985)) {
                        zf::Acc acc2989(st);
                        for (zf::Arcs it2986(st, t2982); it2986.next();) {
                          rt.tick();
                          const zf::Label h2987 = it2986.label;
                          const zf::S t2988 = it2986.target;
                          zf::S s2991;
                          zf::Key k3006(1241076703);
                          k3006.add(-540500054);
                          k3006.add(t2988);
                          k3006.add(p3003);
                          k3006.add(a1);
                          k3006.add(a2);
                          if (!rt.look(k3006, s2991)) {
                            zf::Acc acc2995(st);
                            for (zf::Arcs it2992(st, t2988); it2992.next();) {
                              rt.tick();
                              const zf::Label h2993 = it2992.label;
                              const zf::S t2994 = it2992.target;
                              zf::S s2997;
                              zf::Key k3005(269771095);
                              k3005.add(-799118556);
                              k3005.add(t2994);
                              k3005.add(p3003);
                              k3005.add(a1);
                              k3005.add(a2);
                              if (!rt.look(k3005, s2997)) {
                                zf::Acc acc3001(st);
                                for (zf::Arcs it2998(st, t2994); it2998.next();) {
                                  rt.tick();
                                  const zf::Label h2999 = it2998.label;
                                  const zf::S t3000 = it2998.target;
                                  const zf::S s3004 = r43(rt, p3003, a1, a2, t3000);
                                  const zf::S r3002 = s3004;
                                  acc3001.add(r3002);
                                }
                                s2997 = acc3001.done();
                                rt.keep(k3005, s2997);
                              }
                              const zf::S r2996 = s2997;
                              acc2995.add(r2996);
                            }
                            s2991 = acc2995.done();
                            rt.keep(k3006, s2991);
                          }
                          const zf::S r2990 = s2991;
                          acc2989.add(r2990);
                        }
                        s2985 = acc2989.done();
                        rt.keep(k3007, s2985);
                      }
                      const zf::S r2984 = s2985;
                      acc2983.add(r2984);
                    }
                    s2979 = acc2983.done();
                    rt.keep(k3008, s2979);
                  }
                  const zf::S r2978 = s2979;
                  acc2977.add(r2978);
                }
                s2973 = acc2977.done();
                rt.keep(k3009, s2973);
              }
              const zf::S r2972 = s2973;
              acc2971.add(r2972);
            }
            s2967 = acc2971.done();
            rt.keep(k3010, s2967);
          }
          const zf::S r2966 = s2967;
          acc2965.add(r2966);
        }
        s2961 = acc2965.done();
        rt.keep(k3011, s2961);
      }
      const zf::S r2960 = s2961;
      acc2959.add(r2960);
    }
    s2954 = acc2959.done();
  }
  const zf::S s3013 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s3012;
  {
    zf::Acc acc3017(st);
    for (zf::Arcs it3014(st, s3013); it3014.next();) {
      rt.tick();
      const zf::Label h3015 = it3014.label;
      const zf::S t3016 = it3014.target;
      const zf::Path hp3061 = zf::Path::one(h3015);
      zf::S s3019;
      zf::Key k3084(-288309195);
      k3084.add(1516350845);
      k3084.add(t3016);
      k3084.add(hp3061);
      k3084.add(a0);
      k3084.add(a1);
      k3084.add(a2);
      if (!rt.look(k3084, s3019)) {
        zf::Acc acc3023(st);
        for (zf::Arcs it3020(st, t3016); it3020.next();) {
          rt.tick();
          const zf::Label h3021 = it3020.label;
          const zf::S t3022 = it3020.target;
          const zf::Path hp3062 = zf::Path::one(h3021);
          const zf::Path p3063 = zf::Path::cat(hp3061, hp3062);
          zf::S s3025;
          zf::Key k3083(1820311899);
          k3083.add(-490227892);
          k3083.add(t3022);
          k3083.add(p3063);
          k3083.add(a0);
          k3083.add(a1);
          k3083.add(a2);
          if (!rt.look(k3083, s3025)) {
            zf::Acc acc3029(st);
            for (zf::Arcs it3026(st, t3022); it3026.next();) {
              rt.tick();
              const zf::Label h3027 = it3026.label;
              const zf::S t3028 = it3026.target;
              const zf::Path hp3064 = zf::Path::one(h3027);
              const zf::Path p3065 = zf::Path::cat(p3063, hp3064);
              zf::S s3031;
              zf::Key k3082(1568492969);
              k3082.add(-356464119);
              k3082.add(t3028);
              k3082.add(p3065);
              k3082.add(a0);
              k3082.add(a1);
              k3082.add(a2);
              if (!rt.look(k3082, s3031)) {
                zf::Acc acc3035(st);
                for (zf::Arcs it3032(st, t3028); it3032.next();) {
                  rt.tick();
                  const zf::Label h3033 = it3032.label;
                  const zf::S t3034 = it3032.target;
                  const zf::Path hp3066 = zf::Path::one(h3033);
                  const zf::Path p3067 = zf::Path::cat(p3065, hp3066);
                  zf::S s3037;
                  zf::Key k3081(-496241744);
                  k3081.add(-624247154);
                  k3081.add(t3034);
                  k3081.add(p3067);
                  k3081.add(a0);
                  k3081.add(a1);
                  k3081.add(a2);
                  if (!rt.look(k3081, s3037)) {
                    zf::Acc acc3041(st);
                    for (zf::Arcs it3038(st, t3034); it3038.next();) {
                      rt.tick();
                      const zf::Label h3039 = it3038.label;
                      const zf::S t3040 = it3038.target;
                      const zf::Path hp3068 = zf::Path::one(h3039);
                      const zf::Path p3069 = zf::Path::cat(p3067, hp3068);
                      zf::S s3043;
                      zf::Key k3080(-2052522980);
                      k3080.add(2142148423);
                      k3080.add(t3040);
                      k3080.add(p3069);
                      k3080.add(a0);
                      k3080.add(a1);
                      k3080.add(a2);
                      if (!rt.look(k3080, s3043)) {
                        zf::Acc acc3047(st);
                        for (zf::Arcs it3044(st, t3040); it3044.next();) {
                          rt.tick();
                          const zf::Label h3045 = it3044.label;
                          const zf::S t3046 = it3044.target;
                          const zf::Path hp3070 = zf::Path::one(h3045);
                          const zf::Path p3071 = zf::Path::cat(p3069, hp3070);
                          zf::S s3049;
                          zf::Key k3079(1320691304);
                          k3079.add(-1334173776);
                          k3079.add(t3046);
                          k3079.add(p3071);
                          k3079.add(a0);
                          k3079.add(a1);
                          k3079.add(a2);
                          if (!rt.look(k3079, s3049)) {
                            zf::Acc acc3053(st);
                            for (zf::Arcs it3050(st, t3046); it3050.next();) {
                              rt.tick();
                              const zf::Label h3051 = it3050.label;
                              const zf::S t3052 = it3050.target;
                              const zf::Path hp3072 = zf::Path::one(h3051);
                              const zf::Path p3073 = zf::Path::cat(p3071, hp3072);
                              zf::S s3055;
                              zf::Key k3078(1580921257);
                              k3078.add(-1655404571);
                              k3078.add(t3052);
                              k3078.add(p3073);
                              k3078.add(a0);
                              k3078.add(a1);
                              k3078.add(a2);
                              if (!rt.look(k3078, s3055)) {
                                zf::Acc acc3059(st);
                                for (zf::Arcs it3056(st, t3052); it3056.next();) {
                                  rt.tick();
                                  const zf::Label h3057 = it3056.label;
                                  const zf::S t3058 = it3056.target;
                                  const zf::Path hp3074 = zf::Path::one(h3057);
                                  const zf::Path p3075 = zf::Path::cat(p3073, hp3074);
                                  const zf::Path p3076 = zf::Path::cat(a0, p3075);
                                  const zf::S s3077 = r38(rt, p3076, a1, a2, t3058);
                                  const zf::S r3060 = s3077;
                                  acc3059.add(r3060);
                                }
                                s3055 = acc3059.done();
                                rt.keep(k3078, s3055);
                              }
                              const zf::S r3054 = s3055;
                              acc3053.add(r3054);
                            }
                            s3049 = acc3053.done();
                            rt.keep(k3079, s3049);
                          }
                          const zf::S r3048 = s3049;
                          acc3047.add(r3048);
                        }
                        s3043 = acc3047.done();
                        rt.keep(k3080, s3043);
                      }
                      const zf::S r3042 = s3043;
                      acc3041.add(r3042);
                    }
                    s3037 = acc3041.done();
                    rt.keep(k3081, s3037);
                  }
                  const zf::S r3036 = s3037;
                  acc3035.add(r3036);
                }
                s3031 = acc3035.done();
                rt.keep(k3082, s3031);
              }
              const zf::S r3030 = s3031;
              acc3029.add(r3030);
            }
            s3025 = acc3029.done();
            rt.keep(k3083, s3025);
          }
          const zf::S r3024 = s3025;
          acc3023.add(r3024);
        }
        s3019 = acc3023.done();
        rt.keep(k3084, s3019);
      }
      const zf::S r3018 = s3019;
      acc3017.add(r3018);
    }
    s3012 = acc3017.done();
  }
  res2953 = zf::mat(st, zf::uni(zf::base(s2954), zf::base(s3012)));
  rt.keep(k2952, res2953);
  return res2953;
}
static zf::S r39(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3085(-40);
  k3085.add(a0);
  k3085.add(a1);
  k3085.add(b0);
  zf::S res3086;
  if (rt.look(k3085, res3086)) return res3086;
  const zf::S s3088 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p3136 = zf::Path::cat(a0, K[2]);
  zf::S s3087;
  {
    zf::Acc acc3092(st);
    for (zf::Arcs it3089(st, s3088); it3089.next();) {
      rt.tick();
      const zf::Label h3090 = it3089.label;
      const zf::S t3091 = it3089.target;
      zf::S s3094;
      zf::Key k3144(1196751048);
      k3144.add(-225872545);
      k3144.add(t3091);
      k3144.add(p3136);
      k3144.add(a1);
      if (!rt.look(k3144, s3094)) {
        zf::Acc acc3098(st);
        for (zf::Arcs it3095(st, t3091); it3095.next();) {
          rt.tick();
          const zf::Label h3096 = it3095.label;
          const zf::S t3097 = it3095.target;
          zf::S s3100;
          zf::Key k3143(-968411699);
          k3143.add(562531017);
          k3143.add(t3097);
          k3143.add(p3136);
          k3143.add(a1);
          if (!rt.look(k3143, s3100)) {
            zf::Acc acc3104(st);
            for (zf::Arcs it3101(st, t3097); it3101.next();) {
              rt.tick();
              const zf::Label h3102 = it3101.label;
              const zf::S t3103 = it3101.target;
              zf::S s3106;
              zf::Key k3142(1734154605);
              k3142.add(-1387159759);
              k3142.add(t3103);
              k3142.add(p3136);
              k3142.add(a1);
              if (!rt.look(k3142, s3106)) {
                zf::Acc acc3110(st);
                for (zf::Arcs it3107(st, t3103); it3107.next();) {
                  rt.tick();
                  const zf::Label h3108 = it3107.label;
                  const zf::S t3109 = it3107.target;
                  zf::S s3112;
                  zf::Key k3141(-286324156);
                  k3141.add(-1358652873);
                  k3141.add(t3109);
                  k3141.add(p3136);
                  k3141.add(a1);
                  if (!rt.look(k3141, s3112)) {
                    zf::Acc acc3116(st);
                    for (zf::Arcs it3113(st, t3109); it3113.next();) {
                      rt.tick();
                      const zf::Label h3114 = it3113.label;
                      const zf::S t3115 = it3113.target;
                      zf::S s3118;
                      zf::Key k3140(352768096);
                      k3140.add(-1348986373);
                      k3140.add(t3115);
                      k3140.add(p3136);
                      k3140.add(a1);
                      if (!rt.look(k3140, s3118)) {
                        zf::Acc acc3122(st);
                        for (zf::Arcs it3119(st, t3115); it3119.next();) {
                          rt.tick();
                          const zf::Label h3120 = it3119.label;
                          const zf::S t3121 = it3119.target;
                          zf::S s3124;
                          zf::Key k3139(-633275044);
                          k3139.add(630937820);
                          k3139.add(t3121);
                          k3139.add(p3136);
                          k3139.add(a1);
                          if (!rt.look(k3139, s3124)) {
                            zf::Acc acc3128(st);
                            for (zf::Arcs it3125(st, t3121); it3125.next();) {
                              rt.tick();
                              const zf::Label h3126 = it3125.label;
                              const zf::S t3127 = it3125.target;
                              zf::S s3130;
                              zf::Key k3138(-1352306888);
                              k3138.add(1424871107);
                              k3138.add(t3127);
                              k3138.add(p3136);
                              k3138.add(a1);
                              if (!rt.look(k3138, s3130)) {
                                zf::Acc acc3134(st);
                                for (zf::Arcs it3131(st, t3127); it3131.next();) {
                                  rt.tick();
                                  const zf::Label h3132 = it3131.label;
                                  const zf::S t3133 = it3131.target;
                                  const zf::S s3137 = r44(rt, p3136, a1, t3133);
                                  const zf::S r3135 = s3137;
                                  acc3134.add(r3135);
                                }
                                s3130 = acc3134.done();
                                rt.keep(k3138, s3130);
                              }
                              const zf::S r3129 = s3130;
                              acc3128.add(r3129);
                            }
                            s3124 = acc3128.done();
                            rt.keep(k3139, s3124);
                          }
                          const zf::S r3123 = s3124;
                          acc3122.add(r3123);
                        }
                        s3118 = acc3122.done();
                        rt.keep(k3140, s3118);
                      }
                      const zf::S r3117 = s3118;
                      acc3116.add(r3117);
                    }
                    s3112 = acc3116.done();
                    rt.keep(k3141, s3112);
                  }
                  const zf::S r3111 = s3112;
                  acc3110.add(r3111);
                }
                s3106 = acc3110.done();
                rt.keep(k3142, s3106);
              }
              const zf::S r3105 = s3106;
              acc3104.add(r3105);
            }
            s3100 = acc3104.done();
            rt.keep(k3143, s3100);
          }
          const zf::S r3099 = s3100;
          acc3098.add(r3099);
        }
        s3094 = acc3098.done();
        rt.keep(k3144, s3094);
      }
      const zf::S r3093 = s3094;
      acc3092.add(r3093);
    }
    s3087 = acc3092.done();
  }
  const zf::S s3146 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s3145;
  {
    zf::Acc acc3150(st);
    for (zf::Arcs it3147(st, s3146); it3147.next();) {
      rt.tick();
      const zf::Label h3148 = it3147.label;
      const zf::S t3149 = it3147.target;
      const zf::Path hp3194 = zf::Path::one(h3148);
      zf::S s3152;
      zf::Key k3217(1137326928);
      k3217.add(-914542979);
      k3217.add(t3149);
      k3217.add(hp3194);
      k3217.add(a0);
      k3217.add(a1);
      if (!rt.look(k3217, s3152)) {
        zf::Acc acc3156(st);
        for (zf::Arcs it3153(st, t3149); it3153.next();) {
          rt.tick();
          const zf::Label h3154 = it3153.label;
          const zf::S t3155 = it3153.target;
          const zf::Path hp3195 = zf::Path::one(h3154);
          const zf::Path p3196 = zf::Path::cat(hp3194, hp3195);
          zf::S s3158;
          zf::Key k3216(1735704466);
          k3216.add(-607394282);
          k3216.add(t3155);
          k3216.add(p3196);
          k3216.add(a0);
          k3216.add(a1);
          if (!rt.look(k3216, s3158)) {
            zf::Acc acc3162(st);
            for (zf::Arcs it3159(st, t3155); it3159.next();) {
              rt.tick();
              const zf::Label h3160 = it3159.label;
              const zf::S t3161 = it3159.target;
              const zf::Path hp3197 = zf::Path::one(h3160);
              const zf::Path p3198 = zf::Path::cat(p3196, hp3197);
              zf::S s3164;
              zf::Key k3215(304502987);
              k3215.add(-857969391);
              k3215.add(t3161);
              k3215.add(p3198);
              k3215.add(a0);
              k3215.add(a1);
              if (!rt.look(k3215, s3164)) {
                zf::Acc acc3168(st);
                for (zf::Arcs it3165(st, t3161); it3165.next();) {
                  rt.tick();
                  const zf::Label h3166 = it3165.label;
                  const zf::S t3167 = it3165.target;
                  const zf::Path hp3199 = zf::Path::one(h3166);
                  const zf::Path p3200 = zf::Path::cat(p3198, hp3199);
                  zf::S s3170;
                  zf::Key k3214(-1063923055);
                  k3214.add(755860608);
                  k3214.add(t3167);
                  k3214.add(p3200);
                  k3214.add(a0);
                  k3214.add(a1);
                  if (!rt.look(k3214, s3170)) {
                    zf::Acc acc3174(st);
                    for (zf::Arcs it3171(st, t3167); it3171.next();) {
                      rt.tick();
                      const zf::Label h3172 = it3171.label;
                      const zf::S t3173 = it3171.target;
                      const zf::Path hp3201 = zf::Path::one(h3172);
                      const zf::Path p3202 = zf::Path::cat(p3200, hp3201);
                      zf::S s3176;
                      zf::Key k3213(-1831771649);
                      k3213.add(1117441159);
                      k3213.add(t3173);
                      k3213.add(p3202);
                      k3213.add(a0);
                      k3213.add(a1);
                      if (!rt.look(k3213, s3176)) {
                        zf::Acc acc3180(st);
                        for (zf::Arcs it3177(st, t3173); it3177.next();) {
                          rt.tick();
                          const zf::Label h3178 = it3177.label;
                          const zf::S t3179 = it3177.target;
                          const zf::Path hp3203 = zf::Path::one(h3178);
                          const zf::Path p3204 = zf::Path::cat(p3202, hp3203);
                          zf::S s3182;
                          zf::Key k3212(1340155632);
                          k3212.add(-1962196764);
                          k3212.add(t3179);
                          k3212.add(p3204);
                          k3212.add(a0);
                          k3212.add(a1);
                          if (!rt.look(k3212, s3182)) {
                            zf::Acc acc3186(st);
                            for (zf::Arcs it3183(st, t3179); it3183.next();) {
                              rt.tick();
                              const zf::Label h3184 = it3183.label;
                              const zf::S t3185 = it3183.target;
                              const zf::Path hp3205 = zf::Path::one(h3184);
                              const zf::Path p3206 = zf::Path::cat(p3204, hp3205);
                              zf::S s3188;
                              zf::Key k3211(-1674497676);
                              k3211.add(-1112816155);
                              k3211.add(t3185);
                              k3211.add(p3206);
                              k3211.add(a0);
                              k3211.add(a1);
                              if (!rt.look(k3211, s3188)) {
                                zf::Acc acc3192(st);
                                for (zf::Arcs it3189(st, t3185); it3189.next();) {
                                  rt.tick();
                                  const zf::Label h3190 = it3189.label;
                                  const zf::S t3191 = it3189.target;
                                  const zf::Path hp3207 = zf::Path::one(h3190);
                                  const zf::Path p3208 = zf::Path::cat(p3206, hp3207);
                                  const zf::Path p3209 = zf::Path::cat(a0, p3208);
                                  const zf::S s3210 = r39(rt, p3209, a1, t3191);
                                  const zf::S r3193 = s3210;
                                  acc3192.add(r3193);
                                }
                                s3188 = acc3192.done();
                                rt.keep(k3211, s3188);
                              }
                              const zf::S r3187 = s3188;
                              acc3186.add(r3187);
                            }
                            s3182 = acc3186.done();
                            rt.keep(k3212, s3182);
                          }
                          const zf::S r3181 = s3182;
                          acc3180.add(r3181);
                        }
                        s3176 = acc3180.done();
                        rt.keep(k3213, s3176);
                      }
                      const zf::S r3175 = s3176;
                      acc3174.add(r3175);
                    }
                    s3170 = acc3174.done();
                    rt.keep(k3214, s3170);
                  }
                  const zf::S r3169 = s3170;
                  acc3168.add(r3169);
                }
                s3164 = acc3168.done();
                rt.keep(k3215, s3164);
              }
              const zf::S r3163 = s3164;
              acc3162.add(r3163);
            }
            s3158 = acc3162.done();
            rt.keep(k3216, s3158);
          }
          const zf::S r3157 = s3158;
          acc3156.add(r3157);
        }
        s3152 = acc3156.done();
        rt.keep(k3217, s3152);
      }
      const zf::S r3151 = s3152;
      acc3150.add(r3151);
    }
    s3145 = acc3150.done();
  }
  res3086 = zf::mat(st, zf::uni(zf::base(s3087), zf::base(s3145)));
  rt.keep(k3085, res3086);
  return res3086;
}
static zf::S r40(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3218(-41);
  k3218.add(a0);
  k3218.add(a1);
  k3218.add(a2);
  k3218.add(b0);
  zf::S res3219;
  if (rt.look(k3218, res3219)) return res3219;
  res3219 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[15])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k3218, res3219);
  return res3219;
}
static zf::S r41(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3220(-42);
  k3220.add(a0);
  k3220.add(a1);
  k3220.add(a2);
  k3220.add(b0);
  zf::S res3221;
  if (rt.look(k3220, res3221)) return res3221;
  res3221 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[16])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[5])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k3220, res3221);
  return res3221;
}
static zf::S r42(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3222(-43);
  k3222.add(a0);
  k3222.add(a1);
  k3222.add(a2);
  k3222.add(b0);
  zf::S res3223;
  if (rt.look(k3222, res3223)) return res3223;
  res3223 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[17])), zf::mat(st, zf::wrap(zf::single(st, a1), K[3])), zf::mat(st, zf::wrap(zf::single(st, a2), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[6]))}));
  rt.keep(k3222, res3223);
  return res3223;
}
static zf::S r43(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3224(-44);
  k3224.add(a0);
  k3224.add(a1);
  k3224.add(a2);
  k3224.add(b0);
  zf::S res3225;
  if (rt.look(k3224, res3225)) return res3225;
  res3225 = zf::mat(st, zf::union_of({zf::mat(st, zf::single(st, K[18])), zf::mat(st, zf::wrap(zf::single(st, a2), K[3])), zf::mat(st, zf::wrap(zf::single(st, a1), K[4])), zf::mat(st, zf::wrap(zf::single(st, a0), K[5]))}));
  rt.keep(k3224, res3225);
  return res3225;
}
static zf::S r44(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3226(-45);
  k3226.add(a0);
  k3226.add(a1);
  k3226.add(b0);
  zf::S res3227;
  if (rt.look(k3226, res3227)) return res3227;
  const zf::S s3228 = r45(rt, K[1], b0);
  const zf::Path p3229 = zf::Path::cat(a1, a0);
  res3227 = zf::mat(st, zf::wrap(zf::uni(zf::raf(st, zf::base(L[5]), zf::base(s3228)), zf::base(b0)), p3229));
  rt.keep(k3226, res3227);
  return res3227;
}
static zf::S r45(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3230(-46);
  k3230.add(a0);
  k3230.add(b0);
  zf::S res3231;
  if (rt.look(k3230, res3231)) return res3231;
  const zf::S s3233 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p3281 = zf::Path::cat(a0, K[2]);
  zf::S s3232;
  {
    zf::Acc acc3237(st);
    for (zf::Arcs it3234(st, s3233); it3234.next();) {
      rt.tick();
      const zf::Label h3235 = it3234.label;
      const zf::S t3236 = it3234.target;
      zf::S s3239;
      zf::Key k3289(-1964606613);
      k3289.add(-864387627);
      k3289.add(t3236);
      k3289.add(p3281);
      if (!rt.look(k3289, s3239)) {
        zf::Acc acc3243(st);
        for (zf::Arcs it3240(st, t3236); it3240.next();) {
          rt.tick();
          const zf::Label h3241 = it3240.label;
          const zf::S t3242 = it3240.target;
          zf::S s3245;
          zf::Key k3288(-234308378);
          k3288.add(-253314118);
          k3288.add(t3242);
          k3288.add(p3281);
          if (!rt.look(k3288, s3245)) {
            zf::Acc acc3249(st);
            for (zf::Arcs it3246(st, t3242); it3246.next();) {
              rt.tick();
              const zf::Label h3247 = it3246.label;
              const zf::S t3248 = it3246.target;
              zf::S s3251;
              zf::Key k3287(314888087);
              k3287.add(-1900845227);
              k3287.add(t3248);
              k3287.add(p3281);
              if (!rt.look(k3287, s3251)) {
                zf::Acc acc3255(st);
                for (zf::Arcs it3252(st, t3248); it3252.next();) {
                  rt.tick();
                  const zf::Label h3253 = it3252.label;
                  const zf::S t3254 = it3252.target;
                  zf::S s3257;
                  zf::Key k3286(826635481);
                  k3286.add(1684213254);
                  k3286.add(t3254);
                  k3286.add(p3281);
                  if (!rt.look(k3286, s3257)) {
                    zf::Acc acc3261(st);
                    for (zf::Arcs it3258(st, t3254); it3258.next();) {
                      rt.tick();
                      const zf::Label h3259 = it3258.label;
                      const zf::S t3260 = it3258.target;
                      zf::S s3263;
                      zf::Key k3285(1589672835);
                      k3285.add(735275437);
                      k3285.add(t3260);
                      k3285.add(p3281);
                      if (!rt.look(k3285, s3263)) {
                        zf::Acc acc3267(st);
                        for (zf::Arcs it3264(st, t3260); it3264.next();) {
                          rt.tick();
                          const zf::Label h3265 = it3264.label;
                          const zf::S t3266 = it3264.target;
                          zf::S s3269;
                          zf::Key k3284(-1771607765);
                          k3284.add(-150261839);
                          k3284.add(t3266);
                          k3284.add(p3281);
                          if (!rt.look(k3284, s3269)) {
                            zf::Acc acc3273(st);
                            for (zf::Arcs it3270(st, t3266); it3270.next();) {
                              rt.tick();
                              const zf::Label h3271 = it3270.label;
                              const zf::S t3272 = it3270.target;
                              zf::S s3275;
                              zf::Key k3283(1706872833);
                              k3283.add(600033331);
                              k3283.add(t3272);
                              k3283.add(p3281);
                              if (!rt.look(k3283, s3275)) {
                                zf::Acc acc3279(st);
                                for (zf::Arcs it3276(st, t3272); it3276.next();) {
                                  rt.tick();
                                  const zf::Label h3277 = it3276.label;
                                  const zf::S t3278 = it3276.target;
                                  const zf::S s3282 = r46(rt, p3281, t3278);
                                  const zf::S r3280 = s3282;
                                  acc3279.add(r3280);
                                }
                                s3275 = acc3279.done();
                                rt.keep(k3283, s3275);
                              }
                              const zf::S r3274 = s3275;
                              acc3273.add(r3274);
                            }
                            s3269 = acc3273.done();
                            rt.keep(k3284, s3269);
                          }
                          const zf::S r3268 = s3269;
                          acc3267.add(r3268);
                        }
                        s3263 = acc3267.done();
                        rt.keep(k3285, s3263);
                      }
                      const zf::S r3262 = s3263;
                      acc3261.add(r3262);
                    }
                    s3257 = acc3261.done();
                    rt.keep(k3286, s3257);
                  }
                  const zf::S r3256 = s3257;
                  acc3255.add(r3256);
                }
                s3251 = acc3255.done();
                rt.keep(k3287, s3251);
              }
              const zf::S r3250 = s3251;
              acc3249.add(r3250);
            }
            s3245 = acc3249.done();
            rt.keep(k3288, s3245);
          }
          const zf::S r3244 = s3245;
          acc3243.add(r3244);
        }
        s3239 = acc3243.done();
        rt.keep(k3289, s3239);
      }
      const zf::S r3238 = s3239;
      acc3237.add(r3238);
    }
    s3232 = acc3237.done();
  }
  const zf::S s3291 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s3290;
  {
    zf::Acc acc3295(st);
    for (zf::Arcs it3292(st, s3291); it3292.next();) {
      rt.tick();
      const zf::Label h3293 = it3292.label;
      const zf::S t3294 = it3292.target;
      const zf::Path hp3339 = zf::Path::one(h3293);
      zf::S s3297;
      zf::Key k3362(-1349149273);
      k3362.add(-651049880);
      k3362.add(t3294);
      k3362.add(hp3339);
      k3362.add(a0);
      if (!rt.look(k3362, s3297)) {
        zf::Acc acc3301(st);
        for (zf::Arcs it3298(st, t3294); it3298.next();) {
          rt.tick();
          const zf::Label h3299 = it3298.label;
          const zf::S t3300 = it3298.target;
          const zf::Path hp3340 = zf::Path::one(h3299);
          const zf::Path p3341 = zf::Path::cat(hp3339, hp3340);
          zf::S s3303;
          zf::Key k3361(-340411782);
          k3361.add(1687323316);
          k3361.add(t3300);
          k3361.add(p3341);
          k3361.add(a0);
          if (!rt.look(k3361, s3303)) {
            zf::Acc acc3307(st);
            for (zf::Arcs it3304(st, t3300); it3304.next();) {
              rt.tick();
              const zf::Label h3305 = it3304.label;
              const zf::S t3306 = it3304.target;
              const zf::Path hp3342 = zf::Path::one(h3305);
              const zf::Path p3343 = zf::Path::cat(p3341, hp3342);
              zf::S s3309;
              zf::Key k3360(217571218);
              k3360.add(-1592083240);
              k3360.add(t3306);
              k3360.add(p3343);
              k3360.add(a0);
              if (!rt.look(k3360, s3309)) {
                zf::Acc acc3313(st);
                for (zf::Arcs it3310(st, t3306); it3310.next();) {
                  rt.tick();
                  const zf::Label h3311 = it3310.label;
                  const zf::S t3312 = it3310.target;
                  const zf::Path hp3344 = zf::Path::one(h3311);
                  const zf::Path p3345 = zf::Path::cat(p3343, hp3344);
                  zf::S s3315;
                  zf::Key k3359(1735010891);
                  k3359.add(-1662729982);
                  k3359.add(t3312);
                  k3359.add(p3345);
                  k3359.add(a0);
                  if (!rt.look(k3359, s3315)) {
                    zf::Acc acc3319(st);
                    for (zf::Arcs it3316(st, t3312); it3316.next();) {
                      rt.tick();
                      const zf::Label h3317 = it3316.label;
                      const zf::S t3318 = it3316.target;
                      const zf::Path hp3346 = zf::Path::one(h3317);
                      const zf::Path p3347 = zf::Path::cat(p3345, hp3346);
                      zf::S s3321;
                      zf::Key k3358(448504650);
                      k3358.add(1133830138);
                      k3358.add(t3318);
                      k3358.add(p3347);
                      k3358.add(a0);
                      if (!rt.look(k3358, s3321)) {
                        zf::Acc acc3325(st);
                        for (zf::Arcs it3322(st, t3318); it3322.next();) {
                          rt.tick();
                          const zf::Label h3323 = it3322.label;
                          const zf::S t3324 = it3322.target;
                          const zf::Path hp3348 = zf::Path::one(h3323);
                          const zf::Path p3349 = zf::Path::cat(p3347, hp3348);
                          zf::S s3327;
                          zf::Key k3357(1928316438);
                          k3357.add(-1401449968);
                          k3357.add(t3324);
                          k3357.add(p3349);
                          k3357.add(a0);
                          if (!rt.look(k3357, s3327)) {
                            zf::Acc acc3331(st);
                            for (zf::Arcs it3328(st, t3324); it3328.next();) {
                              rt.tick();
                              const zf::Label h3329 = it3328.label;
                              const zf::S t3330 = it3328.target;
                              const zf::Path hp3350 = zf::Path::one(h3329);
                              const zf::Path p3351 = zf::Path::cat(p3349, hp3350);
                              zf::S s3333;
                              zf::Key k3356(-1882218053);
                              k3356.add(1178287900);
                              k3356.add(t3330);
                              k3356.add(p3351);
                              k3356.add(a0);
                              if (!rt.look(k3356, s3333)) {
                                zf::Acc acc3337(st);
                                for (zf::Arcs it3334(st, t3330); it3334.next();) {
                                  rt.tick();
                                  const zf::Label h3335 = it3334.label;
                                  const zf::S t3336 = it3334.target;
                                  const zf::Path hp3352 = zf::Path::one(h3335);
                                  const zf::Path p3353 = zf::Path::cat(p3351, hp3352);
                                  const zf::Path p3354 = zf::Path::cat(a0, p3353);
                                  const zf::S s3355 = r45(rt, p3354, t3336);
                                  const zf::S r3338 = s3355;
                                  acc3337.add(r3338);
                                }
                                s3333 = acc3337.done();
                                rt.keep(k3356, s3333);
                              }
                              const zf::S r3332 = s3333;
                              acc3331.add(r3332);
                            }
                            s3327 = acc3331.done();
                            rt.keep(k3357, s3327);
                          }
                          const zf::S r3326 = s3327;
                          acc3325.add(r3326);
                        }
                        s3321 = acc3325.done();
                        rt.keep(k3358, s3321);
                      }
                      const zf::S r3320 = s3321;
                      acc3319.add(r3320);
                    }
                    s3315 = acc3319.done();
                    rt.keep(k3359, s3315);
                  }
                  const zf::S r3314 = s3315;
                  acc3313.add(r3314);
                }
                s3309 = acc3313.done();
                rt.keep(k3360, s3309);
              }
              const zf::S r3308 = s3309;
              acc3307.add(r3308);
            }
            s3303 = acc3307.done();
            rt.keep(k3361, s3303);
          }
          const zf::S r3302 = s3303;
          acc3301.add(r3302);
        }
        s3297 = acc3301.done();
        rt.keep(k3362, s3297);
      }
      const zf::S r3296 = s3297;
      acc3295.add(r3296);
    }
    s3290 = acc3295.done();
  }
  res3231 = zf::mat(st, zf::uni(zf::base(s3232), zf::base(s3290)));
  rt.keep(k3230, res3231);
  return res3231;
}
static zf::S r46(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k3363(-47);
  k3363.add(a0);
  k3363.add(b0);
  zf::S res3364;
  if (rt.look(k3363, res3364)) return res3364;
  res3364 = zf::mat(st, zf::single(st, a0));
  rt.keep(k3363, res3364);
  return res3364;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s2 = zf::mat(st, zf::single(st, K[0]));
  zf::S s1;
  {
    zf::S cur3 = s2;
    for (;;) {
      rt.tick();
      const zf::S s5 = r0(rt, K[1], cur3);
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
  {"6b730315a8ad2ee4391c", &p0::run, 19, 6, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
