// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 4ceb225862128d444211
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.07"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k338 = rt.key(1);
    k338.path(a0);
    k338.path(a1);
    if let Some(v) = rt.look(&k338) {
        return v;
    }
    rt.enter();
    let s340 = zp::unwrap(&i.l[0], a0);
    let s341 = zp::unwrap(&i.l[0], a1);
    let s342 = zp::cat(&s340, &s341);
    let s343 = zp::unwrap(&i.l[1], a1);
    let s344 = zp::cat(&s340, &s343);
    let s345 = zp::unwrap(&i.l[2], a1);
    let s346 = zp::cat(&s340, &s345);
    let s347 = zp::unwrap(&i.l[1], a0);
    let s348 = zp::cat(&s347, &s341);
    let s349 = zp::cat(&s347, &s343);
    let s350 = zp::cat(&s347, &s345);
    let s351 = zp::unwrap(&i.l[2], a0);
    let s352 = zp::cat(&s351, &s341);
    let s353 = zp::cat(&s351, &s343);
    let s354 = zp::cat(&s351, &s345);
    let s355 = zp::union_all(&[&s342, &s344, &s346, &s348, &s349, &s350, &s352, &s353, &s354]);
    let s356 = zp::single(a1);
    let s357 = zp::wrap(&s356, a0);
    let s358 = zp::sub(&s355, &s357);
    let res339 = s358;
    rt.leave();
    rt.keep(k338, &res339);
    res339
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::unwrap(&i.m[0], &i.k[0]);
    let hs122 = rt.token(&s2);
    let s1 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s2) {
        rt.tick();
        let hp8 = [h3];
        let mut k133 = rt.key(0xff4f45c198cf0b4c);
        let hs134 = rt.token(&t4);
        k133.hash(hs134);
        k133.path(&hp8);
        k133.hash(hs122);
        let s7 = match rt.look(&k133) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp14 = [h9];
                let p15 = zp::cat_path(&hp8, &hp14);
                let mut k131 = rt.key(0x64db820f21843140);
                let hs132 = rt.token(&t10);
                k131.hash(hs132);
                k131.path(&p15);
                k131.hash(hs122);
                let s13 = match rt.look(&k131) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc18 = zp::Acc::new();
                      for (h16, t17) in zp::groups(&t10) {
                        rt.tick();
                        let hp21 = [h16];
                        let p22 = zp::cat_path(&p15, &hp21);
                        let mut k129 = rt.key(0xebfed0e39b4d4bdc);
                        let hs130 = rt.token(&t17);
                        k129.hash(hs130);
                        k129.path(&p22);
                        k129.hash(hs122);
                        let s20 = match rt.look(&k129) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc25 = zp::Acc::new();
                              for (h23, t24) in zp::groups(&t17) {
                                rt.tick();
                                let hp28 = [h23];
                                let p29 = zp::cat_path(&p22, &hp28);
                                let mut k127 = rt.key(0x8993e356d4452228);
                                let hs128 = rt.token(&t24);
                                k127.hash(hs128);
                                k127.path(&p29);
                                k127.hash(hs122);
                                let s27 = match rt.look(&k127) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc32 = zp::Acc::new();
                                      for (h30, t31) in zp::groups(&t24) {
                                        rt.tick();
                                        let hp35 = [h30];
                                        let mut k125 = rt.key(0x14b4313d7e4ff327);
                                        let hs126 = rt.token(&t31);
                                        k125.hash(hs126);
                                        k125.path(&hp35);
                                        k125.path(&p29);
                                        k125.hash(hs122);
                                        let s34 = match rt.look(&k125) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc38 = zp::Acc::new();
                                              for (h36, t37) in zp::groups(&t31) {
                                                rt.tick();
                                                let hp41 = [h36];
                                                let p42 = zp::cat_path(&hp35, &hp41);
                                                let mut k123 = rt.key(0x9f4128fe9c0b5245);
                                                let hs124 = rt.token(&t37);
                                                k123.hash(hs124);
                                                k123.path(&p42);
                                                k123.path(&p29);
                                                k123.hash(hs122);
                                                let s40 = match rt.look(&k123) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc45 = zp::Acc::new();
                                                for (h43, t44) in zp::groups(&t37) {
                                                rt.tick();
                                                let hp48 = [h43];
                                                let p49 = zp::cat_path(&p42, &hp48);
                                                let mut k120 = rt.key(0x7cd7a3d564bdbf3f);
                                                let hs121 = rt.token(&t44);
                                                k120.hash(hs121);
                                                k120.path(&p49);
                                                k120.path(&p29);
                                                k120.hash(hs122);
                                                let s47 = match rt.look(&k120) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc52 = zp::Acc::new();
                                                for (h50, t51) in zp::groups(&t44) {
                                                rt.tick();
                                                let hp55 = [h50];
                                                let p56 = zp::cat_path(&p49, &hp55);
                                                let s57 = r0(rt, i, &p29, &p56);
                                                let s58 = zp::inter(&s57, &s2);
                                                let s59 = zp::range(&s58, 2, 3);
                                                let p60 = zp::cat_path(&p29, &p56);
                                                let mut k87 = rt.key(0x5f14dd7daf92fb60);
                                                let hs88 = rt.token(&s59);
                                                k87.hash(hs88);
                                                k87.path(&p60);
                                                let s54 = match rt.look(&k87) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc63 = zp::Acc::new();
                                                for (h61, t62) in zp::groups(&s59) {
                                                rt.tick();
                                                let mut k85 = rt.key(0xa5fd83e9ad683811);
                                                let hs86 = rt.token(&t62);
                                                k85.hash(hs86);
                                                k85.path(&p60);
                                                let s65 = match rt.look(&k85) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc68 = zp::Acc::new();
                                                for (h66, t67) in zp::groups(&t62) {
                                                rt.tick();
                                                let mut k83 = rt.key(0x2fe332c0948de074);
                                                let hs84 = rt.token(&t67);
                                                k83.hash(hs84);
                                                k83.path(&p60);
                                                let s70 = match rt.look(&k83) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc73 = zp::Acc::new();
                                                for (h71, t72) in zp::groups(&t67) {
                                                rt.tick();
                                                let mut k81 = rt.key(0xf9161b1bc1125a6d);
                                                let hs82 = rt.token(&t72);
                                                k81.hash(hs82);
                                                k81.path(&p60);
                                                let s75 = match rt.look(&k81) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc78 = zp::Acc::new();
                                                for (h76, t77) in zp::groups(&t72) {
                                                rt.tick();
                                                let s80 = zp::single(&p60);
                                                acc78.add(s80);
                                                }
                                                acc78.done()
                                                    };
                                                    rt.keep(k81, &v);
                                                    v
                                                  }
                                                };
                                                acc73.add(s75);
                                                }
                                                acc73.done()
                                                    };
                                                    rt.keep(k83, &v);
                                                    v
                                                  }
                                                };
                                                acc68.add(s70);
                                                }
                                                acc68.done()
                                                    };
                                                    rt.keep(k85, &v);
                                                    v
                                                  }
                                                };
                                                acc63.add(s65);
                                                }
                                                acc63.done()
                                                    };
                                                    rt.keep(k87, &v);
                                                    v
                                                  }
                                                };
                                                let s90 = zp::range(&s58, 3, 4);
                                                let mut k117 = rt.key(0xda1618150dd3f012);
                                                let hs118 = rt.token(&s90);
                                                k117.hash(hs118);
                                                k117.path(&p60);
                                                let s89 = match rt.look(&k117) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc93 = zp::Acc::new();
                                                for (h91, t92) in zp::groups(&s90) {
                                                rt.tick();
                                                let mut k115 = rt.key(0x57c81b7318f42ee7);
                                                let hs116 = rt.token(&t92);
                                                k115.hash(hs116);
                                                k115.path(&p60);
                                                let s95 = match rt.look(&k115) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc98 = zp::Acc::new();
                                                for (h96, t97) in zp::groups(&t92) {
                                                rt.tick();
                                                let mut k113 = rt.key(0x52d4b59a5aec1103);
                                                let hs114 = rt.token(&t97);
                                                k113.hash(hs114);
                                                k113.path(&p60);
                                                let s100 = match rt.look(&k113) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc103 = zp::Acc::new();
                                                for (h101, t102) in zp::groups(&t97) {
                                                rt.tick();
                                                let mut k111 = rt.key(0xf9161b1bc1125a6d);
                                                let hs112 = rt.token(&t102);
                                                k111.hash(hs112);
                                                k111.path(&p60);
                                                let s105 = match rt.look(&k111) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc108 = zp::Acc::new();
                                                for (h106, t107) in zp::groups(&t102) {
                                                rt.tick();
                                                let s110 = zp::single(&p60);
                                                acc108.add(s110);
                                                }
                                                acc108.done()
                                                    };
                                                    rt.keep(k111, &v);
                                                    v
                                                  }
                                                };
                                                acc103.add(s105);
                                                }
                                                acc103.done()
                                                    };
                                                    rt.keep(k113, &v);
                                                    v
                                                  }
                                                };
                                                acc98.add(s100);
                                                }
                                                acc98.done()
                                                    };
                                                    rt.keep(k115, &v);
                                                    v
                                                  }
                                                };
                                                acc93.add(s95);
                                                }
                                                acc93.done()
                                                    };
                                                    rt.keep(k117, &v);
                                                    v
                                                  }
                                                };
                                                let s119 = zp::sub(&s54, &s89);
                                                acc52.add(s119);
                                                }
                                                acc52.done()
                                                    };
                                                    rt.keep(k120, &v);
                                                    v
                                                  }
                                                };
                                                acc45.add(s47);
                                                }
                                                acc45.done()
                                                    };
                                                    rt.keep(k123, &v);
                                                    v
                                                  }
                                                };
                                                acc38.add(s40);
                                              }
                                              acc38.done()
                                            };
                                            rt.keep(k125, &v);
                                            v
                                          }
                                        };
                                        acc32.add(s34);
                                      }
                                      acc32.done()
                                    };
                                    rt.keep(k127, &v);
                                    v
                                  }
                                };
                                acc25.add(s27);
                              }
                              acc25.done()
                            };
                            rt.keep(k129, &v);
                            v
                          }
                        };
                        acc18.add(s20);
                      }
                      acc18.done()
                    };
                    rt.keep(k131, &v);
                    v
                  }
                };
                acc11.add(s13);
              }
              acc11.done()
            };
            rt.keep(k133, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s136 = {
      let mut acc139 = zp::Acc::new();
      for (h137, t138) in zp::groups(&s2) {
        rt.tick();
        let hp142 = [h137];
        let mut k203 = rt.key(0x75695f4fe0edd939);
        let hs204 = rt.token(&t138);
        k203.hash(hs204);
        k203.path(&hp142);
        let s141 = match rt.look(&k203) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc145 = zp::Acc::new();
              for (h143, t144) in zp::groups(&t138) {
                rt.tick();
                let hp148 = [h143];
                let p149 = zp::cat_path(&hp142, &hp148);
                let mut k201 = rt.key(0x0f350fa0e3f2b19d);
                let hs202 = rt.token(&t144);
                k201.hash(hs202);
                k201.path(&p149);
                let s147 = match rt.look(&k201) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc152 = zp::Acc::new();
                      for (h150, t151) in zp::groups(&t144) {
                        rt.tick();
                        let hp155 = [h150];
                        let p156 = zp::cat_path(&p149, &hp155);
                        let mut k199 = rt.key(0xb110783684c2b289);
                        let hs200 = rt.token(&t151);
                        k199.hash(hs200);
                        k199.path(&p156);
                        let s154 = match rt.look(&k199) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc159 = zp::Acc::new();
                              for (h157, t158) in zp::groups(&t151) {
                                rt.tick();
                                let hp162 = [h157];
                                let p163 = zp::cat_path(&p156, &hp162);
                                let mut k197 = rt.key(0xe92baffb8f52c2f3);
                                let hs198 = rt.token(&t158);
                                k197.hash(hs198);
                                k197.path(&p163);
                                let s161 = match rt.look(&k197) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc166 = zp::Acc::new();
                                      for (h164, t165) in zp::groups(&t158) {
                                        rt.tick();
                                        let hp169 = [h164];
                                        let mut k195 = rt.key(0x6aab1baedeafb911);
                                        let hs196 = rt.token(&t165);
                                        k195.hash(hs196);
                                        k195.path(&hp169);
                                        k195.path(&p163);
                                        let s168 = match rt.look(&k195) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc172 = zp::Acc::new();
                                              for (h170, t171) in zp::groups(&t165) {
                                                rt.tick();
                                                let hp175 = [h170];
                                                let p176 = zp::cat_path(&hp169, &hp175);
                                                let mut k193 = rt.key(0xd5486cfdce3b86a4);
                                                let hs194 = rt.token(&t171);
                                                k193.hash(hs194);
                                                k193.path(&p176);
                                                k193.path(&p163);
                                                let s174 = match rt.look(&k193) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc179 = zp::Acc::new();
                                                for (h177, t178) in zp::groups(&t171) {
                                                rt.tick();
                                                let hp182 = [h177];
                                                let p183 = zp::cat_path(&p176, &hp182);
                                                let mut k191 = rt.key(0x86c8bd6e817260a3);
                                                let hs192 = rt.token(&t178);
                                                k191.hash(hs192);
                                                k191.path(&p183);
                                                k191.path(&p163);
                                                let s181 = match rt.look(&k191) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc186 = zp::Acc::new();
                                                for (h184, t185) in zp::groups(&t178) {
                                                rt.tick();
                                                let hp188 = [h184];
                                                let p189 = zp::cat_path(&p183, &hp188);
                                                let s190 = r0(rt, i, &p163, &p189);
                                                acc186.add(s190);
                                                }
                                                acc186.done()
                                                    };
                                                    rt.keep(k191, &v);
                                                    v
                                                  }
                                                };
                                                acc179.add(s181);
                                                }
                                                acc179.done()
                                                    };
                                                    rt.keep(k193, &v);
                                                    v
                                                  }
                                                };
                                                acc172.add(s174);
                                              }
                                              acc172.done()
                                            };
                                            rt.keep(k195, &v);
                                            v
                                          }
                                        };
                                        acc166.add(s168);
                                      }
                                      acc166.done()
                                    };
                                    rt.keep(k197, &v);
                                    v
                                  }
                                };
                                acc159.add(s161);
                              }
                              acc159.done()
                            };
                            rt.keep(k199, &v);
                            v
                          }
                        };
                        acc152.add(s154);
                      }
                      acc152.done()
                    };
                    rt.keep(k201, &v);
                    v
                  }
                };
                acc145.add(s147);
              }
              acc145.done()
            };
            rt.keep(k203, &v);
            v
          }
        };
        acc139.add(s141);
      }
      acc139.done()
    };
    let s135 = {
      let mut acc207 = zp::Acc::new();
      for (h205, t206) in zp::groups(&s136) {
        rt.tick();
        let hp210 = [h205];
        let mut k334 = rt.key(0xd255449411269c8b);
        let hs335 = rt.token(&t206);
        k334.hash(hs335);
        k334.path(&hp210);
        k334.hash(hs122);
        let s209 = match rt.look(&k334) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc213 = zp::Acc::new();
              for (h211, t212) in zp::groups(&t206) {
                rt.tick();
                let hp216 = [h211];
                let p217 = zp::cat_path(&hp210, &hp216);
                let mut k332 = rt.key(0x058128219bf447a3);
                let hs333 = rt.token(&t212);
                k332.hash(hs333);
                k332.path(&p217);
                k332.hash(hs122);
                let s215 = match rt.look(&k332) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc220 = zp::Acc::new();
                      for (h218, t219) in zp::groups(&t212) {
                        rt.tick();
                        let hp223 = [h218];
                        let p224 = zp::cat_path(&p217, &hp223);
                        let mut k330 = rt.key(0x6efbe7532931ca6b);
                        let hs331 = rt.token(&t219);
                        k330.hash(hs331);
                        k330.path(&p224);
                        k330.hash(hs122);
                        let s222 = match rt.look(&k330) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc227 = zp::Acc::new();
                              for (h225, t226) in zp::groups(&t219) {
                                rt.tick();
                                let hp230 = [h225];
                                let p231 = zp::cat_path(&p224, &hp230);
                                let mut k328 = rt.key(0x9d96a28b09962977);
                                let hs329 = rt.token(&t226);
                                k328.hash(hs329);
                                k328.path(&p231);
                                k328.hash(hs122);
                                let s229 = match rt.look(&k328) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc234 = zp::Acc::new();
                                      for (h232, t233) in zp::groups(&t226) {
                                        rt.tick();
                                        let hp237 = [h232];
                                        let mut k326 = rt.key(0xd04132f811bbda91);
                                        let hs327 = rt.token(&t233);
                                        k326.hash(hs327);
                                        k326.path(&hp237);
                                        k326.path(&p231);
                                        k326.hash(hs122);
                                        let s236 = match rt.look(&k326) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc240 = zp::Acc::new();
                                              for (h238, t239) in zp::groups(&t233) {
                                                rt.tick();
                                                let hp243 = [h238];
                                                let p244 = zp::cat_path(&hp237, &hp243);
                                                let mut k324 = rt.key(0xeb8c98e01e81cb72);
                                                let hs325 = rt.token(&t239);
                                                k324.hash(hs325);
                                                k324.path(&p244);
                                                k324.path(&p231);
                                                k324.hash(hs122);
                                                let s242 = match rt.look(&k324) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc247 = zp::Acc::new();
                                                for (h245, t246) in zp::groups(&t239) {
                                                rt.tick();
                                                let hp250 = [h245];
                                                let p251 = zp::cat_path(&p244, &hp250);
                                                let mut k322 = rt.key(0xa7b74171254ebfc5);
                                                let hs323 = rt.token(&t246);
                                                k322.hash(hs323);
                                                k322.path(&p251);
                                                k322.path(&p231);
                                                k322.hash(hs122);
                                                let s249 = match rt.look(&k322) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc254 = zp::Acc::new();
                                                for (h252, t253) in zp::groups(&t246) {
                                                rt.tick();
                                                let hp257 = [h252];
                                                let p258 = zp::cat_path(&p251, &hp257);
                                                let s259 = r0(rt, i, &p231, &p258);
                                                let s260 = zp::inter(&s259, &s2);
                                                let s261 = zp::range(&s260, 3, 4);
                                                let p262 = zp::cat_path(&p231, &p258);
                                                let mut k289 = rt.key(0x9da8a68f3e6ef5f5);
                                                let hs290 = rt.token(&s261);
                                                k289.hash(hs290);
                                                k289.path(&p262);
                                                let s256 = match rt.look(&k289) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc265 = zp::Acc::new();
                                                for (h263, t264) in zp::groups(&s261) {
                                                rt.tick();
                                                let mut k287 = rt.key(0x57c81b7318f42ee7);
                                                let hs288 = rt.token(&t264);
                                                k287.hash(hs288);
                                                k287.path(&p262);
                                                let s267 = match rt.look(&k287) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc270 = zp::Acc::new();
                                                for (h268, t269) in zp::groups(&t264) {
                                                rt.tick();
                                                let mut k285 = rt.key(0x52d4b59a5aec1103);
                                                let hs286 = rt.token(&t269);
                                                k285.hash(hs286);
                                                k285.path(&p262);
                                                let s272 = match rt.look(&k285) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc275 = zp::Acc::new();
                                                for (h273, t274) in zp::groups(&t269) {
                                                rt.tick();
                                                let mut k283 = rt.key(0xf9161b1bc1125a6d);
                                                let hs284 = rt.token(&t274);
                                                k283.hash(hs284);
                                                k283.path(&p262);
                                                let s277 = match rt.look(&k283) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc280 = zp::Acc::new();
                                                for (h278, t279) in zp::groups(&t274) {
                                                rt.tick();
                                                let s282 = zp::single(&p262);
                                                acc280.add(s282);
                                                }
                                                acc280.done()
                                                    };
                                                    rt.keep(k283, &v);
                                                    v
                                                  }
                                                };
                                                acc275.add(s277);
                                                }
                                                acc275.done()
                                                    };
                                                    rt.keep(k285, &v);
                                                    v
                                                  }
                                                };
                                                acc270.add(s272);
                                                }
                                                acc270.done()
                                                    };
                                                    rt.keep(k287, &v);
                                                    v
                                                  }
                                                };
                                                acc265.add(s267);
                                                }
                                                acc265.done()
                                                    };
                                                    rt.keep(k289, &v);
                                                    v
                                                  }
                                                };
                                                let s292 = zp::range(&s260, 4, 5);
                                                let mut k319 = rt.key(0x0f8e3c807ecb3521);
                                                let hs320 = rt.token(&s292);
                                                k319.hash(hs320);
                                                k319.path(&p262);
                                                let s291 = match rt.look(&k319) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc295 = zp::Acc::new();
                                                for (h293, t294) in zp::groups(&s292) {
                                                rt.tick();
                                                let mut k317 = rt.key(0xf1364e5e6dc28884);
                                                let hs318 = rt.token(&t294);
                                                k317.hash(hs318);
                                                k317.path(&p262);
                                                let s297 = match rt.look(&k317) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc300 = zp::Acc::new();
                                                for (h298, t299) in zp::groups(&t294) {
                                                rt.tick();
                                                let mut k315 = rt.key(0x758278a3ae5213be);
                                                let hs316 = rt.token(&t299);
                                                k315.hash(hs316);
                                                k315.path(&p262);
                                                let s302 = match rt.look(&k315) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc305 = zp::Acc::new();
                                                for (h303, t304) in zp::groups(&t299) {
                                                rt.tick();
                                                let mut k313 = rt.key(0xf9161b1bc1125a6d);
                                                let hs314 = rt.token(&t304);
                                                k313.hash(hs314);
                                                k313.path(&p262);
                                                let s307 = match rt.look(&k313) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc310 = zp::Acc::new();
                                                for (h308, t309) in zp::groups(&t304) {
                                                rt.tick();
                                                let s312 = zp::single(&p262);
                                                acc310.add(s312);
                                                }
                                                acc310.done()
                                                    };
                                                    rt.keep(k313, &v);
                                                    v
                                                  }
                                                };
                                                acc305.add(s307);
                                                }
                                                acc305.done()
                                                    };
                                                    rt.keep(k315, &v);
                                                    v
                                                  }
                                                };
                                                acc300.add(s302);
                                                }
                                                acc300.done()
                                                    };
                                                    rt.keep(k317, &v);
                                                    v
                                                  }
                                                };
                                                acc295.add(s297);
                                                }
                                                acc295.done()
                                                    };
                                                    rt.keep(k319, &v);
                                                    v
                                                  }
                                                };
                                                let s321 = zp::sub(&s256, &s291);
                                                acc254.add(s321);
                                                }
                                                acc254.done()
                                                    };
                                                    rt.keep(k322, &v);
                                                    v
                                                  }
                                                };
                                                acc247.add(s249);
                                                }
                                                acc247.done()
                                                    };
                                                    rt.keep(k324, &v);
                                                    v
                                                  }
                                                };
                                                acc240.add(s242);
                                              }
                                              acc240.done()
                                            };
                                            rt.keep(k326, &v);
                                            v
                                          }
                                        };
                                        acc234.add(s236);
                                      }
                                      acc234.done()
                                    };
                                    rt.keep(k328, &v);
                                    v
                                  }
                                };
                                acc227.add(s229);
                              }
                              acc227.done()
                            };
                            rt.keep(k330, &v);
                            v
                          }
                        };
                        acc220.add(s222);
                      }
                      acc220.done()
                    };
                    rt.keep(k332, &v);
                    v
                  }
                };
                acc213.add(s215);
              }
              acc213.done()
            };
            rt.keep(k334, &v);
            v
          }
        };
        acc207.add(s209);
      }
      acc207.done()
    };
    let s336 = zp::union(&s1, &s135);
    let s337 = zp::wrap(&s336, &i.k[0]);
    s337
}
// inputs: K 1, L 3, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "4ceb225862128d444211", run: p0::run, consts: 1, lits: 3, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
