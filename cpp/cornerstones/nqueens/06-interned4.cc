// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 854844312ba703a08491
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.04"
//   K[1] = "00.00.00.01"
//   K[2] = ""
//   K[3] = "00.00.00.02"
//   K[4] = "00.00.00.03"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 06-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2);
static zf::S r0(zf::Rt& rt, const zf::Path& a0, const zf::Path& a1, const zf::Path& a2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k363(-1);
  k363.add(a0);
  k363.add(a1);
  k363.add(a2);
  zf::S res364;
  if (rt.look(k363, res364)) return res364;
  const zf::S s366 = st.unwrap(L[0], a2);
  const zf::S s397 = zf::mat(st, zf::single(st, a0));
  const zf::S s398 = st.unwrap(L[1], a1);
  const zf::S s400 = st.unwrap(L[1], a0);
  const zf::S s402 = st.unwrap(L[2], a0);
  const zf::S s404 = st.unwrap(L[2], a1);
  zf::S s365;
  {
    zf::Acc acc370(st);
    for (zf::Arcs it367(st, s366); it367.next();) {
      rt.tick();
      const zf::Label h368 = it367.label;
      const zf::S t369 = it367.target;
      const zf::Path hp390 = zf::Path::one(h368);
      zf::S s372;
      zf::Key k408(-1399269035);
      k408.add(-740623738);
      k408.add(t369);
      k408.add(hp390);
      k408.add(a1);
      k408.add(s397);
      k408.add(s398);
      k408.add(s400);
      k408.add(s402);
      k408.add(s404);
      if (!rt.look(k408, s372)) {
        zf::Acc acc376(st);
        for (zf::Arcs it373(st, t369); it373.next();) {
          rt.tick();
          const zf::Label h374 = it373.label;
          const zf::S t375 = it373.target;
          const zf::Path hp391 = zf::Path::one(h374);
          const zf::Path p392 = zf::Path::cat(hp390, hp391);
          zf::S s378;
          zf::Key k407(-1930948326);
          k407.add(-716329810);
          k407.add(t375);
          k407.add(p392);
          k407.add(a1);
          k407.add(s397);
          k407.add(s398);
          k407.add(s400);
          k407.add(s402);
          k407.add(s404);
          if (!rt.look(k407, s378)) {
            zf::Acc acc382(st);
            for (zf::Arcs it379(st, t375); it379.next();) {
              rt.tick();
              const zf::Label h380 = it379.label;
              const zf::S t381 = it379.target;
              const zf::Path hp393 = zf::Path::one(h380);
              const zf::Path p394 = zf::Path::cat(p392, hp393);
              zf::S s384;
              zf::Key k406(122739888);
              k406.add(-1142433370);
              k406.add(t381);
              k406.add(p394);
              k406.add(a1);
              k406.add(s397);
              k406.add(s398);
              k406.add(s400);
              k406.add(s402);
              k406.add(s404);
              if (!rt.look(k406, s384)) {
                zf::Acc acc388(st);
                for (zf::Arcs it385(st, t381); it385.next();) {
                  rt.tick();
                  const zf::Label h386 = it385.label;
                  const zf::S t387 = it385.target;
                  const zf::Path hp395 = zf::Path::one(h386);
                  const zf::Path p396 = zf::Path::cat(p394, hp395);
                  const zf::S s399 = st.unwrap(s398, p396);
                  const zf::S s401 = st.unwrap(s400, p396);
                  const zf::S s403 = st.unwrap(s402, p396);
                  const zf::S s405 = st.unwrap(s404, p396);
                  const zf::S r389 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::single(st, p396), a1)), zf::mat(st, zf::wrap(zf::base(s397), p396)), zf::mat(st, zf::cat(zf::base(s399), s401)), zf::mat(st, zf::cat(zf::base(s399), s403)), zf::mat(st, zf::cat(zf::base(s405), s401)), zf::mat(st, zf::cat(zf::base(s405), s403))}));
                  acc388.add(r389);
                }
                s384 = acc388.done();
                rt.keep(k406, s384);
              }
              const zf::S r383 = s384;
              acc382.add(r383);
            }
            s378 = acc382.done();
            rt.keep(k407, s378);
          }
          const zf::S r377 = s378;
          acc376.add(r377);
        }
        s372 = acc376.done();
        rt.keep(k408, s372);
      }
      const zf::S r371 = s372;
      acc370.add(r371);
    }
    s365 = acc370.done();
  }
  res364 = zf::mat(st, zf::inter(zf::base(s365), zf::cat(zf::base(s366), s366)));
  rt.keep(k363, res364);
  return res364;
}
zf::S run(zf::Rt& rt) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  const zf::Path* R = rt.refs.data();
  const zf::S* M = rt.mens.data();
  const zf::S s5 = st.unwrap(L[0], K[0]);
  const zf::S s6 = st.unwrap(zf::kEmpty, K[1]);
  const zf::S s7 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s6)));
  zf::S s4;
  {
    zf::Acc acc11(st);
    for (zf::Arcs it8(st, s7); it8.next();) {
      rt.tick();
      const zf::Label h9 = it8.label;
      const zf::S t10 = it8.target;
      const zf::Path hp31 = zf::Path::one(h9);
      zf::S s13;
      zf::Key k41(2132291083);
      k41.add(1025773103);
      k41.add(t10);
      k41.add(hp31);
      if (!rt.look(k41, s13)) {
        zf::Acc acc17(st);
        for (zf::Arcs it14(st, t10); it14.next();) {
          rt.tick();
          const zf::Label h15 = it14.label;
          const zf::S t16 = it14.target;
          const zf::Path hp32 = zf::Path::one(h15);
          const zf::Path p33 = zf::Path::cat(hp31, hp32);
          zf::S s19;
          zf::Key k40(1447761407);
          k40.add(1302300608);
          k40.add(t16);
          k40.add(p33);
          if (!rt.look(k40, s19)) {
            zf::Acc acc23(st);
            for (zf::Arcs it20(st, t16); it20.next();) {
              rt.tick();
              const zf::Label h21 = it20.label;
              const zf::S t22 = it20.target;
              const zf::Path hp34 = zf::Path::one(h21);
              const zf::Path p35 = zf::Path::cat(p33, hp34);
              zf::S s25;
              zf::Key k39(460964376);
              k39.add(1810568995);
              k39.add(t22);
              k39.add(p35);
              if (!rt.look(k39, s25)) {
                zf::Acc acc29(st);
                for (zf::Arcs it26(st, t22); it26.next();) {
                  rt.tick();
                  const zf::Label h27 = it26.label;
                  const zf::S t28 = it26.target;
                  const zf::Path hp36 = zf::Path::one(h27);
                  const zf::Path p37 = zf::Path::cat(p35, hp36);
                  const zf::S s38 = r0(rt, p37, K[1], K[0]);
                  const zf::S r30 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s38), zf::base(zf::kEmpty)), K[2]), p37));
                  acc29.add(r30);
                }
                s25 = acc29.done();
                rt.keep(k39, s25);
              }
              const zf::S r24 = s25;
              acc23.add(r24);
            }
            s19 = acc23.done();
            rt.keep(k40, s19);
          }
          const zf::S r18 = s19;
          acc17.add(r18);
        }
        s13 = acc17.done();
        rt.keep(k41, s13);
      }
      const zf::S r12 = s13;
      acc11.add(r12);
    }
    s4 = acc11.done();
  }
  zf::S s3;
  {
    zf::Acc acc45(st);
    for (zf::Arcs it42(st, s4); it42.next();) {
      rt.tick();
      const zf::Label h43 = it42.label;
      const zf::S t44 = it42.target;
      const zf::Path hp99 = zf::Path::one(h43);
      zf::S s47;
      zf::Key k112(1826408285);
      k112.add(718177016);
      k112.add(t44);
      k112.add(hp99);
      k112.add(s5);
      if (!rt.look(k112, s47)) {
        zf::Acc acc51(st);
        for (zf::Arcs it48(st, t44); it48.next();) {
          rt.tick();
          const zf::Label h49 = it48.label;
          const zf::S t50 = it48.target;
          const zf::Path hp100 = zf::Path::one(h49);
          const zf::Path p101 = zf::Path::cat(hp99, hp100);
          zf::S s53;
          zf::Key k111(-1867280435);
          k111.add(-670499170);
          k111.add(t50);
          k111.add(p101);
          k111.add(s5);
          if (!rt.look(k111, s53)) {
            zf::Acc acc57(st);
            for (zf::Arcs it54(st, t50); it54.next();) {
              rt.tick();
              const zf::Label h55 = it54.label;
              const zf::S t56 = it54.target;
              const zf::Path hp102 = zf::Path::one(h55);
              const zf::Path p103 = zf::Path::cat(p101, hp102);
              zf::S s59;
              zf::Key k110(631105604);
              k110.add(-824816464);
              k110.add(t56);
              k110.add(s5);
              k110.add(p103);
              if (!rt.look(k110, s59)) {
                zf::Acc acc63(st);
                for (zf::Arcs it60(st, t56); it60.next();) {
                  rt.tick();
                  const zf::Label h61 = it60.label;
                  const zf::S t62 = it60.target;
                  const zf::S s66 = st.unwrap(t62, K[3]);
                  const zf::S s67 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s66)));
                  const zf::Path hp104 = zf::Path::one(h61);
                  const zf::Path p105 = zf::Path::cat(p103, hp104);
                  zf::S s65;
                  zf::Key k109(-1609719769);
                  k109.add(1538177006);
                  k109.add(s67);
                  k109.add(t62);
                  k109.add(p105);
                  if (!rt.look(k109, s65)) {
                    zf::Acc acc71(st);
                    for (zf::Arcs it68(st, s67); it68.next();) {
                      rt.tick();
                      const zf::Label h69 = it68.label;
                      const zf::S t70 = it68.target;
                      const zf::Path hp91 = zf::Path::one(h69);
                      zf::S s73;
                      zf::Key k108(1949823121);
                      k108.add(-1583703305);
                      k108.add(t70);
                      k108.add(hp91);
                      k108.add(t62);
                      k108.add(p105);
                      if (!rt.look(k108, s73)) {
                        zf::Acc acc77(st);
                        for (zf::Arcs it74(st, t70); it74.next();) {
                          rt.tick();
                          const zf::Label h75 = it74.label;
                          const zf::S t76 = it74.target;
                          const zf::Path hp92 = zf::Path::one(h75);
                          const zf::Path p93 = zf::Path::cat(hp91, hp92);
                          zf::S s79;
                          zf::Key k107(1355026213);
                          k107.add(89038325);
                          k107.add(t76);
                          k107.add(p93);
                          k107.add(t62);
                          k107.add(p105);
                          if (!rt.look(k107, s79)) {
                            zf::Acc acc83(st);
                            for (zf::Arcs it80(st, t76); it80.next();) {
                              rt.tick();
                              const zf::Label h81 = it80.label;
                              const zf::S t82 = it80.target;
                              const zf::Path hp94 = zf::Path::one(h81);
                              const zf::Path p95 = zf::Path::cat(p93, hp94);
                              zf::S s85;
                              zf::Key k106(1175032664);
                              k106.add(-1313098223);
                              k106.add(t82);
                              k106.add(p95);
                              k106.add(t62);
                              k106.add(p105);
                              if (!rt.look(k106, s85)) {
                                zf::Acc acc89(st);
                                for (zf::Arcs it86(st, t82); it86.next();) {
                                  rt.tick();
                                  const zf::Label h87 = it86.label;
                                  const zf::S t88 = it86.target;
                                  const zf::Path hp96 = zf::Path::one(h87);
                                  const zf::Path p97 = zf::Path::cat(p95, hp96);
                                  const zf::S s98 = r0(rt, p97, K[3], K[0]);
                                  const zf::S r90 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s98), zf::base(t62)), p105), p97));
                                  acc89.add(r90);
                                }
                                s85 = acc89.done();
                                rt.keep(k106, s85);
                              }
                              const zf::S r84 = s85;
                              acc83.add(r84);
                            }
                            s79 = acc83.done();
                            rt.keep(k107, s79);
                          }
                          const zf::S r78 = s79;
                          acc77.add(r78);
                        }
                        s73 = acc77.done();
                        rt.keep(k108, s73);
                      }
                      const zf::S r72 = s73;
                      acc71.add(r72);
                    }
                    s65 = acc71.done();
                    rt.keep(k109, s65);
                  }
                  const zf::S r64 = s65;
                  acc63.add(r64);
                }
                s59 = acc63.done();
                rt.keep(k110, s59);
              }
              const zf::S r58 = s59;
              acc57.add(r58);
            }
            s53 = acc57.done();
            rt.keep(k111, s53);
          }
          const zf::S r52 = s53;
          acc51.add(r52);
        }
        s47 = acc51.done();
        rt.keep(k112, s47);
      }
      const zf::S r46 = s47;
      acc45.add(r46);
    }
    s3 = acc45.done();
  }
  zf::S s2;
  {
    zf::Acc acc116(st);
    for (zf::Arcs it113(st, s3); it113.next();) {
      rt.tick();
      const zf::Label h114 = it113.label;
      const zf::S t115 = it113.target;
      const zf::Path hp194 = zf::Path::one(h114);
      zf::S s118;
      zf::Key k219(1890463030);
      k219.add(-561004113);
      k219.add(t115);
      k219.add(hp194);
      k219.add(s5);
      if (!rt.look(k219, s118)) {
        zf::Acc acc122(st);
        for (zf::Arcs it119(st, t115); it119.next();) {
          rt.tick();
          const zf::Label h120 = it119.label;
          const zf::S t121 = it119.target;
          const zf::Path hp195 = zf::Path::one(h120);
          const zf::Path p196 = zf::Path::cat(hp194, hp195);
          zf::S s124;
          zf::Key k218(46996874);
          k218.add(-2076535452);
          k218.add(t121);
          k218.add(p196);
          k218.add(s5);
          if (!rt.look(k218, s124)) {
            zf::Acc acc128(st);
            for (zf::Arcs it125(st, t121); it125.next();) {
              rt.tick();
              const zf::Label h126 = it125.label;
              const zf::S t127 = it125.target;
              const zf::Path hp197 = zf::Path::one(h126);
              const zf::Path p198 = zf::Path::cat(p196, hp197);
              zf::S s130;
              zf::Key k217(157205644);
              k217.add(2097091074);
              k217.add(t127);
              k217.add(p198);
              k217.add(s5);
              if (!rt.look(k217, s130)) {
                zf::Acc acc134(st);
                for (zf::Arcs it131(st, t127); it131.next();) {
                  rt.tick();
                  const zf::Label h132 = it131.label;
                  const zf::S t133 = it131.target;
                  const zf::Path hp199 = zf::Path::one(h132);
                  const zf::Path p200 = zf::Path::cat(p198, hp199);
                  zf::S s136;
                  zf::Key k216(244907546);
                  k216.add(-1172158209);
                  k216.add(t133);
                  k216.add(s5);
                  k216.add(p200);
                  if (!rt.look(k216, s136)) {
                    zf::Acc acc140(st);
                    for (zf::Arcs it137(st, t133); it137.next();) {
                      rt.tick();
                      const zf::Label h138 = it137.label;
                      const zf::S t139 = it137.target;
                      const zf::Path hp201 = zf::Path::one(h138);
                      zf::S s142;
                      zf::Key k215(-716570226);
                      k215.add(343095106);
                      k215.add(t139);
                      k215.add(hp201);
                      k215.add(s5);
                      k215.add(p200);
                      if (!rt.look(k215, s142)) {
                        zf::Acc acc146(st);
                        for (zf::Arcs it143(st, t139); it143.next();) {
                          rt.tick();
                          const zf::Label h144 = it143.label;
                          const zf::S t145 = it143.target;
                          const zf::Path hp202 = zf::Path::one(h144);
                          const zf::Path p203 = zf::Path::cat(hp201, hp202);
                          zf::S s148;
                          zf::Key k214(-1508088873);
                          k214.add(1213810548);
                          k214.add(t145);
                          k214.add(p203);
                          k214.add(s5);
                          k214.add(p200);
                          if (!rt.look(k214, s148)) {
                            zf::Acc acc152(st);
                            for (zf::Arcs it149(st, t145); it149.next();) {
                              rt.tick();
                              const zf::Label h150 = it149.label;
                              const zf::S t151 = it149.target;
                              const zf::Path hp204 = zf::Path::one(h150);
                              const zf::Path p205 = zf::Path::cat(p203, hp204);
                              zf::S s154;
                              zf::Key k213(-1430594450);
                              k213.add(405751146);
                              k213.add(t151);
                              k213.add(s5);
                              k213.add(p205);
                              k213.add(p200);
                              if (!rt.look(k213, s154)) {
                                zf::Acc acc158(st);
                                for (zf::Arcs it155(st, t151); it155.next();) {
                                  rt.tick();
                                  const zf::Label h156 = it155.label;
                                  const zf::S t157 = it155.target;
                                  const zf::S s161 = st.unwrap(t157, K[4]);
                                  const zf::S s162 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s161)));
                                  const zf::Path hp206 = zf::Path::one(h156);
                                  const zf::Path p207 = zf::Path::cat(p205, hp206);
                                  const zf::Path p208 = zf::Path::cat(p200, p207);
                                  zf::S s160;
                                  zf::Key k212(1148032611);
                                  k212.add(-290616914);
                                  k212.add(s162);
                                  k212.add(t157);
                                  k212.add(p208);
                                  if (!rt.look(k212, s160)) {
                                    zf::Acc acc166(st);
                                    for (zf::Arcs it163(st, s162); it163.next();) {
                                      rt.tick();
                                      const zf::Label h164 = it163.label;
                                      const zf::S t165 = it163.target;
                                      const zf::Path hp186 = zf::Path::one(h164);
                                      zf::S s168;
                                      zf::Key k211(-1311504418);
                                      k211.add(-2144895716);
                                      k211.add(t165);
                                      k211.add(hp186);
                                      k211.add(t157);
                                      k211.add(p208);
                                      if (!rt.look(k211, s168)) {
                                        zf::Acc acc172(st);
                                        for (zf::Arcs it169(st, t165); it169.next();) {
                                          rt.tick();
                                          const zf::Label h170 = it169.label;
                                          const zf::S t171 = it169.target;
                                          const zf::Path hp187 = zf::Path::one(h170);
                                          const zf::Path p188 = zf::Path::cat(hp186, hp187);
                                          zf::S s174;
                                          zf::Key k210(-1133815758);
                                          k210.add(-613341745);
                                          k210.add(t171);
                                          k210.add(p188);
                                          k210.add(t157);
                                          k210.add(p208);
                                          if (!rt.look(k210, s174)) {
                                            zf::Acc acc178(st);
                                            for (zf::Arcs it175(st, t171); it175.next();) {
                                              rt.tick();
                                              const zf::Label h176 = it175.label;
                                              const zf::S t177 = it175.target;
                                              const zf::Path hp189 = zf::Path::one(h176);
                                              const zf::Path p190 = zf::Path::cat(p188, hp189);
                                              zf::S s180;
                                              zf::Key k209(1081768290);
                                              k209.add(-1758686728);
                                              k209.add(t177);
                                              k209.add(p190);
                                              k209.add(t157);
                                              k209.add(p208);
                                              if (!rt.look(k209, s180)) {
                                                zf::Acc acc184(st);
                                                for (zf::Arcs it181(st, t177); it181.next();) {
                                                rt.tick();
                                                const zf::Label h182 = it181.label;
                                                const zf::S t183 = it181.target;
                                                const zf::Path hp191 = zf::Path::one(h182);
                                                const zf::Path p192 = zf::Path::cat(p190, hp191);
                                                const zf::S s193 = r0(rt, p192, K[4], K[0]);
                                                const zf::S r185 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s193), zf::base(t157)), p208), p192));
                                                acc184.add(r185);
                                                }
                                                s180 = acc184.done();
                                                rt.keep(k209, s180);
                                              }
                                              const zf::S r179 = s180;
                                              acc178.add(r179);
                                            }
                                            s174 = acc178.done();
                                            rt.keep(k210, s174);
                                          }
                                          const zf::S r173 = s174;
                                          acc172.add(r173);
                                        }
                                        s168 = acc172.done();
                                        rt.keep(k211, s168);
                                      }
                                      const zf::S r167 = s168;
                                      acc166.add(r167);
                                    }
                                    s160 = acc166.done();
                                    rt.keep(k212, s160);
                                  }
                                  const zf::S r159 = s160;
                                  acc158.add(r159);
                                }
                                s154 = acc158.done();
                                rt.keep(k213, s154);
                              }
                              const zf::S r153 = s154;
                              acc152.add(r153);
                            }
                            s148 = acc152.done();
                            rt.keep(k214, s148);
                          }
                          const zf::S r147 = s148;
                          acc146.add(r147);
                        }
                        s142 = acc146.done();
                        rt.keep(k215, s142);
                      }
                      const zf::S r141 = s142;
                      acc140.add(r141);
                    }
                    s136 = acc140.done();
                    rt.keep(k216, s136);
                  }
                  const zf::S r135 = s136;
                  acc134.add(r135);
                }
                s130 = acc134.done();
                rt.keep(k217, s130);
              }
              const zf::S r129 = s130;
              acc128.add(r129);
            }
            s124 = acc128.done();
            rt.keep(k218, s124);
          }
          const zf::S r123 = s124;
          acc122.add(r123);
        }
        s118 = acc122.done();
        rt.keep(k219, s118);
      }
      const zf::S r117 = s118;
      acc116.add(r117);
    }
    s2 = acc116.done();
  }
  zf::S s1;
  {
    zf::Acc acc223(st);
    for (zf::Arcs it220(st, s2); it220.next();) {
      rt.tick();
      const zf::Label h221 = it220.label;
      const zf::S t222 = it220.target;
      const zf::Path hp325 = zf::Path::one(h221);
      zf::S s225;
      zf::Key k362(-1448202949);
      k362.add(25868553);
      k362.add(t222);
      k362.add(hp325);
      k362.add(s5);
      if (!rt.look(k362, s225)) {
        zf::Acc acc229(st);
        for (zf::Arcs it226(st, t222); it226.next();) {
          rt.tick();
          const zf::Label h227 = it226.label;
          const zf::S t228 = it226.target;
          const zf::Path hp326 = zf::Path::one(h227);
          const zf::Path p327 = zf::Path::cat(hp325, hp326);
          zf::S s231;
          zf::Key k361(1476408044);
          k361.add(-419197664);
          k361.add(t228);
          k361.add(p327);
          k361.add(s5);
          if (!rt.look(k361, s231)) {
            zf::Acc acc235(st);
            for (zf::Arcs it232(st, t228); it232.next();) {
              rt.tick();
              const zf::Label h233 = it232.label;
              const zf::S t234 = it232.target;
              const zf::Path hp328 = zf::Path::one(h233);
              const zf::Path p329 = zf::Path::cat(p327, hp328);
              zf::S s237;
              zf::Key k360(97119158);
              k360.add(-479820235);
              k360.add(t234);
              k360.add(p329);
              k360.add(s5);
              if (!rt.look(k360, s237)) {
                zf::Acc acc241(st);
                for (zf::Arcs it238(st, t234); it238.next();) {
                  rt.tick();
                  const zf::Label h239 = it238.label;
                  const zf::S t240 = it238.target;
                  const zf::Path hp330 = zf::Path::one(h239);
                  const zf::Path p331 = zf::Path::cat(p329, hp330);
                  zf::S s243;
                  zf::Key k359(-636259440);
                  k359.add(1780232887);
                  k359.add(t240);
                  k359.add(p331);
                  k359.add(s5);
                  if (!rt.look(k359, s243)) {
                    zf::Acc acc247(st);
                    for (zf::Arcs it244(st, t240); it244.next();) {
                      rt.tick();
                      const zf::Label h245 = it244.label;
                      const zf::S t246 = it244.target;
                      const zf::Path hp332 = zf::Path::one(h245);
                      zf::S s249;
                      zf::Key k358(-1415503129);
                      k358.add(1976506031);
                      k358.add(t246);
                      k358.add(hp332);
                      k358.add(p331);
                      k358.add(s5);
                      if (!rt.look(k358, s249)) {
                        zf::Acc acc253(st);
                        for (zf::Arcs it250(st, t246); it250.next();) {
                          rt.tick();
                          const zf::Label h251 = it250.label;
                          const zf::S t252 = it250.target;
                          const zf::Path hp333 = zf::Path::one(h251);
                          const zf::Path p334 = zf::Path::cat(hp332, hp333);
                          zf::S s255;
                          zf::Key k357(1235933886);
                          k357.add(642219902);
                          k357.add(t252);
                          k357.add(p334);
                          k357.add(p331);
                          k357.add(s5);
                          if (!rt.look(k357, s255)) {
                            zf::Acc acc259(st);
                            for (zf::Arcs it256(st, t252); it256.next();) {
                              rt.tick();
                              const zf::Label h257 = it256.label;
                              const zf::S t258 = it256.target;
                              const zf::Path hp335 = zf::Path::one(h257);
                              const zf::Path p336 = zf::Path::cat(p334, hp335);
                              zf::S s261;
                              zf::Key k356(1431146144);
                              k356.add(510633787);
                              k356.add(t258);
                              k356.add(p336);
                              k356.add(p331);
                              k356.add(s5);
                              if (!rt.look(k356, s261)) {
                                zf::Acc acc265(st);
                                for (zf::Arcs it262(st, t258); it262.next();) {
                                  rt.tick();
                                  const zf::Label h263 = it262.label;
                                  const zf::S t264 = it262.target;
                                  const zf::Path hp337 = zf::Path::one(h263);
                                  const zf::Path p338 = zf::Path::cat(p336, hp337);
                                  const zf::Path p339 = zf::Path::cat(p331, p338);
                                  zf::S s267;
                                  zf::Key k355(1328680223);
                                  k355.add(200999476);
                                  k355.add(t264);
                                  k355.add(s5);
                                  k355.add(p339);
                                  if (!rt.look(k355, s267)) {
                                    zf::Acc acc271(st);
                                    for (zf::Arcs it268(st, t264); it268.next();) {
                                      rt.tick();
                                      const zf::Label h269 = it268.label;
                                      const zf::S t270 = it268.target;
                                      const zf::Path hp340 = zf::Path::one(h269);
                                      zf::S s273;
                                      zf::Key k354(2142764917);
                                      k354.add(-1034578161);
                                      k354.add(t270);
                                      k354.add(hp340);
                                      k354.add(s5);
                                      k354.add(p339);
                                      if (!rt.look(k354, s273)) {
                                        zf::Acc acc277(st);
                                        for (zf::Arcs it274(st, t270); it274.next();) {
                                          rt.tick();
                                          const zf::Label h275 = it274.label;
                                          const zf::S t276 = it274.target;
                                          const zf::Path hp341 = zf::Path::one(h275);
                                          const zf::Path p342 = zf::Path::cat(hp340, hp341);
                                          zf::S s279;
                                          zf::Key k353(-2109490501);
                                          k353.add(1065626193);
                                          k353.add(t276);
                                          k353.add(p342);
                                          k353.add(s5);
                                          k353.add(p339);
                                          if (!rt.look(k353, s279)) {
                                            zf::Acc acc283(st);
                                            for (zf::Arcs it280(st, t276); it280.next();) {
                                              rt.tick();
                                              const zf::Label h281 = it280.label;
                                              const zf::S t282 = it280.target;
                                              const zf::Path hp343 = zf::Path::one(h281);
                                              const zf::Path p344 = zf::Path::cat(p342, hp343);
                                              zf::S s285;
                                              zf::Key k352(-1575098736);
                                              k352.add(1329400951);
                                              k352.add(t282);
                                              k352.add(s5);
                                              k352.add(p344);
                                              k352.add(p339);
                                              if (!rt.look(k352, s285)) {
                                                zf::Acc acc289(st);
                                                for (zf::Arcs it286(st, t282); it286.next();) {
                                                rt.tick();
                                                const zf::Label h287 = it286.label;
                                                const zf::S t288 = it286.target;
                                                const zf::S s292 = st.unwrap(t288, K[0]);
                                                const zf::S s293 = zf::mat(st, zf::sub(zf::base(s5), zf::base(s292)));
                                                const zf::Path hp345 = zf::Path::one(h287);
                                                const zf::Path p346 = zf::Path::cat(p344, hp345);
                                                const zf::Path p347 = zf::Path::cat(p339, p346);
                                                zf::S s291;
                                                zf::Key k351(-1195926200);
                                                k351.add(971127658);
                                                k351.add(s293);
                                                k351.add(t288);
                                                k351.add(p347);
                                                if (!rt.look(k351, s291)) {
                                                zf::Acc acc297(st);
                                                for (zf::Arcs it294(st, s293); it294.next();) {
                                                rt.tick();
                                                const zf::Label h295 = it294.label;
                                                const zf::S t296 = it294.target;
                                                const zf::Path hp317 = zf::Path::one(h295);
                                                zf::S s299;
                                                zf::Key k350(558110200);
                                                k350.add(1244700208);
                                                k350.add(t296);
                                                k350.add(hp317);
                                                k350.add(t288);
                                                k350.add(p347);
                                                if (!rt.look(k350, s299)) {
                                                zf::Acc acc303(st);
                                                for (zf::Arcs it300(st, t296); it300.next();) {
                                                rt.tick();
                                                const zf::Label h301 = it300.label;
                                                const zf::S t302 = it300.target;
                                                const zf::Path hp318 = zf::Path::one(h301);
                                                const zf::Path p319 = zf::Path::cat(hp317, hp318);
                                                zf::S s305;
                                                zf::Key k349(1471412142);
                                                k349.add(-1688167821);
                                                k349.add(t302);
                                                k349.add(p319);
                                                k349.add(t288);
                                                k349.add(p347);
                                                if (!rt.look(k349, s305)) {
                                                zf::Acc acc309(st);
                                                for (zf::Arcs it306(st, t302); it306.next();) {
                                                rt.tick();
                                                const zf::Label h307 = it306.label;
                                                const zf::S t308 = it306.target;
                                                const zf::Path hp320 = zf::Path::one(h307);
                                                const zf::Path p321 = zf::Path::cat(p319, hp320);
                                                zf::S s311;
                                                zf::Key k348(663688170);
                                                k348.add(-1972511958);
                                                k348.add(t308);
                                                k348.add(p321);
                                                k348.add(t288);
                                                k348.add(p347);
                                                if (!rt.look(k348, s311)) {
                                                zf::Acc acc315(st);
                                                for (zf::Arcs it312(st, t308); it312.next();) {
                                                rt.tick();
                                                const zf::Label h313 = it312.label;
                                                const zf::S t314 = it312.target;
                                                const zf::Path hp322 = zf::Path::one(h313);
                                                const zf::Path p323 = zf::Path::cat(p321, hp322);
                                                const zf::S s324 = r0(rt, p323, K[0], K[0]);
                                                const zf::S r316 = zf::mat(st, zf::wrap(zf::wrap(zf::uni(zf::base(s324), zf::base(t288)), p347), p323));
                                                acc315.add(r316);
                                                }
                                                s311 = acc315.done();
                                                  rt.keep(k348, s311);
                                                }
                                                const zf::S r310 = s311;
                                                acc309.add(r310);
                                                }
                                                s305 = acc309.done();
                                                  rt.keep(k349, s305);
                                                }
                                                const zf::S r304 = s305;
                                                acc303.add(r304);
                                                }
                                                s299 = acc303.done();
                                                  rt.keep(k350, s299);
                                                }
                                                const zf::S r298 = s299;
                                                acc297.add(r298);
                                                }
                                                s291 = acc297.done();
                                                  rt.keep(k351, s291);
                                                }
                                                const zf::S r290 = s291;
                                                acc289.add(r290);
                                                }
                                                s285 = acc289.done();
                                                rt.keep(k352, s285);
                                              }
                                              const zf::S r284 = s285;
                                              acc283.add(r284);
                                            }
                                            s279 = acc283.done();
                                            rt.keep(k353, s279);
                                          }
                                          const zf::S r278 = s279;
                                          acc277.add(r278);
                                        }
                                        s273 = acc277.done();
                                        rt.keep(k354, s273);
                                      }
                                      const zf::S r272 = s273;
                                      acc271.add(r272);
                                    }
                                    s267 = acc271.done();
                                    rt.keep(k355, s267);
                                  }
                                  const zf::S r266 = s267;
                                  acc265.add(r266);
                                }
                                s261 = acc265.done();
                                rt.keep(k356, s261);
                              }
                              const zf::S r260 = s261;
                              acc259.add(r260);
                            }
                            s255 = acc259.done();
                            rt.keep(k357, s255);
                          }
                          const zf::S r254 = s255;
                          acc253.add(r254);
                        }
                        s249 = acc253.done();
                        rt.keep(k358, s249);
                      }
                      const zf::S r248 = s249;
                      acc247.add(r248);
                    }
                    s243 = acc247.done();
                    rt.keep(k359, s243);
                  }
                  const zf::S r242 = s243;
                  acc241.add(r242);
                }
                s237 = acc241.done();
                rt.keep(k360, s237);
              }
              const zf::S r236 = s237;
              acc235.add(r236);
            }
            s231 = acc235.done();
            rt.keep(k361, s231);
          }
          const zf::S r230 = s231;
          acc229.add(r230);
        }
        s225 = acc229.done();
        rt.keep(k362, s225);
      }
      const zf::S r224 = s225;
      acc223.add(r224);
    }
    s1 = acc223.done();
  }
  return s1;
}
}

static const zf::Program programs[] = {
  {"854844312ba703a08491", &p0::run, 5, 3, 0, 0},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
