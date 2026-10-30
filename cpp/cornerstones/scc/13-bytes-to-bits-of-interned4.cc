// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 51445c2f4cf052b8a163
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --no-memo | --counts]

#include "zippy_fst.h"

namespace p0 {
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q438, const zf::Path& q473, const zf::Path& q474);
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q292, const zf::Path& q318);
static zf::S f163(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162);
static zf::S f753(zf::Rt& rt, zf::S q712, const zf::Path& q720, const zf::Path& q752);
static zf::S f1044(zf::Rt& rt, zf::S q1003, const zf::Path& q1011, const zf::Path& q1043);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f1362(zf::Rt& rt, zf::S q1354, const zf::Path& q1357, const zf::Path& q1358, zf::S q1359, zf::S q1360, zf::S q1361);
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q438, const zf::Path& q473, const zf::Path& q474) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s476;
  zf::Key k531(-1736385770);
  k531.add(888239566);
  k531.add(q434);
  k531.add(q438);
  k531.add(q473);
  k531.add(q474);
  if (!rt.look(k531, s476)) {
    zf::Acc acc480(st);
    for (zf::Arcs it477(st, q434); it477.next();) {
      rt.tick();
      const zf::Label h478 = it477.label;
      const zf::S t479 = it477.target;
      const zf::Path hp512 = zf::Path::one(h478);
      const zf::Path p513 = zf::Path::cat(q438, hp512);
      zf::S s482;
      zf::Key k530(1225239521);
      k530.add(-1251493829);
      k530.add(t479);
      k530.add(p513);
      k530.add(q473);
      k530.add(q474);
      if (!rt.look(k530, s482)) {
        zf::Acc acc486(st);
        for (zf::Arcs it483(st, t479); it483.next();) {
          rt.tick();
          const zf::Label h484 = it483.label;
          const zf::S t485 = it483.target;
          const zf::Path hp514 = zf::Path::one(h484);
          const zf::Path p515 = zf::Path::cat(p513, hp514);
          zf::S s488;
          zf::Key k529(-1008783668);
          k529.add(-966002468);
          k529.add(t485);
          k529.add(p515);
          k529.add(q473);
          k529.add(q474);
          if (!rt.look(k529, s488)) {
            zf::Acc acc492(st);
            for (zf::Arcs it489(st, t485); it489.next();) {
              rt.tick();
              const zf::Label h490 = it489.label;
              const zf::S t491 = it489.target;
              const zf::Path hp516 = zf::Path::one(h490);
              const zf::Path p517 = zf::Path::cat(p515, hp516);
              zf::S s494;
              zf::Key k528(2006791105);
              k528.add(2147323277);
              k528.add(t491);
              k528.add(p517);
              k528.add(q473);
              k528.add(q474);
              if (!rt.look(k528, s494)) {
                zf::Acc acc498(st);
                for (zf::Arcs it495(st, t491); it495.next();) {
                  rt.tick();
                  const zf::Label h496 = it495.label;
                  const zf::S t497 = it495.target;
                  const zf::Path hp518 = zf::Path::one(h496);
                  const zf::Path p519 = zf::Path::cat(p517, hp518);
                  zf::S s500;
                  zf::Key k527(-1966472477);
                  k527.add(797881930);
                  k527.add(t497);
                  k527.add(p519);
                  k527.add(q473);
                  k527.add(q474);
                  if (!rt.look(k527, s500)) {
                    zf::Acc acc504(st);
                    for (zf::Arcs it501(st, t497); it501.next();) {
                      rt.tick();
                      const zf::Label h502 = it501.label;
                      const zf::S t503 = it501.target;
                      const zf::Path hp520 = zf::Path::one(h502);
                      const zf::Path p521 = zf::Path::cat(p519, hp520);
                      zf::S s506;
                      zf::Key k526(1370640263);
                      k526.add(-1785986753);
                      k526.add(t503);
                      k526.add(p521);
                      k526.add(q473);
                      k526.add(q474);
                      if (!rt.look(k526, s506)) {
                        zf::Acc acc510(st);
                        for (zf::Arcs it507(st, t503); it507.next();) {
                          rt.tick();
                          const zf::Label h508 = it507.label;
                          const zf::S t509 = it507.target;
                          const zf::Path hp522 = zf::Path::one(h508);
                          const zf::Path p523 = zf::Path::cat(p521, hp522);
                          const zf::Path p524 = zf::Path::cat(q473, p523);
                          const zf::Path p525 = zf::Path::cat(p524, q474);
                          const zf::S r511 = zf::mat(st, zf::single(st, p525));
                          acc510.add(r511);
                        }
                        s506 = acc510.done();
                        rt.keep(k526, s506);
                      }
                      const zf::S r505 = s506;
                      acc504.add(r505);
                    }
                    s500 = acc504.done();
                    rt.keep(k527, s500);
                  }
                  const zf::S r499 = s500;
                  acc498.add(r499);
                }
                s494 = acc498.done();
                rt.keep(k528, s494);
              }
              const zf::S r493 = s494;
              acc492.add(r493);
            }
            s488 = acc492.done();
            rt.keep(k529, s488);
          }
          const zf::S r487 = s488;
          acc486.add(r487);
        }
        s482 = acc486.done();
        rt.keep(k530, s482);
      }
      const zf::S r481 = s482;
      acc480.add(r481);
    }
    s476 = acc480.done();
    rt.keep(k531, s476);
  }
  return s476;
}
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q292, const zf::Path& q318) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s320;
  zf::Key k551(-980773092);
  k551.add(1813160316);
  k551.add(q278);
  k551.add(q292);
  k551.add(q318);
  if (!rt.look(k551, s320)) {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, q278); it321.next();) {
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      const zf::Path hp439 = zf::Path::one(h322);
      const zf::Path p440 = zf::Path::cat(q292, hp439);
      zf::S s326;
      zf::Key k550(1437038752);
      k550.add(200220466);
      k550.add(t323);
      k550.add(p440);
      k550.add(q318);
      if (!rt.look(k550, s326)) {
        zf::Acc acc330(st);
        for (zf::Arcs it327(st, t323); it327.next();) {
          rt.tick();
          const zf::Label h328 = it327.label;
          const zf::S t329 = it327.target;
          const zf::Path hp441 = zf::Path::one(h328);
          zf::S s332;
          zf::Key k549(-781397294);
          k549.add(-93096811);
          k549.add(t329);
          k549.add(hp441);
          k549.add(p440);
          k549.add(q318);
          if (!rt.look(k549, s332)) {
            zf::Acc acc336(st);
            for (zf::Arcs it333(st, t329); it333.next();) {
              rt.tick();
              const zf::Label h334 = it333.label;
              const zf::S t335 = it333.target;
              const zf::Path hp442 = zf::Path::one(h334);
              const zf::Path p443 = zf::Path::cat(hp441, hp442);
              zf::S s338;
              zf::Key k548(-282643265);
              k548.add(-1948680995);
              k548.add(t335);
              k548.add(p443);
              k548.add(p440);
              k548.add(q318);
              if (!rt.look(k548, s338)) {
                zf::Acc acc342(st);
                for (zf::Arcs it339(st, t335); it339.next();) {
                  rt.tick();
                  const zf::Label h340 = it339.label;
                  const zf::S t341 = it339.target;
                  const zf::Path hp444 = zf::Path::one(h340);
                  const zf::Path p445 = zf::Path::cat(p443, hp444);
                  zf::S s344;
                  zf::Key k547(-1962165418);
                  k547.add(198974335);
                  k547.add(t341);
                  k547.add(p445);
                  k547.add(p440);
                  k547.add(q318);
                  if (!rt.look(k547, s344)) {
                    zf::Acc acc348(st);
                    for (zf::Arcs it345(st, t341); it345.next();) {
                      rt.tick();
                      const zf::Label h346 = it345.label;
                      const zf::S t347 = it345.target;
                      const zf::Path hp446 = zf::Path::one(h346);
                      const zf::Path p447 = zf::Path::cat(p445, hp446);
                      zf::S s350;
                      zf::Key k546(1569670169);
                      k546.add(-1482881084);
                      k546.add(t347);
                      k546.add(p447);
                      k546.add(p440);
                      k546.add(q318);
                      if (!rt.look(k546, s350)) {
                        zf::Acc acc354(st);
                        for (zf::Arcs it351(st, t347); it351.next();) {
                          rt.tick();
                          const zf::Label h352 = it351.label;
                          const zf::S t353 = it351.target;
                          const zf::Path hp448 = zf::Path::one(h352);
                          const zf::Path p449 = zf::Path::cat(p447, hp448);
                          zf::S s356;
                          zf::Key k545(-1133411735);
                          k545.add(1832851617);
                          k545.add(t353);
                          k545.add(p449);
                          k545.add(p440);
                          k545.add(q318);
                          if (!rt.look(k545, s356)) {
                            zf::Acc acc360(st);
                            for (zf::Arcs it357(st, t353); it357.next();) {
                              rt.tick();
                              const zf::Label h358 = it357.label;
                              const zf::S t359 = it357.target;
                              const zf::Path hp450 = zf::Path::one(h358);
                              const zf::Path p451 = zf::Path::cat(p449, hp450);
                              zf::S s362;
                              zf::Key k544(2039642783);
                              k544.add(428561826);
                              k544.add(t359);
                              k544.add(p451);
                              k544.add(p440);
                              k544.add(q318);
                              if (!rt.look(k544, s362)) {
                                zf::Acc acc366(st);
                                for (zf::Arcs it363(st, t359); it363.next();) {
                                  rt.tick();
                                  const zf::Label h364 = it363.label;
                                  const zf::S t365 = it363.target;
                                  const zf::Path hp452 = zf::Path::one(h364);
                                  const zf::Path p453 = zf::Path::cat(p451, hp452);
                                  zf::S s368;
                                  zf::Key k543(-620685607);
                                  k543.add(-1765959517);
                                  k543.add(t365);
                                  k543.add(p453);
                                  k543.add(p440);
                                  k543.add(q318);
                                  if (!rt.look(k543, s368)) {
                                    zf::Acc acc372(st);
                                    for (zf::Arcs it369(st, t365); it369.next();) {
                                      rt.tick();
                                      const zf::Label h370 = it369.label;
                                      const zf::S t371 = it369.target;
                                      const zf::Path hp454 = zf::Path::one(h370);
                                      const zf::Path p455 = zf::Path::cat(p453, hp454);
                                      const zf::Path p456 = zf::Path::cat(p440, p455);
                                      zf::S s374;
                                      zf::Key k542(-511838716);
                                      k542.add(-2046272168);
                                      k542.add(t371);
                                      k542.add(p456);
                                      k542.add(q318);
                                      if (!rt.look(k542, s374)) {
                                        zf::Acc acc378(st);
                                        for (zf::Arcs it375(st, t371); it375.next();) {
                                          rt.tick();
                                          const zf::Label h376 = it375.label;
                                          const zf::S t377 = it375.target;
                                          const zf::Path hp457 = zf::Path::one(h376);
                                          zf::S s380;
                                          zf::Key k541(-1525726632);
                                          k541.add(-378232852);
                                          k541.add(t377);
                                          k541.add(hp457);
                                          k541.add(p456);
                                          k541.add(q318);
                                          if (!rt.look(k541, s380)) {
                                            zf::Acc acc384(st);
                                            for (zf::Arcs it381(st, t377); it381.next();) {
                                              rt.tick();
                                              const zf::Label h382 = it381.label;
                                              const zf::S t383 = it381.target;
                                              const zf::Path hp458 = zf::Path::one(h382);
                                              const zf::Path p459 = zf::Path::cat(hp457, hp458);
                                              zf::S s386;
                                              zf::Key k540(2042247681);
                                              k540.add(-342153651);
                                              k540.add(t383);
                                              k540.add(p459);
                                              k540.add(p456);
                                              k540.add(q318);
                                              if (!rt.look(k540, s386)) {
                                                zf::Acc acc390(st);
                                                for (zf::Arcs it387(st, t383); it387.next();) {
                                                rt.tick();
                                                const zf::Label h388 = it387.label;
                                                const zf::S t389 = it387.target;
                                                const zf::Path hp460 = zf::Path::one(h388);
                                                const zf::Path p461 = zf::Path::cat(p459, hp460);
                                                zf::S s392;
                                                zf::Key k539(-787352741);
                                                k539.add(1632270624);
                                                k539.add(t389);
                                                k539.add(p461);
                                                k539.add(p456);
                                                k539.add(q318);
                                                if (!rt.look(k539, s392)) {
                                                zf::Acc acc396(st);
                                                for (zf::Arcs it393(st, t389); it393.next();) {
                                                rt.tick();
                                                const zf::Label h394 = it393.label;
                                                const zf::S t395 = it393.target;
                                                const zf::Path hp462 = zf::Path::one(h394);
                                                const zf::Path p463 = zf::Path::cat(p461, hp462);
                                                zf::S s398;
                                                zf::Key k538(1753491488);
                                                k538.add(1700679635);
                                                k538.add(t395);
                                                k538.add(p463);
                                                k538.add(p456);
                                                k538.add(q318);
                                                if (!rt.look(k538, s398)) {
                                                zf::Acc acc402(st);
                                                for (zf::Arcs it399(st, t395); it399.next();) {
                                                rt.tick();
                                                const zf::Label h400 = it399.label;
                                                const zf::S t401 = it399.target;
                                                const zf::Path hp464 = zf::Path::one(h400);
                                                const zf::Path p465 = zf::Path::cat(p463, hp464);
                                                zf::S s404;
                                                zf::Key k537(-992593105);
                                                k537.add(-1137421478);
                                                k537.add(t401);
                                                k537.add(p465);
                                                k537.add(p456);
                                                k537.add(q318);
                                                if (!rt.look(k537, s404)) {
                                                zf::Acc acc408(st);
                                                for (zf::Arcs it405(st, t401); it405.next();) {
                                                rt.tick();
                                                const zf::Label h406 = it405.label;
                                                const zf::S t407 = it405.target;
                                                const zf::Path hp466 = zf::Path::one(h406);
                                                const zf::Path p467 = zf::Path::cat(p465, hp466);
                                                zf::S s410;
                                                zf::Key k536(-481062890);
                                                k536.add(-1439913863);
                                                k536.add(t407);
                                                k536.add(p467);
                                                k536.add(p456);
                                                k536.add(q318);
                                                if (!rt.look(k536, s410)) {
                                                zf::Acc acc414(st);
                                                for (zf::Arcs it411(st, t407); it411.next();) {
                                                rt.tick();
                                                const zf::Label h412 = it411.label;
                                                const zf::S t413 = it411.target;
                                                const zf::Path hp468 = zf::Path::one(h412);
                                                const zf::Path p469 = zf::Path::cat(p467, hp468);
                                                zf::S s416;
                                                zf::Key k535(2096060953);
                                                k535.add(1772865076);
                                                k535.add(t413);
                                                k535.add(p469);
                                                k535.add(p456);
                                                k535.add(q318);
                                                if (!rt.look(k535, s416)) {
                                                zf::Acc acc420(st);
                                                for (zf::Arcs it417(st, t413); it417.next();) {
                                                rt.tick();
                                                const zf::Label h418 = it417.label;
                                                const zf::S t419 = it417.target;
                                                const zf::Path hp470 = zf::Path::one(h418);
                                                const zf::Path p471 = zf::Path::cat(p469, hp470);
                                                const zf::Path p472 = zf::Path::cat(p456, p471);
                                                zf::S s422;
                                                zf::Key k534(659979816);
                                                k534.add(1401178845);
                                                k534.add(t419);
                                                k534.add(p472);
                                                k534.add(q318);
                                                if (!rt.look(k534, s422)) {
                                                zf::Acc acc426(st);
                                                for (zf::Arcs it423(st, t419); it423.next();) {
                                                rt.tick();
                                                const zf::Label h424 = it423.label;
                                                const zf::S t425 = it423.target;
                                                const zf::Path hp435 = zf::Path::one(h424);
                                                zf::S s428;
                                                zf::Key k533(1188286457);
                                                k533.add(-1815114641);
                                                k533.add(t425);
                                                k533.add(hp435);
                                                k533.add(p472);
                                                k533.add(q318);
                                                if (!rt.look(k533, s428)) {
                                                zf::Acc acc432(st);
                                                for (zf::Arcs it429(st, t425); it429.next();) {
                                                rt.tick();
                                                const zf::Label h430 = it429.label;
                                                const zf::S t431 = it429.target;
                                                const zf::Path hp436 = zf::Path::one(h430);
                                                const zf::Path p437 = zf::Path::cat(hp435, hp436);
                                                const zf::S s532 = f475(rt, t431, p437, p472, q318);
                                                const zf::S r433 = s532;
                                                acc432.add(r433);
                                                }
                                                s428 = acc432.done();
                                                  rt.keep(k533, s428);
                                                }
                                                const zf::S r427 = s428;
                                                acc426.add(r427);
                                                }
                                                s422 = acc426.done();
                                                  rt.keep(k534, s422);
                                                }
                                                const zf::S r421 = s422;
                                                acc420.add(r421);
                                                }
                                                s416 = acc420.done();
                                                  rt.keep(k535, s416);
                                                }
                                                const zf::S r415 = s416;
                                                acc414.add(r415);
                                                }
                                                s410 = acc414.done();
                                                  rt.keep(k536, s410);
                                                }
                                                const zf::S r409 = s410;
                                                acc408.add(r409);
                                                }
                                                s404 = acc408.done();
                                                  rt.keep(k537, s404);
                                                }
                                                const zf::S r403 = s404;
                                                acc402.add(r403);
                                                }
                                                s398 = acc402.done();
                                                  rt.keep(k538, s398);
                                                }
                                                const zf::S r397 = s398;
                                                acc396.add(r397);
                                                }
                                                s392 = acc396.done();
                                                  rt.keep(k539, s392);
                                                }
                                                const zf::S r391 = s392;
                                                acc390.add(r391);
                                                }
                                                s386 = acc390.done();
                                                rt.keep(k540, s386);
                                              }
                                              const zf::S r385 = s386;
                                              acc384.add(r385);
                                            }
                                            s380 = acc384.done();
                                            rt.keep(k541, s380);
                                          }
                                          const zf::S r379 = s380;
                                          acc378.add(r379);
                                        }
                                        s374 = acc378.done();
                                        rt.keep(k542, s374);
                                      }
                                      const zf::S r373 = s374;
                                      acc372.add(r373);
                                    }
                                    s368 = acc372.done();
                                    rt.keep(k543, s368);
                                  }
                                  const zf::S r367 = s368;
                                  acc366.add(r367);
                                }
                                s362 = acc366.done();
                                rt.keep(k544, s362);
                              }
                              const zf::S r361 = s362;
                              acc360.add(r361);
                            }
                            s356 = acc360.done();
                            rt.keep(k545, s356);
                          }
                          const zf::S r355 = s356;
                          acc354.add(r355);
                        }
                        s350 = acc354.done();
                        rt.keep(k546, s350);
                      }
                      const zf::S r349 = s350;
                      acc348.add(r349);
                    }
                    s344 = acc348.done();
                    rt.keep(k547, s344);
                  }
                  const zf::S r343 = s344;
                  acc342.add(r343);
                }
                s338 = acc342.done();
                rt.keep(k548, s338);
              }
              const zf::S r337 = s338;
              acc336.add(r337);
            }
            s332 = acc336.done();
            rt.keep(k549, s332);
          }
          const zf::S r331 = s332;
          acc330.add(r331);
        }
        s326 = acc330.done();
        rt.keep(k550, s326);
      }
      const zf::S r325 = s326;
      acc324.add(r325);
    }
    s320 = acc324.done();
    rt.keep(k551, s320);
  }
  return s320;
}
static zf::S f163(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s164;
  zf::Key k571(-1303266256);
  k571.add(-325500184);
  k571.add(q122);
  k571.add(q130);
  k571.add(q162);
  if (!rt.look(k571, s164)) {
    zf::Acc acc168(st);
    for (zf::Arcs it165(st, q122); it165.next();) {
      rt.tick();
      const zf::Label h166 = it165.label;
      const zf::S t167 = it165.target;
      const zf::Path hp293 = zf::Path::one(h166);
      const zf::Path p294 = zf::Path::cat(q130, hp293);
      zf::S s170;
      zf::Key k570(1853396616);
      k570.add(-99622982);
      k570.add(t167);
      k570.add(p294);
      k570.add(q162);
      if (!rt.look(k570, s170)) {
        zf::Acc acc174(st);
        for (zf::Arcs it171(st, t167); it171.next();) {
          rt.tick();
          const zf::Label h172 = it171.label;
          const zf::S t173 = it171.target;
          const zf::Path hp295 = zf::Path::one(h172);
          const zf::Path p296 = zf::Path::cat(p294, hp295);
          zf::S s176;
          zf::Key k569(-261194280);
          k569.add(-2085315698);
          k569.add(t173);
          k569.add(p296);
          k569.add(q162);
          if (!rt.look(k569, s176)) {
            zf::Acc acc180(st);
            for (zf::Arcs it177(st, t173); it177.next();) {
              rt.tick();
              const zf::Label h178 = it177.label;
              const zf::S t179 = it177.target;
              const zf::Path hp297 = zf::Path::one(h178);
              const zf::Path p298 = zf::Path::cat(p296, hp297);
              zf::S s182;
              zf::Key k568(501548702);
              k568.add(-490418588);
              k568.add(t179);
              k568.add(p298);
              k568.add(q162);
              if (!rt.look(k568, s182)) {
                zf::Acc acc186(st);
                for (zf::Arcs it183(st, t179); it183.next();) {
                  rt.tick();
                  const zf::Label h184 = it183.label;
                  const zf::S t185 = it183.target;
                  const zf::Path hp299 = zf::Path::one(h184);
                  const zf::Path p300 = zf::Path::cat(p298, hp299);
                  const zf::Path p301 = zf::Path::cat(q162, p300);
                  zf::S s188;
                  zf::Key k567(908652154);
                  k567.add(1268842358);
                  k567.add(t185);
                  k567.add(p301);
                  if (!rt.look(k567, s188)) {
                    zf::Acc acc192(st);
                    for (zf::Arcs it189(st, t185); it189.next();) {
                      rt.tick();
                      const zf::Label h190 = it189.label;
                      const zf::S t191 = it189.target;
                      const zf::Path hp302 = zf::Path::one(h190);
                      zf::S s194;
                      zf::Key k566(-1147794338);
                      k566.add(562863907);
                      k566.add(t191);
                      k566.add(hp302);
                      k566.add(p301);
                      if (!rt.look(k566, s194)) {
                        zf::Acc acc198(st);
                        for (zf::Arcs it195(st, t191); it195.next();) {
                          rt.tick();
                          const zf::Label h196 = it195.label;
                          const zf::S t197 = it195.target;
                          const zf::Path hp303 = zf::Path::one(h196);
                          const zf::Path p304 = zf::Path::cat(hp302, hp303);
                          zf::S s200;
                          zf::Key k565(8182196);
                          k565.add(435093799);
                          k565.add(t197);
                          k565.add(p304);
                          k565.add(p301);
                          if (!rt.look(k565, s200)) {
                            zf::Acc acc204(st);
                            for (zf::Arcs it201(st, t197); it201.next();) {
                              rt.tick();
                              const zf::Label h202 = it201.label;
                              const zf::S t203 = it201.target;
                              const zf::Path hp305 = zf::Path::one(h202);
                              const zf::Path p306 = zf::Path::cat(p304, hp305);
                              zf::S s206;
                              zf::Key k564(1184054599);
                              k564.add(-1934951181);
                              k564.add(t203);
                              k564.add(p306);
                              k564.add(p301);
                              if (!rt.look(k564, s206)) {
                                zf::Acc acc210(st);
                                for (zf::Arcs it207(st, t203); it207.next();) {
                                  rt.tick();
                                  const zf::Label h208 = it207.label;
                                  const zf::S t209 = it207.target;
                                  const zf::Path hp307 = zf::Path::one(h208);
                                  const zf::Path p308 = zf::Path::cat(p306, hp307);
                                  zf::S s212;
                                  zf::Key k563(210132433);
                                  k563.add(2063567141);
                                  k563.add(t209);
                                  k563.add(p308);
                                  k563.add(p301);
                                  if (!rt.look(k563, s212)) {
                                    zf::Acc acc216(st);
                                    for (zf::Arcs it213(st, t209); it213.next();) {
                                      rt.tick();
                                      const zf::Label h214 = it213.label;
                                      const zf::S t215 = it213.target;
                                      const zf::Path hp309 = zf::Path::one(h214);
                                      const zf::Path p310 = zf::Path::cat(p308, hp309);
                                      zf::S s218;
                                      zf::Key k562(-1644647637);
                                      k562.add(-1979492507);
                                      k562.add(t215);
                                      k562.add(p310);
                                      k562.add(p301);
                                      if (!rt.look(k562, s218)) {
                                        zf::Acc acc222(st);
                                        for (zf::Arcs it219(st, t215); it219.next();) {
                                          rt.tick();
                                          const zf::Label h220 = it219.label;
                                          const zf::S t221 = it219.target;
                                          const zf::Path hp311 = zf::Path::one(h220);
                                          const zf::Path p312 = zf::Path::cat(p310, hp311);
                                          zf::S s224;
                                          zf::Key k561(1706470304);
                                          k561.add(2019620579);
                                          k561.add(t221);
                                          k561.add(p312);
                                          k561.add(p301);
                                          if (!rt.look(k561, s224)) {
                                            zf::Acc acc228(st);
                                            for (zf::Arcs it225(st, t221); it225.next();) {
                                              rt.tick();
                                              const zf::Label h226 = it225.label;
                                              const zf::S t227 = it225.target;
                                              const zf::Path hp313 = zf::Path::one(h226);
                                              const zf::Path p314 = zf::Path::cat(p312, hp313);
                                              zf::S s230;
                                              zf::Key k560(-1072167751);
                                              k560.add(23759973);
                                              k560.add(t227);
                                              k560.add(p314);
                                              k560.add(p301);
                                              if (!rt.look(k560, s230)) {
                                                zf::Acc acc234(st);
                                                for (zf::Arcs it231(st, t227); it231.next();) {
                                                rt.tick();
                                                const zf::Label h232 = it231.label;
                                                const zf::S t233 = it231.target;
                                                const zf::Path hp315 = zf::Path::one(h232);
                                                const zf::Path p316 = zf::Path::cat(p314, hp315);
                                                const zf::Path p317 = zf::Path::cat(p301, p316);
                                                zf::S s236;
                                                zf::Key k559(-1909989113);
                                                k559.add(1226702566);
                                                k559.add(t233);
                                                k559.add(p317);
                                                if (!rt.look(k559, s236)) {
                                                zf::Acc acc240(st);
                                                for (zf::Arcs it237(st, t233); it237.next();) {
                                                rt.tick();
                                                const zf::Label h238 = it237.label;
                                                const zf::S t239 = it237.target;
                                                const zf::Path hp279 = zf::Path::one(h238);
                                                zf::S s242;
                                                zf::Key k558(1712722760);
                                                k558.add(692207325);
                                                k558.add(t239);
                                                k558.add(hp279);
                                                k558.add(p317);
                                                if (!rt.look(k558, s242)) {
                                                zf::Acc acc246(st);
                                                for (zf::Arcs it243(st, t239); it243.next();) {
                                                rt.tick();
                                                const zf::Label h244 = it243.label;
                                                const zf::S t245 = it243.target;
                                                const zf::Path hp280 = zf::Path::one(h244);
                                                const zf::Path p281 = zf::Path::cat(hp279, hp280);
                                                zf::S s248;
                                                zf::Key k557(1565489268);
                                                k557.add(-1535749589);
                                                k557.add(t245);
                                                k557.add(p281);
                                                k557.add(p317);
                                                if (!rt.look(k557, s248)) {
                                                zf::Acc acc252(st);
                                                for (zf::Arcs it249(st, t245); it249.next();) {
                                                rt.tick();
                                                const zf::Label h250 = it249.label;
                                                const zf::S t251 = it249.target;
                                                const zf::Path hp282 = zf::Path::one(h250);
                                                const zf::Path p283 = zf::Path::cat(p281, hp282);
                                                zf::S s254;
                                                zf::Key k556(1354041568);
                                                k556.add(-1615287115);
                                                k556.add(t251);
                                                k556.add(p283);
                                                k556.add(p317);
                                                if (!rt.look(k556, s254)) {
                                                zf::Acc acc258(st);
                                                for (zf::Arcs it255(st, t251); it255.next();) {
                                                rt.tick();
                                                const zf::Label h256 = it255.label;
                                                const zf::S t257 = it255.target;
                                                const zf::Path hp284 = zf::Path::one(h256);
                                                const zf::Path p285 = zf::Path::cat(p283, hp284);
                                                zf::S s260;
                                                zf::Key k555(-964375742);
                                                k555.add(-1756029567);
                                                k555.add(t257);
                                                k555.add(p285);
                                                k555.add(p317);
                                                if (!rt.look(k555, s260)) {
                                                zf::Acc acc264(st);
                                                for (zf::Arcs it261(st, t257); it261.next();) {
                                                rt.tick();
                                                const zf::Label h262 = it261.label;
                                                const zf::S t263 = it261.target;
                                                const zf::Path hp286 = zf::Path::one(h262);
                                                const zf::Path p287 = zf::Path::cat(p285, hp286);
                                                zf::S s266;
                                                zf::Key k554(-1736528287);
                                                k554.add(564304717);
                                                k554.add(t263);
                                                k554.add(p287);
                                                k554.add(p317);
                                                if (!rt.look(k554, s266)) {
                                                zf::Acc acc270(st);
                                                for (zf::Arcs it267(st, t263); it267.next();) {
                                                rt.tick();
                                                const zf::Label h268 = it267.label;
                                                const zf::S t269 = it267.target;
                                                const zf::Path hp288 = zf::Path::one(h268);
                                                const zf::Path p289 = zf::Path::cat(p287, hp288);
                                                zf::S s272;
                                                zf::Key k553(-202794504);
                                                k553.add(-1170973329);
                                                k553.add(t269);
                                                k553.add(p289);
                                                k553.add(p317);
                                                if (!rt.look(k553, s272)) {
                                                zf::Acc acc276(st);
                                                for (zf::Arcs it273(st, t269); it273.next();) {
                                                rt.tick();
                                                const zf::Label h274 = it273.label;
                                                const zf::S t275 = it273.target;
                                                const zf::Path hp290 = zf::Path::one(h274);
                                                const zf::Path p291 = zf::Path::cat(p289, hp290);
                                                const zf::S s552 = f319(rt, t275, p291, p317);
                                                const zf::S r277 = s552;
                                                acc276.add(r277);
                                                }
                                                s272 = acc276.done();
                                                  rt.keep(k553, s272);
                                                }
                                                const zf::S r271 = s272;
                                                acc270.add(r271);
                                                }
                                                s266 = acc270.done();
                                                  rt.keep(k554, s266);
                                                }
                                                const zf::S r265 = s266;
                                                acc264.add(r265);
                                                }
                                                s260 = acc264.done();
                                                  rt.keep(k555, s260);
                                                }
                                                const zf::S r259 = s260;
                                                acc258.add(r259);
                                                }
                                                s254 = acc258.done();
                                                  rt.keep(k556, s254);
                                                }
                                                const zf::S r253 = s254;
                                                acc252.add(r253);
                                                }
                                                s248 = acc252.done();
                                                  rt.keep(k557, s248);
                                                }
                                                const zf::S r247 = s248;
                                                acc246.add(r247);
                                                }
                                                s242 = acc246.done();
                                                  rt.keep(k558, s242);
                                                }
                                                const zf::S r241 = s242;
                                                acc240.add(r241);
                                                }
                                                s236 = acc240.done();
                                                  rt.keep(k559, s236);
                                                }
                                                const zf::S r235 = s236;
                                                acc234.add(r235);
                                                }
                                                s230 = acc234.done();
                                                rt.keep(k560, s230);
                                              }
                                              const zf::S r229 = s230;
                                              acc228.add(r229);
                                            }
                                            s224 = acc228.done();
                                            rt.keep(k561, s224);
                                          }
                                          const zf::S r223 = s224;
                                          acc222.add(r223);
                                        }
                                        s218 = acc222.done();
                                        rt.keep(k562, s218);
                                      }
                                      const zf::S r217 = s218;
                                      acc216.add(r217);
                                    }
                                    s212 = acc216.done();
                                    rt.keep(k563, s212);
                                  }
                                  const zf::S r211 = s212;
                                  acc210.add(r211);
                                }
                                s206 = acc210.done();
                                rt.keep(k564, s206);
                              }
                              const zf::S r205 = s206;
                              acc204.add(r205);
                            }
                            s200 = acc204.done();
                            rt.keep(k565, s200);
                          }
                          const zf::S r199 = s200;
                          acc198.add(r199);
                        }
                        s194 = acc198.done();
                        rt.keep(k566, s194);
                      }
                      const zf::S r193 = s194;
                      acc192.add(r193);
                    }
                    s188 = acc192.done();
                    rt.keep(k567, s188);
                  }
                  const zf::S r187 = s188;
                  acc186.add(r187);
                }
                s182 = acc186.done();
                rt.keep(k568, s182);
              }
              const zf::S r181 = s182;
              acc180.add(r181);
            }
            s176 = acc180.done();
            rt.keep(k569, s176);
          }
          const zf::S r175 = s176;
          acc174.add(r175);
        }
        s170 = acc174.done();
        rt.keep(k570, s170);
      }
      const zf::S r169 = s170;
      acc168.add(r169);
    }
    s164 = acc168.done();
    rt.keep(k571, s164);
  }
  return s164;
}
static zf::S f753(zf::Rt& rt, zf::S q712, const zf::Path& q720, const zf::Path& q752) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s754;
  zf::Key k862(-72612203);
  k862.add(56255346);
  k862.add(q712);
  k862.add(q720);
  k862.add(q752);
  if (!rt.look(k862, s754)) {
    zf::Acc acc758(st);
    for (zf::Arcs it755(st, q712); it755.next();) {
      rt.tick();
      const zf::Label h756 = it755.label;
      const zf::S t757 = it755.target;
      const zf::Path hp826 = zf::Path::one(h756);
      const zf::Path p827 = zf::Path::cat(q720, hp826);
      zf::S s760;
      zf::Key k861(-1761333680);
      k861.add(1825104124);
      k861.add(t757);
      k861.add(p827);
      k861.add(q752);
      if (!rt.look(k861, s760)) {
        zf::Acc acc764(st);
        for (zf::Arcs it761(st, t757); it761.next();) {
          rt.tick();
          const zf::Label h762 = it761.label;
          const zf::S t763 = it761.target;
          const zf::Path hp828 = zf::Path::one(h762);
          const zf::Path p829 = zf::Path::cat(p827, hp828);
          zf::S s766;
          zf::Key k860(924165021);
          k860.add(1097260152);
          k860.add(t763);
          k860.add(p829);
          k860.add(q752);
          if (!rt.look(k860, s766)) {
            zf::Acc acc770(st);
            for (zf::Arcs it767(st, t763); it767.next();) {
              rt.tick();
              const zf::Label h768 = it767.label;
              const zf::S t769 = it767.target;
              const zf::Path hp830 = zf::Path::one(h768);
              const zf::Path p831 = zf::Path::cat(p829, hp830);
              zf::S s772;
              zf::Key k859(-791321262);
              k859.add(-1677438060);
              k859.add(t769);
              k859.add(p831);
              k859.add(q752);
              if (!rt.look(k859, s772)) {
                zf::Acc acc776(st);
                for (zf::Arcs it773(st, t769); it773.next();) {
                  rt.tick();
                  const zf::Label h774 = it773.label;
                  const zf::S t775 = it773.target;
                  const zf::Path hp832 = zf::Path::one(h774);
                  const zf::Path p833 = zf::Path::cat(p831, hp832);
                  const zf::Path p834 = zf::Path::cat(q752, p833);
                  zf::S s778;
                  zf::Key k858(2034539139);
                  k858.add(364593890);
                  k858.add(t775);
                  k858.add(p834);
                  if (!rt.look(k858, s778)) {
                    zf::Acc acc782(st);
                    for (zf::Arcs it779(st, t775); it779.next();) {
                      rt.tick();
                      const zf::Label h780 = it779.label;
                      const zf::S t781 = it779.target;
                      const zf::Path hp835 = zf::Path::one(h780);
                      zf::S s784;
                      zf::Key k857(-937758510);
                      k857.add(-1989626023);
                      k857.add(t781);
                      k857.add(hp835);
                      k857.add(p834);
                      if (!rt.look(k857, s784)) {
                        zf::Acc acc788(st);
                        for (zf::Arcs it785(st, t781); it785.next();) {
                          rt.tick();
                          const zf::Label h786 = it785.label;
                          const zf::S t787 = it785.target;
                          const zf::Path hp836 = zf::Path::one(h786);
                          const zf::Path p837 = zf::Path::cat(hp835, hp836);
                          zf::S s790;
                          zf::Key k856(-686914293);
                          k856.add(1274126213);
                          k856.add(t787);
                          k856.add(p837);
                          k856.add(p834);
                          if (!rt.look(k856, s790)) {
                            zf::Acc acc794(st);
                            for (zf::Arcs it791(st, t787); it791.next();) {
                              rt.tick();
                              const zf::Label h792 = it791.label;
                              const zf::S t793 = it791.target;
                              const zf::Path hp838 = zf::Path::one(h792);
                              const zf::Path p839 = zf::Path::cat(p837, hp838);
                              zf::S s796;
                              zf::Key k855(-244281181);
                              k855.add(1907820873);
                              k855.add(t793);
                              k855.add(p839);
                              k855.add(p834);
                              if (!rt.look(k855, s796)) {
                                zf::Acc acc800(st);
                                for (zf::Arcs it797(st, t793); it797.next();) {
                                  rt.tick();
                                  const zf::Label h798 = it797.label;
                                  const zf::S t799 = it797.target;
                                  const zf::Path hp840 = zf::Path::one(h798);
                                  const zf::Path p841 = zf::Path::cat(p839, hp840);
                                  zf::S s802;
                                  zf::Key k854(1022958891);
                                  k854.add(239165667);
                                  k854.add(t799);
                                  k854.add(p841);
                                  k854.add(p834);
                                  if (!rt.look(k854, s802)) {
                                    zf::Acc acc806(st);
                                    for (zf::Arcs it803(st, t799); it803.next();) {
                                      rt.tick();
                                      const zf::Label h804 = it803.label;
                                      const zf::S t805 = it803.target;
                                      const zf::Path hp842 = zf::Path::one(h804);
                                      const zf::Path p843 = zf::Path::cat(p841, hp842);
                                      zf::S s808;
                                      zf::Key k853(1517848101);
                                      k853.add(382670777);
                                      k853.add(t805);
                                      k853.add(p843);
                                      k853.add(p834);
                                      if (!rt.look(k853, s808)) {
                                        zf::Acc acc812(st);
                                        for (zf::Arcs it809(st, t805); it809.next();) {
                                          rt.tick();
                                          const zf::Label h810 = it809.label;
                                          const zf::S t811 = it809.target;
                                          const zf::Path hp844 = zf::Path::one(h810);
                                          const zf::Path p845 = zf::Path::cat(p843, hp844);
                                          zf::S s814;
                                          zf::Key k852(-487070608);
                                          k852.add(680423193);
                                          k852.add(t811);
                                          k852.add(p845);
                                          k852.add(p834);
                                          if (!rt.look(k852, s814)) {
                                            zf::Acc acc818(st);
                                            for (zf::Arcs it815(st, t811); it815.next();) {
                                              rt.tick();
                                              const zf::Label h816 = it815.label;
                                              const zf::S t817 = it815.target;
                                              const zf::Path hp846 = zf::Path::one(h816);
                                              const zf::Path p847 = zf::Path::cat(p845, hp846);
                                              zf::S s820;
                                              zf::Key k851(-749221195);
                                              k851.add(2030766355);
                                              k851.add(t817);
                                              k851.add(p847);
                                              k851.add(p834);
                                              if (!rt.look(k851, s820)) {
                                                zf::Acc acc824(st);
                                                for (zf::Arcs it821(st, t817); it821.next();) {
                                                rt.tick();
                                                const zf::Label h822 = it821.label;
                                                const zf::S t823 = it821.target;
                                                const zf::Path hp848 = zf::Path::one(h822);
                                                const zf::Path p849 = zf::Path::cat(p847, hp848);
                                                const zf::Path p850 = zf::Path::cat(p834, p849);
                                                const zf::S r825 = zf::mat(st, zf::single(st, p850));
                                                acc824.add(r825);
                                                }
                                                s820 = acc824.done();
                                                rt.keep(k851, s820);
                                              }
                                              const zf::S r819 = s820;
                                              acc818.add(r819);
                                            }
                                            s814 = acc818.done();
                                            rt.keep(k852, s814);
                                          }
                                          const zf::S r813 = s814;
                                          acc812.add(r813);
                                        }
                                        s808 = acc812.done();
                                        rt.keep(k853, s808);
                                      }
                                      const zf::S r807 = s808;
                                      acc806.add(r807);
                                    }
                                    s802 = acc806.done();
                                    rt.keep(k854, s802);
                                  }
                                  const zf::S r801 = s802;
                                  acc800.add(r801);
                                }
                                s796 = acc800.done();
                                rt.keep(k855, s796);
                              }
                              const zf::S r795 = s796;
                              acc794.add(r795);
                            }
                            s790 = acc794.done();
                            rt.keep(k856, s790);
                          }
                          const zf::S r789 = s790;
                          acc788.add(r789);
                        }
                        s784 = acc788.done();
                        rt.keep(k857, s784);
                      }
                      const zf::S r783 = s784;
                      acc782.add(r783);
                    }
                    s778 = acc782.done();
                    rt.keep(k858, s778);
                  }
                  const zf::S r777 = s778;
                  acc776.add(r777);
                }
                s772 = acc776.done();
                rt.keep(k859, s772);
              }
              const zf::S r771 = s772;
              acc770.add(r771);
            }
            s766 = acc770.done();
            rt.keep(k860, s766);
          }
          const zf::S r765 = s766;
          acc764.add(r765);
        }
        s760 = acc764.done();
        rt.keep(k861, s760);
      }
      const zf::S r759 = s760;
      acc758.add(r759);
    }
    s754 = acc758.done();
    rt.keep(k862, s754);
  }
  return s754;
}
static zf::S f1044(zf::Rt& rt, zf::S q1003, const zf::Path& q1011, const zf::Path& q1043) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s1045;
  zf::Key k1153(1239891829);
  k1153.add(1399914615);
  k1153.add(q1003);
  k1153.add(q1011);
  k1153.add(q1043);
  if (!rt.look(k1153, s1045)) {
    zf::Acc acc1049(st);
    for (zf::Arcs it1046(st, q1003); it1046.next();) {
      rt.tick();
      const zf::Label h1047 = it1046.label;
      const zf::S t1048 = it1046.target;
      const zf::Path hp1117 = zf::Path::one(h1047);
      const zf::Path p1118 = zf::Path::cat(q1011, hp1117);
      zf::S s1051;
      zf::Key k1152(-183707156);
      k1152.add(-678774433);
      k1152.add(t1048);
      k1152.add(p1118);
      k1152.add(q1043);
      if (!rt.look(k1152, s1051)) {
        zf::Acc acc1055(st);
        for (zf::Arcs it1052(st, t1048); it1052.next();) {
          rt.tick();
          const zf::Label h1053 = it1052.label;
          const zf::S t1054 = it1052.target;
          const zf::Path hp1119 = zf::Path::one(h1053);
          const zf::Path p1120 = zf::Path::cat(p1118, hp1119);
          zf::S s1057;
          zf::Key k1151(821301046);
          k1151.add(1254117269);
          k1151.add(t1054);
          k1151.add(p1120);
          k1151.add(q1043);
          if (!rt.look(k1151, s1057)) {
            zf::Acc acc1061(st);
            for (zf::Arcs it1058(st, t1054); it1058.next();) {
              rt.tick();
              const zf::Label h1059 = it1058.label;
              const zf::S t1060 = it1058.target;
              const zf::Path hp1121 = zf::Path::one(h1059);
              const zf::Path p1122 = zf::Path::cat(p1120, hp1121);
              zf::S s1063;
              zf::Key k1150(-1292577762);
              k1150.add(-2069522594);
              k1150.add(t1060);
              k1150.add(p1122);
              k1150.add(q1043);
              if (!rt.look(k1150, s1063)) {
                zf::Acc acc1067(st);
                for (zf::Arcs it1064(st, t1060); it1064.next();) {
                  rt.tick();
                  const zf::Label h1065 = it1064.label;
                  const zf::S t1066 = it1064.target;
                  const zf::Path hp1123 = zf::Path::one(h1065);
                  const zf::Path p1124 = zf::Path::cat(p1122, hp1123);
                  const zf::Path p1125 = zf::Path::cat(q1043, p1124);
                  zf::S s1069;
                  zf::Key k1149(843282647);
                  k1149.add(976990811);
                  k1149.add(t1066);
                  k1149.add(p1125);
                  if (!rt.look(k1149, s1069)) {
                    zf::Acc acc1073(st);
                    for (zf::Arcs it1070(st, t1066); it1070.next();) {
                      rt.tick();
                      const zf::Label h1071 = it1070.label;
                      const zf::S t1072 = it1070.target;
                      const zf::Path hp1126 = zf::Path::one(h1071);
                      zf::S s1075;
                      zf::Key k1148(703750193);
                      k1148.add(-808544848);
                      k1148.add(t1072);
                      k1148.add(hp1126);
                      k1148.add(p1125);
                      if (!rt.look(k1148, s1075)) {
                        zf::Acc acc1079(st);
                        for (zf::Arcs it1076(st, t1072); it1076.next();) {
                          rt.tick();
                          const zf::Label h1077 = it1076.label;
                          const zf::S t1078 = it1076.target;
                          const zf::Path hp1127 = zf::Path::one(h1077);
                          const zf::Path p1128 = zf::Path::cat(hp1126, hp1127);
                          zf::S s1081;
                          zf::Key k1147(1515336876);
                          k1147.add(941820316);
                          k1147.add(t1078);
                          k1147.add(p1128);
                          k1147.add(p1125);
                          if (!rt.look(k1147, s1081)) {
                            zf::Acc acc1085(st);
                            for (zf::Arcs it1082(st, t1078); it1082.next();) {
                              rt.tick();
                              const zf::Label h1083 = it1082.label;
                              const zf::S t1084 = it1082.target;
                              const zf::Path hp1129 = zf::Path::one(h1083);
                              const zf::Path p1130 = zf::Path::cat(p1128, hp1129);
                              zf::S s1087;
                              zf::Key k1146(1550438831);
                              k1146.add(-71503026);
                              k1146.add(t1084);
                              k1146.add(p1130);
                              k1146.add(p1125);
                              if (!rt.look(k1146, s1087)) {
                                zf::Acc acc1091(st);
                                for (zf::Arcs it1088(st, t1084); it1088.next();) {
                                  rt.tick();
                                  const zf::Label h1089 = it1088.label;
                                  const zf::S t1090 = it1088.target;
                                  const zf::Path hp1131 = zf::Path::one(h1089);
                                  const zf::Path p1132 = zf::Path::cat(p1130, hp1131);
                                  zf::S s1093;
                                  zf::Key k1145(1644281345);
                                  k1145.add(-209892231);
                                  k1145.add(t1090);
                                  k1145.add(p1132);
                                  k1145.add(p1125);
                                  if (!rt.look(k1145, s1093)) {
                                    zf::Acc acc1097(st);
                                    for (zf::Arcs it1094(st, t1090); it1094.next();) {
                                      rt.tick();
                                      const zf::Label h1095 = it1094.label;
                                      const zf::S t1096 = it1094.target;
                                      const zf::Path hp1133 = zf::Path::one(h1095);
                                      const zf::Path p1134 = zf::Path::cat(p1132, hp1133);
                                      zf::S s1099;
                                      zf::Key k1144(-1347390397);
                                      k1144.add(-1563662892);
                                      k1144.add(t1096);
                                      k1144.add(p1134);
                                      k1144.add(p1125);
                                      if (!rt.look(k1144, s1099)) {
                                        zf::Acc acc1103(st);
                                        for (zf::Arcs it1100(st, t1096); it1100.next();) {
                                          rt.tick();
                                          const zf::Label h1101 = it1100.label;
                                          const zf::S t1102 = it1100.target;
                                          const zf::Path hp1135 = zf::Path::one(h1101);
                                          const zf::Path p1136 = zf::Path::cat(p1134, hp1135);
                                          zf::S s1105;
                                          zf::Key k1143(953721501);
                                          k1143.add(-1640782797);
                                          k1143.add(t1102);
                                          k1143.add(p1136);
                                          k1143.add(p1125);
                                          if (!rt.look(k1143, s1105)) {
                                            zf::Acc acc1109(st);
                                            for (zf::Arcs it1106(st, t1102); it1106.next();) {
                                              rt.tick();
                                              const zf::Label h1107 = it1106.label;
                                              const zf::S t1108 = it1106.target;
                                              const zf::Path hp1137 = zf::Path::one(h1107);
                                              const zf::Path p1138 = zf::Path::cat(p1136, hp1137);
                                              zf::S s1111;
                                              zf::Key k1142(-362155985);
                                              k1142.add(1916374650);
                                              k1142.add(t1108);
                                              k1142.add(p1138);
                                              k1142.add(p1125);
                                              if (!rt.look(k1142, s1111)) {
                                                zf::Acc acc1115(st);
                                                for (zf::Arcs it1112(st, t1108); it1112.next();) {
                                                rt.tick();
                                                const zf::Label h1113 = it1112.label;
                                                const zf::S t1114 = it1112.target;
                                                const zf::Path hp1139 = zf::Path::one(h1113);
                                                const zf::Path p1140 = zf::Path::cat(p1138, hp1139);
                                                const zf::Path p1141 = zf::Path::cat(p1125, p1140);
                                                const zf::S r1116 = zf::mat(st, zf::single(st, p1141));
                                                acc1115.add(r1116);
                                                }
                                                s1111 = acc1115.done();
                                                rt.keep(k1142, s1111);
                                              }
                                              const zf::S r1110 = s1111;
                                              acc1109.add(r1110);
                                            }
                                            s1105 = acc1109.done();
                                            rt.keep(k1143, s1105);
                                          }
                                          const zf::S r1104 = s1105;
                                          acc1103.add(r1104);
                                        }
                                        s1099 = acc1103.done();
                                        rt.keep(k1144, s1099);
                                      }
                                      const zf::S r1098 = s1099;
                                      acc1097.add(r1098);
                                    }
                                    s1093 = acc1097.done();
                                    rt.keep(k1145, s1093);
                                  }
                                  const zf::S r1092 = s1093;
                                  acc1091.add(r1092);
                                }
                                s1087 = acc1091.done();
                                rt.keep(k1146, s1087);
                              }
                              const zf::S r1086 = s1087;
                              acc1085.add(r1086);
                            }
                            s1081 = acc1085.done();
                            rt.keep(k1147, s1081);
                          }
                          const zf::S r1080 = s1081;
                          acc1079.add(r1080);
                        }
                        s1075 = acc1079.done();
                        rt.keep(k1148, s1075);
                      }
                      const zf::S r1074 = s1075;
                      acc1073.add(r1074);
                    }
                    s1069 = acc1073.done();
                    rt.keep(k1149, s1069);
                  }
                  const zf::S r1068 = s1069;
                  acc1067.add(r1068);
                }
                s1063 = acc1067.done();
                rt.keep(k1150, s1063);
              }
              const zf::S r1062 = s1063;
              acc1061.add(r1062);
            }
            s1057 = acc1061.done();
            rt.keep(k1151, s1057);
          }
          const zf::S r1056 = s1057;
          acc1055.add(r1056);
        }
        s1051 = acc1055.done();
        rt.keep(k1152, s1051);
      }
      const zf::S r1050 = s1051;
      acc1049.add(r1050);
    }
    s1045 = acc1049.done();
    rt.keep(k1153, s1045);
  }
  return s1045;
}
static zf::S f1362(zf::Rt& rt, zf::S q1354, const zf::Path& q1357, const zf::Path& q1358, zf::S q1359, zf::S q1360, zf::S q1361) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::S s1363;
  zf::Key k1489(307172528);
  k1489.add(-269494335);
  k1489.add(q1354);
  k1489.add(q1357);
  k1489.add(q1358);
  k1489.add(q1359);
  k1489.add(q1360);
  k1489.add(q1361);
  if (!rt.look(k1489, s1363)) {
    zf::Acc acc1367(st);
    for (zf::Arcs it1364(st, q1354); it1364.next();) {
      rt.tick();
      const zf::Label h1365 = it1364.label;
      const zf::S t1366 = it1364.target;
      zf::Key k1369(307172528);
      k1369.add(269494334);
      k1369.add(h1365);
      k1369.add(t1366);
      k1369.add(q1357);
      k1369.add(q1358);
      k1369.add(q1359);
      k1369.add(q1360);
      k1369.add(q1361);
      zf::S r1368;
      if (!rt.look(k1369, r1368)) {
        const zf::Path hp1377 = zf::Path::one(h1365);
        const zf::Path p1378 = zf::Path::cat(q1357, hp1377);
        zf::S s1370;
        zf::Key k1488(-1375758378);
        k1488.add(-1857932839);
        k1488.add(t1366);
        k1488.add(p1378);
        k1488.add(q1358);
        k1488.add(q1359);
        k1488.add(q1360);
        k1488.add(q1361);
        if (!rt.look(k1488, s1370)) {
          zf::Acc acc1374(st);
          for (zf::Arcs it1371(st, t1366); it1371.next();) {
            rt.tick();
            const zf::Label h1372 = it1371.label;
            const zf::S t1373 = it1371.target;
            zf::Key k1376(-1375758378);
            k1376.add(1857932838);
            k1376.add(h1372);
            k1376.add(t1373);
            k1376.add(p1378);
            k1376.add(q1358);
            k1376.add(q1359);
            k1376.add(q1360);
            k1376.add(q1361);
            zf::S r1375;
            if (!rt.look(k1376, r1375)) {
              const zf::Path hp1386 = zf::Path::one(h1372);
              const zf::Path p1387 = zf::Path::cat(p1378, hp1386);
              zf::S s1379;
              zf::Key k1487(2105377355);
              k1487.add(-1605369701);
              k1487.add(t1373);
              k1487.add(p1387);
              k1487.add(q1358);
              k1487.add(q1359);
              k1487.add(q1360);
              k1487.add(q1361);
              if (!rt.look(k1487, s1379)) {
                zf::Acc acc1383(st);
                for (zf::Arcs it1380(st, t1373); it1380.next();) {
                  rt.tick();
                  const zf::Label h1381 = it1380.label;
                  const zf::S t1382 = it1380.target;
                  zf::Key k1385(2105377355);
                  k1385.add(1605369700);
                  k1385.add(h1381);
                  k1385.add(t1382);
                  k1385.add(p1387);
                  k1385.add(q1358);
                  k1385.add(q1359);
                  k1385.add(q1360);
                  k1385.add(q1361);
                  zf::S r1384;
                  if (!rt.look(k1385, r1384)) {
                    const zf::Path hp1395 = zf::Path::one(h1381);
                    const zf::Path p1396 = zf::Path::cat(p1387, hp1395);
                    zf::S s1388;
                    zf::Key k1486(1567350372);
                    k1486.add(-419262961);
                    k1486.add(t1382);
                    k1486.add(p1396);
                    k1486.add(q1358);
                    k1486.add(q1359);
                    k1486.add(q1360);
                    k1486.add(q1361);
                    if (!rt.look(k1486, s1388)) {
                      zf::Acc acc1392(st);
                      for (zf::Arcs it1389(st, t1382); it1389.next();) {
                        rt.tick();
                        const zf::Label h1390 = it1389.label;
                        const zf::S t1391 = it1389.target;
                        zf::Key k1394(1567350372);
                        k1394.add(419262960);
                        k1394.add(h1390);
                        k1394.add(t1391);
                        k1394.add(p1396);
                        k1394.add(q1358);
                        k1394.add(q1359);
                        k1394.add(q1360);
                        k1394.add(q1361);
                        zf::S r1393;
                        if (!rt.look(k1394, r1393)) {
                          const zf::Path hp1404 = zf::Path::one(h1390);
                          const zf::Path p1405 = zf::Path::cat(p1396, hp1404);
                          const zf::Path p1406 = zf::Path::cat(q1358, p1405);
                          zf::S s1397;
                          zf::Key k1485(-289960758);
                          k1485.add(921304619);
                          k1485.add(t1391);
                          k1485.add(p1406);
                          k1485.add(q1359);
                          k1485.add(q1360);
                          k1485.add(q1361);
                          if (!rt.look(k1485, s1397)) {
                            zf::Acc acc1401(st);
                            for (zf::Arcs it1398(st, t1391); it1398.next();) {
                              rt.tick();
                              const zf::Label h1399 = it1398.label;
                              const zf::S t1400 = it1398.target;
                              zf::Key k1403(-289960758);
                              k1403.add(-921304620);
                              k1403.add(h1399);
                              k1403.add(t1400);
                              k1403.add(p1406);
                              k1403.add(q1359);
                              k1403.add(q1360);
                              k1403.add(q1361);
                              zf::S r1402;
                              if (!rt.look(k1403, r1402)) {
                                const zf::Path hp1414 = zf::Path::one(h1399);
                                zf::S s1407;
                                zf::Key k1484(1075373547);
                                k1484.add(1816857864);
                                k1484.add(t1400);
                                k1484.add(hp1414);
                                k1484.add(p1406);
                                k1484.add(q1359);
                                k1484.add(q1360);
                                k1484.add(q1361);
                                if (!rt.look(k1484, s1407)) {
                                  zf::Acc acc1411(st);
                                  for (zf::Arcs it1408(st, t1400); it1408.next();) {
                                    rt.tick();
                                    const zf::Label h1409 = it1408.label;
                                    const zf::S t1410 = it1408.target;
                                    zf::Key k1413(1075373547);
                                    k1413.add(-1816857865);
                                    k1413.add(h1409);
                                    k1413.add(t1410);
                                    k1413.add(hp1414);
                                    k1413.add(p1406);
                                    k1413.add(q1359);
                                    k1413.add(q1360);
                                    k1413.add(q1361);
                                    zf::S r1412;
                                    if (!rt.look(k1413, r1412)) {
                                      const zf::Path hp1422 = zf::Path::one(h1409);
                                      const zf::Path p1423 = zf::Path::cat(hp1414, hp1422);
                                      zf::S s1415;
                                      zf::Key k1483(1722669927);
                                      k1483.add(-1297683014);
                                      k1483.add(t1410);
                                      k1483.add(p1423);
                                      k1483.add(p1406);
                                      k1483.add(q1359);
                                      k1483.add(q1360);
                                      k1483.add(q1361);
                                      if (!rt.look(k1483, s1415)) {
                                        zf::Acc acc1419(st);
                                        for (zf::Arcs it1416(st, t1410); it1416.next();) {
                                          rt.tick();
                                          const zf::Label h1417 = it1416.label;
                                          const zf::S t1418 = it1416.target;
                                          zf::Key k1421(1722669927);
                                          k1421.add(1297683013);
                                          k1421.add(h1417);
                                          k1421.add(t1418);
                                          k1421.add(p1423);
                                          k1421.add(p1406);
                                          k1421.add(q1359);
                                          k1421.add(q1360);
                                          k1421.add(q1361);
                                          zf::S r1420;
                                          if (!rt.look(k1421, r1420)) {
                                            const zf::Path hp1431 = zf::Path::one(h1417);
                                            const zf::Path p1432 = zf::Path::cat(p1423, hp1431);
                                            zf::S s1424;
                                            zf::Key k1482(1153489610);
                                            k1482.add(-429155536);
                                            k1482.add(t1418);
                                            k1482.add(p1432);
                                            k1482.add(p1406);
                                            k1482.add(q1359);
                                            k1482.add(q1360);
                                            k1482.add(q1361);
                                            if (!rt.look(k1482, s1424)) {
                                              zf::Acc acc1428(st);
                                              for (zf::Arcs it1425(st, t1418); it1425.next();) {
                                                rt.tick();
                                                const zf::Label h1426 = it1425.label;
                                                const zf::S t1427 = it1425.target;
                                                zf::Key k1430(1153489610);
                                                k1430.add(429155535);
                                                k1430.add(h1426);
                                                k1430.add(t1427);
                                                k1430.add(p1432);
                                                k1430.add(p1406);
                                                k1430.add(q1359);
                                                k1430.add(q1360);
                                                k1430.add(q1361);
                                                zf::S r1429;
                                                if (!rt.look(k1430, r1429)) {
                                                const zf::Path hp1440 = zf::Path::one(h1426);
                                                const zf::Path p1441 = zf::Path::cat(p1432, hp1440);
                                                zf::S s1433;
                                                zf::Key k1481(1578160102);
                                                k1481.add(-87776420);
                                                k1481.add(t1427);
                                                k1481.add(p1441);
                                                k1481.add(p1406);
                                                k1481.add(q1359);
                                                k1481.add(q1360);
                                                k1481.add(q1361);
                                                if (!rt.look(k1481, s1433)) {
                                                zf::Acc acc1437(st);
                                                for (zf::Arcs it1434(st, t1427); it1434.next();) {
                                                rt.tick();
                                                const zf::Label h1435 = it1434.label;
                                                const zf::S t1436 = it1434.target;
                                                zf::Key k1439(1578160102);
                                                k1439.add(87776419);
                                                k1439.add(h1435);
                                                k1439.add(t1436);
                                                k1439.add(p1441);
                                                k1439.add(p1406);
                                                k1439.add(q1359);
                                                k1439.add(q1360);
                                                k1439.add(q1361);
                                                zf::S r1438;
                                                if (!rt.look(k1439, r1438)) {
                                                const zf::Path hp1449 = zf::Path::one(h1435);
                                                const zf::Path p1450 = zf::Path::cat(p1441, hp1449);
                                                zf::S s1442;
                                                zf::Key k1480(-1880945039);
                                                k1480.add(572308222);
                                                k1480.add(t1436);
                                                k1480.add(p1450);
                                                k1480.add(p1406);
                                                k1480.add(q1359);
                                                k1480.add(q1360);
                                                k1480.add(q1361);
                                                if (!rt.look(k1480, s1442)) {
                                                zf::Acc acc1446(st);
                                                for (zf::Arcs it1443(st, t1436); it1443.next();) {
                                                rt.tick();
                                                const zf::Label h1444 = it1443.label;
                                                const zf::S t1445 = it1443.target;
                                                zf::Key k1448(-1880945039);
                                                k1448.add(-572308223);
                                                k1448.add(h1444);
                                                k1448.add(t1445);
                                                k1448.add(p1450);
                                                k1448.add(p1406);
                                                k1448.add(q1359);
                                                k1448.add(q1360);
                                                k1448.add(q1361);
                                                zf::S r1447;
                                                if (!rt.look(k1448, r1447)) {
                                                const zf::Path hp1458 = zf::Path::one(h1444);
                                                const zf::Path p1459 = zf::Path::cat(p1450, hp1458);
                                                zf::S s1451;
                                                zf::Key k1479(625701130);
                                                k1479.add(1508941883);
                                                k1479.add(t1445);
                                                k1479.add(p1459);
                                                k1479.add(p1406);
                                                k1479.add(q1359);
                                                k1479.add(q1360);
                                                k1479.add(q1361);
                                                if (!rt.look(k1479, s1451)) {
                                                zf::Acc acc1455(st);
                                                for (zf::Arcs it1452(st, t1445); it1452.next();) {
                                                rt.tick();
                                                const zf::Label h1453 = it1452.label;
                                                const zf::S t1454 = it1452.target;
                                                zf::Key k1457(625701130);
                                                k1457.add(-1508941884);
                                                k1457.add(h1453);
                                                k1457.add(t1454);
                                                k1457.add(p1459);
                                                k1457.add(p1406);
                                                k1457.add(q1359);
                                                k1457.add(q1360);
                                                k1457.add(q1361);
                                                zf::S r1456;
                                                if (!rt.look(k1457, r1456)) {
                                                const zf::Path hp1467 = zf::Path::one(h1453);
                                                const zf::Path p1468 = zf::Path::cat(p1459, hp1467);
                                                zf::S s1460;
                                                zf::Key k1478(-1892442806);
                                                k1478.add(-1821157520);
                                                k1478.add(t1454);
                                                k1478.add(p1468);
                                                k1478.add(p1406);
                                                k1478.add(q1359);
                                                k1478.add(q1360);
                                                k1478.add(q1361);
                                                if (!rt.look(k1478, s1460)) {
                                                zf::Acc acc1464(st);
                                                for (zf::Arcs it1461(st, t1454); it1461.next();) {
                                                rt.tick();
                                                const zf::Label h1462 = it1461.label;
                                                const zf::S t1463 = it1461.target;
                                                zf::Key k1466(-1892442806);
                                                k1466.add(1821157519);
                                                k1466.add(h1462);
                                                k1466.add(t1463);
                                                k1466.add(p1468);
                                                k1466.add(p1406);
                                                k1466.add(q1359);
                                                k1466.add(q1360);
                                                k1466.add(q1361);
                                                zf::S r1465;
                                                if (!rt.look(k1466, r1465)) {
                                                const zf::Path hp1469 = zf::Path::one(h1462);
                                                const zf::Path p1470 = zf::Path::cat(p1468, hp1469);
                                                const zf::Path p1471 = zf::Path::cat(p1406, p1470);
                                                const zf::S s1472 = zf::mat(st, zf::single(st, p1471));
                                                const zf::S s1473 = r1(rt, q1359, q1360, s1472);
                                                const zf::S s1474 = r1(rt, q1361, q1360, s1472);
                                                const zf::S s1475 = r0(rt, q1359, q1361, zf::mat(st, zf::sub(zf::base(s1473), zf::base(s1474))));
                                                const zf::S s1476 = r0(rt, q1359, q1361, zf::mat(st, zf::sub(zf::base(s1474), zf::base(s1473))));
                                                const zf::S s1477 = r0(rt, q1359, q1361, zf::mat(st, zf::sub(zf::sub(zf::base(q1360), zf::base(s1473)), zf::base(s1474))));
                                                  r1465 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::sub(zf::inter(zf::base(s1473), zf::base(s1474)), zf::base(s1472)), p1471)), s1475, s1476, s1477}));
                                                  rt.keep(k1466, r1465);
                                                }
                                                acc1464.add(r1465);
                                                }
                                                s1460 = acc1464.done();
                                                  rt.keep(k1478, s1460);
                                                }
                                                  r1456 = s1460;
                                                  rt.keep(k1457, r1456);
                                                }
                                                acc1455.add(r1456);
                                                }
                                                s1451 = acc1455.done();
                                                  rt.keep(k1479, s1451);
                                                }
                                                  r1447 = s1451;
                                                  rt.keep(k1448, r1447);
                                                }
                                                acc1446.add(r1447);
                                                }
                                                s1442 = acc1446.done();
                                                  rt.keep(k1480, s1442);
                                                }
                                                  r1438 = s1442;
                                                  rt.keep(k1439, r1438);
                                                }
                                                acc1437.add(r1438);
                                                }
                                                s1433 = acc1437.done();
                                                  rt.keep(k1481, s1433);
                                                }
                                                  r1429 = s1433;
                                                  rt.keep(k1430, r1429);
                                                }
                                                acc1428.add(r1429);
                                              }
                                              s1424 = acc1428.done();
                                              rt.keep(k1482, s1424);
                                            }
                                            r1420 = s1424;
                                            rt.keep(k1421, r1420);
                                          }
                                          acc1419.add(r1420);
                                        }
                                        s1415 = acc1419.done();
                                        rt.keep(k1483, s1415);
                                      }
                                      r1412 = s1415;
                                      rt.keep(k1413, r1412);
                                    }
                                    acc1411.add(r1412);
                                  }
                                  s1407 = acc1411.done();
                                  rt.keep(k1484, s1407);
                                }
                                r1402 = s1407;
                                rt.keep(k1403, r1402);
                              }
                              acc1401.add(r1402);
                            }
                            s1397 = acc1401.done();
                            rt.keep(k1485, s1397);
                          }
                          r1393 = s1397;
                          rt.keep(k1394, r1393);
                        }
                        acc1392.add(r1393);
                      }
                      s1388 = acc1392.done();
                      rt.keep(k1486, s1388);
                    }
                    r1384 = s1388;
                    rt.keep(k1385, r1384);
                  }
                  acc1383.add(r1384);
                }
                s1379 = acc1383.done();
                rt.keep(k1487, s1379);
              }
              r1375 = s1379;
              rt.keep(k1376, r1375);
            }
            acc1374.add(r1375);
          }
          s1370 = acc1374.done();
          rt.keep(k1488, s1370);
        }
        r1368 = s1370;
        rt.keep(k1369, r1368);
      }
      acc1367.add(r1368);
    }
    s1363 = acc1367.done();
    rt.keep(k1489, s1363);
  }
  return s1363;
}
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1175(-1);
  k1175.add(b0);
  k1175.add(b1);
  k1175.add(b2);
  zf::S res1176;
  if (rt.look(k1175, res1176)) return res1176;
  const zf::S s1178 = st.range(b2, 1, 2);
  zf::S s1177;
  {
    zf::Acc acc1182(st);
    for (zf::Arcs it1179(st, s1178); it1179.next();) {
      rt.tick();
      const zf::Label h1180 = it1179.label;
      const zf::S t1181 = it1179.target;
      zf::Key k1184(-1801906009);
      k1184.add(847431411);
      k1184.add(h1180);
      k1184.add(t1181);
      k1184.add(b0);
      k1184.add(b2);
      k1184.add(b1);
      zf::S r1183;
      if (!rt.look(k1184, r1183)) {
        const zf::Path hp1192 = zf::Path::one(h1180);
        zf::S s1185;
        zf::Key k1509(1931806312);
        k1509.add(-1904670402);
        k1509.add(t1181);
        k1509.add(hp1192);
        k1509.add(b0);
        k1509.add(b2);
        k1509.add(b1);
        if (!rt.look(k1509, s1185)) {
          zf::Acc acc1189(st);
          for (zf::Arcs it1186(st, t1181); it1186.next();) {
            rt.tick();
            const zf::Label h1187 = it1186.label;
            const zf::S t1188 = it1186.target;
            zf::Key k1191(1931806312);
            k1191.add(1904670401);
            k1191.add(h1187);
            k1191.add(t1188);
            k1191.add(hp1192);
            k1191.add(b0);
            k1191.add(b2);
            k1191.add(b1);
            zf::S r1190;
            if (!rt.look(k1191, r1190)) {
              const zf::Path hp1200 = zf::Path::one(h1187);
              const zf::Path p1201 = zf::Path::cat(hp1192, hp1200);
              zf::S s1193;
              zf::Key k1508(-939911185);
              k1508.add(-1756758819);
              k1508.add(t1188);
              k1508.add(p1201);
              k1508.add(b0);
              k1508.add(b2);
              k1508.add(b1);
              if (!rt.look(k1508, s1193)) {
                zf::Acc acc1197(st);
                for (zf::Arcs it1194(st, t1188); it1194.next();) {
                  rt.tick();
                  const zf::Label h1195 = it1194.label;
                  const zf::S t1196 = it1194.target;
                  zf::Key k1199(-939911185);
                  k1199.add(1756758818);
                  k1199.add(h1195);
                  k1199.add(t1196);
                  k1199.add(p1201);
                  k1199.add(b0);
                  k1199.add(b2);
                  k1199.add(b1);
                  zf::S r1198;
                  if (!rt.look(k1199, r1198)) {
                    const zf::Path hp1209 = zf::Path::one(h1195);
                    const zf::Path p1210 = zf::Path::cat(p1201, hp1209);
                    zf::S s1202;
                    zf::Key k1507(-1734168684);
                    k1507.add(1089700874);
                    k1507.add(t1196);
                    k1507.add(p1210);
                    k1507.add(b0);
                    k1507.add(b2);
                    k1507.add(b1);
                    if (!rt.look(k1507, s1202)) {
                      zf::Acc acc1206(st);
                      for (zf::Arcs it1203(st, t1196); it1203.next();) {
                        rt.tick();
                        const zf::Label h1204 = it1203.label;
                        const zf::S t1205 = it1203.target;
                        zf::Key k1208(-1734168684);
                        k1208.add(-1089700875);
                        k1208.add(h1204);
                        k1208.add(t1205);
                        k1208.add(p1210);
                        k1208.add(b0);
                        k1208.add(b2);
                        k1208.add(b1);
                        zf::S r1207;
                        if (!rt.look(k1208, r1207)) {
                          const zf::Path hp1218 = zf::Path::one(h1204);
                          const zf::Path p1219 = zf::Path::cat(p1210, hp1218);
                          zf::S s1211;
                          zf::Key k1506(-1409735721);
                          k1506.add(550704527);
                          k1506.add(t1205);
                          k1506.add(p1219);
                          k1506.add(b0);
                          k1506.add(b2);
                          k1506.add(b1);
                          if (!rt.look(k1506, s1211)) {
                            zf::Acc acc1215(st);
                            for (zf::Arcs it1212(st, t1205); it1212.next();) {
                              rt.tick();
                              const zf::Label h1213 = it1212.label;
                              const zf::S t1214 = it1212.target;
                              zf::Key k1217(-1409735721);
                              k1217.add(-550704528);
                              k1217.add(h1213);
                              k1217.add(t1214);
                              k1217.add(p1219);
                              k1217.add(b0);
                              k1217.add(b2);
                              k1217.add(b1);
                              zf::S r1216;
                              if (!rt.look(k1217, r1216)) {
                                const zf::Path hp1227 = zf::Path::one(h1213);
                                const zf::Path p1228 = zf::Path::cat(p1219, hp1227);
                                zf::S s1220;
                                zf::Key k1505(-706775644);
                                k1505.add(-396887075);
                                k1505.add(t1214);
                                k1505.add(p1228);
                                k1505.add(b0);
                                k1505.add(b2);
                                k1505.add(b1);
                                if (!rt.look(k1505, s1220)) {
                                  zf::Acc acc1224(st);
                                  for (zf::Arcs it1221(st, t1214); it1221.next();) {
                                    rt.tick();
                                    const zf::Label h1222 = it1221.label;
                                    const zf::S t1223 = it1221.target;
                                    zf::Key k1226(-706775644);
                                    k1226.add(396887074);
                                    k1226.add(h1222);
                                    k1226.add(t1223);
                                    k1226.add(p1228);
                                    k1226.add(b0);
                                    k1226.add(b2);
                                    k1226.add(b1);
                                    zf::S r1225;
                                    if (!rt.look(k1226, r1225)) {
                                      const zf::Path hp1236 = zf::Path::one(h1222);
                                      const zf::Path p1237 = zf::Path::cat(p1228, hp1236);
                                      zf::S s1229;
                                      zf::Key k1504(-63463101);
                                      k1504.add(-1576725083);
                                      k1504.add(t1223);
                                      k1504.add(p1237);
                                      k1504.add(b0);
                                      k1504.add(b2);
                                      k1504.add(b1);
                                      if (!rt.look(k1504, s1229)) {
                                        zf::Acc acc1233(st);
                                        for (zf::Arcs it1230(st, t1223); it1230.next();) {
                                          rt.tick();
                                          const zf::Label h1231 = it1230.label;
                                          const zf::S t1232 = it1230.target;
                                          zf::Key k1235(-63463101);
                                          k1235.add(1576725082);
                                          k1235.add(h1231);
                                          k1235.add(t1232);
                                          k1235.add(p1237);
                                          k1235.add(b0);
                                          k1235.add(b2);
                                          k1235.add(b1);
                                          zf::S r1234;
                                          if (!rt.look(k1235, r1234)) {
                                            const zf::Path hp1245 = zf::Path::one(h1231);
                                            const zf::Path p1246 = zf::Path::cat(p1237, hp1245);
                                            zf::S s1238;
                                            zf::Key k1503(1108683556);
                                            k1503.add(909122277);
                                            k1503.add(t1232);
                                            k1503.add(p1246);
                                            k1503.add(b0);
                                            k1503.add(b2);
                                            k1503.add(b1);
                                            if (!rt.look(k1503, s1238)) {
                                              zf::Acc acc1242(st);
                                              for (zf::Arcs it1239(st, t1232); it1239.next();) {
                                                rt.tick();
                                                const zf::Label h1240 = it1239.label;
                                                const zf::S t1241 = it1239.target;
                                                zf::Key k1244(1108683556);
                                                k1244.add(-909122278);
                                                k1244.add(h1240);
                                                k1244.add(t1241);
                                                k1244.add(p1246);
                                                k1244.add(b0);
                                                k1244.add(b2);
                                                k1244.add(b1);
                                                zf::S r1243;
                                                if (!rt.look(k1244, r1243)) {
                                                const zf::Path hp1254 = zf::Path::one(h1240);
                                                const zf::Path p1255 = zf::Path::cat(p1246, hp1254);
                                                zf::S s1247;
                                                zf::Key k1502(-27856940);
                                                k1502.add(361773548);
                                                k1502.add(t1241);
                                                k1502.add(p1255);
                                                k1502.add(b0);
                                                k1502.add(b2);
                                                k1502.add(b1);
                                                if (!rt.look(k1502, s1247)) {
                                                zf::Acc acc1251(st);
                                                for (zf::Arcs it1248(st, t1241); it1248.next();) {
                                                rt.tick();
                                                const zf::Label h1249 = it1248.label;
                                                const zf::S t1250 = it1248.target;
                                                zf::Key k1253(-27856940);
                                                k1253.add(-361773549);
                                                k1253.add(h1249);
                                                k1253.add(t1250);
                                                k1253.add(p1255);
                                                k1253.add(b0);
                                                k1253.add(b2);
                                                k1253.add(b1);
                                                zf::S r1252;
                                                if (!rt.look(k1253, r1252)) {
                                                const zf::Path hp1263 = zf::Path::one(h1249);
                                                zf::S s1256;
                                                zf::Key k1501(436543940);
                                                k1501.add(459324794);
                                                k1501.add(t1250);
                                                k1501.add(hp1263);
                                                k1501.add(p1255);
                                                k1501.add(b0);
                                                k1501.add(b2);
                                                k1501.add(b1);
                                                if (!rt.look(k1501, s1256)) {
                                                zf::Acc acc1260(st);
                                                for (zf::Arcs it1257(st, t1250); it1257.next();) {
                                                rt.tick();
                                                const zf::Label h1258 = it1257.label;
                                                const zf::S t1259 = it1257.target;
                                                zf::Key k1262(436543940);
                                                k1262.add(-459324795);
                                                k1262.add(h1258);
                                                k1262.add(t1259);
                                                k1262.add(hp1263);
                                                k1262.add(p1255);
                                                k1262.add(b0);
                                                k1262.add(b2);
                                                k1262.add(b1);
                                                zf::S r1261;
                                                if (!rt.look(k1262, r1261)) {
                                                const zf::Path hp1271 = zf::Path::one(h1258);
                                                const zf::Path p1272 = zf::Path::cat(hp1263, hp1271);
                                                zf::S s1264;
                                                zf::Key k1500(632002359);
                                                k1500.add(-1585287646);
                                                k1500.add(t1259);
                                                k1500.add(p1272);
                                                k1500.add(p1255);
                                                k1500.add(b0);
                                                k1500.add(b2);
                                                k1500.add(b1);
                                                if (!rt.look(k1500, s1264)) {
                                                zf::Acc acc1268(st);
                                                for (zf::Arcs it1265(st, t1259); it1265.next();) {
                                                rt.tick();
                                                const zf::Label h1266 = it1265.label;
                                                const zf::S t1267 = it1265.target;
                                                zf::Key k1270(632002359);
                                                k1270.add(1585287645);
                                                k1270.add(h1266);
                                                k1270.add(t1267);
                                                k1270.add(p1272);
                                                k1270.add(p1255);
                                                k1270.add(b0);
                                                k1270.add(b2);
                                                k1270.add(b1);
                                                zf::S r1269;
                                                if (!rt.look(k1270, r1269)) {
                                                const zf::Path hp1280 = zf::Path::one(h1266);
                                                const zf::Path p1281 = zf::Path::cat(p1272, hp1280);
                                                zf::S s1273;
                                                zf::Key k1499(-1567095849);
                                                k1499.add(1678326938);
                                                k1499.add(t1267);
                                                k1499.add(p1281);
                                                k1499.add(p1255);
                                                k1499.add(b0);
                                                k1499.add(b2);
                                                k1499.add(b1);
                                                if (!rt.look(k1499, s1273)) {
                                                zf::Acc acc1277(st);
                                                for (zf::Arcs it1274(st, t1267); it1274.next();) {
                                                rt.tick();
                                                const zf::Label h1275 = it1274.label;
                                                const zf::S t1276 = it1274.target;
                                                zf::Key k1279(-1567095849);
                                                k1279.add(-1678326939);
                                                k1279.add(h1275);
                                                k1279.add(t1276);
                                                k1279.add(p1281);
                                                k1279.add(p1255);
                                                k1279.add(b0);
                                                k1279.add(b2);
                                                k1279.add(b1);
                                                zf::S r1278;
                                                if (!rt.look(k1279, r1278)) {
                                                const zf::Path hp1289 = zf::Path::one(h1275);
                                                const zf::Path p1290 = zf::Path::cat(p1281, hp1289);
                                                zf::S s1282;
                                                zf::Key k1498(-1564850844);
                                                k1498.add(-2137381204);
                                                k1498.add(t1276);
                                                k1498.add(p1290);
                                                k1498.add(p1255);
                                                k1498.add(b0);
                                                k1498.add(b2);
                                                k1498.add(b1);
                                                if (!rt.look(k1498, s1282)) {
                                                zf::Acc acc1286(st);
                                                for (zf::Arcs it1283(st, t1276); it1283.next();) {
                                                rt.tick();
                                                const zf::Label h1284 = it1283.label;
                                                const zf::S t1285 = it1283.target;
                                                zf::Key k1288(-1564850844);
                                                k1288.add(2137381203);
                                                k1288.add(h1284);
                                                k1288.add(t1285);
                                                k1288.add(p1290);
                                                k1288.add(p1255);
                                                k1288.add(b0);
                                                k1288.add(b2);
                                                k1288.add(b1);
                                                zf::S r1287;
                                                if (!rt.look(k1288, r1287)) {
                                                const zf::Path hp1298 = zf::Path::one(h1284);
                                                const zf::Path p1299 = zf::Path::cat(p1290, hp1298);
                                                zf::S s1291;
                                                zf::Key k1497(-1042996943);
                                                k1497.add(135837114);
                                                k1497.add(t1285);
                                                k1497.add(p1299);
                                                k1497.add(p1255);
                                                k1497.add(b0);
                                                k1497.add(b2);
                                                k1497.add(b1);
                                                if (!rt.look(k1497, s1291)) {
                                                zf::Acc acc1295(st);
                                                for (zf::Arcs it1292(st, t1285); it1292.next();) {
                                                rt.tick();
                                                const zf::Label h1293 = it1292.label;
                                                const zf::S t1294 = it1292.target;
                                                zf::Key k1297(-1042996943);
                                                k1297.add(-135837115);
                                                k1297.add(h1293);
                                                k1297.add(t1294);
                                                k1297.add(p1299);
                                                k1297.add(p1255);
                                                k1297.add(b0);
                                                k1297.add(b2);
                                                k1297.add(b1);
                                                zf::S r1296;
                                                if (!rt.look(k1297, r1296)) {
                                                const zf::Path hp1307 = zf::Path::one(h1293);
                                                const zf::Path p1308 = zf::Path::cat(p1299, hp1307);
                                                zf::S s1300;
                                                zf::Key k1496(1148386947);
                                                k1496.add(-115648194);
                                                k1496.add(t1294);
                                                k1496.add(p1308);
                                                k1496.add(p1255);
                                                k1496.add(b0);
                                                k1496.add(b2);
                                                k1496.add(b1);
                                                if (!rt.look(k1496, s1300)) {
                                                zf::Acc acc1304(st);
                                                for (zf::Arcs it1301(st, t1294); it1301.next();) {
                                                rt.tick();
                                                const zf::Label h1302 = it1301.label;
                                                const zf::S t1303 = it1301.target;
                                                zf::Key k1306(1148386947);
                                                k1306.add(115648193);
                                                k1306.add(h1302);
                                                k1306.add(t1303);
                                                k1306.add(p1308);
                                                k1306.add(p1255);
                                                k1306.add(b0);
                                                k1306.add(b2);
                                                k1306.add(b1);
                                                zf::S r1305;
                                                if (!rt.look(k1306, r1305)) {
                                                const zf::Path hp1316 = zf::Path::one(h1302);
                                                const zf::Path p1317 = zf::Path::cat(p1308, hp1316);
                                                zf::S s1309;
                                                zf::Key k1495(230619525);
                                                k1495.add(1133302936);
                                                k1495.add(t1303);
                                                k1495.add(p1317);
                                                k1495.add(p1255);
                                                k1495.add(b0);
                                                k1495.add(b2);
                                                k1495.add(b1);
                                                if (!rt.look(k1495, s1309)) {
                                                zf::Acc acc1313(st);
                                                for (zf::Arcs it1310(st, t1303); it1310.next();) {
                                                rt.tick();
                                                const zf::Label h1311 = it1310.label;
                                                const zf::S t1312 = it1310.target;
                                                zf::Key k1315(230619525);
                                                k1315.add(-1133302937);
                                                k1315.add(h1311);
                                                k1315.add(t1312);
                                                k1315.add(p1317);
                                                k1315.add(p1255);
                                                k1315.add(b0);
                                                k1315.add(b2);
                                                k1315.add(b1);
                                                zf::S r1314;
                                                if (!rt.look(k1315, r1314)) {
                                                const zf::Path hp1325 = zf::Path::one(h1311);
                                                const zf::Path p1326 = zf::Path::cat(p1317, hp1325);
                                                const zf::Path p1327 = zf::Path::cat(p1255, p1326);
                                                zf::S s1318;
                                                zf::Key k1494(60956394);
                                                k1494.add(783995872);
                                                k1494.add(t1312);
                                                k1494.add(p1327);
                                                k1494.add(b0);
                                                k1494.add(b2);
                                                k1494.add(b1);
                                                if (!rt.look(k1494, s1318)) {
                                                zf::Acc acc1322(st);
                                                for (zf::Arcs it1319(st, t1312); it1319.next();) {
                                                rt.tick();
                                                const zf::Label h1320 = it1319.label;
                                                const zf::S t1321 = it1319.target;
                                                zf::Key k1324(60956394);
                                                k1324.add(-783995873);
                                                k1324.add(h1320);
                                                k1324.add(t1321);
                                                k1324.add(p1327);
                                                k1324.add(b0);
                                                k1324.add(b2);
                                                k1324.add(b1);
                                                zf::S r1323;
                                                if (!rt.look(k1324, r1323)) {
                                                const zf::Path hp1335 = zf::Path::one(h1320);
                                                zf::S s1328;
                                                zf::Key k1493(1166278076);
                                                k1493.add(-1155133535);
                                                k1493.add(t1321);
                                                k1493.add(hp1335);
                                                k1493.add(p1327);
                                                k1493.add(b0);
                                                k1493.add(b2);
                                                k1493.add(b1);
                                                if (!rt.look(k1493, s1328)) {
                                                zf::Acc acc1332(st);
                                                for (zf::Arcs it1329(st, t1321); it1329.next();) {
                                                rt.tick();
                                                const zf::Label h1330 = it1329.label;
                                                const zf::S t1331 = it1329.target;
                                                zf::Key k1334(1166278076);
                                                k1334.add(1155133534);
                                                k1334.add(h1330);
                                                k1334.add(t1331);
                                                k1334.add(hp1335);
                                                k1334.add(p1327);
                                                k1334.add(b0);
                                                k1334.add(b2);
                                                k1334.add(b1);
                                                zf::S r1333;
                                                if (!rt.look(k1334, r1333)) {
                                                const zf::Path hp1343 = zf::Path::one(h1330);
                                                const zf::Path p1344 = zf::Path::cat(hp1335, hp1343);
                                                zf::S s1336;
                                                zf::Key k1492(-713298541);
                                                k1492.add(-72037593);
                                                k1492.add(t1331);
                                                k1492.add(p1344);
                                                k1492.add(p1327);
                                                k1492.add(b0);
                                                k1492.add(b2);
                                                k1492.add(b1);
                                                if (!rt.look(k1492, s1336)) {
                                                zf::Acc acc1340(st);
                                                for (zf::Arcs it1337(st, t1331); it1337.next();) {
                                                rt.tick();
                                                const zf::Label h1338 = it1337.label;
                                                const zf::S t1339 = it1337.target;
                                                zf::Key k1342(-713298541);
                                                k1342.add(72037592);
                                                k1342.add(h1338);
                                                k1342.add(t1339);
                                                k1342.add(p1344);
                                                k1342.add(p1327);
                                                k1342.add(b0);
                                                k1342.add(b2);
                                                k1342.add(b1);
                                                zf::S r1341;
                                                if (!rt.look(k1342, r1341)) {
                                                const zf::Path hp1352 = zf::Path::one(h1338);
                                                const zf::Path p1353 = zf::Path::cat(p1344, hp1352);
                                                zf::S s1345;
                                                zf::Key k1491(971905129);
                                                k1491.add(991773603);
                                                k1491.add(t1339);
                                                k1491.add(p1353);
                                                k1491.add(p1327);
                                                k1491.add(b0);
                                                k1491.add(b2);
                                                k1491.add(b1);
                                                if (!rt.look(k1491, s1345)) {
                                                zf::Acc acc1349(st);
                                                for (zf::Arcs it1346(st, t1339); it1346.next();) {
                                                rt.tick();
                                                const zf::Label h1347 = it1346.label;
                                                const zf::S t1348 = it1346.target;
                                                zf::Key k1351(971905129);
                                                k1351.add(-991773604);
                                                k1351.add(h1347);
                                                k1351.add(t1348);
                                                k1351.add(p1353);
                                                k1351.add(p1327);
                                                k1351.add(b0);
                                                k1351.add(b2);
                                                k1351.add(b1);
                                                zf::S r1350;
                                                if (!rt.look(k1351, r1350)) {
                                                const zf::Path hp1355 = zf::Path::one(h1347);
                                                const zf::Path p1356 = zf::Path::cat(p1353, hp1355);
                                                const zf::S s1490 = f1362(rt, t1348, p1356, p1327, b0, b2, b1);
                                                  r1350 = s1490;
                                                  rt.keep(k1351, r1350);
                                                }
                                                acc1349.add(r1350);
                                                }
                                                s1345 = acc1349.done();
                                                  rt.keep(k1491, s1345);
                                                }
                                                  r1341 = s1345;
                                                  rt.keep(k1342, r1341);
                                                }
                                                acc1340.add(r1341);
                                                }
                                                s1336 = acc1340.done();
                                                  rt.keep(k1492, s1336);
                                                }
                                                  r1333 = s1336;
                                                  rt.keep(k1334, r1333);
                                                }
                                                acc1332.add(r1333);
                                                }
                                                s1328 = acc1332.done();
                                                  rt.keep(k1493, s1328);
                                                }
                                                  r1323 = s1328;
                                                  rt.keep(k1324, r1323);
                                                }
                                                acc1322.add(r1323);
                                                }
                                                s1318 = acc1322.done();
                                                  rt.keep(k1494, s1318);
                                                }
                                                  r1314 = s1318;
                                                  rt.keep(k1315, r1314);
                                                }
                                                acc1313.add(r1314);
                                                }
                                                s1309 = acc1313.done();
                                                  rt.keep(k1495, s1309);
                                                }
                                                  r1305 = s1309;
                                                  rt.keep(k1306, r1305);
                                                }
                                                acc1304.add(r1305);
                                                }
                                                s1300 = acc1304.done();
                                                  rt.keep(k1496, s1300);
                                                }
                                                  r1296 = s1300;
                                                  rt.keep(k1297, r1296);
                                                }
                                                acc1295.add(r1296);
                                                }
                                                s1291 = acc1295.done();
                                                  rt.keep(k1497, s1291);
                                                }
                                                  r1287 = s1291;
                                                  rt.keep(k1288, r1287);
                                                }
                                                acc1286.add(r1287);
                                                }
                                                s1282 = acc1286.done();
                                                  rt.keep(k1498, s1282);
                                                }
                                                  r1278 = s1282;
                                                  rt.keep(k1279, r1278);
                                                }
                                                acc1277.add(r1278);
                                                }
                                                s1273 = acc1277.done();
                                                  rt.keep(k1499, s1273);
                                                }
                                                  r1269 = s1273;
                                                  rt.keep(k1270, r1269);
                                                }
                                                acc1268.add(r1269);
                                                }
                                                s1264 = acc1268.done();
                                                  rt.keep(k1500, s1264);
                                                }
                                                  r1261 = s1264;
                                                  rt.keep(k1262, r1261);
                                                }
                                                acc1260.add(r1261);
                                                }
                                                s1256 = acc1260.done();
                                                  rt.keep(k1501, s1256);
                                                }
                                                  r1252 = s1256;
                                                  rt.keep(k1253, r1252);
                                                }
                                                acc1251.add(r1252);
                                                }
                                                s1247 = acc1251.done();
                                                  rt.keep(k1502, s1247);
                                                }
                                                  r1243 = s1247;
                                                  rt.keep(k1244, r1243);
                                                }
                                                acc1242.add(r1243);
                                              }
                                              s1238 = acc1242.done();
                                              rt.keep(k1503, s1238);
                                            }
                                            r1234 = s1238;
                                            rt.keep(k1235, r1234);
                                          }
                                          acc1233.add(r1234);
                                        }
                                        s1229 = acc1233.done();
                                        rt.keep(k1504, s1229);
                                      }
                                      r1225 = s1229;
                                      rt.keep(k1226, r1225);
                                    }
                                    acc1224.add(r1225);
                                  }
                                  s1220 = acc1224.done();
                                  rt.keep(k1505, s1220);
                                }
                                r1216 = s1220;
                                rt.keep(k1217, r1216);
                              }
                              acc1215.add(r1216);
                            }
                            s1211 = acc1215.done();
                            rt.keep(k1506, s1211);
                          }
                          r1207 = s1211;
                          rt.keep(k1208, r1207);
                        }
                        acc1206.add(r1207);
                      }
                      s1202 = acc1206.done();
                      rt.keep(k1507, s1202);
                    }
                    r1198 = s1202;
                    rt.keep(k1199, r1198);
                  }
                  acc1197.add(r1198);
                }
                s1193 = acc1197.done();
                rt.keep(k1508, s1193);
              }
              r1190 = s1193;
              rt.keep(k1191, r1190);
            }
            acc1189.add(r1190);
          }
          s1185 = acc1189.done();
          rt.keep(k1509, s1185);
        }
        r1183 = s1185;
        rt.keep(k1184, r1183);
      }
      acc1182.add(r1183);
    }
    s1177 = acc1182.done();
  }
  res1176 = s1177;
  rt.keep(k1175, res1176);
  return res1176;
}
static zf::S r1(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  const zf::Path* K = rt.consts.data();
  const zf::S* L = rt.lits.data();
  zf::Frame fr(rt);
  zf::Key k1510(-2);
  k1510.add(b0);
  k1510.add(b1);
  k1510.add(b2);
  zf::S res1511;
  if (rt.look(k1510, res1511)) return res1511;
  zf::S s1512;
  {
    zf::S cur1513 = b2;
    for (;;) {
      rt.tick();
      const zf::S nx1514 = st.uni(cur1513, zf::mat(st, zf::inter(zf::uni(zf::base(cur1513), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(b0), zf::inter(zf::base(cur1513), zf::base(b1)))))))))))))))))))))))))))))))))))), zf::base(b1))));
      if (nx1514 == cur1513) break;
      cur1513 = nx1514;
    }
    s1512 = cur1513;
  }
  res1511 = s1512;
  rt.keep(k1510, res1511);
  return res1511;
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
      const zf::Path hp131 = zf::Path::one(h4);
      zf::S s8;
      zf::Key k591(1777023691);
      k591.add(1192588020);
      k591.add(t5);
      k591.add(hp131);
      if (!rt.look(k591, s8)) {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp132 = zf::Path::one(h10);
          const zf::Path p133 = zf::Path::cat(hp131, hp132);
          zf::S s14;
          zf::Key k590(-686800134);
          k590.add(-6849423);
          k590.add(t11);
          k590.add(p133);
          if (!rt.look(k590, s14)) {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp134 = zf::Path::one(h16);
              const zf::Path p135 = zf::Path::cat(p133, hp134);
              zf::S s20;
              zf::Key k589(122475684);
              k589.add(-603224174);
              k589.add(t17);
              k589.add(p135);
              if (!rt.look(k589, s20)) {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp136 = zf::Path::one(h22);
                  const zf::Path p137 = zf::Path::cat(p135, hp136);
                  zf::S s26;
                  zf::Key k588(-73603927);
                  k588.add(204137215);
                  k588.add(t23);
                  k588.add(p137);
                  if (!rt.look(k588, s26)) {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp138 = zf::Path::one(h28);
                      const zf::Path p139 = zf::Path::cat(p137, hp138);
                      zf::S s32;
                      zf::Key k587(554349308);
                      k587.add(983590948);
                      k587.add(t29);
                      k587.add(p139);
                      if (!rt.look(k587, s32)) {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp140 = zf::Path::one(h34);
                          const zf::Path p141 = zf::Path::cat(p139, hp140);
                          zf::S s38;
                          zf::Key k586(-876111768);
                          k586.add(-260871059);
                          k586.add(t35);
                          k586.add(p141);
                          if (!rt.look(k586, s38)) {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp142 = zf::Path::one(h40);
                              const zf::Path p143 = zf::Path::cat(p141, hp142);
                              zf::S s44;
                              zf::Key k585(1114738381);
                              k585.add(2013075094);
                              k585.add(t41);
                              k585.add(p143);
                              if (!rt.look(k585, s44)) {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp144 = zf::Path::one(h46);
                                  const zf::Path p145 = zf::Path::cat(p143, hp144);
                                  zf::S s50;
                                  zf::Key k584(-1334976059);
                                  k584.add(-991441381);
                                  k584.add(t47);
                                  k584.add(p145);
                                  if (!rt.look(k584, s50)) {
                                    zf::Acc acc54(st);
                                    for (zf::Arcs it51(st, t47); it51.next();) {
                                      rt.tick();
                                      const zf::Label h52 = it51.label;
                                      const zf::S t53 = it51.target;
                                      const zf::Path hp146 = zf::Path::one(h52);
                                      zf::S s56;
                                      zf::Key k583(781667037);
                                      k583.add(479066231);
                                      k583.add(t53);
                                      k583.add(hp146);
                                      k583.add(p145);
                                      if (!rt.look(k583, s56)) {
                                        zf::Acc acc60(st);
                                        for (zf::Arcs it57(st, t53); it57.next();) {
                                          rt.tick();
                                          const zf::Label h58 = it57.label;
                                          const zf::S t59 = it57.target;
                                          const zf::Path hp147 = zf::Path::one(h58);
                                          const zf::Path p148 = zf::Path::cat(hp146, hp147);
                                          zf::S s62;
                                          zf::Key k582(696316621);
                                          k582.add(1798639506);
                                          k582.add(t59);
                                          k582.add(p148);
                                          k582.add(p145);
                                          if (!rt.look(k582, s62)) {
                                            zf::Acc acc66(st);
                                            for (zf::Arcs it63(st, t59); it63.next();) {
                                              rt.tick();
                                              const zf::Label h64 = it63.label;
                                              const zf::S t65 = it63.target;
                                              const zf::Path hp149 = zf::Path::one(h64);
                                              const zf::Path p150 = zf::Path::cat(p148, hp149);
                                              zf::S s68;
                                              zf::Key k581(1739102118);
                                              k581.add(-1973250445);
                                              k581.add(t65);
                                              k581.add(p150);
                                              k581.add(p145);
                                              if (!rt.look(k581, s68)) {
                                                zf::Acc acc72(st);
                                                for (zf::Arcs it69(st, t65); it69.next();) {
                                                rt.tick();
                                                const zf::Label h70 = it69.label;
                                                const zf::S t71 = it69.target;
                                                const zf::Path hp151 = zf::Path::one(h70);
                                                const zf::Path p152 = zf::Path::cat(p150, hp151);
                                                zf::S s74;
                                                zf::Key k580(2082885232);
                                                k580.add(-1108725036);
                                                k580.add(t71);
                                                k580.add(p152);
                                                k580.add(p145);
                                                if (!rt.look(k580, s74)) {
                                                zf::Acc acc78(st);
                                                for (zf::Arcs it75(st, t71); it75.next();) {
                                                rt.tick();
                                                const zf::Label h76 = it75.label;
                                                const zf::S t77 = it75.target;
                                                const zf::Path hp153 = zf::Path::one(h76);
                                                const zf::Path p154 = zf::Path::cat(p152, hp153);
                                                zf::S s80;
                                                zf::Key k579(-1263662896);
                                                k579.add(455220081);
                                                k579.add(t77);
                                                k579.add(p154);
                                                k579.add(p145);
                                                if (!rt.look(k579, s80)) {
                                                zf::Acc acc84(st);
                                                for (zf::Arcs it81(st, t77); it81.next();) {
                                                rt.tick();
                                                const zf::Label h82 = it81.label;
                                                const zf::S t83 = it81.target;
                                                const zf::Path hp155 = zf::Path::one(h82);
                                                const zf::Path p156 = zf::Path::cat(p154, hp155);
                                                zf::S s86;
                                                zf::Key k578(991611232);
                                                k578.add(-177244555);
                                                k578.add(t83);
                                                k578.add(p156);
                                                k578.add(p145);
                                                if (!rt.look(k578, s86)) {
                                                zf::Acc acc90(st);
                                                for (zf::Arcs it87(st, t83); it87.next();) {
                                                rt.tick();
                                                const zf::Label h88 = it87.label;
                                                const zf::S t89 = it87.target;
                                                const zf::Path hp157 = zf::Path::one(h88);
                                                const zf::Path p158 = zf::Path::cat(p156, hp157);
                                                zf::S s92;
                                                zf::Key k577(903078134);
                                                k577.add(1355683995);
                                                k577.add(t89);
                                                k577.add(p158);
                                                k577.add(p145);
                                                if (!rt.look(k577, s92)) {
                                                zf::Acc acc96(st);
                                                for (zf::Arcs it93(st, t89); it93.next();) {
                                                rt.tick();
                                                const zf::Label h94 = it93.label;
                                                const zf::S t95 = it93.target;
                                                const zf::Path hp159 = zf::Path::one(h94);
                                                const zf::Path p160 = zf::Path::cat(p158, hp159);
                                                const zf::Path p161 = zf::Path::cat(p145, p160);
                                                zf::S s98;
                                                zf::Key k576(-2131201292);
                                                k576.add(-156486981);
                                                k576.add(t95);
                                                k576.add(p161);
                                                if (!rt.look(k576, s98)) {
                                                zf::Acc acc102(st);
                                                for (zf::Arcs it99(st, t95); it99.next();) {
                                                rt.tick();
                                                const zf::Label h100 = it99.label;
                                                const zf::S t101 = it99.target;
                                                const zf::Path hp123 = zf::Path::one(h100);
                                                zf::S s104;
                                                zf::Key k575(1988424820);
                                                k575.add(-1454578569);
                                                k575.add(t101);
                                                k575.add(hp123);
                                                k575.add(p161);
                                                if (!rt.look(k575, s104)) {
                                                zf::Acc acc108(st);
                                                for (zf::Arcs it105(st, t101); it105.next();) {
                                                rt.tick();
                                                const zf::Label h106 = it105.label;
                                                const zf::S t107 = it105.target;
                                                const zf::Path hp124 = zf::Path::one(h106);
                                                const zf::Path p125 = zf::Path::cat(hp123, hp124);
                                                zf::S s110;
                                                zf::Key k574(-51870004);
                                                k574.add(1657724994);
                                                k574.add(t107);
                                                k574.add(p125);
                                                k574.add(p161);
                                                if (!rt.look(k574, s110)) {
                                                zf::Acc acc114(st);
                                                for (zf::Arcs it111(st, t107); it111.next();) {
                                                rt.tick();
                                                const zf::Label h112 = it111.label;
                                                const zf::S t113 = it111.target;
                                                const zf::Path hp126 = zf::Path::one(h112);
                                                const zf::Path p127 = zf::Path::cat(p125, hp126);
                                                zf::S s116;
                                                zf::Key k573(-1781515305);
                                                k573.add(-1925002032);
                                                k573.add(t113);
                                                k573.add(p127);
                                                k573.add(p161);
                                                if (!rt.look(k573, s116)) {
                                                zf::Acc acc120(st);
                                                for (zf::Arcs it117(st, t113); it117.next();) {
                                                rt.tick();
                                                const zf::Label h118 = it117.label;
                                                const zf::S t119 = it117.target;
                                                const zf::Path hp128 = zf::Path::one(h118);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                const zf::S s572 = f163(rt, t119, p129, p161);
                                                const zf::S r121 = s572;
                                                acc120.add(r121);
                                                }
                                                s116 = acc120.done();
                                                  rt.keep(k573, s116);
                                                }
                                                const zf::S r115 = s116;
                                                acc114.add(r115);
                                                }
                                                s110 = acc114.done();
                                                  rt.keep(k574, s110);
                                                }
                                                const zf::S r109 = s110;
                                                acc108.add(r109);
                                                }
                                                s104 = acc108.done();
                                                  rt.keep(k575, s104);
                                                }
                                                const zf::S r103 = s104;
                                                acc102.add(r103);
                                                }
                                                s98 = acc102.done();
                                                  rt.keep(k576, s98);
                                                }
                                                const zf::S r97 = s98;
                                                acc96.add(r97);
                                                }
                                                s92 = acc96.done();
                                                  rt.keep(k577, s92);
                                                }
                                                const zf::S r91 = s92;
                                                acc90.add(r91);
                                                }
                                                s86 = acc90.done();
                                                  rt.keep(k578, s86);
                                                }
                                                const zf::S r85 = s86;
                                                acc84.add(r85);
                                                }
                                                s80 = acc84.done();
                                                  rt.keep(k579, s80);
                                                }
                                                const zf::S r79 = s80;
                                                acc78.add(r79);
                                                }
                                                s74 = acc78.done();
                                                  rt.keep(k580, s74);
                                                }
                                                const zf::S r73 = s74;
                                                acc72.add(r73);
                                                }
                                                s68 = acc72.done();
                                                rt.keep(k581, s68);
                                              }
                                              const zf::S r67 = s68;
                                              acc66.add(r67);
                                            }
                                            s62 = acc66.done();
                                            rt.keep(k582, s62);
                                          }
                                          const zf::S r61 = s62;
                                          acc60.add(r61);
                                        }
                                        s56 = acc60.done();
                                        rt.keep(k583, s56);
                                      }
                                      const zf::S r55 = s56;
                                      acc54.add(r55);
                                    }
                                    s50 = acc54.done();
                                    rt.keep(k584, s50);
                                  }
                                  const zf::S r49 = s50;
                                  acc48.add(r49);
                                }
                                s44 = acc48.done();
                                rt.keep(k585, s44);
                              }
                              const zf::S r43 = s44;
                              acc42.add(r43);
                            }
                            s38 = acc42.done();
                            rt.keep(k586, s38);
                          }
                          const zf::S r37 = s38;
                          acc36.add(r37);
                        }
                        s32 = acc36.done();
                        rt.keep(k587, s32);
                      }
                      const zf::S r31 = s32;
                      acc30.add(r31);
                    }
                    s26 = acc30.done();
                    rt.keep(k588, s26);
                  }
                  const zf::S r25 = s26;
                  acc24.add(r25);
                }
                s20 = acc24.done();
                rt.keep(k589, s20);
              }
              const zf::S r19 = s20;
              acc18.add(r19);
            }
            s14 = acc18.done();
            rt.keep(k590, s14);
          }
          const zf::S r13 = s14;
          acc12.add(r13);
        }
        s8 = acc12.done();
        rt.keep(k591, s8);
      }
      const zf::S r7 = s8;
      acc6.add(r7);
    }
    s2 = acc6.done();
  }
  zf::S s592;
  {
    zf::Acc acc596(st);
    for (zf::Arcs it593(st, s1); it593.next();) {
      rt.tick();
      const zf::Label h594 = it593.label;
      const zf::S t595 = it593.target;
      const zf::Path hp721 = zf::Path::one(h594);
      zf::S s598;
      zf::Key k882(-944842138);
      k882.add(-1344052267);
      k882.add(t595);
      k882.add(hp721);
      if (!rt.look(k882, s598)) {
        zf::Acc acc602(st);
        for (zf::Arcs it599(st, t595); it599.next();) {
          rt.tick();
          const zf::Label h600 = it599.label;
          const zf::S t601 = it599.target;
          const zf::Path hp722 = zf::Path::one(h600);
          const zf::Path p723 = zf::Path::cat(hp721, hp722);
          zf::S s604;
          zf::Key k881(1969969254);
          k881.add(788866218);
          k881.add(t601);
          k881.add(p723);
          if (!rt.look(k881, s604)) {
            zf::Acc acc608(st);
            for (zf::Arcs it605(st, t601); it605.next();) {
              rt.tick();
              const zf::Label h606 = it605.label;
              const zf::S t607 = it605.target;
              const zf::Path hp724 = zf::Path::one(h606);
              const zf::Path p725 = zf::Path::cat(p723, hp724);
              zf::S s610;
              zf::Key k880(568144798);
              k880.add(1637342873);
              k880.add(t607);
              k880.add(p725);
              if (!rt.look(k880, s610)) {
                zf::Acc acc614(st);
                for (zf::Arcs it611(st, t607); it611.next();) {
                  rt.tick();
                  const zf::Label h612 = it611.label;
                  const zf::S t613 = it611.target;
                  const zf::Path hp726 = zf::Path::one(h612);
                  const zf::Path p727 = zf::Path::cat(p725, hp726);
                  zf::S s616;
                  zf::Key k879(-1776087070);
                  k879.add(918075664);
                  k879.add(t613);
                  k879.add(p727);
                  if (!rt.look(k879, s616)) {
                    zf::Acc acc620(st);
                    for (zf::Arcs it617(st, t613); it617.next();) {
                      rt.tick();
                      const zf::Label h618 = it617.label;
                      const zf::S t619 = it617.target;
                      const zf::Path hp728 = zf::Path::one(h618);
                      const zf::Path p729 = zf::Path::cat(p727, hp728);
                      zf::S s622;
                      zf::Key k878(-613754789);
                      k878.add(-1926672077);
                      k878.add(t619);
                      k878.add(p729);
                      if (!rt.look(k878, s622)) {
                        zf::Acc acc626(st);
                        for (zf::Arcs it623(st, t619); it623.next();) {
                          rt.tick();
                          const zf::Label h624 = it623.label;
                          const zf::S t625 = it623.target;
                          const zf::Path hp730 = zf::Path::one(h624);
                          const zf::Path p731 = zf::Path::cat(p729, hp730);
                          zf::S s628;
                          zf::Key k877(1850511082);
                          k877.add(-1177834986);
                          k877.add(t625);
                          k877.add(p731);
                          if (!rt.look(k877, s628)) {
                            zf::Acc acc632(st);
                            for (zf::Arcs it629(st, t625); it629.next();) {
                              rt.tick();
                              const zf::Label h630 = it629.label;
                              const zf::S t631 = it629.target;
                              const zf::Path hp732 = zf::Path::one(h630);
                              const zf::Path p733 = zf::Path::cat(p731, hp732);
                              zf::S s634;
                              zf::Key k876(-2001295114);
                              k876.add(-198077715);
                              k876.add(t631);
                              k876.add(p733);
                              if (!rt.look(k876, s634)) {
                                zf::Acc acc638(st);
                                for (zf::Arcs it635(st, t631); it635.next();) {
                                  rt.tick();
                                  const zf::Label h636 = it635.label;
                                  const zf::S t637 = it635.target;
                                  const zf::Path hp734 = zf::Path::one(h636);
                                  const zf::Path p735 = zf::Path::cat(p733, hp734);
                                  zf::S s640;
                                  zf::Key k875(1165950496);
                                  k875.add(-1829823049);
                                  k875.add(t637);
                                  k875.add(p735);
                                  if (!rt.look(k875, s640)) {
                                    zf::Acc acc644(st);
                                    for (zf::Arcs it641(st, t637); it641.next();) {
                                      rt.tick();
                                      const zf::Label h642 = it641.label;
                                      const zf::S t643 = it641.target;
                                      const zf::Path hp736 = zf::Path::one(h642);
                                      zf::S s646;
                                      zf::Key k874(-544294300);
                                      k874.add(-1412702863);
                                      k874.add(t643);
                                      k874.add(hp736);
                                      k874.add(p735);
                                      if (!rt.look(k874, s646)) {
                                        zf::Acc acc650(st);
                                        for (zf::Arcs it647(st, t643); it647.next();) {
                                          rt.tick();
                                          const zf::Label h648 = it647.label;
                                          const zf::S t649 = it647.target;
                                          const zf::Path hp737 = zf::Path::one(h648);
                                          const zf::Path p738 = zf::Path::cat(hp736, hp737);
                                          zf::S s652;
                                          zf::Key k873(1054373345);
                                          k873.add(-1548869766);
                                          k873.add(t649);
                                          k873.add(p738);
                                          k873.add(p735);
                                          if (!rt.look(k873, s652)) {
                                            zf::Acc acc656(st);
                                            for (zf::Arcs it653(st, t649); it653.next();) {
                                              rt.tick();
                                              const zf::Label h654 = it653.label;
                                              const zf::S t655 = it653.target;
                                              const zf::Path hp739 = zf::Path::one(h654);
                                              const zf::Path p740 = zf::Path::cat(p738, hp739);
                                              zf::S s658;
                                              zf::Key k872(-1650212074);
                                              k872.add(98730693);
                                              k872.add(t655);
                                              k872.add(p740);
                                              k872.add(p735);
                                              if (!rt.look(k872, s658)) {
                                                zf::Acc acc662(st);
                                                for (zf::Arcs it659(st, t655); it659.next();) {
                                                rt.tick();
                                                const zf::Label h660 = it659.label;
                                                const zf::S t661 = it659.target;
                                                const zf::Path hp741 = zf::Path::one(h660);
                                                const zf::Path p742 = zf::Path::cat(p740, hp741);
                                                zf::S s664;
                                                zf::Key k871(1252833611);
                                                k871.add(473664580);
                                                k871.add(t661);
                                                k871.add(p742);
                                                k871.add(p735);
                                                if (!rt.look(k871, s664)) {
                                                zf::Acc acc668(st);
                                                for (zf::Arcs it665(st, t661); it665.next();) {
                                                rt.tick();
                                                const zf::Label h666 = it665.label;
                                                const zf::S t667 = it665.target;
                                                const zf::Path hp743 = zf::Path::one(h666);
                                                const zf::Path p744 = zf::Path::cat(p742, hp743);
                                                zf::S s670;
                                                zf::Key k870(2045541236);
                                                k870.add(454098395);
                                                k870.add(t667);
                                                k870.add(p744);
                                                k870.add(p735);
                                                if (!rt.look(k870, s670)) {
                                                zf::Acc acc674(st);
                                                for (zf::Arcs it671(st, t667); it671.next();) {
                                                rt.tick();
                                                const zf::Label h672 = it671.label;
                                                const zf::S t673 = it671.target;
                                                const zf::Path hp745 = zf::Path::one(h672);
                                                const zf::Path p746 = zf::Path::cat(p744, hp745);
                                                zf::S s676;
                                                zf::Key k869(1943388589);
                                                k869.add(-1324982610);
                                                k869.add(t673);
                                                k869.add(p746);
                                                k869.add(p735);
                                                if (!rt.look(k869, s676)) {
                                                zf::Acc acc680(st);
                                                for (zf::Arcs it677(st, t673); it677.next();) {
                                                rt.tick();
                                                const zf::Label h678 = it677.label;
                                                const zf::S t679 = it677.target;
                                                const zf::Path hp747 = zf::Path::one(h678);
                                                const zf::Path p748 = zf::Path::cat(p746, hp747);
                                                zf::S s682;
                                                zf::Key k868(344404492);
                                                k868.add(-13956719);
                                                k868.add(t679);
                                                k868.add(p748);
                                                k868.add(p735);
                                                if (!rt.look(k868, s682)) {
                                                zf::Acc acc686(st);
                                                for (zf::Arcs it683(st, t679); it683.next();) {
                                                rt.tick();
                                                const zf::Label h684 = it683.label;
                                                const zf::S t685 = it683.target;
                                                const zf::Path hp749 = zf::Path::one(h684);
                                                const zf::Path p750 = zf::Path::cat(p748, hp749);
                                                const zf::Path p751 = zf::Path::cat(p735, p750);
                                                zf::S s688;
                                                zf::Key k867(-7303002);
                                                k867.add(-1629518535);
                                                k867.add(t685);
                                                k867.add(p751);
                                                if (!rt.look(k867, s688)) {
                                                zf::Acc acc692(st);
                                                for (zf::Arcs it689(st, t685); it689.next();) {
                                                rt.tick();
                                                const zf::Label h690 = it689.label;
                                                const zf::S t691 = it689.target;
                                                const zf::Path hp713 = zf::Path::one(h690);
                                                zf::S s694;
                                                zf::Key k866(-1673576634);
                                                k866.add(-2054042787);
                                                k866.add(t691);
                                                k866.add(hp713);
                                                k866.add(p751);
                                                if (!rt.look(k866, s694)) {
                                                zf::Acc acc698(st);
                                                for (zf::Arcs it695(st, t691); it695.next();) {
                                                rt.tick();
                                                const zf::Label h696 = it695.label;
                                                const zf::S t697 = it695.target;
                                                const zf::Path hp714 = zf::Path::one(h696);
                                                const zf::Path p715 = zf::Path::cat(hp713, hp714);
                                                zf::S s700;
                                                zf::Key k865(-2068431524);
                                                k865.add(-313058352);
                                                k865.add(t697);
                                                k865.add(p715);
                                                k865.add(p751);
                                                if (!rt.look(k865, s700)) {
                                                zf::Acc acc704(st);
                                                for (zf::Arcs it701(st, t697); it701.next();) {
                                                rt.tick();
                                                const zf::Label h702 = it701.label;
                                                const zf::S t703 = it701.target;
                                                const zf::Path hp716 = zf::Path::one(h702);
                                                const zf::Path p717 = zf::Path::cat(p715, hp716);
                                                zf::S s706;
                                                zf::Key k864(558232677);
                                                k864.add(836270905);
                                                k864.add(t703);
                                                k864.add(p717);
                                                k864.add(p751);
                                                if (!rt.look(k864, s706)) {
                                                zf::Acc acc710(st);
                                                for (zf::Arcs it707(st, t703); it707.next();) {
                                                rt.tick();
                                                const zf::Label h708 = it707.label;
                                                const zf::S t709 = it707.target;
                                                const zf::Path hp718 = zf::Path::one(h708);
                                                const zf::Path p719 = zf::Path::cat(p717, hp718);
                                                const zf::S s863 = f753(rt, t709, p719, p751);
                                                const zf::S r711 = s863;
                                                acc710.add(r711);
                                                }
                                                s706 = acc710.done();
                                                  rt.keep(k864, s706);
                                                }
                                                const zf::S r705 = s706;
                                                acc704.add(r705);
                                                }
                                                s700 = acc704.done();
                                                  rt.keep(k865, s700);
                                                }
                                                const zf::S r699 = s700;
                                                acc698.add(r699);
                                                }
                                                s694 = acc698.done();
                                                  rt.keep(k866, s694);
                                                }
                                                const zf::S r693 = s694;
                                                acc692.add(r693);
                                                }
                                                s688 = acc692.done();
                                                  rt.keep(k867, s688);
                                                }
                                                const zf::S r687 = s688;
                                                acc686.add(r687);
                                                }
                                                s682 = acc686.done();
                                                  rt.keep(k868, s682);
                                                }
                                                const zf::S r681 = s682;
                                                acc680.add(r681);
                                                }
                                                s676 = acc680.done();
                                                  rt.keep(k869, s676);
                                                }
                                                const zf::S r675 = s676;
                                                acc674.add(r675);
                                                }
                                                s670 = acc674.done();
                                                  rt.keep(k870, s670);
                                                }
                                                const zf::S r669 = s670;
                                                acc668.add(r669);
                                                }
                                                s664 = acc668.done();
                                                  rt.keep(k871, s664);
                                                }
                                                const zf::S r663 = s664;
                                                acc662.add(r663);
                                                }
                                                s658 = acc662.done();
                                                rt.keep(k872, s658);
                                              }
                                              const zf::S r657 = s658;
                                              acc656.add(r657);
                                            }
                                            s652 = acc656.done();
                                            rt.keep(k873, s652);
                                          }
                                          const zf::S r651 = s652;
                                          acc650.add(r651);
                                        }
                                        s646 = acc650.done();
                                        rt.keep(k874, s646);
                                      }
                                      const zf::S r645 = s646;
                                      acc644.add(r645);
                                    }
                                    s640 = acc644.done();
                                    rt.keep(k875, s640);
                                  }
                                  const zf::S r639 = s640;
                                  acc638.add(r639);
                                }
                                s634 = acc638.done();
                                rt.keep(k876, s634);
                              }
                              const zf::S r633 = s634;
                              acc632.add(r633);
                            }
                            s628 = acc632.done();
                            rt.keep(k877, s628);
                          }
                          const zf::S r627 = s628;
                          acc626.add(r627);
                        }
                        s622 = acc626.done();
                        rt.keep(k878, s622);
                      }
                      const zf::S r621 = s622;
                      acc620.add(r621);
                    }
                    s616 = acc620.done();
                    rt.keep(k879, s616);
                  }
                  const zf::S r615 = s616;
                  acc614.add(r615);
                }
                s610 = acc614.done();
                rt.keep(k880, s610);
              }
              const zf::S r609 = s610;
              acc608.add(r609);
            }
            s604 = acc608.done();
            rt.keep(k881, s604);
          }
          const zf::S r603 = s604;
          acc602.add(r603);
        }
        s598 = acc602.done();
        rt.keep(k882, s598);
      }
      const zf::S r597 = s598;
      acc596.add(r597);
    }
    s592 = acc596.done();
  }
  zf::S s883;
  {
    zf::Acc acc887(st);
    for (zf::Arcs it884(st, s2); it884.next();) {
      rt.tick();
      const zf::Label h885 = it884.label;
      const zf::S t886 = it884.target;
      const zf::Path hp1012 = zf::Path::one(h885);
      zf::S s889;
      zf::Key k1173(1481365025);
      k1173.add(949639727);
      k1173.add(t886);
      k1173.add(hp1012);
      if (!rt.look(k1173, s889)) {
        zf::Acc acc893(st);
        for (zf::Arcs it890(st, t886); it890.next();) {
          rt.tick();
          const zf::Label h891 = it890.label;
          const zf::S t892 = it890.target;
          const zf::Path hp1013 = zf::Path::one(h891);
          const zf::Path p1014 = zf::Path::cat(hp1012, hp1013);
          zf::S s895;
          zf::Key k1172(1647154700);
          k1172.add(1766032452);
          k1172.add(t892);
          k1172.add(p1014);
          if (!rt.look(k1172, s895)) {
            zf::Acc acc899(st);
            for (zf::Arcs it896(st, t892); it896.next();) {
              rt.tick();
              const zf::Label h897 = it896.label;
              const zf::S t898 = it896.target;
              const zf::Path hp1015 = zf::Path::one(h897);
              const zf::Path p1016 = zf::Path::cat(p1014, hp1015);
              zf::S s901;
              zf::Key k1171(706659984);
              k1171.add(-1852271886);
              k1171.add(t898);
              k1171.add(p1016);
              if (!rt.look(k1171, s901)) {
                zf::Acc acc905(st);
                for (zf::Arcs it902(st, t898); it902.next();) {
                  rt.tick();
                  const zf::Label h903 = it902.label;
                  const zf::S t904 = it902.target;
                  const zf::Path hp1017 = zf::Path::one(h903);
                  const zf::Path p1018 = zf::Path::cat(p1016, hp1017);
                  zf::S s907;
                  zf::Key k1170(1437873900);
                  k1170.add(1791523574);
                  k1170.add(t904);
                  k1170.add(p1018);
                  if (!rt.look(k1170, s907)) {
                    zf::Acc acc911(st);
                    for (zf::Arcs it908(st, t904); it908.next();) {
                      rt.tick();
                      const zf::Label h909 = it908.label;
                      const zf::S t910 = it908.target;
                      const zf::Path hp1019 = zf::Path::one(h909);
                      const zf::Path p1020 = zf::Path::cat(p1018, hp1019);
                      zf::S s913;
                      zf::Key k1169(733090327);
                      k1169.add(-1472909136);
                      k1169.add(t910);
                      k1169.add(p1020);
                      if (!rt.look(k1169, s913)) {
                        zf::Acc acc917(st);
                        for (zf::Arcs it914(st, t910); it914.next();) {
                          rt.tick();
                          const zf::Label h915 = it914.label;
                          const zf::S t916 = it914.target;
                          const zf::Path hp1021 = zf::Path::one(h915);
                          const zf::Path p1022 = zf::Path::cat(p1020, hp1021);
                          zf::S s919;
                          zf::Key k1168(-2101773557);
                          k1168.add(-2102270424);
                          k1168.add(t916);
                          k1168.add(p1022);
                          if (!rt.look(k1168, s919)) {
                            zf::Acc acc923(st);
                            for (zf::Arcs it920(st, t916); it920.next();) {
                              rt.tick();
                              const zf::Label h921 = it920.label;
                              const zf::S t922 = it920.target;
                              const zf::Path hp1023 = zf::Path::one(h921);
                              const zf::Path p1024 = zf::Path::cat(p1022, hp1023);
                              zf::S s925;
                              zf::Key k1167(1552623625);
                              k1167.add(1720831790);
                              k1167.add(t922);
                              k1167.add(p1024);
                              if (!rt.look(k1167, s925)) {
                                zf::Acc acc929(st);
                                for (zf::Arcs it926(st, t922); it926.next();) {
                                  rt.tick();
                                  const zf::Label h927 = it926.label;
                                  const zf::S t928 = it926.target;
                                  const zf::Path hp1025 = zf::Path::one(h927);
                                  const zf::Path p1026 = zf::Path::cat(p1024, hp1025);
                                  zf::S s931;
                                  zf::Key k1166(187105359);
                                  k1166.add(-492264496);
                                  k1166.add(t928);
                                  k1166.add(p1026);
                                  if (!rt.look(k1166, s931)) {
                                    zf::Acc acc935(st);
                                    for (zf::Arcs it932(st, t928); it932.next();) {
                                      rt.tick();
                                      const zf::Label h933 = it932.label;
                                      const zf::S t934 = it932.target;
                                      const zf::Path hp1027 = zf::Path::one(h933);
                                      zf::S s937;
                                      zf::Key k1165(-681385267);
                                      k1165.add(1325016593);
                                      k1165.add(t934);
                                      k1165.add(hp1027);
                                      k1165.add(p1026);
                                      if (!rt.look(k1165, s937)) {
                                        zf::Acc acc941(st);
                                        for (zf::Arcs it938(st, t934); it938.next();) {
                                          rt.tick();
                                          const zf::Label h939 = it938.label;
                                          const zf::S t940 = it938.target;
                                          const zf::Path hp1028 = zf::Path::one(h939);
                                          const zf::Path p1029 = zf::Path::cat(hp1027, hp1028);
                                          zf::S s943;
                                          zf::Key k1164(212186186);
                                          k1164.add(-925134103);
                                          k1164.add(t940);
                                          k1164.add(p1029);
                                          k1164.add(p1026);
                                          if (!rt.look(k1164, s943)) {
                                            zf::Acc acc947(st);
                                            for (zf::Arcs it944(st, t940); it944.next();) {
                                              rt.tick();
                                              const zf::Label h945 = it944.label;
                                              const zf::S t946 = it944.target;
                                              const zf::Path hp1030 = zf::Path::one(h945);
                                              const zf::Path p1031 = zf::Path::cat(p1029, hp1030);
                                              zf::S s949;
                                              zf::Key k1163(-905014633);
                                              k1163.add(196342001);
                                              k1163.add(t946);
                                              k1163.add(p1031);
                                              k1163.add(p1026);
                                              if (!rt.look(k1163, s949)) {
                                                zf::Acc acc953(st);
                                                for (zf::Arcs it950(st, t946); it950.next();) {
                                                rt.tick();
                                                const zf::Label h951 = it950.label;
                                                const zf::S t952 = it950.target;
                                                const zf::Path hp1032 = zf::Path::one(h951);
                                                const zf::Path p1033 = zf::Path::cat(p1031, hp1032);
                                                zf::S s955;
                                                zf::Key k1162(1129472317);
                                                k1162.add(-536301417);
                                                k1162.add(t952);
                                                k1162.add(p1033);
                                                k1162.add(p1026);
                                                if (!rt.look(k1162, s955)) {
                                                zf::Acc acc959(st);
                                                for (zf::Arcs it956(st, t952); it956.next();) {
                                                rt.tick();
                                                const zf::Label h957 = it956.label;
                                                const zf::S t958 = it956.target;
                                                const zf::Path hp1034 = zf::Path::one(h957);
                                                const zf::Path p1035 = zf::Path::cat(p1033, hp1034);
                                                zf::S s961;
                                                zf::Key k1161(-79656617);
                                                k1161.add(-176329869);
                                                k1161.add(t958);
                                                k1161.add(p1035);
                                                k1161.add(p1026);
                                                if (!rt.look(k1161, s961)) {
                                                zf::Acc acc965(st);
                                                for (zf::Arcs it962(st, t958); it962.next();) {
                                                rt.tick();
                                                const zf::Label h963 = it962.label;
                                                const zf::S t964 = it962.target;
                                                const zf::Path hp1036 = zf::Path::one(h963);
                                                const zf::Path p1037 = zf::Path::cat(p1035, hp1036);
                                                zf::S s967;
                                                zf::Key k1160(1585168451);
                                                k1160.add(1826753413);
                                                k1160.add(t964);
                                                k1160.add(p1037);
                                                k1160.add(p1026);
                                                if (!rt.look(k1160, s967)) {
                                                zf::Acc acc971(st);
                                                for (zf::Arcs it968(st, t964); it968.next();) {
                                                rt.tick();
                                                const zf::Label h969 = it968.label;
                                                const zf::S t970 = it968.target;
                                                const zf::Path hp1038 = zf::Path::one(h969);
                                                const zf::Path p1039 = zf::Path::cat(p1037, hp1038);
                                                zf::S s973;
                                                zf::Key k1159(1942149968);
                                                k1159.add(737768067);
                                                k1159.add(t970);
                                                k1159.add(p1039);
                                                k1159.add(p1026);
                                                if (!rt.look(k1159, s973)) {
                                                zf::Acc acc977(st);
                                                for (zf::Arcs it974(st, t970); it974.next();) {
                                                rt.tick();
                                                const zf::Label h975 = it974.label;
                                                const zf::S t976 = it974.target;
                                                const zf::Path hp1040 = zf::Path::one(h975);
                                                const zf::Path p1041 = zf::Path::cat(p1039, hp1040);
                                                const zf::Path p1042 = zf::Path::cat(p1026, p1041);
                                                zf::S s979;
                                                zf::Key k1158(189181050);
                                                k1158.add(283125956);
                                                k1158.add(t976);
                                                k1158.add(p1042);
                                                if (!rt.look(k1158, s979)) {
                                                zf::Acc acc983(st);
                                                for (zf::Arcs it980(st, t976); it980.next();) {
                                                rt.tick();
                                                const zf::Label h981 = it980.label;
                                                const zf::S t982 = it980.target;
                                                const zf::Path hp1004 = zf::Path::one(h981);
                                                zf::S s985;
                                                zf::Key k1157(130247905);
                                                k1157.add(1732165711);
                                                k1157.add(t982);
                                                k1157.add(hp1004);
                                                k1157.add(p1042);
                                                if (!rt.look(k1157, s985)) {
                                                zf::Acc acc989(st);
                                                for (zf::Arcs it986(st, t982); it986.next();) {
                                                rt.tick();
                                                const zf::Label h987 = it986.label;
                                                const zf::S t988 = it986.target;
                                                const zf::Path hp1005 = zf::Path::one(h987);
                                                const zf::Path p1006 = zf::Path::cat(hp1004, hp1005);
                                                zf::S s991;
                                                zf::Key k1156(-577109770);
                                                k1156.add(-1318132879);
                                                k1156.add(t988);
                                                k1156.add(p1006);
                                                k1156.add(p1042);
                                                if (!rt.look(k1156, s991)) {
                                                zf::Acc acc995(st);
                                                for (zf::Arcs it992(st, t988); it992.next();) {
                                                rt.tick();
                                                const zf::Label h993 = it992.label;
                                                const zf::S t994 = it992.target;
                                                const zf::Path hp1007 = zf::Path::one(h993);
                                                const zf::Path p1008 = zf::Path::cat(p1006, hp1007);
                                                zf::S s997;
                                                zf::Key k1155(-1902443790);
                                                k1155.add(785653559);
                                                k1155.add(t994);
                                                k1155.add(p1008);
                                                k1155.add(p1042);
                                                if (!rt.look(k1155, s997)) {
                                                zf::Acc acc1001(st);
                                                for (zf::Arcs it998(st, t994); it998.next();) {
                                                rt.tick();
                                                const zf::Label h999 = it998.label;
                                                const zf::S t1000 = it998.target;
                                                const zf::Path hp1009 = zf::Path::one(h999);
                                                const zf::Path p1010 = zf::Path::cat(p1008, hp1009);
                                                const zf::S s1154 = f1044(rt, t1000, p1010, p1042);
                                                const zf::S r1002 = s1154;
                                                acc1001.add(r1002);
                                                }
                                                s997 = acc1001.done();
                                                  rt.keep(k1155, s997);
                                                }
                                                const zf::S r996 = s997;
                                                acc995.add(r996);
                                                }
                                                s991 = acc995.done();
                                                  rt.keep(k1156, s991);
                                                }
                                                const zf::S r990 = s991;
                                                acc989.add(r990);
                                                }
                                                s985 = acc989.done();
                                                  rt.keep(k1157, s985);
                                                }
                                                const zf::S r984 = s985;
                                                acc983.add(r984);
                                                }
                                                s979 = acc983.done();
                                                  rt.keep(k1158, s979);
                                                }
                                                const zf::S r978 = s979;
                                                acc977.add(r978);
                                                }
                                                s973 = acc977.done();
                                                  rt.keep(k1159, s973);
                                                }
                                                const zf::S r972 = s973;
                                                acc971.add(r972);
                                                }
                                                s967 = acc971.done();
                                                  rt.keep(k1160, s967);
                                                }
                                                const zf::S r966 = s967;
                                                acc965.add(r966);
                                                }
                                                s961 = acc965.done();
                                                  rt.keep(k1161, s961);
                                                }
                                                const zf::S r960 = s961;
                                                acc959.add(r960);
                                                }
                                                s955 = acc959.done();
                                                  rt.keep(k1162, s955);
                                                }
                                                const zf::S r954 = s955;
                                                acc953.add(r954);
                                                }
                                                s949 = acc953.done();
                                                rt.keep(k1163, s949);
                                              }
                                              const zf::S r948 = s949;
                                              acc947.add(r948);
                                            }
                                            s943 = acc947.done();
                                            rt.keep(k1164, s943);
                                          }
                                          const zf::S r942 = s943;
                                          acc941.add(r942);
                                        }
                                        s937 = acc941.done();
                                        rt.keep(k1165, s937);
                                      }
                                      const zf::S r936 = s937;
                                      acc935.add(r936);
                                    }
                                    s931 = acc935.done();
                                    rt.keep(k1166, s931);
                                  }
                                  const zf::S r930 = s931;
                                  acc929.add(r930);
                                }
                                s925 = acc929.done();
                                rt.keep(k1167, s925);
                              }
                              const zf::S r924 = s925;
                              acc923.add(r924);
                            }
                            s919 = acc923.done();
                            rt.keep(k1168, s919);
                          }
                          const zf::S r918 = s919;
                          acc917.add(r918);
                        }
                        s913 = acc917.done();
                        rt.keep(k1169, s913);
                      }
                      const zf::S r912 = s913;
                      acc911.add(r912);
                    }
                    s907 = acc911.done();
                    rt.keep(k1170, s907);
                  }
                  const zf::S r906 = s907;
                  acc905.add(r906);
                }
                s901 = acc905.done();
                rt.keep(k1171, s901);
              }
              const zf::S r900 = s901;
              acc899.add(r900);
            }
            s895 = acc899.done();
            rt.keep(k1172, s895);
          }
          const zf::S r894 = s895;
          acc893.add(r894);
        }
        s889 = acc893.done();
        rt.keep(k1173, s889);
      }
      const zf::S r888 = s889;
      acc887.add(r888);
    }
    s883 = acc887.done();
  }
  const zf::S s1174 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s592), zf::base(s883))));
  return s1174;
}
}

static const zf::Program programs[] = {
  {"51445c2f4cf052b8a163", &p0::run, 1, 0, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
