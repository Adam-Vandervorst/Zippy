// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 31e446b51b854136ee23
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
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k373 = rt.key(1);
    k373.path(a0);
    k373.path(a1);
    k373.path(a2);
    if let Some(v) = rt.look(&k373) {
        return v;
    }
    rt.enter();
    let s376 = zp::unwrap(&i.l[0], a2);
    let s383 = zp::single(a0);
    let s384 = zp::unwrap(&i.l[1], a1);
    let s385 = zp::unwrap(&i.l[1], a0);
    let s386 = zp::unwrap(&i.l[2], a0);
    let s387 = zp::unwrap(&i.l[2], a1);
    let hs422 = rt.token(&s383);
    let hs423 = rt.token(&s384);
    let hs424 = rt.token(&s385);
    let hs425 = rt.token(&s386);
    let hs426 = rt.token(&s387);
    let s375 = {
      let mut acc379 = zp::Acc::new();
      for (h377, t378) in zp::groups(&s376) {
        rt.tick();
        let hp382 = [h377];
        let mut k429 = rt.key(0x536726aad3dafa86);
        let hs430 = rt.token(&t378);
        k429.hash(hs430);
        k429.path(&hp382);
        k429.path(a1);
        k429.hash(hs422);
        k429.hash(hs423);
        k429.hash(hs424);
        k429.hash(hs425);
        k429.hash(hs426);
        let s381 = match rt.look(&k429) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc390 = zp::Acc::new();
              for (h388, t389) in zp::groups(&t378) {
                rt.tick();
                let hp393 = [h388];
                let p394 = zp::cat_path(&hp382, &hp393);
                let mut k427 = rt.key(0x7317eee5d54dacae);
                let hs428 = rt.token(&t389);
                k427.hash(hs428);
                k427.path(&p394);
                k427.path(a1);
                k427.hash(hs422);
                k427.hash(hs423);
                k427.hash(hs424);
                k427.hash(hs425);
                k427.hash(hs426);
                let s392 = match rt.look(&k427) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc397 = zp::Acc::new();
                      for (h395, t396) in zp::groups(&t389) {
                        rt.tick();
                        let hp400 = [h395];
                        let p401 = zp::cat_path(&p394, &hp400);
                        let mut k420 = rt.key(0xf8af234fbbe7d9a6);
                        let hs421 = rt.token(&t396);
                        k420.hash(hs421);
                        k420.path(&p401);
                        k420.path(a1);
                        k420.hash(hs422);
                        k420.hash(hs423);
                        k420.hash(hs424);
                        k420.hash(hs425);
                        k420.hash(hs426);
                        let s399 = match rt.look(&k420) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc404 = zp::Acc::new();
                              for (h402, t403) in zp::groups(&t396) {
                                rt.tick();
                                let hp406 = [h402];
                                let p407 = zp::cat_path(&p401, &hp406);
                                let s408 = zp::single(&p407);
                                let s409 = zp::wrap(&s408, a1);
                                let s410 = zp::wrap(&s383, &p407);
                                let s411 = zp::unwrap(&s384, &p407);
                                let s412 = zp::unwrap(&s385, &p407);
                                let s413 = zp::cat(&s411, &s412);
                                let s414 = zp::unwrap(&s386, &p407);
                                let s415 = zp::cat(&s411, &s414);
                                let s416 = zp::unwrap(&s387, &p407);
                                let s417 = zp::cat(&s416, &s412);
                                let s418 = zp::cat(&s416, &s414);
                                let s419 = zp::union_all(&[&s409, &s410, &s413, &s415, &s417, &s418]);
                                acc404.add(s419);
                              }
                              acc404.done()
                            };
                            rt.keep(k420, &v);
                            v
                          }
                        };
                        acc397.add(s399);
                      }
                      acc397.done()
                    };
                    rt.keep(k427, &v);
                    v
                  }
                };
                acc390.add(s392);
              }
              acc390.done()
            };
            rt.keep(k429, &v);
            v
          }
        };
        acc379.add(s381);
      }
      acc379.done()
    };
    let s431 = zp::cat(&s376, &s376);
    let s432 = zp::inter(&s375, &s431);
    let res374 = s432;
    rt.leave();
    rt.keep(k373, &res374);
    res374
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s5 = zp::unwrap(&i.l[0], &i.k[0]);
    let s6 = zp::sub(&s5, &zp::EMPTY);
    let s4 = {
      let mut acc9 = zp::Acc::new();
      for (h7, t8) in zp::groups(&s6) {
        rt.tick();
        let hp12 = [h7];
        let mut k40 = rt.key(0x80e7d1f43d240e2f);
        let hs41 = rt.token(&t8);
        k40.hash(hs41);
        k40.path(&hp12);
        let s11 = match rt.look(&k40) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc15 = zp::Acc::new();
              for (h13, t14) in zp::groups(&t8) {
                rt.tick();
                let hp18 = [h13];
                let p19 = zp::cat_path(&hp12, &hp18);
                let mut k38 = rt.key(0xa9b4ea004d9f87c0);
                let hs39 = rt.token(&t14);
                k38.hash(hs39);
                k38.path(&p19);
                let s17 = match rt.look(&k38) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc22 = zp::Acc::new();
                      for (h20, t21) in zp::groups(&t14) {
                        rt.tick();
                        let hp25 = [h20];
                        let p26 = zp::cat_path(&p19, &hp25);
                        let mut k36 = rt.key(0xe4863de76beb1723);
                        let hs37 = rt.token(&t21);
                        k36.hash(hs37);
                        k36.path(&p26);
                        let s24 = match rt.look(&k36) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc29 = zp::Acc::new();
                              for (h27, t28) in zp::groups(&t21) {
                                rt.tick();
                                let hp31 = [h27];
                                let p32 = zp::cat_path(&p26, &hp31);
                                let s33 = r0(rt, i, &p32, &i.k[1], &i.k[0]);
                                let s34 = zp::wrap(&s33, &i.k[2]);
                                let s35 = zp::wrap(&s34, &p32);
                                acc29.add(s35);
                              }
                              acc29.done()
                            };
                            rt.keep(k36, &v);
                            v
                          }
                        };
                        acc22.add(s24);
                      }
                      acc22.done()
                    };
                    rt.keep(k38, &v);
                    v
                  }
                };
                acc15.add(s17);
              }
              acc15.done()
            };
            rt.keep(k40, &v);
            v
          }
        };
        acc9.add(s11);
      }
      acc9.done()
    };
    let hs112 = rt.token(&s5);
    let s3 = {
      let mut acc44 = zp::Acc::new();
      for (h42, t43) in zp::groups(&s4) {
        rt.tick();
        let hp47 = [h42];
        let mut k115 = rt.key(0x932338a22ace82f8);
        let hs116 = rt.token(&t43);
        k115.hash(hs116);
        k115.path(&hp47);
        k115.hash(hs112);
        let s46 = match rt.look(&k115) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc50 = zp::Acc::new();
              for (h48, t49) in zp::groups(&t43) {
                rt.tick();
                let hp53 = [h48];
                let p54 = zp::cat_path(&hp47, &hp53);
                let mut k113 = rt.key(0x6f4c7032d808fe9e);
                let hs114 = rt.token(&t49);
                k113.hash(hs114);
                k113.path(&p54);
                k113.hash(hs112);
                let s52 = match rt.look(&k113) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc57 = zp::Acc::new();
                      for (h55, t56) in zp::groups(&t49) {
                        rt.tick();
                        let hp60 = [h55];
                        let p61 = zp::cat_path(&p54, &hp60);
                        let mut k110 = rt.key(0xda6217bbced64cb0);
                        let hs111 = rt.token(&t56);
                        k110.hash(hs111);
                        k110.hash(hs112);
                        k110.path(&p61);
                        let s59 = match rt.look(&k110) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc64 = zp::Acc::new();
                              for (h62, t63) in zp::groups(&t56) {
                                rt.tick();
                                let s67 = zp::unwrap(&t63, &i.k[3]);
                                let s68 = zp::sub(&s5, &s67);
                                let hp69 = [h62];
                                let p70 = zp::cat_path(&p61, &hp69);
                                let hs103 = rt.token(&t63);
                                let mut k108 = rt.key(0x5ff25fd85baeb7ee);
                                let hs109 = rt.token(&s68);
                                k108.hash(hs109);
                                k108.hash(hs103);
                                k108.path(&p70);
                                let s66 = match rt.look(&k108) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc73 = zp::Acc::new();
                                      for (h71, t72) in zp::groups(&s68) {
                                        rt.tick();
                                        let hp76 = [h71];
                                        let mut k106 = rt.key(0x8bc80f6ea19a9af7);
                                        let hs107 = rt.token(&t72);
                                        k106.hash(hs107);
                                        k106.path(&hp76);
                                        k106.hash(hs103);
                                        k106.path(&p70);
                                        let s75 = match rt.look(&k106) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc79 = zp::Acc::new();
                                              for (h77, t78) in zp::groups(&t72) {
                                                rt.tick();
                                                let hp82 = [h77];
                                                let p83 = zp::cat_path(&hp76, &hp82);
                                                let mut k104 = rt.key(0xaf3bf0da054e9df5);
                                                let hs105 = rt.token(&t78);
                                                k104.hash(hs105);
                                                k104.path(&p83);
                                                k104.hash(hs103);
                                                k104.path(&p70);
                                                let s81 = match rt.look(&k104) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc86 = zp::Acc::new();
                                                for (h84, t85) in zp::groups(&t78) {
                                                rt.tick();
                                                let hp89 = [h84];
                                                let p90 = zp::cat_path(&p83, &hp89);
                                                let mut k101 = rt.key(0xb9f66ca7b1bbb611);
                                                let hs102 = rt.token(&t85);
                                                k101.hash(hs102);
                                                k101.path(&p90);
                                                k101.hash(hs103);
                                                k101.path(&p70);
                                                let s88 = match rt.look(&k101) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc93 = zp::Acc::new();
                                                for (h91, t92) in zp::groups(&t85) {
                                                rt.tick();
                                                let hp95 = [h91];
                                                let p96 = zp::cat_path(&p90, &hp95);
                                                let s97 = r0(rt, i, &p96, &i.k[3], &i.k[0]);
                                                let s98 = zp::union(&s97, &t63);
                                                let s99 = zp::wrap(&s98, &p70);
                                                let s100 = zp::wrap(&s99, &p96);
                                                acc93.add(s100);
                                                }
                                                acc93.done()
                                                    };
                                                    rt.keep(k101, &v);
                                                    v
                                                  }
                                                };
                                                acc86.add(s88);
                                                }
                                                acc86.done()
                                                    };
                                                    rt.keep(k104, &v);
                                                    v
                                                  }
                                                };
                                                acc79.add(s81);
                                              }
                                              acc79.done()
                                            };
                                            rt.keep(k106, &v);
                                            v
                                          }
                                        };
                                        acc73.add(s75);
                                      }
                                      acc73.done()
                                    };
                                    rt.keep(k108, &v);
                                    v
                                  }
                                };
                                acc64.add(s66);
                              }
                              acc64.done()
                            };
                            rt.keep(k110, &v);
                            v
                          }
                        };
                        acc57.add(s59);
                      }
                      acc57.done()
                    };
                    rt.keep(k113, &v);
                    v
                  }
                };
                acc50.add(s52);
              }
              acc50.done()
            };
            rt.keep(k115, &v);
            v
          }
        };
        acc44.add(s46);
      }
      acc44.done()
    };
    let s2 = {
      let mut acc119 = zp::Acc::new();
      for (h117, t118) in zp::groups(&s3) {
        rt.tick();
        let hp122 = [h117];
        let mut k225 = rt.key(0x8f51d2c9de8fc1af);
        let hs226 = rt.token(&t118);
        k225.hash(hs226);
        k225.path(&hp122);
        k225.hash(hs112);
        let s121 = match rt.look(&k225) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc125 = zp::Acc::new();
              for (h123, t124) in zp::groups(&t118) {
                rt.tick();
                let hp128 = [h123];
                let p129 = zp::cat_path(&hp122, &hp128);
                let mut k223 = rt.key(0xfd32e275843a9564);
                let hs224 = rt.token(&t124);
                k223.hash(hs224);
                k223.path(&p129);
                k223.hash(hs112);
                let s127 = match rt.look(&k223) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc132 = zp::Acc::new();
                      for (h130, t131) in zp::groups(&t124) {
                        rt.tick();
                        let hp135 = [h130];
                        let p136 = zp::cat_path(&p129, &hp135);
                        let mut k221 = rt.key(0xf6a13b737cff1202);
                        let hs222 = rt.token(&t131);
                        k221.hash(hs222);
                        k221.path(&p136);
                        k221.hash(hs112);
                        let s134 = match rt.look(&k221) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc139 = zp::Acc::new();
                              for (h137, t138) in zp::groups(&t131) {
                                rt.tick();
                                let hp142 = [h137];
                                let p143 = zp::cat_path(&p136, &hp142);
                                let mut k219 = rt.key(0xf16701e5ba2248ff);
                                let hs220 = rt.token(&t138);
                                k219.hash(hs220);
                                k219.hash(hs112);
                                k219.path(&p143);
                                let s141 = match rt.look(&k219) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc146 = zp::Acc::new();
                                      for (h144, t145) in zp::groups(&t138) {
                                        rt.tick();
                                        let hp149 = [h144];
                                        let mut k217 = rt.key(0x2ab5fe7114733742);
                                        let hs218 = rt.token(&t145);
                                        k217.hash(hs218);
                                        k217.path(&hp149);
                                        k217.hash(hs112);
                                        k217.path(&p143);
                                        let s148 = match rt.look(&k217) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc152 = zp::Acc::new();
                                              for (h150, t151) in zp::groups(&t145) {
                                                rt.tick();
                                                let hp155 = [h150];
                                                let p156 = zp::cat_path(&hp149, &hp155);
                                                let mut k215 = rt.key(0x59e39c2848594774);
                                                let hs216 = rt.token(&t151);
                                                k215.hash(hs216);
                                                k215.path(&p156);
                                                k215.hash(hs112);
                                                k215.path(&p143);
                                                let s154 = match rt.look(&k215) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc159 = zp::Acc::new();
                                                for (h157, t158) in zp::groups(&t151) {
                                                rt.tick();
                                                let hp162 = [h157];
                                                let p163 = zp::cat_path(&p156, &hp162);
                                                let mut k213 = rt.key(0x55452391182f456a);
                                                let hs214 = rt.token(&t158);
                                                k213.hash(hs214);
                                                k213.hash(hs112);
                                                k213.path(&p163);
                                                k213.path(&p143);
                                                let s161 = match rt.look(&k213) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc166 = zp::Acc::new();
                                                for (h164, t165) in zp::groups(&t158) {
                                                rt.tick();
                                                let s169 = zp::unwrap(&t165, &i.k[4]);
                                                let s170 = zp::sub(&s5, &s169);
                                                let hp171 = [h164];
                                                let p172 = zp::cat_path(&p163, &hp171);
                                                let p173 = zp::cat_path(&p143, &p172);
                                                let hs206 = rt.token(&t165);
                                                let mut k211 = rt.key(0xbb92699ceead89ae);
                                                let hs212 = rt.token(&s170);
                                                k211.hash(hs212);
                                                k211.hash(hs206);
                                                k211.path(&p173);
                                                let s168 = match rt.look(&k211) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc176 = zp::Acc::new();
                                                for (h174, t175) in zp::groups(&s170) {
                                                rt.tick();
                                                let hp179 = [h174];
                                                let mut k209 = rt.key(0x4e2bf82180277d1c);
                                                let hs210 = rt.token(&t175);
                                                k209.hash(hs210);
                                                k209.path(&hp179);
                                                k209.hash(hs206);
                                                k209.path(&p173);
                                                let s178 = match rt.look(&k209) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc182 = zp::Acc::new();
                                                for (h180, t181) in zp::groups(&t175) {
                                                rt.tick();
                                                let hp185 = [h180];
                                                let p186 = zp::cat_path(&hp179, &hp185);
                                                let mut k207 = rt.key(0x4394a7cddb7125cf);
                                                let hs208 = rt.token(&t181);
                                                k207.hash(hs208);
                                                k207.path(&p186);
                                                k207.hash(hs206);
                                                k207.path(&p173);
                                                let s184 = match rt.look(&k207) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc189 = zp::Acc::new();
                                                for (h187, t188) in zp::groups(&t181) {
                                                rt.tick();
                                                let hp192 = [h187];
                                                let p193 = zp::cat_path(&p186, &hp192);
                                                let mut k204 = rt.key(0xbf85869d972c91f8);
                                                let hs205 = rt.token(&t188);
                                                k204.hash(hs205);
                                                k204.path(&p193);
                                                k204.hash(hs206);
                                                k204.path(&p173);
                                                let s191 = match rt.look(&k204) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc196 = zp::Acc::new();
                                                for (h194, t195) in zp::groups(&t188) {
                                                rt.tick();
                                                let hp198 = [h194];
                                                let p199 = zp::cat_path(&p193, &hp198);
                                                let s200 = r0(rt, i, &p199, &i.k[4], &i.k[0]);
                                                let s201 = zp::union(&s200, &t165);
                                                let s202 = zp::wrap(&s201, &p173);
                                                let s203 = zp::wrap(&s202, &p199);
                                                acc196.add(s203);
                                                }
                                                acc196.done()
                                                    };
                                                    rt.keep(k204, &v);
                                                    v
                                                  }
                                                };
                                                acc189.add(s191);
                                                }
                                                acc189.done()
                                                    };
                                                    rt.keep(k207, &v);
                                                    v
                                                  }
                                                };
                                                acc182.add(s184);
                                                }
                                                acc182.done()
                                                    };
                                                    rt.keep(k209, &v);
                                                    v
                                                  }
                                                };
                                                acc176.add(s178);
                                                }
                                                acc176.done()
                                                    };
                                                    rt.keep(k211, &v);
                                                    v
                                                  }
                                                };
                                                acc166.add(s168);
                                                }
                                                acc166.done()
                                                    };
                                                    rt.keep(k213, &v);
                                                    v
                                                  }
                                                };
                                                acc159.add(s161);
                                                }
                                                acc159.done()
                                                    };
                                                    rt.keep(k215, &v);
                                                    v
                                                  }
                                                };
                                                acc152.add(s154);
                                              }
                                              acc152.done()
                                            };
                                            rt.keep(k217, &v);
                                            v
                                          }
                                        };
                                        acc146.add(s148);
                                      }
                                      acc146.done()
                                    };
                                    rt.keep(k219, &v);
                                    v
                                  }
                                };
                                acc139.add(s141);
                              }
                              acc139.done()
                            };
                            rt.keep(k221, &v);
                            v
                          }
                        };
                        acc132.add(s134);
                      }
                      acc132.done()
                    };
                    rt.keep(k223, &v);
                    v
                  }
                };
                acc125.add(s127);
              }
              acc125.done()
            };
            rt.keep(k225, &v);
            v
          }
        };
        acc119.add(s121);
      }
      acc119.done()
    };
    let s1 = {
      let mut acc229 = zp::Acc::new();
      for (h227, t228) in zp::groups(&s2) {
        rt.tick();
        let hp232 = [h227];
        let mut k371 = rt.key(0x5651d2c4018ab909);
        let hs372 = rt.token(&t228);
        k371.hash(hs372);
        k371.path(&hp232);
        k371.hash(hs112);
        let s231 = match rt.look(&k371) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc235 = zp::Acc::new();
              for (h233, t234) in zp::groups(&t228) {
                rt.tick();
                let hp238 = [h233];
                let p239 = zp::cat_path(&hp232, &hp238);
                let mut k369 = rt.key(0xa7ffcd13e7038d20);
                let hs370 = rt.token(&t234);
                k369.hash(hs370);
                k369.path(&p239);
                k369.hash(hs112);
                let s237 = match rt.look(&k369) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc242 = zp::Acc::new();
                      for (h240, t241) in zp::groups(&t234) {
                        rt.tick();
                        let hp245 = [h240];
                        let p246 = zp::cat_path(&p239, &hp245);
                        let mut k367 = rt.key(0xfa361449e3668635);
                        let hs368 = rt.token(&t241);
                        k367.hash(hs368);
                        k367.path(&p246);
                        k367.hash(hs112);
                        let s244 = match rt.look(&k367) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc249 = zp::Acc::new();
                              for (h247, t248) in zp::groups(&t241) {
                                rt.tick();
                                let hp252 = [h247];
                                let p253 = zp::cat_path(&p246, &hp252);
                                let mut k365 = rt.key(0x25ec8c6f6a1c32b7);
                                let hs366 = rt.token(&t248);
                                k365.hash(hs366);
                                k365.path(&p253);
                                k365.hash(hs112);
                                let s251 = match rt.look(&k365) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc256 = zp::Acc::new();
                                      for (h254, t255) in zp::groups(&t248) {
                                        rt.tick();
                                        let hp259 = [h254];
                                        let mut k363 = rt.key(0x545edd1875cf16af);
                                        let hs364 = rt.token(&t255);
                                        k363.hash(hs364);
                                        k363.path(&hp259);
                                        k363.path(&p253);
                                        k363.hash(hs112);
                                        let s258 = match rt.look(&k363) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc262 = zp::Acc::new();
                                              for (h260, t261) in zp::groups(&t255) {
                                                rt.tick();
                                                let hp265 = [h260];
                                                let p266 = zp::cat_path(&hp259, &hp265);
                                                let mut k361 = rt.key(0xb655254126477f7e);
                                                let hs362 = rt.token(&t261);
                                                k361.hash(hs362);
                                                k361.path(&p266);
                                                k361.path(&p253);
                                                k361.hash(hs112);
                                                let s264 = match rt.look(&k361) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc269 = zp::Acc::new();
                                                for (h267, t268) in zp::groups(&t261) {
                                                rt.tick();
                                                let hp272 = [h267];
                                                let p273 = zp::cat_path(&p266, &hp272);
                                                let mut k359 = rt.key(0xaab2715f1e6fa73b);
                                                let hs360 = rt.token(&t268);
                                                k359.hash(hs360);
                                                k359.path(&p273);
                                                k359.path(&p253);
                                                k359.hash(hs112);
                                                let s271 = match rt.look(&k359) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc276 = zp::Acc::new();
                                                for (h274, t275) in zp::groups(&t268) {
                                                rt.tick();
                                                let hp279 = [h274];
                                                let p280 = zp::cat_path(&p273, &hp279);
                                                let p281 = zp::cat_path(&p253, &p280);
                                                let mut k357 = rt.key(0xb0cdf2e00bfb0234);
                                                let hs358 = rt.token(&t275);
                                                k357.hash(hs358);
                                                k357.hash(hs112);
                                                k357.path(&p281);
                                                let s278 = match rt.look(&k357) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc284 = zp::Acc::new();
                                                for (h282, t283) in zp::groups(&t275) {
                                                rt.tick();
                                                let hp287 = [h282];
                                                let mut k355 = rt.key(0x8048008ac255970f);
                                                let hs356 = rt.token(&t283);
                                                k355.hash(hs356);
                                                k355.path(&hp287);
                                                k355.hash(hs112);
                                                k355.path(&p281);
                                                let s286 = match rt.look(&k355) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc290 = zp::Acc::new();
                                                for (h288, t289) in zp::groups(&t283) {
                                                rt.tick();
                                                let hp293 = [h288];
                                                let p294 = zp::cat_path(&hp287, &hp293);
                                                let mut k353 = rt.key(0x7dbc45443f842a51);
                                                let hs354 = rt.token(&t289);
                                                k353.hash(hs354);
                                                k353.path(&p294);
                                                k353.hash(hs112);
                                                k353.path(&p281);
                                                let s292 = match rt.look(&k353) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc297 = zp::Acc::new();
                                                for (h295, t296) in zp::groups(&t289) {
                                                rt.tick();
                                                let hp300 = [h295];
                                                let p301 = zp::cat_path(&p294, &hp300);
                                                let mut k351 = rt.key(0x5de2196f4f3d0c77);
                                                let hs352 = rt.token(&t296);
                                                k351.hash(hs352);
                                                k351.hash(hs112);
                                                k351.path(&p301);
                                                k351.path(&p281);
                                                let s299 = match rt.look(&k351) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc304 = zp::Acc::new();
                                                for (h302, t303) in zp::groups(&t296) {
                                                rt.tick();
                                                let s307 = zp::unwrap(&t303, &i.k[0]);
                                                let s308 = zp::sub(&s5, &s307);
                                                let hp309 = [h302];
                                                let p310 = zp::cat_path(&p301, &hp309);
                                                let p311 = zp::cat_path(&p281, &p310);
                                                let hs344 = rt.token(&t303);
                                                let mut k349 = rt.key(0x474862b739e23b6a);
                                                let hs350 = rt.token(&s308);
                                                k349.hash(hs350);
                                                k349.hash(hs344);
                                                k349.path(&p311);
                                                let s306 = match rt.look(&k349) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc314 = zp::Acc::new();
                                                for (h312, t313) in zp::groups(&s308) {
                                                rt.tick();
                                                let hp317 = [h312];
                                                let mut k347 = rt.key(0xdebbea074a309e30);
                                                let hs348 = rt.token(&t313);
                                                k347.hash(hs348);
                                                k347.path(&hp317);
                                                k347.hash(hs344);
                                                k347.path(&p311);
                                                let s316 = match rt.look(&k347) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc320 = zp::Acc::new();
                                                for (h318, t319) in zp::groups(&t313) {
                                                rt.tick();
                                                let hp323 = [h318];
                                                let p324 = zp::cat_path(&hp317, &hp323);
                                                let mut k345 = rt.key(0xa84c08519b609a73);
                                                let hs346 = rt.token(&t319);
                                                k345.hash(hs346);
                                                k345.path(&p324);
                                                k345.hash(hs344);
                                                k345.path(&p311);
                                                let s322 = match rt.look(&k345) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc327 = zp::Acc::new();
                                                for (h325, t326) in zp::groups(&t319) {
                                                rt.tick();
                                                let hp330 = [h325];
                                                let p331 = zp::cat_path(&p324, &hp330);
                                                let mut k342 = rt.key(0xd870ec158a6ddb2a);
                                                let hs343 = rt.token(&t326);
                                                k342.hash(hs343);
                                                k342.path(&p331);
                                                k342.hash(hs344);
                                                k342.path(&p311);
                                                let s329 = match rt.look(&k342) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc334 = zp::Acc::new();
                                                for (h332, t333) in zp::groups(&t326) {
                                                rt.tick();
                                                let hp336 = [h332];
                                                let p337 = zp::cat_path(&p331, &hp336);
                                                let s338 = r0(rt, i, &p337, &i.k[0], &i.k[0]);
                                                let s339 = zp::union(&s338, &t303);
                                                let s340 = zp::wrap(&s339, &p311);
                                                let s341 = zp::wrap(&s340, &p337);
                                                acc334.add(s341);
                                                }
                                                acc334.done()
                                                    };
                                                    rt.keep(k342, &v);
                                                    v
                                                  }
                                                };
                                                acc327.add(s329);
                                                }
                                                acc327.done()
                                                    };
                                                    rt.keep(k345, &v);
                                                    v
                                                  }
                                                };
                                                acc320.add(s322);
                                                }
                                                acc320.done()
                                                    };
                                                    rt.keep(k347, &v);
                                                    v
                                                  }
                                                };
                                                acc314.add(s316);
                                                }
                                                acc314.done()
                                                    };
                                                    rt.keep(k349, &v);
                                                    v
                                                  }
                                                };
                                                acc304.add(s306);
                                                }
                                                acc304.done()
                                                    };
                                                    rt.keep(k351, &v);
                                                    v
                                                  }
                                                };
                                                acc297.add(s299);
                                                }
                                                acc297.done()
                                                    };
                                                    rt.keep(k353, &v);
                                                    v
                                                  }
                                                };
                                                acc290.add(s292);
                                                }
                                                acc290.done()
                                                    };
                                                    rt.keep(k355, &v);
                                                    v
                                                  }
                                                };
                                                acc284.add(s286);
                                                }
                                                acc284.done()
                                                    };
                                                    rt.keep(k357, &v);
                                                    v
                                                  }
                                                };
                                                acc276.add(s278);
                                                }
                                                acc276.done()
                                                    };
                                                    rt.keep(k359, &v);
                                                    v
                                                  }
                                                };
                                                acc269.add(s271);
                                                }
                                                acc269.done()
                                                    };
                                                    rt.keep(k361, &v);
                                                    v
                                                  }
                                                };
                                                acc262.add(s264);
                                              }
                                              acc262.done()
                                            };
                                            rt.keep(k363, &v);
                                            v
                                          }
                                        };
                                        acc256.add(s258);
                                      }
                                      acc256.done()
                                    };
                                    rt.keep(k365, &v);
                                    v
                                  }
                                };
                                acc249.add(s251);
                              }
                              acc249.done()
                            };
                            rt.keep(k367, &v);
                            v
                          }
                        };
                        acc242.add(s244);
                      }
                      acc242.done()
                    };
                    rt.keep(k369, &v);
                    v
                  }
                };
                acc235.add(s237);
              }
              acc235.done()
            };
            rt.keep(k371, &v);
            v
          }
        };
        acc229.add(s231);
      }
      acc229.done()
    };
    s1
}
// inputs: K 5, L 3, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "31e446b51b854136ee23", run: p0::run, consts: 5, lits: 3, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
