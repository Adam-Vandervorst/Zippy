// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 85282adb857068e27c98
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn f151(rt: &mut zp::Rt, q125: &zp::Space, q128: &[u8], q149: &[u8], q150: &[u8]) -> zp::Space {
    let mut s152 = zp::Space::new();
    {
      let mut wz153 = s152.write_zipper();
      {
        let mut rz154 = q125.read_zipper();
        for h155 in (rz154.child_mask()).iter() {
          rt.tick();
          rz154.descend_to_byte(h155);
          let hp161 = [h155];
          let p162 = zp::cat_path(q128, &hp161);
          for h156 in (rz154.child_mask()).iter() {
            rt.tick();
            rz154.descend_to_byte(h156);
            let hp163 = [h156];
            let p164 = zp::cat_path(&p162, &hp163);
            for h157 in (rz154.child_mask()).iter() {
              rt.tick();
              rz154.descend_to_byte(h157);
              let hp165 = [h157];
              let p166 = zp::cat_path(&p164, &hp165);
              for h158 in (rz154.child_mask()).iter() {
                rt.tick();
                rz154.descend_to_byte(h158);
                let hp167 = [h158];
                let p168 = zp::cat_path(&p166, &hp167);
                for h159 in (rz154.child_mask()).iter() {
                  rt.tick();
                  rz154.descend_to_byte(h159);
                  let hp169 = [h159];
                  let p170 = zp::cat_path(&p168, &hp169);
                  for h160 in (rz154.child_mask()).iter() {
                    rt.tick();
                    let hp171 = [h160];
                    let p172 = zp::cat_path(&p170, &hp171);
                    let p173 = zp::cat_path(q149, &p172);
                    let p174 = zp::cat_path(&p173, q150);
                    wz153.descend_to(&p174);
                    wz153.set_val(());
                    wz153.ascend((&p174).len());
                  }
                  rz154.ascend_byte();
                }
                rz154.ascend_byte();
              }
              rz154.ascend_byte();
            }
            rz154.ascend_byte();
          }
          rz154.ascend_byte();
        }
      }
    }
    s152
}

fn f101(rt: &mut zp::Rt, q73: &zp::Space, q81: &[u8], q100: &[u8]) -> zp::Space {
    let mut s102 = zp::Space::new();
    {
      let mut wz103 = s102.write_zipper();
      {
        let mut rz104 = q73.read_zipper();
        for h105 in (rz104.child_mask()).iter() {
          rt.tick();
          rz104.descend_to_byte(h105);
          let hp129 = [h105];
          let p130 = zp::cat_path(q81, &hp129);
          for h106 in (rz104.child_mask()).iter() {
            rt.tick();
            rz104.descend_to_byte(h106);
            let hp131 = [h106];
            for h107 in (rz104.child_mask()).iter() {
              rt.tick();
              rz104.descend_to_byte(h107);
              let hp132 = [h107];
              for h108 in (rz104.child_mask()).iter() {
                rt.tick();
                rz104.descend_to_byte(h108);
                let hp133 = [h108];
                for h109 in (rz104.child_mask()).iter() {
                  rt.tick();
                  rz104.descend_to_byte(h109);
                  let hp134 = [h109];
                  for h110 in (rz104.child_mask()).iter() {
                    rt.tick();
                    rz104.descend_to_byte(h110);
                    let hp135 = [h110];
                    for h111 in (rz104.child_mask()).iter() {
                      rt.tick();
                      rz104.descend_to_byte(h111);
                      let hp136 = [h111];
                      for h112 in (rz104.child_mask()).iter() {
                        rt.tick();
                        rz104.descend_to_byte(h112);
                        let hp137 = [h112];
                        for h113 in (rz104.child_mask()).iter() {
                          rt.tick();
                          rz104.descend_to_byte(h113);
                          let hp138 = [h113];
                          let p139 = zp::cat_path(&p130, &rz104.path()[1..9]);
                          for h114 in (rz104.child_mask()).iter() {
                            rt.tick();
                            rz104.descend_to_byte(h114);
                            let hp140 = [h114];
                            for h115 in (rz104.child_mask()).iter() {
                              rt.tick();
                              rz104.descend_to_byte(h115);
                              let hp141 = [h115];
                              for h116 in (rz104.child_mask()).iter() {
                                rt.tick();
                                rz104.descend_to_byte(h116);
                                let hp142 = [h116];
                                for h117 in (rz104.child_mask()).iter() {
                                  rt.tick();
                                  rz104.descend_to_byte(h117);
                                  let hp143 = [h117];
                                  for h118 in (rz104.child_mask()).iter() {
                                    rt.tick();
                                    rz104.descend_to_byte(h118);
                                    let hp144 = [h118];
                                    for h119 in (rz104.child_mask()).iter() {
                                      rt.tick();
                                      rz104.descend_to_byte(h119);
                                      let hp145 = [h119];
                                      for h120 in (rz104.child_mask()).iter() {
                                        rt.tick();
                                        rz104.descend_to_byte(h120);
                                        let hp146 = [h120];
                                        for h121 in (rz104.child_mask()).iter() {
                                          rt.tick();
                                          rz104.descend_to_byte(h121);
                                          let hp147 = [h121];
                                          let p148 = zp::cat_path(&p139, &rz104.path()[9..17]);
                                          for h122 in (rz104.child_mask()).iter() {
                                            rt.tick();
                                            rz104.descend_to_byte(h122);
                                            let hp126 = [h122];
                                            for h123 in (rz104.child_mask()).iter() {
                                              rt.tick();
                                              rz104.descend_to_byte(h123);
                                              let s124 = rz104.make_map();
                                              let hp127 = [h123];
                                              let s175 = f151(rt, &s124, &rz104.path()[17..19], &p148, q100);
                                              wz103.join_map_into(s175);
                                              rz104.ascend_byte();
                                            }
                                            rz104.ascend_byte();
                                          }
                                          rz104.ascend_byte();
                                        }
                                        rz104.ascend_byte();
                                      }
                                      rz104.ascend_byte();
                                    }
                                    rz104.ascend_byte();
                                  }
                                  rz104.ascend_byte();
                                }
                                rz104.ascend_byte();
                              }
                              rz104.ascend_byte();
                            }
                            rz104.ascend_byte();
                          }
                          rz104.ascend_byte();
                        }
                        rz104.ascend_byte();
                      }
                      rz104.ascend_byte();
                    }
                    rz104.ascend_byte();
                  }
                  rz104.ascend_byte();
                }
                rz104.ascend_byte();
              }
              rz104.ascend_byte();
            }
            rz104.ascend_byte();
          }
          rz104.ascend_byte();
        }
      }
    }
    s102
}

fn f49(rt: &mut zp::Rt, q26: &zp::Space, q31: &[u8], q48: &[u8]) -> zp::Space {
    let mut s50 = zp::Space::new();
    {
      let mut wz51 = s50.write_zipper();
      {
        let mut rz52 = q26.read_zipper();
        for h53 in (rz52.child_mask()).iter() {
          rt.tick();
          rz52.descend_to_byte(h53);
          let hp82 = [h53];
          let p83 = zp::cat_path(q31, &hp82);
          for h54 in (rz52.child_mask()).iter() {
            rt.tick();
            rz52.descend_to_byte(h54);
            let hp84 = [h54];
            let p85 = zp::cat_path(&p83, &hp84);
            for h55 in (rz52.child_mask()).iter() {
              rt.tick();
              rz52.descend_to_byte(h55);
              let hp86 = [h55];
              let p87 = zp::cat_path(&p85, &hp86);
              for h56 in (rz52.child_mask()).iter() {
                rt.tick();
                rz52.descend_to_byte(h56);
                let hp88 = [h56];
                let p89 = zp::cat_path(&p87, &hp88);
                let p90 = zp::cat_path(q48, &p89);
                for h57 in (rz52.child_mask()).iter() {
                  rt.tick();
                  rz52.descend_to_byte(h57);
                  let hp91 = [h57];
                  for h58 in (rz52.child_mask()).iter() {
                    rt.tick();
                    rz52.descend_to_byte(h58);
                    let hp92 = [h58];
                    for h59 in (rz52.child_mask()).iter() {
                      rt.tick();
                      rz52.descend_to_byte(h59);
                      let hp93 = [h59];
                      for h60 in (rz52.child_mask()).iter() {
                        rt.tick();
                        rz52.descend_to_byte(h60);
                        let hp94 = [h60];
                        for h61 in (rz52.child_mask()).iter() {
                          rt.tick();
                          rz52.descend_to_byte(h61);
                          let hp95 = [h61];
                          for h62 in (rz52.child_mask()).iter() {
                            rt.tick();
                            rz52.descend_to_byte(h62);
                            let hp96 = [h62];
                            for h63 in (rz52.child_mask()).iter() {
                              rt.tick();
                              rz52.descend_to_byte(h63);
                              let hp97 = [h63];
                              for h64 in (rz52.child_mask()).iter() {
                                rt.tick();
                                rz52.descend_to_byte(h64);
                                let hp98 = [h64];
                                let p99 = zp::cat_path(&p90, &rz52.path()[4..12]);
                                for h65 in (rz52.child_mask()).iter() {
                                  rt.tick();
                                  rz52.descend_to_byte(h65);
                                  let hp74 = [h65];
                                  for h66 in (rz52.child_mask()).iter() {
                                    rt.tick();
                                    rz52.descend_to_byte(h66);
                                    let hp75 = [h66];
                                    for h67 in (rz52.child_mask()).iter() {
                                      rt.tick();
                                      rz52.descend_to_byte(h67);
                                      let hp76 = [h67];
                                      for h68 in (rz52.child_mask()).iter() {
                                        rt.tick();
                                        rz52.descend_to_byte(h68);
                                        let hp77 = [h68];
                                        for h69 in (rz52.child_mask()).iter() {
                                          rt.tick();
                                          rz52.descend_to_byte(h69);
                                          let hp78 = [h69];
                                          for h70 in (rz52.child_mask()).iter() {
                                            rt.tick();
                                            rz52.descend_to_byte(h70);
                                            let hp79 = [h70];
                                            for h71 in (rz52.child_mask()).iter() {
                                              rt.tick();
                                              rz52.descend_to_byte(h71);
                                              let s72 = rz52.make_map();
                                              let hp80 = [h71];
                                              let s176 = f101(rt, &s72, &rz52.path()[12..19], &p99);
                                              wz51.join_map_into(s176);
                                              rz52.ascend_byte();
                                            }
                                            rz52.ascend_byte();
                                          }
                                          rz52.ascend_byte();
                                        }
                                        rz52.ascend_byte();
                                      }
                                      rz52.ascend_byte();
                                    }
                                    rz52.ascend_byte();
                                  }
                                  rz52.ascend_byte();
                                }
                                rz52.ascend_byte();
                              }
                              rz52.ascend_byte();
                            }
                            rz52.ascend_byte();
                          }
                          rz52.ascend_byte();
                        }
                        rz52.ascend_byte();
                      }
                      rz52.ascend_byte();
                    }
                    rz52.ascend_byte();
                  }
                  rz52.ascend_byte();
                }
                rz52.ascend_byte();
              }
              rz52.ascend_byte();
            }
            rz52.ascend_byte();
          }
          rz52.ascend_byte();
        }
      }
    }
    s50
}

fn f225(rt: &mut zp::Rt, q202: &zp::Space, q207: &[u8], q224: &[u8]) -> zp::Space {
    let mut s226 = zp::Space::new();
    {
      let mut wz227 = s226.write_zipper();
      {
        let mut rz228 = q202.read_zipper();
        for h229 in (rz228.child_mask()).iter() {
          rt.tick();
          rz228.descend_to_byte(h229);
          let hp241 = [h229];
          let p242 = zp::cat_path(q207, &hp241);
          for h230 in (rz228.child_mask()).iter() {
            rt.tick();
            rz228.descend_to_byte(h230);
            let hp243 = [h230];
            let p244 = zp::cat_path(&p242, &hp243);
            for h231 in (rz228.child_mask()).iter() {
              rt.tick();
              rz228.descend_to_byte(h231);
              let hp245 = [h231];
              let p246 = zp::cat_path(&p244, &hp245);
              for h232 in (rz228.child_mask()).iter() {
                rt.tick();
                rz228.descend_to_byte(h232);
                let hp247 = [h232];
                let p248 = zp::cat_path(&p246, &hp247);
                let p249 = zp::cat_path(q224, &p248);
                for h233 in (rz228.child_mask()).iter() {
                  rt.tick();
                  rz228.descend_to_byte(h233);
                  let hp250 = [h233];
                  for h234 in (rz228.child_mask()).iter() {
                    rt.tick();
                    rz228.descend_to_byte(h234);
                    let hp251 = [h234];
                    for h235 in (rz228.child_mask()).iter() {
                      rt.tick();
                      rz228.descend_to_byte(h235);
                      let hp252 = [h235];
                      for h236 in (rz228.child_mask()).iter() {
                        rt.tick();
                        rz228.descend_to_byte(h236);
                        let hp253 = [h236];
                        for h237 in (rz228.child_mask()).iter() {
                          rt.tick();
                          rz228.descend_to_byte(h237);
                          let hp254 = [h237];
                          for h238 in (rz228.child_mask()).iter() {
                            rt.tick();
                            rz228.descend_to_byte(h238);
                            let hp255 = [h238];
                            for h239 in (rz228.child_mask()).iter() {
                              rt.tick();
                              rz228.descend_to_byte(h239);
                              let hp256 = [h239];
                              for h240 in (rz228.child_mask()).iter() {
                                rt.tick();
                                let hp257 = [h240];
                                let p258 = [h233, h234, h235, h236, h237, h238, h239, h240];
                                let p259 = zp::cat_path(&p249, &p258);
                                wz227.descend_to(&p259);
                                wz227.set_val(());
                                wz227.ascend((&p259).len());
                              }
                              rz228.ascend_byte();
                            }
                            rz228.ascend_byte();
                          }
                          rz228.ascend_byte();
                        }
                        rz228.ascend_byte();
                      }
                      rz228.ascend_byte();
                    }
                    rz228.ascend_byte();
                  }
                  rz228.ascend_byte();
                }
                rz228.ascend_byte();
              }
              rz228.ascend_byte();
            }
            rz228.ascend_byte();
          }
          rz228.ascend_byte();
        }
      }
    }
    s226
}

fn f306(rt: &mut zp::Rt, q283: &zp::Space, q288: &[u8], q305: &[u8]) -> zp::Space {
    let mut s307 = zp::Space::new();
    {
      let mut wz308 = s307.write_zipper();
      {
        let mut rz309 = q283.read_zipper();
        for h310 in (rz309.child_mask()).iter() {
          rt.tick();
          rz309.descend_to_byte(h310);
          let hp322 = [h310];
          let p323 = zp::cat_path(q288, &hp322);
          for h311 in (rz309.child_mask()).iter() {
            rt.tick();
            rz309.descend_to_byte(h311);
            let hp324 = [h311];
            let p325 = zp::cat_path(&p323, &hp324);
            for h312 in (rz309.child_mask()).iter() {
              rt.tick();
              rz309.descend_to_byte(h312);
              let hp326 = [h312];
              let p327 = zp::cat_path(&p325, &hp326);
              for h313 in (rz309.child_mask()).iter() {
                rt.tick();
                rz309.descend_to_byte(h313);
                let hp328 = [h313];
                let p329 = zp::cat_path(&p327, &hp328);
                let p330 = zp::cat_path(q305, &p329);
                for h314 in (rz309.child_mask()).iter() {
                  rt.tick();
                  rz309.descend_to_byte(h314);
                  let hp331 = [h314];
                  for h315 in (rz309.child_mask()).iter() {
                    rt.tick();
                    rz309.descend_to_byte(h315);
                    let hp332 = [h315];
                    for h316 in (rz309.child_mask()).iter() {
                      rt.tick();
                      rz309.descend_to_byte(h316);
                      let hp333 = [h316];
                      for h317 in (rz309.child_mask()).iter() {
                        rt.tick();
                        rz309.descend_to_byte(h317);
                        let hp334 = [h317];
                        for h318 in (rz309.child_mask()).iter() {
                          rt.tick();
                          rz309.descend_to_byte(h318);
                          let hp335 = [h318];
                          for h319 in (rz309.child_mask()).iter() {
                            rt.tick();
                            rz309.descend_to_byte(h319);
                            let hp336 = [h319];
                            for h320 in (rz309.child_mask()).iter() {
                              rt.tick();
                              rz309.descend_to_byte(h320);
                              let hp337 = [h320];
                              for h321 in (rz309.child_mask()).iter() {
                                rt.tick();
                                let hp338 = [h321];
                                let p339 = [h314, h315, h316, h317, h318, h319, h320, h321];
                                let p340 = zp::cat_path(&p330, &p339);
                                wz308.descend_to(&p340);
                                wz308.set_val(());
                                wz308.ascend((&p340).len());
                              }
                              rz309.ascend_byte();
                            }
                            rz309.ascend_byte();
                          }
                          rz309.ascend_byte();
                        }
                        rz309.ascend_byte();
                      }
                      rz309.ascend_byte();
                    }
                    rz309.ascend_byte();
                  }
                  rz309.ascend_byte();
                }
                rz309.ascend_byte();
              }
              rz309.ascend_byte();
            }
            rz309.ascend_byte();
          }
          rz309.ascend_byte();
        }
      }
    }
    s307
}

fn f397(rt: &mut zp::Rt, q368: &zp::Space, q373: &[u8], q390: &[u8], q391: &zp::Space, q392: &zp::Space, q393: &zp::Space, q394: &zp::Space, q395: &zp::Space, q396: &zp::Space) -> zp::Space {
    let mut s398 = zp::Space::new();
    {
      let mut wz399 = s398.write_zipper();
      {
        let mut rz400 = q368.read_zipper();
        for h401 in (rz400.child_mask()).iter() {
          rt.tick();
          rz400.descend_to_byte(h401);
          let hp413 = [h401];
          let p414 = zp::cat_path(q373, &hp413);
          for h402 in (rz400.child_mask()).iter() {
            rt.tick();
            rz400.descend_to_byte(h402);
            let hp415 = [h402];
            let p416 = zp::cat_path(&p414, &hp415);
            for h403 in (rz400.child_mask()).iter() {
              rt.tick();
              rz400.descend_to_byte(h403);
              let hp417 = [h403];
              let p418 = zp::cat_path(&p416, &hp417);
              for h404 in (rz400.child_mask()).iter() {
                rt.tick();
                rz400.descend_to_byte(h404);
                let hp419 = [h404];
                let p420 = zp::cat_path(&p418, &hp419);
                let p421 = zp::cat_path(q390, &p420);
                for h405 in (rz400.child_mask()).iter() {
                  rt.tick();
                  rz400.descend_to_byte(h405);
                  let hp422 = [h405];
                  for h406 in (rz400.child_mask()).iter() {
                    rt.tick();
                    rz400.descend_to_byte(h406);
                    let hp423 = [h406];
                    for h407 in (rz400.child_mask()).iter() {
                      rt.tick();
                      rz400.descend_to_byte(h407);
                      let hp424 = [h407];
                      for h408 in (rz400.child_mask()).iter() {
                        rt.tick();
                        rz400.descend_to_byte(h408);
                        let hp425 = [h408];
                        for h409 in (rz400.child_mask()).iter() {
                          rt.tick();
                          rz400.descend_to_byte(h409);
                          let hp426 = [h409];
                          for h410 in (rz400.child_mask()).iter() {
                            rt.tick();
                            rz400.descend_to_byte(h410);
                            let hp427 = [h410];
                            for h411 in (rz400.child_mask()).iter() {
                              rt.tick();
                              rz400.descend_to_byte(h411);
                              let hp428 = [h411];
                              for h412 in (rz400.child_mask()).iter() {
                                rt.tick();
                                let hp429 = [h412];
                                let p430 = [h405, h406, h407, h408, h409, h410, h411, h412];
                                let p431 = zp::cat_path(&p421, &p430);
                                wz399.descend_to(&p431);
                                let s433 = zp::single(&p431);
                                let s432 = {
                                  let mut cur434 = s433.clone();
                                  let mut delta435 = cur434.clone();
                                  loop {
                                    rt.tick();
                                    let step436 = {
                                      let s437 = zp::inter(&delta435, q391);
                                      let s438 = zp::res(q392, &s437);
                                      let s439 = zp::tails_union(&s438);
                                      let s440 = zp::tails_union(&s439);
                                      let s441 = zp::tails_union(&s440);
                                      let s442 = zp::tails_union(&s441);
                                      let s443 = zp::tails_union(&s442);
                                      let s444 = zp::tails_union(&s443);
                                      let s445 = zp::tails_union(&s444);
                                      let s446 = zp::tails_union(&s445);
                                      let s447 = zp::tails_union(&s446);
                                      let s448 = zp::tails_union(&s447);
                                      let s449 = zp::tails_union(&s448);
                                      let s450 = zp::tails_union(&s449);
                                      let s451 = zp::tails_union(&s450);
                                      let s452 = zp::tails_union(&s451);
                                      let s453 = zp::tails_union(&s452);
                                      let s454 = zp::tails_union(&s453);
                                      let s455 = zp::tails_union(&s454);
                                      let s456 = zp::tails_union(&s455);
                                      let s457 = zp::tails_union(&s456);
                                      let s458 = zp::tails_union(&s457);
                                      let s459 = zp::tails_union(&s458);
                                      let s460 = zp::tails_union(&s459);
                                      let s461 = zp::tails_union(&s460);
                                      let s462 = zp::tails_union(&s461);
                                      let s463 = zp::tails_union(&s462);
                                      let s464 = zp::tails_union(&s463);
                                      let s465 = zp::tails_union(&s464);
                                      let s466 = zp::tails_union(&s465);
                                      let s467 = zp::tails_union(&s466);
                                      let s468 = zp::tails_union(&s467);
                                      let s469 = zp::tails_union(&s468);
                                      let s470 = zp::tails_union(&s469);
                                      let s471 = zp::inter(&s470, q391);
                                      let mut s472 = s437.clone();
                                      zp::grow(&mut s472, s471.clone());
                                      s472
                                    };
                                    delta435 = zp::sub(&step436, &cur434);
                                    if delta435.is_empty() {
                                      break;
                                    }
                                    zp::grow(&mut cur434, delta435.clone());
                                  }
                                  cur434
                                };
                                let s473 = {
                                  let mut cur474 = s433.clone();
                                  let mut delta475 = cur474.clone();
                                  loop {
                                    rt.tick();
                                    let step476 = {
                                      let s477 = zp::inter(&delta475, q391);
                                      let s478 = zp::res(q393, &s477);
                                      let s479 = zp::tails_union(&s478);
                                      let s480 = zp::tails_union(&s479);
                                      let s481 = zp::tails_union(&s480);
                                      let s482 = zp::tails_union(&s481);
                                      let s483 = zp::tails_union(&s482);
                                      let s484 = zp::tails_union(&s483);
                                      let s485 = zp::tails_union(&s484);
                                      let s486 = zp::tails_union(&s485);
                                      let s487 = zp::tails_union(&s486);
                                      let s488 = zp::tails_union(&s487);
                                      let s489 = zp::tails_union(&s488);
                                      let s490 = zp::tails_union(&s489);
                                      let s491 = zp::tails_union(&s490);
                                      let s492 = zp::tails_union(&s491);
                                      let s493 = zp::tails_union(&s492);
                                      let s494 = zp::tails_union(&s493);
                                      let s495 = zp::tails_union(&s494);
                                      let s496 = zp::tails_union(&s495);
                                      let s497 = zp::tails_union(&s496);
                                      let s498 = zp::tails_union(&s497);
                                      let s499 = zp::tails_union(&s498);
                                      let s500 = zp::tails_union(&s499);
                                      let s501 = zp::tails_union(&s500);
                                      let s502 = zp::tails_union(&s501);
                                      let s503 = zp::tails_union(&s502);
                                      let s504 = zp::tails_union(&s503);
                                      let s505 = zp::tails_union(&s504);
                                      let s506 = zp::tails_union(&s505);
                                      let s507 = zp::tails_union(&s506);
                                      let s508 = zp::tails_union(&s507);
                                      let s509 = zp::tails_union(&s508);
                                      let s510 = zp::tails_union(&s509);
                                      let s511 = zp::inter(&s510, q391);
                                      let mut s512 = s477.clone();
                                      zp::grow(&mut s512, s511.clone());
                                      s512
                                    };
                                    delta475 = zp::sub(&step476, &cur474);
                                    if delta475.is_empty() {
                                      break;
                                    }
                                    zp::grow(&mut cur474, delta475.clone());
                                  }
                                  cur474
                                };
                                let s513 = zp::inter(&s432, &s473);
                                let s514 = zp::sub(&s513, &s433);
                                wz399.join_map_into(s514);
                                wz399.ascend((&p431).len());
                                let s515 = zp::sub(&s432, &s473);
                                let s516 = r0(rt, q392, q393, &s515);
                                wz399.join_map_into(s516);
                                let s517 = zp::sub(&s473, &s432);
                                let s518 = r0(rt, q392, q393, &s517);
                                wz399.join_map_into(s518);
                                let s519 = zp::sub(q391, &s432);
                                let s520 = zp::sub(&s519, &s473);
                                let s521 = r0(rt, q392, q393, &s520);
                                wz399.join_map_into(s521);
                              }
                              rz400.ascend_byte();
                            }
                            rz400.ascend_byte();
                          }
                          rz400.ascend_byte();
                        }
                        rz400.ascend_byte();
                      }
                      rz400.ascend_byte();
                    }
                    rz400.ascend_byte();
                  }
                  rz400.ascend_byte();
                }
                rz400.ascend_byte();
              }
              rz400.ascend_byte();
            }
            rz400.ascend_byte();
          }
          rz400.ascend_byte();
        }
      }
    }
    s398
}

fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s345 = zp::take(b2, 0, 1);
    let mut s343 = zp::Space::new();
    {
      let mut wz344 = s343.write_zipper();
      {
        let mut rz346 = s345.read_zipper();
        for h347 in (rz346.child_mask()).iter() {
          rt.tick();
          rz346.descend_to_byte(h347);
          let hp374 = [h347];
          for h348 in (rz346.child_mask()).iter() {
            rt.tick();
            rz346.descend_to_byte(h348);
            let hp375 = [h348];
            for h349 in (rz346.child_mask()).iter() {
              rt.tick();
              rz346.descend_to_byte(h349);
              let hp376 = [h349];
              for h350 in (rz346.child_mask()).iter() {
                rt.tick();
                rz346.descend_to_byte(h350);
                let hp377 = [h350];
                for h351 in (rz346.child_mask()).iter() {
                  rt.tick();
                  rz346.descend_to_byte(h351);
                  let hp378 = [h351];
                  for h352 in (rz346.child_mask()).iter() {
                    rt.tick();
                    rz346.descend_to_byte(h352);
                    let hp379 = [h352];
                    for h353 in (rz346.child_mask()).iter() {
                      rt.tick();
                      rz346.descend_to_byte(h353);
                      let hp380 = [h353];
                      for h354 in (rz346.child_mask()).iter() {
                        rt.tick();
                        rz346.descend_to_byte(h354);
                        let hp381 = [h354];
                        for h355 in (rz346.child_mask()).iter() {
                          rt.tick();
                          rz346.descend_to_byte(h355);
                          let hp382 = [h355];
                          for h356 in (rz346.child_mask()).iter() {
                            rt.tick();
                            rz346.descend_to_byte(h356);
                            let hp383 = [h356];
                            for h357 in (rz346.child_mask()).iter() {
                              rt.tick();
                              rz346.descend_to_byte(h357);
                              let hp384 = [h357];
                              for h358 in (rz346.child_mask()).iter() {
                                rt.tick();
                                rz346.descend_to_byte(h358);
                                let hp385 = [h358];
                                for h359 in (rz346.child_mask()).iter() {
                                  rt.tick();
                                  rz346.descend_to_byte(h359);
                                  let hp386 = [h359];
                                  for h360 in (rz346.child_mask()).iter() {
                                    rt.tick();
                                    rz346.descend_to_byte(h360);
                                    let hp387 = [h360];
                                    for h361 in (rz346.child_mask()).iter() {
                                      rt.tick();
                                      rz346.descend_to_byte(h361);
                                      let hp388 = [h361];
                                      for h362 in (rz346.child_mask()).iter() {
                                        rt.tick();
                                        rz346.descend_to_byte(h362);
                                        let hp389 = [h362];
                                        for h363 in (rz346.child_mask()).iter() {
                                          rt.tick();
                                          rz346.descend_to_byte(h363);
                                          let hp369 = [h363];
                                          for h364 in (rz346.child_mask()).iter() {
                                            rt.tick();
                                            rz346.descend_to_byte(h364);
                                            let hp370 = [h364];
                                            for h365 in (rz346.child_mask()).iter() {
                                              rt.tick();
                                              rz346.descend_to_byte(h365);
                                              let hp371 = [h365];
                                              for h366 in (rz346.child_mask()).iter() {
                                                rt.tick();
                                                rz346.descend_to_byte(h366);
                                                let s367 = rz346.make_map();
                                                let hp372 = [h366];
                                                let s522 = f397(rt, &s367, &rz346.path()[16..20], &rz346.path()[0..16], b2, b0, b1, b0, b1, b2);
                                                wz344.join_map_into(s522);
                                                rz346.ascend_byte();
                                              }
                                              rz346.ascend_byte();
                                            }
                                            rz346.ascend_byte();
                                          }
                                          rz346.ascend_byte();
                                        }
                                        rz346.ascend_byte();
                                      }
                                      rz346.ascend_byte();
                                    }
                                    rz346.ascend_byte();
                                  }
                                  rz346.ascend_byte();
                                }
                                rz346.ascend_byte();
                              }
                              rz346.ascend_byte();
                            }
                            rz346.ascend_byte();
                          }
                          rz346.ascend_byte();
                        }
                        rz346.ascend_byte();
                      }
                      rz346.ascend_byte();
                    }
                    rz346.ascend_byte();
                  }
                  rz346.ascend_byte();
                }
                rz346.ascend_byte();
              }
              rz346.ascend_byte();
            }
            rz346.ascend_byte();
          }
          rz346.ascend_byte();
        }
      }
    }
    let res523 = s343;
    rt.leave();
    res523
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00");
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = s1.read_zipper();
        for h5 in (rz4.child_mask()).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          let hp32 = [h5];
          for h6 in (rz4.child_mask()).iter() {
            rt.tick();
            rz4.descend_to_byte(h6);
            let hp33 = [h6];
            for h7 in (rz4.child_mask()).iter() {
              rt.tick();
              rz4.descend_to_byte(h7);
              let hp34 = [h7];
              for h8 in (rz4.child_mask()).iter() {
                rt.tick();
                rz4.descend_to_byte(h8);
                let hp35 = [h8];
                for h9 in (rz4.child_mask()).iter() {
                  rt.tick();
                  rz4.descend_to_byte(h9);
                  let hp36 = [h9];
                  for h10 in (rz4.child_mask()).iter() {
                    rt.tick();
                    rz4.descend_to_byte(h10);
                    let hp37 = [h10];
                    for h11 in (rz4.child_mask()).iter() {
                      rt.tick();
                      rz4.descend_to_byte(h11);
                      let hp38 = [h11];
                      for h12 in (rz4.child_mask()).iter() {
                        rt.tick();
                        rz4.descend_to_byte(h12);
                        let hp39 = [h12];
                        for h13 in (rz4.child_mask()).iter() {
                          rt.tick();
                          rz4.descend_to_byte(h13);
                          let hp40 = [h13];
                          for h14 in (rz4.child_mask()).iter() {
                            rt.tick();
                            rz4.descend_to_byte(h14);
                            let hp41 = [h14];
                            for h15 in (rz4.child_mask()).iter() {
                              rt.tick();
                              rz4.descend_to_byte(h15);
                              let hp42 = [h15];
                              for h16 in (rz4.child_mask()).iter() {
                                rt.tick();
                                rz4.descend_to_byte(h16);
                                let hp43 = [h16];
                                for h17 in (rz4.child_mask()).iter() {
                                  rt.tick();
                                  rz4.descend_to_byte(h17);
                                  let hp44 = [h17];
                                  for h18 in (rz4.child_mask()).iter() {
                                    rt.tick();
                                    rz4.descend_to_byte(h18);
                                    let hp45 = [h18];
                                    for h19 in (rz4.child_mask()).iter() {
                                      rt.tick();
                                      rz4.descend_to_byte(h19);
                                      let hp46 = [h19];
                                      for h20 in (rz4.child_mask()).iter() {
                                        rt.tick();
                                        rz4.descend_to_byte(h20);
                                        let hp47 = [h20];
                                        for h21 in (rz4.child_mask()).iter() {
                                          rt.tick();
                                          rz4.descend_to_byte(h21);
                                          let hp27 = [h21];
                                          for h22 in (rz4.child_mask()).iter() {
                                            rt.tick();
                                            rz4.descend_to_byte(h22);
                                            let hp28 = [h22];
                                            for h23 in (rz4.child_mask()).iter() {
                                              rt.tick();
                                              rz4.descend_to_byte(h23);
                                              let hp29 = [h23];
                                              for h24 in (rz4.child_mask()).iter() {
                                                rt.tick();
                                                rz4.descend_to_byte(h24);
                                                let s25 = rz4.make_map();
                                                let hp30 = [h24];
                                                let s177 = f49(rt, &s25, &rz4.path()[16..20], &rz4.path()[0..16]);
                                                wz3.join_map_into(s177);
                                                rz4.ascend_byte();
                                              }
                                              rz4.ascend_byte();
                                            }
                                            rz4.ascend_byte();
                                          }
                                          rz4.ascend_byte();
                                        }
                                        rz4.ascend_byte();
                                      }
                                      rz4.ascend_byte();
                                    }
                                    rz4.ascend_byte();
                                  }
                                  rz4.ascend_byte();
                                }
                                rz4.ascend_byte();
                              }
                              rz4.ascend_byte();
                            }
                            rz4.ascend_byte();
                          }
                          rz4.ascend_byte();
                        }
                        rz4.ascend_byte();
                      }
                      rz4.ascend_byte();
                    }
                    rz4.ascend_byte();
                  }
                  rz4.ascend_byte();
                }
                rz4.ascend_byte();
              }
              rz4.ascend_byte();
            }
            rz4.ascend_byte();
          }
          rz4.ascend_byte();
        }
      }
    }
    let mut s178 = zp::Space::new();
    {
      let mut wz179 = s178.write_zipper();
      {
        let mut rz180 = s1.read_zipper();
        for h181 in (rz180.child_mask()).iter() {
          rt.tick();
          rz180.descend_to_byte(h181);
          let hp208 = [h181];
          for h182 in (rz180.child_mask()).iter() {
            rt.tick();
            rz180.descend_to_byte(h182);
            let hp209 = [h182];
            for h183 in (rz180.child_mask()).iter() {
              rt.tick();
              rz180.descend_to_byte(h183);
              let hp210 = [h183];
              for h184 in (rz180.child_mask()).iter() {
                rt.tick();
                rz180.descend_to_byte(h184);
                let hp211 = [h184];
                for h185 in (rz180.child_mask()).iter() {
                  rt.tick();
                  rz180.descend_to_byte(h185);
                  let hp212 = [h185];
                  for h186 in (rz180.child_mask()).iter() {
                    rt.tick();
                    rz180.descend_to_byte(h186);
                    let hp213 = [h186];
                    for h187 in (rz180.child_mask()).iter() {
                      rt.tick();
                      rz180.descend_to_byte(h187);
                      let hp214 = [h187];
                      for h188 in (rz180.child_mask()).iter() {
                        rt.tick();
                        rz180.descend_to_byte(h188);
                        let hp215 = [h188];
                        for h189 in (rz180.child_mask()).iter() {
                          rt.tick();
                          rz180.descend_to_byte(h189);
                          let hp216 = [h189];
                          for h190 in (rz180.child_mask()).iter() {
                            rt.tick();
                            rz180.descend_to_byte(h190);
                            let hp217 = [h190];
                            for h191 in (rz180.child_mask()).iter() {
                              rt.tick();
                              rz180.descend_to_byte(h191);
                              let hp218 = [h191];
                              for h192 in (rz180.child_mask()).iter() {
                                rt.tick();
                                rz180.descend_to_byte(h192);
                                let hp219 = [h192];
                                for h193 in (rz180.child_mask()).iter() {
                                  rt.tick();
                                  rz180.descend_to_byte(h193);
                                  let hp220 = [h193];
                                  for h194 in (rz180.child_mask()).iter() {
                                    rt.tick();
                                    rz180.descend_to_byte(h194);
                                    let hp221 = [h194];
                                    for h195 in (rz180.child_mask()).iter() {
                                      rt.tick();
                                      rz180.descend_to_byte(h195);
                                      let hp222 = [h195];
                                      for h196 in (rz180.child_mask()).iter() {
                                        rt.tick();
                                        rz180.descend_to_byte(h196);
                                        let hp223 = [h196];
                                        for h197 in (rz180.child_mask()).iter() {
                                          rt.tick();
                                          rz180.descend_to_byte(h197);
                                          let hp203 = [h197];
                                          for h198 in (rz180.child_mask()).iter() {
                                            rt.tick();
                                            rz180.descend_to_byte(h198);
                                            let hp204 = [h198];
                                            for h199 in (rz180.child_mask()).iter() {
                                              rt.tick();
                                              rz180.descend_to_byte(h199);
                                              let hp205 = [h199];
                                              for h200 in (rz180.child_mask()).iter() {
                                                rt.tick();
                                                rz180.descend_to_byte(h200);
                                                let s201 = rz180.make_map();
                                                let hp206 = [h200];
                                                let s260 = f225(rt, &s201, &rz180.path()[16..20], &rz180.path()[0..16]);
                                                wz179.join_map_into(s260);
                                                rz180.ascend_byte();
                                              }
                                              rz180.ascend_byte();
                                            }
                                            rz180.ascend_byte();
                                          }
                                          rz180.ascend_byte();
                                        }
                                        rz180.ascend_byte();
                                      }
                                      rz180.ascend_byte();
                                    }
                                    rz180.ascend_byte();
                                  }
                                  rz180.ascend_byte();
                                }
                                rz180.ascend_byte();
                              }
                              rz180.ascend_byte();
                            }
                            rz180.ascend_byte();
                          }
                          rz180.ascend_byte();
                        }
                        rz180.ascend_byte();
                      }
                      rz180.ascend_byte();
                    }
                    rz180.ascend_byte();
                  }
                  rz180.ascend_byte();
                }
                rz180.ascend_byte();
              }
              rz180.ascend_byte();
            }
            rz180.ascend_byte();
          }
          rz180.ascend_byte();
        }
      }
      {
        let mut rz261 = s2.read_zipper();
        for h262 in (rz261.child_mask()).iter() {
          rt.tick();
          rz261.descend_to_byte(h262);
          let hp289 = [h262];
          for h263 in (rz261.child_mask()).iter() {
            rt.tick();
            rz261.descend_to_byte(h263);
            let hp290 = [h263];
            for h264 in (rz261.child_mask()).iter() {
              rt.tick();
              rz261.descend_to_byte(h264);
              let hp291 = [h264];
              for h265 in (rz261.child_mask()).iter() {
                rt.tick();
                rz261.descend_to_byte(h265);
                let hp292 = [h265];
                for h266 in (rz261.child_mask()).iter() {
                  rt.tick();
                  rz261.descend_to_byte(h266);
                  let hp293 = [h266];
                  for h267 in (rz261.child_mask()).iter() {
                    rt.tick();
                    rz261.descend_to_byte(h267);
                    let hp294 = [h267];
                    for h268 in (rz261.child_mask()).iter() {
                      rt.tick();
                      rz261.descend_to_byte(h268);
                      let hp295 = [h268];
                      for h269 in (rz261.child_mask()).iter() {
                        rt.tick();
                        rz261.descend_to_byte(h269);
                        let hp296 = [h269];
                        for h270 in (rz261.child_mask()).iter() {
                          rt.tick();
                          rz261.descend_to_byte(h270);
                          let hp297 = [h270];
                          for h271 in (rz261.child_mask()).iter() {
                            rt.tick();
                            rz261.descend_to_byte(h271);
                            let hp298 = [h271];
                            for h272 in (rz261.child_mask()).iter() {
                              rt.tick();
                              rz261.descend_to_byte(h272);
                              let hp299 = [h272];
                              for h273 in (rz261.child_mask()).iter() {
                                rt.tick();
                                rz261.descend_to_byte(h273);
                                let hp300 = [h273];
                                for h274 in (rz261.child_mask()).iter() {
                                  rt.tick();
                                  rz261.descend_to_byte(h274);
                                  let hp301 = [h274];
                                  for h275 in (rz261.child_mask()).iter() {
                                    rt.tick();
                                    rz261.descend_to_byte(h275);
                                    let hp302 = [h275];
                                    for h276 in (rz261.child_mask()).iter() {
                                      rt.tick();
                                      rz261.descend_to_byte(h276);
                                      let hp303 = [h276];
                                      for h277 in (rz261.child_mask()).iter() {
                                        rt.tick();
                                        rz261.descend_to_byte(h277);
                                        let hp304 = [h277];
                                        for h278 in (rz261.child_mask()).iter() {
                                          rt.tick();
                                          rz261.descend_to_byte(h278);
                                          let hp284 = [h278];
                                          for h279 in (rz261.child_mask()).iter() {
                                            rt.tick();
                                            rz261.descend_to_byte(h279);
                                            let hp285 = [h279];
                                            for h280 in (rz261.child_mask()).iter() {
                                              rt.tick();
                                              rz261.descend_to_byte(h280);
                                              let hp286 = [h280];
                                              for h281 in (rz261.child_mask()).iter() {
                                                rt.tick();
                                                rz261.descend_to_byte(h281);
                                                let s282 = rz261.make_map();
                                                let hp287 = [h281];
                                                let s341 = f306(rt, &s282, &rz261.path()[16..20], &rz261.path()[0..16]);
                                                wz179.join_map_into(s341);
                                                rz261.ascend_byte();
                                              }
                                              rz261.ascend_byte();
                                            }
                                            rz261.ascend_byte();
                                          }
                                          rz261.ascend_byte();
                                        }
                                        rz261.ascend_byte();
                                      }
                                      rz261.ascend_byte();
                                    }
                                    rz261.ascend_byte();
                                  }
                                  rz261.ascend_byte();
                                }
                                rz261.ascend_byte();
                              }
                              rz261.ascend_byte();
                            }
                            rz261.ascend_byte();
                          }
                          rz261.ascend_byte();
                        }
                        rz261.ascend_byte();
                      }
                      rz261.ascend_byte();
                    }
                    rz261.ascend_byte();
                  }
                  rz261.ascend_byte();
                }
                rz261.ascend_byte();
              }
              rz261.ascend_byte();
            }
            rz261.ascend_byte();
          }
          rz261.ascend_byte();
        }
      }
    }
    let s342 = r0(rt, &s1, &s2, &s178);
    s342
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "85282adb857068e27c98", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
