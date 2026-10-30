// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 61d07b261d4d9faa0eeb
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.04.00.00.00.06"
//   K[1] = "00.00.00.04.00.00.00.05"
//   K[2] = "00.00.00.05.00.00.00.07"
//   K[3] = "00.00.00.05.00.00.00.04"
//   K[4] = "00.00.00.06.00.00.00.04"
//   K[5] = "00.00.00.06.00.00.00.07"
//   K[6] = "00.00.00.07.00.00.00.05"
//   K[7] = "00.00.00.07.00.00.00.06"
//   K[8] = "00.00.00.05"
//   K[9] = "00.00.00.06"
//   K[10] = "00.00.00.07"
//   K[11] = ""
//   K[12] = "00.00.00.04"
//   K[13] = "00.00.00.04.00.00.00.03"
//   K[14] = "00.00.00.05.00.00.00.03"
//   K[15] = "00.00.00.06.00.00.00.03"
//   K[16] = "00.00.00.07.00.00.00.03"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 2 paths
//   L[6] = a literal, 2 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 4 paths
//   L[10] = a literal, 1 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f303(rt: &mut zp::Rt, i: &zp::In, q299: &zp::Space, q302: &[u8]) -> zp::Space {
    let mut k409 = rt.key(0x7da60b7820972024);
    let hs410 = rt.token(q299);
    k409.hash(hs410);
    k409.path(q302);
    let s304 = match rt.look(&k409) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc307 = zp::Acc::new();
          for (h305, t306) in zp::groups(q299) {
            rt.tick();
            let mut k309 = rt.key(0x8259f487df68dfdb);
            k309.byte(h305);
            k309.space(rt, &t306);
            k309.path(q302);
            let r308 = match rt.look(&k309) {
              Some(v) => v,
              None => {
                let hp311 = [h305];
                let p312 = zp::cat_path(q302, &hp311);
                let s313 = zp::single(&p312);
                let s314 = zp::wrap(&s313, &i.k[8]);
                let s315 = zp::union(&i.l[10], &s314);
                let hs321 = rt.token(&s315);
                let mut k407 = rt.key(0xb15627e80c467a93);
                let hs408 = rt.token(&t306);
                k407.hash(hs408);
                k407.hash(hs321);
                let s310 = match rt.look(&k407) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc318 = zp::Acc::new();
                      for (h316, t317) in zp::groups(&t306) {
                        rt.tick();
                        let mut k320 = rt.key(0x4ea9d817f3b9856c);
                        k320.byte(h316);
                        k320.space(rt, &t317);
                        k320.hash(hs321);
                        let r319 = match rt.look(&k320) {
                          Some(v) => v,
                          None => {
                            let hp323 = [h316];
                            let mut k405 = rt.key(0x4d4f44770bb1ae86);
                            let hs406 = rt.token(&t317);
                            k405.hash(hs406);
                            k405.path(&hp323);
                            k405.hash(hs321);
                            let s322 = match rt.look(&k405) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc326 = zp::Acc::new();
                                  for (h324, t325) in zp::groups(&t317) {
                                    rt.tick();
                                    let mut k328 = rt.key(0xb2b0bb88f44e5179);
                                    k328.byte(h324);
                                    k328.space(rt, &t325);
                                    k328.path(&hp323);
                                    k328.hash(hs321);
                                    let r327 = match rt.look(&k328) {
                                      Some(v) => v,
                                      None => {
                                        let hp330 = [h324];
                                        let p331 = zp::cat_path(&hp323, &hp330);
                                        let mut k403 = rt.key(0x42110913ada3e0b8);
                                        let hs404 = rt.token(&t325);
                                        k403.hash(hs404);
                                        k403.path(&p331);
                                        k403.hash(hs321);
                                        let s329 = match rt.look(&k403) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc334 = zp::Acc::new();
                                              for (h332, t333) in zp::groups(&t325) {
                                                rt.tick();
                                                let mut k336 = rt.key(0xbdeef6ec525c1f47);
                                                k336.byte(h332);
                                                k336.space(rt, &t333);
                                                k336.path(&p331);
                                                k336.hash(hs321);
                                                let r335 = match rt.look(&k336) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp338 = [h332];
                                                let p339 = zp::cat_path(&p331, &hp338);
                                                let mut k401 = rt.key(0x58ac9452d4a7b2ae);
                                                let hs402 = rt.token(&t333);
                                                k401.hash(hs402);
                                                k401.path(&p339);
                                                k401.hash(hs321);
                                                let s337 = match rt.look(&k401) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc342 = zp::Acc::new();
                                                for (h340, t341) in zp::groups(&t333) {
                                                rt.tick();
                                                let mut k344 = rt.key(0xa7536bad2b584d51);
                                                k344.byte(h340);
                                                k344.space(rt, &t341);
                                                k344.path(&p339);
                                                k344.hash(hs321);
                                                let r343 = match rt.look(&k344) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp346 = [h340];
                                                let p347 = zp::cat_path(&p339, &hp346);
                                                let s348 = zp::single(&p347);
                                                let s349 = zp::wrap(&s348, &i.k[9]);
                                                let s350 = zp::union(&s315, &s349);
                                                let hs356 = rt.token(&s350);
                                                let mut k399 = rt.key(0x54b212a9551eafec);
                                                let hs400 = rt.token(&t341);
                                                k399.hash(hs400);
                                                k399.hash(hs356);
                                                let s345 = match rt.look(&k399) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc353 = zp::Acc::new();
                                                for (h351, t352) in zp::groups(&t341) {
                                                rt.tick();
                                                let mut k355 = rt.key(0xab4ded56aae15013);
                                                k355.byte(h351);
                                                k355.space(rt, &t352);
                                                k355.hash(hs356);
                                                let r354 = match rt.look(&k355) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp358 = [h351];
                                                let mut k397 = rt.key(0x6cc486d74c7ef150);
                                                let hs398 = rt.token(&t352);
                                                k397.hash(hs398);
                                                k397.path(&hp358);
                                                k397.hash(hs356);
                                                let s357 = match rt.look(&k397) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc361 = zp::Acc::new();
                                                for (h359, t360) in zp::groups(&t352) {
                                                rt.tick();
                                                let mut k363 = rt.key(0x933b7928b3810eaf);
                                                k363.byte(h359);
                                                k363.space(rt, &t360);
                                                k363.path(&hp358);
                                                k363.hash(hs356);
                                                let r362 = match rt.look(&k363) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp365 = [h359];
                                                let p366 = zp::cat_path(&hp358, &hp365);
                                                let mut k395 = rt.key(0xb0dbbbaab8122a83);
                                                let hs396 = rt.token(&t360);
                                                k395.hash(hs396);
                                                k395.path(&p366);
                                                k395.hash(hs356);
                                                let s364 = match rt.look(&k395) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc369 = zp::Acc::new();
                                                for (h367, t368) in zp::groups(&t360) {
                                                rt.tick();
                                                let mut k371 = rt.key(0x4f24445547edd57c);
                                                k371.byte(h367);
                                                k371.space(rt, &t368);
                                                k371.path(&p366);
                                                k371.hash(hs356);
                                                let r370 = match rt.look(&k371) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp373 = [h367];
                                                let p374 = zp::cat_path(&p366, &hp373);
                                                let mut k383 = rt.key(0xeb0eb7869a4cefcd);
                                                let hs384 = rt.token(&t368);
                                                k383.hash(hs384);
                                                k383.path(&p374);
                                                let s372 = match rt.look(&k383) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc377 = zp::Acc::new();
                                                for (h375, t376) in zp::groups(&t368) {
                                                rt.tick();
                                                let hp379 = [h375];
                                                let p380 = zp::cat_path(&p374, &hp379);
                                                let s381 = zp::single(&p380);
                                                let s382 = zp::wrap(&s381, &i.k[10]);
                                                acc377.add(s382);
                                                }
                                                acc377.done()
                                                    };
                                                    rt.keep(k383, &v);
                                                    v
                                                  }
                                                };
                                                let s386 = zp::range(&t368, -1, 0);
                                                let mut k391 = rt.key(0x14e5ec25ba05bdae);
                                                let hs392 = rt.token(&s386);
                                                k391.hash(hs392);
                                                let s385 = match rt.look(&k391) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc389 = zp::Acc::new();
                                                for (h387, t388) in zp::groups(&s386) {
                                                rt.tick();
                                                acc389.add(i.l[14].clone());
                                                }
                                                acc389.done()
                                                    };
                                                    rt.keep(k391, &v);
                                                    v
                                                  }
                                                };
                                                let s393 = zp::cat(&s385, &s350);
                                                let s394 = zp::union(&s372, &s393);
                                                let v = s394;
                                                rt.keep(k371, &v);
                                                v
                                                  }
                                                };
                                                acc369.add(r370);
                                                }
                                                acc369.done()
                                                    };
                                                    rt.keep(k395, &v);
                                                    v
                                                  }
                                                };
                                                let v = s364;
                                                rt.keep(k363, &v);
                                                v
                                                  }
                                                };
                                                acc361.add(r362);
                                                }
                                                acc361.done()
                                                    };
                                                    rt.keep(k397, &v);
                                                    v
                                                  }
                                                };
                                                let v = s357;
                                                rt.keep(k355, &v);
                                                v
                                                  }
                                                };
                                                acc353.add(r354);
                                                }
                                                acc353.done()
                                                    };
                                                    rt.keep(k399, &v);
                                                    v
                                                  }
                                                };
                                                let v = s345;
                                                rt.keep(k344, &v);
                                                v
                                                  }
                                                };
                                                acc342.add(r343);
                                                }
                                                acc342.done()
                                                    };
                                                    rt.keep(k401, &v);
                                                    v
                                                  }
                                                };
                                                let v = s337;
                                                rt.keep(k336, &v);
                                                v
                                                  }
                                                };
                                                acc334.add(r335);
                                              }
                                              acc334.done()
                                            };
                                            rt.keep(k403, &v);
                                            v
                                          }
                                        };
                                        let v = s329;
                                        rt.keep(k328, &v);
                                        v
                                      }
                                    };
                                    acc326.add(r327);
                                  }
                                  acc326.done()
                                };
                                rt.keep(k405, &v);
                                v
                              }
                            };
                            let v = s322;
                            rt.keep(k320, &v);
                            v
                          }
                        };
                        acc318.add(r319);
                      }
                      acc318.done()
                    };
                    rt.keep(k407, &v);
                    v
                  }
                };
                let v = s310;
                rt.keep(k309, &v);
                v
              }
            };
            acc307.add(r308);
          }
          acc307.done()
        };
        rt.keep(k409, &v);
        v
      }
    };
    s304
}

fn f444(rt: &mut zp::Rt, i: &zp::In, q440: &zp::Space, q443: &[u8]) -> zp::Space {
    let mut k550 = rt.key(0x0dbde112127e56e9);
    let hs551 = rt.token(q440);
    k550.hash(hs551);
    k550.path(q443);
    let s445 = match rt.look(&k550) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc448 = zp::Acc::new();
          for (h446, t447) in zp::groups(q440) {
            rt.tick();
            let mut k450 = rt.key(0xf2421eeded81a916);
            k450.byte(h446);
            k450.space(rt, &t447);
            k450.path(q443);
            let r449 = match rt.look(&k450) {
              Some(v) => v,
              None => {
                let hp452 = [h446];
                let p453 = zp::cat_path(q443, &hp452);
                let s454 = zp::single(&p453);
                let s455 = zp::wrap(&s454, &i.k[12]);
                let s456 = zp::union(&i.l[11], &s455);
                let hs462 = rt.token(&s456);
                let mut k548 = rt.key(0x48759b5664cc6057);
                let hs549 = rt.token(&t447);
                k548.hash(hs549);
                k548.hash(hs462);
                let s451 = match rt.look(&k548) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc459 = zp::Acc::new();
                      for (h457, t458) in zp::groups(&t447) {
                        rt.tick();
                        let mut k461 = rt.key(0xb78a64a99b339fa8);
                        k461.byte(h457);
                        k461.space(rt, &t458);
                        k461.hash(hs462);
                        let r460 = match rt.look(&k461) {
                          Some(v) => v,
                          None => {
                            let hp464 = [h457];
                            let mut k546 = rt.key(0xddbbb2fe00a41208);
                            let hs547 = rt.token(&t458);
                            k546.hash(hs547);
                            k546.path(&hp464);
                            k546.hash(hs462);
                            let s463 = match rt.look(&k546) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc467 = zp::Acc::new();
                                  for (h465, t466) in zp::groups(&t458) {
                                    rt.tick();
                                    let mut k469 = rt.key(0x22444d01ff5bedf7);
                                    k469.byte(h465);
                                    k469.space(rt, &t466);
                                    k469.path(&hp464);
                                    k469.hash(hs462);
                                    let r468 = match rt.look(&k469) {
                                      Some(v) => v,
                                      None => {
                                        let hp471 = [h465];
                                        let p472 = zp::cat_path(&hp464, &hp471);
                                        let mut k544 = rt.key(0xba5a30104faf7508);
                                        let hs545 = rt.token(&t466);
                                        k544.hash(hs545);
                                        k544.path(&p472);
                                        k544.hash(hs462);
                                        let s470 = match rt.look(&k544) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc475 = zp::Acc::new();
                                              for (h473, t474) in zp::groups(&t466) {
                                                rt.tick();
                                                let mut k477 = rt.key(0x45a5cfefb0508af7);
                                                k477.byte(h473);
                                                k477.space(rt, &t474);
                                                k477.path(&p472);
                                                k477.hash(hs462);
                                                let r476 = match rt.look(&k477) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp479 = [h473];
                                                let p480 = zp::cat_path(&p472, &hp479);
                                                let mut k542 = rt.key(0x08092ab322f83f08);
                                                let hs543 = rt.token(&t474);
                                                k542.hash(hs543);
                                                k542.path(&p480);
                                                k542.hash(hs462);
                                                let s478 = match rt.look(&k542) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc483 = zp::Acc::new();
                                                for (h481, t482) in zp::groups(&t474) {
                                                rt.tick();
                                                let mut k485 = rt.key(0xf7f6d54cdd07c0f7);
                                                k485.byte(h481);
                                                k485.space(rt, &t482);
                                                k485.path(&p480);
                                                k485.hash(hs462);
                                                let r484 = match rt.look(&k485) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp487 = [h481];
                                                let p488 = zp::cat_path(&p480, &hp487);
                                                let s489 = zp::single(&p488);
                                                let s490 = zp::wrap(&s489, &i.k[9]);
                                                let s491 = zp::union(&s456, &s490);
                                                let hs497 = rt.token(&s491);
                                                let mut k540 = rt.key(0x2a33af6ec198bc9f);
                                                let hs541 = rt.token(&t482);
                                                k540.hash(hs541);
                                                k540.hash(hs497);
                                                let s486 = match rt.look(&k540) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc494 = zp::Acc::new();
                                                for (h492, t493) in zp::groups(&t482) {
                                                rt.tick();
                                                let mut k496 = rt.key(0xd5cc50913e674360);
                                                k496.byte(h492);
                                                k496.space(rt, &t493);
                                                k496.hash(hs497);
                                                let r495 = match rt.look(&k496) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp499 = [h492];
                                                let mut k538 = rt.key(0xdeda6d02066ff51e);
                                                let hs539 = rt.token(&t493);
                                                k538.hash(hs539);
                                                k538.path(&hp499);
                                                k538.hash(hs497);
                                                let s498 = match rt.look(&k538) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc502 = zp::Acc::new();
                                                for (h500, t501) in zp::groups(&t493) {
                                                rt.tick();
                                                let mut k504 = rt.key(0x212592fdf9900ae1);
                                                k504.byte(h500);
                                                k504.space(rt, &t501);
                                                k504.path(&hp499);
                                                k504.hash(hs497);
                                                let r503 = match rt.look(&k504) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp506 = [h500];
                                                let p507 = zp::cat_path(&hp499, &hp506);
                                                let mut k536 = rt.key(0x6a8a01867c733d7f);
                                                let hs537 = rt.token(&t501);
                                                k536.hash(hs537);
                                                k536.path(&p507);
                                                k536.hash(hs497);
                                                let s505 = match rt.look(&k536) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc510 = zp::Acc::new();
                                                for (h508, t509) in zp::groups(&t501) {
                                                rt.tick();
                                                let mut k512 = rt.key(0x9575fe79838cc280);
                                                k512.byte(h508);
                                                k512.space(rt, &t509);
                                                k512.path(&p507);
                                                k512.hash(hs497);
                                                let r511 = match rt.look(&k512) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp514 = [h508];
                                                let p515 = zp::cat_path(&p507, &hp514);
                                                let mut k524 = rt.key(0x1b2266d1996e04c3);
                                                let hs525 = rt.token(&t509);
                                                k524.hash(hs525);
                                                k524.path(&p515);
                                                let s513 = match rt.look(&k524) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc518 = zp::Acc::new();
                                                for (h516, t517) in zp::groups(&t509) {
                                                rt.tick();
                                                let hp520 = [h516];
                                                let p521 = zp::cat_path(&p515, &hp520);
                                                let s522 = zp::single(&p521);
                                                let s523 = zp::wrap(&s522, &i.k[10]);
                                                acc518.add(s523);
                                                }
                                                acc518.done()
                                                    };
                                                    rt.keep(k524, &v);
                                                    v
                                                  }
                                                };
                                                let s527 = zp::range(&t509, -1, 0);
                                                let mut k532 = rt.key(0x14e5ec25ba05bdae);
                                                let hs533 = rt.token(&s527);
                                                k532.hash(hs533);
                                                let s526 = match rt.look(&k532) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc530 = zp::Acc::new();
                                                for (h528, t529) in zp::groups(&s527) {
                                                rt.tick();
                                                acc530.add(i.l[14].clone());
                                                }
                                                acc530.done()
                                                    };
                                                    rt.keep(k532, &v);
                                                    v
                                                  }
                                                };
                                                let s534 = zp::cat(&s526, &s491);
                                                let s535 = zp::union(&s513, &s534);
                                                let v = s535;
                                                rt.keep(k512, &v);
                                                v
                                                  }
                                                };
                                                acc510.add(r511);
                                                }
                                                acc510.done()
                                                    };
                                                    rt.keep(k536, &v);
                                                    v
                                                  }
                                                };
                                                let v = s505;
                                                rt.keep(k504, &v);
                                                v
                                                  }
                                                };
                                                acc502.add(r503);
                                                }
                                                acc502.done()
                                                    };
                                                    rt.keep(k538, &v);
                                                    v
                                                  }
                                                };
                                                let v = s498;
                                                rt.keep(k496, &v);
                                                v
                                                  }
                                                };
                                                acc494.add(r495);
                                                }
                                                acc494.done()
                                                    };
                                                    rt.keep(k540, &v);
                                                    v
                                                  }
                                                };
                                                let v = s486;
                                                rt.keep(k485, &v);
                                                v
                                                  }
                                                };
                                                acc483.add(r484);
                                                }
                                                acc483.done()
                                                    };
                                                    rt.keep(k542, &v);
                                                    v
                                                  }
                                                };
                                                let v = s478;
                                                rt.keep(k477, &v);
                                                v
                                                  }
                                                };
                                                acc475.add(r476);
                                              }
                                              acc475.done()
                                            };
                                            rt.keep(k544, &v);
                                            v
                                          }
                                        };
                                        let v = s470;
                                        rt.keep(k469, &v);
                                        v
                                      }
                                    };
                                    acc467.add(r468);
                                  }
                                  acc467.done()
                                };
                                rt.keep(k546, &v);
                                v
                              }
                            };
                            let v = s463;
                            rt.keep(k461, &v);
                            v
                          }
                        };
                        acc459.add(r460);
                      }
                      acc459.done()
                    };
                    rt.keep(k548, &v);
                    v
                  }
                };
                let v = s451;
                rt.keep(k450, &v);
                v
              }
            };
            acc448.add(r449);
          }
          acc448.done()
        };
        rt.keep(k550, &v);
        v
      }
    };
    s445
}

fn f584(rt: &mut zp::Rt, i: &zp::In, q580: &zp::Space, q583: &[u8]) -> zp::Space {
    let mut k690 = rt.key(0xd88867fbdf3a96d6);
    let hs691 = rt.token(q580);
    k690.hash(hs691);
    k690.path(q583);
    let s585 = match rt.look(&k690) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc588 = zp::Acc::new();
          for (h586, t587) in zp::groups(q580) {
            rt.tick();
            let mut k590 = rt.key(0x2777980420c56929);
            k590.byte(h586);
            k590.space(rt, &t587);
            k590.path(q583);
            let r589 = match rt.look(&k590) {
              Some(v) => v,
              None => {
                let hp592 = [h586];
                let p593 = zp::cat_path(q583, &hp592);
                let s594 = zp::single(&p593);
                let s595 = zp::wrap(&s594, &i.k[12]);
                let s596 = zp::union(&i.l[12], &s595);
                let hs602 = rt.token(&s596);
                let mut k688 = rt.key(0xe8b9cb40aedb9541);
                let hs689 = rt.token(&t587);
                k688.hash(hs689);
                k688.hash(hs602);
                let s591 = match rt.look(&k688) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc599 = zp::Acc::new();
                      for (h597, t598) in zp::groups(&t587) {
                        rt.tick();
                        let mut k601 = rt.key(0x174634bf51246abe);
                        k601.byte(h597);
                        k601.space(rt, &t598);
                        k601.hash(hs602);
                        let r600 = match rt.look(&k601) {
                          Some(v) => v,
                          None => {
                            let hp604 = [h597];
                            let mut k686 = rt.key(0xff99730cd5b807b6);
                            let hs687 = rt.token(&t598);
                            k686.hash(hs687);
                            k686.path(&hp604);
                            k686.hash(hs602);
                            let s603 = match rt.look(&k686) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc607 = zp::Acc::new();
                                  for (h605, t606) in zp::groups(&t598) {
                                    rt.tick();
                                    let mut k609 = rt.key(0x00668cf32a47f849);
                                    k609.byte(h605);
                                    k609.space(rt, &t606);
                                    k609.path(&hp604);
                                    k609.hash(hs602);
                                    let r608 = match rt.look(&k609) {
                                      Some(v) => v,
                                      None => {
                                        let hp611 = [h605];
                                        let p612 = zp::cat_path(&hp604, &hp611);
                                        let mut k684 = rt.key(0x44db19c0d3b2c35a);
                                        let hs685 = rt.token(&t606);
                                        k684.hash(hs685);
                                        k684.path(&p612);
                                        k684.hash(hs602);
                                        let s610 = match rt.look(&k684) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc615 = zp::Acc::new();
                                              for (h613, t614) in zp::groups(&t606) {
                                                rt.tick();
                                                let mut k617 = rt.key(0xbb24e63f2c4d3ca5);
                                                k617.byte(h613);
                                                k617.space(rt, &t614);
                                                k617.path(&p612);
                                                k617.hash(hs602);
                                                let r616 = match rt.look(&k617) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp619 = [h613];
                                                let p620 = zp::cat_path(&p612, &hp619);
                                                let mut k682 = rt.key(0xb5f6c5bfd07c2d20);
                                                let hs683 = rt.token(&t614);
                                                k682.hash(hs683);
                                                k682.path(&p620);
                                                k682.hash(hs602);
                                                let s618 = match rt.look(&k682) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc623 = zp::Acc::new();
                                                for (h621, t622) in zp::groups(&t614) {
                                                rt.tick();
                                                let mut k625 = rt.key(0x4a093a402f83d2df);
                                                k625.byte(h621);
                                                k625.space(rt, &t622);
                                                k625.path(&p620);
                                                k625.hash(hs602);
                                                let r624 = match rt.look(&k625) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp627 = [h621];
                                                let p628 = zp::cat_path(&p620, &hp627);
                                                let s629 = zp::single(&p628);
                                                let s630 = zp::wrap(&s629, &i.k[8]);
                                                let s631 = zp::union(&s596, &s630);
                                                let hs637 = rt.token(&s631);
                                                let mut k680 = rt.key(0x091ccbb860981624);
                                                let hs681 = rt.token(&t622);
                                                k680.hash(hs681);
                                                k680.hash(hs637);
                                                let s626 = match rt.look(&k680) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc634 = zp::Acc::new();
                                                for (h632, t633) in zp::groups(&t622) {
                                                rt.tick();
                                                let mut k636 = rt.key(0xf6e334479f67e9db);
                                                k636.byte(h632);
                                                k636.space(rt, &t633);
                                                k636.hash(hs637);
                                                let r635 = match rt.look(&k636) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp639 = [h632];
                                                let mut k678 = rt.key(0x2de5154dd4be32fd);
                                                let hs679 = rt.token(&t633);
                                                k678.hash(hs679);
                                                k678.path(&hp639);
                                                k678.hash(hs637);
                                                let s638 = match rt.look(&k678) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc642 = zp::Acc::new();
                                                for (h640, t641) in zp::groups(&t633) {
                                                rt.tick();
                                                let mut k644 = rt.key(0xd21aeab22b41cd02);
                                                k644.byte(h640);
                                                k644.space(rt, &t641);
                                                k644.path(&hp639);
                                                k644.hash(hs637);
                                                let r643 = match rt.look(&k644) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp646 = [h640];
                                                let p647 = zp::cat_path(&hp639, &hp646);
                                                let mut k676 = rt.key(0x319f7ebf14a7f17d);
                                                let hs677 = rt.token(&t641);
                                                k676.hash(hs677);
                                                k676.path(&p647);
                                                k676.hash(hs637);
                                                let s645 = match rt.look(&k676) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc650 = zp::Acc::new();
                                                for (h648, t649) in zp::groups(&t641) {
                                                rt.tick();
                                                let mut k652 = rt.key(0xce608140eb580e82);
                                                k652.byte(h648);
                                                k652.space(rt, &t649);
                                                k652.path(&p647);
                                                k652.hash(hs637);
                                                let r651 = match rt.look(&k652) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp654 = [h648];
                                                let p655 = zp::cat_path(&p647, &hp654);
                                                let mut k664 = rt.key(0xe50f3166667d23dd);
                                                let hs665 = rt.token(&t649);
                                                k664.hash(hs665);
                                                k664.path(&p655);
                                                let s653 = match rt.look(&k664) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc658 = zp::Acc::new();
                                                for (h656, t657) in zp::groups(&t649) {
                                                rt.tick();
                                                let hp660 = [h656];
                                                let p661 = zp::cat_path(&p655, &hp660);
                                                let s662 = zp::single(&p661);
                                                let s663 = zp::wrap(&s662, &i.k[10]);
                                                acc658.add(s663);
                                                }
                                                acc658.done()
                                                    };
                                                    rt.keep(k664, &v);
                                                    v
                                                  }
                                                };
                                                let s667 = zp::range(&t649, -1, 0);
                                                let mut k672 = rt.key(0x14e5ec25ba05bdae);
                                                let hs673 = rt.token(&s667);
                                                k672.hash(hs673);
                                                let s666 = match rt.look(&k672) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc670 = zp::Acc::new();
                                                for (h668, t669) in zp::groups(&s667) {
                                                rt.tick();
                                                acc670.add(i.l[14].clone());
                                                }
                                                acc670.done()
                                                    };
                                                    rt.keep(k672, &v);
                                                    v
                                                  }
                                                };
                                                let s674 = zp::cat(&s666, &s631);
                                                let s675 = zp::union(&s653, &s674);
                                                let v = s675;
                                                rt.keep(k652, &v);
                                                v
                                                  }
                                                };
                                                acc650.add(r651);
                                                }
                                                acc650.done()
                                                    };
                                                    rt.keep(k676, &v);
                                                    v
                                                  }
                                                };
                                                let v = s645;
                                                rt.keep(k644, &v);
                                                v
                                                  }
                                                };
                                                acc642.add(r643);
                                                }
                                                acc642.done()
                                                    };
                                                    rt.keep(k678, &v);
                                                    v
                                                  }
                                                };
                                                let v = s638;
                                                rt.keep(k636, &v);
                                                v
                                                  }
                                                };
                                                acc634.add(r635);
                                                }
                                                acc634.done()
                                                    };
                                                    rt.keep(k680, &v);
                                                    v
                                                  }
                                                };
                                                let v = s626;
                                                rt.keep(k625, &v);
                                                v
                                                  }
                                                };
                                                acc623.add(r624);
                                                }
                                                acc623.done()
                                                    };
                                                    rt.keep(k682, &v);
                                                    v
                                                  }
                                                };
                                                let v = s618;
                                                rt.keep(k617, &v);
                                                v
                                                  }
                                                };
                                                acc615.add(r616);
                                              }
                                              acc615.done()
                                            };
                                            rt.keep(k684, &v);
                                            v
                                          }
                                        };
                                        let v = s610;
                                        rt.keep(k609, &v);
                                        v
                                      }
                                    };
                                    acc607.add(r608);
                                  }
                                  acc607.done()
                                };
                                rt.keep(k686, &v);
                                v
                              }
                            };
                            let v = s603;
                            rt.keep(k601, &v);
                            v
                          }
                        };
                        acc599.add(r600);
                      }
                      acc599.done()
                    };
                    rt.keep(k688, &v);
                    v
                  }
                };
                let v = s591;
                rt.keep(k590, &v);
                v
              }
            };
            acc588.add(r589);
          }
          acc588.done()
        };
        rt.keep(k690, &v);
        v
      }
    };
    s585
}

fn f724(rt: &mut zp::Rt, i: &zp::In, q720: &zp::Space, q723: &[u8]) -> zp::Space {
    let mut k830 = rt.key(0x948477c0ae847bf5);
    let hs831 = rt.token(q720);
    k830.hash(hs831);
    k830.path(q723);
    let s725 = match rt.look(&k830) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc728 = zp::Acc::new();
          for (h726, t727) in zp::groups(q720) {
            rt.tick();
            let mut k730 = rt.key(0x6b7b883f517b840a);
            k730.byte(h726);
            k730.space(rt, &t727);
            k730.path(q723);
            let r729 = match rt.look(&k730) {
              Some(v) => v,
              None => {
                let hp732 = [h726];
                let p733 = zp::cat_path(q723, &hp732);
                let s734 = zp::single(&p733);
                let s735 = zp::wrap(&s734, &i.k[12]);
                let s736 = zp::union(&i.l[13], &s735);
                let hs742 = rt.token(&s736);
                let mut k828 = rt.key(0x23f7cdd72acf678a);
                let hs829 = rt.token(&t727);
                k828.hash(hs829);
                k828.hash(hs742);
                let s731 = match rt.look(&k828) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc739 = zp::Acc::new();
                      for (h737, t738) in zp::groups(&t727) {
                        rt.tick();
                        let mut k741 = rt.key(0xdc083228d5309875);
                        k741.byte(h737);
                        k741.space(rt, &t738);
                        k741.hash(hs742);
                        let r740 = match rt.look(&k741) {
                          Some(v) => v,
                          None => {
                            let hp744 = [h737];
                            let mut k826 = rt.key(0x2e00ac70165208b1);
                            let hs827 = rt.token(&t738);
                            k826.hash(hs827);
                            k826.path(&hp744);
                            k826.hash(hs742);
                            let s743 = match rt.look(&k826) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc747 = zp::Acc::new();
                                  for (h745, t746) in zp::groups(&t738) {
                                    rt.tick();
                                    let mut k749 = rt.key(0xd1ff538fe9adf74e);
                                    k749.byte(h745);
                                    k749.space(rt, &t746);
                                    k749.path(&hp744);
                                    k749.hash(hs742);
                                    let r748 = match rt.look(&k749) {
                                      Some(v) => v,
                                      None => {
                                        let hp751 = [h745];
                                        let p752 = zp::cat_path(&hp744, &hp751);
                                        let mut k824 = rt.key(0x8619f92c6076a477);
                                        let hs825 = rt.token(&t746);
                                        k824.hash(hs825);
                                        k824.path(&p752);
                                        k824.hash(hs742);
                                        let s750 = match rt.look(&k824) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc755 = zp::Acc::new();
                                              for (h753, t754) in zp::groups(&t746) {
                                                rt.tick();
                                                let mut k757 = rt.key(0x79e606d39f895b88);
                                                k757.byte(h753);
                                                k757.space(rt, &t754);
                                                k757.path(&p752);
                                                k757.hash(hs742);
                                                let r756 = match rt.look(&k757) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp759 = [h753];
                                                let p760 = zp::cat_path(&p752, &hp759);
                                                let mut k822 = rt.key(0xf742c828fd6058e9);
                                                let hs823 = rt.token(&t754);
                                                k822.hash(hs823);
                                                k822.path(&p760);
                                                k822.hash(hs742);
                                                let s758 = match rt.look(&k822) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc763 = zp::Acc::new();
                                                for (h761, t762) in zp::groups(&t754) {
                                                rt.tick();
                                                let mut k765 = rt.key(0x08bd37d7029fa716);
                                                k765.byte(h761);
                                                k765.space(rt, &t762);
                                                k765.path(&p760);
                                                k765.hash(hs742);
                                                let r764 = match rt.look(&k765) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp767 = [h761];
                                                let p768 = zp::cat_path(&p760, &hp767);
                                                let s769 = zp::single(&p768);
                                                let s770 = zp::wrap(&s769, &i.k[8]);
                                                let s771 = zp::union(&s736, &s770);
                                                let hs777 = rt.token(&s771);
                                                let mut k820 = rt.key(0x7f067477d7d54af4);
                                                let hs821 = rt.token(&t762);
                                                k820.hash(hs821);
                                                k820.hash(hs777);
                                                let s766 = match rt.look(&k820) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc774 = zp::Acc::new();
                                                for (h772, t773) in zp::groups(&t762) {
                                                rt.tick();
                                                let mut k776 = rt.key(0x80f98b88282ab50b);
                                                k776.byte(h772);
                                                k776.space(rt, &t773);
                                                k776.hash(hs777);
                                                let r775 = match rt.look(&k776) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp779 = [h772];
                                                let mut k818 = rt.key(0x1b8b2ce4808089d1);
                                                let hs819 = rt.token(&t773);
                                                k818.hash(hs819);
                                                k818.path(&hp779);
                                                k818.hash(hs777);
                                                let s778 = match rt.look(&k818) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc782 = zp::Acc::new();
                                                for (h780, t781) in zp::groups(&t773) {
                                                rt.tick();
                                                let mut k784 = rt.key(0xe474d31b7f7f762e);
                                                k784.byte(h780);
                                                k784.space(rt, &t781);
                                                k784.path(&hp779);
                                                k784.hash(hs777);
                                                let r783 = match rt.look(&k784) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp786 = [h780];
                                                let p787 = zp::cat_path(&hp779, &hp786);
                                                let mut k816 = rt.key(0x5a15daa4d8f65835);
                                                let hs817 = rt.token(&t781);
                                                k816.hash(hs817);
                                                k816.path(&p787);
                                                k816.hash(hs777);
                                                let s785 = match rt.look(&k816) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc790 = zp::Acc::new();
                                                for (h788, t789) in zp::groups(&t781) {
                                                rt.tick();
                                                let mut k792 = rt.key(0xa5ea255b2709a7ca);
                                                k792.byte(h788);
                                                k792.space(rt, &t789);
                                                k792.path(&p787);
                                                k792.hash(hs777);
                                                let r791 = match rt.look(&k792) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp794 = [h788];
                                                let p795 = zp::cat_path(&p787, &hp794);
                                                let mut k804 = rt.key(0xe16e0790e5e98c1a);
                                                let hs805 = rt.token(&t789);
                                                k804.hash(hs805);
                                                k804.path(&p795);
                                                let s793 = match rt.look(&k804) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc798 = zp::Acc::new();
                                                for (h796, t797) in zp::groups(&t789) {
                                                rt.tick();
                                                let hp800 = [h796];
                                                let p801 = zp::cat_path(&p795, &hp800);
                                                let s802 = zp::single(&p801);
                                                let s803 = zp::wrap(&s802, &i.k[9]);
                                                acc798.add(s803);
                                                }
                                                acc798.done()
                                                    };
                                                    rt.keep(k804, &v);
                                                    v
                                                  }
                                                };
                                                let s807 = zp::range(&t789, -1, 0);
                                                let mut k812 = rt.key(0x14e5ec25ba05bdae);
                                                let hs813 = rt.token(&s807);
                                                k812.hash(hs813);
                                                let s806 = match rt.look(&k812) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc810 = zp::Acc::new();
                                                for (h808, t809) in zp::groups(&s807) {
                                                rt.tick();
                                                acc810.add(i.l[14].clone());
                                                }
                                                acc810.done()
                                                    };
                                                    rt.keep(k812, &v);
                                                    v
                                                  }
                                                };
                                                let s814 = zp::cat(&s806, &s771);
                                                let s815 = zp::union(&s793, &s814);
                                                let v = s815;
                                                rt.keep(k792, &v);
                                                v
                                                  }
                                                };
                                                acc790.add(r791);
                                                }
                                                acc790.done()
                                                    };
                                                    rt.keep(k816, &v);
                                                    v
                                                  }
                                                };
                                                let v = s785;
                                                rt.keep(k784, &v);
                                                v
                                                  }
                                                };
                                                acc782.add(r783);
                                                }
                                                acc782.done()
                                                    };
                                                    rt.keep(k818, &v);
                                                    v
                                                  }
                                                };
                                                let v = s778;
                                                rt.keep(k776, &v);
                                                v
                                                  }
                                                };
                                                acc774.add(r775);
                                                }
                                                acc774.done()
                                                    };
                                                    rt.keep(k820, &v);
                                                    v
                                                  }
                                                };
                                                let v = s766;
                                                rt.keep(k765, &v);
                                                v
                                                  }
                                                };
                                                acc763.add(r764);
                                                }
                                                acc763.done()
                                                    };
                                                    rt.keep(k822, &v);
                                                    v
                                                  }
                                                };
                                                let v = s758;
                                                rt.keep(k757, &v);
                                                v
                                                  }
                                                };
                                                acc755.add(r756);
                                              }
                                              acc755.done()
                                            };
                                            rt.keep(k824, &v);
                                            v
                                          }
                                        };
                                        let v = s750;
                                        rt.keep(k749, &v);
                                        v
                                      }
                                    };
                                    acc747.add(r748);
                                  }
                                  acc747.done()
                                };
                                rt.keep(k826, &v);
                                v
                              }
                            };
                            let v = s743;
                            rt.keep(k741, &v);
                            v
                          }
                        };
                        acc739.add(r740);
                      }
                      acc739.done()
                    };
                    rt.keep(k828, &v);
                    v
                  }
                };
                let v = s731;
                rt.keep(k730, &v);
                v
              }
            };
            acc728.add(r729);
          }
          acc728.done()
        };
        rt.keep(k830, &v);
        v
      }
    };
    s725
}

fn f865(rt: &mut zp::Rt, i: &zp::In, q860: &zp::Space, q863: &[u8], q864: &zp::Space) -> zp::Space {
    let hs872 = rt.token(q864);
    let mut k915 = rt.key(0xd0512bd7a3aafb00);
    let hs916 = rt.token(q860);
    k915.hash(hs916);
    k915.path(q863);
    k915.hash(hs872);
    let s866 = match rt.look(&k915) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc869 = zp::Acc::new();
          for (h867, t868) in zp::groups(q860) {
            rt.tick();
            let mut k871 = rt.key(0x2faed4285c5504ff);
            k871.byte(h867);
            k871.space(rt, &t868);
            k871.path(q863);
            k871.hash(hs872);
            let r870 = match rt.look(&k871) {
              Some(v) => v,
              None => {
                let hp874 = [h867];
                let p875 = zp::cat_path(q863, &hp874);
                let mut k913 = rt.key(0x61d08b50daa93356);
                k913.hash(hs872);
                k913.path(&p875);
                let s873 = match rt.look(&k913) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc878 = zp::Acc::new();
                      for (h876, t877) in zp::groups(q864) {
                        rt.tick();
                        let mut k880 = rt.key(0x9e2f74af2556cca9);
                        k880.byte(h876);
                        k880.space(rt, &t877);
                        k880.path(&p875);
                        let r879 = match rt.look(&k880) {
                          Some(v) => v,
                          None => {
                            let hp882 = [h876];
                            let mut k911 = rt.key(0x87181c6c44116b3a);
                            let hs912 = rt.token(&t877);
                            k911.hash(hs912);
                            k911.path(&hp882);
                            k911.path(&p875);
                            let s881 = match rt.look(&k911) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc885 = zp::Acc::new();
                                  for (h883, t884) in zp::groups(&t877) {
                                    rt.tick();
                                    let mut k887 = rt.key(0x78e7e393bbee94c5);
                                    k887.byte(h883);
                                    k887.space(rt, &t884);
                                    k887.path(&hp882);
                                    k887.path(&p875);
                                    let r886 = match rt.look(&k887) {
                                      Some(v) => v,
                                      None => {
                                        let hp889 = [h883];
                                        let p890 = zp::cat_path(&hp882, &hp889);
                                        let mut k909 = rt.key(0x31e1d2d91bc0ac6e);
                                        let hs910 = rt.token(&t884);
                                        k909.hash(hs910);
                                        k909.path(&p890);
                                        k909.path(&p875);
                                        let s888 = match rt.look(&k909) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc893 = zp::Acc::new();
                                              for (h891, t892) in zp::groups(&t884) {
                                                rt.tick();
                                                let mut k895 = rt.key(0xce1e2d26e43f5391);
                                                k895.byte(h891);
                                                k895.space(rt, &t892);
                                                k895.path(&p890);
                                                k895.path(&p875);
                                                let r894 = match rt.look(&k895) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp897 = [h891];
                                                let p898 = zp::cat_path(&p890, &hp897);
                                                let mut k907 = rt.key(0x088ee80532a46b64);
                                                let hs908 = rt.token(&t892);
                                                k907.hash(hs908);
                                                k907.path(&p875);
                                                k907.path(&p898);
                                                let s896 = match rt.look(&k907) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc901 = zp::Acc::new();
                                                for (h899, t900) in zp::groups(&t892) {
                                                rt.tick();
                                                let s903 = zp::unwrap(&t900, &p875);
                                                let hp904 = [h899];
                                                let p905 = zp::cat_path(&p898, &hp904);
                                                let s906 = zp::wrap(&s903, &p905);
                                                acc901.add(s906);
                                                }
                                                acc901.done()
                                                    };
                                                    rt.keep(k907, &v);
                                                    v
                                                  }
                                                };
                                                let v = s896;
                                                rt.keep(k895, &v);
                                                v
                                                  }
                                                };
                                                acc893.add(r894);
                                              }
                                              acc893.done()
                                            };
                                            rt.keep(k909, &v);
                                            v
                                          }
                                        };
                                        let v = s888;
                                        rt.keep(k887, &v);
                                        v
                                      }
                                    };
                                    acc885.add(r886);
                                  }
                                  acc885.done()
                                };
                                rt.keep(k911, &v);
                                v
                              }
                            };
                            let v = s881;
                            rt.keep(k880, &v);
                            v
                          }
                        };
                        acc878.add(r879);
                      }
                      acc878.done()
                    };
                    rt.keep(k913, &v);
                    v
                  }
                };
                let s914 = zp::cat(&s873, &t868);
                let v = s914;
                rt.keep(k871, &v);
                v
              }
            };
            acc869.add(r870);
          }
          acc869.done()
        };
        rt.keep(k915, &v);
        v
      }
    };
    s866
}

fn f950(rt: &mut zp::Rt, i: &zp::In, q944: &zp::Space, q947: &[u8], q948: &[u8], q949: &zp::Space) -> zp::Space {
    let hs957 = rt.token(q949);
    let mut k1026 = rt.key(0x41898ffa96de1638);
    let hs1027 = rt.token(q944);
    k1026.hash(hs1027);
    k1026.path(q947);
    k1026.path(q948);
    k1026.hash(hs957);
    let s951 = match rt.look(&k1026) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc954 = zp::Acc::new();
          for (h952, t953) in zp::groups(q944) {
            rt.tick();
            let mut k956 = rt.key(0xbe7670056921e9c7);
            k956.byte(h952);
            k956.space(rt, &t953);
            k956.path(q947);
            k956.path(q948);
            k956.hash(hs957);
            let r955 = match rt.look(&k956) {
              Some(v) => v,
              None => {
                let hp959 = [h952];
                let p960 = zp::cat_path(q947, &hp959);
                let p961 = zp::cat_path(q948, &p960);
                let p962 = zp::cat_path(&p961, q948);
                let s963 = zp::unwrap(q949, &p962);
                let s964 = zp::unwrap(&t953, &i.k[8]);
                let s965 = zp::unwrap(&t953, &i.k[9]);
                let s966 = zp::cat(&s964, &s965);
                let s967 = zp::unwrap(&t953, &i.k[10]);
                let s968 = zp::cat(&s966, &s967);
                let s969 = zp::unwrap(&t953, &i.k[12]);
                let s970 = zp::cat(&s969, &s965);
                let s971 = zp::cat(&s970, &s967);
                let s972 = zp::cat(&s969, &s964);
                let s973 = zp::cat(&s972, &s967);
                let s974 = zp::cat(&s972, &s965);
                let hs980 = rt.token(&s968);
                let hs981 = rt.token(&s971);
                let hs982 = rt.token(&s973);
                let hs983 = rt.token(&s974);
                let mut k1024 = rt.key(0xc91dd1890838f3be);
                let hs1025 = rt.token(&s963);
                k1024.hash(hs1025);
                k1024.hash(hs980);
                k1024.hash(hs981);
                k1024.hash(hs982);
                k1024.hash(hs983);
                let s958 = match rt.look(&k1024) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc977 = zp::Acc::new();
                      for (h975, t976) in zp::groups(&s963) {
                        rt.tick();
                        let mut k979 = rt.key(0x36e22e76f7c70c41);
                        k979.byte(h975);
                        k979.space(rt, &t976);
                        k979.hash(hs980);
                        k979.hash(hs981);
                        k979.hash(hs982);
                        k979.hash(hs983);
                        let r978 = match rt.look(&k979) {
                          Some(v) => v,
                          None => {
                            let hp985 = [h975];
                            let mut k1022 = rt.key(0xf603f657e3587718);
                            let hs1023 = rt.token(&t976);
                            k1022.hash(hs1023);
                            k1022.path(&hp985);
                            k1022.hash(hs980);
                            k1022.hash(hs981);
                            k1022.hash(hs982);
                            k1022.hash(hs983);
                            let s984 = match rt.look(&k1022) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc988 = zp::Acc::new();
                                  for (h986, t987) in zp::groups(&t976) {
                                    rt.tick();
                                    let mut k990 = rt.key(0x09fc09a81ca788e7);
                                    k990.byte(h986);
                                    k990.space(rt, &t987);
                                    k990.path(&hp985);
                                    k990.hash(hs980);
                                    k990.hash(hs981);
                                    k990.hash(hs982);
                                    k990.hash(hs983);
                                    let r989 = match rt.look(&k990) {
                                      Some(v) => v,
                                      None => {
                                        let hp992 = [h986];
                                        let p993 = zp::cat_path(&hp985, &hp992);
                                        let mut k1020 = rt.key(0x21604b78ddc6344b);
                                        let hs1021 = rt.token(&t987);
                                        k1020.hash(hs1021);
                                        k1020.path(&p993);
                                        k1020.hash(hs980);
                                        k1020.hash(hs981);
                                        k1020.hash(hs982);
                                        k1020.hash(hs983);
                                        let s991 = match rt.look(&k1020) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc996 = zp::Acc::new();
                                              for (h994, t995) in zp::groups(&t987) {
                                                rt.tick();
                                                let mut k998 = rt.key(0xde9fb4872239cbb4);
                                                k998.byte(h994);
                                                k998.space(rt, &t995);
                                                k998.path(&p993);
                                                k998.hash(hs980);
                                                k998.hash(hs981);
                                                k998.hash(hs982);
                                                k998.hash(hs983);
                                                let r997 = match rt.look(&k998) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1000 = [h994];
                                                let p1001 = zp::cat_path(&p993, &hp1000);
                                                let mut k1018 = rt.key(0x89edee02ab5e1232);
                                                let hs1019 = rt.token(&t995);
                                                k1018.hash(hs1019);
                                                k1018.path(&p1001);
                                                k1018.hash(hs980);
                                                k1018.hash(hs981);
                                                k1018.hash(hs982);
                                                k1018.hash(hs983);
                                                let s999 = match rt.look(&k1018) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1004 = zp::Acc::new();
                                                for (h1002, t1003) in zp::groups(&t995) {
                                                rt.tick();
                                                let hp1006 = [h1002];
                                                let p1007 = zp::cat_path(&p1001, &hp1006);
                                                let s1008 = zp::single(&p1007);
                                                let s1009 = zp::inter(&s1008, &i.l[1]);
                                                let s1010 = zp::cat(&s1009, &s968);
                                                let s1011 = zp::inter(&s1008, &i.l[2]);
                                                let s1012 = zp::cat(&s1011, &s971);
                                                let s1013 = zp::inter(&s1008, &i.l[3]);
                                                let s1014 = zp::cat(&s1013, &s973);
                                                let s1015 = zp::inter(&s1008, &i.l[4]);
                                                let s1016 = zp::cat(&s1015, &s974);
                                                let s1017 = zp::union_all(&[&s1010, &s1012, &s1014, &s1016]);
                                                acc1004.add(s1017);
                                                }
                                                acc1004.done()
                                                    };
                                                    rt.keep(k1018, &v);
                                                    v
                                                  }
                                                };
                                                let v = s999;
                                                rt.keep(k998, &v);
                                                v
                                                  }
                                                };
                                                acc996.add(r997);
                                              }
                                              acc996.done()
                                            };
                                            rt.keep(k1020, &v);
                                            v
                                          }
                                        };
                                        let v = s991;
                                        rt.keep(k990, &v);
                                        v
                                      }
                                    };
                                    acc988.add(r989);
                                  }
                                  acc988.done()
                                };
                                rt.keep(k1022, &v);
                                v
                              }
                            };
                            let v = s984;
                            rt.keep(k979, &v);
                            v
                          }
                        };
                        acc977.add(r978);
                      }
                      acc977.done()
                    };
                    rt.keep(k1024, &v);
                    v
                  }
                };
                let v = s958;
                rt.keep(k956, &v);
                v
              }
            };
            acc954.add(r955);
          }
          acc954.done()
        };
        rt.keep(k1026, &v);
        v
      }
    };
    s951
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s6 = zp::wrap(&i.l[5], &i.k[0]);
    let s7 = zp::wrap(&i.l[6], &i.k[1]);
    let s8 = zp::wrap(&i.l[7], &i.k[2]);
    let s9 = zp::wrap(&i.l[6], &i.k[3]);
    let s10 = zp::wrap(&i.l[5], &i.k[4]);
    let s11 = zp::wrap(&i.l[8], &i.k[5]);
    let s12 = zp::wrap(&i.l[7], &i.k[6]);
    let s13 = zp::wrap(&i.l[8], &i.k[7]);
    let s14 = zp::union_all(&[&s6, &s7, &s8, &s9, &s10, &s11, &s12, &s13]);
    let s5 = {
      let mut acc17 = zp::Acc::new();
      for (h15, t16) in zp::groups(&s14) {
        rt.tick();
        let hp20 = [h15];
        let mut k120 = rt.key(0x2cdc9e18b4014e0c);
        let hs121 = rt.token(&t16);
        k120.hash(hs121);
        k120.path(&hp20);
        let s19 = match rt.look(&k120) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc23 = zp::Acc::new();
              for (h21, t22) in zp::groups(&t16) {
                rt.tick();
                let hp26 = [h21];
                let p27 = zp::cat_path(&hp20, &hp26);
                let mut k118 = rt.key(0x6ed3e9297021c0a2);
                let hs119 = rt.token(&t22);
                k118.hash(hs119);
                k118.path(&p27);
                let s25 = match rt.look(&k118) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc30 = zp::Acc::new();
                      for (h28, t29) in zp::groups(&t22) {
                        rt.tick();
                        let hp33 = [h28];
                        let p34 = zp::cat_path(&p27, &hp33);
                        let mut k116 = rt.key(0x502432bc89281084);
                        let hs117 = rt.token(&t29);
                        k116.hash(hs117);
                        k116.path(&p34);
                        let s32 = match rt.look(&k116) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc37 = zp::Acc::new();
                              for (h35, t36) in zp::groups(&t29) {
                                rt.tick();
                                let hp40 = [h35];
                                let p41 = zp::cat_path(&p34, &hp40);
                                let mut k114 = rt.key(0xa60421e770716a7a);
                                let hs115 = rt.token(&t36);
                                k114.hash(hs115);
                                k114.path(&p41);
                                let s39 = match rt.look(&k114) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc44 = zp::Acc::new();
                                      for (h42, t43) in zp::groups(&t36) {
                                        rt.tick();
                                        let hp47 = [h42];
                                        let mut k112 = rt.key(0x595f3ad861770e69);
                                        let hs113 = rt.token(&t43);
                                        k112.hash(hs113);
                                        k112.path(&hp47);
                                        k112.path(&p41);
                                        let s46 = match rt.look(&k112) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc50 = zp::Acc::new();
                                              for (h48, t49) in zp::groups(&t43) {
                                                rt.tick();
                                                let hp53 = [h48];
                                                let p54 = zp::cat_path(&hp47, &hp53);
                                                let mut k110 = rt.key(0x3cf1b0b3947d1d06);
                                                let hs111 = rt.token(&t49);
                                                k110.hash(hs111);
                                                k110.path(&p54);
                                                k110.path(&p41);
                                                let s52 = match rt.look(&k110) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc57 = zp::Acc::new();
                                                for (h55, t56) in zp::groups(&t49) {
                                                rt.tick();
                                                let hp60 = [h55];
                                                let p61 = zp::cat_path(&p54, &hp60);
                                                let mut k108 = rt.key(0xf3a8b25df9c5b3cd);
                                                let hs109 = rt.token(&t56);
                                                k108.hash(hs109);
                                                k108.path(&p61);
                                                k108.path(&p41);
                                                let s59 = match rt.look(&k108) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc64 = zp::Acc::new();
                                                for (h62, t63) in zp::groups(&t56) {
                                                rt.tick();
                                                let mut k100 = rt.key(0xbe33f681eff8a348);
                                                let hs101 = rt.token(&t63);
                                                k100.hash(hs101);
                                                let s66 = match rt.look(&k100) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc69 = zp::Acc::new();
                                                for (h67, t68) in zp::groups(&t63) {
                                                rt.tick();
                                                let hp72 = [h67];
                                                let mut k98 = rt.key(0x5cc78eada9a9faf8);
                                                let hs99 = rt.token(&t68);
                                                k98.hash(hs99);
                                                k98.path(&hp72);
                                                let s71 = match rt.look(&k98) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc75 = zp::Acc::new();
                                                for (h73, t74) in zp::groups(&t68) {
                                                rt.tick();
                                                let hp78 = [h73];
                                                let p79 = zp::cat_path(&hp72, &hp78);
                                                let mut k96 = rt.key(0x07768dd927ed980d);
                                                let hs97 = rt.token(&t74);
                                                k96.hash(hs97);
                                                k96.path(&p79);
                                                let s77 = match rt.look(&k96) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc82 = zp::Acc::new();
                                                for (h80, t81) in zp::groups(&t74) {
                                                rt.tick();
                                                let hp85 = [h80];
                                                let p86 = zp::cat_path(&p79, &hp85);
                                                let mut k94 = rt.key(0xc177b16e08f261d6);
                                                let hs95 = rt.token(&t81);
                                                k94.hash(hs95);
                                                k94.path(&p86);
                                                let s84 = match rt.look(&k94) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc89 = zp::Acc::new();
                                                for (h87, t88) in zp::groups(&t81) {
                                                rt.tick();
                                                let hp91 = [h87];
                                                let p92 = zp::cat_path(&p86, &hp91);
                                                let s93 = zp::single(&p92);
                                                acc89.add(s93);
                                                }
                                                acc89.done()
                                                    };
                                                    rt.keep(k94, &v);
                                                    v
                                                  }
                                                };
                                                acc82.add(s84);
                                                }
                                                acc82.done()
                                                    };
                                                    rt.keep(k96, &v);
                                                    v
                                                  }
                                                };
                                                acc75.add(s77);
                                                }
                                                acc75.done()
                                                    };
                                                    rt.keep(k98, &v);
                                                    v
                                                  }
                                                };
                                                acc69.add(s71);
                                                }
                                                acc69.done()
                                                    };
                                                    rt.keep(k100, &v);
                                                    v
                                                  }
                                                };
                                                let s102 = zp::raf(&i.l[9], &s66);
                                                let s103 = zp::union(&s102, &t63);
                                                let hp104 = [h62];
                                                let p105 = zp::cat_path(&p61, &hp104);
                                                let p106 = zp::cat_path(&p41, &p105);
                                                let s107 = zp::wrap(&s103, &p106);
                                                acc64.add(s107);
                                                }
                                                acc64.done()
                                                    };
                                                    rt.keep(k108, &v);
                                                    v
                                                  }
                                                };
                                                acc57.add(s59);
                                                }
                                                acc57.done()
                                                    };
                                                    rt.keep(k110, &v);
                                                    v
                                                  }
                                                };
                                                acc50.add(s52);
                                              }
                                              acc50.done()
                                            };
                                            rt.keep(k112, &v);
                                            v
                                          }
                                        };
                                        acc44.add(s46);
                                      }
                                      acc44.done()
                                    };
                                    rt.keep(k114, &v);
                                    v
                                  }
                                };
                                acc37.add(s39);
                              }
                              acc37.done()
                            };
                            rt.keep(k116, &v);
                            v
                          }
                        };
                        acc30.add(s32);
                      }
                      acc30.done()
                    };
                    rt.keep(k118, &v);
                    v
                  }
                };
                acc23.add(s25);
              }
              acc23.done()
            };
            rt.keep(k120, &v);
            v
          }
        };
        acc17.add(s19);
      }
      acc17.done()
    };
    let hs127 = rt.token(&s5);
    let s1 = {
      let mut cur2 = i.l[0].clone();
      loop {
        rt.tick();
        let step3 = {
          let s4 = {
            let mut acc124 = zp::Acc::new();
            for (h122, t123) in zp::groups(&cur2) {
              rt.tick();
              let mut k126 = rt.key(0xb0a052f2d6434c3e);
              k126.byte(h122);
              k126.space(rt, &t123);
              k126.hash(hs127);
              let r125 = match rt.look(&k126) {
                Some(v) => v,
                None => {
                  let hp129 = [h122];
                  let mut k1063 = rt.key(0x3f16c0defc67fc62);
                  let hs1064 = rt.token(&t123);
                  k1063.hash(hs1064);
                  k1063.path(&hp129);
                  k1063.hash(hs127);
                  let s128 = match rt.look(&k1063) {
                    Some(v) => v,
                    None => {
                      let v = {
                        let mut acc132 = zp::Acc::new();
                        for (h130, t131) in zp::groups(&t123) {
                          rt.tick();
                          let mut k134 = rt.key(0xc0e93f210398039d);
                          k134.byte(h130);
                          k134.space(rt, &t131);
                          k134.path(&hp129);
                          k134.hash(hs127);
                          let r133 = match rt.look(&k134) {
                            Some(v) => v,
                            None => {
                              let hp136 = [h130];
                              let p137 = zp::cat_path(&hp129, &hp136);
                              let mut k1061 = rt.key(0xecbb79bd5b73b931);
                              let hs1062 = rt.token(&t131);
                              k1061.hash(hs1062);
                              k1061.path(&p137);
                              k1061.hash(hs127);
                              let s135 = match rt.look(&k1061) {
                                Some(v) => v,
                                None => {
                                  let v = {
                                    let mut acc140 = zp::Acc::new();
                                    for (h138, t139) in zp::groups(&t131) {
                                      rt.tick();
                                      let mut k142 = rt.key(0x13448642a48c46ce);
                                      k142.byte(h138);
                                      k142.space(rt, &t139);
                                      k142.path(&p137);
                                      k142.hash(hs127);
                                      let r141 = match rt.look(&k142) {
                                        Some(v) => v,
                                        None => {
                                          let hp144 = [h138];
                                          let p145 = zp::cat_path(&p137, &hp144);
                                          let mut k1059 = rt.key(0x2a2fa93372dd807c);
                                          let hs1060 = rt.token(&t139);
                                          k1059.hash(hs1060);
                                          k1059.path(&p145);
                                          k1059.hash(hs127);
                                          let s143 = match rt.look(&k1059) {
                                            Some(v) => v,
                                            None => {
                                              let v = {
                                                let mut acc148 = zp::Acc::new();
                                                for (h146, t147) in zp::groups(&t139) {
                                                rt.tick();
                                                let mut k150 = rt.key(0xd5d056cc8d227f83);
                                                k150.byte(h146);
                                                k150.space(rt, &t147);
                                                k150.path(&p145);
                                                k150.hash(hs127);
                                                let r149 = match rt.look(&k150) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp152 = [h146];
                                                let p153 = zp::cat_path(&p145, &hp152);
                                                let s154 = zp::single(&p153);
                                                let s155 = zp::inter(&s154, &i.l[1]);
                                                let s156 = zp::tails_union(&s155);
                                                let s157 = zp::tails_union(&s156);
                                                let s158 = zp::tails_union(&s157);
                                                let s159 = zp::tails_union(&s158);
                                                let s160 = zp::inter(&s154, &i.l[2]);
                                                let s161 = zp::tails_union(&s160);
                                                let s162 = zp::tails_union(&s161);
                                                let s163 = zp::tails_union(&s162);
                                                let s164 = zp::tails_union(&s163);
                                                let s165 = zp::inter(&s154, &i.l[3]);
                                                let s166 = zp::tails_union(&s165);
                                                let s167 = zp::tails_union(&s166);
                                                let s168 = zp::tails_union(&s167);
                                                let s169 = zp::tails_union(&s168);
                                                let s170 = zp::inter(&s154, &i.l[4]);
                                                let s171 = zp::tails_union(&s170);
                                                let s172 = zp::tails_union(&s171);
                                                let s173 = zp::tails_union(&s172);
                                                let s174 = zp::tails_union(&s173);
                                                let s175 = zp::unwrap(&s5, &p153);
                                                let hs181 = rt.token(&s159);
                                                let hs182 = rt.token(&s164);
                                                let hs183 = rt.token(&s169);
                                                let hs184 = rt.token(&s174);
                                                let hs185 = rt.token(&s175);
                                                let mut k1057 = rt.key(0x03bc82475dc0bf40);
                                                let hs1058 = rt.token(&t147);
                                                k1057.hash(hs1058);
                                                k1057.hash(hs181);
                                                k1057.hash(hs182);
                                                k1057.hash(hs183);
                                                k1057.hash(hs184);
                                                k1057.hash(hs185);
                                                k1057.path(&p153);
                                                k1057.hash(hs127);
                                                let s151 = match rt.look(&k1057) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc178 = zp::Acc::new();
                                                for (h176, t177) in zp::groups(&t147) {
                                                rt.tick();
                                                let mut k180 = rt.key(0xfc437db8a23f40bf);
                                                k180.byte(h176);
                                                k180.space(rt, &t177);
                                                k180.hash(hs181);
                                                k180.hash(hs182);
                                                k180.hash(hs183);
                                                k180.hash(hs184);
                                                k180.hash(hs185);
                                                k180.path(&p153);
                                                k180.hash(hs127);
                                                let r179 = match rt.look(&k180) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp187 = [h176];
                                                let mut k1055 = rt.key(0x95a3b1e7d93a236f);
                                                let hs1056 = rt.token(&t177);
                                                k1055.hash(hs1056);
                                                k1055.path(&hp187);
                                                k1055.hash(hs181);
                                                k1055.hash(hs182);
                                                k1055.hash(hs183);
                                                k1055.hash(hs184);
                                                k1055.hash(hs185);
                                                k1055.path(&p153);
                                                k1055.hash(hs127);
                                                let s186 = match rt.look(&k1055) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc190 = zp::Acc::new();
                                                for (h188, t189) in zp::groups(&t177) {
                                                rt.tick();
                                                let mut k192 = rt.key(0x6a5c4e1826c5dc90);
                                                k192.byte(h188);
                                                k192.space(rt, &t189);
                                                k192.path(&hp187);
                                                k192.hash(hs181);
                                                k192.hash(hs182);
                                                k192.hash(hs183);
                                                k192.hash(hs184);
                                                k192.hash(hs185);
                                                k192.path(&p153);
                                                k192.hash(hs127);
                                                let r191 = match rt.look(&k192) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp194 = [h188];
                                                let p195 = zp::cat_path(&hp187, &hp194);
                                                let mut k1053 = rt.key(0x2e84b4e67d518215);
                                                let hs1054 = rt.token(&t189);
                                                k1053.hash(hs1054);
                                                k1053.path(&p195);
                                                k1053.hash(hs181);
                                                k1053.hash(hs182);
                                                k1053.hash(hs183);
                                                k1053.hash(hs184);
                                                k1053.hash(hs185);
                                                k1053.path(&p153);
                                                k1053.hash(hs127);
                                                let s193 = match rt.look(&k1053) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc198 = zp::Acc::new();
                                                for (h196, t197) in zp::groups(&t189) {
                                                rt.tick();
                                                let mut k200 = rt.key(0xd17b4b1982ae7dea);
                                                k200.byte(h196);
                                                k200.space(rt, &t197);
                                                k200.path(&p195);
                                                k200.hash(hs181);
                                                k200.hash(hs182);
                                                k200.hash(hs183);
                                                k200.hash(hs184);
                                                k200.hash(hs185);
                                                k200.path(&p153);
                                                k200.hash(hs127);
                                                let r199 = match rt.look(&k200) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp202 = [h196];
                                                let p203 = zp::cat_path(&p195, &hp202);
                                                let mut k1051 = rt.key(0xe497ef5481898127);
                                                let hs1052 = rt.token(&t197);
                                                k1051.hash(hs1052);
                                                k1051.path(&p203);
                                                k1051.hash(hs181);
                                                k1051.hash(hs182);
                                                k1051.hash(hs183);
                                                k1051.hash(hs184);
                                                k1051.hash(hs185);
                                                k1051.path(&p153);
                                                k1051.hash(hs127);
                                                let s201 = match rt.look(&k1051) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc206 = zp::Acc::new();
                                                for (h204, t205) in zp::groups(&t197) {
                                                rt.tick();
                                                let mut k208 = rt.key(0x1b6810ab7e767ed8);
                                                k208.byte(h204);
                                                k208.space(rt, &t205);
                                                k208.path(&p203);
                                                k208.hash(hs181);
                                                k208.hash(hs182);
                                                k208.hash(hs183);
                                                k208.hash(hs184);
                                                k208.hash(hs185);
                                                k208.path(&p153);
                                                k208.hash(hs127);
                                                let r207 = match rt.look(&k208) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp210 = [h204];
                                                let p211 = zp::cat_path(&p203, &hp210);
                                                let mut k1049 = rt.key(0xe66e228bdb614b5e);
                                                let hs1050 = rt.token(&t205);
                                                k1049.hash(hs1050);
                                                k1049.path(&p211);
                                                k1049.hash(hs181);
                                                k1049.hash(hs182);
                                                k1049.hash(hs183);
                                                k1049.hash(hs184);
                                                k1049.hash(hs185);
                                                k1049.path(&p153);
                                                k1049.hash(hs127);
                                                let s209 = match rt.look(&k1049) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc214 = zp::Acc::new();
                                                for (h212, t213) in zp::groups(&t205) {
                                                rt.tick();
                                                let mut k216 = rt.key(0x1991dd74249eb4a1);
                                                k216.byte(h212);
                                                k216.space(rt, &t213);
                                                k216.path(&p211);
                                                k216.hash(hs181);
                                                k216.hash(hs182);
                                                k216.hash(hs183);
                                                k216.hash(hs184);
                                                k216.hash(hs185);
                                                k216.path(&p153);
                                                k216.hash(hs127);
                                                let r215 = match rt.look(&k216) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp218 = [h212];
                                                let mut k1047 = rt.key(0x4f2f4af4421b4596);
                                                let hs1048 = rt.token(&t213);
                                                k1047.hash(hs1048);
                                                k1047.path(&hp218);
                                                k1047.path(&p211);
                                                k1047.hash(hs181);
                                                k1047.hash(hs182);
                                                k1047.hash(hs183);
                                                k1047.hash(hs184);
                                                k1047.hash(hs185);
                                                k1047.path(&p153);
                                                k1047.hash(hs127);
                                                let s217 = match rt.look(&k1047) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc221 = zp::Acc::new();
                                                for (h219, t220) in zp::groups(&t213) {
                                                rt.tick();
                                                let mut k223 = rt.key(0xb0d0b50bbde4ba69);
                                                k223.byte(h219);
                                                k223.space(rt, &t220);
                                                k223.path(&hp218);
                                                k223.path(&p211);
                                                k223.hash(hs181);
                                                k223.hash(hs182);
                                                k223.hash(hs183);
                                                k223.hash(hs184);
                                                k223.hash(hs185);
                                                k223.path(&p153);
                                                k223.hash(hs127);
                                                let r222 = match rt.look(&k223) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp225 = [h219];
                                                let p226 = zp::cat_path(&hp218, &hp225);
                                                let mut k1045 = rt.key(0x48a06ce691bf4983);
                                                let hs1046 = rt.token(&t220);
                                                k1045.hash(hs1046);
                                                k1045.path(&p226);
                                                k1045.path(&p211);
                                                k1045.hash(hs181);
                                                k1045.hash(hs182);
                                                k1045.hash(hs183);
                                                k1045.hash(hs184);
                                                k1045.hash(hs185);
                                                k1045.path(&p153);
                                                k1045.hash(hs127);
                                                let s224 = match rt.look(&k1045) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc229 = zp::Acc::new();
                                                for (h227, t228) in zp::groups(&t220) {
                                                rt.tick();
                                                let mut k231 = rt.key(0xb75f93196e40b67c);
                                                k231.byte(h227);
                                                k231.space(rt, &t228);
                                                k231.path(&p226);
                                                k231.path(&p211);
                                                k231.hash(hs181);
                                                k231.hash(hs182);
                                                k231.hash(hs183);
                                                k231.hash(hs184);
                                                k231.hash(hs185);
                                                k231.path(&p153);
                                                k231.hash(hs127);
                                                let r230 = match rt.look(&k231) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp233 = [h227];
                                                let p234 = zp::cat_path(&p226, &hp233);
                                                let mut k1043 = rt.key(0xed427c69c8b2c73a);
                                                let hs1044 = rt.token(&t228);
                                                k1043.hash(hs1044);
                                                k1043.path(&p234);
                                                k1043.path(&p211);
                                                k1043.hash(hs181);
                                                k1043.hash(hs182);
                                                k1043.hash(hs183);
                                                k1043.hash(hs184);
                                                k1043.hash(hs185);
                                                k1043.path(&p153);
                                                k1043.hash(hs127);
                                                let s232 = match rt.look(&k1043) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc237 = zp::Acc::new();
                                                for (h235, t236) in zp::groups(&t228) {
                                                rt.tick();
                                                let mut k239 = rt.key(0x12bd8396374d38c5);
                                                k239.byte(h235);
                                                k239.space(rt, &t236);
                                                k239.path(&p234);
                                                k239.path(&p211);
                                                k239.hash(hs181);
                                                k239.hash(hs182);
                                                k239.hash(hs183);
                                                k239.hash(hs184);
                                                k239.hash(hs185);
                                                k239.path(&p153);
                                                k239.hash(hs127);
                                                let r238 = match rt.look(&k239) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp241 = [h235];
                                                let p242 = zp::cat_path(&p234, &hp241);
                                                let p243 = zp::cat_path(&p211, &p242);
                                                let mut k1041 = rt.key(0xa5160baef3e68cec);
                                                let hs1042 = rt.token(&t236);
                                                k1041.hash(hs1042);
                                                k1041.path(&p243);
                                                k1041.hash(hs181);
                                                k1041.hash(hs182);
                                                k1041.hash(hs183);
                                                k1041.hash(hs184);
                                                k1041.hash(hs185);
                                                k1041.path(&p153);
                                                k1041.hash(hs127);
                                                let s240 = match rt.look(&k1041) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc246 = zp::Acc::new();
                                                for (h244, t245) in zp::groups(&t236) {
                                                rt.tick();
                                                let mut k248 = rt.key(0x5ae9f4510c197313);
                                                k248.byte(h244);
                                                k248.space(rt, &t245);
                                                k248.path(&p243);
                                                k248.hash(hs181);
                                                k248.hash(hs182);
                                                k248.hash(hs183);
                                                k248.hash(hs184);
                                                k248.hash(hs185);
                                                k248.path(&p153);
                                                k248.hash(hs127);
                                                let r247 = match rt.look(&k248) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp250 = [h244];
                                                let mut k1039 = rt.key(0xb4c213aee1b3c926);
                                                let hs1040 = rt.token(&t245);
                                                k1039.hash(hs1040);
                                                k1039.path(&hp250);
                                                k1039.path(&p243);
                                                k1039.hash(hs181);
                                                k1039.hash(hs182);
                                                k1039.hash(hs183);
                                                k1039.hash(hs184);
                                                k1039.hash(hs185);
                                                k1039.path(&p153);
                                                k1039.hash(hs127);
                                                let s249 = match rt.look(&k1039) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc253 = zp::Acc::new();
                                                for (h251, t252) in zp::groups(&t245) {
                                                rt.tick();
                                                let mut k255 = rt.key(0x4b3dec511e4c36d9);
                                                k255.byte(h251);
                                                k255.space(rt, &t252);
                                                k255.path(&hp250);
                                                k255.path(&p243);
                                                k255.hash(hs181);
                                                k255.hash(hs182);
                                                k255.hash(hs183);
                                                k255.hash(hs184);
                                                k255.hash(hs185);
                                                k255.path(&p153);
                                                k255.hash(hs127);
                                                let r254 = match rt.look(&k255) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp257 = [h251];
                                                let p258 = zp::cat_path(&hp250, &hp257);
                                                let mut k1037 = rt.key(0x5c3abcf4f71b1a4d);
                                                let hs1038 = rt.token(&t252);
                                                k1037.hash(hs1038);
                                                k1037.path(&p258);
                                                k1037.path(&p243);
                                                k1037.hash(hs181);
                                                k1037.hash(hs182);
                                                k1037.hash(hs183);
                                                k1037.hash(hs184);
                                                k1037.hash(hs185);
                                                k1037.path(&p153);
                                                k1037.hash(hs127);
                                                let s256 = match rt.look(&k1037) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc261 = zp::Acc::new();
                                                for (h259, t260) in zp::groups(&t252) {
                                                rt.tick();
                                                let mut k263 = rt.key(0xa3c5430b08e4e5b2);
                                                k263.byte(h259);
                                                k263.space(rt, &t260);
                                                k263.path(&p258);
                                                k263.path(&p243);
                                                k263.hash(hs181);
                                                k263.hash(hs182);
                                                k263.hash(hs183);
                                                k263.hash(hs184);
                                                k263.hash(hs185);
                                                k263.path(&p153);
                                                k263.hash(hs127);
                                                let r262 = match rt.look(&k263) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp265 = [h259];
                                                let p266 = zp::cat_path(&p258, &hp265);
                                                let mut k1035 = rt.key(0x68ba14892fde8f92);
                                                let hs1036 = rt.token(&t260);
                                                k1035.hash(hs1036);
                                                k1035.path(&p266);
                                                k1035.path(&p243);
                                                k1035.hash(hs181);
                                                k1035.hash(hs182);
                                                k1035.hash(hs183);
                                                k1035.hash(hs184);
                                                k1035.hash(hs185);
                                                k1035.path(&p153);
                                                k1035.hash(hs127);
                                                let s264 = match rt.look(&k1035) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc269 = zp::Acc::new();
                                                for (h267, t268) in zp::groups(&t260) {
                                                rt.tick();
                                                let mut k271 = rt.key(0x9745eb76d021706d);
                                                k271.byte(h267);
                                                k271.space(rt, &t268);
                                                k271.path(&p266);
                                                k271.path(&p243);
                                                k271.hash(hs181);
                                                k271.hash(hs182);
                                                k271.hash(hs183);
                                                k271.hash(hs184);
                                                k271.hash(hs185);
                                                k271.path(&p153);
                                                k271.hash(hs127);
                                                let r270 = match rt.look(&k271) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp275 = [h267];
                                                let p276 = zp::cat_path(&p266, &hp275);
                                                let p277 = zp::cat_path(&p243, &p276);
                                                let s278 = zp::single(&p277);
                                                let mut k416 = rt.key(0xa535dab9cdb24d27);
                                                let hs417 = rt.token(&s278);
                                                k416.hash(hs417);
                                                let s274 = match rt.look(&k416) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc281 = zp::Acc::new();
                                                for (h279, t280) in zp::groups(&s278) {
                                                rt.tick();
                                                let mut k283 = rt.key(0x5aca2546324db2d8);
                                                k283.byte(h279);
                                                k283.space(rt, &t280);
                                                let r282 = match rt.look(&k283) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp285 = [h279];
                                                let mut k414 = rt.key(0x1896bb5d38b54a0a);
                                                let hs415 = rt.token(&t280);
                                                k414.hash(hs415);
                                                k414.path(&hp285);
                                                let s284 = match rt.look(&k414) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc288 = zp::Acc::new();
                                                for (h286, t287) in zp::groups(&t280) {
                                                rt.tick();
                                                let mut k290 = rt.key(0xe76944a2c74ab5f5);
                                                k290.byte(h286);
                                                k290.space(rt, &t287);
                                                k290.path(&hp285);
                                                let r289 = match rt.look(&k290) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp292 = [h286];
                                                let p293 = zp::cat_path(&hp285, &hp292);
                                                let mut k412 = rt.key(0x435d1d3c09e5badb);
                                                let hs413 = rt.token(&t287);
                                                k412.hash(hs413);
                                                k412.path(&p293);
                                                let s291 = match rt.look(&k412) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc296 = zp::Acc::new();
                                                for (h294, t295) in zp::groups(&t287) {
                                                rt.tick();
                                                let mut k298 = rt.key(0xbca2e2c3f61a4524);
                                                k298.byte(h294);
                                                k298.space(rt, &t295);
                                                k298.path(&p293);
                                                let r297 = match rt.look(&k298) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp300 = [h294];
                                                let p301 = zp::cat_path(&p293, &hp300);
                                                let s411 = f303(rt, i, &t295, &p301);
                                                let v = s411;
                                                rt.keep(k298, &v);
                                                v
                                                  }
                                                };
                                                acc296.add(r297);
                                                }
                                                acc296.done()
                                                    };
                                                    rt.keep(k412, &v);
                                                    v
                                                  }
                                                };
                                                let v = s291;
                                                rt.keep(k290, &v);
                                                v
                                                  }
                                                };
                                                acc288.add(r289);
                                                }
                                                acc288.done()
                                                    };
                                                    rt.keep(k414, &v);
                                                    v
                                                  }
                                                };
                                                let v = s284;
                                                rt.keep(k283, &v);
                                                v
                                                  }
                                                };
                                                acc281.add(r282);
                                                }
                                                acc281.done()
                                                    };
                                                    rt.keep(k416, &v);
                                                    v
                                                  }
                                                };
                                                let s418 = zp::cat(&s159, &s274);
                                                let mut k557 = rt.key(0xc9d200497e6bf9b6);
                                                k557.hash(hs417);
                                                let s419 = match rt.look(&k557) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc422 = zp::Acc::new();
                                                for (h420, t421) in zp::groups(&s278) {
                                                rt.tick();
                                                let mut k424 = rt.key(0x362dffb681940649);
                                                k424.byte(h420);
                                                k424.space(rt, &t421);
                                                let r423 = match rt.look(&k424) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp426 = [h420];
                                                let mut k555 = rt.key(0x91ec8280a35bfc85);
                                                let hs556 = rt.token(&t421);
                                                k555.hash(hs556);
                                                k555.path(&hp426);
                                                let s425 = match rt.look(&k555) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc429 = zp::Acc::new();
                                                for (h427, t428) in zp::groups(&t421) {
                                                rt.tick();
                                                let mut k431 = rt.key(0x6e137d7f5ca4037a);
                                                k431.byte(h427);
                                                k431.space(rt, &t428);
                                                k431.path(&hp426);
                                                let r430 = match rt.look(&k431) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp433 = [h427];
                                                let p434 = zp::cat_path(&hp426, &hp433);
                                                let mut k553 = rt.key(0x0b7268e21ec94de2);
                                                let hs554 = rt.token(&t428);
                                                k553.hash(hs554);
                                                k553.path(&p434);
                                                let s432 = match rt.look(&k553) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc437 = zp::Acc::new();
                                                for (h435, t436) in zp::groups(&t428) {
                                                rt.tick();
                                                let mut k439 = rt.key(0xf48d971de136b21d);
                                                k439.byte(h435);
                                                k439.space(rt, &t436);
                                                k439.path(&p434);
                                                let r438 = match rt.look(&k439) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp441 = [h435];
                                                let p442 = zp::cat_path(&p434, &hp441);
                                                let s552 = f444(rt, i, &t436, &p442);
                                                let v = s552;
                                                rt.keep(k439, &v);
                                                v
                                                  }
                                                };
                                                acc437.add(r438);
                                                }
                                                acc437.done()
                                                    };
                                                    rt.keep(k553, &v);
                                                    v
                                                  }
                                                };
                                                let v = s432;
                                                rt.keep(k431, &v);
                                                v
                                                  }
                                                };
                                                acc429.add(r430);
                                                }
                                                acc429.done()
                                                    };
                                                    rt.keep(k555, &v);
                                                    v
                                                  }
                                                };
                                                let v = s425;
                                                rt.keep(k424, &v);
                                                v
                                                  }
                                                };
                                                acc422.add(r423);
                                                }
                                                acc422.done()
                                                    };
                                                    rt.keep(k557, &v);
                                                    v
                                                  }
                                                };
                                                let s558 = zp::cat(&s164, &s419);
                                                let mut k697 = rt.key(0x9ae2f320c24fdbcf);
                                                k697.hash(hs417);
                                                let s559 = match rt.look(&k697) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc562 = zp::Acc::new();
                                                for (h560, t561) in zp::groups(&s278) {
                                                rt.tick();
                                                let mut k564 = rt.key(0x651d0cdf3db02430);
                                                k564.byte(h560);
                                                k564.space(rt, &t561);
                                                let r563 = match rt.look(&k564) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp566 = [h560];
                                                let mut k695 = rt.key(0xe23deebcfcaea222);
                                                let hs696 = rt.token(&t561);
                                                k695.hash(hs696);
                                                k695.path(&hp566);
                                                let s565 = match rt.look(&k695) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc569 = zp::Acc::new();
                                                for (h567, t568) in zp::groups(&t561) {
                                                rt.tick();
                                                let mut k571 = rt.key(0x1dc2114303515ddd);
                                                k571.byte(h567);
                                                k571.space(rt, &t568);
                                                k571.path(&hp566);
                                                let r570 = match rt.look(&k571) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp573 = [h567];
                                                let p574 = zp::cat_path(&hp566, &hp573);
                                                let mut k693 = rt.key(0x4d762c0535d3d8e3);
                                                let hs694 = rt.token(&t568);
                                                k693.hash(hs694);
                                                k693.path(&p574);
                                                let s572 = match rt.look(&k693) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc577 = zp::Acc::new();
                                                for (h575, t576) in zp::groups(&t568) {
                                                rt.tick();
                                                let mut k579 = rt.key(0xb289d3faca2c271c);
                                                k579.byte(h575);
                                                k579.space(rt, &t576);
                                                k579.path(&p574);
                                                let r578 = match rt.look(&k579) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp581 = [h575];
                                                let p582 = zp::cat_path(&p574, &hp581);
                                                let s692 = f584(rt, i, &t576, &p582);
                                                let v = s692;
                                                rt.keep(k579, &v);
                                                v
                                                  }
                                                };
                                                acc577.add(r578);
                                                }
                                                acc577.done()
                                                    };
                                                    rt.keep(k693, &v);
                                                    v
                                                  }
                                                };
                                                let v = s572;
                                                rt.keep(k571, &v);
                                                v
                                                  }
                                                };
                                                acc569.add(r570);
                                                }
                                                acc569.done()
                                                    };
                                                    rt.keep(k695, &v);
                                                    v
                                                  }
                                                };
                                                let v = s565;
                                                rt.keep(k564, &v);
                                                v
                                                  }
                                                };
                                                acc562.add(r563);
                                                }
                                                acc562.done()
                                                    };
                                                    rt.keep(k697, &v);
                                                    v
                                                  }
                                                };
                                                let s698 = zp::cat(&s169, &s559);
                                                let mut k837 = rt.key(0x5d256ed308c1631a);
                                                k837.hash(hs417);
                                                let s699 = match rt.look(&k837) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc702 = zp::Acc::new();
                                                for (h700, t701) in zp::groups(&s278) {
                                                rt.tick();
                                                let mut k704 = rt.key(0xa2da912cf73e9ce5);
                                                k704.byte(h700);
                                                k704.space(rt, &t701);
                                                let r703 = match rt.look(&k704) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp706 = [h700];
                                                let mut k835 = rt.key(0x23c0e3d4588eecf1);
                                                let hs836 = rt.token(&t701);
                                                k835.hash(hs836);
                                                k835.path(&hp706);
                                                let s705 = match rt.look(&k835) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc709 = zp::Acc::new();
                                                for (h707, t708) in zp::groups(&t701) {
                                                rt.tick();
                                                let mut k711 = rt.key(0xdc3f1c2ba771130e);
                                                k711.byte(h707);
                                                k711.space(rt, &t708);
                                                k711.path(&hp706);
                                                let r710 = match rt.look(&k711) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp713 = [h707];
                                                let p714 = zp::cat_path(&hp706, &hp713);
                                                let mut k833 = rt.key(0x80ab78034f6c0916);
                                                let hs834 = rt.token(&t708);
                                                k833.hash(hs834);
                                                k833.path(&p714);
                                                let s712 = match rt.look(&k833) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc717 = zp::Acc::new();
                                                for (h715, t716) in zp::groups(&t708) {
                                                rt.tick();
                                                let mut k719 = rt.key(0x7f5487fcb093f6e9);
                                                k719.byte(h715);
                                                k719.space(rt, &t716);
                                                k719.path(&p714);
                                                let r718 = match rt.look(&k719) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp721 = [h715];
                                                let p722 = zp::cat_path(&p714, &hp721);
                                                let s832 = f724(rt, i, &t716, &p722);
                                                let v = s832;
                                                rt.keep(k719, &v);
                                                v
                                                  }
                                                };
                                                acc717.add(r718);
                                                }
                                                acc717.done()
                                                    };
                                                    rt.keep(k833, &v);
                                                    v
                                                  }
                                                };
                                                let v = s712;
                                                rt.keep(k711, &v);
                                                v
                                                  }
                                                };
                                                acc709.add(r710);
                                                }
                                                acc709.done()
                                                    };
                                                    rt.keep(k835, &v);
                                                    v
                                                  }
                                                };
                                                let v = s705;
                                                rt.keep(k704, &v);
                                                v
                                                  }
                                                };
                                                acc702.add(r703);
                                                }
                                                acc702.done()
                                                    };
                                                    rt.keep(k837, &v);
                                                    v
                                                  }
                                                };
                                                let s838 = zp::cat(&s174, &s699);
                                                let s839 = zp::union_all(&[&s418, &s558, &s698, &s838]);
                                                let mut k922 = rt.key(0xacd59001e97e3367);
                                                let hs923 = rt.token(&s839);
                                                k922.hash(hs923);
                                                k922.hash(hs185);
                                                let s273 = match rt.look(&k922) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc842 = zp::Acc::new();
                                                for (h840, t841) in zp::groups(&s839) {
                                                rt.tick();
                                                let mut k844 = rt.key(0x532a6ffe1681cc98);
                                                k844.byte(h840);
                                                k844.space(rt, &t841);
                                                k844.hash(hs185);
                                                let r843 = match rt.look(&k844) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp846 = [h840];
                                                let mut k920 = rt.key(0x39bd42b39688737f);
                                                let hs921 = rt.token(&t841);
                                                k920.hash(hs921);
                                                k920.path(&hp846);
                                                k920.hash(hs185);
                                                let s845 = match rt.look(&k920) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc849 = zp::Acc::new();
                                                for (h847, t848) in zp::groups(&t841) {
                                                rt.tick();
                                                let mut k851 = rt.key(0xc642bd4c69778c80);
                                                k851.byte(h847);
                                                k851.space(rt, &t848);
                                                k851.path(&hp846);
                                                k851.hash(hs185);
                                                let r850 = match rt.look(&k851) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp853 = [h847];
                                                let p854 = zp::cat_path(&hp846, &hp853);
                                                let mut k918 = rt.key(0x5ceafe753d73dafe);
                                                let hs919 = rt.token(&t848);
                                                k918.hash(hs919);
                                                k918.path(&p854);
                                                k918.hash(hs185);
                                                let s852 = match rt.look(&k918) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc857 = zp::Acc::new();
                                                for (h855, t856) in zp::groups(&t848) {
                                                rt.tick();
                                                let mut k859 = rt.key(0xa315018ac28c2501);
                                                k859.byte(h855);
                                                k859.space(rt, &t856);
                                                k859.path(&p854);
                                                k859.hash(hs185);
                                                let r858 = match rt.look(&k859) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp861 = [h855];
                                                let p862 = zp::cat_path(&p854, &hp861);
                                                let s917 = f865(rt, i, &t856, &p862, &s175);
                                                let v = s917;
                                                rt.keep(k859, &v);
                                                v
                                                  }
                                                };
                                                acc857.add(r858);
                                                }
                                                acc857.done()
                                                    };
                                                    rt.keep(k918, &v);
                                                    v
                                                  }
                                                };
                                                let v = s852;
                                                rt.keep(k851, &v);
                                                v
                                                  }
                                                };
                                                acc849.add(r850);
                                                }
                                                acc849.done()
                                                    };
                                                    rt.keep(k920, &v);
                                                    v
                                                  }
                                                };
                                                let v = s845;
                                                rt.keep(k844, &v);
                                                v
                                                  }
                                                };
                                                acc842.add(r843);
                                                }
                                                acc842.done()
                                                    };
                                                    rt.keep(k922, &v);
                                                    v
                                                  }
                                                };
                                                let mut k1033 = rt.key(0x973c12444d52a5ac);
                                                let hs1034 = rt.token(&s273);
                                                k1033.hash(hs1034);
                                                k1033.path(&p153);
                                                k1033.hash(hs127);
                                                let s272 = match rt.look(&k1033) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc926 = zp::Acc::new();
                                                for (h924, t925) in zp::groups(&s273) {
                                                rt.tick();
                                                let mut k928 = rt.key(0x68c3edbbb2ad5a53);
                                                k928.byte(h924);
                                                k928.space(rt, &t925);
                                                k928.path(&p153);
                                                k928.hash(hs127);
                                                let r927 = match rt.look(&k928) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp930 = [h924];
                                                let mut k1031 = rt.key(0x28cbc5773c9094c0);
                                                let hs1032 = rt.token(&t925);
                                                k1031.hash(hs1032);
                                                k1031.path(&hp930);
                                                k1031.path(&p153);
                                                k1031.hash(hs127);
                                                let s929 = match rt.look(&k1031) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc933 = zp::Acc::new();
                                                for (h931, t932) in zp::groups(&t925) {
                                                rt.tick();
                                                let mut k935 = rt.key(0xd7343a88c36f6b3f);
                                                k935.byte(h931);
                                                k935.space(rt, &t932);
                                                k935.path(&hp930);
                                                k935.path(&p153);
                                                k935.hash(hs127);
                                                let r934 = match rt.look(&k935) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp937 = [h931];
                                                let p938 = zp::cat_path(&hp930, &hp937);
                                                let mut k1029 = rt.key(0x16d66755cc2d9c16);
                                                let hs1030 = rt.token(&t932);
                                                k1029.hash(hs1030);
                                                k1029.path(&p938);
                                                k1029.path(&p153);
                                                k1029.hash(hs127);
                                                let s936 = match rt.look(&k1029) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc941 = zp::Acc::new();
                                                for (h939, t940) in zp::groups(&t932) {
                                                rt.tick();
                                                let mut k943 = rt.key(0xe92998aa33d263e9);
                                                k943.byte(h939);
                                                k943.space(rt, &t940);
                                                k943.path(&p938);
                                                k943.path(&p153);
                                                k943.hash(hs127);
                                                let r942 = match rt.look(&k943) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp945 = [h939];
                                                let p946 = zp::cat_path(&p938, &hp945);
                                                let s1028 = f950(rt, i, &t940, &p946, &p153, &s5);
                                                let v = s1028;
                                                rt.keep(k943, &v);
                                                v
                                                  }
                                                };
                                                acc941.add(r942);
                                                }
                                                acc941.done()
                                                    };
                                                    rt.keep(k1029, &v);
                                                    v
                                                  }
                                                };
                                                let v = s936;
                                                rt.keep(k935, &v);
                                                v
                                                  }
                                                };
                                                acc933.add(r934);
                                                }
                                                acc933.done()
                                                    };
                                                    rt.keep(k1031, &v);
                                                    v
                                                  }
                                                };
                                                let v = s929;
                                                rt.keep(k928, &v);
                                                v
                                                  }
                                                };
                                                acc926.add(r927);
                                                }
                                                acc926.done()
                                                    };
                                                    rt.keep(k1033, &v);
                                                    v
                                                  }
                                                };
                                                let v = s272;
                                                rt.keep(k271, &v);
                                                v
                                                  }
                                                };
                                                acc269.add(r270);
                                                }
                                                acc269.done()
                                                    };
                                                    rt.keep(k1035, &v);
                                                    v
                                                  }
                                                };
                                                let v = s264;
                                                rt.keep(k263, &v);
                                                v
                                                  }
                                                };
                                                acc261.add(r262);
                                                }
                                                acc261.done()
                                                    };
                                                    rt.keep(k1037, &v);
                                                    v
                                                  }
                                                };
                                                let v = s256;
                                                rt.keep(k255, &v);
                                                v
                                                  }
                                                };
                                                acc253.add(r254);
                                                }
                                                acc253.done()
                                                    };
                                                    rt.keep(k1039, &v);
                                                    v
                                                  }
                                                };
                                                let v = s249;
                                                rt.keep(k248, &v);
                                                v
                                                  }
                                                };
                                                acc246.add(r247);
                                                }
                                                acc246.done()
                                                    };
                                                    rt.keep(k1041, &v);
                                                    v
                                                  }
                                                };
                                                let v = s240;
                                                rt.keep(k239, &v);
                                                v
                                                  }
                                                };
                                                acc237.add(r238);
                                                }
                                                acc237.done()
                                                    };
                                                    rt.keep(k1043, &v);
                                                    v
                                                  }
                                                };
                                                let v = s232;
                                                rt.keep(k231, &v);
                                                v
                                                  }
                                                };
                                                acc229.add(r230);
                                                }
                                                acc229.done()
                                                    };
                                                    rt.keep(k1045, &v);
                                                    v
                                                  }
                                                };
                                                let v = s224;
                                                rt.keep(k223, &v);
                                                v
                                                  }
                                                };
                                                acc221.add(r222);
                                                }
                                                acc221.done()
                                                    };
                                                    rt.keep(k1047, &v);
                                                    v
                                                  }
                                                };
                                                let v = s217;
                                                rt.keep(k216, &v);
                                                v
                                                  }
                                                };
                                                acc214.add(r215);
                                                }
                                                acc214.done()
                                                    };
                                                    rt.keep(k1049, &v);
                                                    v
                                                  }
                                                };
                                                let v = s209;
                                                rt.keep(k208, &v);
                                                v
                                                  }
                                                };
                                                acc206.add(r207);
                                                }
                                                acc206.done()
                                                    };
                                                    rt.keep(k1051, &v);
                                                    v
                                                  }
                                                };
                                                let v = s201;
                                                rt.keep(k200, &v);
                                                v
                                                  }
                                                };
                                                acc198.add(r199);
                                                }
                                                acc198.done()
                                                    };
                                                    rt.keep(k1053, &v);
                                                    v
                                                  }
                                                };
                                                let v = s193;
                                                rt.keep(k192, &v);
                                                v
                                                  }
                                                };
                                                acc190.add(r191);
                                                }
                                                acc190.done()
                                                    };
                                                    rt.keep(k1055, &v);
                                                    v
                                                  }
                                                };
                                                let v = s186;
                                                rt.keep(k180, &v);
                                                v
                                                  }
                                                };
                                                acc178.add(r179);
                                                }
                                                acc178.done()
                                                    };
                                                    rt.keep(k1057, &v);
                                                    v
                                                  }
                                                };
                                                let v = s151;
                                                rt.keep(k150, &v);
                                                v
                                                  }
                                                };
                                                acc148.add(r149);
                                                }
                                                acc148.done()
                                              };
                                              rt.keep(k1059, &v);
                                              v
                                            }
                                          };
                                          let v = s143;
                                          rt.keep(k142, &v);
                                          v
                                        }
                                      };
                                      acc140.add(r141);
                                    }
                                    acc140.done()
                                  };
                                  rt.keep(k1061, &v);
                                  v
                                }
                              };
                              let v = s135;
                              rt.keep(k134, &v);
                              v
                            }
                          };
                          acc132.add(r133);
                        }
                        acc132.done()
                      };
                      rt.keep(k1063, &v);
                      v
                    }
                  };
                  let v = s128;
                  rt.keep(k126, &v);
                  v
                }
              };
              acc124.add(r125);
            }
            acc124.done()
          };
          let s1065 = zp::union(&cur2, &s4);
          s1065
        };
        if !zp::grow(&mut cur2, step3) {
          break;
        }
      }
      cur2
    };
    s1
}
// inputs: K 17, L 15, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "61d07b261d4d9faa0eeb", run: p0::run, consts: 17, lits: 15, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
