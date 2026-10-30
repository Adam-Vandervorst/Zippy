// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 46c8f1d0b9e5e22c1c6b
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.0.0.0.0.1.1.0.1.1.0.0.1.0.1.0.1.1.0.1.1.0.0.0.1.1.0.1.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 11-bytes-to-bits-of-cstring.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0);
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1);
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1);
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1);
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k5(-1);
  k5.add(a0);
  k5.add(b0);
  k5.add(b1);
  zf::S res6;
  if (rt.look(k5, res6)) return res6;
  const zf::S s8 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p15 = zf::Path::cat(a0, K[2]);
  zf::S s7;
  {
    zf::Acc acc12(st);
    for (zf::Arcs it9(st, s8); it9.next();) {
      rt.tick();
      const zf::Label h10 = it9.label;
      const zf::S t11 = it9.target;
      zf::Key k14(402412933);
      k14.add(1638295332);
      k14.add(h10);
      k14.add(t11);
      k14.add(p15);
      k14.add(b1);
      zf::S r13;
      if (!rt.look(k14, r13)) {
        zf::S s16;
        zf::Key k72(-2046448632);
        k72.add(939739078);
        k72.add(t11);
        k72.add(p15);
        k72.add(b1);
        if (!rt.look(k72, s16)) {
          zf::Acc acc20(st);
          for (zf::Arcs it17(st, t11); it17.next();) {
            rt.tick();
            const zf::Label h18 = it17.label;
            const zf::S t19 = it17.target;
            zf::Key k22(-2046448632);
            k22.add(-939739079);
            k22.add(h18);
            k22.add(t19);
            k22.add(p15);
            k22.add(b1);
            zf::S r21;
            if (!rt.look(k22, r21)) {
              zf::S s23;
              zf::Key k71(1155858182);
              k71.add(1920412659);
              k71.add(t19);
              k71.add(p15);
              k71.add(b1);
              if (!rt.look(k71, s23)) {
                zf::Acc acc27(st);
                for (zf::Arcs it24(st, t19); it24.next();) {
                  rt.tick();
                  const zf::Label h25 = it24.label;
                  const zf::S t26 = it24.target;
                  zf::Key k29(1155858182);
                  k29.add(-1920412660);
                  k29.add(h25);
                  k29.add(t26);
                  k29.add(p15);
                  k29.add(b1);
                  zf::S r28;
                  if (!rt.look(k29, r28)) {
                    zf::S s30;
                    zf::Key k70(-642838850);
                    k70.add(1015150470);
                    k70.add(t26);
                    k70.add(p15);
                    k70.add(b1);
                    if (!rt.look(k70, s30)) {
                      zf::Acc acc34(st);
                      for (zf::Arcs it31(st, t26); it31.next();) {
                        rt.tick();
                        const zf::Label h32 = it31.label;
                        const zf::S t33 = it31.target;
                        zf::Key k36(-642838850);
                        k36.add(-1015150471);
                        k36.add(h32);
                        k36.add(t33);
                        k36.add(p15);
                        k36.add(b1);
                        zf::S r35;
                        if (!rt.look(k36, r35)) {
                          zf::S s37;
                          zf::Key k69(809601389);
                          k69.add(-401663265);
                          k69.add(t33);
                          k69.add(p15);
                          k69.add(b1);
                          if (!rt.look(k69, s37)) {
                            zf::Acc acc41(st);
                            for (zf::Arcs it38(st, t33); it38.next();) {
                              rt.tick();
                              const zf::Label h39 = it38.label;
                              const zf::S t40 = it38.target;
                              zf::Key k43(809601389);
                              k43.add(401663264);
                              k43.add(h39);
                              k43.add(t40);
                              k43.add(p15);
                              k43.add(b1);
                              zf::S r42;
                              if (!rt.look(k43, r42)) {
                                zf::S s44;
                                zf::Key k68(-788410008);
                                k68.add(-1755572514);
                                k68.add(t40);
                                k68.add(p15);
                                k68.add(b1);
                                if (!rt.look(k68, s44)) {
                                  zf::Acc acc48(st);
                                  for (zf::Arcs it45(st, t40); it45.next();) {
                                    rt.tick();
                                    const zf::Label h46 = it45.label;
                                    const zf::S t47 = it45.target;
                                    zf::Key k50(-788410008);
                                    k50.add(1755572513);
                                    k50.add(h46);
                                    k50.add(t47);
                                    k50.add(p15);
                                    k50.add(b1);
                                    zf::S r49;
                                    if (!rt.look(k50, r49)) {
                                      zf::S s51;
                                      zf::Key k67(346497101);
                                      k67.add(84925667);
                                      k67.add(t47);
                                      k67.add(p15);
                                      k67.add(b1);
                                      if (!rt.look(k67, s51)) {
                                        zf::Acc acc55(st);
                                        for (zf::Arcs it52(st, t47); it52.next();) {
                                          rt.tick();
                                          const zf::Label h53 = it52.label;
                                          const zf::S t54 = it52.target;
                                          zf::Key k57(346497101);
                                          k57.add(-84925668);
                                          k57.add(h53);
                                          k57.add(t54);
                                          k57.add(p15);
                                          k57.add(b1);
                                          zf::S r56;
                                          if (!rt.look(k57, r56)) {
                                            zf::S s58;
                                            zf::Key k66(1333550453);
                                            k66.add(355006229);
                                            k66.add(t54);
                                            k66.add(p15);
                                            k66.add(b1);
                                            if (!rt.look(k66, s58)) {
                                              zf::Acc acc62(st);
                                              for (zf::Arcs it59(st, t54); it59.next();) {
                                                rt.tick();
                                                const zf::Label h60 = it59.label;
                                                const zf::S t61 = it59.target;
                                                zf::Key k64(1333550453);
                                                k64.add(-355006230);
                                                k64.add(h60);
                                                k64.add(t61);
                                                k64.add(p15);
                                                k64.add(b1);
                                                zf::S r63;
                                                if (!rt.look(k64, r63)) {
                                                const zf::S s65 = r3(rt, p15, t61, b1);
                                                  r63 = s65;
                                                  rt.keep(k64, r63);
                                                }
                                                acc62.add(r63);
                                              }
                                              s58 = acc62.done();
                                              rt.keep(k66, s58);
                                            }
                                            r56 = s58;
                                            rt.keep(k57, r56);
                                          }
                                          acc55.add(r56);
                                        }
                                        s51 = acc55.done();
                                        rt.keep(k67, s51);
                                      }
                                      r49 = s51;
                                      rt.keep(k50, r49);
                                    }
                                    acc48.add(r49);
                                  }
                                  s44 = acc48.done();
                                  rt.keep(k68, s44);
                                }
                                r42 = s44;
                                rt.keep(k43, r42);
                              }
                              acc41.add(r42);
                            }
                            s37 = acc41.done();
                            rt.keep(k69, s37);
                          }
                          r35 = s37;
                          rt.keep(k36, r35);
                        }
                        acc34.add(r35);
                      }
                      s30 = acc34.done();
                      rt.keep(k70, s30);
                    }
                    r28 = s30;
                    rt.keep(k29, r28);
                  }
                  acc27.add(r28);
                }
                s23 = acc27.done();
                rt.keep(k71, s23);
              }
              r21 = s23;
              rt.keep(k22, r21);
            }
            acc20.add(r21);
          }
          s16 = acc20.done();
          rt.keep(k72, s16);
        }
        r13 = s16;
        rt.keep(k14, r13);
      }
      acc12.add(r13);
    }
    s7 = acc12.done();
  }
  const zf::S s74 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s73;
  {
    zf::Acc acc78(st);
    for (zf::Arcs it75(st, s74); it75.next();) {
      rt.tick();
      const zf::Label h76 = it75.label;
      const zf::S t77 = it75.target;
      zf::Key k80(-1428896984);
      k80.add(1528357207);
      k80.add(h76);
      k80.add(t77);
      k80.add(a0);
      k80.add(b1);
      zf::S r79;
      if (!rt.look(k80, r79)) {
        const zf::Path hp88 = zf::Path::one(h76);
        zf::S s81;
        zf::Key k153(363865927);
        k153.add(1476725257);
        k153.add(t77);
        k153.add(hp88);
        k153.add(a0);
        k153.add(b1);
        if (!rt.look(k153, s81)) {
          zf::Acc acc85(st);
          for (zf::Arcs it82(st, t77); it82.next();) {
            rt.tick();
            const zf::Label h83 = it82.label;
            const zf::S t84 = it82.target;
            zf::Key k87(363865927);
            k87.add(-1476725258);
            k87.add(h83);
            k87.add(t84);
            k87.add(hp88);
            k87.add(a0);
            k87.add(b1);
            zf::S r86;
            if (!rt.look(k87, r86)) {
              const zf::Path hp96 = zf::Path::one(h83);
              const zf::Path p97 = zf::Path::cat(hp88, hp96);
              zf::S s89;
              zf::Key k152(-776757906);
              k152.add(-1194495815);
              k152.add(t84);
              k152.add(p97);
              k152.add(a0);
              k152.add(b1);
              if (!rt.look(k152, s89)) {
                zf::Acc acc93(st);
                for (zf::Arcs it90(st, t84); it90.next();) {
                  rt.tick();
                  const zf::Label h91 = it90.label;
                  const zf::S t92 = it90.target;
                  zf::Key k95(-776757906);
                  k95.add(1194495814);
                  k95.add(h91);
                  k95.add(t92);
                  k95.add(p97);
                  k95.add(a0);
                  k95.add(b1);
                  zf::S r94;
                  if (!rt.look(k95, r94)) {
                    const zf::Path hp105 = zf::Path::one(h91);
                    const zf::Path p106 = zf::Path::cat(p97, hp105);
                    zf::S s98;
                    zf::Key k151(-785282961);
                    k151.add(1939017929);
                    k151.add(t92);
                    k151.add(p106);
                    k151.add(a0);
                    k151.add(b1);
                    if (!rt.look(k151, s98)) {
                      zf::Acc acc102(st);
                      for (zf::Arcs it99(st, t92); it99.next();) {
                        rt.tick();
                        const zf::Label h100 = it99.label;
                        const zf::S t101 = it99.target;
                        zf::Key k104(-785282961);
                        k104.add(-1939017930);
                        k104.add(h100);
                        k104.add(t101);
                        k104.add(p106);
                        k104.add(a0);
                        k104.add(b1);
                        zf::S r103;
                        if (!rt.look(k104, r103)) {
                          const zf::Path hp114 = zf::Path::one(h100);
                          const zf::Path p115 = zf::Path::cat(p106, hp114);
                          zf::S s107;
                          zf::Key k150(563528980);
                          k150.add(1710880231);
                          k150.add(t101);
                          k150.add(p115);
                          k150.add(a0);
                          k150.add(b1);
                          if (!rt.look(k150, s107)) {
                            zf::Acc acc111(st);
                            for (zf::Arcs it108(st, t101); it108.next();) {
                              rt.tick();
                              const zf::Label h109 = it108.label;
                              const zf::S t110 = it108.target;
                              zf::Key k113(563528980);
                              k113.add(-1710880232);
                              k113.add(h109);
                              k113.add(t110);
                              k113.add(p115);
                              k113.add(a0);
                              k113.add(b1);
                              zf::S r112;
                              if (!rt.look(k113, r112)) {
                                const zf::Path hp123 = zf::Path::one(h109);
                                const zf::Path p124 = zf::Path::cat(p115, hp123);
                                zf::S s116;
                                zf::Key k149(-170041804);
                                k149.add(-313222325);
                                k149.add(t110);
                                k149.add(p124);
                                k149.add(a0);
                                k149.add(b1);
                                if (!rt.look(k149, s116)) {
                                  zf::Acc acc120(st);
                                  for (zf::Arcs it117(st, t110); it117.next();) {
                                    rt.tick();
                                    const zf::Label h118 = it117.label;
                                    const zf::S t119 = it117.target;
                                    zf::Key k122(-170041804);
                                    k122.add(313222324);
                                    k122.add(h118);
                                    k122.add(t119);
                                    k122.add(p124);
                                    k122.add(a0);
                                    k122.add(b1);
                                    zf::S r121;
                                    if (!rt.look(k122, r121)) {
                                      const zf::Path hp132 = zf::Path::one(h118);
                                      const zf::Path p133 = zf::Path::cat(p124, hp132);
                                      zf::S s125;
                                      zf::Key k148(-1788805949);
                                      k148.add(660905301);
                                      k148.add(t119);
                                      k148.add(p133);
                                      k148.add(a0);
                                      k148.add(b1);
                                      if (!rt.look(k148, s125)) {
                                        zf::Acc acc129(st);
                                        for (zf::Arcs it126(st, t119); it126.next();) {
                                          rt.tick();
                                          const zf::Label h127 = it126.label;
                                          const zf::S t128 = it126.target;
                                          zf::Key k131(-1788805949);
                                          k131.add(-660905302);
                                          k131.add(h127);
                                          k131.add(t128);
                                          k131.add(p133);
                                          k131.add(a0);
                                          k131.add(b1);
                                          zf::S r130;
                                          if (!rt.look(k131, r130)) {
                                            const zf::Path hp141 = zf::Path::one(h127);
                                            const zf::Path p142 = zf::Path::cat(p133, hp141);
                                            zf::S s134;
                                            zf::Key k147(10177811);
                                            k147.add(-1257220293);
                                            k147.add(t128);
                                            k147.add(p142);
                                            k147.add(a0);
                                            k147.add(b1);
                                            if (!rt.look(k147, s134)) {
                                              zf::Acc acc138(st);
                                              for (zf::Arcs it135(st, t128); it135.next();) {
                                                rt.tick();
                                                const zf::Label h136 = it135.label;
                                                const zf::S t137 = it135.target;
                                                zf::Key k140(10177811);
                                                k140.add(1257220292);
                                                k140.add(h136);
                                                k140.add(t137);
                                                k140.add(p142);
                                                k140.add(a0);
                                                k140.add(b1);
                                                zf::S r139;
                                                if (!rt.look(k140, r139)) {
                                                const zf::Path hp143 = zf::Path::one(h136);
                                                const zf::Path p144 = zf::Path::cat(p142, hp143);
                                                const zf::Path p145 = zf::Path::cat(a0, p144);
                                                const zf::S s146 = r0(rt, p145, t137, b1);
                                                  r139 = s146;
                                                  rt.keep(k140, r139);
                                                }
                                                acc138.add(r139);
                                              }
                                              s134 = acc138.done();
                                              rt.keep(k147, s134);
                                            }
                                            r130 = s134;
                                            rt.keep(k131, r130);
                                          }
                                          acc129.add(r130);
                                        }
                                        s125 = acc129.done();
                                        rt.keep(k148, s125);
                                      }
                                      r121 = s125;
                                      rt.keep(k122, r121);
                                    }
                                    acc120.add(r121);
                                  }
                                  s116 = acc120.done();
                                  rt.keep(k149, s116);
                                }
                                r112 = s116;
                                rt.keep(k113, r112);
                              }
                              acc111.add(r112);
                            }
                            s107 = acc111.done();
                            rt.keep(k150, s107);
                          }
                          r103 = s107;
                          rt.keep(k104, r103);
                        }
                        acc102.add(r103);
                      }
                      s98 = acc102.done();
                      rt.keep(k151, s98);
                    }
                    r94 = s98;
                    rt.keep(k95, r94);
                  }
                  acc93.add(r94);
                }
                s89 = acc93.done();
                rt.keep(k152, s89);
              }
              r86 = s89;
              rt.keep(k87, r86);
            }
            acc85.add(r86);
          }
          s81 = acc85.done();
          rt.keep(k153, s81);
        }
        r79 = s81;
        rt.keep(k80, r79);
      }
      acc78.add(r79);
    }
    s73 = acc78.done();
  }
  res6 = zf::mat(st, zf::uni(zf::base(s7), zf::base(s73)));
  rt.keep(k5, res6);
  return res6;
}
static zf::S r1(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k154(-2);
  k154.add(a0);
  k154.add(b0);
  zf::S res155;
  if (rt.look(k154, res155)) return res155;
  const zf::S s157 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p205 = zf::Path::cat(a0, K[2]);
  zf::S s156;
  {
    zf::Acc acc161(st);
    for (zf::Arcs it158(st, s157); it158.next();) {
      rt.tick();
      const zf::Label h159 = it158.label;
      const zf::S t160 = it158.target;
      zf::S s163;
      zf::Key k213(944071643);
      k213.add(1345249928);
      k213.add(t160);
      k213.add(p205);
      if (!rt.look(k213, s163)) {
        zf::Acc acc167(st);
        for (zf::Arcs it164(st, t160); it164.next();) {
          rt.tick();
          const zf::Label h165 = it164.label;
          const zf::S t166 = it164.target;
          zf::S s169;
          zf::Key k212(996987914);
          k212.add(-385842058);
          k212.add(t166);
          k212.add(p205);
          if (!rt.look(k212, s169)) {
            zf::Acc acc173(st);
            for (zf::Arcs it170(st, t166); it170.next();) {
              rt.tick();
              const zf::Label h171 = it170.label;
              const zf::S t172 = it170.target;
              zf::S s175;
              zf::Key k211(-563399402);
              k211.add(1533521746);
              k211.add(t172);
              k211.add(p205);
              if (!rt.look(k211, s175)) {
                zf::Acc acc179(st);
                for (zf::Arcs it176(st, t172); it176.next();) {
                  rt.tick();
                  const zf::Label h177 = it176.label;
                  const zf::S t178 = it176.target;
                  zf::S s181;
                  zf::Key k210(1891949650);
                  k210.add(536771260);
                  k210.add(t178);
                  k210.add(p205);
                  if (!rt.look(k210, s181)) {
                    zf::Acc acc185(st);
                    for (zf::Arcs it182(st, t178); it182.next();) {
                      rt.tick();
                      const zf::Label h183 = it182.label;
                      const zf::S t184 = it182.target;
                      zf::S s187;
                      zf::Key k209(1533908358);
                      k209.add(1959311572);
                      k209.add(t184);
                      k209.add(p205);
                      if (!rt.look(k209, s187)) {
                        zf::Acc acc191(st);
                        for (zf::Arcs it188(st, t184); it188.next();) {
                          rt.tick();
                          const zf::Label h189 = it188.label;
                          const zf::S t190 = it188.target;
                          zf::S s193;
                          zf::Key k208(-823678215);
                          k208.add(-1284315590);
                          k208.add(t190);
                          k208.add(p205);
                          if (!rt.look(k208, s193)) {
                            zf::Acc acc197(st);
                            for (zf::Arcs it194(st, t190); it194.next();) {
                              rt.tick();
                              const zf::Label h195 = it194.label;
                              const zf::S t196 = it194.target;
                              zf::S s199;
                              zf::Key k207(-2108345443);
                              k207.add(1875868174);
                              k207.add(t196);
                              k207.add(p205);
                              if (!rt.look(k207, s199)) {
                                zf::Acc acc203(st);
                                for (zf::Arcs it200(st, t196); it200.next();) {
                                  rt.tick();
                                  const zf::Label h201 = it200.label;
                                  const zf::S t202 = it200.target;
                                  const zf::S s206 = r4(rt, p205, t202);
                                  const zf::S r204 = s206;
                                  acc203.add(r204);
                                }
                                s199 = acc203.done();
                                rt.keep(k207, s199);
                              }
                              const zf::S r198 = s199;
                              acc197.add(r198);
                            }
                            s193 = acc197.done();
                            rt.keep(k208, s193);
                          }
                          const zf::S r192 = s193;
                          acc191.add(r192);
                        }
                        s187 = acc191.done();
                        rt.keep(k209, s187);
                      }
                      const zf::S r186 = s187;
                      acc185.add(r186);
                    }
                    s181 = acc185.done();
                    rt.keep(k210, s181);
                  }
                  const zf::S r180 = s181;
                  acc179.add(r180);
                }
                s175 = acc179.done();
                rt.keep(k211, s175);
              }
              const zf::S r174 = s175;
              acc173.add(r174);
            }
            s169 = acc173.done();
            rt.keep(k212, s169);
          }
          const zf::S r168 = s169;
          acc167.add(r168);
        }
        s163 = acc167.done();
        rt.keep(k213, s163);
      }
      const zf::S r162 = s163;
      acc161.add(r162);
    }
    s156 = acc161.done();
  }
  const zf::S s215 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s214;
  {
    zf::Acc acc219(st);
    for (zf::Arcs it216(st, s215); it216.next();) {
      rt.tick();
      const zf::Label h217 = it216.label;
      const zf::S t218 = it216.target;
      const zf::Path hp263 = zf::Path::one(h217);
      zf::S s221;
      zf::Key k286(-131161028);
      k286.add(-899107559);
      k286.add(t218);
      k286.add(hp263);
      k286.add(a0);
      if (!rt.look(k286, s221)) {
        zf::Acc acc225(st);
        for (zf::Arcs it222(st, t218); it222.next();) {
          rt.tick();
          const zf::Label h223 = it222.label;
          const zf::S t224 = it222.target;
          const zf::Path hp264 = zf::Path::one(h223);
          const zf::Path p265 = zf::Path::cat(hp263, hp264);
          zf::S s227;
          zf::Key k285(1660256130);
          k285.add(-2045781946);
          k285.add(t224);
          k285.add(p265);
          k285.add(a0);
          if (!rt.look(k285, s227)) {
            zf::Acc acc231(st);
            for (zf::Arcs it228(st, t224); it228.next();) {
              rt.tick();
              const zf::Label h229 = it228.label;
              const zf::S t230 = it228.target;
              const zf::Path hp266 = zf::Path::one(h229);
              const zf::Path p267 = zf::Path::cat(p265, hp266);
              zf::S s233;
              zf::Key k284(691622885);
              k284.add(-1695068227);
              k284.add(t230);
              k284.add(p267);
              k284.add(a0);
              if (!rt.look(k284, s233)) {
                zf::Acc acc237(st);
                for (zf::Arcs it234(st, t230); it234.next();) {
                  rt.tick();
                  const zf::Label h235 = it234.label;
                  const zf::S t236 = it234.target;
                  const zf::Path hp268 = zf::Path::one(h235);
                  const zf::Path p269 = zf::Path::cat(p267, hp268);
                  zf::S s239;
                  zf::Key k283(-1665807529);
                  k283.add(1106841840);
                  k283.add(t236);
                  k283.add(p269);
                  k283.add(a0);
                  if (!rt.look(k283, s239)) {
                    zf::Acc acc243(st);
                    for (zf::Arcs it240(st, t236); it240.next();) {
                      rt.tick();
                      const zf::Label h241 = it240.label;
                      const zf::S t242 = it240.target;
                      const zf::Path hp270 = zf::Path::one(h241);
                      const zf::Path p271 = zf::Path::cat(p269, hp270);
                      zf::S s245;
                      zf::Key k282(37797140);
                      k282.add(1696149811);
                      k282.add(t242);
                      k282.add(p271);
                      k282.add(a0);
                      if (!rt.look(k282, s245)) {
                        zf::Acc acc249(st);
                        for (zf::Arcs it246(st, t242); it246.next();) {
                          rt.tick();
                          const zf::Label h247 = it246.label;
                          const zf::S t248 = it246.target;
                          const zf::Path hp272 = zf::Path::one(h247);
                          const zf::Path p273 = zf::Path::cat(p271, hp272);
                          zf::S s251;
                          zf::Key k281(1872443493);
                          k281.add(-965540166);
                          k281.add(t248);
                          k281.add(p273);
                          k281.add(a0);
                          if (!rt.look(k281, s251)) {
                            zf::Acc acc255(st);
                            for (zf::Arcs it252(st, t248); it252.next();) {
                              rt.tick();
                              const zf::Label h253 = it252.label;
                              const zf::S t254 = it252.target;
                              const zf::Path hp274 = zf::Path::one(h253);
                              const zf::Path p275 = zf::Path::cat(p273, hp274);
                              zf::S s257;
                              zf::Key k280(-1731026866);
                              k280.add(410021833);
                              k280.add(t254);
                              k280.add(p275);
                              k280.add(a0);
                              if (!rt.look(k280, s257)) {
                                zf::Acc acc261(st);
                                for (zf::Arcs it258(st, t254); it258.next();) {
                                  rt.tick();
                                  const zf::Label h259 = it258.label;
                                  const zf::S t260 = it258.target;
                                  const zf::Path hp276 = zf::Path::one(h259);
                                  const zf::Path p277 = zf::Path::cat(p275, hp276);
                                  const zf::Path p278 = zf::Path::cat(a0, p277);
                                  const zf::S s279 = r1(rt, p278, t260);
                                  const zf::S r262 = s279;
                                  acc261.add(r262);
                                }
                                s257 = acc261.done();
                                rt.keep(k280, s257);
                              }
                              const zf::S r256 = s257;
                              acc255.add(r256);
                            }
                            s251 = acc255.done();
                            rt.keep(k281, s251);
                          }
                          const zf::S r250 = s251;
                          acc249.add(r250);
                        }
                        s245 = acc249.done();
                        rt.keep(k282, s245);
                      }
                      const zf::S r244 = s245;
                      acc243.add(r244);
                    }
                    s239 = acc243.done();
                    rt.keep(k283, s239);
                  }
                  const zf::S r238 = s239;
                  acc237.add(r238);
                }
                s233 = acc237.done();
                rt.keep(k284, s233);
              }
              const zf::S r232 = s233;
              acc231.add(r232);
            }
            s227 = acc231.done();
            rt.keep(k285, s227);
          }
          const zf::S r226 = s227;
          acc225.add(r226);
        }
        s221 = acc225.done();
        rt.keep(k286, s221);
      }
      const zf::S r220 = s221;
      acc219.add(r220);
    }
    s214 = acc219.done();
  }
  res155 = zf::mat(st, zf::uni(zf::base(s156), zf::base(s214)));
  rt.keep(k154, res155);
  return res155;
}
static zf::S r2(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k287(-3);
  k287.add(a0);
  k287.add(b0);
  k287.add(b1);
  zf::S res288;
  if (rt.look(k287, res288)) return res288;
  const zf::S s290 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p297 = zf::Path::cat(a0, K[2]);
  zf::S s289;
  {
    zf::Acc acc294(st);
    for (zf::Arcs it291(st, s290); it291.next();) {
      rt.tick();
      const zf::Label h292 = it291.label;
      const zf::S t293 = it291.target;
      zf::Key k296(-466220011);
      k296.add(-1451559971);
      k296.add(h292);
      k296.add(t293);
      k296.add(p297);
      k296.add(b1);
      zf::S r295;
      if (!rt.look(k296, r295)) {
        zf::S s298;
        zf::Key k354(-1065699695);
        k354.add(-836150114);
        k354.add(t293);
        k354.add(p297);
        k354.add(b1);
        if (!rt.look(k354, s298)) {
          zf::Acc acc302(st);
          for (zf::Arcs it299(st, t293); it299.next();) {
            rt.tick();
            const zf::Label h300 = it299.label;
            const zf::S t301 = it299.target;
            zf::Key k304(-1065699695);
            k304.add(836150113);
            k304.add(h300);
            k304.add(t301);
            k304.add(p297);
            k304.add(b1);
            zf::S r303;
            if (!rt.look(k304, r303)) {
              zf::S s305;
              zf::Key k353(-761319212);
              k353.add(-614052524);
              k353.add(t301);
              k353.add(p297);
              k353.add(b1);
              if (!rt.look(k353, s305)) {
                zf::Acc acc309(st);
                for (zf::Arcs it306(st, t301); it306.next();) {
                  rt.tick();
                  const zf::Label h307 = it306.label;
                  const zf::S t308 = it306.target;
                  zf::Key k311(-761319212);
                  k311.add(614052523);
                  k311.add(h307);
                  k311.add(t308);
                  k311.add(p297);
                  k311.add(b1);
                  zf::S r310;
                  if (!rt.look(k311, r310)) {
                    zf::S s312;
                    zf::Key k352(-1453450210);
                    k352.add(-1514633905);
                    k352.add(t308);
                    k352.add(p297);
                    k352.add(b1);
                    if (!rt.look(k352, s312)) {
                      zf::Acc acc316(st);
                      for (zf::Arcs it313(st, t308); it313.next();) {
                        rt.tick();
                        const zf::Label h314 = it313.label;
                        const zf::S t315 = it313.target;
                        zf::Key k318(-1453450210);
                        k318.add(1514633904);
                        k318.add(h314);
                        k318.add(t315);
                        k318.add(p297);
                        k318.add(b1);
                        zf::S r317;
                        if (!rt.look(k318, r317)) {
                          zf::S s319;
                          zf::Key k351(2102520080);
                          k351.add(-1053458992);
                          k351.add(t315);
                          k351.add(p297);
                          k351.add(b1);
                          if (!rt.look(k351, s319)) {
                            zf::Acc acc323(st);
                            for (zf::Arcs it320(st, t315); it320.next();) {
                              rt.tick();
                              const zf::Label h321 = it320.label;
                              const zf::S t322 = it320.target;
                              zf::Key k325(2102520080);
                              k325.add(1053458991);
                              k325.add(h321);
                              k325.add(t322);
                              k325.add(p297);
                              k325.add(b1);
                              zf::S r324;
                              if (!rt.look(k325, r324)) {
                                zf::S s326;
                                zf::Key k350(-1278595868);
                                k350.add(80941495);
                                k350.add(t322);
                                k350.add(p297);
                                k350.add(b1);
                                if (!rt.look(k350, s326)) {
                                  zf::Acc acc330(st);
                                  for (zf::Arcs it327(st, t322); it327.next();) {
                                    rt.tick();
                                    const zf::Label h328 = it327.label;
                                    const zf::S t329 = it327.target;
                                    zf::Key k332(-1278595868);
                                    k332.add(-80941496);
                                    k332.add(h328);
                                    k332.add(t329);
                                    k332.add(p297);
                                    k332.add(b1);
                                    zf::S r331;
                                    if (!rt.look(k332, r331)) {
                                      zf::S s333;
                                      zf::Key k349(1430579205);
                                      k349.add(-1803502492);
                                      k349.add(t329);
                                      k349.add(p297);
                                      k349.add(b1);
                                      if (!rt.look(k349, s333)) {
                                        zf::Acc acc337(st);
                                        for (zf::Arcs it334(st, t329); it334.next();) {
                                          rt.tick();
                                          const zf::Label h335 = it334.label;
                                          const zf::S t336 = it334.target;
                                          zf::Key k339(1430579205);
                                          k339.add(1803502491);
                                          k339.add(h335);
                                          k339.add(t336);
                                          k339.add(p297);
                                          k339.add(b1);
                                          zf::S r338;
                                          if (!rt.look(k339, r338)) {
                                            zf::S s340;
                                            zf::Key k348(-2011859525);
                                            k348.add(-1733862985);
                                            k348.add(t336);
                                            k348.add(p297);
                                            k348.add(b1);
                                            if (!rt.look(k348, s340)) {
                                              zf::Acc acc344(st);
                                              for (zf::Arcs it341(st, t336); it341.next();) {
                                                rt.tick();
                                                const zf::Label h342 = it341.label;
                                                const zf::S t343 = it341.target;
                                                zf::Key k346(-2011859525);
                                                k346.add(1733862984);
                                                k346.add(h342);
                                                k346.add(t343);
                                                k346.add(p297);
                                                k346.add(b1);
                                                zf::S r345;
                                                if (!rt.look(k346, r345)) {
                                                const zf::S s347 = r5(rt, p297, t343, b1);
                                                  r345 = s347;
                                                  rt.keep(k346, r345);
                                                }
                                                acc344.add(r345);
                                              }
                                              s340 = acc344.done();
                                              rt.keep(k348, s340);
                                            }
                                            r338 = s340;
                                            rt.keep(k339, r338);
                                          }
                                          acc337.add(r338);
                                        }
                                        s333 = acc337.done();
                                        rt.keep(k349, s333);
                                      }
                                      r331 = s333;
                                      rt.keep(k332, r331);
                                    }
                                    acc330.add(r331);
                                  }
                                  s326 = acc330.done();
                                  rt.keep(k350, s326);
                                }
                                r324 = s326;
                                rt.keep(k325, r324);
                              }
                              acc323.add(r324);
                            }
                            s319 = acc323.done();
                            rt.keep(k351, s319);
                          }
                          r317 = s319;
                          rt.keep(k318, r317);
                        }
                        acc316.add(r317);
                      }
                      s312 = acc316.done();
                      rt.keep(k352, s312);
                    }
                    r310 = s312;
                    rt.keep(k311, r310);
                  }
                  acc309.add(r310);
                }
                s305 = acc309.done();
                rt.keep(k353, s305);
              }
              r303 = s305;
              rt.keep(k304, r303);
            }
            acc302.add(r303);
          }
          s298 = acc302.done();
          rt.keep(k354, s298);
        }
        r295 = s298;
        rt.keep(k296, r295);
      }
      acc294.add(r295);
    }
    s289 = acc294.done();
  }
  const zf::S s356 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s355;
  {
    zf::Acc acc360(st);
    for (zf::Arcs it357(st, s356); it357.next();) {
      rt.tick();
      const zf::Label h358 = it357.label;
      const zf::S t359 = it357.target;
      zf::Key k362(-359859644);
      k362.add(-389131934);
      k362.add(h358);
      k362.add(t359);
      k362.add(a0);
      k362.add(b1);
      zf::S r361;
      if (!rt.look(k362, r361)) {
        const zf::Path hp370 = zf::Path::one(h358);
        zf::S s363;
        zf::Key k435(1232932601);
        k435.add(-1810849719);
        k435.add(t359);
        k435.add(hp370);
        k435.add(a0);
        k435.add(b1);
        if (!rt.look(k435, s363)) {
          zf::Acc acc367(st);
          for (zf::Arcs it364(st, t359); it364.next();) {
            rt.tick();
            const zf::Label h365 = it364.label;
            const zf::S t366 = it364.target;
            zf::Key k369(1232932601);
            k369.add(1810849718);
            k369.add(h365);
            k369.add(t366);
            k369.add(hp370);
            k369.add(a0);
            k369.add(b1);
            zf::S r368;
            if (!rt.look(k369, r368)) {
              const zf::Path hp378 = zf::Path::one(h365);
              const zf::Path p379 = zf::Path::cat(hp370, hp378);
              zf::S s371;
              zf::Key k434(1541619686);
              k434.add(-1546554004);
              k434.add(t366);
              k434.add(p379);
              k434.add(a0);
              k434.add(b1);
              if (!rt.look(k434, s371)) {
                zf::Acc acc375(st);
                for (zf::Arcs it372(st, t366); it372.next();) {
                  rt.tick();
                  const zf::Label h373 = it372.label;
                  const zf::S t374 = it372.target;
                  zf::Key k377(1541619686);
                  k377.add(1546554003);
                  k377.add(h373);
                  k377.add(t374);
                  k377.add(p379);
                  k377.add(a0);
                  k377.add(b1);
                  zf::S r376;
                  if (!rt.look(k377, r376)) {
                    const zf::Path hp387 = zf::Path::one(h373);
                    const zf::Path p388 = zf::Path::cat(p379, hp387);
                    zf::S s380;
                    zf::Key k433(1088185535);
                    k433.add(-2029605915);
                    k433.add(t374);
                    k433.add(p388);
                    k433.add(a0);
                    k433.add(b1);
                    if (!rt.look(k433, s380)) {
                      zf::Acc acc384(st);
                      for (zf::Arcs it381(st, t374); it381.next();) {
                        rt.tick();
                        const zf::Label h382 = it381.label;
                        const zf::S t383 = it381.target;
                        zf::Key k386(1088185535);
                        k386.add(2029605914);
                        k386.add(h382);
                        k386.add(t383);
                        k386.add(p388);
                        k386.add(a0);
                        k386.add(b1);
                        zf::S r385;
                        if (!rt.look(k386, r385)) {
                          const zf::Path hp396 = zf::Path::one(h382);
                          const zf::Path p397 = zf::Path::cat(p388, hp396);
                          zf::S s389;
                          zf::Key k432(-237426104);
                          k432.add(-932048786);
                          k432.add(t383);
                          k432.add(p397);
                          k432.add(a0);
                          k432.add(b1);
                          if (!rt.look(k432, s389)) {
                            zf::Acc acc393(st);
                            for (zf::Arcs it390(st, t383); it390.next();) {
                              rt.tick();
                              const zf::Label h391 = it390.label;
                              const zf::S t392 = it390.target;
                              zf::Key k395(-237426104);
                              k395.add(932048785);
                              k395.add(h391);
                              k395.add(t392);
                              k395.add(p397);
                              k395.add(a0);
                              k395.add(b1);
                              zf::S r394;
                              if (!rt.look(k395, r394)) {
                                const zf::Path hp405 = zf::Path::one(h391);
                                const zf::Path p406 = zf::Path::cat(p397, hp405);
                                zf::S s398;
                                zf::Key k431(-1415822270);
                                k431.add(1993771427);
                                k431.add(t392);
                                k431.add(p406);
                                k431.add(a0);
                                k431.add(b1);
                                if (!rt.look(k431, s398)) {
                                  zf::Acc acc402(st);
                                  for (zf::Arcs it399(st, t392); it399.next();) {
                                    rt.tick();
                                    const zf::Label h400 = it399.label;
                                    const zf::S t401 = it399.target;
                                    zf::Key k404(-1415822270);
                                    k404.add(-1993771428);
                                    k404.add(h400);
                                    k404.add(t401);
                                    k404.add(p406);
                                    k404.add(a0);
                                    k404.add(b1);
                                    zf::S r403;
                                    if (!rt.look(k404, r403)) {
                                      const zf::Path hp414 = zf::Path::one(h400);
                                      const zf::Path p415 = zf::Path::cat(p406, hp414);
                                      zf::S s407;
                                      zf::Key k430(1907485230);
                                      k430.add(719260351);
                                      k430.add(t401);
                                      k430.add(p415);
                                      k430.add(a0);
                                      k430.add(b1);
                                      if (!rt.look(k430, s407)) {
                                        zf::Acc acc411(st);
                                        for (zf::Arcs it408(st, t401); it408.next();) {
                                          rt.tick();
                                          const zf::Label h409 = it408.label;
                                          const zf::S t410 = it408.target;
                                          zf::Key k413(1907485230);
                                          k413.add(-719260352);
                                          k413.add(h409);
                                          k413.add(t410);
                                          k413.add(p415);
                                          k413.add(a0);
                                          k413.add(b1);
                                          zf::S r412;
                                          if (!rt.look(k413, r412)) {
                                            const zf::Path hp423 = zf::Path::one(h409);
                                            const zf::Path p424 = zf::Path::cat(p415, hp423);
                                            zf::S s416;
                                            zf::Key k429(-488967173);
                                            k429.add(-1486994099);
                                            k429.add(t410);
                                            k429.add(p424);
                                            k429.add(a0);
                                            k429.add(b1);
                                            if (!rt.look(k429, s416)) {
                                              zf::Acc acc420(st);
                                              for (zf::Arcs it417(st, t410); it417.next();) {
                                                rt.tick();
                                                const zf::Label h418 = it417.label;
                                                const zf::S t419 = it417.target;
                                                zf::Key k422(-488967173);
                                                k422.add(1486994098);
                                                k422.add(h418);
                                                k422.add(t419);
                                                k422.add(p424);
                                                k422.add(a0);
                                                k422.add(b1);
                                                zf::S r421;
                                                if (!rt.look(k422, r421)) {
                                                const zf::Path hp425 = zf::Path::one(h418);
                                                const zf::Path p426 = zf::Path::cat(p424, hp425);
                                                const zf::Path p427 = zf::Path::cat(a0, p426);
                                                const zf::S s428 = r2(rt, p427, t419, b1);
                                                  r421 = s428;
                                                  rt.keep(k422, r421);
                                                }
                                                acc420.add(r421);
                                              }
                                              s416 = acc420.done();
                                              rt.keep(k429, s416);
                                            }
                                            r412 = s416;
                                            rt.keep(k413, r412);
                                          }
                                          acc411.add(r412);
                                        }
                                        s407 = acc411.done();
                                        rt.keep(k430, s407);
                                      }
                                      r403 = s407;
                                      rt.keep(k404, r403);
                                    }
                                    acc402.add(r403);
                                  }
                                  s398 = acc402.done();
                                  rt.keep(k431, s398);
                                }
                                r394 = s398;
                                rt.keep(k395, r394);
                              }
                              acc393.add(r394);
                            }
                            s389 = acc393.done();
                            rt.keep(k432, s389);
                          }
                          r385 = s389;
                          rt.keep(k386, r385);
                        }
                        acc384.add(r385);
                      }
                      s380 = acc384.done();
                      rt.keep(k433, s380);
                    }
                    r376 = s380;
                    rt.keep(k377, r376);
                  }
                  acc375.add(r376);
                }
                s371 = acc375.done();
                rt.keep(k434, s371);
              }
              r368 = s371;
              rt.keep(k369, r368);
            }
            acc367.add(r368);
          }
          s363 = acc367.done();
          rt.keep(k435, s363);
        }
        r361 = s363;
        rt.keep(k362, r361);
      }
      acc360.add(r361);
    }
    s355 = acc360.done();
  }
  res288 = zf::mat(st, zf::uni(zf::base(s289), zf::base(s355)));
  rt.keep(k287, res288);
  return res288;
}
static zf::S r3(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k436(-4);
  k436.add(a0);
  k436.add(b0);
  k436.add(b1);
  zf::S res437;
  if (rt.look(k436, res437)) return res437;
  const zf::S s438 = r6(rt, K[0], a0, b0, b1);
  res437 = s438;
  rt.keep(k436, res437);
  return res437;
}
static zf::S r4(zf::Rt& rt, const zf::Path& a0, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k439(-5);
  k439.add(a0);
  k439.add(b0);
  zf::S res440;
  if (rt.look(k439, res440)) return res440;
  const zf::S s441 = r7(rt, K[0], a0, b0);
  res440 = s441;
  rt.keep(k439, res440);
  return res440;
}
static zf::S r5(zf::Rt& rt, const zf::Path& a0, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k442(-6);
  k442.add(a0);
  k442.add(b0);
  k442.add(b1);
  zf::S res443;
  if (rt.look(k442, res443)) return res443;
  const zf::S s444 = r8(rt, K[0], a0, b0, b1);
  res443 = s444;
  rt.keep(k442, res443);
  return res443;
}
static zf::S r6(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k445(-7);
  k445.add(a0);
  k445.add(a1);
  k445.add(b0);
  k445.add(b1);
  zf::S res446;
  if (rt.look(k445, res446)) return res446;
  const zf::S s448 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p455 = zf::Path::cat(a0, K[2]);
  zf::S s447;
  {
    zf::Acc acc452(st);
    for (zf::Arcs it449(st, s448); it449.next();) {
      rt.tick();
      const zf::Label h450 = it449.label;
      const zf::S t451 = it449.target;
      zf::Key k454(38256291);
      k454.add(842605594);
      k454.add(h450);
      k454.add(t451);
      k454.add(p455);
      k454.add(a1);
      k454.add(b1);
      zf::S r453;
      if (!rt.look(k454, r453)) {
        zf::S s456;
        zf::Key k512(685681404);
        k512.add(-397551537);
        k512.add(t451);
        k512.add(p455);
        k512.add(a1);
        k512.add(b1);
        if (!rt.look(k512, s456)) {
          zf::Acc acc460(st);
          for (zf::Arcs it457(st, t451); it457.next();) {
            rt.tick();
            const zf::Label h458 = it457.label;
            const zf::S t459 = it457.target;
            zf::Key k462(685681404);
            k462.add(397551536);
            k462.add(h458);
            k462.add(t459);
            k462.add(p455);
            k462.add(a1);
            k462.add(b1);
            zf::S r461;
            if (!rt.look(k462, r461)) {
              zf::S s463;
              zf::Key k511(535037308);
              k511.add(290774059);
              k511.add(t459);
              k511.add(p455);
              k511.add(a1);
              k511.add(b1);
              if (!rt.look(k511, s463)) {
                zf::Acc acc467(st);
                for (zf::Arcs it464(st, t459); it464.next();) {
                  rt.tick();
                  const zf::Label h465 = it464.label;
                  const zf::S t466 = it464.target;
                  zf::Key k469(535037308);
                  k469.add(-290774060);
                  k469.add(h465);
                  k469.add(t466);
                  k469.add(p455);
                  k469.add(a1);
                  k469.add(b1);
                  zf::S r468;
                  if (!rt.look(k469, r468)) {
                    zf::S s470;
                    zf::Key k510(-113978278);
                    k510.add(-705746459);
                    k510.add(t466);
                    k510.add(p455);
                    k510.add(a1);
                    k510.add(b1);
                    if (!rt.look(k510, s470)) {
                      zf::Acc acc474(st);
                      for (zf::Arcs it471(st, t466); it471.next();) {
                        rt.tick();
                        const zf::Label h472 = it471.label;
                        const zf::S t473 = it471.target;
                        zf::Key k476(-113978278);
                        k476.add(705746458);
                        k476.add(h472);
                        k476.add(t473);
                        k476.add(p455);
                        k476.add(a1);
                        k476.add(b1);
                        zf::S r475;
                        if (!rt.look(k476, r475)) {
                          zf::S s477;
                          zf::Key k509(811350886);
                          k509.add(-806981987);
                          k509.add(t473);
                          k509.add(p455);
                          k509.add(a1);
                          k509.add(b1);
                          if (!rt.look(k509, s477)) {
                            zf::Acc acc481(st);
                            for (zf::Arcs it478(st, t473); it478.next();) {
                              rt.tick();
                              const zf::Label h479 = it478.label;
                              const zf::S t480 = it478.target;
                              zf::Key k483(811350886);
                              k483.add(806981986);
                              k483.add(h479);
                              k483.add(t480);
                              k483.add(p455);
                              k483.add(a1);
                              k483.add(b1);
                              zf::S r482;
                              if (!rt.look(k483, r482)) {
                                zf::S s484;
                                zf::Key k508(-793725587);
                                k508.add(2017948962);
                                k508.add(t480);
                                k508.add(p455);
                                k508.add(a1);
                                k508.add(b1);
                                if (!rt.look(k508, s484)) {
                                  zf::Acc acc488(st);
                                  for (zf::Arcs it485(st, t480); it485.next();) {
                                    rt.tick();
                                    const zf::Label h486 = it485.label;
                                    const zf::S t487 = it485.target;
                                    zf::Key k490(-793725587);
                                    k490.add(-2017948963);
                                    k490.add(h486);
                                    k490.add(t487);
                                    k490.add(p455);
                                    k490.add(a1);
                                    k490.add(b1);
                                    zf::S r489;
                                    if (!rt.look(k490, r489)) {
                                      zf::S s491;
                                      zf::Key k507(-1614342655);
                                      k507.add(284786541);
                                      k507.add(t487);
                                      k507.add(p455);
                                      k507.add(a1);
                                      k507.add(b1);
                                      if (!rt.look(k507, s491)) {
                                        zf::Acc acc495(st);
                                        for (zf::Arcs it492(st, t487); it492.next();) {
                                          rt.tick();
                                          const zf::Label h493 = it492.label;
                                          const zf::S t494 = it492.target;
                                          zf::Key k497(-1614342655);
                                          k497.add(-284786542);
                                          k497.add(h493);
                                          k497.add(t494);
                                          k497.add(p455);
                                          k497.add(a1);
                                          k497.add(b1);
                                          zf::S r496;
                                          if (!rt.look(k497, r496)) {
                                            zf::S s498;
                                            zf::Key k506(-2085047366);
                                            k506.add(717783518);
                                            k506.add(t494);
                                            k506.add(p455);
                                            k506.add(a1);
                                            k506.add(b1);
                                            if (!rt.look(k506, s498)) {
                                              zf::Acc acc502(st);
                                              for (zf::Arcs it499(st, t494); it499.next();) {
                                                rt.tick();
                                                const zf::Label h500 = it499.label;
                                                const zf::S t501 = it499.target;
                                                zf::Key k504(-2085047366);
                                                k504.add(-717783519);
                                                k504.add(h500);
                                                k504.add(t501);
                                                k504.add(p455);
                                                k504.add(a1);
                                                k504.add(b1);
                                                zf::S r503;
                                                if (!rt.look(k504, r503)) {
                                                const zf::S s505 = r9(rt, p455, a1, t501, b1);
                                                  r503 = s505;
                                                  rt.keep(k504, r503);
                                                }
                                                acc502.add(r503);
                                              }
                                              s498 = acc502.done();
                                              rt.keep(k506, s498);
                                            }
                                            r496 = s498;
                                            rt.keep(k497, r496);
                                          }
                                          acc495.add(r496);
                                        }
                                        s491 = acc495.done();
                                        rt.keep(k507, s491);
                                      }
                                      r489 = s491;
                                      rt.keep(k490, r489);
                                    }
                                    acc488.add(r489);
                                  }
                                  s484 = acc488.done();
                                  rt.keep(k508, s484);
                                }
                                r482 = s484;
                                rt.keep(k483, r482);
                              }
                              acc481.add(r482);
                            }
                            s477 = acc481.done();
                            rt.keep(k509, s477);
                          }
                          r475 = s477;
                          rt.keep(k476, r475);
                        }
                        acc474.add(r475);
                      }
                      s470 = acc474.done();
                      rt.keep(k510, s470);
                    }
                    r468 = s470;
                    rt.keep(k469, r468);
                  }
                  acc467.add(r468);
                }
                s463 = acc467.done();
                rt.keep(k511, s463);
              }
              r461 = s463;
              rt.keep(k462, r461);
            }
            acc460.add(r461);
          }
          s456 = acc460.done();
          rt.keep(k512, s456);
        }
        r453 = s456;
        rt.keep(k454, r453);
      }
      acc452.add(r453);
    }
    s447 = acc452.done();
  }
  const zf::S s514 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s513;
  {
    zf::Acc acc518(st);
    for (zf::Arcs it515(st, s514); it515.next();) {
      rt.tick();
      const zf::Label h516 = it515.label;
      const zf::S t517 = it515.target;
      zf::Key k520(1473001906);
      k520.add(1971234733);
      k520.add(h516);
      k520.add(t517);
      k520.add(a0);
      k520.add(a1);
      k520.add(b1);
      zf::S r519;
      if (!rt.look(k520, r519)) {
        const zf::Path hp528 = zf::Path::one(h516);
        zf::S s521;
        zf::Key k593(1744656904);
        k593.add(-1252048963);
        k593.add(t517);
        k593.add(hp528);
        k593.add(a0);
        k593.add(a1);
        k593.add(b1);
        if (!rt.look(k593, s521)) {
          zf::Acc acc525(st);
          for (zf::Arcs it522(st, t517); it522.next();) {
            rt.tick();
            const zf::Label h523 = it522.label;
            const zf::S t524 = it522.target;
            zf::Key k527(1744656904);
            k527.add(1252048962);
            k527.add(h523);
            k527.add(t524);
            k527.add(hp528);
            k527.add(a0);
            k527.add(a1);
            k527.add(b1);
            zf::S r526;
            if (!rt.look(k527, r526)) {
              const zf::Path hp536 = zf::Path::one(h523);
              const zf::Path p537 = zf::Path::cat(hp528, hp536);
              zf::S s529;
              zf::Key k592(-447060200);
              k592.add(89108078);
              k592.add(t524);
              k592.add(p537);
              k592.add(a0);
              k592.add(a1);
              k592.add(b1);
              if (!rt.look(k592, s529)) {
                zf::Acc acc533(st);
                for (zf::Arcs it530(st, t524); it530.next();) {
                  rt.tick();
                  const zf::Label h531 = it530.label;
                  const zf::S t532 = it530.target;
                  zf::Key k535(-447060200);
                  k535.add(-89108079);
                  k535.add(h531);
                  k535.add(t532);
                  k535.add(p537);
                  k535.add(a0);
                  k535.add(a1);
                  k535.add(b1);
                  zf::S r534;
                  if (!rt.look(k535, r534)) {
                    const zf::Path hp545 = zf::Path::one(h531);
                    const zf::Path p546 = zf::Path::cat(p537, hp545);
                    zf::S s538;
                    zf::Key k591(1819740960);
                    k591.add(-788712655);
                    k591.add(t532);
                    k591.add(p546);
                    k591.add(a0);
                    k591.add(a1);
                    k591.add(b1);
                    if (!rt.look(k591, s538)) {
                      zf::Acc acc542(st);
                      for (zf::Arcs it539(st, t532); it539.next();) {
                        rt.tick();
                        const zf::Label h540 = it539.label;
                        const zf::S t541 = it539.target;
                        zf::Key k544(1819740960);
                        k544.add(788712654);
                        k544.add(h540);
                        k544.add(t541);
                        k544.add(p546);
                        k544.add(a0);
                        k544.add(a1);
                        k544.add(b1);
                        zf::S r543;
                        if (!rt.look(k544, r543)) {
                          const zf::Path hp554 = zf::Path::one(h540);
                          const zf::Path p555 = zf::Path::cat(p546, hp554);
                          zf::S s547;
                          zf::Key k590(177570066);
                          k590.add(-904783384);
                          k590.add(t541);
                          k590.add(p555);
                          k590.add(a0);
                          k590.add(a1);
                          k590.add(b1);
                          if (!rt.look(k590, s547)) {
                            zf::Acc acc551(st);
                            for (zf::Arcs it548(st, t541); it548.next();) {
                              rt.tick();
                              const zf::Label h549 = it548.label;
                              const zf::S t550 = it548.target;
                              zf::Key k553(177570066);
                              k553.add(904783383);
                              k553.add(h549);
                              k553.add(t550);
                              k553.add(p555);
                              k553.add(a0);
                              k553.add(a1);
                              k553.add(b1);
                              zf::S r552;
                              if (!rt.look(k553, r552)) {
                                const zf::Path hp563 = zf::Path::one(h549);
                                const zf::Path p564 = zf::Path::cat(p555, hp563);
                                zf::S s556;
                                zf::Key k589(958923071);
                                k589.add(-1273343799);
                                k589.add(t550);
                                k589.add(p564);
                                k589.add(a0);
                                k589.add(a1);
                                k589.add(b1);
                                if (!rt.look(k589, s556)) {
                                  zf::Acc acc560(st);
                                  for (zf::Arcs it557(st, t550); it557.next();) {
                                    rt.tick();
                                    const zf::Label h558 = it557.label;
                                    const zf::S t559 = it557.target;
                                    zf::Key k562(958923071);
                                    k562.add(1273343798);
                                    k562.add(h558);
                                    k562.add(t559);
                                    k562.add(p564);
                                    k562.add(a0);
                                    k562.add(a1);
                                    k562.add(b1);
                                    zf::S r561;
                                    if (!rt.look(k562, r561)) {
                                      const zf::Path hp572 = zf::Path::one(h558);
                                      const zf::Path p573 = zf::Path::cat(p564, hp572);
                                      zf::S s565;
                                      zf::Key k588(1343923275);
                                      k588.add(-35926230);
                                      k588.add(t559);
                                      k588.add(p573);
                                      k588.add(a0);
                                      k588.add(a1);
                                      k588.add(b1);
                                      if (!rt.look(k588, s565)) {
                                        zf::Acc acc569(st);
                                        for (zf::Arcs it566(st, t559); it566.next();) {
                                          rt.tick();
                                          const zf::Label h567 = it566.label;
                                          const zf::S t568 = it566.target;
                                          zf::Key k571(1343923275);
                                          k571.add(35926229);
                                          k571.add(h567);
                                          k571.add(t568);
                                          k571.add(p573);
                                          k571.add(a0);
                                          k571.add(a1);
                                          k571.add(b1);
                                          zf::S r570;
                                          if (!rt.look(k571, r570)) {
                                            const zf::Path hp581 = zf::Path::one(h567);
                                            const zf::Path p582 = zf::Path::cat(p573, hp581);
                                            zf::S s574;
                                            zf::Key k587(-117510639);
                                            k587.add(-1000369209);
                                            k587.add(t568);
                                            k587.add(p582);
                                            k587.add(a0);
                                            k587.add(a1);
                                            k587.add(b1);
                                            if (!rt.look(k587, s574)) {
                                              zf::Acc acc578(st);
                                              for (zf::Arcs it575(st, t568); it575.next();) {
                                                rt.tick();
                                                const zf::Label h576 = it575.label;
                                                const zf::S t577 = it575.target;
                                                zf::Key k580(-117510639);
                                                k580.add(1000369208);
                                                k580.add(h576);
                                                k580.add(t577);
                                                k580.add(p582);
                                                k580.add(a0);
                                                k580.add(a1);
                                                k580.add(b1);
                                                zf::S r579;
                                                if (!rt.look(k580, r579)) {
                                                const zf::Path hp583 = zf::Path::one(h576);
                                                const zf::Path p584 = zf::Path::cat(p582, hp583);
                                                const zf::Path p585 = zf::Path::cat(a0, p584);
                                                const zf::S s586 = r6(rt, p585, a1, t577, b1);
                                                  r579 = s586;
                                                  rt.keep(k580, r579);
                                                }
                                                acc578.add(r579);
                                              }
                                              s574 = acc578.done();
                                              rt.keep(k587, s574);
                                            }
                                            r570 = s574;
                                            rt.keep(k571, r570);
                                          }
                                          acc569.add(r570);
                                        }
                                        s565 = acc569.done();
                                        rt.keep(k588, s565);
                                      }
                                      r561 = s565;
                                      rt.keep(k562, r561);
                                    }
                                    acc560.add(r561);
                                  }
                                  s556 = acc560.done();
                                  rt.keep(k589, s556);
                                }
                                r552 = s556;
                                rt.keep(k553, r552);
                              }
                              acc551.add(r552);
                            }
                            s547 = acc551.done();
                            rt.keep(k590, s547);
                          }
                          r543 = s547;
                          rt.keep(k544, r543);
                        }
                        acc542.add(r543);
                      }
                      s538 = acc542.done();
                      rt.keep(k591, s538);
                    }
                    r534 = s538;
                    rt.keep(k535, r534);
                  }
                  acc533.add(r534);
                }
                s529 = acc533.done();
                rt.keep(k592, s529);
              }
              r526 = s529;
              rt.keep(k527, r526);
            }
            acc525.add(r526);
          }
          s521 = acc525.done();
          rt.keep(k593, s521);
        }
        r519 = s521;
        rt.keep(k520, r519);
      }
      acc518.add(r519);
    }
    s513 = acc518.done();
  }
  res446 = zf::mat(st, zf::uni(zf::base(s447), zf::base(s513)));
  rt.keep(k445, res446);
  return res446;
}
static zf::S r7(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k594(-8);
  k594.add(a0);
  k594.add(a1);
  k594.add(b0);
  zf::S res595;
  if (rt.look(k594, res595)) return res595;
  const zf::S s597 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p645 = zf::Path::cat(a0, K[2]);
  zf::S s596;
  {
    zf::Acc acc601(st);
    for (zf::Arcs it598(st, s597); it598.next();) {
      rt.tick();
      const zf::Label h599 = it598.label;
      const zf::S t600 = it598.target;
      zf::S s603;
      zf::Key k653(2125812387);
      k653.add(371712842);
      k653.add(t600);
      k653.add(p645);
      k653.add(a1);
      if (!rt.look(k653, s603)) {
        zf::Acc acc607(st);
        for (zf::Arcs it604(st, t600); it604.next();) {
          rt.tick();
          const zf::Label h605 = it604.label;
          const zf::S t606 = it604.target;
          zf::S s609;
          zf::Key k652(-1518460180);
          k652.add(1377548168);
          k652.add(t606);
          k652.add(p645);
          k652.add(a1);
          if (!rt.look(k652, s609)) {
            zf::Acc acc613(st);
            for (zf::Arcs it610(st, t606); it610.next();) {
              rt.tick();
              const zf::Label h611 = it610.label;
              const zf::S t612 = it610.target;
              zf::S s615;
              zf::Key k651(1150527646);
              k651.add(-1354552796);
              k651.add(t612);
              k651.add(p645);
              k651.add(a1);
              if (!rt.look(k651, s615)) {
                zf::Acc acc619(st);
                for (zf::Arcs it616(st, t612); it616.next();) {
                  rt.tick();
                  const zf::Label h617 = it616.label;
                  const zf::S t618 = it616.target;
                  zf::S s621;
                  zf::Key k650(-1585357438);
                  k650.add(2105964478);
                  k650.add(t618);
                  k650.add(p645);
                  k650.add(a1);
                  if (!rt.look(k650, s621)) {
                    zf::Acc acc625(st);
                    for (zf::Arcs it622(st, t618); it622.next();) {
                      rt.tick();
                      const zf::Label h623 = it622.label;
                      const zf::S t624 = it622.target;
                      zf::S s627;
                      zf::Key k649(2016187588);
                      k649.add(98790262);
                      k649.add(t624);
                      k649.add(p645);
                      k649.add(a1);
                      if (!rt.look(k649, s627)) {
                        zf::Acc acc631(st);
                        for (zf::Arcs it628(st, t624); it628.next();) {
                          rt.tick();
                          const zf::Label h629 = it628.label;
                          const zf::S t630 = it628.target;
                          zf::S s633;
                          zf::Key k648(1635758084);
                          k648.add(1781124844);
                          k648.add(t630);
                          k648.add(p645);
                          k648.add(a1);
                          if (!rt.look(k648, s633)) {
                            zf::Acc acc637(st);
                            for (zf::Arcs it634(st, t630); it634.next();) {
                              rt.tick();
                              const zf::Label h635 = it634.label;
                              const zf::S t636 = it634.target;
                              zf::S s639;
                              zf::Key k647(1275928613);
                              k647.add(151599680);
                              k647.add(t636);
                              k647.add(p645);
                              k647.add(a1);
                              if (!rt.look(k647, s639)) {
                                zf::Acc acc643(st);
                                for (zf::Arcs it640(st, t636); it640.next();) {
                                  rt.tick();
                                  const zf::Label h641 = it640.label;
                                  const zf::S t642 = it640.target;
                                  const zf::S s646 = r10(rt, p645, a1, t642);
                                  const zf::S r644 = s646;
                                  acc643.add(r644);
                                }
                                s639 = acc643.done();
                                rt.keep(k647, s639);
                              }
                              const zf::S r638 = s639;
                              acc637.add(r638);
                            }
                            s633 = acc637.done();
                            rt.keep(k648, s633);
                          }
                          const zf::S r632 = s633;
                          acc631.add(r632);
                        }
                        s627 = acc631.done();
                        rt.keep(k649, s627);
                      }
                      const zf::S r626 = s627;
                      acc625.add(r626);
                    }
                    s621 = acc625.done();
                    rt.keep(k650, s621);
                  }
                  const zf::S r620 = s621;
                  acc619.add(r620);
                }
                s615 = acc619.done();
                rt.keep(k651, s615);
              }
              const zf::S r614 = s615;
              acc613.add(r614);
            }
            s609 = acc613.done();
            rt.keep(k652, s609);
          }
          const zf::S r608 = s609;
          acc607.add(r608);
        }
        s603 = acc607.done();
        rt.keep(k653, s603);
      }
      const zf::S r602 = s603;
      acc601.add(r602);
    }
    s596 = acc601.done();
  }
  const zf::S s655 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s654;
  {
    zf::Acc acc659(st);
    for (zf::Arcs it656(st, s655); it656.next();) {
      rt.tick();
      const zf::Label h657 = it656.label;
      const zf::S t658 = it656.target;
      const zf::Path hp703 = zf::Path::one(h657);
      zf::S s661;
      zf::Key k726(873872203);
      k726.add(-516905314);
      k726.add(t658);
      k726.add(hp703);
      k726.add(a0);
      k726.add(a1);
      if (!rt.look(k726, s661)) {
        zf::Acc acc665(st);
        for (zf::Arcs it662(st, t658); it662.next();) {
          rt.tick();
          const zf::Label h663 = it662.label;
          const zf::S t664 = it662.target;
          const zf::Path hp704 = zf::Path::one(h663);
          const zf::Path p705 = zf::Path::cat(hp703, hp704);
          zf::S s667;
          zf::Key k725(321416377);
          k725.add(-2013731090);
          k725.add(t664);
          k725.add(p705);
          k725.add(a0);
          k725.add(a1);
          if (!rt.look(k725, s667)) {
            zf::Acc acc671(st);
            for (zf::Arcs it668(st, t664); it668.next();) {
              rt.tick();
              const zf::Label h669 = it668.label;
              const zf::S t670 = it668.target;
              const zf::Path hp706 = zf::Path::one(h669);
              const zf::Path p707 = zf::Path::cat(p705, hp706);
              zf::S s673;
              zf::Key k724(-960508020);
              k724.add(-881315362);
              k724.add(t670);
              k724.add(p707);
              k724.add(a0);
              k724.add(a1);
              if (!rt.look(k724, s673)) {
                zf::Acc acc677(st);
                for (zf::Arcs it674(st, t670); it674.next();) {
                  rt.tick();
                  const zf::Label h675 = it674.label;
                  const zf::S t676 = it674.target;
                  const zf::Path hp708 = zf::Path::one(h675);
                  const zf::Path p709 = zf::Path::cat(p707, hp708);
                  zf::S s679;
                  zf::Key k723(-1823533387);
                  k723.add(-901523213);
                  k723.add(t676);
                  k723.add(p709);
                  k723.add(a0);
                  k723.add(a1);
                  if (!rt.look(k723, s679)) {
                    zf::Acc acc683(st);
                    for (zf::Arcs it680(st, t676); it680.next();) {
                      rt.tick();
                      const zf::Label h681 = it680.label;
                      const zf::S t682 = it680.target;
                      const zf::Path hp710 = zf::Path::one(h681);
                      const zf::Path p711 = zf::Path::cat(p709, hp710);
                      zf::S s685;
                      zf::Key k722(-210228213);
                      k722.add(1727103818);
                      k722.add(t682);
                      k722.add(p711);
                      k722.add(a0);
                      k722.add(a1);
                      if (!rt.look(k722, s685)) {
                        zf::Acc acc689(st);
                        for (zf::Arcs it686(st, t682); it686.next();) {
                          rt.tick();
                          const zf::Label h687 = it686.label;
                          const zf::S t688 = it686.target;
                          const zf::Path hp712 = zf::Path::one(h687);
                          const zf::Path p713 = zf::Path::cat(p711, hp712);
                          zf::S s691;
                          zf::Key k721(1041881397);
                          k721.add(-338012355);
                          k721.add(t688);
                          k721.add(p713);
                          k721.add(a0);
                          k721.add(a1);
                          if (!rt.look(k721, s691)) {
                            zf::Acc acc695(st);
                            for (zf::Arcs it692(st, t688); it692.next();) {
                              rt.tick();
                              const zf::Label h693 = it692.label;
                              const zf::S t694 = it692.target;
                              const zf::Path hp714 = zf::Path::one(h693);
                              const zf::Path p715 = zf::Path::cat(p713, hp714);
                              zf::S s697;
                              zf::Key k720(-1556319533);
                              k720.add(1255549472);
                              k720.add(t694);
                              k720.add(p715);
                              k720.add(a0);
                              k720.add(a1);
                              if (!rt.look(k720, s697)) {
                                zf::Acc acc701(st);
                                for (zf::Arcs it698(st, t694); it698.next();) {
                                  rt.tick();
                                  const zf::Label h699 = it698.label;
                                  const zf::S t700 = it698.target;
                                  const zf::Path hp716 = zf::Path::one(h699);
                                  const zf::Path p717 = zf::Path::cat(p715, hp716);
                                  const zf::Path p718 = zf::Path::cat(a0, p717);
                                  const zf::S s719 = r7(rt, p718, a1, t700);
                                  const zf::S r702 = s719;
                                  acc701.add(r702);
                                }
                                s697 = acc701.done();
                                rt.keep(k720, s697);
                              }
                              const zf::S r696 = s697;
                              acc695.add(r696);
                            }
                            s691 = acc695.done();
                            rt.keep(k721, s691);
                          }
                          const zf::S r690 = s691;
                          acc689.add(r690);
                        }
                        s685 = acc689.done();
                        rt.keep(k722, s685);
                      }
                      const zf::S r684 = s685;
                      acc683.add(r684);
                    }
                    s679 = acc683.done();
                    rt.keep(k723, s679);
                  }
                  const zf::S r678 = s679;
                  acc677.add(r678);
                }
                s673 = acc677.done();
                rt.keep(k724, s673);
              }
              const zf::S r672 = s673;
              acc671.add(r672);
            }
            s667 = acc671.done();
            rt.keep(k725, s667);
          }
          const zf::S r666 = s667;
          acc665.add(r666);
        }
        s661 = acc665.done();
        rt.keep(k726, s661);
      }
      const zf::S r660 = s661;
      acc659.add(r660);
    }
    s654 = acc659.done();
  }
  res595 = zf::mat(st, zf::uni(zf::base(s596), zf::base(s654)));
  rt.keep(k594, res595);
  return res595;
}
static zf::S r8(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k727(-9);
  k727.add(a0);
  k727.add(a1);
  k727.add(b0);
  k727.add(b1);
  zf::S res728;
  if (rt.look(k727, res728)) return res728;
  const zf::S s730 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p737 = zf::Path::cat(a0, K[2]);
  zf::S s729;
  {
    zf::Acc acc734(st);
    for (zf::Arcs it731(st, s730); it731.next();) {
      rt.tick();
      const zf::Label h732 = it731.label;
      const zf::S t733 = it731.target;
      zf::Key k736(2015216917);
      k736.add(698266069);
      k736.add(h732);
      k736.add(t733);
      k736.add(p737);
      k736.add(a1);
      k736.add(b1);
      zf::S r735;
      if (!rt.look(k736, r735)) {
        zf::S s738;
        zf::Key k794(-733248700);
        k794.add(-779744544);
        k794.add(t733);
        k794.add(p737);
        k794.add(a1);
        k794.add(b1);
        if (!rt.look(k794, s738)) {
          zf::Acc acc742(st);
          for (zf::Arcs it739(st, t733); it739.next();) {
            rt.tick();
            const zf::Label h740 = it739.label;
            const zf::S t741 = it739.target;
            zf::Key k744(-733248700);
            k744.add(779744543);
            k744.add(h740);
            k744.add(t741);
            k744.add(p737);
            k744.add(a1);
            k744.add(b1);
            zf::S r743;
            if (!rt.look(k744, r743)) {
              zf::S s745;
              zf::Key k793(-297229675);
              k793.add(1471163263);
              k793.add(t741);
              k793.add(p737);
              k793.add(a1);
              k793.add(b1);
              if (!rt.look(k793, s745)) {
                zf::Acc acc749(st);
                for (zf::Arcs it746(st, t741); it746.next();) {
                  rt.tick();
                  const zf::Label h747 = it746.label;
                  const zf::S t748 = it746.target;
                  zf::Key k751(-297229675);
                  k751.add(-1471163264);
                  k751.add(h747);
                  k751.add(t748);
                  k751.add(p737);
                  k751.add(a1);
                  k751.add(b1);
                  zf::S r750;
                  if (!rt.look(k751, r750)) {
                    zf::S s752;
                    zf::Key k792(-1332518000);
                    k792.add(2074545764);
                    k792.add(t748);
                    k792.add(p737);
                    k792.add(a1);
                    k792.add(b1);
                    if (!rt.look(k792, s752)) {
                      zf::Acc acc756(st);
                      for (zf::Arcs it753(st, t748); it753.next();) {
                        rt.tick();
                        const zf::Label h754 = it753.label;
                        const zf::S t755 = it753.target;
                        zf::Key k758(-1332518000);
                        k758.add(-2074545765);
                        k758.add(h754);
                        k758.add(t755);
                        k758.add(p737);
                        k758.add(a1);
                        k758.add(b1);
                        zf::S r757;
                        if (!rt.look(k758, r757)) {
                          zf::S s759;
                          zf::Key k791(-299096418);
                          k791.add(-2126091921);
                          k791.add(t755);
                          k791.add(p737);
                          k791.add(a1);
                          k791.add(b1);
                          if (!rt.look(k791, s759)) {
                            zf::Acc acc763(st);
                            for (zf::Arcs it760(st, t755); it760.next();) {
                              rt.tick();
                              const zf::Label h761 = it760.label;
                              const zf::S t762 = it760.target;
                              zf::Key k765(-299096418);
                              k765.add(2126091920);
                              k765.add(h761);
                              k765.add(t762);
                              k765.add(p737);
                              k765.add(a1);
                              k765.add(b1);
                              zf::S r764;
                              if (!rt.look(k765, r764)) {
                                zf::S s766;
                                zf::Key k790(1243024114);
                                k790.add(-1605866961);
                                k790.add(t762);
                                k790.add(p737);
                                k790.add(a1);
                                k790.add(b1);
                                if (!rt.look(k790, s766)) {
                                  zf::Acc acc770(st);
                                  for (zf::Arcs it767(st, t762); it767.next();) {
                                    rt.tick();
                                    const zf::Label h768 = it767.label;
                                    const zf::S t769 = it767.target;
                                    zf::Key k772(1243024114);
                                    k772.add(1605866960);
                                    k772.add(h768);
                                    k772.add(t769);
                                    k772.add(p737);
                                    k772.add(a1);
                                    k772.add(b1);
                                    zf::S r771;
                                    if (!rt.look(k772, r771)) {
                                      zf::S s773;
                                      zf::Key k789(993892332);
                                      k789.add(1909800797);
                                      k789.add(t769);
                                      k789.add(p737);
                                      k789.add(a1);
                                      k789.add(b1);
                                      if (!rt.look(k789, s773)) {
                                        zf::Acc acc777(st);
                                        for (zf::Arcs it774(st, t769); it774.next();) {
                                          rt.tick();
                                          const zf::Label h775 = it774.label;
                                          const zf::S t776 = it774.target;
                                          zf::Key k779(993892332);
                                          k779.add(-1909800798);
                                          k779.add(h775);
                                          k779.add(t776);
                                          k779.add(p737);
                                          k779.add(a1);
                                          k779.add(b1);
                                          zf::S r778;
                                          if (!rt.look(k779, r778)) {
                                            zf::S s780;
                                            zf::Key k788(-36155310);
                                            k788.add(-357825511);
                                            k788.add(t776);
                                            k788.add(p737);
                                            k788.add(a1);
                                            k788.add(b1);
                                            if (!rt.look(k788, s780)) {
                                              zf::Acc acc784(st);
                                              for (zf::Arcs it781(st, t776); it781.next();) {
                                                rt.tick();
                                                const zf::Label h782 = it781.label;
                                                const zf::S t783 = it781.target;
                                                zf::Key k786(-36155310);
                                                k786.add(357825510);
                                                k786.add(h782);
                                                k786.add(t783);
                                                k786.add(p737);
                                                k786.add(a1);
                                                k786.add(b1);
                                                zf::S r785;
                                                if (!rt.look(k786, r785)) {
                                                const zf::S s787 = r11(rt, p737, a1, t783, b1);
                                                  r785 = s787;
                                                  rt.keep(k786, r785);
                                                }
                                                acc784.add(r785);
                                              }
                                              s780 = acc784.done();
                                              rt.keep(k788, s780);
                                            }
                                            r778 = s780;
                                            rt.keep(k779, r778);
                                          }
                                          acc777.add(r778);
                                        }
                                        s773 = acc777.done();
                                        rt.keep(k789, s773);
                                      }
                                      r771 = s773;
                                      rt.keep(k772, r771);
                                    }
                                    acc770.add(r771);
                                  }
                                  s766 = acc770.done();
                                  rt.keep(k790, s766);
                                }
                                r764 = s766;
                                rt.keep(k765, r764);
                              }
                              acc763.add(r764);
                            }
                            s759 = acc763.done();
                            rt.keep(k791, s759);
                          }
                          r757 = s759;
                          rt.keep(k758, r757);
                        }
                        acc756.add(r757);
                      }
                      s752 = acc756.done();
                      rt.keep(k792, s752);
                    }
                    r750 = s752;
                    rt.keep(k751, r750);
                  }
                  acc749.add(r750);
                }
                s745 = acc749.done();
                rt.keep(k793, s745);
              }
              r743 = s745;
              rt.keep(k744, r743);
            }
            acc742.add(r743);
          }
          s738 = acc742.done();
          rt.keep(k794, s738);
        }
        r735 = s738;
        rt.keep(k736, r735);
      }
      acc734.add(r735);
    }
    s729 = acc734.done();
  }
  const zf::S s796 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s795;
  {
    zf::Acc acc800(st);
    for (zf::Arcs it797(st, s796); it797.next();) {
      rt.tick();
      const zf::Label h798 = it797.label;
      const zf::S t799 = it797.target;
      zf::Key k802(1654812558);
      k802.add(-1515662211);
      k802.add(h798);
      k802.add(t799);
      k802.add(a0);
      k802.add(a1);
      k802.add(b1);
      zf::S r801;
      if (!rt.look(k802, r801)) {
        const zf::Path hp810 = zf::Path::one(h798);
        zf::S s803;
        zf::Key k875(-1003525537);
        k875.add(648455330);
        k875.add(t799);
        k875.add(hp810);
        k875.add(a0);
        k875.add(a1);
        k875.add(b1);
        if (!rt.look(k875, s803)) {
          zf::Acc acc807(st);
          for (zf::Arcs it804(st, t799); it804.next();) {
            rt.tick();
            const zf::Label h805 = it804.label;
            const zf::S t806 = it804.target;
            zf::Key k809(-1003525537);
            k809.add(-648455331);
            k809.add(h805);
            k809.add(t806);
            k809.add(hp810);
            k809.add(a0);
            k809.add(a1);
            k809.add(b1);
            zf::S r808;
            if (!rt.look(k809, r808)) {
              const zf::Path hp818 = zf::Path::one(h805);
              const zf::Path p819 = zf::Path::cat(hp810, hp818);
              zf::S s811;
              zf::Key k874(9607017);
              k874.add(1710259424);
              k874.add(t806);
              k874.add(p819);
              k874.add(a0);
              k874.add(a1);
              k874.add(b1);
              if (!rt.look(k874, s811)) {
                zf::Acc acc815(st);
                for (zf::Arcs it812(st, t806); it812.next();) {
                  rt.tick();
                  const zf::Label h813 = it812.label;
                  const zf::S t814 = it812.target;
                  zf::Key k817(9607017);
                  k817.add(-1710259425);
                  k817.add(h813);
                  k817.add(t814);
                  k817.add(p819);
                  k817.add(a0);
                  k817.add(a1);
                  k817.add(b1);
                  zf::S r816;
                  if (!rt.look(k817, r816)) {
                    const zf::Path hp827 = zf::Path::one(h813);
                    const zf::Path p828 = zf::Path::cat(p819, hp827);
                    zf::S s820;
                    zf::Key k873(-169154410);
                    k873.add(-874135112);
                    k873.add(t814);
                    k873.add(p828);
                    k873.add(a0);
                    k873.add(a1);
                    k873.add(b1);
                    if (!rt.look(k873, s820)) {
                      zf::Acc acc824(st);
                      for (zf::Arcs it821(st, t814); it821.next();) {
                        rt.tick();
                        const zf::Label h822 = it821.label;
                        const zf::S t823 = it821.target;
                        zf::Key k826(-169154410);
                        k826.add(874135111);
                        k826.add(h822);
                        k826.add(t823);
                        k826.add(p828);
                        k826.add(a0);
                        k826.add(a1);
                        k826.add(b1);
                        zf::S r825;
                        if (!rt.look(k826, r825)) {
                          const zf::Path hp836 = zf::Path::one(h822);
                          const zf::Path p837 = zf::Path::cat(p828, hp836);
                          zf::S s829;
                          zf::Key k872(-1260304655);
                          k872.add(380058398);
                          k872.add(t823);
                          k872.add(p837);
                          k872.add(a0);
                          k872.add(a1);
                          k872.add(b1);
                          if (!rt.look(k872, s829)) {
                            zf::Acc acc833(st);
                            for (zf::Arcs it830(st, t823); it830.next();) {
                              rt.tick();
                              const zf::Label h831 = it830.label;
                              const zf::S t832 = it830.target;
                              zf::Key k835(-1260304655);
                              k835.add(-380058399);
                              k835.add(h831);
                              k835.add(t832);
                              k835.add(p837);
                              k835.add(a0);
                              k835.add(a1);
                              k835.add(b1);
                              zf::S r834;
                              if (!rt.look(k835, r834)) {
                                const zf::Path hp845 = zf::Path::one(h831);
                                const zf::Path p846 = zf::Path::cat(p837, hp845);
                                zf::S s838;
                                zf::Key k871(-76176544);
                                k871.add(1535357226);
                                k871.add(t832);
                                k871.add(p846);
                                k871.add(a0);
                                k871.add(a1);
                                k871.add(b1);
                                if (!rt.look(k871, s838)) {
                                  zf::Acc acc842(st);
                                  for (zf::Arcs it839(st, t832); it839.next();) {
                                    rt.tick();
                                    const zf::Label h840 = it839.label;
                                    const zf::S t841 = it839.target;
                                    zf::Key k844(-76176544);
                                    k844.add(-1535357227);
                                    k844.add(h840);
                                    k844.add(t841);
                                    k844.add(p846);
                                    k844.add(a0);
                                    k844.add(a1);
                                    k844.add(b1);
                                    zf::S r843;
                                    if (!rt.look(k844, r843)) {
                                      const zf::Path hp854 = zf::Path::one(h840);
                                      const zf::Path p855 = zf::Path::cat(p846, hp854);
                                      zf::S s847;
                                      zf::Key k870(-692502454);
                                      k870.add(1329927836);
                                      k870.add(t841);
                                      k870.add(p855);
                                      k870.add(a0);
                                      k870.add(a1);
                                      k870.add(b1);
                                      if (!rt.look(k870, s847)) {
                                        zf::Acc acc851(st);
                                        for (zf::Arcs it848(st, t841); it848.next();) {
                                          rt.tick();
                                          const zf::Label h849 = it848.label;
                                          const zf::S t850 = it848.target;
                                          zf::Key k853(-692502454);
                                          k853.add(-1329927837);
                                          k853.add(h849);
                                          k853.add(t850);
                                          k853.add(p855);
                                          k853.add(a0);
                                          k853.add(a1);
                                          k853.add(b1);
                                          zf::S r852;
                                          if (!rt.look(k853, r852)) {
                                            const zf::Path hp863 = zf::Path::one(h849);
                                            const zf::Path p864 = zf::Path::cat(p855, hp863);
                                            zf::S s856;
                                            zf::Key k869(-485703811);
                                            k869.add(285204508);
                                            k869.add(t850);
                                            k869.add(p864);
                                            k869.add(a0);
                                            k869.add(a1);
                                            k869.add(b1);
                                            if (!rt.look(k869, s856)) {
                                              zf::Acc acc860(st);
                                              for (zf::Arcs it857(st, t850); it857.next();) {
                                                rt.tick();
                                                const zf::Label h858 = it857.label;
                                                const zf::S t859 = it857.target;
                                                zf::Key k862(-485703811);
                                                k862.add(-285204509);
                                                k862.add(h858);
                                                k862.add(t859);
                                                k862.add(p864);
                                                k862.add(a0);
                                                k862.add(a1);
                                                k862.add(b1);
                                                zf::S r861;
                                                if (!rt.look(k862, r861)) {
                                                const zf::Path hp865 = zf::Path::one(h858);
                                                const zf::Path p866 = zf::Path::cat(p864, hp865);
                                                const zf::Path p867 = zf::Path::cat(a0, p866);
                                                const zf::S s868 = r8(rt, p867, a1, t859, b1);
                                                  r861 = s868;
                                                  rt.keep(k862, r861);
                                                }
                                                acc860.add(r861);
                                              }
                                              s856 = acc860.done();
                                              rt.keep(k869, s856);
                                            }
                                            r852 = s856;
                                            rt.keep(k853, r852);
                                          }
                                          acc851.add(r852);
                                        }
                                        s847 = acc851.done();
                                        rt.keep(k870, s847);
                                      }
                                      r843 = s847;
                                      rt.keep(k844, r843);
                                    }
                                    acc842.add(r843);
                                  }
                                  s838 = acc842.done();
                                  rt.keep(k871, s838);
                                }
                                r834 = s838;
                                rt.keep(k835, r834);
                              }
                              acc833.add(r834);
                            }
                            s829 = acc833.done();
                            rt.keep(k872, s829);
                          }
                          r825 = s829;
                          rt.keep(k826, r825);
                        }
                        acc824.add(r825);
                      }
                      s820 = acc824.done();
                      rt.keep(k873, s820);
                    }
                    r816 = s820;
                    rt.keep(k817, r816);
                  }
                  acc815.add(r816);
                }
                s811 = acc815.done();
                rt.keep(k874, s811);
              }
              r808 = s811;
              rt.keep(k809, r808);
            }
            acc807.add(r808);
          }
          s803 = acc807.done();
          rt.keep(k875, s803);
        }
        r801 = s803;
        rt.keep(k802, r801);
      }
      acc800.add(r801);
    }
    s795 = acc800.done();
  }
  res728 = zf::mat(st, zf::uni(zf::base(s729), zf::base(s795)));
  rt.keep(k727, res728);
  return res728;
}
static zf::S r9(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k876(-10);
  k876.add(a0);
  k876.add(a1);
  k876.add(b0);
  k876.add(b1);
  zf::S res877;
  if (rt.look(k876, res877)) return res877;
  const zf::S s878 = r12(rt, a1, a0);
  const zf::S s879 = st.unwrap(b1, K[1]);
  const zf::S s880 = zf::mat(st, zf::inter(zf::base(s878), zf::base(s879)));
  const zf::S s881 = st.range(s880, 2, 3);
  const zf::S s882 = r13(rt, a1, a0, s881);
  const zf::S s883 = st.range(s880, 3, 4);
  const zf::S s884 = r13(rt, a1, a0, s883);
  res877 = zf::mat(st, zf::sub(zf::base(s882), zf::base(s884)));
  rt.keep(k876, res877);
  return res877;
}
static zf::S r10(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k885(-11);
  k885.add(a0);
  k885.add(a1);
  k885.add(b0);
  zf::S res886;
  if (rt.look(k885, res886)) return res886;
  const zf::S s887 = r12(rt, a1, a0);
  res886 = s887;
  rt.keep(k885, res886);
  return res886;
}
static zf::S r11(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0, zf::S b1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k888(-12);
  k888.add(a0);
  k888.add(a1);
  k888.add(b0);
  k888.add(b1);
  zf::S res889;
  if (rt.look(k888, res889)) return res889;
  const zf::S s890 = r12(rt, a1, a0);
  const zf::S s891 = st.unwrap(b1, K[1]);
  const zf::S s892 = zf::mat(st, zf::inter(zf::base(s890), zf::base(s891)));
  const zf::S s893 = st.range(s892, 3, 4);
  const zf::S s894 = r13(rt, a1, a0, s893);
  const zf::S s895 = st.range(s892, 4, 5);
  const zf::S s896 = r13(rt, a1, a0, s895);
  res889 = zf::mat(st, zf::sub(zf::base(s894), zf::base(s896)));
  rt.keep(k888, res889);
  return res889;
}
static zf::S r12(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k897(-13);
  k897.add(a0);
  k897.add(a1);
  zf::S res898;
  if (rt.look(k897, res898)) return res898;
  const zf::S s899 = st.unwrap(L[1], a0);
  const zf::S s900 = st.unwrap(L[1], a1);
  const zf::S s901 = st.unwrap(L[2], a1);
  const zf::S s902 = st.unwrap(L[3], a1);
  const zf::S s903 = st.unwrap(L[2], a0);
  const zf::S s904 = st.unwrap(L[3], a0);
  res898 = zf::mat(st, zf::sub(zf::union_of({zf::mat(st, zf::cat(zf::base(s899), s900)), zf::mat(st, zf::cat(zf::base(s899), s901)), zf::mat(st, zf::cat(zf::base(s899), s902)), zf::mat(st, zf::cat(zf::base(s903), s900)), zf::mat(st, zf::cat(zf::base(s903), s901)), zf::mat(st, zf::cat(zf::base(s903), s902)), zf::mat(st, zf::cat(zf::base(s904), s900)), zf::mat(st, zf::cat(zf::base(s904), s901)), zf::mat(st, zf::cat(zf::base(s904), s902))}), zf::wrap(zf::single(st, a1), a0)));
  rt.keep(k897, res898);
  return res898;
}
static zf::S r13(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, zf::S b0) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k905(-14);
  k905.add(a0);
  k905.add(a1);
  k905.add(b0);
  zf::S res906;
  if (rt.look(k905, res906)) return res906;
  const zf::S s908 = zf::mat(st, zf::res(st, zf::base(b0), zf::single(st, K[2])));
  const zf::Path p915 = zf::Path::cat(a0, a1);
  zf::S s907;
  {
    zf::Acc acc912(st);
    for (zf::Arcs it909(st, s908); it909.next();) {
      rt.tick();
      const zf::Label h910 = it909.label;
      const zf::S t911 = it909.target;
      zf::Key k914(-1037964492);
      k914.add(-1091817550);
      k914.add(h910);
      k914.add(t911);
      k914.add(p915);
      zf::S r913;
      if (!rt.look(k914, r913)) {
        zf::S s916;
        zf::Key k971(-64208079);
        k971.add(-905581177);
        k971.add(t911);
        k971.add(p915);
        if (!rt.look(k971, s916)) {
          zf::Acc acc920(st);
          for (zf::Arcs it917(st, t911); it917.next();) {
            rt.tick();
            const zf::Label h918 = it917.label;
            const zf::S t919 = it917.target;
            zf::Key k922(-64208079);
            k922.add(905581176);
            k922.add(h918);
            k922.add(t919);
            k922.add(p915);
            zf::S r921;
            if (!rt.look(k922, r921)) {
              zf::S s923;
              zf::Key k970(781209930);
              k970.add(586971627);
              k970.add(t919);
              k970.add(p915);
              if (!rt.look(k970, s923)) {
                zf::Acc acc927(st);
                for (zf::Arcs it924(st, t919); it924.next();) {
                  rt.tick();
                  const zf::Label h925 = it924.label;
                  const zf::S t926 = it924.target;
                  zf::Key k929(781209930);
                  k929.add(-586971628);
                  k929.add(h925);
                  k929.add(t926);
                  k929.add(p915);
                  zf::S r928;
                  if (!rt.look(k929, r928)) {
                    zf::S s930;
                    zf::Key k969(1984606441);
                    k969.add(-1007829987);
                    k969.add(t926);
                    k969.add(p915);
                    if (!rt.look(k969, s930)) {
                      zf::Acc acc934(st);
                      for (zf::Arcs it931(st, t926); it931.next();) {
                        rt.tick();
                        const zf::Label h932 = it931.label;
                        const zf::S t933 = it931.target;
                        zf::Key k936(1984606441);
                        k936.add(1007829986);
                        k936.add(h932);
                        k936.add(t933);
                        k936.add(p915);
                        zf::S r935;
                        if (!rt.look(k936, r935)) {
                          zf::S s937;
                          zf::Key k968(542815326);
                          k968.add(-292532163);
                          k968.add(t933);
                          k968.add(p915);
                          if (!rt.look(k968, s937)) {
                            zf::Acc acc941(st);
                            for (zf::Arcs it938(st, t933); it938.next();) {
                              rt.tick();
                              const zf::Label h939 = it938.label;
                              const zf::S t940 = it938.target;
                              zf::Key k943(542815326);
                              k943.add(292532162);
                              k943.add(h939);
                              k943.add(t940);
                              k943.add(p915);
                              zf::S r942;
                              if (!rt.look(k943, r942)) {
                                zf::S s944;
                                zf::Key k967(-1075542353);
                                k967.add(193826027);
                                k967.add(t940);
                                k967.add(p915);
                                if (!rt.look(k967, s944)) {
                                  zf::Acc acc948(st);
                                  for (zf::Arcs it945(st, t940); it945.next();) {
                                    rt.tick();
                                    const zf::Label h946 = it945.label;
                                    const zf::S t947 = it945.target;
                                    zf::Key k950(-1075542353);
                                    k950.add(-193826028);
                                    k950.add(h946);
                                    k950.add(t947);
                                    k950.add(p915);
                                    zf::S r949;
                                    if (!rt.look(k950, r949)) {
                                      zf::S s951;
                                      zf::Key k966(592726909);
                                      k966.add(1154175815);
                                      k966.add(t947);
                                      k966.add(p915);
                                      if (!rt.look(k966, s951)) {
                                        zf::Acc acc955(st);
                                        for (zf::Arcs it952(st, t947); it952.next();) {
                                          rt.tick();
                                          const zf::Label h953 = it952.label;
                                          const zf::S t954 = it952.target;
                                          zf::Key k957(592726909);
                                          k957.add(-1154175816);
                                          k957.add(h953);
                                          k957.add(t954);
                                          k957.add(p915);
                                          zf::S r956;
                                          if (!rt.look(k957, r956)) {
                                            zf::S s958;
                                            zf::Key k965(-970489908);
                                            k965.add(572931825);
                                            k965.add(t954);
                                            k965.add(p915);
                                            if (!rt.look(k965, s958)) {
                                              zf::Acc acc962(st);
                                              for (zf::Arcs it959(st, t954); it959.next();) {
                                                rt.tick();
                                                const zf::Label h960 = it959.label;
                                                const zf::S t961 = it959.target;
                                                zf::Key k964(-970489908);
                                                k964.add(-572931826);
                                                k964.add(h960);
                                                k964.add(t961);
                                                k964.add(p915);
                                                zf::S r963;
                                                if (!rt.look(k964, r963)) {
                                                  r963 = zf::mat(st, zf::single(st, p915));
                                                  rt.keep(k964, r963);
                                                }
                                                acc962.add(r963);
                                              }
                                              s958 = acc962.done();
                                              rt.keep(k965, s958);
                                            }
                                            r956 = s958;
                                            rt.keep(k957, r956);
                                          }
                                          acc955.add(r956);
                                        }
                                        s951 = acc955.done();
                                        rt.keep(k966, s951);
                                      }
                                      r949 = s951;
                                      rt.keep(k950, r949);
                                    }
                                    acc948.add(r949);
                                  }
                                  s944 = acc948.done();
                                  rt.keep(k967, s944);
                                }
                                r942 = s944;
                                rt.keep(k943, r942);
                              }
                              acc941.add(r942);
                            }
                            s937 = acc941.done();
                            rt.keep(k968, s937);
                          }
                          r935 = s937;
                          rt.keep(k936, r935);
                        }
                        acc934.add(r935);
                      }
                      s930 = acc934.done();
                      rt.keep(k969, s930);
                    }
                    r928 = s930;
                    rt.keep(k929, r928);
                  }
                  acc927.add(r928);
                }
                s923 = acc927.done();
                rt.keep(k970, s923);
              }
              r921 = s923;
              rt.keep(k922, r921);
            }
            acc920.add(r921);
          }
          s916 = acc920.done();
          rt.keep(k971, s916);
        }
        r913 = s916;
        rt.keep(k914, r913);
      }
      acc912.add(r913);
    }
    s907 = acc912.done();
  }
  const zf::S s973 = zf::mat(st, zf::raf(st, zf::base(b0), zf::base(L[0])));
  zf::S s972;
  {
    zf::Acc acc977(st);
    for (zf::Arcs it974(st, s973); it974.next();) {
      rt.tick();
      const zf::Label h975 = it974.label;
      const zf::S t976 = it974.target;
      zf::Key k979(-1163713023);
      k979.add(-13418067);
      k979.add(h975);
      k979.add(t976);
      k979.add(a0);
      k979.add(a1);
      zf::S r978;
      if (!rt.look(k979, r978)) {
        zf::S s980;
        zf::Key k1036(-1269817882);
        k1036.add(-715748595);
        k1036.add(t976);
        k1036.add(a0);
        k1036.add(a1);
        if (!rt.look(k1036, s980)) {
          zf::Acc acc984(st);
          for (zf::Arcs it981(st, t976); it981.next();) {
            rt.tick();
            const zf::Label h982 = it981.label;
            const zf::S t983 = it981.target;
            zf::Key k986(-1269817882);
            k986.add(715748594);
            k986.add(h982);
            k986.add(t983);
            k986.add(a0);
            k986.add(a1);
            zf::S r985;
            if (!rt.look(k986, r985)) {
              zf::S s987;
              zf::Key k1035(-44137300);
              k1035.add(1730779238);
              k1035.add(t983);
              k1035.add(a0);
              k1035.add(a1);
              if (!rt.look(k1035, s987)) {
                zf::Acc acc991(st);
                for (zf::Arcs it988(st, t983); it988.next();) {
                  rt.tick();
                  const zf::Label h989 = it988.label;
                  const zf::S t990 = it988.target;
                  zf::Key k993(-44137300);
                  k993.add(-1730779239);
                  k993.add(h989);
                  k993.add(t990);
                  k993.add(a0);
                  k993.add(a1);
                  zf::S r992;
                  if (!rt.look(k993, r992)) {
                    zf::S s994;
                    zf::Key k1034(1898849947);
                    k1034.add(823176645);
                    k1034.add(t990);
                    k1034.add(a0);
                    k1034.add(a1);
                    if (!rt.look(k1034, s994)) {
                      zf::Acc acc998(st);
                      for (zf::Arcs it995(st, t990); it995.next();) {
                        rt.tick();
                        const zf::Label h996 = it995.label;
                        const zf::S t997 = it995.target;
                        zf::Key k1000(1898849947);
                        k1000.add(-823176646);
                        k1000.add(h996);
                        k1000.add(t997);
                        k1000.add(a0);
                        k1000.add(a1);
                        zf::S r999;
                        if (!rt.look(k1000, r999)) {
                          zf::S s1001;
                          zf::Key k1033(403994369);
                          k1033.add(1319097977);
                          k1033.add(t997);
                          k1033.add(a0);
                          k1033.add(a1);
                          if (!rt.look(k1033, s1001)) {
                            zf::Acc acc1005(st);
                            for (zf::Arcs it1002(st, t997); it1002.next();) {
                              rt.tick();
                              const zf::Label h1003 = it1002.label;
                              const zf::S t1004 = it1002.target;
                              zf::Key k1007(403994369);
                              k1007.add(-1319097978);
                              k1007.add(h1003);
                              k1007.add(t1004);
                              k1007.add(a0);
                              k1007.add(a1);
                              zf::S r1006;
                              if (!rt.look(k1007, r1006)) {
                                zf::S s1008;
                                zf::Key k1032(-2044870783);
                                k1032.add(727891835);
                                k1032.add(t1004);
                                k1032.add(a0);
                                k1032.add(a1);
                                if (!rt.look(k1032, s1008)) {
                                  zf::Acc acc1012(st);
                                  for (zf::Arcs it1009(st, t1004); it1009.next();) {
                                    rt.tick();
                                    const zf::Label h1010 = it1009.label;
                                    const zf::S t1011 = it1009.target;
                                    zf::Key k1014(-2044870783);
                                    k1014.add(-727891836);
                                    k1014.add(h1010);
                                    k1014.add(t1011);
                                    k1014.add(a0);
                                    k1014.add(a1);
                                    zf::S r1013;
                                    if (!rt.look(k1014, r1013)) {
                                      zf::S s1015;
                                      zf::Key k1031(1040736480);
                                      k1031.add(-187217685);
                                      k1031.add(t1011);
                                      k1031.add(a0);
                                      k1031.add(a1);
                                      if (!rt.look(k1031, s1015)) {
                                        zf::Acc acc1019(st);
                                        for (zf::Arcs it1016(st, t1011); it1016.next();) {
                                          rt.tick();
                                          const zf::Label h1017 = it1016.label;
                                          const zf::S t1018 = it1016.target;
                                          zf::Key k1021(1040736480);
                                          k1021.add(187217684);
                                          k1021.add(h1017);
                                          k1021.add(t1018);
                                          k1021.add(a0);
                                          k1021.add(a1);
                                          zf::S r1020;
                                          if (!rt.look(k1021, r1020)) {
                                            zf::S s1022;
                                            zf::Key k1030(-1300564177);
                                            k1030.add(243215721);
                                            k1030.add(t1018);
                                            k1030.add(a0);
                                            k1030.add(a1);
                                            if (!rt.look(k1030, s1022)) {
                                              zf::Acc acc1026(st);
                                              for (zf::Arcs it1023(st, t1018); it1023.next();) {
                                                rt.tick();
                                                const zf::Label h1024 = it1023.label;
                                                const zf::S t1025 = it1023.target;
                                                zf::Key k1028(-1300564177);
                                                k1028.add(-243215722);
                                                k1028.add(h1024);
                                                k1028.add(t1025);
                                                k1028.add(a0);
                                                k1028.add(a1);
                                                zf::S r1027;
                                                if (!rt.look(k1028, r1027)) {
                                                const zf::S s1029 = r13(rt, a0, a1, t1025);
                                                  r1027 = s1029;
                                                  rt.keep(k1028, r1027);
                                                }
                                                acc1026.add(r1027);
                                              }
                                              s1022 = acc1026.done();
                                              rt.keep(k1030, s1022);
                                            }
                                            r1020 = s1022;
                                            rt.keep(k1021, r1020);
                                          }
                                          acc1019.add(r1020);
                                        }
                                        s1015 = acc1019.done();
                                        rt.keep(k1031, s1015);
                                      }
                                      r1013 = s1015;
                                      rt.keep(k1014, r1013);
                                    }
                                    acc1012.add(r1013);
                                  }
                                  s1008 = acc1012.done();
                                  rt.keep(k1032, s1008);
                                }
                                r1006 = s1008;
                                rt.keep(k1007, r1006);
                              }
                              acc1005.add(r1006);
                            }
                            s1001 = acc1005.done();
                            rt.keep(k1033, s1001);
                          }
                          r999 = s1001;
                          rt.keep(k1000, r999);
                        }
                        acc998.add(r999);
                      }
                      s994 = acc998.done();
                      rt.keep(k1034, s994);
                    }
                    r992 = s994;
                    rt.keep(k993, r992);
                  }
                  acc991.add(r992);
                }
                s987 = acc991.done();
                rt.keep(k1035, s987);
              }
              r985 = s987;
              rt.keep(k986, r985);
            }
            acc984.add(r985);
          }
          s980 = acc984.done();
          rt.keep(k1036, s980);
        }
        r978 = s980;
        rt.keep(k979, r978);
      }
      acc977.add(r978);
    }
    s972 = acc977.done();
  }
  res906 = zf::mat(st, zf::uni(zf::base(s907), zf::base(s972)));
  rt.keep(k905, res906);
  return res906;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s1 = st.unwrap(M[0], K[1]);
  const zf::S s2 = r0(rt, K[0], s1, M[0]);
  const zf::S s3 = r1(rt, K[0], s1);
  const zf::S s4 = r2(rt, K[0], s3, M[0]);
  return zf::mat(st, zf::wrap(zf::uni(zf::base(s2), zf::base(s4)), K[1]));
}
}

static const zf::Program programs[] = {
  {"46c8f1d0b9e5e22c1c6b", &p0::run, 3, 4, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
