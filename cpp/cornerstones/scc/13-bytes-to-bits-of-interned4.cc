// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 54cfb0ebe6692955219f
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: c++ -std=c++17 -O2 -I<repo>/cpp 13-bytes-to-bits-of-interned4.cc -L$ZIPPY_FST -lzippy_fst -Wl,-rpath,$ZIPPY_FST -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--crosscheck | --lib | --counts]

#include "zippy_fst.h"

namespace p0 {
static const zf::Path K0{1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1};
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q438, const zf::Path& q473, const zf::Path& q474);
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q292, const zf::Path& q318);
static zf::S f163(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162);
static zf::S f690(zf::Rt& rt, zf::S q649, const zf::Path& q657, const zf::Path& q689);
static zf::S f950(zf::Rt& rt, zf::S q909, const zf::Path& q917, const zf::Path& q949);
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2);
static zf::S f1218(zf::Rt& rt, zf::S q1171, const zf::Path& q1179, const zf::Path& q1211, zf::S q1212, zf::S q1213, zf::S q1214, zf::S q1215, zf::S q1216, zf::S q1217);
static zf::S f475(zf::Rt& rt, zf::S q434, const zf::Path& q438, const zf::Path& q473, const zf::Path& q474) {
  zf::Store& st = rt.st;
  zf::S s476;
  {
    zf::Acc acc480(st);
    for (zf::Arcs it477(st, q434); it477.next();) {
      rt.tick();
      const zf::Label h478 = it477.label;
      const zf::S t479 = it477.target;
      const zf::Path hp512 = zf::Path::one(h478);
      const zf::Path p513 = zf::Path::cat(q438, hp512);
      zf::S s482;
      {
        zf::Acc acc486(st);
        for (zf::Arcs it483(st, t479); it483.next();) {
          rt.tick();
          const zf::Label h484 = it483.label;
          const zf::S t485 = it483.target;
          const zf::Path hp514 = zf::Path::one(h484);
          const zf::Path p515 = zf::Path::cat(p513, hp514);
          zf::S s488;
          {
            zf::Acc acc492(st);
            for (zf::Arcs it489(st, t485); it489.next();) {
              rt.tick();
              const zf::Label h490 = it489.label;
              const zf::S t491 = it489.target;
              const zf::Path hp516 = zf::Path::one(h490);
              const zf::Path p517 = zf::Path::cat(p515, hp516);
              zf::S s494;
              {
                zf::Acc acc498(st);
                for (zf::Arcs it495(st, t491); it495.next();) {
                  rt.tick();
                  const zf::Label h496 = it495.label;
                  const zf::S t497 = it495.target;
                  const zf::Path hp518 = zf::Path::one(h496);
                  const zf::Path p519 = zf::Path::cat(p517, hp518);
                  zf::S s500;
                  {
                    zf::Acc acc504(st);
                    for (zf::Arcs it501(st, t497); it501.next();) {
                      rt.tick();
                      const zf::Label h502 = it501.label;
                      const zf::S t503 = it501.target;
                      const zf::Path hp520 = zf::Path::one(h502);
                      const zf::Path p521 = zf::Path::cat(p519, hp520);
                      zf::S s506;
                      {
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
                      }
                      const zf::S r505 = s506;
                      acc504.add(r505);
                    }
                    s500 = acc504.done();
                  }
                  const zf::S r499 = s500;
                  acc498.add(r499);
                }
                s494 = acc498.done();
              }
              const zf::S r493 = s494;
              acc492.add(r493);
            }
            s488 = acc492.done();
          }
          const zf::S r487 = s488;
          acc486.add(r487);
        }
        s482 = acc486.done();
      }
      const zf::S r481 = s482;
      acc480.add(r481);
    }
    s476 = acc480.done();
  }
  return s476;
}
static zf::S f319(zf::Rt& rt, zf::S q278, const zf::Path& q292, const zf::Path& q318) {
  zf::Store& st = rt.st;
  zf::S s320;
  {
    zf::Acc acc324(st);
    for (zf::Arcs it321(st, q278); it321.next();) {
      rt.tick();
      const zf::Label h322 = it321.label;
      const zf::S t323 = it321.target;
      const zf::Path hp439 = zf::Path::one(h322);
      const zf::Path p440 = zf::Path::cat(q292, hp439);
      zf::S s326;
      {
        zf::Acc acc330(st);
        for (zf::Arcs it327(st, t323); it327.next();) {
          rt.tick();
          const zf::Label h328 = it327.label;
          const zf::S t329 = it327.target;
          const zf::Path hp441 = zf::Path::one(h328);
          zf::S s332;
          {
            zf::Acc acc336(st);
            for (zf::Arcs it333(st, t329); it333.next();) {
              rt.tick();
              const zf::Label h334 = it333.label;
              const zf::S t335 = it333.target;
              const zf::Path hp442 = zf::Path::one(h334);
              const zf::Path p443 = zf::Path::cat(hp441, hp442);
              zf::S s338;
              {
                zf::Acc acc342(st);
                for (zf::Arcs it339(st, t335); it339.next();) {
                  rt.tick();
                  const zf::Label h340 = it339.label;
                  const zf::S t341 = it339.target;
                  const zf::Path hp444 = zf::Path::one(h340);
                  const zf::Path p445 = zf::Path::cat(p443, hp444);
                  zf::S s344;
                  {
                    zf::Acc acc348(st);
                    for (zf::Arcs it345(st, t341); it345.next();) {
                      rt.tick();
                      const zf::Label h346 = it345.label;
                      const zf::S t347 = it345.target;
                      const zf::Path hp446 = zf::Path::one(h346);
                      const zf::Path p447 = zf::Path::cat(p445, hp446);
                      zf::S s350;
                      {
                        zf::Acc acc354(st);
                        for (zf::Arcs it351(st, t347); it351.next();) {
                          rt.tick();
                          const zf::Label h352 = it351.label;
                          const zf::S t353 = it351.target;
                          const zf::Path hp448 = zf::Path::one(h352);
                          const zf::Path p449 = zf::Path::cat(p447, hp448);
                          zf::S s356;
                          {
                            zf::Acc acc360(st);
                            for (zf::Arcs it357(st, t353); it357.next();) {
                              rt.tick();
                              const zf::Label h358 = it357.label;
                              const zf::S t359 = it357.target;
                              const zf::Path hp450 = zf::Path::one(h358);
                              const zf::Path p451 = zf::Path::cat(p449, hp450);
                              zf::S s362;
                              {
                                zf::Acc acc366(st);
                                for (zf::Arcs it363(st, t359); it363.next();) {
                                  rt.tick();
                                  const zf::Label h364 = it363.label;
                                  const zf::S t365 = it363.target;
                                  const zf::Path hp452 = zf::Path::one(h364);
                                  const zf::Path p453 = zf::Path::cat(p451, hp452);
                                  zf::S s368;
                                  {
                                    zf::Acc acc372(st);
                                    for (zf::Arcs it369(st, t365); it369.next();) {
                                      rt.tick();
                                      const zf::Label h370 = it369.label;
                                      const zf::S t371 = it369.target;
                                      const zf::Path hp454 = zf::Path::one(h370);
                                      const zf::Path p455 = zf::Path::cat(p453, hp454);
                                      const zf::Path p456 = zf::Path::cat(p440, p455);
                                      zf::S s374;
                                      {
                                        zf::Acc acc378(st);
                                        for (zf::Arcs it375(st, t371); it375.next();) {
                                          rt.tick();
                                          const zf::Label h376 = it375.label;
                                          const zf::S t377 = it375.target;
                                          const zf::Path hp457 = zf::Path::one(h376);
                                          zf::S s380;
                                          {
                                            zf::Acc acc384(st);
                                            for (zf::Arcs it381(st, t377); it381.next();) {
                                              rt.tick();
                                              const zf::Label h382 = it381.label;
                                              const zf::S t383 = it381.target;
                                              const zf::Path hp458 = zf::Path::one(h382);
                                              const zf::Path p459 = zf::Path::cat(hp457, hp458);
                                              zf::S s386;
                                              {
                                                zf::Acc acc390(st);
                                                for (zf::Arcs it387(st, t383); it387.next();) {
                                                rt.tick();
                                                const zf::Label h388 = it387.label;
                                                const zf::S t389 = it387.target;
                                                const zf::Path hp460 = zf::Path::one(h388);
                                                const zf::Path p461 = zf::Path::cat(p459, hp460);
                                                zf::S s392;
                                                {
                                                zf::Acc acc396(st);
                                                for (zf::Arcs it393(st, t389); it393.next();) {
                                                rt.tick();
                                                const zf::Label h394 = it393.label;
                                                const zf::S t395 = it393.target;
                                                const zf::Path hp462 = zf::Path::one(h394);
                                                const zf::Path p463 = zf::Path::cat(p461, hp462);
                                                zf::S s398;
                                                {
                                                zf::Acc acc402(st);
                                                for (zf::Arcs it399(st, t395); it399.next();) {
                                                rt.tick();
                                                const zf::Label h400 = it399.label;
                                                const zf::S t401 = it399.target;
                                                const zf::Path hp464 = zf::Path::one(h400);
                                                const zf::Path p465 = zf::Path::cat(p463, hp464);
                                                zf::S s404;
                                                {
                                                zf::Acc acc408(st);
                                                for (zf::Arcs it405(st, t401); it405.next();) {
                                                rt.tick();
                                                const zf::Label h406 = it405.label;
                                                const zf::S t407 = it405.target;
                                                const zf::Path hp466 = zf::Path::one(h406);
                                                const zf::Path p467 = zf::Path::cat(p465, hp466);
                                                zf::S s410;
                                                {
                                                zf::Acc acc414(st);
                                                for (zf::Arcs it411(st, t407); it411.next();) {
                                                rt.tick();
                                                const zf::Label h412 = it411.label;
                                                const zf::S t413 = it411.target;
                                                const zf::Path hp468 = zf::Path::one(h412);
                                                const zf::Path p469 = zf::Path::cat(p467, hp468);
                                                zf::S s416;
                                                {
                                                zf::Acc acc420(st);
                                                for (zf::Arcs it417(st, t413); it417.next();) {
                                                rt.tick();
                                                const zf::Label h418 = it417.label;
                                                const zf::S t419 = it417.target;
                                                const zf::Path hp470 = zf::Path::one(h418);
                                                const zf::Path p471 = zf::Path::cat(p469, hp470);
                                                const zf::Path p472 = zf::Path::cat(p456, p471);
                                                zf::S s422;
                                                {
                                                zf::Acc acc426(st);
                                                for (zf::Arcs it423(st, t419); it423.next();) {
                                                rt.tick();
                                                const zf::Label h424 = it423.label;
                                                const zf::S t425 = it423.target;
                                                const zf::Path hp435 = zf::Path::one(h424);
                                                zf::S s428;
                                                {
                                                zf::Acc acc432(st);
                                                for (zf::Arcs it429(st, t425); it429.next();) {
                                                rt.tick();
                                                const zf::Label h430 = it429.label;
                                                const zf::S t431 = it429.target;
                                                const zf::Path hp436 = zf::Path::one(h430);
                                                const zf::Path p437 = zf::Path::cat(hp435, hp436);
                                                const zf::S s526 = f475(rt, t431, p437, p472, q318);
                                                const zf::S r433 = s526;
                                                acc432.add(r433);
                                                }
                                                s428 = acc432.done();
                                                }
                                                const zf::S r427 = s428;
                                                acc426.add(r427);
                                                }
                                                s422 = acc426.done();
                                                }
                                                const zf::S r421 = s422;
                                                acc420.add(r421);
                                                }
                                                s416 = acc420.done();
                                                }
                                                const zf::S r415 = s416;
                                                acc414.add(r415);
                                                }
                                                s410 = acc414.done();
                                                }
                                                const zf::S r409 = s410;
                                                acc408.add(r409);
                                                }
                                                s404 = acc408.done();
                                                }
                                                const zf::S r403 = s404;
                                                acc402.add(r403);
                                                }
                                                s398 = acc402.done();
                                                }
                                                const zf::S r397 = s398;
                                                acc396.add(r397);
                                                }
                                                s392 = acc396.done();
                                                }
                                                const zf::S r391 = s392;
                                                acc390.add(r391);
                                                }
                                                s386 = acc390.done();
                                              }
                                              const zf::S r385 = s386;
                                              acc384.add(r385);
                                            }
                                            s380 = acc384.done();
                                          }
                                          const zf::S r379 = s380;
                                          acc378.add(r379);
                                        }
                                        s374 = acc378.done();
                                      }
                                      const zf::S r373 = s374;
                                      acc372.add(r373);
                                    }
                                    s368 = acc372.done();
                                  }
                                  const zf::S r367 = s368;
                                  acc366.add(r367);
                                }
                                s362 = acc366.done();
                              }
                              const zf::S r361 = s362;
                              acc360.add(r361);
                            }
                            s356 = acc360.done();
                          }
                          const zf::S r355 = s356;
                          acc354.add(r355);
                        }
                        s350 = acc354.done();
                      }
                      const zf::S r349 = s350;
                      acc348.add(r349);
                    }
                    s344 = acc348.done();
                  }
                  const zf::S r343 = s344;
                  acc342.add(r343);
                }
                s338 = acc342.done();
              }
              const zf::S r337 = s338;
              acc336.add(r337);
            }
            s332 = acc336.done();
          }
          const zf::S r331 = s332;
          acc330.add(r331);
        }
        s326 = acc330.done();
      }
      const zf::S r325 = s326;
      acc324.add(r325);
    }
    s320 = acc324.done();
  }
  return s320;
}
static zf::S f163(zf::Rt& rt, zf::S q122, const zf::Path& q130, const zf::Path& q162) {
  zf::Store& st = rt.st;
  zf::S s164;
  {
    zf::Acc acc168(st);
    for (zf::Arcs it165(st, q122); it165.next();) {
      rt.tick();
      const zf::Label h166 = it165.label;
      const zf::S t167 = it165.target;
      const zf::Path hp293 = zf::Path::one(h166);
      const zf::Path p294 = zf::Path::cat(q130, hp293);
      zf::S s170;
      {
        zf::Acc acc174(st);
        for (zf::Arcs it171(st, t167); it171.next();) {
          rt.tick();
          const zf::Label h172 = it171.label;
          const zf::S t173 = it171.target;
          const zf::Path hp295 = zf::Path::one(h172);
          const zf::Path p296 = zf::Path::cat(p294, hp295);
          zf::S s176;
          {
            zf::Acc acc180(st);
            for (zf::Arcs it177(st, t173); it177.next();) {
              rt.tick();
              const zf::Label h178 = it177.label;
              const zf::S t179 = it177.target;
              const zf::Path hp297 = zf::Path::one(h178);
              const zf::Path p298 = zf::Path::cat(p296, hp297);
              zf::S s182;
              {
                zf::Acc acc186(st);
                for (zf::Arcs it183(st, t179); it183.next();) {
                  rt.tick();
                  const zf::Label h184 = it183.label;
                  const zf::S t185 = it183.target;
                  const zf::Path hp299 = zf::Path::one(h184);
                  const zf::Path p300 = zf::Path::cat(p298, hp299);
                  const zf::Path p301 = zf::Path::cat(q162, p300);
                  zf::S s188;
                  {
                    zf::Acc acc192(st);
                    for (zf::Arcs it189(st, t185); it189.next();) {
                      rt.tick();
                      const zf::Label h190 = it189.label;
                      const zf::S t191 = it189.target;
                      const zf::Path hp302 = zf::Path::one(h190);
                      zf::S s194;
                      {
                        zf::Acc acc198(st);
                        for (zf::Arcs it195(st, t191); it195.next();) {
                          rt.tick();
                          const zf::Label h196 = it195.label;
                          const zf::S t197 = it195.target;
                          const zf::Path hp303 = zf::Path::one(h196);
                          const zf::Path p304 = zf::Path::cat(hp302, hp303);
                          zf::S s200;
                          {
                            zf::Acc acc204(st);
                            for (zf::Arcs it201(st, t197); it201.next();) {
                              rt.tick();
                              const zf::Label h202 = it201.label;
                              const zf::S t203 = it201.target;
                              const zf::Path hp305 = zf::Path::one(h202);
                              const zf::Path p306 = zf::Path::cat(p304, hp305);
                              zf::S s206;
                              {
                                zf::Acc acc210(st);
                                for (zf::Arcs it207(st, t203); it207.next();) {
                                  rt.tick();
                                  const zf::Label h208 = it207.label;
                                  const zf::S t209 = it207.target;
                                  const zf::Path hp307 = zf::Path::one(h208);
                                  const zf::Path p308 = zf::Path::cat(p306, hp307);
                                  zf::S s212;
                                  {
                                    zf::Acc acc216(st);
                                    for (zf::Arcs it213(st, t209); it213.next();) {
                                      rt.tick();
                                      const zf::Label h214 = it213.label;
                                      const zf::S t215 = it213.target;
                                      const zf::Path hp309 = zf::Path::one(h214);
                                      const zf::Path p310 = zf::Path::cat(p308, hp309);
                                      zf::S s218;
                                      {
                                        zf::Acc acc222(st);
                                        for (zf::Arcs it219(st, t215); it219.next();) {
                                          rt.tick();
                                          const zf::Label h220 = it219.label;
                                          const zf::S t221 = it219.target;
                                          const zf::Path hp311 = zf::Path::one(h220);
                                          const zf::Path p312 = zf::Path::cat(p310, hp311);
                                          zf::S s224;
                                          {
                                            zf::Acc acc228(st);
                                            for (zf::Arcs it225(st, t221); it225.next();) {
                                              rt.tick();
                                              const zf::Label h226 = it225.label;
                                              const zf::S t227 = it225.target;
                                              const zf::Path hp313 = zf::Path::one(h226);
                                              const zf::Path p314 = zf::Path::cat(p312, hp313);
                                              zf::S s230;
                                              {
                                                zf::Acc acc234(st);
                                                for (zf::Arcs it231(st, t227); it231.next();) {
                                                rt.tick();
                                                const zf::Label h232 = it231.label;
                                                const zf::S t233 = it231.target;
                                                const zf::Path hp315 = zf::Path::one(h232);
                                                const zf::Path p316 = zf::Path::cat(p314, hp315);
                                                const zf::Path p317 = zf::Path::cat(p301, p316);
                                                zf::S s236;
                                                {
                                                zf::Acc acc240(st);
                                                for (zf::Arcs it237(st, t233); it237.next();) {
                                                rt.tick();
                                                const zf::Label h238 = it237.label;
                                                const zf::S t239 = it237.target;
                                                const zf::Path hp279 = zf::Path::one(h238);
                                                zf::S s242;
                                                {
                                                zf::Acc acc246(st);
                                                for (zf::Arcs it243(st, t239); it243.next();) {
                                                rt.tick();
                                                const zf::Label h244 = it243.label;
                                                const zf::S t245 = it243.target;
                                                const zf::Path hp280 = zf::Path::one(h244);
                                                const zf::Path p281 = zf::Path::cat(hp279, hp280);
                                                zf::S s248;
                                                {
                                                zf::Acc acc252(st);
                                                for (zf::Arcs it249(st, t245); it249.next();) {
                                                rt.tick();
                                                const zf::Label h250 = it249.label;
                                                const zf::S t251 = it249.target;
                                                const zf::Path hp282 = zf::Path::one(h250);
                                                const zf::Path p283 = zf::Path::cat(p281, hp282);
                                                zf::S s254;
                                                {
                                                zf::Acc acc258(st);
                                                for (zf::Arcs it255(st, t251); it255.next();) {
                                                rt.tick();
                                                const zf::Label h256 = it255.label;
                                                const zf::S t257 = it255.target;
                                                const zf::Path hp284 = zf::Path::one(h256);
                                                const zf::Path p285 = zf::Path::cat(p283, hp284);
                                                zf::S s260;
                                                {
                                                zf::Acc acc264(st);
                                                for (zf::Arcs it261(st, t257); it261.next();) {
                                                rt.tick();
                                                const zf::Label h262 = it261.label;
                                                const zf::S t263 = it261.target;
                                                const zf::Path hp286 = zf::Path::one(h262);
                                                const zf::Path p287 = zf::Path::cat(p285, hp286);
                                                zf::S s266;
                                                {
                                                zf::Acc acc270(st);
                                                for (zf::Arcs it267(st, t263); it267.next();) {
                                                rt.tick();
                                                const zf::Label h268 = it267.label;
                                                const zf::S t269 = it267.target;
                                                const zf::Path hp288 = zf::Path::one(h268);
                                                const zf::Path p289 = zf::Path::cat(p287, hp288);
                                                zf::S s272;
                                                {
                                                zf::Acc acc276(st);
                                                for (zf::Arcs it273(st, t269); it273.next();) {
                                                rt.tick();
                                                const zf::Label h274 = it273.label;
                                                const zf::S t275 = it273.target;
                                                const zf::Path hp290 = zf::Path::one(h274);
                                                const zf::Path p291 = zf::Path::cat(p289, hp290);
                                                const zf::S s527 = f319(rt, t275, p291, p317);
                                                const zf::S r277 = s527;
                                                acc276.add(r277);
                                                }
                                                s272 = acc276.done();
                                                }
                                                const zf::S r271 = s272;
                                                acc270.add(r271);
                                                }
                                                s266 = acc270.done();
                                                }
                                                const zf::S r265 = s266;
                                                acc264.add(r265);
                                                }
                                                s260 = acc264.done();
                                                }
                                                const zf::S r259 = s260;
                                                acc258.add(r259);
                                                }
                                                s254 = acc258.done();
                                                }
                                                const zf::S r253 = s254;
                                                acc252.add(r253);
                                                }
                                                s248 = acc252.done();
                                                }
                                                const zf::S r247 = s248;
                                                acc246.add(r247);
                                                }
                                                s242 = acc246.done();
                                                }
                                                const zf::S r241 = s242;
                                                acc240.add(r241);
                                                }
                                                s236 = acc240.done();
                                                }
                                                const zf::S r235 = s236;
                                                acc234.add(r235);
                                                }
                                                s230 = acc234.done();
                                              }
                                              const zf::S r229 = s230;
                                              acc228.add(r229);
                                            }
                                            s224 = acc228.done();
                                          }
                                          const zf::S r223 = s224;
                                          acc222.add(r223);
                                        }
                                        s218 = acc222.done();
                                      }
                                      const zf::S r217 = s218;
                                      acc216.add(r217);
                                    }
                                    s212 = acc216.done();
                                  }
                                  const zf::S r211 = s212;
                                  acc210.add(r211);
                                }
                                s206 = acc210.done();
                              }
                              const zf::S r205 = s206;
                              acc204.add(r205);
                            }
                            s200 = acc204.done();
                          }
                          const zf::S r199 = s200;
                          acc198.add(r199);
                        }
                        s194 = acc198.done();
                      }
                      const zf::S r193 = s194;
                      acc192.add(r193);
                    }
                    s188 = acc192.done();
                  }
                  const zf::S r187 = s188;
                  acc186.add(r187);
                }
                s182 = acc186.done();
              }
              const zf::S r181 = s182;
              acc180.add(r181);
            }
            s176 = acc180.done();
          }
          const zf::S r175 = s176;
          acc174.add(r175);
        }
        s170 = acc174.done();
      }
      const zf::S r169 = s170;
      acc168.add(r169);
    }
    s164 = acc168.done();
  }
  return s164;
}
static zf::S f690(zf::Rt& rt, zf::S q649, const zf::Path& q657, const zf::Path& q689) {
  zf::Store& st = rt.st;
  zf::S s691;
  {
    zf::Acc acc695(st);
    for (zf::Arcs it692(st, q649); it692.next();) {
      rt.tick();
      const zf::Label h693 = it692.label;
      const zf::S t694 = it692.target;
      const zf::Path hp763 = zf::Path::one(h693);
      const zf::Path p764 = zf::Path::cat(q657, hp763);
      zf::S s697;
      {
        zf::Acc acc701(st);
        for (zf::Arcs it698(st, t694); it698.next();) {
          rt.tick();
          const zf::Label h699 = it698.label;
          const zf::S t700 = it698.target;
          const zf::Path hp765 = zf::Path::one(h699);
          const zf::Path p766 = zf::Path::cat(p764, hp765);
          zf::S s703;
          {
            zf::Acc acc707(st);
            for (zf::Arcs it704(st, t700); it704.next();) {
              rt.tick();
              const zf::Label h705 = it704.label;
              const zf::S t706 = it704.target;
              const zf::Path hp767 = zf::Path::one(h705);
              const zf::Path p768 = zf::Path::cat(p766, hp767);
              zf::S s709;
              {
                zf::Acc acc713(st);
                for (zf::Arcs it710(st, t706); it710.next();) {
                  rt.tick();
                  const zf::Label h711 = it710.label;
                  const zf::S t712 = it710.target;
                  const zf::Path hp769 = zf::Path::one(h711);
                  const zf::Path p770 = zf::Path::cat(p768, hp769);
                  const zf::Path p771 = zf::Path::cat(q689, p770);
                  zf::S s715;
                  {
                    zf::Acc acc719(st);
                    for (zf::Arcs it716(st, t712); it716.next();) {
                      rt.tick();
                      const zf::Label h717 = it716.label;
                      const zf::S t718 = it716.target;
                      const zf::Path hp772 = zf::Path::one(h717);
                      zf::S s721;
                      {
                        zf::Acc acc725(st);
                        for (zf::Arcs it722(st, t718); it722.next();) {
                          rt.tick();
                          const zf::Label h723 = it722.label;
                          const zf::S t724 = it722.target;
                          const zf::Path hp773 = zf::Path::one(h723);
                          const zf::Path p774 = zf::Path::cat(hp772, hp773);
                          zf::S s727;
                          {
                            zf::Acc acc731(st);
                            for (zf::Arcs it728(st, t724); it728.next();) {
                              rt.tick();
                              const zf::Label h729 = it728.label;
                              const zf::S t730 = it728.target;
                              const zf::Path hp775 = zf::Path::one(h729);
                              const zf::Path p776 = zf::Path::cat(p774, hp775);
                              zf::S s733;
                              {
                                zf::Acc acc737(st);
                                for (zf::Arcs it734(st, t730); it734.next();) {
                                  rt.tick();
                                  const zf::Label h735 = it734.label;
                                  const zf::S t736 = it734.target;
                                  const zf::Path hp777 = zf::Path::one(h735);
                                  const zf::Path p778 = zf::Path::cat(p776, hp777);
                                  zf::S s739;
                                  {
                                    zf::Acc acc743(st);
                                    for (zf::Arcs it740(st, t736); it740.next();) {
                                      rt.tick();
                                      const zf::Label h741 = it740.label;
                                      const zf::S t742 = it740.target;
                                      const zf::Path hp779 = zf::Path::one(h741);
                                      const zf::Path p780 = zf::Path::cat(p778, hp779);
                                      zf::S s745;
                                      {
                                        zf::Acc acc749(st);
                                        for (zf::Arcs it746(st, t742); it746.next();) {
                                          rt.tick();
                                          const zf::Label h747 = it746.label;
                                          const zf::S t748 = it746.target;
                                          const zf::Path hp781 = zf::Path::one(h747);
                                          const zf::Path p782 = zf::Path::cat(p780, hp781);
                                          zf::S s751;
                                          {
                                            zf::Acc acc755(st);
                                            for (zf::Arcs it752(st, t748); it752.next();) {
                                              rt.tick();
                                              const zf::Label h753 = it752.label;
                                              const zf::S t754 = it752.target;
                                              const zf::Path hp783 = zf::Path::one(h753);
                                              const zf::Path p784 = zf::Path::cat(p782, hp783);
                                              zf::S s757;
                                              {
                                                zf::Acc acc761(st);
                                                for (zf::Arcs it758(st, t754); it758.next();) {
                                                rt.tick();
                                                const zf::Label h759 = it758.label;
                                                const zf::S t760 = it758.target;
                                                const zf::Path hp785 = zf::Path::one(h759);
                                                const zf::Path p786 = zf::Path::cat(p784, hp785);
                                                const zf::Path p787 = zf::Path::cat(p771, p786);
                                                const zf::S r762 = zf::mat(st, zf::single(st, p787));
                                                acc761.add(r762);
                                                }
                                                s757 = acc761.done();
                                              }
                                              const zf::S r756 = s757;
                                              acc755.add(r756);
                                            }
                                            s751 = acc755.done();
                                          }
                                          const zf::S r750 = s751;
                                          acc749.add(r750);
                                        }
                                        s745 = acc749.done();
                                      }
                                      const zf::S r744 = s745;
                                      acc743.add(r744);
                                    }
                                    s739 = acc743.done();
                                  }
                                  const zf::S r738 = s739;
                                  acc737.add(r738);
                                }
                                s733 = acc737.done();
                              }
                              const zf::S r732 = s733;
                              acc731.add(r732);
                            }
                            s727 = acc731.done();
                          }
                          const zf::S r726 = s727;
                          acc725.add(r726);
                        }
                        s721 = acc725.done();
                      }
                      const zf::S r720 = s721;
                      acc719.add(r720);
                    }
                    s715 = acc719.done();
                  }
                  const zf::S r714 = s715;
                  acc713.add(r714);
                }
                s709 = acc713.done();
              }
              const zf::S r708 = s709;
              acc707.add(r708);
            }
            s703 = acc707.done();
          }
          const zf::S r702 = s703;
          acc701.add(r702);
        }
        s697 = acc701.done();
      }
      const zf::S r696 = s697;
      acc695.add(r696);
    }
    s691 = acc695.done();
  }
  return s691;
}
static zf::S f950(zf::Rt& rt, zf::S q909, const zf::Path& q917, const zf::Path& q949) {
  zf::Store& st = rt.st;
  zf::S s951;
  {
    zf::Acc acc955(st);
    for (zf::Arcs it952(st, q909); it952.next();) {
      rt.tick();
      const zf::Label h953 = it952.label;
      const zf::S t954 = it952.target;
      const zf::Path hp1023 = zf::Path::one(h953);
      const zf::Path p1024 = zf::Path::cat(q917, hp1023);
      zf::S s957;
      {
        zf::Acc acc961(st);
        for (zf::Arcs it958(st, t954); it958.next();) {
          rt.tick();
          const zf::Label h959 = it958.label;
          const zf::S t960 = it958.target;
          const zf::Path hp1025 = zf::Path::one(h959);
          const zf::Path p1026 = zf::Path::cat(p1024, hp1025);
          zf::S s963;
          {
            zf::Acc acc967(st);
            for (zf::Arcs it964(st, t960); it964.next();) {
              rt.tick();
              const zf::Label h965 = it964.label;
              const zf::S t966 = it964.target;
              const zf::Path hp1027 = zf::Path::one(h965);
              const zf::Path p1028 = zf::Path::cat(p1026, hp1027);
              zf::S s969;
              {
                zf::Acc acc973(st);
                for (zf::Arcs it970(st, t966); it970.next();) {
                  rt.tick();
                  const zf::Label h971 = it970.label;
                  const zf::S t972 = it970.target;
                  const zf::Path hp1029 = zf::Path::one(h971);
                  const zf::Path p1030 = zf::Path::cat(p1028, hp1029);
                  const zf::Path p1031 = zf::Path::cat(q949, p1030);
                  zf::S s975;
                  {
                    zf::Acc acc979(st);
                    for (zf::Arcs it976(st, t972); it976.next();) {
                      rt.tick();
                      const zf::Label h977 = it976.label;
                      const zf::S t978 = it976.target;
                      const zf::Path hp1032 = zf::Path::one(h977);
                      zf::S s981;
                      {
                        zf::Acc acc985(st);
                        for (zf::Arcs it982(st, t978); it982.next();) {
                          rt.tick();
                          const zf::Label h983 = it982.label;
                          const zf::S t984 = it982.target;
                          const zf::Path hp1033 = zf::Path::one(h983);
                          const zf::Path p1034 = zf::Path::cat(hp1032, hp1033);
                          zf::S s987;
                          {
                            zf::Acc acc991(st);
                            for (zf::Arcs it988(st, t984); it988.next();) {
                              rt.tick();
                              const zf::Label h989 = it988.label;
                              const zf::S t990 = it988.target;
                              const zf::Path hp1035 = zf::Path::one(h989);
                              const zf::Path p1036 = zf::Path::cat(p1034, hp1035);
                              zf::S s993;
                              {
                                zf::Acc acc997(st);
                                for (zf::Arcs it994(st, t990); it994.next();) {
                                  rt.tick();
                                  const zf::Label h995 = it994.label;
                                  const zf::S t996 = it994.target;
                                  const zf::Path hp1037 = zf::Path::one(h995);
                                  const zf::Path p1038 = zf::Path::cat(p1036, hp1037);
                                  zf::S s999;
                                  {
                                    zf::Acc acc1003(st);
                                    for (zf::Arcs it1000(st, t996); it1000.next();) {
                                      rt.tick();
                                      const zf::Label h1001 = it1000.label;
                                      const zf::S t1002 = it1000.target;
                                      const zf::Path hp1039 = zf::Path::one(h1001);
                                      const zf::Path p1040 = zf::Path::cat(p1038, hp1039);
                                      zf::S s1005;
                                      {
                                        zf::Acc acc1009(st);
                                        for (zf::Arcs it1006(st, t1002); it1006.next();) {
                                          rt.tick();
                                          const zf::Label h1007 = it1006.label;
                                          const zf::S t1008 = it1006.target;
                                          const zf::Path hp1041 = zf::Path::one(h1007);
                                          const zf::Path p1042 = zf::Path::cat(p1040, hp1041);
                                          zf::S s1011;
                                          {
                                            zf::Acc acc1015(st);
                                            for (zf::Arcs it1012(st, t1008); it1012.next();) {
                                              rt.tick();
                                              const zf::Label h1013 = it1012.label;
                                              const zf::S t1014 = it1012.target;
                                              const zf::Path hp1043 = zf::Path::one(h1013);
                                              const zf::Path p1044 = zf::Path::cat(p1042, hp1043);
                                              zf::S s1017;
                                              {
                                                zf::Acc acc1021(st);
                                                for (zf::Arcs it1018(st, t1014); it1018.next();) {
                                                rt.tick();
                                                const zf::Label h1019 = it1018.label;
                                                const zf::S t1020 = it1018.target;
                                                const zf::Path hp1045 = zf::Path::one(h1019);
                                                const zf::Path p1046 = zf::Path::cat(p1044, hp1045);
                                                const zf::Path p1047 = zf::Path::cat(p1031, p1046);
                                                const zf::S r1022 = zf::mat(st, zf::single(st, p1047));
                                                acc1021.add(r1022);
                                                }
                                                s1017 = acc1021.done();
                                              }
                                              const zf::S r1016 = s1017;
                                              acc1015.add(r1016);
                                            }
                                            s1011 = acc1015.done();
                                          }
                                          const zf::S r1010 = s1011;
                                          acc1009.add(r1010);
                                        }
                                        s1005 = acc1009.done();
                                      }
                                      const zf::S r1004 = s1005;
                                      acc1003.add(r1004);
                                    }
                                    s999 = acc1003.done();
                                  }
                                  const zf::S r998 = s999;
                                  acc997.add(r998);
                                }
                                s993 = acc997.done();
                              }
                              const zf::S r992 = s993;
                              acc991.add(r992);
                            }
                            s987 = acc991.done();
                          }
                          const zf::S r986 = s987;
                          acc985.add(r986);
                        }
                        s981 = acc985.done();
                      }
                      const zf::S r980 = s981;
                      acc979.add(r980);
                    }
                    s975 = acc979.done();
                  }
                  const zf::S r974 = s975;
                  acc973.add(r974);
                }
                s969 = acc973.done();
              }
              const zf::S r968 = s969;
              acc967.add(r968);
            }
            s963 = acc967.done();
          }
          const zf::S r962 = s963;
          acc961.add(r962);
        }
        s957 = acc961.done();
      }
      const zf::S r956 = s957;
      acc955.add(r956);
    }
    s951 = acc955.done();
  }
  return s951;
}
static zf::S f1218(zf::Rt& rt, zf::S q1171, const zf::Path& q1179, const zf::Path& q1211, zf::S q1212, zf::S q1213, zf::S q1214, zf::S q1215, zf::S q1216, zf::S q1217) {
  zf::Store& st = rt.st;
  zf::S s1219;
  {
    zf::Acc acc1223(st);
    for (zf::Arcs it1220(st, q1171); it1220.next();) {
      rt.tick();
      const zf::Label h1221 = it1220.label;
      const zf::S t1222 = it1220.target;
      const zf::Path hp1292 = zf::Path::one(h1221);
      const zf::Path p1293 = zf::Path::cat(q1179, hp1292);
      zf::S s1225;
      {
        zf::Acc acc1229(st);
        for (zf::Arcs it1226(st, t1222); it1226.next();) {
          rt.tick();
          const zf::Label h1227 = it1226.label;
          const zf::S t1228 = it1226.target;
          const zf::Path hp1294 = zf::Path::one(h1227);
          const zf::Path p1295 = zf::Path::cat(p1293, hp1294);
          zf::S s1231;
          {
            zf::Acc acc1235(st);
            for (zf::Arcs it1232(st, t1228); it1232.next();) {
              rt.tick();
              const zf::Label h1233 = it1232.label;
              const zf::S t1234 = it1232.target;
              const zf::Path hp1296 = zf::Path::one(h1233);
              const zf::Path p1297 = zf::Path::cat(p1295, hp1296);
              zf::S s1237;
              {
                zf::Acc acc1241(st);
                for (zf::Arcs it1238(st, t1234); it1238.next();) {
                  rt.tick();
                  const zf::Label h1239 = it1238.label;
                  const zf::S t1240 = it1238.target;
                  const zf::Path hp1298 = zf::Path::one(h1239);
                  const zf::Path p1299 = zf::Path::cat(p1297, hp1298);
                  const zf::Path p1300 = zf::Path::cat(q1211, p1299);
                  zf::S s1243;
                  {
                    zf::Acc acc1247(st);
                    for (zf::Arcs it1244(st, t1240); it1244.next();) {
                      rt.tick();
                      const zf::Label h1245 = it1244.label;
                      const zf::S t1246 = it1244.target;
                      const zf::Path hp1301 = zf::Path::one(h1245);
                      zf::S s1249;
                      {
                        zf::Acc acc1253(st);
                        for (zf::Arcs it1250(st, t1246); it1250.next();) {
                          rt.tick();
                          const zf::Label h1251 = it1250.label;
                          const zf::S t1252 = it1250.target;
                          const zf::Path hp1302 = zf::Path::one(h1251);
                          const zf::Path p1303 = zf::Path::cat(hp1301, hp1302);
                          zf::S s1255;
                          {
                            zf::Acc acc1259(st);
                            for (zf::Arcs it1256(st, t1252); it1256.next();) {
                              rt.tick();
                              const zf::Label h1257 = it1256.label;
                              const zf::S t1258 = it1256.target;
                              const zf::Path hp1304 = zf::Path::one(h1257);
                              const zf::Path p1305 = zf::Path::cat(p1303, hp1304);
                              zf::S s1261;
                              {
                                zf::Acc acc1265(st);
                                for (zf::Arcs it1262(st, t1258); it1262.next();) {
                                  rt.tick();
                                  const zf::Label h1263 = it1262.label;
                                  const zf::S t1264 = it1262.target;
                                  const zf::Path hp1306 = zf::Path::one(h1263);
                                  const zf::Path p1307 = zf::Path::cat(p1305, hp1306);
                                  zf::S s1267;
                                  {
                                    zf::Acc acc1271(st);
                                    for (zf::Arcs it1268(st, t1264); it1268.next();) {
                                      rt.tick();
                                      const zf::Label h1269 = it1268.label;
                                      const zf::S t1270 = it1268.target;
                                      const zf::Path hp1308 = zf::Path::one(h1269);
                                      const zf::Path p1309 = zf::Path::cat(p1307, hp1308);
                                      zf::S s1273;
                                      {
                                        zf::Acc acc1277(st);
                                        for (zf::Arcs it1274(st, t1270); it1274.next();) {
                                          rt.tick();
                                          const zf::Label h1275 = it1274.label;
                                          const zf::S t1276 = it1274.target;
                                          const zf::Path hp1310 = zf::Path::one(h1275);
                                          const zf::Path p1311 = zf::Path::cat(p1309, hp1310);
                                          zf::S s1279;
                                          {
                                            zf::Acc acc1283(st);
                                            for (zf::Arcs it1280(st, t1276); it1280.next();) {
                                              rt.tick();
                                              const zf::Label h1281 = it1280.label;
                                              const zf::S t1282 = it1280.target;
                                              const zf::Path hp1312 = zf::Path::one(h1281);
                                              const zf::Path p1313 = zf::Path::cat(p1311, hp1312);
                                              zf::S s1285;
                                              {
                                                zf::Acc acc1289(st);
                                                for (zf::Arcs it1286(st, t1282); it1286.next();) {
                                                rt.tick();
                                                const zf::Label h1287 = it1286.label;
                                                const zf::S t1288 = it1286.target;
                                                const zf::Path hp1314 = zf::Path::one(h1287);
                                                const zf::Path p1315 = zf::Path::cat(p1313, hp1314);
                                                const zf::Path p1316 = zf::Path::cat(p1300, p1315);
                                                const zf::S s1317 = zf::mat(st, zf::single(st, p1316));
                                                zf::S s1291;
                                                {
                                                zf::S cur1318 = s1317;
                                                zf::S delta1319 = s1317;
                                                for (;;) {
                                                rt.tick();
                                                const zf::S step1320 = zf::mat(st, zf::inter(zf::uni(zf::base(delta1319), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q1213), zf::inter(zf::base(delta1319), zf::base(q1212)))))))))))))))))))))))))))))))))))), zf::base(q1212)));
                                                delta1319 = st.sub(step1320, cur1318);
                                                if (delta1319 == zf::kEmpty) break;
                                                cur1318 = st.uni(cur1318, delta1319);
                                                }
                                                s1291 = cur1318;
                                                }
                                                zf::S s1321;
                                                {
                                                zf::S cur1322 = s1317;
                                                zf::S delta1323 = s1317;
                                                for (;;) {
                                                rt.tick();
                                                const zf::S step1324 = zf::mat(st, zf::inter(zf::uni(zf::base(delta1323), zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::tails_union(st, zf::res(st, zf::base(q1214), zf::inter(zf::base(delta1323), zf::base(q1212)))))))))))))))))))))))))))))))))))), zf::base(q1212)));
                                                delta1323 = st.sub(step1324, cur1322);
                                                if (delta1323 == zf::kEmpty) break;
                                                cur1322 = st.uni(cur1322, delta1323);
                                                }
                                                s1321 = cur1322;
                                                }
                                                const zf::S s1325 = zf::mat(st, zf::sub(zf::inter(zf::base(s1291), zf::base(s1321)), zf::base(s1317)));
                                                const zf::S s1326 = r0(rt, q1213, q1214, zf::mat(st, zf::sub(zf::base(s1291), zf::base(s1321))));
                                                const zf::S s1327 = r0(rt, q1213, q1214, zf::mat(st, zf::sub(zf::base(s1321), zf::base(s1291))));
                                                const zf::S s1328 = r0(rt, q1213, q1214, zf::mat(st, zf::sub(zf::sub(zf::base(q1212), zf::base(s1291)), zf::base(s1321))));
                                                const zf::S r1290 = zf::mat(st, zf::union_of({zf::mat(st, zf::wrap(zf::base(s1325), p1316)), s1326, s1327, s1328}));
                                                acc1289.add(r1290);
                                                }
                                                s1285 = acc1289.done();
                                              }
                                              const zf::S r1284 = s1285;
                                              acc1283.add(r1284);
                                            }
                                            s1279 = acc1283.done();
                                          }
                                          const zf::S r1278 = s1279;
                                          acc1277.add(r1278);
                                        }
                                        s1273 = acc1277.done();
                                      }
                                      const zf::S r1272 = s1273;
                                      acc1271.add(r1272);
                                    }
                                    s1267 = acc1271.done();
                                  }
                                  const zf::S r1266 = s1267;
                                  acc1265.add(r1266);
                                }
                                s1261 = acc1265.done();
                              }
                              const zf::S r1260 = s1261;
                              acc1259.add(r1260);
                            }
                            s1255 = acc1259.done();
                          }
                          const zf::S r1254 = s1255;
                          acc1253.add(r1254);
                        }
                        s1249 = acc1253.done();
                      }
                      const zf::S r1248 = s1249;
                      acc1247.add(r1248);
                    }
                    s1243 = acc1247.done();
                  }
                  const zf::S r1242 = s1243;
                  acc1241.add(r1242);
                }
                s1237 = acc1241.done();
              }
              const zf::S r1236 = s1237;
              acc1235.add(r1236);
            }
            s1231 = acc1235.done();
          }
          const zf::S r1230 = s1231;
          acc1229.add(r1230);
        }
        s1225 = acc1229.done();
      }
      const zf::S r1224 = s1225;
      acc1223.add(r1224);
    }
    s1219 = acc1223.done();
  }
  return s1219;
}
static zf::S r0(zf::Rt& rt, zf::S b0, zf::S b1, zf::S b2) {
  zf::Store& st = rt.st;
  zf::Frame fr(rt);
  const zf::S s1051 = st.take(b2, 0, 1u);
  zf::S s1050;
  {
    zf::Acc acc1055(st);
    for (zf::Arcs it1052(st, s1051); it1052.next();) {
      rt.tick();
      const zf::Label h1053 = it1052.label;
      const zf::S t1054 = it1052.target;
      const zf::Path hp1180 = zf::Path::one(h1053);
      zf::S s1057;
      {
        zf::Acc acc1061(st);
        for (zf::Arcs it1058(st, t1054); it1058.next();) {
          rt.tick();
          const zf::Label h1059 = it1058.label;
          const zf::S t1060 = it1058.target;
          const zf::Path hp1181 = zf::Path::one(h1059);
          const zf::Path p1182 = zf::Path::cat(hp1180, hp1181);
          zf::S s1063;
          {
            zf::Acc acc1067(st);
            for (zf::Arcs it1064(st, t1060); it1064.next();) {
              rt.tick();
              const zf::Label h1065 = it1064.label;
              const zf::S t1066 = it1064.target;
              const zf::Path hp1183 = zf::Path::one(h1065);
              const zf::Path p1184 = zf::Path::cat(p1182, hp1183);
              zf::S s1069;
              {
                zf::Acc acc1073(st);
                for (zf::Arcs it1070(st, t1066); it1070.next();) {
                  rt.tick();
                  const zf::Label h1071 = it1070.label;
                  const zf::S t1072 = it1070.target;
                  const zf::Path hp1185 = zf::Path::one(h1071);
                  const zf::Path p1186 = zf::Path::cat(p1184, hp1185);
                  zf::S s1075;
                  {
                    zf::Acc acc1079(st);
                    for (zf::Arcs it1076(st, t1072); it1076.next();) {
                      rt.tick();
                      const zf::Label h1077 = it1076.label;
                      const zf::S t1078 = it1076.target;
                      const zf::Path hp1187 = zf::Path::one(h1077);
                      const zf::Path p1188 = zf::Path::cat(p1186, hp1187);
                      zf::S s1081;
                      {
                        zf::Acc acc1085(st);
                        for (zf::Arcs it1082(st, t1078); it1082.next();) {
                          rt.tick();
                          const zf::Label h1083 = it1082.label;
                          const zf::S t1084 = it1082.target;
                          const zf::Path hp1189 = zf::Path::one(h1083);
                          const zf::Path p1190 = zf::Path::cat(p1188, hp1189);
                          zf::S s1087;
                          {
                            zf::Acc acc1091(st);
                            for (zf::Arcs it1088(st, t1084); it1088.next();) {
                              rt.tick();
                              const zf::Label h1089 = it1088.label;
                              const zf::S t1090 = it1088.target;
                              const zf::Path hp1191 = zf::Path::one(h1089);
                              const zf::Path p1192 = zf::Path::cat(p1190, hp1191);
                              zf::S s1093;
                              {
                                zf::Acc acc1097(st);
                                for (zf::Arcs it1094(st, t1090); it1094.next();) {
                                  rt.tick();
                                  const zf::Label h1095 = it1094.label;
                                  const zf::S t1096 = it1094.target;
                                  const zf::Path hp1193 = zf::Path::one(h1095);
                                  const zf::Path p1194 = zf::Path::cat(p1192, hp1193);
                                  zf::S s1099;
                                  {
                                    zf::Acc acc1103(st);
                                    for (zf::Arcs it1100(st, t1096); it1100.next();) {
                                      rt.tick();
                                      const zf::Label h1101 = it1100.label;
                                      const zf::S t1102 = it1100.target;
                                      const zf::Path hp1195 = zf::Path::one(h1101);
                                      zf::S s1105;
                                      {
                                        zf::Acc acc1109(st);
                                        for (zf::Arcs it1106(st, t1102); it1106.next();) {
                                          rt.tick();
                                          const zf::Label h1107 = it1106.label;
                                          const zf::S t1108 = it1106.target;
                                          const zf::Path hp1196 = zf::Path::one(h1107);
                                          const zf::Path p1197 = zf::Path::cat(hp1195, hp1196);
                                          zf::S s1111;
                                          {
                                            zf::Acc acc1115(st);
                                            for (zf::Arcs it1112(st, t1108); it1112.next();) {
                                              rt.tick();
                                              const zf::Label h1113 = it1112.label;
                                              const zf::S t1114 = it1112.target;
                                              const zf::Path hp1198 = zf::Path::one(h1113);
                                              const zf::Path p1199 = zf::Path::cat(p1197, hp1198);
                                              zf::S s1117;
                                              {
                                                zf::Acc acc1121(st);
                                                for (zf::Arcs it1118(st, t1114); it1118.next();) {
                                                rt.tick();
                                                const zf::Label h1119 = it1118.label;
                                                const zf::S t1120 = it1118.target;
                                                const zf::Path hp1200 = zf::Path::one(h1119);
                                                const zf::Path p1201 = zf::Path::cat(p1199, hp1200);
                                                zf::S s1123;
                                                {
                                                zf::Acc acc1127(st);
                                                for (zf::Arcs it1124(st, t1120); it1124.next();) {
                                                rt.tick();
                                                const zf::Label h1125 = it1124.label;
                                                const zf::S t1126 = it1124.target;
                                                const zf::Path hp1202 = zf::Path::one(h1125);
                                                const zf::Path p1203 = zf::Path::cat(p1201, hp1202);
                                                zf::S s1129;
                                                {
                                                zf::Acc acc1133(st);
                                                for (zf::Arcs it1130(st, t1126); it1130.next();) {
                                                rt.tick();
                                                const zf::Label h1131 = it1130.label;
                                                const zf::S t1132 = it1130.target;
                                                const zf::Path hp1204 = zf::Path::one(h1131);
                                                const zf::Path p1205 = zf::Path::cat(p1203, hp1204);
                                                zf::S s1135;
                                                {
                                                zf::Acc acc1139(st);
                                                for (zf::Arcs it1136(st, t1132); it1136.next();) {
                                                rt.tick();
                                                const zf::Label h1137 = it1136.label;
                                                const zf::S t1138 = it1136.target;
                                                const zf::Path hp1206 = zf::Path::one(h1137);
                                                const zf::Path p1207 = zf::Path::cat(p1205, hp1206);
                                                zf::S s1141;
                                                {
                                                zf::Acc acc1145(st);
                                                for (zf::Arcs it1142(st, t1138); it1142.next();) {
                                                rt.tick();
                                                const zf::Label h1143 = it1142.label;
                                                const zf::S t1144 = it1142.target;
                                                const zf::Path hp1208 = zf::Path::one(h1143);
                                                const zf::Path p1209 = zf::Path::cat(p1207, hp1208);
                                                const zf::Path p1210 = zf::Path::cat(p1194, p1209);
                                                zf::S s1147;
                                                {
                                                zf::Acc acc1151(st);
                                                for (zf::Arcs it1148(st, t1144); it1148.next();) {
                                                rt.tick();
                                                const zf::Label h1149 = it1148.label;
                                                const zf::S t1150 = it1148.target;
                                                const zf::Path hp1172 = zf::Path::one(h1149);
                                                zf::S s1153;
                                                {
                                                zf::Acc acc1157(st);
                                                for (zf::Arcs it1154(st, t1150); it1154.next();) {
                                                rt.tick();
                                                const zf::Label h1155 = it1154.label;
                                                const zf::S t1156 = it1154.target;
                                                const zf::Path hp1173 = zf::Path::one(h1155);
                                                const zf::Path p1174 = zf::Path::cat(hp1172, hp1173);
                                                zf::S s1159;
                                                {
                                                zf::Acc acc1163(st);
                                                for (zf::Arcs it1160(st, t1156); it1160.next();) {
                                                rt.tick();
                                                const zf::Label h1161 = it1160.label;
                                                const zf::S t1162 = it1160.target;
                                                const zf::Path hp1175 = zf::Path::one(h1161);
                                                const zf::Path p1176 = zf::Path::cat(p1174, hp1175);
                                                zf::S s1165;
                                                {
                                                zf::Acc acc1169(st);
                                                for (zf::Arcs it1166(st, t1162); it1166.next();) {
                                                rt.tick();
                                                const zf::Label h1167 = it1166.label;
                                                const zf::S t1168 = it1166.target;
                                                const zf::Path hp1177 = zf::Path::one(h1167);
                                                const zf::Path p1178 = zf::Path::cat(p1176, hp1177);
                                                const zf::S s1329 = f1218(rt, t1168, p1178, p1210, b2, b0, b1, b0, b1, b2);
                                                const zf::S r1170 = s1329;
                                                acc1169.add(r1170);
                                                }
                                                s1165 = acc1169.done();
                                                }
                                                const zf::S r1164 = s1165;
                                                acc1163.add(r1164);
                                                }
                                                s1159 = acc1163.done();
                                                }
                                                const zf::S r1158 = s1159;
                                                acc1157.add(r1158);
                                                }
                                                s1153 = acc1157.done();
                                                }
                                                const zf::S r1152 = s1153;
                                                acc1151.add(r1152);
                                                }
                                                s1147 = acc1151.done();
                                                }
                                                const zf::S r1146 = s1147;
                                                acc1145.add(r1146);
                                                }
                                                s1141 = acc1145.done();
                                                }
                                                const zf::S r1140 = s1141;
                                                acc1139.add(r1140);
                                                }
                                                s1135 = acc1139.done();
                                                }
                                                const zf::S r1134 = s1135;
                                                acc1133.add(r1134);
                                                }
                                                s1129 = acc1133.done();
                                                }
                                                const zf::S r1128 = s1129;
                                                acc1127.add(r1128);
                                                }
                                                s1123 = acc1127.done();
                                                }
                                                const zf::S r1122 = s1123;
                                                acc1121.add(r1122);
                                                }
                                                s1117 = acc1121.done();
                                              }
                                              const zf::S r1116 = s1117;
                                              acc1115.add(r1116);
                                            }
                                            s1111 = acc1115.done();
                                          }
                                          const zf::S r1110 = s1111;
                                          acc1109.add(r1110);
                                        }
                                        s1105 = acc1109.done();
                                      }
                                      const zf::S r1104 = s1105;
                                      acc1103.add(r1104);
                                    }
                                    s1099 = acc1103.done();
                                  }
                                  const zf::S r1098 = s1099;
                                  acc1097.add(r1098);
                                }
                                s1093 = acc1097.done();
                              }
                              const zf::S r1092 = s1093;
                              acc1091.add(r1092);
                            }
                            s1087 = acc1091.done();
                          }
                          const zf::S r1086 = s1087;
                          acc1085.add(r1086);
                        }
                        s1081 = acc1085.done();
                      }
                      const zf::S r1080 = s1081;
                      acc1079.add(r1080);
                    }
                    s1075 = acc1079.done();
                  }
                  const zf::S r1074 = s1075;
                  acc1073.add(r1074);
                }
                s1069 = acc1073.done();
              }
              const zf::S r1068 = s1069;
              acc1067.add(r1068);
            }
            s1063 = acc1067.done();
          }
          const zf::S r1062 = s1063;
          acc1061.add(r1062);
        }
        s1057 = acc1061.done();
      }
      const zf::S r1056 = s1057;
      acc1055.add(r1056);
    }
    s1050 = acc1055.done();
  }
  return s1050;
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
      const zf::Path hp131 = zf::Path::one(h4);
      zf::S s8;
      {
        zf::Acc acc12(st);
        for (zf::Arcs it9(st, t5); it9.next();) {
          rt.tick();
          const zf::Label h10 = it9.label;
          const zf::S t11 = it9.target;
          const zf::Path hp132 = zf::Path::one(h10);
          const zf::Path p133 = zf::Path::cat(hp131, hp132);
          zf::S s14;
          {
            zf::Acc acc18(st);
            for (zf::Arcs it15(st, t11); it15.next();) {
              rt.tick();
              const zf::Label h16 = it15.label;
              const zf::S t17 = it15.target;
              const zf::Path hp134 = zf::Path::one(h16);
              const zf::Path p135 = zf::Path::cat(p133, hp134);
              zf::S s20;
              {
                zf::Acc acc24(st);
                for (zf::Arcs it21(st, t17); it21.next();) {
                  rt.tick();
                  const zf::Label h22 = it21.label;
                  const zf::S t23 = it21.target;
                  const zf::Path hp136 = zf::Path::one(h22);
                  const zf::Path p137 = zf::Path::cat(p135, hp136);
                  zf::S s26;
                  {
                    zf::Acc acc30(st);
                    for (zf::Arcs it27(st, t23); it27.next();) {
                      rt.tick();
                      const zf::Label h28 = it27.label;
                      const zf::S t29 = it27.target;
                      const zf::Path hp138 = zf::Path::one(h28);
                      const zf::Path p139 = zf::Path::cat(p137, hp138);
                      zf::S s32;
                      {
                        zf::Acc acc36(st);
                        for (zf::Arcs it33(st, t29); it33.next();) {
                          rt.tick();
                          const zf::Label h34 = it33.label;
                          const zf::S t35 = it33.target;
                          const zf::Path hp140 = zf::Path::one(h34);
                          const zf::Path p141 = zf::Path::cat(p139, hp140);
                          zf::S s38;
                          {
                            zf::Acc acc42(st);
                            for (zf::Arcs it39(st, t35); it39.next();) {
                              rt.tick();
                              const zf::Label h40 = it39.label;
                              const zf::S t41 = it39.target;
                              const zf::Path hp142 = zf::Path::one(h40);
                              const zf::Path p143 = zf::Path::cat(p141, hp142);
                              zf::S s44;
                              {
                                zf::Acc acc48(st);
                                for (zf::Arcs it45(st, t41); it45.next();) {
                                  rt.tick();
                                  const zf::Label h46 = it45.label;
                                  const zf::S t47 = it45.target;
                                  const zf::Path hp144 = zf::Path::one(h46);
                                  const zf::Path p145 = zf::Path::cat(p143, hp144);
                                  zf::S s50;
                                  {
                                    zf::Acc acc54(st);
                                    for (zf::Arcs it51(st, t47); it51.next();) {
                                      rt.tick();
                                      const zf::Label h52 = it51.label;
                                      const zf::S t53 = it51.target;
                                      const zf::Path hp146 = zf::Path::one(h52);
                                      zf::S s56;
                                      {
                                        zf::Acc acc60(st);
                                        for (zf::Arcs it57(st, t53); it57.next();) {
                                          rt.tick();
                                          const zf::Label h58 = it57.label;
                                          const zf::S t59 = it57.target;
                                          const zf::Path hp147 = zf::Path::one(h58);
                                          const zf::Path p148 = zf::Path::cat(hp146, hp147);
                                          zf::S s62;
                                          {
                                            zf::Acc acc66(st);
                                            for (zf::Arcs it63(st, t59); it63.next();) {
                                              rt.tick();
                                              const zf::Label h64 = it63.label;
                                              const zf::S t65 = it63.target;
                                              const zf::Path hp149 = zf::Path::one(h64);
                                              const zf::Path p150 = zf::Path::cat(p148, hp149);
                                              zf::S s68;
                                              {
                                                zf::Acc acc72(st);
                                                for (zf::Arcs it69(st, t65); it69.next();) {
                                                rt.tick();
                                                const zf::Label h70 = it69.label;
                                                const zf::S t71 = it69.target;
                                                const zf::Path hp151 = zf::Path::one(h70);
                                                const zf::Path p152 = zf::Path::cat(p150, hp151);
                                                zf::S s74;
                                                {
                                                zf::Acc acc78(st);
                                                for (zf::Arcs it75(st, t71); it75.next();) {
                                                rt.tick();
                                                const zf::Label h76 = it75.label;
                                                const zf::S t77 = it75.target;
                                                const zf::Path hp153 = zf::Path::one(h76);
                                                const zf::Path p154 = zf::Path::cat(p152, hp153);
                                                zf::S s80;
                                                {
                                                zf::Acc acc84(st);
                                                for (zf::Arcs it81(st, t77); it81.next();) {
                                                rt.tick();
                                                const zf::Label h82 = it81.label;
                                                const zf::S t83 = it81.target;
                                                const zf::Path hp155 = zf::Path::one(h82);
                                                const zf::Path p156 = zf::Path::cat(p154, hp155);
                                                zf::S s86;
                                                {
                                                zf::Acc acc90(st);
                                                for (zf::Arcs it87(st, t83); it87.next();) {
                                                rt.tick();
                                                const zf::Label h88 = it87.label;
                                                const zf::S t89 = it87.target;
                                                const zf::Path hp157 = zf::Path::one(h88);
                                                const zf::Path p158 = zf::Path::cat(p156, hp157);
                                                zf::S s92;
                                                {
                                                zf::Acc acc96(st);
                                                for (zf::Arcs it93(st, t89); it93.next();) {
                                                rt.tick();
                                                const zf::Label h94 = it93.label;
                                                const zf::S t95 = it93.target;
                                                const zf::Path hp159 = zf::Path::one(h94);
                                                const zf::Path p160 = zf::Path::cat(p158, hp159);
                                                const zf::Path p161 = zf::Path::cat(p145, p160);
                                                zf::S s98;
                                                {
                                                zf::Acc acc102(st);
                                                for (zf::Arcs it99(st, t95); it99.next();) {
                                                rt.tick();
                                                const zf::Label h100 = it99.label;
                                                const zf::S t101 = it99.target;
                                                const zf::Path hp123 = zf::Path::one(h100);
                                                zf::S s104;
                                                {
                                                zf::Acc acc108(st);
                                                for (zf::Arcs it105(st, t101); it105.next();) {
                                                rt.tick();
                                                const zf::Label h106 = it105.label;
                                                const zf::S t107 = it105.target;
                                                const zf::Path hp124 = zf::Path::one(h106);
                                                const zf::Path p125 = zf::Path::cat(hp123, hp124);
                                                zf::S s110;
                                                {
                                                zf::Acc acc114(st);
                                                for (zf::Arcs it111(st, t107); it111.next();) {
                                                rt.tick();
                                                const zf::Label h112 = it111.label;
                                                const zf::S t113 = it111.target;
                                                const zf::Path hp126 = zf::Path::one(h112);
                                                const zf::Path p127 = zf::Path::cat(p125, hp126);
                                                zf::S s116;
                                                {
                                                zf::Acc acc120(st);
                                                for (zf::Arcs it117(st, t113); it117.next();) {
                                                rt.tick();
                                                const zf::Label h118 = it117.label;
                                                const zf::S t119 = it117.target;
                                                const zf::Path hp128 = zf::Path::one(h118);
                                                const zf::Path p129 = zf::Path::cat(p127, hp128);
                                                const zf::S s528 = f163(rt, t119, p129, p161);
                                                const zf::S r121 = s528;
                                                acc120.add(r121);
                                                }
                                                s116 = acc120.done();
                                                }
                                                const zf::S r115 = s116;
                                                acc114.add(r115);
                                                }
                                                s110 = acc114.done();
                                                }
                                                const zf::S r109 = s110;
                                                acc108.add(r109);
                                                }
                                                s104 = acc108.done();
                                                }
                                                const zf::S r103 = s104;
                                                acc102.add(r103);
                                                }
                                                s98 = acc102.done();
                                                }
                                                const zf::S r97 = s98;
                                                acc96.add(r97);
                                                }
                                                s92 = acc96.done();
                                                }
                                                const zf::S r91 = s92;
                                                acc90.add(r91);
                                                }
                                                s86 = acc90.done();
                                                }
                                                const zf::S r85 = s86;
                                                acc84.add(r85);
                                                }
                                                s80 = acc84.done();
                                                }
                                                const zf::S r79 = s80;
                                                acc78.add(r79);
                                                }
                                                s74 = acc78.done();
                                                }
                                                const zf::S r73 = s74;
                                                acc72.add(r73);
                                                }
                                                s68 = acc72.done();
                                              }
                                              const zf::S r67 = s68;
                                              acc66.add(r67);
                                            }
                                            s62 = acc66.done();
                                          }
                                          const zf::S r61 = s62;
                                          acc60.add(r61);
                                        }
                                        s56 = acc60.done();
                                      }
                                      const zf::S r55 = s56;
                                      acc54.add(r55);
                                    }
                                    s50 = acc54.done();
                                  }
                                  const zf::S r49 = s50;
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
  zf::S s529;
  {
    zf::Acc acc533(st);
    for (zf::Arcs it530(st, s1); it530.next();) {
      rt.tick();
      const zf::Label h531 = it530.label;
      const zf::S t532 = it530.target;
      const zf::Path hp658 = zf::Path::one(h531);
      zf::S s535;
      {
        zf::Acc acc539(st);
        for (zf::Arcs it536(st, t532); it536.next();) {
          rt.tick();
          const zf::Label h537 = it536.label;
          const zf::S t538 = it536.target;
          const zf::Path hp659 = zf::Path::one(h537);
          const zf::Path p660 = zf::Path::cat(hp658, hp659);
          zf::S s541;
          {
            zf::Acc acc545(st);
            for (zf::Arcs it542(st, t538); it542.next();) {
              rt.tick();
              const zf::Label h543 = it542.label;
              const zf::S t544 = it542.target;
              const zf::Path hp661 = zf::Path::one(h543);
              const zf::Path p662 = zf::Path::cat(p660, hp661);
              zf::S s547;
              {
                zf::Acc acc551(st);
                for (zf::Arcs it548(st, t544); it548.next();) {
                  rt.tick();
                  const zf::Label h549 = it548.label;
                  const zf::S t550 = it548.target;
                  const zf::Path hp663 = zf::Path::one(h549);
                  const zf::Path p664 = zf::Path::cat(p662, hp663);
                  zf::S s553;
                  {
                    zf::Acc acc557(st);
                    for (zf::Arcs it554(st, t550); it554.next();) {
                      rt.tick();
                      const zf::Label h555 = it554.label;
                      const zf::S t556 = it554.target;
                      const zf::Path hp665 = zf::Path::one(h555);
                      const zf::Path p666 = zf::Path::cat(p664, hp665);
                      zf::S s559;
                      {
                        zf::Acc acc563(st);
                        for (zf::Arcs it560(st, t556); it560.next();) {
                          rt.tick();
                          const zf::Label h561 = it560.label;
                          const zf::S t562 = it560.target;
                          const zf::Path hp667 = zf::Path::one(h561);
                          const zf::Path p668 = zf::Path::cat(p666, hp667);
                          zf::S s565;
                          {
                            zf::Acc acc569(st);
                            for (zf::Arcs it566(st, t562); it566.next();) {
                              rt.tick();
                              const zf::Label h567 = it566.label;
                              const zf::S t568 = it566.target;
                              const zf::Path hp669 = zf::Path::one(h567);
                              const zf::Path p670 = zf::Path::cat(p668, hp669);
                              zf::S s571;
                              {
                                zf::Acc acc575(st);
                                for (zf::Arcs it572(st, t568); it572.next();) {
                                  rt.tick();
                                  const zf::Label h573 = it572.label;
                                  const zf::S t574 = it572.target;
                                  const zf::Path hp671 = zf::Path::one(h573);
                                  const zf::Path p672 = zf::Path::cat(p670, hp671);
                                  zf::S s577;
                                  {
                                    zf::Acc acc581(st);
                                    for (zf::Arcs it578(st, t574); it578.next();) {
                                      rt.tick();
                                      const zf::Label h579 = it578.label;
                                      const zf::S t580 = it578.target;
                                      const zf::Path hp673 = zf::Path::one(h579);
                                      zf::S s583;
                                      {
                                        zf::Acc acc587(st);
                                        for (zf::Arcs it584(st, t580); it584.next();) {
                                          rt.tick();
                                          const zf::Label h585 = it584.label;
                                          const zf::S t586 = it584.target;
                                          const zf::Path hp674 = zf::Path::one(h585);
                                          const zf::Path p675 = zf::Path::cat(hp673, hp674);
                                          zf::S s589;
                                          {
                                            zf::Acc acc593(st);
                                            for (zf::Arcs it590(st, t586); it590.next();) {
                                              rt.tick();
                                              const zf::Label h591 = it590.label;
                                              const zf::S t592 = it590.target;
                                              const zf::Path hp676 = zf::Path::one(h591);
                                              const zf::Path p677 = zf::Path::cat(p675, hp676);
                                              zf::S s595;
                                              {
                                                zf::Acc acc599(st);
                                                for (zf::Arcs it596(st, t592); it596.next();) {
                                                rt.tick();
                                                const zf::Label h597 = it596.label;
                                                const zf::S t598 = it596.target;
                                                const zf::Path hp678 = zf::Path::one(h597);
                                                const zf::Path p679 = zf::Path::cat(p677, hp678);
                                                zf::S s601;
                                                {
                                                zf::Acc acc605(st);
                                                for (zf::Arcs it602(st, t598); it602.next();) {
                                                rt.tick();
                                                const zf::Label h603 = it602.label;
                                                const zf::S t604 = it602.target;
                                                const zf::Path hp680 = zf::Path::one(h603);
                                                const zf::Path p681 = zf::Path::cat(p679, hp680);
                                                zf::S s607;
                                                {
                                                zf::Acc acc611(st);
                                                for (zf::Arcs it608(st, t604); it608.next();) {
                                                rt.tick();
                                                const zf::Label h609 = it608.label;
                                                const zf::S t610 = it608.target;
                                                const zf::Path hp682 = zf::Path::one(h609);
                                                const zf::Path p683 = zf::Path::cat(p681, hp682);
                                                zf::S s613;
                                                {
                                                zf::Acc acc617(st);
                                                for (zf::Arcs it614(st, t610); it614.next();) {
                                                rt.tick();
                                                const zf::Label h615 = it614.label;
                                                const zf::S t616 = it614.target;
                                                const zf::Path hp684 = zf::Path::one(h615);
                                                const zf::Path p685 = zf::Path::cat(p683, hp684);
                                                zf::S s619;
                                                {
                                                zf::Acc acc623(st);
                                                for (zf::Arcs it620(st, t616); it620.next();) {
                                                rt.tick();
                                                const zf::Label h621 = it620.label;
                                                const zf::S t622 = it620.target;
                                                const zf::Path hp686 = zf::Path::one(h621);
                                                const zf::Path p687 = zf::Path::cat(p685, hp686);
                                                const zf::Path p688 = zf::Path::cat(p672, p687);
                                                zf::S s625;
                                                {
                                                zf::Acc acc629(st);
                                                for (zf::Arcs it626(st, t622); it626.next();) {
                                                rt.tick();
                                                const zf::Label h627 = it626.label;
                                                const zf::S t628 = it626.target;
                                                const zf::Path hp650 = zf::Path::one(h627);
                                                zf::S s631;
                                                {
                                                zf::Acc acc635(st);
                                                for (zf::Arcs it632(st, t628); it632.next();) {
                                                rt.tick();
                                                const zf::Label h633 = it632.label;
                                                const zf::S t634 = it632.target;
                                                const zf::Path hp651 = zf::Path::one(h633);
                                                const zf::Path p652 = zf::Path::cat(hp650, hp651);
                                                zf::S s637;
                                                {
                                                zf::Acc acc641(st);
                                                for (zf::Arcs it638(st, t634); it638.next();) {
                                                rt.tick();
                                                const zf::Label h639 = it638.label;
                                                const zf::S t640 = it638.target;
                                                const zf::Path hp653 = zf::Path::one(h639);
                                                const zf::Path p654 = zf::Path::cat(p652, hp653);
                                                zf::S s643;
                                                {
                                                zf::Acc acc647(st);
                                                for (zf::Arcs it644(st, t640); it644.next();) {
                                                rt.tick();
                                                const zf::Label h645 = it644.label;
                                                const zf::S t646 = it644.target;
                                                const zf::Path hp655 = zf::Path::one(h645);
                                                const zf::Path p656 = zf::Path::cat(p654, hp655);
                                                const zf::S s788 = f690(rt, t646, p656, p688);
                                                const zf::S r648 = s788;
                                                acc647.add(r648);
                                                }
                                                s643 = acc647.done();
                                                }
                                                const zf::S r642 = s643;
                                                acc641.add(r642);
                                                }
                                                s637 = acc641.done();
                                                }
                                                const zf::S r636 = s637;
                                                acc635.add(r636);
                                                }
                                                s631 = acc635.done();
                                                }
                                                const zf::S r630 = s631;
                                                acc629.add(r630);
                                                }
                                                s625 = acc629.done();
                                                }
                                                const zf::S r624 = s625;
                                                acc623.add(r624);
                                                }
                                                s619 = acc623.done();
                                                }
                                                const zf::S r618 = s619;
                                                acc617.add(r618);
                                                }
                                                s613 = acc617.done();
                                                }
                                                const zf::S r612 = s613;
                                                acc611.add(r612);
                                                }
                                                s607 = acc611.done();
                                                }
                                                const zf::S r606 = s607;
                                                acc605.add(r606);
                                                }
                                                s601 = acc605.done();
                                                }
                                                const zf::S r600 = s601;
                                                acc599.add(r600);
                                                }
                                                s595 = acc599.done();
                                              }
                                              const zf::S r594 = s595;
                                              acc593.add(r594);
                                            }
                                            s589 = acc593.done();
                                          }
                                          const zf::S r588 = s589;
                                          acc587.add(r588);
                                        }
                                        s583 = acc587.done();
                                      }
                                      const zf::S r582 = s583;
                                      acc581.add(r582);
                                    }
                                    s577 = acc581.done();
                                  }
                                  const zf::S r576 = s577;
                                  acc575.add(r576);
                                }
                                s571 = acc575.done();
                              }
                              const zf::S r570 = s571;
                              acc569.add(r570);
                            }
                            s565 = acc569.done();
                          }
                          const zf::S r564 = s565;
                          acc563.add(r564);
                        }
                        s559 = acc563.done();
                      }
                      const zf::S r558 = s559;
                      acc557.add(r558);
                    }
                    s553 = acc557.done();
                  }
                  const zf::S r552 = s553;
                  acc551.add(r552);
                }
                s547 = acc551.done();
              }
              const zf::S r546 = s547;
              acc545.add(r546);
            }
            s541 = acc545.done();
          }
          const zf::S r540 = s541;
          acc539.add(r540);
        }
        s535 = acc539.done();
      }
      const zf::S r534 = s535;
      acc533.add(r534);
    }
    s529 = acc533.done();
  }
  zf::S s789;
  {
    zf::Acc acc793(st);
    for (zf::Arcs it790(st, s2); it790.next();) {
      rt.tick();
      const zf::Label h791 = it790.label;
      const zf::S t792 = it790.target;
      const zf::Path hp918 = zf::Path::one(h791);
      zf::S s795;
      {
        zf::Acc acc799(st);
        for (zf::Arcs it796(st, t792); it796.next();) {
          rt.tick();
          const zf::Label h797 = it796.label;
          const zf::S t798 = it796.target;
          const zf::Path hp919 = zf::Path::one(h797);
          const zf::Path p920 = zf::Path::cat(hp918, hp919);
          zf::S s801;
          {
            zf::Acc acc805(st);
            for (zf::Arcs it802(st, t798); it802.next();) {
              rt.tick();
              const zf::Label h803 = it802.label;
              const zf::S t804 = it802.target;
              const zf::Path hp921 = zf::Path::one(h803);
              const zf::Path p922 = zf::Path::cat(p920, hp921);
              zf::S s807;
              {
                zf::Acc acc811(st);
                for (zf::Arcs it808(st, t804); it808.next();) {
                  rt.tick();
                  const zf::Label h809 = it808.label;
                  const zf::S t810 = it808.target;
                  const zf::Path hp923 = zf::Path::one(h809);
                  const zf::Path p924 = zf::Path::cat(p922, hp923);
                  zf::S s813;
                  {
                    zf::Acc acc817(st);
                    for (zf::Arcs it814(st, t810); it814.next();) {
                      rt.tick();
                      const zf::Label h815 = it814.label;
                      const zf::S t816 = it814.target;
                      const zf::Path hp925 = zf::Path::one(h815);
                      const zf::Path p926 = zf::Path::cat(p924, hp925);
                      zf::S s819;
                      {
                        zf::Acc acc823(st);
                        for (zf::Arcs it820(st, t816); it820.next();) {
                          rt.tick();
                          const zf::Label h821 = it820.label;
                          const zf::S t822 = it820.target;
                          const zf::Path hp927 = zf::Path::one(h821);
                          const zf::Path p928 = zf::Path::cat(p926, hp927);
                          zf::S s825;
                          {
                            zf::Acc acc829(st);
                            for (zf::Arcs it826(st, t822); it826.next();) {
                              rt.tick();
                              const zf::Label h827 = it826.label;
                              const zf::S t828 = it826.target;
                              const zf::Path hp929 = zf::Path::one(h827);
                              const zf::Path p930 = zf::Path::cat(p928, hp929);
                              zf::S s831;
                              {
                                zf::Acc acc835(st);
                                for (zf::Arcs it832(st, t828); it832.next();) {
                                  rt.tick();
                                  const zf::Label h833 = it832.label;
                                  const zf::S t834 = it832.target;
                                  const zf::Path hp931 = zf::Path::one(h833);
                                  const zf::Path p932 = zf::Path::cat(p930, hp931);
                                  zf::S s837;
                                  {
                                    zf::Acc acc841(st);
                                    for (zf::Arcs it838(st, t834); it838.next();) {
                                      rt.tick();
                                      const zf::Label h839 = it838.label;
                                      const zf::S t840 = it838.target;
                                      const zf::Path hp933 = zf::Path::one(h839);
                                      zf::S s843;
                                      {
                                        zf::Acc acc847(st);
                                        for (zf::Arcs it844(st, t840); it844.next();) {
                                          rt.tick();
                                          const zf::Label h845 = it844.label;
                                          const zf::S t846 = it844.target;
                                          const zf::Path hp934 = zf::Path::one(h845);
                                          const zf::Path p935 = zf::Path::cat(hp933, hp934);
                                          zf::S s849;
                                          {
                                            zf::Acc acc853(st);
                                            for (zf::Arcs it850(st, t846); it850.next();) {
                                              rt.tick();
                                              const zf::Label h851 = it850.label;
                                              const zf::S t852 = it850.target;
                                              const zf::Path hp936 = zf::Path::one(h851);
                                              const zf::Path p937 = zf::Path::cat(p935, hp936);
                                              zf::S s855;
                                              {
                                                zf::Acc acc859(st);
                                                for (zf::Arcs it856(st, t852); it856.next();) {
                                                rt.tick();
                                                const zf::Label h857 = it856.label;
                                                const zf::S t858 = it856.target;
                                                const zf::Path hp938 = zf::Path::one(h857);
                                                const zf::Path p939 = zf::Path::cat(p937, hp938);
                                                zf::S s861;
                                                {
                                                zf::Acc acc865(st);
                                                for (zf::Arcs it862(st, t858); it862.next();) {
                                                rt.tick();
                                                const zf::Label h863 = it862.label;
                                                const zf::S t864 = it862.target;
                                                const zf::Path hp940 = zf::Path::one(h863);
                                                const zf::Path p941 = zf::Path::cat(p939, hp940);
                                                zf::S s867;
                                                {
                                                zf::Acc acc871(st);
                                                for (zf::Arcs it868(st, t864); it868.next();) {
                                                rt.tick();
                                                const zf::Label h869 = it868.label;
                                                const zf::S t870 = it868.target;
                                                const zf::Path hp942 = zf::Path::one(h869);
                                                const zf::Path p943 = zf::Path::cat(p941, hp942);
                                                zf::S s873;
                                                {
                                                zf::Acc acc877(st);
                                                for (zf::Arcs it874(st, t870); it874.next();) {
                                                rt.tick();
                                                const zf::Label h875 = it874.label;
                                                const zf::S t876 = it874.target;
                                                const zf::Path hp944 = zf::Path::one(h875);
                                                const zf::Path p945 = zf::Path::cat(p943, hp944);
                                                zf::S s879;
                                                {
                                                zf::Acc acc883(st);
                                                for (zf::Arcs it880(st, t876); it880.next();) {
                                                rt.tick();
                                                const zf::Label h881 = it880.label;
                                                const zf::S t882 = it880.target;
                                                const zf::Path hp946 = zf::Path::one(h881);
                                                const zf::Path p947 = zf::Path::cat(p945, hp946);
                                                const zf::Path p948 = zf::Path::cat(p932, p947);
                                                zf::S s885;
                                                {
                                                zf::Acc acc889(st);
                                                for (zf::Arcs it886(st, t882); it886.next();) {
                                                rt.tick();
                                                const zf::Label h887 = it886.label;
                                                const zf::S t888 = it886.target;
                                                const zf::Path hp910 = zf::Path::one(h887);
                                                zf::S s891;
                                                {
                                                zf::Acc acc895(st);
                                                for (zf::Arcs it892(st, t888); it892.next();) {
                                                rt.tick();
                                                const zf::Label h893 = it892.label;
                                                const zf::S t894 = it892.target;
                                                const zf::Path hp911 = zf::Path::one(h893);
                                                const zf::Path p912 = zf::Path::cat(hp910, hp911);
                                                zf::S s897;
                                                {
                                                zf::Acc acc901(st);
                                                for (zf::Arcs it898(st, t894); it898.next();) {
                                                rt.tick();
                                                const zf::Label h899 = it898.label;
                                                const zf::S t900 = it898.target;
                                                const zf::Path hp913 = zf::Path::one(h899);
                                                const zf::Path p914 = zf::Path::cat(p912, hp913);
                                                zf::S s903;
                                                {
                                                zf::Acc acc907(st);
                                                for (zf::Arcs it904(st, t900); it904.next();) {
                                                rt.tick();
                                                const zf::Label h905 = it904.label;
                                                const zf::S t906 = it904.target;
                                                const zf::Path hp915 = zf::Path::one(h905);
                                                const zf::Path p916 = zf::Path::cat(p914, hp915);
                                                const zf::S s1048 = f950(rt, t906, p916, p948);
                                                const zf::S r908 = s1048;
                                                acc907.add(r908);
                                                }
                                                s903 = acc907.done();
                                                }
                                                const zf::S r902 = s903;
                                                acc901.add(r902);
                                                }
                                                s897 = acc901.done();
                                                }
                                                const zf::S r896 = s897;
                                                acc895.add(r896);
                                                }
                                                s891 = acc895.done();
                                                }
                                                const zf::S r890 = s891;
                                                acc889.add(r890);
                                                }
                                                s885 = acc889.done();
                                                }
                                                const zf::S r884 = s885;
                                                acc883.add(r884);
                                                }
                                                s879 = acc883.done();
                                                }
                                                const zf::S r878 = s879;
                                                acc877.add(r878);
                                                }
                                                s873 = acc877.done();
                                                }
                                                const zf::S r872 = s873;
                                                acc871.add(r872);
                                                }
                                                s867 = acc871.done();
                                                }
                                                const zf::S r866 = s867;
                                                acc865.add(r866);
                                                }
                                                s861 = acc865.done();
                                                }
                                                const zf::S r860 = s861;
                                                acc859.add(r860);
                                                }
                                                s855 = acc859.done();
                                              }
                                              const zf::S r854 = s855;
                                              acc853.add(r854);
                                            }
                                            s849 = acc853.done();
                                          }
                                          const zf::S r848 = s849;
                                          acc847.add(r848);
                                        }
                                        s843 = acc847.done();
                                      }
                                      const zf::S r842 = s843;
                                      acc841.add(r842);
                                    }
                                    s837 = acc841.done();
                                  }
                                  const zf::S r836 = s837;
                                  acc835.add(r836);
                                }
                                s831 = acc835.done();
                              }
                              const zf::S r830 = s831;
                              acc829.add(r830);
                            }
                            s825 = acc829.done();
                          }
                          const zf::S r824 = s825;
                          acc823.add(r824);
                        }
                        s819 = acc823.done();
                      }
                      const zf::S r818 = s819;
                      acc817.add(r818);
                    }
                    s813 = acc817.done();
                  }
                  const zf::S r812 = s813;
                  acc811.add(r812);
                }
                s807 = acc811.done();
              }
              const zf::S r806 = s807;
              acc805.add(r806);
            }
            s801 = acc805.done();
          }
          const zf::S r800 = s801;
          acc799.add(r800);
        }
        s795 = acc799.done();
      }
      const zf::S r794 = s795;
      acc793.add(r794);
    }
    s789 = acc793.done();
  }
  const zf::S s1049 = r0(rt, s1, s2, zf::mat(st, zf::uni(zf::base(s529), zf::base(s789))));
  return s1049;
}
}

static const zf::Program programs[] = {
  {"54cfb0ebe6692955219f", &p0::init, &p0::run, 0, 1},
};

int main(int argc, char** argv) {
  return zf::run_main(argc, argv, programs, int(sizeof programs / sizeof *programs));
}
