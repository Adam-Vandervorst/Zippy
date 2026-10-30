// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key bca732f76eb80973c110
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f417(rt: &mut zp::Rt, i: &zp::In, q411: &zp::Space, q414: &[u8], q415: &[u8], q416: &[u8]) -> zp::Space {
    let mut k473 = rt.key(0x677f24e934f175ce);
    let hs474 = rt.token(q411);
    k473.hash(hs474);
    k473.path(q414);
    k473.path(q415);
    k473.path(q416);
    let s418 = match rt.look(&k473) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc421 = zp::Acc::new();
          for (h419, t420) in zp::groups(q411) {
            rt.tick();
            let hp424 = [h419];
            let p425 = zp::cat_path(q414, &hp424);
            let mut k471 = rt.key(0xb6f8541eb567b83b);
            let hs472 = rt.token(&t420);
            k471.hash(hs472);
            k471.path(&p425);
            k471.path(q415);
            k471.path(q416);
            let s423 = match rt.look(&k471) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc428 = zp::Acc::new();
                  for (h426, t427) in zp::groups(&t420) {
                    rt.tick();
                    let hp431 = [h426];
                    let p432 = zp::cat_path(&p425, &hp431);
                    let mut k469 = rt.key(0x3c20d133c66bf8dc);
                    let hs470 = rt.token(&t427);
                    k469.hash(hs470);
                    k469.path(&p432);
                    k469.path(q415);
                    k469.path(q416);
                    let s430 = match rt.look(&k469) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc435 = zp::Acc::new();
                          for (h433, t434) in zp::groups(&t427) {
                            rt.tick();
                            let hp438 = [h433];
                            let p439 = zp::cat_path(&p432, &hp438);
                            let mut k467 = rt.key(0x8862cc3e7ffd8d8d);
                            let hs468 = rt.token(&t434);
                            k467.hash(hs468);
                            k467.path(&p439);
                            k467.path(q415);
                            k467.path(q416);
                            let s437 = match rt.look(&k467) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc442 = zp::Acc::new();
                                  for (h440, t441) in zp::groups(&t434) {
                                    rt.tick();
                                    let hp445 = [h440];
                                    let p446 = zp::cat_path(&p439, &hp445);
                                    let mut k465 = rt.key(0x7535fd1c2f8eb64a);
                                    let hs466 = rt.token(&t441);
                                    k465.hash(hs466);
                                    k465.path(&p446);
                                    k465.path(q415);
                                    k465.path(q416);
                                    let s444 = match rt.look(&k465) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc449 = zp::Acc::new();
                                          for (h447, t448) in zp::groups(&t441) {
                                            rt.tick();
                                            let hp452 = [h447];
                                            let p453 = zp::cat_path(&p446, &hp452);
                                            let mut k463 = rt.key(0xae4db078958c013f);
                                            let hs464 = rt.token(&t448);
                                            k463.hash(hs464);
                                            k463.path(&p453);
                                            k463.path(q415);
                                            k463.path(q416);
                                            let s451 = match rt.look(&k463) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc456 = zp::Acc::new();
                                                for (h454, t455) in zp::groups(&t448) {
                                                rt.tick();
                                                let hp458 = [h454];
                                                let p459 = zp::cat_path(&p453, &hp458);
                                                let p460 = zp::cat_path(q415, &p459);
                                                let p461 = zp::cat_path(&p460, q416);
                                                let s462 = zp::single(&p461);
                                                acc456.add(s462);
                                                }
                                                acc456.done()
                                                };
                                                rt.keep(k463, &v);
                                                v
                                              }
                                            };
                                            acc449.add(s451);
                                          }
                                          acc449.done()
                                        };
                                        rt.keep(k465, &v);
                                        v
                                      }
                                    };
                                    acc442.add(s444);
                                  }
                                  acc442.done()
                                };
                                rt.keep(k467, &v);
                                v
                              }
                            };
                            acc435.add(s437);
                          }
                          acc435.done()
                        };
                        rt.keep(k469, &v);
                        v
                      }
                    };
                    acc428.add(s430);
                  }
                  acc428.done()
                };
                rt.keep(k471, &v);
                v
              }
            };
            acc421.add(s423);
          }
          acc421.done()
        };
        rt.keep(k473, &v);
        v
      }
    };
    s418
}

fn f280(rt: &mut zp::Rt, i: &zp::In, q275: &zp::Space, q278: &[u8], q279: &[u8]) -> zp::Space {
    let mut k512 = rt.key(0x3a7568e36c12a17c);
    let hs513 = rt.token(q275);
    k512.hash(hs513);
    k512.path(q278);
    k512.path(q279);
    let s281 = match rt.look(&k512) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc284 = zp::Acc::new();
          for (h282, t283) in zp::groups(q275) {
            rt.tick();
            let hp287 = [h282];
            let p288 = zp::cat_path(q278, &hp287);
            let mut k510 = rt.key(0xaa58875f0bef1f32);
            let hs511 = rt.token(&t283);
            k510.hash(hs511);
            k510.path(&p288);
            k510.path(q279);
            let s286 = match rt.look(&k510) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc291 = zp::Acc::new();
                  for (h289, t290) in zp::groups(&t283) {
                    rt.tick();
                    let hp294 = [h289];
                    let mut k508 = rt.key(0x2e932d2dfa737495);
                    let hs509 = rt.token(&t290);
                    k508.hash(hs509);
                    k508.path(&hp294);
                    k508.path(&p288);
                    k508.path(q279);
                    let s293 = match rt.look(&k508) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc297 = zp::Acc::new();
                          for (h295, t296) in zp::groups(&t290) {
                            rt.tick();
                            let hp300 = [h295];
                            let p301 = zp::cat_path(&hp294, &hp300);
                            let mut k506 = rt.key(0x10d8cb408bd97cdd);
                            let hs507 = rt.token(&t296);
                            k506.hash(hs507);
                            k506.path(&p301);
                            k506.path(&p288);
                            k506.path(q279);
                            let s299 = match rt.look(&k506) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc304 = zp::Acc::new();
                                  for (h302, t303) in zp::groups(&t296) {
                                    rt.tick();
                                    let hp307 = [h302];
                                    let p308 = zp::cat_path(&p301, &hp307);
                                    let mut k504 = rt.key(0x74f444a90bdc1b7f);
                                    let hs505 = rt.token(&t303);
                                    k504.hash(hs505);
                                    k504.path(&p308);
                                    k504.path(&p288);
                                    k504.path(q279);
                                    let s306 = match rt.look(&k504) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc311 = zp::Acc::new();
                                          for (h309, t310) in zp::groups(&t303) {
                                            rt.tick();
                                            let hp314 = [h309];
                                            let p315 = zp::cat_path(&p308, &hp314);
                                            let mut k502 = rt.key(0xa270bbe6a79d07c4);
                                            let hs503 = rt.token(&t310);
                                            k502.hash(hs503);
                                            k502.path(&p315);
                                            k502.path(&p288);
                                            k502.path(q279);
                                            let s313 = match rt.look(&k502) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc318 = zp::Acc::new();
                                                for (h316, t317) in zp::groups(&t310) {
                                                rt.tick();
                                                let hp321 = [h316];
                                                let p322 = zp::cat_path(&p315, &hp321);
                                                let mut k500 = rt.key(0x438e7d966d3f18a1);
                                                let hs501 = rt.token(&t317);
                                                k500.hash(hs501);
                                                k500.path(&p322);
                                                k500.path(&p288);
                                                k500.path(q279);
                                                let s320 = match rt.look(&k500) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc325 = zp::Acc::new();
                                                for (h323, t324) in zp::groups(&t317) {
                                                rt.tick();
                                                let hp328 = [h323];
                                                let p329 = zp::cat_path(&p322, &hp328);
                                                let mut k498 = rt.key(0x866d8560198b55a2);
                                                let hs499 = rt.token(&t324);
                                                k498.hash(hs499);
                                                k498.path(&p329);
                                                k498.path(&p288);
                                                k498.path(q279);
                                                let s327 = match rt.look(&k498) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc332 = zp::Acc::new();
                                                for (h330, t331) in zp::groups(&t324) {
                                                rt.tick();
                                                let hp335 = [h330];
                                                let p336 = zp::cat_path(&p329, &hp335);
                                                let mut k496 = rt.key(0x24fee92696bd98a3);
                                                let hs497 = rt.token(&t331);
                                                k496.hash(hs497);
                                                k496.path(&p336);
                                                k496.path(&p288);
                                                k496.path(q279);
                                                let s334 = match rt.look(&k496) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc339 = zp::Acc::new();
                                                for (h337, t338) in zp::groups(&t331) {
                                                rt.tick();
                                                let hp342 = [h337];
                                                let p343 = zp::cat_path(&p336, &hp342);
                                                let p344 = zp::cat_path(&p288, &p343);
                                                let mut k494 = rt.key(0x1e8209fb86085d58);
                                                let hs495 = rt.token(&t338);
                                                k494.hash(hs495);
                                                k494.path(&p344);
                                                k494.path(q279);
                                                let s341 = match rt.look(&k494) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc347 = zp::Acc::new();
                                                for (h345, t346) in zp::groups(&t338) {
                                                rt.tick();
                                                let hp350 = [h345];
                                                let mut k492 = rt.key(0x5af0bda7e9749fec);
                                                let hs493 = rt.token(&t346);
                                                k492.hash(hs493);
                                                k492.path(&hp350);
                                                k492.path(&p344);
                                                k492.path(q279);
                                                let s349 = match rt.look(&k492) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc353 = zp::Acc::new();
                                                for (h351, t352) in zp::groups(&t346) {
                                                rt.tick();
                                                let hp356 = [h351];
                                                let p357 = zp::cat_path(&hp350, &hp356);
                                                let mut k490 = rt.key(0x8645c5feeb9b264d);
                                                let hs491 = rt.token(&t352);
                                                k490.hash(hs491);
                                                k490.path(&p357);
                                                k490.path(&p344);
                                                k490.path(q279);
                                                let s355 = match rt.look(&k490) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc360 = zp::Acc::new();
                                                for (h358, t359) in zp::groups(&t352) {
                                                rt.tick();
                                                let hp363 = [h358];
                                                let p364 = zp::cat_path(&p357, &hp363);
                                                let mut k488 = rt.key(0x2eee0ca4614a7920);
                                                let hs489 = rt.token(&t359);
                                                k488.hash(hs489);
                                                k488.path(&p364);
                                                k488.path(&p344);
                                                k488.path(q279);
                                                let s362 = match rt.look(&k488) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc367 = zp::Acc::new();
                                                for (h365, t366) in zp::groups(&t359) {
                                                rt.tick();
                                                let hp370 = [h365];
                                                let p371 = zp::cat_path(&p364, &hp370);
                                                let mut k486 = rt.key(0x977bd7df655e4fd3);
                                                let hs487 = rt.token(&t366);
                                                k486.hash(hs487);
                                                k486.path(&p371);
                                                k486.path(&p344);
                                                k486.path(q279);
                                                let s369 = match rt.look(&k486) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc374 = zp::Acc::new();
                                                for (h372, t373) in zp::groups(&t366) {
                                                rt.tick();
                                                let hp377 = [h372];
                                                let p378 = zp::cat_path(&p371, &hp377);
                                                let mut k484 = rt.key(0x3b29c4d0bc34535a);
                                                let hs485 = rt.token(&t373);
                                                k484.hash(hs485);
                                                k484.path(&p378);
                                                k484.path(&p344);
                                                k484.path(q279);
                                                let s376 = match rt.look(&k484) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc381 = zp::Acc::new();
                                                for (h379, t380) in zp::groups(&t373) {
                                                rt.tick();
                                                let hp384 = [h379];
                                                let p385 = zp::cat_path(&p378, &hp384);
                                                let mut k482 = rt.key(0x1cac6fe9aa2ca879);
                                                let hs483 = rt.token(&t380);
                                                k482.hash(hs483);
                                                k482.path(&p385);
                                                k482.path(&p344);
                                                k482.path(q279);
                                                let s383 = match rt.look(&k482) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc388 = zp::Acc::new();
                                                for (h386, t387) in zp::groups(&t380) {
                                                rt.tick();
                                                let hp391 = [h386];
                                                let p392 = zp::cat_path(&p385, &hp391);
                                                let mut k480 = rt.key(0x8310a5e669abc634);
                                                let hs481 = rt.token(&t387);
                                                k480.hash(hs481);
                                                k480.path(&p392);
                                                k480.path(&p344);
                                                k480.path(q279);
                                                let s390 = match rt.look(&k480) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc395 = zp::Acc::new();
                                                for (h393, t394) in zp::groups(&t387) {
                                                rt.tick();
                                                let hp398 = [h393];
                                                let p399 = zp::cat_path(&p392, &hp398);
                                                let p400 = zp::cat_path(&p344, &p399);
                                                let mut k478 = rt.key(0xd8a981d753844add);
                                                let hs479 = rt.token(&t394);
                                                k478.hash(hs479);
                                                k478.path(&p400);
                                                k478.path(q279);
                                                let s397 = match rt.look(&k478) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc403 = zp::Acc::new();
                                                for (h401, t402) in zp::groups(&t394) {
                                                rt.tick();
                                                let hp406 = [h401];
                                                let mut k476 = rt.key(0xb92c300693cf8c6f);
                                                let hs477 = rt.token(&t402);
                                                k476.hash(hs477);
                                                k476.path(&hp406);
                                                k476.path(&p400);
                                                k476.path(q279);
                                                let s405 = match rt.look(&k476) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc409 = zp::Acc::new();
                                                for (h407, t408) in zp::groups(&t402) {
                                                rt.tick();
                                                let hp412 = [h407];
                                                let p413 = zp::cat_path(&hp406, &hp412);
                                                let s475 = f417(rt, i, &t408, &p413, &p400, q279);
                                                acc409.add(s475);
                                                }
                                                acc409.done()
                                                    };
                                                    rt.keep(k476, &v);
                                                    v
                                                  }
                                                };
                                                acc403.add(s405);
                                                }
                                                acc403.done()
                                                    };
                                                    rt.keep(k478, &v);
                                                    v
                                                  }
                                                };
                                                acc395.add(s397);
                                                }
                                                acc395.done()
                                                    };
                                                    rt.keep(k480, &v);
                                                    v
                                                  }
                                                };
                                                acc388.add(s390);
                                                }
                                                acc388.done()
                                                    };
                                                    rt.keep(k482, &v);
                                                    v
                                                  }
                                                };
                                                acc381.add(s383);
                                                }
                                                acc381.done()
                                                    };
                                                    rt.keep(k484, &v);
                                                    v
                                                  }
                                                };
                                                acc374.add(s376);
                                                }
                                                acc374.done()
                                                    };
                                                    rt.keep(k486, &v);
                                                    v
                                                  }
                                                };
                                                acc367.add(s369);
                                                }
                                                acc367.done()
                                                    };
                                                    rt.keep(k488, &v);
                                                    v
                                                  }
                                                };
                                                acc360.add(s362);
                                                }
                                                acc360.done()
                                                    };
                                                    rt.keep(k490, &v);
                                                    v
                                                  }
                                                };
                                                acc353.add(s355);
                                                }
                                                acc353.done()
                                                    };
                                                    rt.keep(k492, &v);
                                                    v
                                                  }
                                                };
                                                acc347.add(s349);
                                                }
                                                acc347.done()
                                                    };
                                                    rt.keep(k494, &v);
                                                    v
                                                  }
                                                };
                                                acc339.add(s341);
                                                }
                                                acc339.done()
                                                    };
                                                    rt.keep(k496, &v);
                                                    v
                                                  }
                                                };
                                                acc332.add(s334);
                                                }
                                                acc332.done()
                                                    };
                                                    rt.keep(k498, &v);
                                                    v
                                                  }
                                                };
                                                acc325.add(s327);
                                                }
                                                acc325.done()
                                                    };
                                                    rt.keep(k500, &v);
                                                    v
                                                  }
                                                };
                                                acc318.add(s320);
                                                }
                                                acc318.done()
                                                };
                                                rt.keep(k502, &v);
                                                v
                                              }
                                            };
                                            acc311.add(s313);
                                          }
                                          acc311.done()
                                        };
                                        rt.keep(k504, &v);
                                        v
                                      }
                                    };
                                    acc304.add(s306);
                                  }
                                  acc304.done()
                                };
                                rt.keep(k506, &v);
                                v
                              }
                            };
                            acc297.add(s299);
                          }
                          acc297.done()
                        };
                        rt.keep(k508, &v);
                        v
                      }
                    };
                    acc291.add(s293);
                  }
                  acc291.done()
                };
                rt.keep(k510, &v);
                v
              }
            };
            acc284.add(s286);
          }
          acc284.done()
        };
        rt.keep(k512, &v);
        v
      }
    };
    s281
}

fn f143(rt: &mut zp::Rt, i: &zp::In, q138: &zp::Space, q141: &[u8], q142: &[u8]) -> zp::Space {
    let mut k551 = rt.key(0x4dae43cfec9942e8);
    let hs552 = rt.token(q138);
    k551.hash(hs552);
    k551.path(q141);
    k551.path(q142);
    let s144 = match rt.look(&k551) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc147 = zp::Acc::new();
          for (h145, t146) in zp::groups(q138) {
            rt.tick();
            let hp150 = [h145];
            let p151 = zp::cat_path(q141, &hp150);
            let mut k549 = rt.key(0x91876977fa0fdfba);
            let hs550 = rt.token(&t146);
            k549.hash(hs550);
            k549.path(&p151);
            k549.path(q142);
            let s149 = match rt.look(&k549) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc154 = zp::Acc::new();
                  for (h152, t153) in zp::groups(&t146) {
                    rt.tick();
                    let hp157 = [h152];
                    let p158 = zp::cat_path(&p151, &hp157);
                    let mut k547 = rt.key(0x0f91822783b49b8e);
                    let hs548 = rt.token(&t153);
                    k547.hash(hs548);
                    k547.path(&p158);
                    k547.path(q142);
                    let s156 = match rt.look(&k547) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc161 = zp::Acc::new();
                          for (h159, t160) in zp::groups(&t153) {
                            rt.tick();
                            let hp164 = [h159];
                            let p165 = zp::cat_path(&p158, &hp164);
                            let mut k545 = rt.key(0xe21af961e2c4ce64);
                            let hs546 = rt.token(&t160);
                            k545.hash(hs546);
                            k545.path(&p165);
                            k545.path(q142);
                            let s163 = match rt.look(&k545) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc168 = zp::Acc::new();
                                  for (h166, t167) in zp::groups(&t160) {
                                    rt.tick();
                                    let hp171 = [h166];
                                    let p172 = zp::cat_path(&p165, &hp171);
                                    let p173 = zp::cat_path(q142, &p172);
                                    let mut k543 = rt.key(0xc9d711854ba0ff76);
                                    let hs544 = rt.token(&t167);
                                    k543.hash(hs544);
                                    k543.path(&p173);
                                    let s170 = match rt.look(&k543) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc176 = zp::Acc::new();
                                          for (h174, t175) in zp::groups(&t167) {
                                            rt.tick();
                                            let hp179 = [h174];
                                            let mut k541 = rt.key(0x4469f3a1218c9f23);
                                            let hs542 = rt.token(&t175);
                                            k541.hash(hs542);
                                            k541.path(&hp179);
                                            k541.path(&p173);
                                            let s178 = match rt.look(&k541) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc182 = zp::Acc::new();
                                                for (h180, t181) in zp::groups(&t175) {
                                                rt.tick();
                                                let hp185 = [h180];
                                                let p186 = zp::cat_path(&hp179, &hp185);
                                                let mut k539 = rt.key(0xff83264b19ef0127);
                                                let hs540 = rt.token(&t181);
                                                k539.hash(hs540);
                                                k539.path(&p186);
                                                k539.path(&p173);
                                                let s184 = match rt.look(&k539) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc189 = zp::Acc::new();
                                                for (h187, t188) in zp::groups(&t181) {
                                                rt.tick();
                                                let hp192 = [h187];
                                                let p193 = zp::cat_path(&p186, &hp192);
                                                let mut k537 = rt.key(0xb96cc2b88caafcf3);
                                                let hs538 = rt.token(&t188);
                                                k537.hash(hs538);
                                                k537.path(&p193);
                                                k537.path(&p173);
                                                let s191 = match rt.look(&k537) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc196 = zp::Acc::new();
                                                for (h194, t195) in zp::groups(&t188) {
                                                rt.tick();
                                                let hp199 = [h194];
                                                let p200 = zp::cat_path(&p193, &hp199);
                                                let mut k535 = rt.key(0xf379a22e7aff8925);
                                                let hs536 = rt.token(&t195);
                                                k535.hash(hs536);
                                                k535.path(&p200);
                                                k535.path(&p173);
                                                let s198 = match rt.look(&k535) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc203 = zp::Acc::new();
                                                for (h201, t202) in zp::groups(&t195) {
                                                rt.tick();
                                                let hp206 = [h201];
                                                let p207 = zp::cat_path(&p200, &hp206);
                                                let mut k533 = rt.key(0x620754d48a035765);
                                                let hs534 = rt.token(&t202);
                                                k533.hash(hs534);
                                                k533.path(&p207);
                                                k533.path(&p173);
                                                let s205 = match rt.look(&k533) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc210 = zp::Acc::new();
                                                for (h208, t209) in zp::groups(&t202) {
                                                rt.tick();
                                                let hp213 = [h208];
                                                let p214 = zp::cat_path(&p207, &hp213);
                                                let mut k531 = rt.key(0x9a49545f7860f6e3);
                                                let hs532 = rt.token(&t209);
                                                k531.hash(hs532);
                                                k531.path(&p214);
                                                k531.path(&p173);
                                                let s212 = match rt.look(&k531) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc217 = zp::Acc::new();
                                                for (h215, t216) in zp::groups(&t209) {
                                                rt.tick();
                                                let hp220 = [h215];
                                                let p221 = zp::cat_path(&p214, &hp220);
                                                let mut k529 = rt.key(0x3fe7fb46016a8c65);
                                                let hs530 = rt.token(&t216);
                                                k529.hash(hs530);
                                                k529.path(&p221);
                                                k529.path(&p173);
                                                let s219 = match rt.look(&k529) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc224 = zp::Acc::new();
                                                for (h222, t223) in zp::groups(&t216) {
                                                rt.tick();
                                                let hp227 = [h222];
                                                let p228 = zp::cat_path(&p221, &hp227);
                                                let p229 = zp::cat_path(&p173, &p228);
                                                let mut k527 = rt.key(0x71d81ef8491dfee6);
                                                let hs528 = rt.token(&t223);
                                                k527.hash(hs528);
                                                k527.path(&p229);
                                                let s226 = match rt.look(&k527) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc232 = zp::Acc::new();
                                                for (h230, t231) in zp::groups(&t223) {
                                                rt.tick();
                                                let hp235 = [h230];
                                                let mut k525 = rt.key(0x99e9ecb729423edd);
                                                let hs526 = rt.token(&t231);
                                                k525.hash(hs526);
                                                k525.path(&hp235);
                                                k525.path(&p229);
                                                let s234 = match rt.look(&k525) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc238 = zp::Acc::new();
                                                for (h236, t237) in zp::groups(&t231) {
                                                rt.tick();
                                                let hp241 = [h236];
                                                let p242 = zp::cat_path(&hp235, &hp241);
                                                let mut k523 = rt.key(0xa2b0878ba476522b);
                                                let hs524 = rt.token(&t237);
                                                k523.hash(hs524);
                                                k523.path(&p242);
                                                k523.path(&p229);
                                                let s240 = match rt.look(&k523) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc245 = zp::Acc::new();
                                                for (h243, t244) in zp::groups(&t237) {
                                                rt.tick();
                                                let hp248 = [h243];
                                                let p249 = zp::cat_path(&p242, &hp248);
                                                let mut k521 = rt.key(0xaf4af71f9fb8acb5);
                                                let hs522 = rt.token(&t244);
                                                k521.hash(hs522);
                                                k521.path(&p249);
                                                k521.path(&p229);
                                                let s247 = match rt.look(&k521) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc252 = zp::Acc::new();
                                                for (h250, t251) in zp::groups(&t244) {
                                                rt.tick();
                                                let hp255 = [h250];
                                                let p256 = zp::cat_path(&p249, &hp255);
                                                let mut k519 = rt.key(0x397b34bd97551d81);
                                                let hs520 = rt.token(&t251);
                                                k519.hash(hs520);
                                                k519.path(&p256);
                                                k519.path(&p229);
                                                let s254 = match rt.look(&k519) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc259 = zp::Acc::new();
                                                for (h257, t258) in zp::groups(&t251) {
                                                rt.tick();
                                                let hp262 = [h257];
                                                let p263 = zp::cat_path(&p256, &hp262);
                                                let mut k517 = rt.key(0x6781519e21a29b4d);
                                                let hs518 = rt.token(&t258);
                                                k517.hash(hs518);
                                                k517.path(&p263);
                                                k517.path(&p229);
                                                let s261 = match rt.look(&k517) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc266 = zp::Acc::new();
                                                for (h264, t265) in zp::groups(&t258) {
                                                rt.tick();
                                                let hp269 = [h264];
                                                let p270 = zp::cat_path(&p263, &hp269);
                                                let mut k515 = rt.key(0x0c166607ba345d6f);
                                                let hs516 = rt.token(&t265);
                                                k515.hash(hs516);
                                                k515.path(&p270);
                                                k515.path(&p229);
                                                let s268 = match rt.look(&k515) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc273 = zp::Acc::new();
                                                for (h271, t272) in zp::groups(&t265) {
                                                rt.tick();
                                                let hp276 = [h271];
                                                let p277 = zp::cat_path(&p270, &hp276);
                                                let s514 = f280(rt, i, &t272, &p277, &p229);
                                                acc273.add(s514);
                                                }
                                                acc273.done()
                                                    };
                                                    rt.keep(k515, &v);
                                                    v
                                                  }
                                                };
                                                acc266.add(s268);
                                                }
                                                acc266.done()
                                                    };
                                                    rt.keep(k517, &v);
                                                    v
                                                  }
                                                };
                                                acc259.add(s261);
                                                }
                                                acc259.done()
                                                    };
                                                    rt.keep(k519, &v);
                                                    v
                                                  }
                                                };
                                                acc252.add(s254);
                                                }
                                                acc252.done()
                                                    };
                                                    rt.keep(k521, &v);
                                                    v
                                                  }
                                                };
                                                acc245.add(s247);
                                                }
                                                acc245.done()
                                                    };
                                                    rt.keep(k523, &v);
                                                    v
                                                  }
                                                };
                                                acc238.add(s240);
                                                }
                                                acc238.done()
                                                    };
                                                    rt.keep(k525, &v);
                                                    v
                                                  }
                                                };
                                                acc232.add(s234);
                                                }
                                                acc232.done()
                                                    };
                                                    rt.keep(k527, &v);
                                                    v
                                                  }
                                                };
                                                acc224.add(s226);
                                                }
                                                acc224.done()
                                                    };
                                                    rt.keep(k529, &v);
                                                    v
                                                  }
                                                };
                                                acc217.add(s219);
                                                }
                                                acc217.done()
                                                    };
                                                    rt.keep(k531, &v);
                                                    v
                                                  }
                                                };
                                                acc210.add(s212);
                                                }
                                                acc210.done()
                                                    };
                                                    rt.keep(k533, &v);
                                                    v
                                                  }
                                                };
                                                acc203.add(s205);
                                                }
                                                acc203.done()
                                                    };
                                                    rt.keep(k535, &v);
                                                    v
                                                  }
                                                };
                                                acc196.add(s198);
                                                }
                                                acc196.done()
                                                    };
                                                    rt.keep(k537, &v);
                                                    v
                                                  }
                                                };
                                                acc189.add(s191);
                                                }
                                                acc189.done()
                                                    };
                                                    rt.keep(k539, &v);
                                                    v
                                                  }
                                                };
                                                acc182.add(s184);
                                                }
                                                acc182.done()
                                                };
                                                rt.keep(k541, &v);
                                                v
                                              }
                                            };
                                            acc176.add(s178);
                                          }
                                          acc176.done()
                                        };
                                        rt.keep(k543, &v);
                                        v
                                      }
                                    };
                                    acc168.add(s170);
                                  }
                                  acc168.done()
                                };
                                rt.keep(k545, &v);
                                v
                              }
                            };
                            acc161.add(s163);
                          }
                          acc161.done()
                        };
                        rt.keep(k547, &v);
                        v
                      }
                    };
                    acc154.add(s156);
                  }
                  acc154.done()
                };
                rt.keep(k549, &v);
                v
              }
            };
            acc147.add(s149);
          }
          acc147.done()
        };
        rt.keep(k551, &v);
        v
      }
    };
    s144
}

fn f733(rt: &mut zp::Rt, i: &zp::In, q728: &zp::Space, q731: &[u8], q732: &[u8]) -> zp::Space {
    let mut k842 = rt.key(0x0453f96a035a6372);
    let hs843 = rt.token(q728);
    k842.hash(hs843);
    k842.path(q731);
    k842.path(q732);
    let s734 = match rt.look(&k842) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc737 = zp::Acc::new();
          for (h735, t736) in zp::groups(q728) {
            rt.tick();
            let hp740 = [h735];
            let p741 = zp::cat_path(q731, &hp740);
            let mut k840 = rt.key(0x68fbd1af6cc8e0fc);
            let hs841 = rt.token(&t736);
            k840.hash(hs841);
            k840.path(&p741);
            k840.path(q732);
            let s739 = match rt.look(&k840) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc744 = zp::Acc::new();
                  for (h742, t743) in zp::groups(&t736) {
                    rt.tick();
                    let hp747 = [h742];
                    let p748 = zp::cat_path(&p741, &hp747);
                    let mut k838 = rt.key(0xc8ea5c624166dc78);
                    let hs839 = rt.token(&t743);
                    k838.hash(hs839);
                    k838.path(&p748);
                    k838.path(q732);
                    let s746 = match rt.look(&k838) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc751 = zp::Acc::new();
                          for (h749, t750) in zp::groups(&t743) {
                            rt.tick();
                            let hp754 = [h749];
                            let p755 = zp::cat_path(&p748, &hp754);
                            let mut k836 = rt.key(0x2f2a9aad9c045394);
                            let hs837 = rt.token(&t750);
                            k836.hash(hs837);
                            k836.path(&p755);
                            k836.path(q732);
                            let s753 = match rt.look(&k836) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc758 = zp::Acc::new();
                                  for (h756, t757) in zp::groups(&t750) {
                                    rt.tick();
                                    let hp761 = [h756];
                                    let p762 = zp::cat_path(&p755, &hp761);
                                    let p763 = zp::cat_path(q732, &p762);
                                    let mut k834 = rt.key(0x86bb657c15bb42e2);
                                    let hs835 = rt.token(&t757);
                                    k834.hash(hs835);
                                    k834.path(&p763);
                                    let s760 = match rt.look(&k834) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc766 = zp::Acc::new();
                                          for (h764, t765) in zp::groups(&t757) {
                                            rt.tick();
                                            let hp769 = [h764];
                                            let mut k832 = rt.key(0x37e50f2d8968b759);
                                            let hs833 = rt.token(&t765);
                                            k832.hash(hs833);
                                            k832.path(&hp769);
                                            k832.path(&p763);
                                            let s768 = match rt.look(&k832) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc772 = zp::Acc::new();
                                                for (h770, t771) in zp::groups(&t765) {
                                                rt.tick();
                                                let hp775 = [h770];
                                                let p776 = zp::cat_path(&hp769, &hp775);
                                                let mut k830 = rt.key(0x28f17af44bf19f85);
                                                let hs831 = rt.token(&t771);
                                                k830.hash(hs831);
                                                k830.path(&p776);
                                                k830.path(&p763);
                                                let s774 = match rt.look(&k830) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc779 = zp::Acc::new();
                                                for (h777, t778) in zp::groups(&t771) {
                                                rt.tick();
                                                let hp782 = [h777];
                                                let p783 = zp::cat_path(&p776, &hp782);
                                                let mut k828 = rt.key(0x0e8f6f5c71b70949);
                                                let hs829 = rt.token(&t778);
                                                k828.hash(hs829);
                                                k828.path(&p783);
                                                k828.path(&p763);
                                                let s781 = match rt.look(&k828) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc786 = zp::Acc::new();
                                                for (h784, t785) in zp::groups(&t778) {
                                                rt.tick();
                                                let hp789 = [h784];
                                                let p790 = zp::cat_path(&p783, &hp789);
                                                let mut k826 = rt.key(0xc306e2d40e4160e3);
                                                let hs827 = rt.token(&t785);
                                                k826.hash(hs827);
                                                k826.path(&p790);
                                                k826.path(&p763);
                                                let s788 = match rt.look(&k826) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc793 = zp::Acc::new();
                                                for (h791, t792) in zp::groups(&t785) {
                                                rt.tick();
                                                let hp796 = [h791];
                                                let p797 = zp::cat_path(&p790, &hp796);
                                                let mut k824 = rt.key(0xa58779da16cf17b9);
                                                let hs825 = rt.token(&t792);
                                                k824.hash(hs825);
                                                k824.path(&p797);
                                                k824.path(&p763);
                                                let s795 = match rt.look(&k824) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc800 = zp::Acc::new();
                                                for (h798, t799) in zp::groups(&t792) {
                                                rt.tick();
                                                let hp803 = [h798];
                                                let p804 = zp::cat_path(&p797, &hp803);
                                                let mut k822 = rt.key(0x1d081b8f288e6f19);
                                                let hs823 = rt.token(&t799);
                                                k822.hash(hs823);
                                                k822.path(&p804);
                                                k822.path(&p763);
                                                let s802 = match rt.look(&k822) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc807 = zp::Acc::new();
                                                for (h805, t806) in zp::groups(&t799) {
                                                rt.tick();
                                                let hp810 = [h805];
                                                let p811 = zp::cat_path(&p804, &hp810);
                                                let mut k820 = rt.key(0x2ca8354a790b0913);
                                                let hs821 = rt.token(&t806);
                                                k820.hash(hs821);
                                                k820.path(&p811);
                                                k820.path(&p763);
                                                let s809 = match rt.look(&k820) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc814 = zp::Acc::new();
                                                for (h812, t813) in zp::groups(&t806) {
                                                rt.tick();
                                                let hp816 = [h812];
                                                let p817 = zp::cat_path(&p811, &hp816);
                                                let p818 = zp::cat_path(&p763, &p817);
                                                let s819 = zp::single(&p818);
                                                acc814.add(s819);
                                                }
                                                acc814.done()
                                                    };
                                                    rt.keep(k820, &v);
                                                    v
                                                  }
                                                };
                                                acc807.add(s809);
                                                }
                                                acc807.done()
                                                    };
                                                    rt.keep(k822, &v);
                                                    v
                                                  }
                                                };
                                                acc800.add(s802);
                                                }
                                                acc800.done()
                                                    };
                                                    rt.keep(k824, &v);
                                                    v
                                                  }
                                                };
                                                acc793.add(s795);
                                                }
                                                acc793.done()
                                                    };
                                                    rt.keep(k826, &v);
                                                    v
                                                  }
                                                };
                                                acc786.add(s788);
                                                }
                                                acc786.done()
                                                    };
                                                    rt.keep(k828, &v);
                                                    v
                                                  }
                                                };
                                                acc779.add(s781);
                                                }
                                                acc779.done()
                                                    };
                                                    rt.keep(k830, &v);
                                                    v
                                                  }
                                                };
                                                acc772.add(s774);
                                                }
                                                acc772.done()
                                                };
                                                rt.keep(k832, &v);
                                                v
                                              }
                                            };
                                            acc766.add(s768);
                                          }
                                          acc766.done()
                                        };
                                        rt.keep(k834, &v);
                                        v
                                      }
                                    };
                                    acc758.add(s760);
                                  }
                                  acc758.done()
                                };
                                rt.keep(k836, &v);
                                v
                              }
                            };
                            acc751.add(s753);
                          }
                          acc751.done()
                        };
                        rt.keep(k838, &v);
                        v
                      }
                    };
                    acc744.add(s746);
                  }
                  acc744.done()
                };
                rt.keep(k840, &v);
                v
              }
            };
            acc737.add(s739);
          }
          acc737.done()
        };
        rt.keep(k842, &v);
        v
      }
    };
    s734
}

fn f1024(rt: &mut zp::Rt, i: &zp::In, q1019: &zp::Space, q1022: &[u8], q1023: &[u8]) -> zp::Space {
    let mut k1133 = rt.key(0xb618c08a53710077);
    let hs1134 = rt.token(q1019);
    k1133.hash(hs1134);
    k1133.path(q1022);
    k1133.path(q1023);
    let s1025 = match rt.look(&k1133) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1028 = zp::Acc::new();
          for (h1026, t1027) in zp::groups(q1019) {
            rt.tick();
            let hp1031 = [h1026];
            let p1032 = zp::cat_path(q1022, &hp1031);
            let mut k1131 = rt.key(0x0af32613d78ab95f);
            let hs1132 = rt.token(&t1027);
            k1131.hash(hs1132);
            k1131.path(&p1032);
            k1131.path(q1023);
            let s1030 = match rt.look(&k1131) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1035 = zp::Acc::new();
                  for (h1033, t1034) in zp::groups(&t1027) {
                    rt.tick();
                    let hp1038 = [h1033];
                    let p1039 = zp::cat_path(&p1032, &hp1038);
                    let mut k1129 = rt.key(0xcf0bf0c94ac04f95);
                    let hs1130 = rt.token(&t1034);
                    k1129.hash(hs1130);
                    k1129.path(&p1039);
                    k1129.path(q1023);
                    let s1037 = match rt.look(&k1129) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc1042 = zp::Acc::new();
                          for (h1040, t1041) in zp::groups(&t1034) {
                            rt.tick();
                            let hp1045 = [h1040];
                            let p1046 = zp::cat_path(&p1039, &hp1045);
                            let mut k1127 = rt.key(0x4d0b2be184a5975e);
                            let hs1128 = rt.token(&t1041);
                            k1127.hash(hs1128);
                            k1127.path(&p1046);
                            k1127.path(q1023);
                            let s1044 = match rt.look(&k1127) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1049 = zp::Acc::new();
                                  for (h1047, t1048) in zp::groups(&t1041) {
                                    rt.tick();
                                    let hp1052 = [h1047];
                                    let p1053 = zp::cat_path(&p1046, &hp1052);
                                    let p1054 = zp::cat_path(q1023, &p1053);
                                    let mut k1125 = rt.key(0xcdbc87283a3bb25b);
                                    let hs1126 = rt.token(&t1048);
                                    k1125.hash(hs1126);
                                    k1125.path(&p1054);
                                    let s1051 = match rt.look(&k1125) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1057 = zp::Acc::new();
                                          for (h1055, t1056) in zp::groups(&t1048) {
                                            rt.tick();
                                            let hp1060 = [h1055];
                                            let mut k1123 = rt.key(0xd60d9fcecfce95b0);
                                            let hs1124 = rt.token(&t1056);
                                            k1123.hash(hs1124);
                                            k1123.path(&hp1060);
                                            k1123.path(&p1054);
                                            let s1059 = match rt.look(&k1123) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc1063 = zp::Acc::new();
                                                for (h1061, t1062) in zp::groups(&t1056) {
                                                rt.tick();
                                                let hp1066 = [h1061];
                                                let p1067 = zp::cat_path(&hp1060, &hp1066);
                                                let mut k1121 = rt.key(0xa5adcb533823099c);
                                                let hs1122 = rt.token(&t1062);
                                                k1121.hash(hs1122);
                                                k1121.path(&p1067);
                                                k1121.path(&p1054);
                                                let s1065 = match rt.look(&k1121) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1070 = zp::Acc::new();
                                                for (h1068, t1069) in zp::groups(&t1062) {
                                                rt.tick();
                                                let hp1073 = [h1068];
                                                let p1074 = zp::cat_path(&p1067, &hp1073);
                                                let mut k1119 = rt.key(0xa3962e50fbbcf34e);
                                                let hs1120 = rt.token(&t1069);
                                                k1119.hash(hs1120);
                                                k1119.path(&p1074);
                                                k1119.path(&p1054);
                                                let s1072 = match rt.look(&k1119) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1077 = zp::Acc::new();
                                                for (h1075, t1076) in zp::groups(&t1069) {
                                                rt.tick();
                                                let hp1080 = [h1075];
                                                let p1081 = zp::cat_path(&p1074, &hp1080);
                                                let mut k1117 = rt.key(0x9dfe41fef37d4c79);
                                                let hs1118 = rt.token(&t1076);
                                                k1117.hash(hs1118);
                                                k1117.path(&p1081);
                                                k1117.path(&p1054);
                                                let s1079 = match rt.look(&k1117) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1084 = zp::Acc::new();
                                                for (h1082, t1083) in zp::groups(&t1076) {
                                                rt.tick();
                                                let hp1087 = [h1082];
                                                let p1088 = zp::cat_path(&p1081, &hp1087);
                                                let mut k1115 = rt.key(0x504f8bbca2cc65d4);
                                                let hs1116 = rt.token(&t1083);
                                                k1115.hash(hs1116);
                                                k1115.path(&p1088);
                                                k1115.path(&p1054);
                                                let s1086 = match rt.look(&k1115) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1091 = zp::Acc::new();
                                                for (h1089, t1090) in zp::groups(&t1083) {
                                                rt.tick();
                                                let hp1094 = [h1089];
                                                let p1095 = zp::cat_path(&p1088, &hp1094);
                                                let mut k1113 = rt.key(0xc7275d629e33a433);
                                                let hs1114 = rt.token(&t1090);
                                                k1113.hash(hs1114);
                                                k1113.path(&p1095);
                                                k1113.path(&p1054);
                                                let s1093 = match rt.look(&k1113) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1098 = zp::Acc::new();
                                                for (h1096, t1097) in zp::groups(&t1090) {
                                                rt.tick();
                                                let hp1101 = [h1096];
                                                let p1102 = zp::cat_path(&p1095, &hp1101);
                                                let mut k1111 = rt.key(0x15960fd072398e7a);
                                                let hs1112 = rt.token(&t1097);
                                                k1111.hash(hs1112);
                                                k1111.path(&p1102);
                                                k1111.path(&p1054);
                                                let s1100 = match rt.look(&k1111) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1105 = zp::Acc::new();
                                                for (h1103, t1104) in zp::groups(&t1097) {
                                                rt.tick();
                                                let hp1107 = [h1103];
                                                let p1108 = zp::cat_path(&p1102, &hp1107);
                                                let p1109 = zp::cat_path(&p1054, &p1108);
                                                let s1110 = zp::single(&p1109);
                                                acc1105.add(s1110);
                                                }
                                                acc1105.done()
                                                    };
                                                    rt.keep(k1111, &v);
                                                    v
                                                  }
                                                };
                                                acc1098.add(s1100);
                                                }
                                                acc1098.done()
                                                    };
                                                    rt.keep(k1113, &v);
                                                    v
                                                  }
                                                };
                                                acc1091.add(s1093);
                                                }
                                                acc1091.done()
                                                    };
                                                    rt.keep(k1115, &v);
                                                    v
                                                  }
                                                };
                                                acc1084.add(s1086);
                                                }
                                                acc1084.done()
                                                    };
                                                    rt.keep(k1117, &v);
                                                    v
                                                  }
                                                };
                                                acc1077.add(s1079);
                                                }
                                                acc1077.done()
                                                    };
                                                    rt.keep(k1119, &v);
                                                    v
                                                  }
                                                };
                                                acc1070.add(s1072);
                                                }
                                                acc1070.done()
                                                    };
                                                    rt.keep(k1121, &v);
                                                    v
                                                  }
                                                };
                                                acc1063.add(s1065);
                                                }
                                                acc1063.done()
                                                };
                                                rt.keep(k1123, &v);
                                                v
                                              }
                                            };
                                            acc1057.add(s1059);
                                          }
                                          acc1057.done()
                                        };
                                        rt.keep(k1125, &v);
                                        v
                                      }
                                    };
                                    acc1049.add(s1051);
                                  }
                                  acc1049.done()
                                };
                                rt.keep(k1127, &v);
                                v
                              }
                            };
                            acc1042.add(s1044);
                          }
                          acc1042.done()
                        };
                        rt.keep(k1129, &v);
                        v
                      }
                    };
                    acc1035.add(s1037);
                  }
                  acc1035.done()
                };
                rt.keep(k1131, &v);
                v
              }
            };
            acc1028.add(s1030);
          }
          acc1028.done()
        };
        rt.keep(k1133, &v);
        v
      }
    };
    s1025
}

fn f1346(rt: &mut zp::Rt, i: &zp::In, q1338: &zp::Space, q1341: &[u8], q1342: &[u8], q1343: &zp::Space, q1344: &zp::Space, q1345: &zp::Space) -> zp::Space {
    let hs1353 = rt.token(q1343);
    let hs1354 = rt.token(q1344);
    let hs1355 = rt.token(q1345);
    let mut k1483 = rt.key(0xedb0eb4fefefd7c1);
    let hs1484 = rt.token(q1338);
    k1483.hash(hs1484);
    k1483.path(q1341);
    k1483.path(q1342);
    k1483.hash(hs1353);
    k1483.hash(hs1354);
    k1483.hash(hs1355);
    let s1347 = match rt.look(&k1483) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc1350 = zp::Acc::new();
          for (h1348, t1349) in zp::groups(q1338) {
            rt.tick();
            let mut k1352 = rt.key(0x124f14b01010283e);
            k1352.byte(h1348);
            k1352.space(rt, &t1349);
            k1352.path(q1341);
            k1352.path(q1342);
            k1352.hash(hs1353);
            k1352.hash(hs1354);
            k1352.hash(hs1355);
            let r1351 = match rt.look(&k1352) {
              Some(v) => v,
              None => {
                let hp1357 = [h1348];
                let p1358 = zp::cat_path(q1341, &hp1357);
                let mut k1481 = rt.key(0x52006829914231d9);
                let hs1482 = rt.token(&t1349);
                k1481.hash(hs1482);
                k1481.path(&p1358);
                k1481.path(q1342);
                k1481.hash(hs1353);
                k1481.hash(hs1354);
                k1481.hash(hs1355);
                let s1356 = match rt.look(&k1481) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1361 = zp::Acc::new();
                      for (h1359, t1360) in zp::groups(&t1349) {
                        rt.tick();
                        let mut k1363 = rt.key(0xadff97d66ebdce26);
                        k1363.byte(h1359);
                        k1363.space(rt, &t1360);
                        k1363.path(&p1358);
                        k1363.path(q1342);
                        k1363.hash(hs1353);
                        k1363.hash(hs1354);
                        k1363.hash(hs1355);
                        let r1362 = match rt.look(&k1363) {
                          Some(v) => v,
                          None => {
                            let hp1365 = [h1359];
                            let p1366 = zp::cat_path(&p1358, &hp1365);
                            let mut k1479 = rt.key(0x82827db4a050009b);
                            let hs1480 = rt.token(&t1360);
                            k1479.hash(hs1480);
                            k1479.path(&p1366);
                            k1479.path(q1342);
                            k1479.hash(hs1353);
                            k1479.hash(hs1354);
                            k1479.hash(hs1355);
                            let s1364 = match rt.look(&k1479) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc1369 = zp::Acc::new();
                                  for (h1367, t1368) in zp::groups(&t1360) {
                                    rt.tick();
                                    let mut k1371 = rt.key(0x7d7d824b5fafff64);
                                    k1371.byte(h1367);
                                    k1371.space(rt, &t1368);
                                    k1371.path(&p1366);
                                    k1371.path(q1342);
                                    k1371.hash(hs1353);
                                    k1371.hash(hs1354);
                                    k1371.hash(hs1355);
                                    let r1370 = match rt.look(&k1371) {
                                      Some(v) => v,
                                      None => {
                                        let hp1373 = [h1367];
                                        let p1374 = zp::cat_path(&p1366, &hp1373);
                                        let mut k1477 = rt.key(0xa294219be7028e0f);
                                        let hs1478 = rt.token(&t1368);
                                        k1477.hash(hs1478);
                                        k1477.path(&p1374);
                                        k1477.path(q1342);
                                        k1477.hash(hs1353);
                                        k1477.hash(hs1354);
                                        k1477.hash(hs1355);
                                        let s1372 = match rt.look(&k1477) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1377 = zp::Acc::new();
                                              for (h1375, t1376) in zp::groups(&t1368) {
                                                rt.tick();
                                                let mut k1379 = rt.key(0x5d6bde6418fd71f0);
                                                k1379.byte(h1375);
                                                k1379.space(rt, &t1376);
                                                k1379.path(&p1374);
                                                k1379.path(q1342);
                                                k1379.hash(hs1353);
                                                k1379.hash(hs1354);
                                                k1379.hash(hs1355);
                                                let r1378 = match rt.look(&k1379) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1381 = [h1375];
                                                let p1382 = zp::cat_path(&p1374, &hp1381);
                                                let p1383 = zp::cat_path(q1342, &p1382);
                                                let mut k1475 = rt.key(0x1148733536e9fe2b);
                                                let hs1476 = rt.token(&t1376);
                                                k1475.hash(hs1476);
                                                k1475.path(&p1383);
                                                k1475.hash(hs1353);
                                                k1475.hash(hs1354);
                                                k1475.hash(hs1355);
                                                let s1380 = match rt.look(&k1475) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1386 = zp::Acc::new();
                                                for (h1384, t1385) in zp::groups(&t1376) {
                                                rt.tick();
                                                let mut k1388 = rt.key(0xeeb78ccac91601d4);
                                                k1388.byte(h1384);
                                                k1388.space(rt, &t1385);
                                                k1388.path(&p1383);
                                                k1388.hash(hs1353);
                                                k1388.hash(hs1354);
                                                k1388.hash(hs1355);
                                                let r1387 = match rt.look(&k1388) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1390 = [h1384];
                                                let mut k1473 = rt.key(0xbfe71a146c4b0d08);
                                                let hs1474 = rt.token(&t1385);
                                                k1473.hash(hs1474);
                                                k1473.path(&hp1390);
                                                k1473.path(&p1383);
                                                k1473.hash(hs1353);
                                                k1473.hash(hs1354);
                                                k1473.hash(hs1355);
                                                let s1389 = match rt.look(&k1473) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1393 = zp::Acc::new();
                                                for (h1391, t1392) in zp::groups(&t1385) {
                                                rt.tick();
                                                let mut k1395 = rt.key(0x4018e5eb93b4f2f7);
                                                k1395.byte(h1391);
                                                k1395.space(rt, &t1392);
                                                k1395.path(&hp1390);
                                                k1395.path(&p1383);
                                                k1395.hash(hs1353);
                                                k1395.hash(hs1354);
                                                k1395.hash(hs1355);
                                                let r1394 = match rt.look(&k1395) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1397 = [h1391];
                                                let p1398 = zp::cat_path(&hp1390, &hp1397);
                                                let mut k1471 = rt.key(0x99522498b2a6edba);
                                                let hs1472 = rt.token(&t1392);
                                                k1471.hash(hs1472);
                                                k1471.path(&p1398);
                                                k1471.path(&p1383);
                                                k1471.hash(hs1353);
                                                k1471.hash(hs1354);
                                                k1471.hash(hs1355);
                                                let s1396 = match rt.look(&k1471) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1401 = zp::Acc::new();
                                                for (h1399, t1400) in zp::groups(&t1392) {
                                                rt.tick();
                                                let mut k1403 = rt.key(0x66addb674d591245);
                                                k1403.byte(h1399);
                                                k1403.space(rt, &t1400);
                                                k1403.path(&p1398);
                                                k1403.path(&p1383);
                                                k1403.hash(hs1353);
                                                k1403.hash(hs1354);
                                                k1403.hash(hs1355);
                                                let r1402 = match rt.look(&k1403) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1405 = [h1399];
                                                let p1406 = zp::cat_path(&p1398, &hp1405);
                                                let mut k1469 = rt.key(0xbb3f2535e66b9b30);
                                                let hs1470 = rt.token(&t1400);
                                                k1469.hash(hs1470);
                                                k1469.path(&p1406);
                                                k1469.path(&p1383);
                                                k1469.hash(hs1353);
                                                k1469.hash(hs1354);
                                                k1469.hash(hs1355);
                                                let s1404 = match rt.look(&k1469) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1409 = zp::Acc::new();
                                                for (h1407, t1408) in zp::groups(&t1400) {
                                                rt.tick();
                                                let mut k1411 = rt.key(0x44c0daca199464cf);
                                                k1411.byte(h1407);
                                                k1411.space(rt, &t1408);
                                                k1411.path(&p1406);
                                                k1411.path(&p1383);
                                                k1411.hash(hs1353);
                                                k1411.hash(hs1354);
                                                k1411.hash(hs1355);
                                                let r1410 = match rt.look(&k1411) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1413 = [h1407];
                                                let p1414 = zp::cat_path(&p1406, &hp1413);
                                                let mut k1467 = rt.key(0xa1ef3019fac4a35c);
                                                let hs1468 = rt.token(&t1408);
                                                k1467.hash(hs1468);
                                                k1467.path(&p1414);
                                                k1467.path(&p1383);
                                                k1467.hash(hs1353);
                                                k1467.hash(hs1354);
                                                k1467.hash(hs1355);
                                                let s1412 = match rt.look(&k1467) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1417 = zp::Acc::new();
                                                for (h1415, t1416) in zp::groups(&t1408) {
                                                rt.tick();
                                                let mut k1419 = rt.key(0x5e10cfe6053b5ca3);
                                                k1419.byte(h1415);
                                                k1419.space(rt, &t1416);
                                                k1419.path(&p1414);
                                                k1419.path(&p1383);
                                                k1419.hash(hs1353);
                                                k1419.hash(hs1354);
                                                k1419.hash(hs1355);
                                                let r1418 = match rt.look(&k1419) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1421 = [h1415];
                                                let p1422 = zp::cat_path(&p1414, &hp1421);
                                                let mut k1465 = rt.key(0x701cf18e221cbafe);
                                                let hs1466 = rt.token(&t1416);
                                                k1465.hash(hs1466);
                                                k1465.path(&p1422);
                                                k1465.path(&p1383);
                                                k1465.hash(hs1353);
                                                k1465.hash(hs1354);
                                                k1465.hash(hs1355);
                                                let s1420 = match rt.look(&k1465) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1425 = zp::Acc::new();
                                                for (h1423, t1424) in zp::groups(&t1416) {
                                                rt.tick();
                                                let mut k1427 = rt.key(0x8fe30e71dde34501);
                                                k1427.byte(h1423);
                                                k1427.space(rt, &t1424);
                                                k1427.path(&p1422);
                                                k1427.path(&p1383);
                                                k1427.hash(hs1353);
                                                k1427.hash(hs1354);
                                                k1427.hash(hs1355);
                                                let r1426 = match rt.look(&k1427) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1429 = [h1423];
                                                let p1430 = zp::cat_path(&p1422, &hp1429);
                                                let mut k1463 = rt.key(0xdab48ef559f0a03b);
                                                let hs1464 = rt.token(&t1424);
                                                k1463.hash(hs1464);
                                                k1463.path(&p1430);
                                                k1463.path(&p1383);
                                                k1463.hash(hs1353);
                                                k1463.hash(hs1354);
                                                k1463.hash(hs1355);
                                                let s1428 = match rt.look(&k1463) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1433 = zp::Acc::new();
                                                for (h1431, t1432) in zp::groups(&t1424) {
                                                rt.tick();
                                                let mut k1435 = rt.key(0x254b710aa60f5fc4);
                                                k1435.byte(h1431);
                                                k1435.space(rt, &t1432);
                                                k1435.path(&p1430);
                                                k1435.path(&p1383);
                                                k1435.hash(hs1353);
                                                k1435.hash(hs1354);
                                                k1435.hash(hs1355);
                                                let r1434 = match rt.look(&k1435) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1437 = [h1431];
                                                let p1438 = zp::cat_path(&p1430, &hp1437);
                                                let mut k1461 = rt.key(0x70cc62b593735770);
                                                let hs1462 = rt.token(&t1432);
                                                k1461.hash(hs1462);
                                                k1461.path(&p1438);
                                                k1461.path(&p1383);
                                                k1461.hash(hs1353);
                                                k1461.hash(hs1354);
                                                k1461.hash(hs1355);
                                                let s1436 = match rt.look(&k1461) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1441 = zp::Acc::new();
                                                for (h1439, t1440) in zp::groups(&t1432) {
                                                rt.tick();
                                                let mut k1443 = rt.key(0x8f339d4a6c8ca88f);
                                                k1443.byte(h1439);
                                                k1443.space(rt, &t1440);
                                                k1443.path(&p1438);
                                                k1443.path(&p1383);
                                                k1443.hash(hs1353);
                                                k1443.hash(hs1354);
                                                k1443.hash(hs1355);
                                                let r1442 = match rt.look(&k1443) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1444 = [h1439];
                                                let p1445 = zp::cat_path(&p1438, &hp1444);
                                                let p1446 = zp::cat_path(&p1383, &p1445);
                                                let s1447 = zp::single(&p1446);
                                                let s1448 = r1(rt, i, q1343, q1344, &s1447);
                                                let s1449 = r1(rt, i, q1345, q1344, &s1447);
                                                let s1450 = zp::inter(&s1448, &s1449);
                                                let s1451 = zp::sub(&s1450, &s1447);
                                                let s1452 = zp::wrap(&s1451, &p1446);
                                                let s1453 = zp::sub(&s1448, &s1449);
                                                let s1454 = r0(rt, i, q1343, q1345, &s1453);
                                                let s1455 = zp::sub(&s1449, &s1448);
                                                let s1456 = r0(rt, i, q1343, q1345, &s1455);
                                                let s1457 = zp::sub(q1344, &s1448);
                                                let s1458 = zp::sub(&s1457, &s1449);
                                                let s1459 = r0(rt, i, q1343, q1345, &s1458);
                                                let s1460 = zp::union_all(&[&s1452, &s1454, &s1456, &s1459]);
                                                let v = s1460;
                                                rt.keep(k1443, &v);
                                                v
                                                  }
                                                };
                                                acc1441.add(r1442);
                                                }
                                                acc1441.done()
                                                    };
                                                    rt.keep(k1461, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1436;
                                                rt.keep(k1435, &v);
                                                v
                                                  }
                                                };
                                                acc1433.add(r1434);
                                                }
                                                acc1433.done()
                                                    };
                                                    rt.keep(k1463, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1428;
                                                rt.keep(k1427, &v);
                                                v
                                                  }
                                                };
                                                acc1425.add(r1426);
                                                }
                                                acc1425.done()
                                                    };
                                                    rt.keep(k1465, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1420;
                                                rt.keep(k1419, &v);
                                                v
                                                  }
                                                };
                                                acc1417.add(r1418);
                                                }
                                                acc1417.done()
                                                    };
                                                    rt.keep(k1467, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1412;
                                                rt.keep(k1411, &v);
                                                v
                                                  }
                                                };
                                                acc1409.add(r1410);
                                                }
                                                acc1409.done()
                                                    };
                                                    rt.keep(k1469, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1404;
                                                rt.keep(k1403, &v);
                                                v
                                                  }
                                                };
                                                acc1401.add(r1402);
                                                }
                                                acc1401.done()
                                                    };
                                                    rt.keep(k1471, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1396;
                                                rt.keep(k1395, &v);
                                                v
                                                  }
                                                };
                                                acc1393.add(r1394);
                                                }
                                                acc1393.done()
                                                    };
                                                    rt.keep(k1473, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1389;
                                                rt.keep(k1388, &v);
                                                v
                                                  }
                                                };
                                                acc1386.add(r1387);
                                                }
                                                acc1386.done()
                                                    };
                                                    rt.keep(k1475, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1380;
                                                rt.keep(k1379, &v);
                                                v
                                                  }
                                                };
                                                acc1377.add(r1378);
                                              }
                                              acc1377.done()
                                            };
                                            rt.keep(k1477, &v);
                                            v
                                          }
                                        };
                                        let v = s1372;
                                        rt.keep(k1371, &v);
                                        v
                                      }
                                    };
                                    acc1369.add(r1370);
                                  }
                                  acc1369.done()
                                };
                                rt.keep(k1479, &v);
                                v
                              }
                            };
                            let v = s1364;
                            rt.keep(k1363, &v);
                            v
                          }
                        };
                        acc1361.add(r1362);
                      }
                      acc1361.done()
                    };
                    rt.keep(k1481, &v);
                    v
                  }
                };
                let v = s1356;
                rt.keep(k1352, &v);
                v
              }
            };
            acc1350.add(r1351);
          }
          acc1350.done()
        };
        rt.keep(k1483, &v);
        v
      }
    };
    s1347
}

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k1176 = rt.key(1);
    k1176.space(rt, b0);
    k1176.space(rt, b1);
    k1176.space(rt, b2);
    if let Some(v) = rt.look(&k1176) {
        return v;
    }
    rt.enter();
    let s1179 = zp::range(b2, 1, 2);
    let hs1185 = rt.token(b0);
    let hs1186 = rt.token(b2);
    let hs1187 = rt.token(b1);
    let s1178 = {
      let mut acc1182 = zp::Acc::new();
      for (h1180, t1181) in zp::groups(&s1179) {
        rt.tick();
        let mut k1184 = rt.key(0x949918a73282c6f3);
        k1184.byte(h1180);
        k1184.space(rt, &t1181);
        k1184.hash(hs1185);
        k1184.hash(hs1186);
        k1184.hash(hs1187);
        let r1183 = match rt.look(&k1184) {
          Some(v) => v,
          None => {
            let hp1189 = [h1180];
            let mut k1522 = rt.key(0x8cdaf9978e79093e);
            let hs1523 = rt.token(&t1181);
            k1522.hash(hs1523);
            k1522.path(&hp1189);
            k1522.hash(hs1185);
            k1522.hash(hs1186);
            k1522.hash(hs1187);
            let s1188 = match rt.look(&k1522) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1192 = zp::Acc::new();
                  for (h1190, t1191) in zp::groups(&t1181) {
                    rt.tick();
                    let mut k1194 = rt.key(0x732506687186f6c1);
                    k1194.byte(h1190);
                    k1194.space(rt, &t1191);
                    k1194.path(&hp1189);
                    k1194.hash(hs1185);
                    k1194.hash(hs1186);
                    k1194.hash(hs1187);
                    let r1193 = match rt.look(&k1194) {
                      Some(v) => v,
                      None => {
                        let hp1196 = [h1190];
                        let p1197 = zp::cat_path(&hp1189, &hp1196);
                        let mut k1520 = rt.key(0x3805e8109749fcdd);
                        let hs1521 = rt.token(&t1191);
                        k1520.hash(hs1521);
                        k1520.path(&p1197);
                        k1520.hash(hs1185);
                        k1520.hash(hs1186);
                        k1520.hash(hs1187);
                        let s1195 = match rt.look(&k1520) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1200 = zp::Acc::new();
                              for (h1198, t1199) in zp::groups(&t1191) {
                                rt.tick();
                                let mut k1202 = rt.key(0xc7fa17ef68b60322);
                                k1202.byte(h1198);
                                k1202.space(rt, &t1199);
                                k1202.path(&p1197);
                                k1202.hash(hs1185);
                                k1202.hash(hs1186);
                                k1202.hash(hs1187);
                                let r1201 = match rt.look(&k1202) {
                                  Some(v) => v,
                                  None => {
                                    let hp1204 = [h1198];
                                    let p1205 = zp::cat_path(&p1197, &hp1204);
                                    let mut k1518 = rt.key(0x675d506b40f3840a);
                                    let hs1519 = rt.token(&t1199);
                                    k1518.hash(hs1519);
                                    k1518.path(&p1205);
                                    k1518.hash(hs1185);
                                    k1518.hash(hs1186);
                                    k1518.hash(hs1187);
                                    let s1203 = match rt.look(&k1518) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1208 = zp::Acc::new();
                                          for (h1206, t1207) in zp::groups(&t1199) {
                                            rt.tick();
                                            let mut k1210 = rt.key(0x98a2af94bf0c7bf5);
                                            k1210.byte(h1206);
                                            k1210.space(rt, &t1207);
                                            k1210.path(&p1205);
                                            k1210.hash(hs1185);
                                            k1210.hash(hs1186);
                                            k1210.hash(hs1187);
                                            let r1209 = match rt.look(&k1210) {
                                              Some(v) => v,
                                              None => {
                                                let hp1212 = [h1206];
                                                let p1213 = zp::cat_path(&p1205, &hp1212);
                                                let mut k1516 = rt.key(0x5406dc2820d3158f);
                                                let hs1517 = rt.token(&t1207);
                                                k1516.hash(hs1517);
                                                k1516.path(&p1213);
                                                k1516.hash(hs1185);
                                                k1516.hash(hs1186);
                                                k1516.hash(hs1187);
                                                let s1211 = match rt.look(&k1516) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1216 = zp::Acc::new();
                                                for (h1214, t1215) in zp::groups(&t1207) {
                                                rt.tick();
                                                let mut k1218 = rt.key(0xabf923d7df2cea70);
                                                k1218.byte(h1214);
                                                k1218.space(rt, &t1215);
                                                k1218.path(&p1213);
                                                k1218.hash(hs1185);
                                                k1218.hash(hs1186);
                                                k1218.hash(hs1187);
                                                let r1217 = match rt.look(&k1218) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1220 = [h1214];
                                                let p1221 = zp::cat_path(&p1213, &hp1220);
                                                let mut k1514 = rt.key(0x2a208a5be857fbdd);
                                                let hs1515 = rt.token(&t1215);
                                                k1514.hash(hs1515);
                                                k1514.path(&p1221);
                                                k1514.hash(hs1185);
                                                k1514.hash(hs1186);
                                                k1514.hash(hs1187);
                                                let s1219 = match rt.look(&k1514) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1224 = zp::Acc::new();
                                                for (h1222, t1223) in zp::groups(&t1215) {
                                                rt.tick();
                                                let mut k1226 = rt.key(0xd5df75a417a80422);
                                                k1226.byte(h1222);
                                                k1226.space(rt, &t1223);
                                                k1226.path(&p1221);
                                                k1226.hash(hs1185);
                                                k1226.hash(hs1186);
                                                k1226.hash(hs1187);
                                                let r1225 = match rt.look(&k1226) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1228 = [h1222];
                                                let p1229 = zp::cat_path(&p1221, &hp1228);
                                                let mut k1512 = rt.key(0x03c85ebca20515a5);
                                                let hs1513 = rt.token(&t1223);
                                                k1512.hash(hs1513);
                                                k1512.path(&p1229);
                                                k1512.hash(hs1185);
                                                k1512.hash(hs1186);
                                                k1512.hash(hs1187);
                                                let s1227 = match rt.look(&k1512) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1232 = zp::Acc::new();
                                                for (h1230, t1231) in zp::groups(&t1223) {
                                                rt.tick();
                                                let mut k1234 = rt.key(0xfc37a1435dfaea5a);
                                                k1234.byte(h1230);
                                                k1234.space(rt, &t1231);
                                                k1234.path(&p1229);
                                                k1234.hash(hs1185);
                                                k1234.hash(hs1186);
                                                k1234.hash(hs1187);
                                                let r1233 = match rt.look(&k1234) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1236 = [h1230];
                                                let p1237 = zp::cat_path(&p1229, &hp1236);
                                                let mut k1510 = rt.key(0xbdead4db36301ae5);
                                                let hs1511 = rt.token(&t1231);
                                                k1510.hash(hs1511);
                                                k1510.path(&p1237);
                                                k1510.hash(hs1185);
                                                k1510.hash(hs1186);
                                                k1510.hash(hs1187);
                                                let s1235 = match rt.look(&k1510) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1240 = zp::Acc::new();
                                                for (h1238, t1239) in zp::groups(&t1231) {
                                                rt.tick();
                                                let mut k1242 = rt.key(0x42152b24c9cfe51a);
                                                k1242.byte(h1238);
                                                k1242.space(rt, &t1239);
                                                k1242.path(&p1237);
                                                k1242.hash(hs1185);
                                                k1242.hash(hs1186);
                                                k1242.hash(hs1187);
                                                let r1241 = match rt.look(&k1242) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1244 = [h1238];
                                                let p1245 = zp::cat_path(&p1237, &hp1244);
                                                let mut k1508 = rt.key(0x01a9102b159039ec);
                                                let hs1509 = rt.token(&t1239);
                                                k1508.hash(hs1509);
                                                k1508.path(&p1245);
                                                k1508.hash(hs1185);
                                                k1508.hash(hs1186);
                                                k1508.hash(hs1187);
                                                let s1243 = match rt.look(&k1508) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1248 = zp::Acc::new();
                                                for (h1246, t1247) in zp::groups(&t1239) {
                                                rt.tick();
                                                let mut k1250 = rt.key(0xfe56efd4ea6fc613);
                                                k1250.byte(h1246);
                                                k1250.space(rt, &t1247);
                                                k1250.path(&p1245);
                                                k1250.hash(hs1185);
                                                k1250.hash(hs1186);
                                                k1250.hash(hs1187);
                                                let r1249 = match rt.look(&k1250) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1252 = [h1246];
                                                let mut k1506 = rt.key(0xe5fade3b1b60bd7a);
                                                let hs1507 = rt.token(&t1247);
                                                k1506.hash(hs1507);
                                                k1506.path(&hp1252);
                                                k1506.path(&p1245);
                                                k1506.hash(hs1185);
                                                k1506.hash(hs1186);
                                                k1506.hash(hs1187);
                                                let s1251 = match rt.look(&k1506) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1255 = zp::Acc::new();
                                                for (h1253, t1254) in zp::groups(&t1247) {
                                                rt.tick();
                                                let mut k1257 = rt.key(0x1a0521c4e49f4285);
                                                k1257.byte(h1253);
                                                k1257.space(rt, &t1254);
                                                k1257.path(&hp1252);
                                                k1257.path(&p1245);
                                                k1257.hash(hs1185);
                                                k1257.hash(hs1186);
                                                k1257.hash(hs1187);
                                                let r1256 = match rt.look(&k1257) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1259 = [h1253];
                                                let p1260 = zp::cat_path(&hp1252, &hp1259);
                                                let mut k1504 = rt.key(0xda5468c8a1826e22);
                                                let hs1505 = rt.token(&t1254);
                                                k1504.hash(hs1505);
                                                k1504.path(&p1260);
                                                k1504.path(&p1245);
                                                k1504.hash(hs1185);
                                                k1504.hash(hs1186);
                                                k1504.hash(hs1187);
                                                let s1258 = match rt.look(&k1504) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1263 = zp::Acc::new();
                                                for (h1261, t1262) in zp::groups(&t1254) {
                                                rt.tick();
                                                let mut k1265 = rt.key(0x25ab97375e7d91dd);
                                                k1265.byte(h1261);
                                                k1265.space(rt, &t1262);
                                                k1265.path(&p1260);
                                                k1265.path(&p1245);
                                                k1265.hash(hs1185);
                                                k1265.hash(hs1186);
                                                k1265.hash(hs1187);
                                                let r1264 = match rt.look(&k1265) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1267 = [h1261];
                                                let p1268 = zp::cat_path(&p1260, &hp1267);
                                                let mut k1502 = rt.key(0x5d67fc2864093c9a);
                                                let hs1503 = rt.token(&t1262);
                                                k1502.hash(hs1503);
                                                k1502.path(&p1268);
                                                k1502.path(&p1245);
                                                k1502.hash(hs1185);
                                                k1502.hash(hs1186);
                                                k1502.hash(hs1187);
                                                let s1266 = match rt.look(&k1502) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1271 = zp::Acc::new();
                                                for (h1269, t1270) in zp::groups(&t1262) {
                                                rt.tick();
                                                let mut k1273 = rt.key(0xa29803d79bf6c365);
                                                k1273.byte(h1269);
                                                k1273.space(rt, &t1270);
                                                k1273.path(&p1268);
                                                k1273.path(&p1245);
                                                k1273.hash(hs1185);
                                                k1273.hash(hs1186);
                                                k1273.hash(hs1187);
                                                let r1272 = match rt.look(&k1273) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1275 = [h1269];
                                                let p1276 = zp::cat_path(&p1268, &hp1275);
                                                let mut k1500 = rt.key(0x5d45ba9b809a26ac);
                                                let hs1501 = rt.token(&t1270);
                                                k1500.hash(hs1501);
                                                k1500.path(&p1276);
                                                k1500.path(&p1245);
                                                k1500.hash(hs1185);
                                                k1500.hash(hs1186);
                                                k1500.hash(hs1187);
                                                let s1274 = match rt.look(&k1500) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1279 = zp::Acc::new();
                                                for (h1277, t1278) in zp::groups(&t1270) {
                                                rt.tick();
                                                let mut k1281 = rt.key(0xa2ba45647f65d953);
                                                k1281.byte(h1277);
                                                k1281.space(rt, &t1278);
                                                k1281.path(&p1276);
                                                k1281.path(&p1245);
                                                k1281.hash(hs1185);
                                                k1281.hash(hs1186);
                                                k1281.hash(hs1187);
                                                let r1280 = match rt.look(&k1281) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1283 = [h1277];
                                                let p1284 = zp::cat_path(&p1276, &hp1283);
                                                let mut k1498 = rt.key(0x3e2adece0818b5ba);
                                                let hs1499 = rt.token(&t1278);
                                                k1498.hash(hs1499);
                                                k1498.path(&p1284);
                                                k1498.path(&p1245);
                                                k1498.hash(hs1185);
                                                k1498.hash(hs1186);
                                                k1498.hash(hs1187);
                                                let s1282 = match rt.look(&k1498) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1287 = zp::Acc::new();
                                                for (h1285, t1286) in zp::groups(&t1278) {
                                                rt.tick();
                                                let mut k1289 = rt.key(0xc1d52131f7e74a45);
                                                k1289.byte(h1285);
                                                k1289.space(rt, &t1286);
                                                k1289.path(&p1284);
                                                k1289.path(&p1245);
                                                k1289.hash(hs1185);
                                                k1289.hash(hs1186);
                                                k1289.hash(hs1187);
                                                let r1288 = match rt.look(&k1289) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1291 = [h1285];
                                                let p1292 = zp::cat_path(&p1284, &hp1291);
                                                let mut k1496 = rt.key(0xbb8d017cf91b593e);
                                                let hs1497 = rt.token(&t1286);
                                                k1496.hash(hs1497);
                                                k1496.path(&p1292);
                                                k1496.path(&p1245);
                                                k1496.hash(hs1185);
                                                k1496.hash(hs1186);
                                                k1496.hash(hs1187);
                                                let s1290 = match rt.look(&k1496) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1295 = zp::Acc::new();
                                                for (h1293, t1294) in zp::groups(&t1286) {
                                                rt.tick();
                                                let mut k1297 = rt.key(0x4472fe8306e4a6c1);
                                                k1297.byte(h1293);
                                                k1297.space(rt, &t1294);
                                                k1297.path(&p1292);
                                                k1297.path(&p1245);
                                                k1297.hash(hs1185);
                                                k1297.hash(hs1186);
                                                k1297.hash(hs1187);
                                                let r1296 = match rt.look(&k1297) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1299 = [h1293];
                                                let p1300 = zp::cat_path(&p1292, &hp1299);
                                                let mut k1494 = rt.key(0xf241067a438cd498);
                                                let hs1495 = rt.token(&t1294);
                                                k1494.hash(hs1495);
                                                k1494.path(&p1300);
                                                k1494.path(&p1245);
                                                k1494.hash(hs1185);
                                                k1494.hash(hs1186);
                                                k1494.hash(hs1187);
                                                let s1298 = match rt.look(&k1494) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1303 = zp::Acc::new();
                                                for (h1301, t1302) in zp::groups(&t1294) {
                                                rt.tick();
                                                let mut k1305 = rt.key(0x0dbef985bc732b67);
                                                k1305.byte(h1301);
                                                k1305.space(rt, &t1302);
                                                k1305.path(&p1300);
                                                k1305.path(&p1245);
                                                k1305.hash(hs1185);
                                                k1305.hash(hs1186);
                                                k1305.hash(hs1187);
                                                let r1304 = match rt.look(&k1305) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1307 = [h1301];
                                                let p1308 = zp::cat_path(&p1300, &hp1307);
                                                let p1309 = zp::cat_path(&p1245, &p1308);
                                                let mut k1492 = rt.key(0xfc5de1152ebad3e0);
                                                let hs1493 = rt.token(&t1302);
                                                k1492.hash(hs1493);
                                                k1492.path(&p1309);
                                                k1492.hash(hs1185);
                                                k1492.hash(hs1186);
                                                k1492.hash(hs1187);
                                                let s1306 = match rt.look(&k1492) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1312 = zp::Acc::new();
                                                for (h1310, t1311) in zp::groups(&t1302) {
                                                rt.tick();
                                                let mut k1314 = rt.key(0x03a21eead1452c1f);
                                                k1314.byte(h1310);
                                                k1314.space(rt, &t1311);
                                                k1314.path(&p1309);
                                                k1314.hash(hs1185);
                                                k1314.hash(hs1186);
                                                k1314.hash(hs1187);
                                                let r1313 = match rt.look(&k1314) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1316 = [h1310];
                                                let mut k1490 = rt.key(0xba7c0243bb260fa1);
                                                let hs1491 = rt.token(&t1311);
                                                k1490.hash(hs1491);
                                                k1490.path(&hp1316);
                                                k1490.path(&p1309);
                                                k1490.hash(hs1185);
                                                k1490.hash(hs1186);
                                                k1490.hash(hs1187);
                                                let s1315 = match rt.look(&k1490) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1319 = zp::Acc::new();
                                                for (h1317, t1318) in zp::groups(&t1311) {
                                                rt.tick();
                                                let mut k1321 = rt.key(0x4583fdbc44d9f05e);
                                                k1321.byte(h1317);
                                                k1321.space(rt, &t1318);
                                                k1321.path(&hp1316);
                                                k1321.path(&p1309);
                                                k1321.hash(hs1185);
                                                k1321.hash(hs1186);
                                                k1321.hash(hs1187);
                                                let r1320 = match rt.look(&k1321) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1323 = [h1317];
                                                let p1324 = zp::cat_path(&hp1316, &hp1323);
                                                let mut k1488 = rt.key(0x2a84126cfbb4cb27);
                                                let hs1489 = rt.token(&t1318);
                                                k1488.hash(hs1489);
                                                k1488.path(&p1324);
                                                k1488.path(&p1309);
                                                k1488.hash(hs1185);
                                                k1488.hash(hs1186);
                                                k1488.hash(hs1187);
                                                let s1322 = match rt.look(&k1488) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1327 = zp::Acc::new();
                                                for (h1325, t1326) in zp::groups(&t1318) {
                                                rt.tick();
                                                let mut k1329 = rt.key(0xd57bed93044b34d8);
                                                k1329.byte(h1325);
                                                k1329.space(rt, &t1326);
                                                k1329.path(&p1324);
                                                k1329.path(&p1309);
                                                k1329.hash(hs1185);
                                                k1329.hash(hs1186);
                                                k1329.hash(hs1187);
                                                let r1328 = match rt.look(&k1329) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1331 = [h1325];
                                                let p1332 = zp::cat_path(&p1324, &hp1331);
                                                let mut k1486 = rt.key(0xc611e7963b1d43a3);
                                                let hs1487 = rt.token(&t1326);
                                                k1486.hash(hs1487);
                                                k1486.path(&p1332);
                                                k1486.path(&p1309);
                                                k1486.hash(hs1185);
                                                k1486.hash(hs1186);
                                                k1486.hash(hs1187);
                                                let s1330 = match rt.look(&k1486) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1335 = zp::Acc::new();
                                                for (h1333, t1334) in zp::groups(&t1326) {
                                                rt.tick();
                                                let mut k1337 = rt.key(0x39ee1869c4e2bc5c);
                                                k1337.byte(h1333);
                                                k1337.space(rt, &t1334);
                                                k1337.path(&p1332);
                                                k1337.path(&p1309);
                                                k1337.hash(hs1185);
                                                k1337.hash(hs1186);
                                                k1337.hash(hs1187);
                                                let r1336 = match rt.look(&k1337) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1339 = [h1333];
                                                let p1340 = zp::cat_path(&p1332, &hp1339);
                                                let s1485 = f1346(rt, i, &t1334, &p1340, &p1309, b0, b2, b1);
                                                let v = s1485;
                                                rt.keep(k1337, &v);
                                                v
                                                  }
                                                };
                                                acc1335.add(r1336);
                                                }
                                                acc1335.done()
                                                    };
                                                    rt.keep(k1486, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1330;
                                                rt.keep(k1329, &v);
                                                v
                                                  }
                                                };
                                                acc1327.add(r1328);
                                                }
                                                acc1327.done()
                                                    };
                                                    rt.keep(k1488, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1322;
                                                rt.keep(k1321, &v);
                                                v
                                                  }
                                                };
                                                acc1319.add(r1320);
                                                }
                                                acc1319.done()
                                                    };
                                                    rt.keep(k1490, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1315;
                                                rt.keep(k1314, &v);
                                                v
                                                  }
                                                };
                                                acc1312.add(r1313);
                                                }
                                                acc1312.done()
                                                    };
                                                    rt.keep(k1492, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1306;
                                                rt.keep(k1305, &v);
                                                v
                                                  }
                                                };
                                                acc1303.add(r1304);
                                                }
                                                acc1303.done()
                                                    };
                                                    rt.keep(k1494, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1298;
                                                rt.keep(k1297, &v);
                                                v
                                                  }
                                                };
                                                acc1295.add(r1296);
                                                }
                                                acc1295.done()
                                                    };
                                                    rt.keep(k1496, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1290;
                                                rt.keep(k1289, &v);
                                                v
                                                  }
                                                };
                                                acc1287.add(r1288);
                                                }
                                                acc1287.done()
                                                    };
                                                    rt.keep(k1498, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1282;
                                                rt.keep(k1281, &v);
                                                v
                                                  }
                                                };
                                                acc1279.add(r1280);
                                                }
                                                acc1279.done()
                                                    };
                                                    rt.keep(k1500, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1274;
                                                rt.keep(k1273, &v);
                                                v
                                                  }
                                                };
                                                acc1271.add(r1272);
                                                }
                                                acc1271.done()
                                                    };
                                                    rt.keep(k1502, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1266;
                                                rt.keep(k1265, &v);
                                                v
                                                  }
                                                };
                                                acc1263.add(r1264);
                                                }
                                                acc1263.done()
                                                    };
                                                    rt.keep(k1504, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1258;
                                                rt.keep(k1257, &v);
                                                v
                                                  }
                                                };
                                                acc1255.add(r1256);
                                                }
                                                acc1255.done()
                                                    };
                                                    rt.keep(k1506, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1251;
                                                rt.keep(k1250, &v);
                                                v
                                                  }
                                                };
                                                acc1248.add(r1249);
                                                }
                                                acc1248.done()
                                                    };
                                                    rt.keep(k1508, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1243;
                                                rt.keep(k1242, &v);
                                                v
                                                  }
                                                };
                                                acc1240.add(r1241);
                                                }
                                                acc1240.done()
                                                    };
                                                    rt.keep(k1510, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1235;
                                                rt.keep(k1234, &v);
                                                v
                                                  }
                                                };
                                                acc1232.add(r1233);
                                                }
                                                acc1232.done()
                                                    };
                                                    rt.keep(k1512, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1227;
                                                rt.keep(k1226, &v);
                                                v
                                                  }
                                                };
                                                acc1224.add(r1225);
                                                }
                                                acc1224.done()
                                                    };
                                                    rt.keep(k1514, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1219;
                                                rt.keep(k1218, &v);
                                                v
                                                  }
                                                };
                                                acc1216.add(r1217);
                                                }
                                                acc1216.done()
                                                    };
                                                    rt.keep(k1516, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1211;
                                                rt.keep(k1210, &v);
                                                v
                                              }
                                            };
                                            acc1208.add(r1209);
                                          }
                                          acc1208.done()
                                        };
                                        rt.keep(k1518, &v);
                                        v
                                      }
                                    };
                                    let v = s1203;
                                    rt.keep(k1202, &v);
                                    v
                                  }
                                };
                                acc1200.add(r1201);
                              }
                              acc1200.done()
                            };
                            rt.keep(k1520, &v);
                            v
                          }
                        };
                        let v = s1195;
                        rt.keep(k1194, &v);
                        v
                      }
                    };
                    acc1192.add(r1193);
                  }
                  acc1192.done()
                };
                rt.keep(k1522, &v);
                v
              }
            };
            let v = s1188;
            rt.keep(k1184, &v);
            v
          }
        };
        acc1182.add(r1183);
      }
      acc1182.done()
    };
    let res1177 = s1178;
    rt.leave();
    rt.keep(k1176, &res1177);
    res1177
}

fn r1(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k1524 = rt.key(2);
    k1524.space(rt, b0);
    k1524.space(rt, b1);
    k1524.space(rt, b2);
    if let Some(v) = rt.look(&k1524) {
        return v;
    }
    rt.enter();
    let s1526 = {
      let mut cur1527 = b2.clone();
      loop {
        rt.tick();
        let step1528 = {
          let s1529 = zp::inter(&cur1527, b1);
          let s1530 = zp::inter(&cur1527, b1);
          let s1531 = zp::res(b0, &s1530);
          let s1532 = zp::tails_union(&s1531);
          let s1533 = zp::tails_union(&s1532);
          let s1534 = zp::tails_union(&s1533);
          let s1535 = zp::tails_union(&s1534);
          let s1536 = zp::tails_union(&s1535);
          let s1537 = zp::tails_union(&s1536);
          let s1538 = zp::tails_union(&s1537);
          let s1539 = zp::tails_union(&s1538);
          let s1540 = zp::tails_union(&s1539);
          let s1541 = zp::tails_union(&s1540);
          let s1542 = zp::tails_union(&s1541);
          let s1543 = zp::tails_union(&s1542);
          let s1544 = zp::tails_union(&s1543);
          let s1545 = zp::tails_union(&s1544);
          let s1546 = zp::tails_union(&s1545);
          let s1547 = zp::tails_union(&s1546);
          let s1548 = zp::tails_union(&s1547);
          let s1549 = zp::tails_union(&s1548);
          let s1550 = zp::tails_union(&s1549);
          let s1551 = zp::tails_union(&s1550);
          let s1552 = zp::tails_union(&s1551);
          let s1553 = zp::tails_union(&s1552);
          let s1554 = zp::tails_union(&s1553);
          let s1555 = zp::tails_union(&s1554);
          let s1556 = zp::tails_union(&s1555);
          let s1557 = zp::tails_union(&s1556);
          let s1558 = zp::tails_union(&s1557);
          let s1559 = zp::tails_union(&s1558);
          let s1560 = zp::tails_union(&s1559);
          let s1561 = zp::tails_union(&s1560);
          let s1562 = zp::tails_union(&s1561);
          let s1563 = zp::tails_union(&s1562);
          let s1564 = zp::inter(&s1563, b1);
          let s1565 = zp::union(&s1529, &s1564);
          s1565
        };
        if !zp::grow(&mut cur1527, step1528) {
          break;
        }
      }
      cur1527
    };
    let res1525 = s1526;
    rt.leave();
    rt.keep(k1524, &res1525);
    res1525
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[0]);
    let s2 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s1) {
        rt.tick();
        let hp8 = [h3];
        let mut k590 = rt.key(0x9614c534471572f4);
        let hs591 = rt.token(&t4);
        k590.hash(hs591);
        k590.path(&hp8);
        let s7 = match rt.look(&k590) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp14 = [h9];
                let p15 = zp::cat_path(&hp8, &hp14);
                let mut k588 = rt.key(0x28efbd05ff977c71);
                let hs589 = rt.token(&t10);
                k588.hash(hs589);
                k588.path(&p15);
                let s13 = match rt.look(&k588) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc18 = zp::Acc::new();
                      for (h16, t17) in zp::groups(&t10) {
                        rt.tick();
                        let hp21 = [h16];
                        let p22 = zp::cat_path(&p15, &hp21);
                        let mut k586 = rt.key(0xf8b32b5bdc0b8792);
                        let hs587 = rt.token(&t17);
                        k586.hash(hs587);
                        k586.path(&p22);
                        let s20 = match rt.look(&k586) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc25 = zp::Acc::new();
                              for (h23, t24) in zp::groups(&t17) {
                                rt.tick();
                                let hp28 = [h23];
                                let p29 = zp::cat_path(&p22, &hp28);
                                let mut k584 = rt.key(0x04631b560c2ae2ff);
                                let hs585 = rt.token(&t24);
                                k584.hash(hs585);
                                k584.path(&p29);
                                let s27 = match rt.look(&k584) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc32 = zp::Acc::new();
                                      for (h30, t31) in zp::groups(&t24) {
                                        rt.tick();
                                        let hp35 = [h30];
                                        let p36 = zp::cat_path(&p29, &hp35);
                                        let mut k582 = rt.key(0xdef54d033aa06824);
                                        let hs583 = rt.token(&t31);
                                        k582.hash(hs583);
                                        k582.path(&p36);
                                        let s34 = match rt.look(&k582) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc39 = zp::Acc::new();
                                              for (h37, t38) in zp::groups(&t31) {
                                                rt.tick();
                                                let hp42 = [h37];
                                                let p43 = zp::cat_path(&p36, &hp42);
                                                let mut k580 = rt.key(0x34386797f0736c6d);
                                                let hs581 = rt.token(&t38);
                                                k580.hash(hs581);
                                                k580.path(&p43);
                                                let s41 = match rt.look(&k580) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc46 = zp::Acc::new();
                                                for (h44, t45) in zp::groups(&t38) {
                                                rt.tick();
                                                let hp49 = [h44];
                                                let p50 = zp::cat_path(&p43, &hp49);
                                                let mut k578 = rt.key(0xbd8e713277fd1696);
                                                let hs579 = rt.token(&t45);
                                                k578.hash(hs579);
                                                k578.path(&p50);
                                                let s48 = match rt.look(&k578) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc53 = zp::Acc::new();
                                                for (h51, t52) in zp::groups(&t45) {
                                                rt.tick();
                                                let hp56 = [h51];
                                                let p57 = zp::cat_path(&p50, &hp56);
                                                let mut k576 = rt.key(0x4f921e3ac4e7ce1b);
                                                let hs577 = rt.token(&t52);
                                                k576.hash(hs577);
                                                k576.path(&p57);
                                                let s55 = match rt.look(&k576) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc60 = zp::Acc::new();
                                                for (h58, t59) in zp::groups(&t52) {
                                                rt.tick();
                                                let hp63 = [h58];
                                                let mut k574 = rt.key(0xd168b5221c8df877);
                                                let hs575 = rt.token(&t59);
                                                k574.hash(hs575);
                                                k574.path(&hp63);
                                                k574.path(&p57);
                                                let s62 = match rt.look(&k574) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc66 = zp::Acc::new();
                                                for (h64, t65) in zp::groups(&t59) {
                                                rt.tick();
                                                let hp69 = [h64];
                                                let p70 = zp::cat_path(&hp63, &hp69);
                                                let mut k572 = rt.key(0xd67f0d326b350f92);
                                                let hs573 = rt.token(&t65);
                                                k572.hash(hs573);
                                                k572.path(&p70);
                                                k572.path(&p57);
                                                let s68 = match rt.look(&k572) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc73 = zp::Acc::new();
                                                for (h71, t72) in zp::groups(&t65) {
                                                rt.tick();
                                                let hp76 = [h71];
                                                let p77 = zp::cat_path(&p70, &hp76);
                                                let mut k570 = rt.key(0x985768598a629673);
                                                let hs571 = rt.token(&t72);
                                                k570.hash(hs571);
                                                k570.path(&p77);
                                                k570.path(&p57);
                                                let s75 = match rt.look(&k570) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc80 = zp::Acc::new();
                                                for (h78, t79) in zp::groups(&t72) {
                                                rt.tick();
                                                let hp83 = [h78];
                                                let p84 = zp::cat_path(&p77, &hp83);
                                                let mut k568 = rt.key(0x83d9b18fbdea32d4);
                                                let hs569 = rt.token(&t79);
                                                k568.hash(hs569);
                                                k568.path(&p84);
                                                k568.path(&p57);
                                                let s82 = match rt.look(&k568) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc87 = zp::Acc::new();
                                                for (h85, t86) in zp::groups(&t79) {
                                                rt.tick();
                                                let hp90 = [h85];
                                                let p91 = zp::cat_path(&p84, &hp90);
                                                let mut k566 = rt.key(0x4b51f72f1b221b71);
                                                let hs567 = rt.token(&t86);
                                                k566.hash(hs567);
                                                k566.path(&p91);
                                                k566.path(&p57);
                                                let s89 = match rt.look(&k566) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc94 = zp::Acc::new();
                                                for (h92, t93) in zp::groups(&t86) {
                                                rt.tick();
                                                let hp97 = [h92];
                                                let p98 = zp::cat_path(&p91, &hp97);
                                                let mut k564 = rt.key(0xc4e5369ff56f7675);
                                                let hs565 = rt.token(&t93);
                                                k564.hash(hs565);
                                                k564.path(&p98);
                                                k564.path(&p57);
                                                let s96 = match rt.look(&k564) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc101 = zp::Acc::new();
                                                for (h99, t100) in zp::groups(&t93) {
                                                rt.tick();
                                                let hp104 = [h99];
                                                let p105 = zp::cat_path(&p98, &hp104);
                                                let mut k562 = rt.key(0xca2c1f0950ce189b);
                                                let hs563 = rt.token(&t100);
                                                k562.hash(hs563);
                                                k562.path(&p105);
                                                k562.path(&p57);
                                                let s103 = match rt.look(&k562) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc108 = zp::Acc::new();
                                                for (h106, t107) in zp::groups(&t100) {
                                                rt.tick();
                                                let hp111 = [h106];
                                                let p112 = zp::cat_path(&p105, &hp111);
                                                let p113 = zp::cat_path(&p57, &p112);
                                                let mut k560 = rt.key(0x7f078d0bf6ac32bb);
                                                let hs561 = rt.token(&t107);
                                                k560.hash(hs561);
                                                k560.path(&p113);
                                                let s110 = match rt.look(&k560) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc116 = zp::Acc::new();
                                                for (h114, t115) in zp::groups(&t107) {
                                                rt.tick();
                                                let hp119 = [h114];
                                                let mut k558 = rt.key(0x897b0b8ba94ce477);
                                                let hs559 = rt.token(&t115);
                                                k558.hash(hs559);
                                                k558.path(&hp119);
                                                k558.path(&p113);
                                                let s118 = match rt.look(&k558) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc122 = zp::Acc::new();
                                                for (h120, t121) in zp::groups(&t115) {
                                                rt.tick();
                                                let hp125 = [h120];
                                                let p126 = zp::cat_path(&hp119, &hp125);
                                                let mut k556 = rt.key(0x0317793362cee042);
                                                let hs557 = rt.token(&t121);
                                                k556.hash(hs557);
                                                k556.path(&p126);
                                                k556.path(&p113);
                                                let s124 = match rt.look(&k556) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc129 = zp::Acc::new();
                                                for (h127, t128) in zp::groups(&t121) {
                                                rt.tick();
                                                let hp132 = [h127];
                                                let p133 = zp::cat_path(&p126, &hp132);
                                                let mut k554 = rt.key(0x6a2fc4288d42ccd0);
                                                let hs555 = rt.token(&t128);
                                                k554.hash(hs555);
                                                k554.path(&p133);
                                                k554.path(&p113);
                                                let s131 = match rt.look(&k554) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc136 = zp::Acc::new();
                                                for (h134, t135) in zp::groups(&t128) {
                                                rt.tick();
                                                let hp139 = [h134];
                                                let p140 = zp::cat_path(&p133, &hp139);
                                                let s553 = f143(rt, i, &t135, &p140, &p113);
                                                acc136.add(s553);
                                                }
                                                acc136.done()
                                                    };
                                                    rt.keep(k554, &v);
                                                    v
                                                  }
                                                };
                                                acc129.add(s131);
                                                }
                                                acc129.done()
                                                    };
                                                    rt.keep(k556, &v);
                                                    v
                                                  }
                                                };
                                                acc122.add(s124);
                                                }
                                                acc122.done()
                                                    };
                                                    rt.keep(k558, &v);
                                                    v
                                                  }
                                                };
                                                acc116.add(s118);
                                                }
                                                acc116.done()
                                                    };
                                                    rt.keep(k560, &v);
                                                    v
                                                  }
                                                };
                                                acc108.add(s110);
                                                }
                                                acc108.done()
                                                    };
                                                    rt.keep(k562, &v);
                                                    v
                                                  }
                                                };
                                                acc101.add(s103);
                                                }
                                                acc101.done()
                                                    };
                                                    rt.keep(k564, &v);
                                                    v
                                                  }
                                                };
                                                acc94.add(s96);
                                                }
                                                acc94.done()
                                                    };
                                                    rt.keep(k566, &v);
                                                    v
                                                  }
                                                };
                                                acc87.add(s89);
                                                }
                                                acc87.done()
                                                    };
                                                    rt.keep(k568, &v);
                                                    v
                                                  }
                                                };
                                                acc80.add(s82);
                                                }
                                                acc80.done()
                                                    };
                                                    rt.keep(k570, &v);
                                                    v
                                                  }
                                                };
                                                acc73.add(s75);
                                                }
                                                acc73.done()
                                                    };
                                                    rt.keep(k572, &v);
                                                    v
                                                  }
                                                };
                                                acc66.add(s68);
                                                }
                                                acc66.done()
                                                    };
                                                    rt.keep(k574, &v);
                                                    v
                                                  }
                                                };
                                                acc60.add(s62);
                                                }
                                                acc60.done()
                                                    };
                                                    rt.keep(k576, &v);
                                                    v
                                                  }
                                                };
                                                acc53.add(s55);
                                                }
                                                acc53.done()
                                                    };
                                                    rt.keep(k578, &v);
                                                    v
                                                  }
                                                };
                                                acc46.add(s48);
                                                }
                                                acc46.done()
                                                    };
                                                    rt.keep(k580, &v);
                                                    v
                                                  }
                                                };
                                                acc39.add(s41);
                                              }
                                              acc39.done()
                                            };
                                            rt.keep(k582, &v);
                                            v
                                          }
                                        };
                                        acc32.add(s34);
                                      }
                                      acc32.done()
                                    };
                                    rt.keep(k584, &v);
                                    v
                                  }
                                };
                                acc25.add(s27);
                              }
                              acc25.done()
                            };
                            rt.keep(k586, &v);
                            v
                          }
                        };
                        acc18.add(s20);
                      }
                      acc18.done()
                    };
                    rt.keep(k588, &v);
                    v
                  }
                };
                acc11.add(s13);
              }
              acc11.done()
            };
            rt.keep(k590, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s592 = {
      let mut acc595 = zp::Acc::new();
      for (h593, t594) in zp::groups(&s1) {
        rt.tick();
        let hp598 = [h593];
        let mut k881 = rt.key(0x38512599afe363d5);
        let hs882 = rt.token(&t594);
        k881.hash(hs882);
        k881.path(&hp598);
        let s597 = match rt.look(&k881) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc601 = zp::Acc::new();
              for (h599, t600) in zp::groups(&t594) {
                rt.tick();
                let hp604 = [h599];
                let p605 = zp::cat_path(&hp598, &hp604);
                let mut k879 = rt.key(0x8a94a7992f0524aa);
                let hs880 = rt.token(&t600);
                k879.hash(hs880);
                k879.path(&p605);
                let s603 = match rt.look(&k879) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc608 = zp::Acc::new();
                      for (h606, t607) in zp::groups(&t600) {
                        rt.tick();
                        let hp611 = [h606];
                        let p612 = zp::cat_path(&p605, &hp611);
                        let mut k877 = rt.key(0xde22cc616197de99);
                        let hs878 = rt.token(&t607);
                        k877.hash(hs878);
                        k877.path(&p612);
                        let s610 = match rt.look(&k877) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc615 = zp::Acc::new();
                              for (h613, t614) in zp::groups(&t607) {
                                rt.tick();
                                let hp618 = [h613];
                                let p619 = zp::cat_path(&p612, &hp618);
                                let mut k875 = rt.key(0x69dcf01d36b8b910);
                                let hs876 = rt.token(&t614);
                                k875.hash(hs876);
                                k875.path(&p619);
                                let s617 = match rt.look(&k875) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc622 = zp::Acc::new();
                                      for (h620, t621) in zp::groups(&t614) {
                                        rt.tick();
                                        let hp625 = [h620];
                                        let p626 = zp::cat_path(&p619, &hp625);
                                        let mut k873 = rt.key(0x249527a48d295133);
                                        let hs874 = rt.token(&t621);
                                        k873.hash(hs874);
                                        k873.path(&p626);
                                        let s624 = match rt.look(&k873) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc629 = zp::Acc::new();
                                              for (h627, t628) in zp::groups(&t621) {
                                                rt.tick();
                                                let hp632 = [h627];
                                                let p633 = zp::cat_path(&p626, &hp632);
                                                let mut k871 = rt.key(0x91b37115b9cbaa16);
                                                let hs872 = rt.token(&t628);
                                                k871.hash(hs872);
                                                k871.path(&p633);
                                                let s631 = match rt.look(&k871) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc636 = zp::Acc::new();
                                                for (h634, t635) in zp::groups(&t628) {
                                                rt.tick();
                                                let hp639 = [h634];
                                                let p640 = zp::cat_path(&p633, &hp639);
                                                let mut k869 = rt.key(0x77495709f43192ed);
                                                let hs870 = rt.token(&t635);
                                                k869.hash(hs870);
                                                k869.path(&p640);
                                                let s638 = match rt.look(&k869) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc643 = zp::Acc::new();
                                                for (h641, t642) in zp::groups(&t635) {
                                                rt.tick();
                                                let hp646 = [h641];
                                                let p647 = zp::cat_path(&p640, &hp646);
                                                let mut k867 = rt.key(0xba8101df92ef1db7);
                                                let hs868 = rt.token(&t642);
                                                k867.hash(hs868);
                                                k867.path(&p647);
                                                let s645 = match rt.look(&k867) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc650 = zp::Acc::new();
                                                for (h648, t649) in zp::groups(&t642) {
                                                rt.tick();
                                                let hp653 = [h648];
                                                let mut k865 = rt.key(0x2071459babcbdd71);
                                                let hs866 = rt.token(&t649);
                                                k865.hash(hs866);
                                                k865.path(&hp653);
                                                k865.path(&p647);
                                                let s652 = match rt.look(&k865) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc656 = zp::Acc::new();
                                                for (h654, t655) in zp::groups(&t649) {
                                                rt.tick();
                                                let hp659 = [h654];
                                                let p660 = zp::cat_path(&hp653, &hp659);
                                                let mut k863 = rt.key(0xc1278a1ea3ae1f7a);
                                                let hs864 = rt.token(&t655);
                                                k863.hash(hs864);
                                                k863.path(&p660);
                                                k863.path(&p647);
                                                let s658 = match rt.look(&k863) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc663 = zp::Acc::new();
                                                for (h661, t662) in zp::groups(&t655) {
                                                rt.tick();
                                                let hp666 = [h661];
                                                let p667 = zp::cat_path(&p660, &hp666);
                                                let mut k861 = rt.key(0x625c3ce905e282c5);
                                                let hs862 = rt.token(&t662);
                                                k861.hash(hs862);
                                                k861.path(&p667);
                                                k861.path(&p647);
                                                let s665 = match rt.look(&k861) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc670 = zp::Acc::new();
                                                for (h668, t669) in zp::groups(&t662) {
                                                rt.tick();
                                                let hp673 = [h668];
                                                let p674 = zp::cat_path(&p667, &hp673);
                                                let mut k859 = rt.key(0xb55346b41c3b8c44);
                                                let hs860 = rt.token(&t669);
                                                k859.hash(hs860);
                                                k859.path(&p674);
                                                k859.path(&p647);
                                                let s672 = match rt.look(&k859) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc677 = zp::Acc::new();
                                                for (h675, t676) in zp::groups(&t669) {
                                                rt.tick();
                                                let hp680 = [h675];
                                                let p681 = zp::cat_path(&p674, &hp680);
                                                let mut k857 = rt.key(0x8613848b1b10fddb);
                                                let hs858 = rt.token(&t676);
                                                k857.hash(hs858);
                                                k857.path(&p681);
                                                k857.path(&p647);
                                                let s679 = match rt.look(&k857) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc684 = zp::Acc::new();
                                                for (h682, t683) in zp::groups(&t676) {
                                                rt.tick();
                                                let hp687 = [h682];
                                                let p688 = zp::cat_path(&p681, &hp687);
                                                let mut k855 = rt.key(0x8c2a3e52b1065eae);
                                                let hs856 = rt.token(&t683);
                                                k855.hash(hs856);
                                                k855.path(&p688);
                                                k855.path(&p647);
                                                let s686 = match rt.look(&k855) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc691 = zp::Acc::new();
                                                for (h689, t690) in zp::groups(&t683) {
                                                rt.tick();
                                                let hp694 = [h689];
                                                let p695 = zp::cat_path(&p688, &hp694);
                                                let mut k853 = rt.key(0xeb78cdf3ff2b0991);
                                                let hs854 = rt.token(&t690);
                                                k853.hash(hs854);
                                                k853.path(&p695);
                                                k853.path(&p647);
                                                let s693 = match rt.look(&k853) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc698 = zp::Acc::new();
                                                for (h696, t697) in zp::groups(&t690) {
                                                rt.tick();
                                                let hp701 = [h696];
                                                let p702 = zp::cat_path(&p695, &hp701);
                                                let p703 = zp::cat_path(&p647, &p702);
                                                let mut k851 = rt.key(0x006f6f599edf8539);
                                                let hs852 = rt.token(&t697);
                                                k851.hash(hs852);
                                                k851.path(&p703);
                                                let s700 = match rt.look(&k851) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc706 = zp::Acc::new();
                                                for (h704, t705) in zp::groups(&t697) {
                                                rt.tick();
                                                let hp709 = [h704];
                                                let mut k849 = rt.key(0x63c0c0b98591cb5d);
                                                let hs850 = rt.token(&t705);
                                                k849.hash(hs850);
                                                k849.path(&hp709);
                                                k849.path(&p703);
                                                let s708 = match rt.look(&k849) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc712 = zp::Acc::new();
                                                for (h710, t711) in zp::groups(&t705) {
                                                rt.tick();
                                                let hp715 = [h710];
                                                let p716 = zp::cat_path(&hp709, &hp715);
                                                let mut k847 = rt.key(0x7b49c2a3ed571bd0);
                                                let hs848 = rt.token(&t711);
                                                k847.hash(hs848);
                                                k847.path(&p716);
                                                k847.path(&p703);
                                                let s714 = match rt.look(&k847) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc719 = zp::Acc::new();
                                                for (h717, t718) in zp::groups(&t711) {
                                                rt.tick();
                                                let hp722 = [h717];
                                                let p723 = zp::cat_path(&p716, &hp722);
                                                let mut k845 = rt.key(0xdeba0b9a31d87b39);
                                                let hs846 = rt.token(&t718);
                                                k845.hash(hs846);
                                                k845.path(&p723);
                                                k845.path(&p703);
                                                let s721 = match rt.look(&k845) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc726 = zp::Acc::new();
                                                for (h724, t725) in zp::groups(&t718) {
                                                rt.tick();
                                                let hp729 = [h724];
                                                let p730 = zp::cat_path(&p723, &hp729);
                                                let s844 = f733(rt, i, &t725, &p730, &p703);
                                                acc726.add(s844);
                                                }
                                                acc726.done()
                                                    };
                                                    rt.keep(k845, &v);
                                                    v
                                                  }
                                                };
                                                acc719.add(s721);
                                                }
                                                acc719.done()
                                                    };
                                                    rt.keep(k847, &v);
                                                    v
                                                  }
                                                };
                                                acc712.add(s714);
                                                }
                                                acc712.done()
                                                    };
                                                    rt.keep(k849, &v);
                                                    v
                                                  }
                                                };
                                                acc706.add(s708);
                                                }
                                                acc706.done()
                                                    };
                                                    rt.keep(k851, &v);
                                                    v
                                                  }
                                                };
                                                acc698.add(s700);
                                                }
                                                acc698.done()
                                                    };
                                                    rt.keep(k853, &v);
                                                    v
                                                  }
                                                };
                                                acc691.add(s693);
                                                }
                                                acc691.done()
                                                    };
                                                    rt.keep(k855, &v);
                                                    v
                                                  }
                                                };
                                                acc684.add(s686);
                                                }
                                                acc684.done()
                                                    };
                                                    rt.keep(k857, &v);
                                                    v
                                                  }
                                                };
                                                acc677.add(s679);
                                                }
                                                acc677.done()
                                                    };
                                                    rt.keep(k859, &v);
                                                    v
                                                  }
                                                };
                                                acc670.add(s672);
                                                }
                                                acc670.done()
                                                    };
                                                    rt.keep(k861, &v);
                                                    v
                                                  }
                                                };
                                                acc663.add(s665);
                                                }
                                                acc663.done()
                                                    };
                                                    rt.keep(k863, &v);
                                                    v
                                                  }
                                                };
                                                acc656.add(s658);
                                                }
                                                acc656.done()
                                                    };
                                                    rt.keep(k865, &v);
                                                    v
                                                  }
                                                };
                                                acc650.add(s652);
                                                }
                                                acc650.done()
                                                    };
                                                    rt.keep(k867, &v);
                                                    v
                                                  }
                                                };
                                                acc643.add(s645);
                                                }
                                                acc643.done()
                                                    };
                                                    rt.keep(k869, &v);
                                                    v
                                                  }
                                                };
                                                acc636.add(s638);
                                                }
                                                acc636.done()
                                                    };
                                                    rt.keep(k871, &v);
                                                    v
                                                  }
                                                };
                                                acc629.add(s631);
                                              }
                                              acc629.done()
                                            };
                                            rt.keep(k873, &v);
                                            v
                                          }
                                        };
                                        acc622.add(s624);
                                      }
                                      acc622.done()
                                    };
                                    rt.keep(k875, &v);
                                    v
                                  }
                                };
                                acc615.add(s617);
                              }
                              acc615.done()
                            };
                            rt.keep(k877, &v);
                            v
                          }
                        };
                        acc608.add(s610);
                      }
                      acc608.done()
                    };
                    rt.keep(k879, &v);
                    v
                  }
                };
                acc601.add(s603);
              }
              acc601.done()
            };
            rt.keep(k881, &v);
            v
          }
        };
        acc595.add(s597);
      }
      acc595.done()
    };
    let s883 = {
      let mut acc886 = zp::Acc::new();
      for (h884, t885) in zp::groups(&s2) {
        rt.tick();
        let hp889 = [h884];
        let mut k1172 = rt.key(0xa7b429de389a5a2f);
        let hs1173 = rt.token(&t885);
        k1172.hash(hs1173);
        k1172.path(&hp889);
        let s888 = match rt.look(&k1172) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc892 = zp::Acc::new();
              for (h890, t891) in zp::groups(&t885) {
                rt.tick();
                let hp895 = [h890];
                let p896 = zp::cat_path(&hp889, &hp895);
                let mut k1170 = rt.key(0x9dd269f369438444);
                let hs1171 = rt.token(&t891);
                k1170.hash(hs1171);
                k1170.path(&p896);
                let s894 = match rt.look(&k1170) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc899 = zp::Acc::new();
                      for (h897, t898) in zp::groups(&t891) {
                        rt.tick();
                        let hp902 = [h897];
                        let p903 = zp::cat_path(&p896, &hp902);
                        let mut k1168 = rt.key(0xd5e1396f919892f2);
                        let hs1169 = rt.token(&t898);
                        k1168.hash(hs1169);
                        k1168.path(&p903);
                        let s901 = match rt.look(&k1168) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc906 = zp::Acc::new();
                              for (h904, t905) in zp::groups(&t898) {
                                rt.tick();
                                let hp909 = [h904];
                                let p910 = zp::cat_path(&p903, &hp909);
                                let mut k1166 = rt.key(0xaa4bc9136ac87af6);
                                let hs1167 = rt.token(&t905);
                                k1166.hash(hs1167);
                                k1166.path(&p910);
                                let s908 = match rt.look(&k1166) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc913 = zp::Acc::new();
                                      for (h911, t912) in zp::groups(&t905) {
                                        rt.tick();
                                        let hp916 = [h911];
                                        let p917 = zp::cat_path(&p910, &hp916);
                                        let mut k1164 = rt.key(0xd44dede8a83530b0);
                                        let hs1165 = rt.token(&t912);
                                        k1164.hash(hs1165);
                                        k1164.path(&p917);
                                        let s915 = match rt.look(&k1164) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc920 = zp::Acc::new();
                                              for (h918, t919) in zp::groups(&t912) {
                                                rt.tick();
                                                let hp923 = [h918];
                                                let p924 = zp::cat_path(&p917, &hp923);
                                                let mut k1162 = rt.key(0x7d4684f482b1e628);
                                                let hs1163 = rt.token(&t919);
                                                k1162.hash(hs1163);
                                                k1162.path(&p924);
                                                let s922 = match rt.look(&k1162) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc927 = zp::Acc::new();
                                                for (h925, t926) in zp::groups(&t919) {
                                                rt.tick();
                                                let hp930 = [h925];
                                                let p931 = zp::cat_path(&p924, &hp930);
                                                let mut k1160 = rt.key(0xa374d7f66691cf2e);
                                                let hs1161 = rt.token(&t926);
                                                k1160.hash(hs1161);
                                                k1160.path(&p931);
                                                let s929 = match rt.look(&k1160) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc934 = zp::Acc::new();
                                                for (h932, t933) in zp::groups(&t926) {
                                                rt.tick();
                                                let hp937 = [h932];
                                                let p938 = zp::cat_path(&p931, &hp937);
                                                let mut k1158 = rt.key(0xf4d8ffb0e2a8a3d0);
                                                let hs1159 = rt.token(&t933);
                                                k1158.hash(hs1159);
                                                k1158.path(&p938);
                                                let s936 = match rt.look(&k1158) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc941 = zp::Acc::new();
                                                for (h939, t940) in zp::groups(&t933) {
                                                rt.tick();
                                                let hp944 = [h939];
                                                let mut k1156 = rt.key(0x289d1d324efa2611);
                                                let hs1157 = rt.token(&t940);
                                                k1156.hash(hs1157);
                                                k1156.path(&hp944);
                                                k1156.path(&p938);
                                                let s943 = match rt.look(&k1156) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc947 = zp::Acc::new();
                                                for (h945, t946) in zp::groups(&t940) {
                                                rt.tick();
                                                let hp950 = [h945];
                                                let p951 = zp::cat_path(&hp944, &hp950);
                                                let mut k1154 = rt.key(0xf35a4bb5c8db92e9);
                                                let hs1155 = rt.token(&t946);
                                                k1154.hash(hs1155);
                                                k1154.path(&p951);
                                                k1154.path(&p938);
                                                let s949 = match rt.look(&k1154) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc954 = zp::Acc::new();
                                                for (h952, t953) in zp::groups(&t946) {
                                                rt.tick();
                                                let hp957 = [h952];
                                                let p958 = zp::cat_path(&p951, &hp957);
                                                let mut k1152 = rt.key(0x35f16d680bb3f0f1);
                                                let hs1153 = rt.token(&t953);
                                                k1152.hash(hs1153);
                                                k1152.path(&p958);
                                                k1152.path(&p938);
                                                let s956 = match rt.look(&k1152) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc961 = zp::Acc::new();
                                                for (h959, t960) in zp::groups(&t953) {
                                                rt.tick();
                                                let hp964 = [h959];
                                                let p965 = zp::cat_path(&p958, &hp964);
                                                let mut k1150 = rt.key(0xbcad9ec2e008b097);
                                                let hs1151 = rt.token(&t960);
                                                k1150.hash(hs1151);
                                                k1150.path(&p965);
                                                k1150.path(&p938);
                                                let s963 = match rt.look(&k1150) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc968 = zp::Acc::new();
                                                for (h966, t967) in zp::groups(&t960) {
                                                rt.tick();
                                                let hp971 = [h966];
                                                let p972 = zp::cat_path(&p965, &hp971);
                                                let mut k1148 = rt.key(0x04bf76a8f57d6b73);
                                                let hs1149 = rt.token(&t967);
                                                k1148.hash(hs1149);
                                                k1148.path(&p972);
                                                k1148.path(&p938);
                                                let s970 = match rt.look(&k1148) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc975 = zp::Acc::new();
                                                for (h973, t974) in zp::groups(&t967) {
                                                rt.tick();
                                                let hp978 = [h973];
                                                let p979 = zp::cat_path(&p972, &hp978);
                                                let mut k1146 = rt.key(0xa1843fbc6ce20b85);
                                                let hs1147 = rt.token(&t974);
                                                k1146.hash(hs1147);
                                                k1146.path(&p979);
                                                k1146.path(&p938);
                                                let s977 = match rt.look(&k1146) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc982 = zp::Acc::new();
                                                for (h980, t981) in zp::groups(&t974) {
                                                rt.tick();
                                                let hp985 = [h980];
                                                let p986 = zp::cat_path(&p979, &hp985);
                                                let mut k1144 = rt.key(0x8c3d24af2bf97283);
                                                let hs1145 = rt.token(&t981);
                                                k1144.hash(hs1145);
                                                k1144.path(&p986);
                                                k1144.path(&p938);
                                                let s984 = match rt.look(&k1144) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc989 = zp::Acc::new();
                                                for (h987, t988) in zp::groups(&t981) {
                                                rt.tick();
                                                let hp992 = [h987];
                                                let p993 = zp::cat_path(&p986, &hp992);
                                                let p994 = zp::cat_path(&p938, &p993);
                                                let mut k1142 = rt.key(0xf4b9538510e028c4);
                                                let hs1143 = rt.token(&t988);
                                                k1142.hash(hs1143);
                                                k1142.path(&p994);
                                                let s991 = match rt.look(&k1142) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc997 = zp::Acc::new();
                                                for (h995, t996) in zp::groups(&t988) {
                                                rt.tick();
                                                let hp1000 = [h995];
                                                let mut k1140 = rt.key(0xf83c931e673ec04f);
                                                let hs1141 = rt.token(&t996);
                                                k1140.hash(hs1141);
                                                k1140.path(&hp1000);
                                                k1140.path(&p994);
                                                let s999 = match rt.look(&k1140) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1003 = zp::Acc::new();
                                                for (h1001, t1002) in zp::groups(&t996) {
                                                rt.tick();
                                                let hp1006 = [h1001];
                                                let p1007 = zp::cat_path(&hp1000, &hp1006);
                                                let mut k1138 = rt.key(0x2265ff09b16ee371);
                                                let hs1139 = rt.token(&t1002);
                                                k1138.hash(hs1139);
                                                k1138.path(&p1007);
                                                k1138.path(&p994);
                                                let s1005 = match rt.look(&k1138) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1010 = zp::Acc::new();
                                                for (h1008, t1009) in zp::groups(&t1002) {
                                                rt.tick();
                                                let hp1013 = [h1008];
                                                let p1014 = zp::cat_path(&p1007, &hp1013);
                                                let mut k1136 = rt.key(0x7164fd0d2ed41f37);
                                                let hs1137 = rt.token(&t1009);
                                                k1136.hash(hs1137);
                                                k1136.path(&p1014);
                                                k1136.path(&p994);
                                                let s1012 = match rt.look(&k1136) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1017 = zp::Acc::new();
                                                for (h1015, t1016) in zp::groups(&t1009) {
                                                rt.tick();
                                                let hp1020 = [h1015];
                                                let p1021 = zp::cat_path(&p1014, &hp1020);
                                                let s1135 = f1024(rt, i, &t1016, &p1021, &p994);
                                                acc1017.add(s1135);
                                                }
                                                acc1017.done()
                                                    };
                                                    rt.keep(k1136, &v);
                                                    v
                                                  }
                                                };
                                                acc1010.add(s1012);
                                                }
                                                acc1010.done()
                                                    };
                                                    rt.keep(k1138, &v);
                                                    v
                                                  }
                                                };
                                                acc1003.add(s1005);
                                                }
                                                acc1003.done()
                                                    };
                                                    rt.keep(k1140, &v);
                                                    v
                                                  }
                                                };
                                                acc997.add(s999);
                                                }
                                                acc997.done()
                                                    };
                                                    rt.keep(k1142, &v);
                                                    v
                                                  }
                                                };
                                                acc989.add(s991);
                                                }
                                                acc989.done()
                                                    };
                                                    rt.keep(k1144, &v);
                                                    v
                                                  }
                                                };
                                                acc982.add(s984);
                                                }
                                                acc982.done()
                                                    };
                                                    rt.keep(k1146, &v);
                                                    v
                                                  }
                                                };
                                                acc975.add(s977);
                                                }
                                                acc975.done()
                                                    };
                                                    rt.keep(k1148, &v);
                                                    v
                                                  }
                                                };
                                                acc968.add(s970);
                                                }
                                                acc968.done()
                                                    };
                                                    rt.keep(k1150, &v);
                                                    v
                                                  }
                                                };
                                                acc961.add(s963);
                                                }
                                                acc961.done()
                                                    };
                                                    rt.keep(k1152, &v);
                                                    v
                                                  }
                                                };
                                                acc954.add(s956);
                                                }
                                                acc954.done()
                                                    };
                                                    rt.keep(k1154, &v);
                                                    v
                                                  }
                                                };
                                                acc947.add(s949);
                                                }
                                                acc947.done()
                                                    };
                                                    rt.keep(k1156, &v);
                                                    v
                                                  }
                                                };
                                                acc941.add(s943);
                                                }
                                                acc941.done()
                                                    };
                                                    rt.keep(k1158, &v);
                                                    v
                                                  }
                                                };
                                                acc934.add(s936);
                                                }
                                                acc934.done()
                                                    };
                                                    rt.keep(k1160, &v);
                                                    v
                                                  }
                                                };
                                                acc927.add(s929);
                                                }
                                                acc927.done()
                                                    };
                                                    rt.keep(k1162, &v);
                                                    v
                                                  }
                                                };
                                                acc920.add(s922);
                                              }
                                              acc920.done()
                                            };
                                            rt.keep(k1164, &v);
                                            v
                                          }
                                        };
                                        acc913.add(s915);
                                      }
                                      acc913.done()
                                    };
                                    rt.keep(k1166, &v);
                                    v
                                  }
                                };
                                acc906.add(s908);
                              }
                              acc906.done()
                            };
                            rt.keep(k1168, &v);
                            v
                          }
                        };
                        acc899.add(s901);
                      }
                      acc899.done()
                    };
                    rt.keep(k1170, &v);
                    v
                  }
                };
                acc892.add(s894);
              }
              acc892.done()
            };
            rt.keep(k1172, &v);
            v
          }
        };
        acc886.add(s888);
      }
      acc886.done()
    };
    let s1174 = zp::union(&s592, &s883);
    let s1175 = r0(rt, i, &s1, &s2, &s1174);
    s1175
}
// inputs: K 1, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "bca732f76eb80973c110", run: p0::run, consts: 1, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
