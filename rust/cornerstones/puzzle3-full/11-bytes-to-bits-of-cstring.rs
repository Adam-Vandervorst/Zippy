// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 7b9a5af40a1d4f4bfd89
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.0.0.0.0.0.0.0"
//   K[2] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[3] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[4] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[5] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   K[6] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   K[7] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[8] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[9] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[10] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[11] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[12] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   K[13] = "0.1.1.0.0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 1 paths
//   L[6] = a literal, 2 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 2 paths
//   L[10] = a literal, 1 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 4 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k6 = rt.key(1);
    k6.path(a0);
    k6.space(rt, b0);
    if let Some(v) = rt.look(&k6) {
        return v;
    }
    rt.enter();
    let s9 = zp::res(b0, &i.l[1]);
    let p10 = zp::cat_path(a0, &i.k[1]);
    let s8 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s9) {
        rt.tick();
        let mut k15 = rt.key(0x5aadd17db96cc237);
        k15.byte(h11);
        k15.space(rt, &t12);
        k15.path(&p10);
        let r14 = match rt.look(&k15) {
          Some(v) => v,
          None => {
            let mut k71 = rt.key(0xebcbf4f6e7845714);
            let hs72 = rt.token(&t12);
            k71.hash(hs72);
            k71.path(&p10);
            let s16 = match rt.look(&k71) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc19 = zp::Acc::new();
                  for (h17, t18) in zp::groups(&t12) {
                    rt.tick();
                    let mut k21 = rt.key(0x14340b09187ba8eb);
                    k21.byte(h17);
                    k21.space(rt, &t18);
                    k21.path(&p10);
                    let r20 = match rt.look(&k21) {
                      Some(v) => v,
                      None => {
                        let mut k69 = rt.key(0x54328097c1ec4ecb);
                        let hs70 = rt.token(&t18);
                        k69.hash(hs70);
                        k69.path(&p10);
                        let s22 = match rt.look(&k69) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc25 = zp::Acc::new();
                              for (h23, t24) in zp::groups(&t18) {
                                rt.tick();
                                let mut k27 = rt.key(0xabcd7f683e13b134);
                                k27.byte(h23);
                                k27.space(rt, &t24);
                                k27.path(&p10);
                                let r26 = match rt.look(&k27) {
                                  Some(v) => v,
                                  None => {
                                    let mut k67 = rt.key(0xdc3ef9c40c8e7ca8);
                                    let hs68 = rt.token(&t24);
                                    k67.hash(hs68);
                                    k67.path(&p10);
                                    let s28 = match rt.look(&k67) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc31 = zp::Acc::new();
                                          for (h29, t30) in zp::groups(&t24) {
                                            rt.tick();
                                            let mut k33 = rt.key(0x23c1063bf3718357);
                                            k33.byte(h29);
                                            k33.space(rt, &t30);
                                            k33.path(&p10);
                                            let r32 = match rt.look(&k33) {
                                              Some(v) => v,
                                              None => {
                                                let mut k65 = rt.key(0xa567e79c1356f28b);
                                                let hs66 = rt.token(&t30);
                                                k65.hash(hs66);
                                                k65.path(&p10);
                                                let s34 = match rt.look(&k65) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc37 = zp::Acc::new();
                                                for (h35, t36) in zp::groups(&t30) {
                                                rt.tick();
                                                let mut k39 = rt.key(0x5a981863eca90d74);
                                                k39.byte(h35);
                                                k39.space(rt, &t36);
                                                k39.path(&p10);
                                                let r38 = match rt.look(&k39) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k63 = rt.key(0xd8362fa8e69e8ad4);
                                                let hs64 = rt.token(&t36);
                                                k63.hash(hs64);
                                                k63.path(&p10);
                                                let s40 = match rt.look(&k63) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc43 = zp::Acc::new();
                                                for (h41, t42) in zp::groups(&t36) {
                                                rt.tick();
                                                let mut k45 = rt.key(0x27c9d0571961752b);
                                                k45.byte(h41);
                                                k45.space(rt, &t42);
                                                k45.path(&p10);
                                                let r44 = match rt.look(&k45) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k61 = rt.key(0x2de182a3db4a6863);
                                                let hs62 = rt.token(&t42);
                                                k61.hash(hs62);
                                                k61.path(&p10);
                                                let s46 = match rt.look(&k61) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc49 = zp::Acc::new();
                                                for (h47, t48) in zp::groups(&t42) {
                                                rt.tick();
                                                let mut k51 = rt.key(0xd21e7d5c24b5979c);
                                                k51.byte(h47);
                                                k51.space(rt, &t48);
                                                k51.path(&p10);
                                                let r50 = match rt.look(&k51) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k59 = rt.key(0x649c9647b7dd5698);
                                                let hs60 = rt.token(&t48);
                                                k59.hash(hs60);
                                                k59.path(&p10);
                                                let s52 = match rt.look(&k59) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc55 = zp::Acc::new();
                                                for (h53, t54) in zp::groups(&t48) {
                                                rt.tick();
                                                let mut k57 = rt.key(0x9b6369b84822a967);
                                                k57.byte(h53);
                                                k57.space(rt, &t54);
                                                k57.path(&p10);
                                                let r56 = match rt.look(&k57) {
                                                  Some(v) => v,
                                                  None => {
                                                let s58 = r1(rt, i, &p10, &t54);
                                                let v = s58;
                                                rt.keep(k57, &v);
                                                v
                                                  }
                                                };
                                                acc55.add(r56);
                                                }
                                                acc55.done()
                                                    };
                                                    rt.keep(k59, &v);
                                                    v
                                                  }
                                                };
                                                let v = s52;
                                                rt.keep(k51, &v);
                                                v
                                                  }
                                                };
                                                acc49.add(r50);
                                                }
                                                acc49.done()
                                                    };
                                                    rt.keep(k61, &v);
                                                    v
                                                  }
                                                };
                                                let v = s46;
                                                rt.keep(k45, &v);
                                                v
                                                  }
                                                };
                                                acc43.add(r44);
                                                }
                                                acc43.done()
                                                    };
                                                    rt.keep(k63, &v);
                                                    v
                                                  }
                                                };
                                                let v = s40;
                                                rt.keep(k39, &v);
                                                v
                                                  }
                                                };
                                                acc37.add(r38);
                                                }
                                                acc37.done()
                                                    };
                                                    rt.keep(k65, &v);
                                                    v
                                                  }
                                                };
                                                let v = s34;
                                                rt.keep(k33, &v);
                                                v
                                              }
                                            };
                                            acc31.add(r32);
                                          }
                                          acc31.done()
                                        };
                                        rt.keep(k67, &v);
                                        v
                                      }
                                    };
                                    let v = s28;
                                    rt.keep(k27, &v);
                                    v
                                  }
                                };
                                acc25.add(r26);
                              }
                              acc25.done()
                            };
                            rt.keep(k69, &v);
                            v
                          }
                        };
                        let v = s22;
                        rt.keep(k21, &v);
                        v
                      }
                    };
                    acc19.add(r20);
                  }
                  acc19.done()
                };
                rt.keep(k71, &v);
                v
              }
            };
            let v = s16;
            rt.keep(k15, &v);
            v
          }
        };
        acc13.add(r14);
      }
      acc13.done()
    };
    let s74 = zp::raf(b0, &i.l[1]);
    let s73 = {
      let mut acc77 = zp::Acc::new();
      for (h75, t76) in zp::groups(&s74) {
        rt.tick();
        let mut k79 = rt.key(0xfa8e5f19683498c3);
        k79.byte(h75);
        k79.space(rt, &t76);
        k79.path(a0);
        let r78 = match rt.look(&k79) {
          Some(v) => v,
          None => {
            let hp81 = [h75];
            let mut k151 = rt.key(0x350fd2ef8946b077);
            let hs152 = rt.token(&t76);
            k151.hash(hs152);
            k151.path(&hp81);
            k151.path(a0);
            let s80 = match rt.look(&k151) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc84 = zp::Acc::new();
                  for (h82, t83) in zp::groups(&t76) {
                    rt.tick();
                    let mut k86 = rt.key(0xcaf02d1076b94f88);
                    k86.byte(h82);
                    k86.space(rt, &t83);
                    k86.path(&hp81);
                    k86.path(a0);
                    let r85 = match rt.look(&k86) {
                      Some(v) => v,
                      None => {
                        let hp88 = [h82];
                        let p89 = zp::cat_path(&hp81, &hp88);
                        let mut k149 = rt.key(0x6017bd935dc3a25a);
                        let hs150 = rt.token(&t83);
                        k149.hash(hs150);
                        k149.path(&p89);
                        k149.path(a0);
                        let s87 = match rt.look(&k149) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc92 = zp::Acc::new();
                              for (h90, t91) in zp::groups(&t83) {
                                rt.tick();
                                let mut k94 = rt.key(0x9fe8426ca23c5da5);
                                k94.byte(h90);
                                k94.space(rt, &t91);
                                k94.path(&p89);
                                k94.path(a0);
                                let r93 = match rt.look(&k94) {
                                  Some(v) => v,
                                  None => {
                                    let hp96 = [h90];
                                    let p97 = zp::cat_path(&p89, &hp96);
                                    let mut k147 = rt.key(0xafc19989af0d9b13);
                                    let hs148 = rt.token(&t91);
                                    k147.hash(hs148);
                                    k147.path(&p97);
                                    k147.path(a0);
                                    let s95 = match rt.look(&k147) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc100 = zp::Acc::new();
                                          for (h98, t99) in zp::groups(&t91) {
                                            rt.tick();
                                            let mut k102 = rt.key(0x503e667650f264ec);
                                            k102.byte(h98);
                                            k102.space(rt, &t99);
                                            k102.path(&p97);
                                            k102.path(a0);
                                            let r101 = match rt.look(&k102) {
                                              Some(v) => v,
                                              None => {
                                                let hp104 = [h98];
                                                let p105 = zp::cat_path(&p97, &hp104);
                                                let mut k145 = rt.key(0x3d61570e3a03256c);
                                                let hs146 = rt.token(&t99);
                                                k145.hash(hs146);
                                                k145.path(&p105);
                                                k145.path(a0);
                                                let s103 = match rt.look(&k145) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc108 = zp::Acc::new();
                                                for (h106, t107) in zp::groups(&t99) {
                                                rt.tick();
                                                let mut k110 = rt.key(0xc29ea8f1c5fcda93);
                                                k110.byte(h106);
                                                k110.space(rt, &t107);
                                                k110.path(&p105);
                                                k110.path(a0);
                                                let r109 = match rt.look(&k110) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp112 = [h106];
                                                let p113 = zp::cat_path(&p105, &hp112);
                                                let mut k143 = rt.key(0xe9431bb9f84aa341);
                                                let hs144 = rt.token(&t107);
                                                k143.hash(hs144);
                                                k143.path(&p113);
                                                k143.path(a0);
                                                let s111 = match rt.look(&k143) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc116 = zp::Acc::new();
                                                for (h114, t115) in zp::groups(&t107) {
                                                rt.tick();
                                                let mut k118 = rt.key(0x16bce44607b55cbe);
                                                k118.byte(h114);
                                                k118.space(rt, &t115);
                                                k118.path(&p113);
                                                k118.path(a0);
                                                let r117 = match rt.look(&k118) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp120 = [h114];
                                                let p121 = zp::cat_path(&p113, &hp120);
                                                let mut k141 = rt.key(0x8bef2b8358ce8dde);
                                                let hs142 = rt.token(&t115);
                                                k141.hash(hs142);
                                                k141.path(&p121);
                                                k141.path(a0);
                                                let s119 = match rt.look(&k141) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc124 = zp::Acc::new();
                                                for (h122, t123) in zp::groups(&t115) {
                                                rt.tick();
                                                let mut k126 = rt.key(0x7410d47ca7317221);
                                                k126.byte(h122);
                                                k126.space(rt, &t123);
                                                k126.path(&p121);
                                                k126.path(a0);
                                                let r125 = match rt.look(&k126) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp128 = [h122];
                                                let p129 = zp::cat_path(&p121, &hp128);
                                                let mut k139 = rt.key(0x9c3bb2e993c72d4f);
                                                let hs140 = rt.token(&t123);
                                                k139.hash(hs140);
                                                k139.path(&p129);
                                                k139.path(a0);
                                                let s127 = match rt.look(&k139) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc132 = zp::Acc::new();
                                                for (h130, t131) in zp::groups(&t123) {
                                                rt.tick();
                                                let mut k134 = rt.key(0x63c44d166c38d2b0);
                                                k134.byte(h130);
                                                k134.space(rt, &t131);
                                                k134.path(&p129);
                                                k134.path(a0);
                                                let r133 = match rt.look(&k134) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp135 = [h130];
                                                let p136 = zp::cat_path(&p129, &hp135);
                                                let p137 = zp::cat_path(a0, &p136);
                                                let s138 = r0(rt, i, &p137, &t131);
                                                let v = s138;
                                                rt.keep(k134, &v);
                                                v
                                                  }
                                                };
                                                acc132.add(r133);
                                                }
                                                acc132.done()
                                                    };
                                                    rt.keep(k139, &v);
                                                    v
                                                  }
                                                };
                                                let v = s127;
                                                rt.keep(k126, &v);
                                                v
                                                  }
                                                };
                                                acc124.add(r125);
                                                }
                                                acc124.done()
                                                    };
                                                    rt.keep(k141, &v);
                                                    v
                                                  }
                                                };
                                                let v = s119;
                                                rt.keep(k118, &v);
                                                v
                                                  }
                                                };
                                                acc116.add(r117);
                                                }
                                                acc116.done()
                                                    };
                                                    rt.keep(k143, &v);
                                                    v
                                                  }
                                                };
                                                let v = s111;
                                                rt.keep(k110, &v);
                                                v
                                                  }
                                                };
                                                acc108.add(r109);
                                                }
                                                acc108.done()
                                                    };
                                                    rt.keep(k145, &v);
                                                    v
                                                  }
                                                };
                                                let v = s103;
                                                rt.keep(k102, &v);
                                                v
                                              }
                                            };
                                            acc100.add(r101);
                                          }
                                          acc100.done()
                                        };
                                        rt.keep(k147, &v);
                                        v
                                      }
                                    };
                                    let v = s95;
                                    rt.keep(k94, &v);
                                    v
                                  }
                                };
                                acc92.add(r93);
                              }
                              acc92.done()
                            };
                            rt.keep(k149, &v);
                            v
                          }
                        };
                        let v = s87;
                        rt.keep(k86, &v);
                        v
                      }
                    };
                    acc84.add(r85);
                  }
                  acc84.done()
                };
                rt.keep(k151, &v);
                v
              }
            };
            let v = s80;
            rt.keep(k79, &v);
            v
          }
        };
        acc77.add(r78);
      }
      acc77.done()
    };
    let s153 = zp::union(&s8, &s73);
    let res7 = s153;
    rt.leave();
    rt.keep(k6, &res7);
    res7
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k154 = rt.key(2);
    k154.path(a0);
    k154.space(rt, b0);
    if let Some(v) = rt.look(&k154) {
        return v;
    }
    rt.enter();
    let s156 = r2(rt, i, &i.k[0], a0, b0);
    let res155 = s156;
    rt.leave();
    rt.keep(k154, &res155);
    res155
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k157 = rt.key(3);
    k157.path(a0);
    k157.path(a1);
    k157.space(rt, b0);
    if let Some(v) = rt.look(&k157) {
        return v;
    }
    rt.enter();
    let s160 = zp::res(b0, &i.l[1]);
    let p161 = zp::cat_path(a0, &i.k[1]);
    let s159 = {
      let mut acc164 = zp::Acc::new();
      for (h162, t163) in zp::groups(&s160) {
        rt.tick();
        let mut k166 = rt.key(0x1893748b30873ef0);
        k166.byte(h162);
        k166.space(rt, &t163);
        k166.path(&p161);
        k166.path(a1);
        let r165 = match rt.look(&k166) {
          Some(v) => v,
          None => {
            let mut k222 = rt.key(0xb080ab6f9a5aec4e);
            let hs223 = rt.token(&t163);
            k222.hash(hs223);
            k222.path(&p161);
            k222.path(a1);
            let s167 = match rt.look(&k222) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc170 = zp::Acc::new();
                  for (h168, t169) in zp::groups(&t163) {
                    rt.tick();
                    let mut k172 = rt.key(0x4f7f549065a513b1);
                    k172.byte(h168);
                    k172.space(rt, &t169);
                    k172.path(&p161);
                    k172.path(a1);
                    let r171 = match rt.look(&k172) {
                      Some(v) => v,
                      None => {
                        let mut k220 = rt.key(0xf90ea384ce5a402f);
                        let hs221 = rt.token(&t169);
                        k220.hash(hs221);
                        k220.path(&p161);
                        k220.path(a1);
                        let s173 = match rt.look(&k220) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc176 = zp::Acc::new();
                              for (h174, t175) in zp::groups(&t169) {
                                rt.tick();
                                let mut k178 = rt.key(0x06f15c7b31a5bfd0);
                                k178.byte(h174);
                                k178.space(rt, &t175);
                                k178.path(&p161);
                                k178.path(a1);
                                let r177 = match rt.look(&k178) {
                                  Some(v) => v,
                                  None => {
                                    let mut k218 = rt.key(0xbfcd3b60910a23d6);
                                    let hs219 = rt.token(&t175);
                                    k218.hash(hs219);
                                    k218.path(&p161);
                                    k218.path(a1);
                                    let s179 = match rt.look(&k218) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc182 = zp::Acc::new();
                                          for (h180, t181) in zp::groups(&t175) {
                                            rt.tick();
                                            let mut k184 = rt.key(0x4032c49f6ef5dc29);
                                            k184.byte(h180);
                                            k184.space(rt, &t181);
                                            k184.path(&p161);
                                            k184.path(a1);
                                            let r183 = match rt.look(&k184) {
                                              Some(v) => v,
                                              None => {
                                                let mut k216 = rt.key(0x43bde78c78c68492);
                                                let hs217 = rt.token(&t181);
                                                k216.hash(hs217);
                                                k216.path(&p161);
                                                k216.path(a1);
                                                let s185 = match rt.look(&k216) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc188 = zp::Acc::new();
                                                for (h186, t187) in zp::groups(&t181) {
                                                rt.tick();
                                                let mut k190 = rt.key(0xbc42187387397b6d);
                                                k190.byte(h186);
                                                k190.space(rt, &t187);
                                                k190.path(&p161);
                                                k190.path(a1);
                                                let r189 = match rt.look(&k190) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k214 = rt.key(0x3a139b944a32e15c);
                                                let hs215 = rt.token(&t187);
                                                k214.hash(hs215);
                                                k214.path(&p161);
                                                k214.path(a1);
                                                let s191 = match rt.look(&k214) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc194 = zp::Acc::new();
                                                for (h192, t193) in zp::groups(&t187) {
                                                rt.tick();
                                                let mut k196 = rt.key(0xc5ec646bb5cd1ea3);
                                                k196.byte(h192);
                                                k196.space(rt, &t193);
                                                k196.path(&p161);
                                                k196.path(a1);
                                                let r195 = match rt.look(&k196) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k212 = rt.key(0xea2c59984bbd5c54);
                                                let hs213 = rt.token(&t193);
                                                k212.hash(hs213);
                                                k212.path(&p161);
                                                k212.path(a1);
                                                let s197 = match rt.look(&k212) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc200 = zp::Acc::new();
                                                for (h198, t199) in zp::groups(&t193) {
                                                rt.tick();
                                                let mut k202 = rt.key(0x15d3a667b442a3ab);
                                                k202.byte(h198);
                                                k202.space(rt, &t199);
                                                k202.path(&p161);
                                                k202.path(a1);
                                                let r201 = match rt.look(&k202) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k210 = rt.key(0xa5acee4ceab4e21a);
                                                let hs211 = rt.token(&t199);
                                                k210.hash(hs211);
                                                k210.path(&p161);
                                                k210.path(a1);
                                                let s203 = match rt.look(&k210) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc206 = zp::Acc::new();
                                                for (h204, t205) in zp::groups(&t199) {
                                                rt.tick();
                                                let mut k208 = rt.key(0x5a5311b3154b1de5);
                                                k208.byte(h204);
                                                k208.space(rt, &t205);
                                                k208.path(&p161);
                                                k208.path(a1);
                                                let r207 = match rt.look(&k208) {
                                                  Some(v) => v,
                                                  None => {
                                                let s209 = r3(rt, i, &p161, a1, &t205);
                                                let v = s209;
                                                rt.keep(k208, &v);
                                                v
                                                  }
                                                };
                                                acc206.add(r207);
                                                }
                                                acc206.done()
                                                    };
                                                    rt.keep(k210, &v);
                                                    v
                                                  }
                                                };
                                                let v = s203;
                                                rt.keep(k202, &v);
                                                v
                                                  }
                                                };
                                                acc200.add(r201);
                                                }
                                                acc200.done()
                                                    };
                                                    rt.keep(k212, &v);
                                                    v
                                                  }
                                                };
                                                let v = s197;
                                                rt.keep(k196, &v);
                                                v
                                                  }
                                                };
                                                acc194.add(r195);
                                                }
                                                acc194.done()
                                                    };
                                                    rt.keep(k214, &v);
                                                    v
                                                  }
                                                };
                                                let v = s191;
                                                rt.keep(k190, &v);
                                                v
                                                  }
                                                };
                                                acc188.add(r189);
                                                }
                                                acc188.done()
                                                    };
                                                    rt.keep(k216, &v);
                                                    v
                                                  }
                                                };
                                                let v = s185;
                                                rt.keep(k184, &v);
                                                v
                                              }
                                            };
                                            acc182.add(r183);
                                          }
                                          acc182.done()
                                        };
                                        rt.keep(k218, &v);
                                        v
                                      }
                                    };
                                    let v = s179;
                                    rt.keep(k178, &v);
                                    v
                                  }
                                };
                                acc176.add(r177);
                              }
                              acc176.done()
                            };
                            rt.keep(k220, &v);
                            v
                          }
                        };
                        let v = s173;
                        rt.keep(k172, &v);
                        v
                      }
                    };
                    acc170.add(r171);
                  }
                  acc170.done()
                };
                rt.keep(k222, &v);
                v
              }
            };
            let v = s167;
            rt.keep(k166, &v);
            v
          }
        };
        acc164.add(r165);
      }
      acc164.done()
    };
    let s225 = zp::raf(b0, &i.l[1]);
    let s224 = {
      let mut acc228 = zp::Acc::new();
      for (h226, t227) in zp::groups(&s225) {
        rt.tick();
        let mut k230 = rt.key(0x29c2bd3d5ab15ff9);
        k230.byte(h226);
        k230.space(rt, &t227);
        k230.path(a0);
        k230.path(a1);
        let r229 = match rt.look(&k230) {
          Some(v) => v,
          None => {
            let hp232 = [h226];
            let mut k302 = rt.key(0x7682d6add6aa6659);
            let hs303 = rt.token(&t227);
            k302.hash(hs303);
            k302.path(&hp232);
            k302.path(a0);
            k302.path(a1);
            let s231 = match rt.look(&k302) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc235 = zp::Acc::new();
                  for (h233, t234) in zp::groups(&t227) {
                    rt.tick();
                    let mut k237 = rt.key(0x897d2952295599a6);
                    k237.byte(h233);
                    k237.space(rt, &t234);
                    k237.path(&hp232);
                    k237.path(a0);
                    k237.path(a1);
                    let r236 = match rt.look(&k237) {
                      Some(v) => v,
                      None => {
                        let hp239 = [h233];
                        let p240 = zp::cat_path(&hp232, &hp239);
                        let mut k300 = rt.key(0x25894f7043cc3d25);
                        let hs301 = rt.token(&t234);
                        k300.hash(hs301);
                        k300.path(&p240);
                        k300.path(a0);
                        k300.path(a1);
                        let s238 = match rt.look(&k300) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc243 = zp::Acc::new();
                              for (h241, t242) in zp::groups(&t234) {
                                rt.tick();
                                let mut k245 = rt.key(0xda76b08fbc33c2da);
                                k245.byte(h241);
                                k245.space(rt, &t242);
                                k245.path(&p240);
                                k245.path(a0);
                                k245.path(a1);
                                let r244 = match rt.look(&k245) {
                                  Some(v) => v,
                                  None => {
                                    let hp247 = [h241];
                                    let p248 = zp::cat_path(&p240, &hp247);
                                    let mut k298 = rt.key(0x278fbbd339dcf0c9);
                                    let hs299 = rt.token(&t242);
                                    k298.hash(hs299);
                                    k298.path(&p248);
                                    k298.path(a0);
                                    k298.path(a1);
                                    let s246 = match rt.look(&k298) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc251 = zp::Acc::new();
                                          for (h249, t250) in zp::groups(&t242) {
                                            rt.tick();
                                            let mut k253 = rt.key(0xd870442cc6230f36);
                                            k253.byte(h249);
                                            k253.space(rt, &t250);
                                            k253.path(&p248);
                                            k253.path(a0);
                                            k253.path(a1);
                                            let r252 = match rt.look(&k253) {
                                              Some(v) => v,
                                              None => {
                                                let hp255 = [h249];
                                                let p256 = zp::cat_path(&p248, &hp255);
                                                let mut k296 = rt.key(0xff3bf738f8f09663);
                                                let hs297 = rt.token(&t250);
                                                k296.hash(hs297);
                                                k296.path(&p256);
                                                k296.path(a0);
                                                k296.path(a1);
                                                let s254 = match rt.look(&k296) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc259 = zp::Acc::new();
                                                for (h257, t258) in zp::groups(&t250) {
                                                rt.tick();
                                                let mut k261 = rt.key(0x00c408c7070f699c);
                                                k261.byte(h257);
                                                k261.space(rt, &t258);
                                                k261.path(&p256);
                                                k261.path(a0);
                                                k261.path(a1);
                                                let r260 = match rt.look(&k261) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp263 = [h257];
                                                let p264 = zp::cat_path(&p256, &hp263);
                                                let mut k294 = rt.key(0x75b25f727d8b027b);
                                                let hs295 = rt.token(&t258);
                                                k294.hash(hs295);
                                                k294.path(&p264);
                                                k294.path(a0);
                                                k294.path(a1);
                                                let s262 = match rt.look(&k294) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc267 = zp::Acc::new();
                                                for (h265, t266) in zp::groups(&t258) {
                                                rt.tick();
                                                let mut k269 = rt.key(0x8a4da08d8274fd84);
                                                k269.byte(h265);
                                                k269.space(rt, &t266);
                                                k269.path(&p264);
                                                k269.path(a0);
                                                k269.path(a1);
                                                let r268 = match rt.look(&k269) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp271 = [h265];
                                                let p272 = zp::cat_path(&p264, &hp271);
                                                let mut k292 = rt.key(0x89c517643ae38461);
                                                let hs293 = rt.token(&t266);
                                                k292.hash(hs293);
                                                k292.path(&p272);
                                                k292.path(a0);
                                                k292.path(a1);
                                                let s270 = match rt.look(&k292) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc275 = zp::Acc::new();
                                                for (h273, t274) in zp::groups(&t266) {
                                                rt.tick();
                                                let mut k277 = rt.key(0x763ae89bc51c7b9e);
                                                k277.byte(h273);
                                                k277.space(rt, &t274);
                                                k277.path(&p272);
                                                k277.path(a0);
                                                k277.path(a1);
                                                let r276 = match rt.look(&k277) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp279 = [h273];
                                                let p280 = zp::cat_path(&p272, &hp279);
                                                let mut k290 = rt.key(0x4f38b875403ca44a);
                                                let hs291 = rt.token(&t274);
                                                k290.hash(hs291);
                                                k290.path(&p280);
                                                k290.path(a0);
                                                k290.path(a1);
                                                let s278 = match rt.look(&k290) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc283 = zp::Acc::new();
                                                for (h281, t282) in zp::groups(&t274) {
                                                rt.tick();
                                                let mut k285 = rt.key(0xb0c7478abfc35bb5);
                                                k285.byte(h281);
                                                k285.space(rt, &t282);
                                                k285.path(&p280);
                                                k285.path(a0);
                                                k285.path(a1);
                                                let r284 = match rt.look(&k285) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp286 = [h281];
                                                let p287 = zp::cat_path(&p280, &hp286);
                                                let p288 = zp::cat_path(a0, &p287);
                                                let s289 = r2(rt, i, &p288, a1, &t282);
                                                let v = s289;
                                                rt.keep(k285, &v);
                                                v
                                                  }
                                                };
                                                acc283.add(r284);
                                                }
                                                acc283.done()
                                                    };
                                                    rt.keep(k290, &v);
                                                    v
                                                  }
                                                };
                                                let v = s278;
                                                rt.keep(k277, &v);
                                                v
                                                  }
                                                };
                                                acc275.add(r276);
                                                }
                                                acc275.done()
                                                    };
                                                    rt.keep(k292, &v);
                                                    v
                                                  }
                                                };
                                                let v = s270;
                                                rt.keep(k269, &v);
                                                v
                                                  }
                                                };
                                                acc267.add(r268);
                                                }
                                                acc267.done()
                                                    };
                                                    rt.keep(k294, &v);
                                                    v
                                                  }
                                                };
                                                let v = s262;
                                                rt.keep(k261, &v);
                                                v
                                                  }
                                                };
                                                acc259.add(r260);
                                                }
                                                acc259.done()
                                                    };
                                                    rt.keep(k296, &v);
                                                    v
                                                  }
                                                };
                                                let v = s254;
                                                rt.keep(k253, &v);
                                                v
                                              }
                                            };
                                            acc251.add(r252);
                                          }
                                          acc251.done()
                                        };
                                        rt.keep(k298, &v);
                                        v
                                      }
                                    };
                                    let v = s246;
                                    rt.keep(k245, &v);
                                    v
                                  }
                                };
                                acc243.add(r244);
                              }
                              acc243.done()
                            };
                            rt.keep(k300, &v);
                            v
                          }
                        };
                        let v = s238;
                        rt.keep(k237, &v);
                        v
                      }
                    };
                    acc235.add(r236);
                  }
                  acc235.done()
                };
                rt.keep(k302, &v);
                v
              }
            };
            let v = s231;
            rt.keep(k230, &v);
            v
          }
        };
        acc228.add(r229);
      }
      acc228.done()
    };
    let s304 = zp::union(&s159, &s224);
    let res158 = s304;
    rt.leave();
    rt.keep(k157, &res158);
    res158
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k305 = rt.key(4);
    k305.path(a0);
    k305.path(a1);
    k305.space(rt, b0);
    if let Some(v) = rt.look(&k305) {
        return v;
    }
    rt.enter();
    let s307 = r4(rt, i, &i.k[0], a0, a1, b0);
    let res306 = s307;
    rt.leave();
    rt.keep(k305, &res306);
    res306
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k308 = rt.key(5);
    k308.path(a0);
    k308.path(a1);
    k308.path(a2);
    k308.space(rt, b0);
    if let Some(v) = rt.look(&k308) {
        return v;
    }
    rt.enter();
    let s311 = zp::res(b0, &i.l[1]);
    let p312 = zp::cat_path(a0, &i.k[1]);
    let s310 = {
      let mut acc315 = zp::Acc::new();
      for (h313, t314) in zp::groups(&s311) {
        rt.tick();
        let mut k317 = rt.key(0xaf82cca29d8629a1);
        k317.byte(h313);
        k317.space(rt, &t314);
        k317.path(&p312);
        k317.path(a1);
        k317.path(a2);
        let r316 = match rt.look(&k317) {
          Some(v) => v,
          None => {
            let mut k373 = rt.key(0xada298c2ecde8586);
            let hs374 = rt.token(&t314);
            k373.hash(hs374);
            k373.path(&p312);
            k373.path(a1);
            k373.path(a2);
            let s318 = match rt.look(&k373) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc321 = zp::Acc::new();
                  for (h319, t320) in zp::groups(&t314) {
                    rt.tick();
                    let mut k323 = rt.key(0x525d673d13217a79);
                    k323.byte(h319);
                    k323.space(rt, &t320);
                    k323.path(&p312);
                    k323.path(a1);
                    k323.path(a2);
                    let r322 = match rt.look(&k323) {
                      Some(v) => v,
                      None => {
                        let mut k371 = rt.key(0x3eaaab2c750c4c07);
                        let hs372 = rt.token(&t320);
                        k371.hash(hs372);
                        k371.path(&p312);
                        k371.path(a1);
                        k371.path(a2);
                        let s324 = match rt.look(&k371) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc327 = zp::Acc::new();
                              for (h325, t326) in zp::groups(&t320) {
                                rt.tick();
                                let mut k329 = rt.key(0xc15554d38af3b3f8);
                                k329.byte(h325);
                                k329.space(rt, &t326);
                                k329.path(&p312);
                                k329.path(a1);
                                k329.path(a2);
                                let r328 = match rt.look(&k329) {
                                  Some(v) => v,
                                  None => {
                                    let mut k369 = rt.key(0x7e5ecd0271af34be);
                                    let hs370 = rt.token(&t326);
                                    k369.hash(hs370);
                                    k369.path(&p312);
                                    k369.path(a1);
                                    k369.path(a2);
                                    let s330 = match rt.look(&k369) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc333 = zp::Acc::new();
                                          for (h331, t332) in zp::groups(&t326) {
                                            rt.tick();
                                            let mut k335 = rt.key(0x81a132fd8e50cb41);
                                            k335.byte(h331);
                                            k335.space(rt, &t332);
                                            k335.path(&p312);
                                            k335.path(a1);
                                            k335.path(a2);
                                            let r334 = match rt.look(&k335) {
                                              Some(v) => v,
                                              None => {
                                                let mut k367 = rt.key(0x0abe646cc612f7f2);
                                                let hs368 = rt.token(&t332);
                                                k367.hash(hs368);
                                                k367.path(&p312);
                                                k367.path(a1);
                                                k367.path(a2);
                                                let s336 = match rt.look(&k367) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc339 = zp::Acc::new();
                                                for (h337, t338) in zp::groups(&t332) {
                                                rt.tick();
                                                let mut k341 = rt.key(0xf5419b9339ed080d);
                                                k341.byte(h337);
                                                k341.space(rt, &t338);
                                                k341.path(&p312);
                                                k341.path(a1);
                                                k341.path(a2);
                                                let r340 = match rt.look(&k341) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k365 = rt.key(0xdcc475eb150053e4);
                                                let hs366 = rt.token(&t338);
                                                k365.hash(hs366);
                                                k365.path(&p312);
                                                k365.path(a1);
                                                k365.path(a2);
                                                let s342 = match rt.look(&k365) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc345 = zp::Acc::new();
                                                for (h343, t344) in zp::groups(&t338) {
                                                rt.tick();
                                                let mut k347 = rt.key(0x233b8a14eaffac1b);
                                                k347.byte(h343);
                                                k347.space(rt, &t344);
                                                k347.path(&p312);
                                                k347.path(a1);
                                                k347.path(a2);
                                                let r346 = match rt.look(&k347) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k363 = rt.key(0xf0d0e0e3f45c91b4);
                                                let hs364 = rt.token(&t344);
                                                k363.hash(hs364);
                                                k363.path(&p312);
                                                k363.path(a1);
                                                k363.path(a2);
                                                let s348 = match rt.look(&k363) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc351 = zp::Acc::new();
                                                for (h349, t350) in zp::groups(&t344) {
                                                rt.tick();
                                                let mut k353 = rt.key(0x0f2f1f1c0ba36e4b);
                                                k353.byte(h349);
                                                k353.space(rt, &t350);
                                                k353.path(&p312);
                                                k353.path(a1);
                                                k353.path(a2);
                                                let r352 = match rt.look(&k353) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k361 = rt.key(0x871f93638a1ba902);
                                                let hs362 = rt.token(&t350);
                                                k361.hash(hs362);
                                                k361.path(&p312);
                                                k361.path(a1);
                                                k361.path(a2);
                                                let s354 = match rt.look(&k361) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc357 = zp::Acc::new();
                                                for (h355, t356) in zp::groups(&t350) {
                                                rt.tick();
                                                let mut k359 = rt.key(0x78e06c9c75e456fd);
                                                k359.byte(h355);
                                                k359.space(rt, &t356);
                                                k359.path(&p312);
                                                k359.path(a1);
                                                k359.path(a2);
                                                let r358 = match rt.look(&k359) {
                                                  Some(v) => v,
                                                  None => {
                                                let s360 = r5(rt, i, &p312, a1, a2, &t356);
                                                let v = s360;
                                                rt.keep(k359, &v);
                                                v
                                                  }
                                                };
                                                acc357.add(r358);
                                                }
                                                acc357.done()
                                                    };
                                                    rt.keep(k361, &v);
                                                    v
                                                  }
                                                };
                                                let v = s354;
                                                rt.keep(k353, &v);
                                                v
                                                  }
                                                };
                                                acc351.add(r352);
                                                }
                                                acc351.done()
                                                    };
                                                    rt.keep(k363, &v);
                                                    v
                                                  }
                                                };
                                                let v = s348;
                                                rt.keep(k347, &v);
                                                v
                                                  }
                                                };
                                                acc345.add(r346);
                                                }
                                                acc345.done()
                                                    };
                                                    rt.keep(k365, &v);
                                                    v
                                                  }
                                                };
                                                let v = s342;
                                                rt.keep(k341, &v);
                                                v
                                                  }
                                                };
                                                acc339.add(r340);
                                                }
                                                acc339.done()
                                                    };
                                                    rt.keep(k367, &v);
                                                    v
                                                  }
                                                };
                                                let v = s336;
                                                rt.keep(k335, &v);
                                                v
                                              }
                                            };
                                            acc333.add(r334);
                                          }
                                          acc333.done()
                                        };
                                        rt.keep(k369, &v);
                                        v
                                      }
                                    };
                                    let v = s330;
                                    rt.keep(k329, &v);
                                    v
                                  }
                                };
                                acc327.add(r328);
                              }
                              acc327.done()
                            };
                            rt.keep(k371, &v);
                            v
                          }
                        };
                        let v = s324;
                        rt.keep(k323, &v);
                        v
                      }
                    };
                    acc321.add(r322);
                  }
                  acc321.done()
                };
                rt.keep(k373, &v);
                v
              }
            };
            let v = s318;
            rt.keep(k317, &v);
            v
          }
        };
        acc315.add(r316);
      }
      acc315.done()
    };
    let s376 = zp::raf(b0, &i.l[1]);
    let s375 = {
      let mut acc379 = zp::Acc::new();
      for (h377, t378) in zp::groups(&s376) {
        rt.tick();
        let mut k381 = rt.key(0x3b79e8d941865f6c);
        k381.byte(h377);
        k381.space(rt, &t378);
        k381.path(a0);
        k381.path(a1);
        k381.path(a2);
        let r380 = match rt.look(&k381) {
          Some(v) => v,
          None => {
            let hp383 = [h377];
            let mut k453 = rt.key(0x0ca46ea1720d7c79);
            let hs454 = rt.token(&t378);
            k453.hash(hs454);
            k453.path(&hp383);
            k453.path(a0);
            k453.path(a1);
            k453.path(a2);
            let s382 = match rt.look(&k453) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc386 = zp::Acc::new();
                  for (h384, t385) in zp::groups(&t378) {
                    rt.tick();
                    let mut k388 = rt.key(0xf35b915e8df28386);
                    k388.byte(h384);
                    k388.space(rt, &t385);
                    k388.path(&hp383);
                    k388.path(a0);
                    k388.path(a1);
                    k388.path(a2);
                    let r387 = match rt.look(&k388) {
                      Some(v) => v,
                      None => {
                        let hp390 = [h384];
                        let p391 = zp::cat_path(&hp383, &hp390);
                        let mut k451 = rt.key(0xfa6761f2626540d7);
                        let hs452 = rt.token(&t385);
                        k451.hash(hs452);
                        k451.path(&p391);
                        k451.path(a0);
                        k451.path(a1);
                        k451.path(a2);
                        let s389 = match rt.look(&k451) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc394 = zp::Acc::new();
                              for (h392, t393) in zp::groups(&t385) {
                                rt.tick();
                                let mut k396 = rt.key(0x05989e0d9d9abf28);
                                k396.byte(h392);
                                k396.space(rt, &t393);
                                k396.path(&p391);
                                k396.path(a0);
                                k396.path(a1);
                                k396.path(a2);
                                let r395 = match rt.look(&k396) {
                                  Some(v) => v,
                                  None => {
                                    let hp398 = [h392];
                                    let p399 = zp::cat_path(&p391, &hp398);
                                    let mut k449 = rt.key(0xd335762eb68fd191);
                                    let hs450 = rt.token(&t393);
                                    k449.hash(hs450);
                                    k449.path(&p399);
                                    k449.path(a0);
                                    k449.path(a1);
                                    k449.path(a2);
                                    let s397 = match rt.look(&k449) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc402 = zp::Acc::new();
                                          for (h400, t401) in zp::groups(&t393) {
                                            rt.tick();
                                            let mut k404 = rt.key(0x2cca89d149702e6e);
                                            k404.byte(h400);
                                            k404.space(rt, &t401);
                                            k404.path(&p399);
                                            k404.path(a0);
                                            k404.path(a1);
                                            k404.path(a2);
                                            let r403 = match rt.look(&k404) {
                                              Some(v) => v,
                                              None => {
                                                let hp406 = [h400];
                                                let p407 = zp::cat_path(&p399, &hp406);
                                                let mut k447 = rt.key(0xafc3fe94e47141fd);
                                                let hs448 = rt.token(&t401);
                                                k447.hash(hs448);
                                                k447.path(&p407);
                                                k447.path(a0);
                                                k447.path(a1);
                                                k447.path(a2);
                                                let s405 = match rt.look(&k447) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc410 = zp::Acc::new();
                                                for (h408, t409) in zp::groups(&t401) {
                                                rt.tick();
                                                let mut k412 = rt.key(0x503c016b1b8ebe02);
                                                k412.byte(h408);
                                                k412.space(rt, &t409);
                                                k412.path(&p407);
                                                k412.path(a0);
                                                k412.path(a1);
                                                k412.path(a2);
                                                let r411 = match rt.look(&k412) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp414 = [h408];
                                                let p415 = zp::cat_path(&p407, &hp414);
                                                let mut k445 = rt.key(0x756947cd6e8aa93b);
                                                let hs446 = rt.token(&t409);
                                                k445.hash(hs446);
                                                k445.path(&p415);
                                                k445.path(a0);
                                                k445.path(a1);
                                                k445.path(a2);
                                                let s413 = match rt.look(&k445) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc418 = zp::Acc::new();
                                                for (h416, t417) in zp::groups(&t409) {
                                                rt.tick();
                                                let mut k420 = rt.key(0x8a96b832917556c4);
                                                k420.byte(h416);
                                                k420.space(rt, &t417);
                                                k420.path(&p415);
                                                k420.path(a0);
                                                k420.path(a1);
                                                k420.path(a2);
                                                let r419 = match rt.look(&k420) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp422 = [h416];
                                                let p423 = zp::cat_path(&p415, &hp422);
                                                let mut k443 = rt.key(0xae110a035928dca3);
                                                let hs444 = rt.token(&t417);
                                                k443.hash(hs444);
                                                k443.path(&p423);
                                                k443.path(a0);
                                                k443.path(a1);
                                                k443.path(a2);
                                                let s421 = match rt.look(&k443) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc426 = zp::Acc::new();
                                                for (h424, t425) in zp::groups(&t417) {
                                                rt.tick();
                                                let mut k428 = rt.key(0x51eef5fca6d7235c);
                                                k428.byte(h424);
                                                k428.space(rt, &t425);
                                                k428.path(&p423);
                                                k428.path(a0);
                                                k428.path(a1);
                                                k428.path(a2);
                                                let r427 = match rt.look(&k428) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp430 = [h424];
                                                let p431 = zp::cat_path(&p423, &hp430);
                                                let mut k441 = rt.key(0xf49e6c9bc2e649aa);
                                                let hs442 = rt.token(&t425);
                                                k441.hash(hs442);
                                                k441.path(&p431);
                                                k441.path(a0);
                                                k441.path(a1);
                                                k441.path(a2);
                                                let s429 = match rt.look(&k441) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc434 = zp::Acc::new();
                                                for (h432, t433) in zp::groups(&t425) {
                                                rt.tick();
                                                let mut k436 = rt.key(0x0b6193643d19b655);
                                                k436.byte(h432);
                                                k436.space(rt, &t433);
                                                k436.path(&p431);
                                                k436.path(a0);
                                                k436.path(a1);
                                                k436.path(a2);
                                                let r435 = match rt.look(&k436) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp437 = [h432];
                                                let p438 = zp::cat_path(&p431, &hp437);
                                                let p439 = zp::cat_path(a0, &p438);
                                                let s440 = r4(rt, i, &p439, a1, a2, &t433);
                                                let v = s440;
                                                rt.keep(k436, &v);
                                                v
                                                  }
                                                };
                                                acc434.add(r435);
                                                }
                                                acc434.done()
                                                    };
                                                    rt.keep(k441, &v);
                                                    v
                                                  }
                                                };
                                                let v = s429;
                                                rt.keep(k428, &v);
                                                v
                                                  }
                                                };
                                                acc426.add(r427);
                                                }
                                                acc426.done()
                                                    };
                                                    rt.keep(k443, &v);
                                                    v
                                                  }
                                                };
                                                let v = s421;
                                                rt.keep(k420, &v);
                                                v
                                                  }
                                                };
                                                acc418.add(r419);
                                                }
                                                acc418.done()
                                                    };
                                                    rt.keep(k445, &v);
                                                    v
                                                  }
                                                };
                                                let v = s413;
                                                rt.keep(k412, &v);
                                                v
                                                  }
                                                };
                                                acc410.add(r411);
                                                }
                                                acc410.done()
                                                    };
                                                    rt.keep(k447, &v);
                                                    v
                                                  }
                                                };
                                                let v = s405;
                                                rt.keep(k404, &v);
                                                v
                                              }
                                            };
                                            acc402.add(r403);
                                          }
                                          acc402.done()
                                        };
                                        rt.keep(k449, &v);
                                        v
                                      }
                                    };
                                    let v = s397;
                                    rt.keep(k396, &v);
                                    v
                                  }
                                };
                                acc394.add(r395);
                              }
                              acc394.done()
                            };
                            rt.keep(k451, &v);
                            v
                          }
                        };
                        let v = s389;
                        rt.keep(k388, &v);
                        v
                      }
                    };
                    acc386.add(r387);
                  }
                  acc386.done()
                };
                rt.keep(k453, &v);
                v
              }
            };
            let v = s382;
            rt.keep(k381, &v);
            v
          }
        };
        acc379.add(r380);
      }
      acc379.done()
    };
    let s455 = zp::union(&s310, &s375);
    let res309 = s455;
    rt.leave();
    rt.keep(k308, &res309);
    res309
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k456 = rt.key(6);
    k456.path(a0);
    k456.path(a1);
    k456.path(a2);
    k456.space(rt, b0);
    if let Some(v) = rt.look(&k456) {
        return v;
    }
    rt.enter();
    let s458 = r6(rt, i, &i.k[0], a1, a0, a2, b0);
    let res457 = s458;
    rt.leave();
    rt.keep(k456, &res457);
    res457
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k459 = rt.key(7);
    k459.path(a0);
    k459.path(a1);
    k459.path(a2);
    k459.path(a3);
    k459.space(rt, b0);
    if let Some(v) = rt.look(&k459) {
        return v;
    }
    rt.enter();
    let s462 = zp::res(b0, &i.l[1]);
    let p463 = zp::cat_path(a0, &i.k[1]);
    let s461 = {
      let mut acc466 = zp::Acc::new();
      for (h464, t465) in zp::groups(&s462) {
        rt.tick();
        let mut k468 = rt.key(0x0866a2180ecf639b);
        k468.byte(h464);
        k468.space(rt, &t465);
        k468.path(&p463);
        k468.path(a1);
        k468.path(a2);
        k468.path(a3);
        let r467 = match rt.look(&k468) {
          Some(v) => v,
          None => {
            let mut k524 = rt.key(0x482a122f3526eb7d);
            let hs525 = rt.token(&t465);
            k524.hash(hs525);
            k524.path(&p463);
            k524.path(a1);
            k524.path(a2);
            k524.path(a3);
            let s469 = match rt.look(&k524) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc472 = zp::Acc::new();
                  for (h470, t471) in zp::groups(&t465) {
                    rt.tick();
                    let mut k474 = rt.key(0xb7d5edd0cad91482);
                    k474.byte(h470);
                    k474.space(rt, &t471);
                    k474.path(&p463);
                    k474.path(a1);
                    k474.path(a2);
                    k474.path(a3);
                    let r473 = match rt.look(&k474) {
                      Some(v) => v,
                      None => {
                        let mut k522 = rt.key(0x661f12f60e30d2d6);
                        let hs523 = rt.token(&t471);
                        k522.hash(hs523);
                        k522.path(&p463);
                        k522.path(a1);
                        k522.path(a2);
                        k522.path(a3);
                        let s475 = match rt.look(&k522) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc478 = zp::Acc::new();
                              for (h476, t477) in zp::groups(&t471) {
                                rt.tick();
                                let mut k480 = rt.key(0x99e0ed09f1cf2d29);
                                k480.byte(h476);
                                k480.space(rt, &t477);
                                k480.path(&p463);
                                k480.path(a1);
                                k480.path(a2);
                                k480.path(a3);
                                let r479 = match rt.look(&k480) {
                                  Some(v) => v,
                                  None => {
                                    let mut k520 = rt.key(0xa17b466491850495);
                                    let hs521 = rt.token(&t477);
                                    k520.hash(hs521);
                                    k520.path(&p463);
                                    k520.path(a1);
                                    k520.path(a2);
                                    k520.path(a3);
                                    let s481 = match rt.look(&k520) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc484 = zp::Acc::new();
                                          for (h482, t483) in zp::groups(&t477) {
                                            rt.tick();
                                            let mut k486 = rt.key(0x5e84b99b6e7afb6a);
                                            k486.byte(h482);
                                            k486.space(rt, &t483);
                                            k486.path(&p463);
                                            k486.path(a1);
                                            k486.path(a2);
                                            k486.path(a3);
                                            let r485 = match rt.look(&k486) {
                                              Some(v) => v,
                                              None => {
                                                let mut k518 = rt.key(0xed2bfd575140961a);
                                                let hs519 = rt.token(&t483);
                                                k518.hash(hs519);
                                                k518.path(&p463);
                                                k518.path(a1);
                                                k518.path(a2);
                                                k518.path(a3);
                                                let s487 = match rt.look(&k518) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc490 = zp::Acc::new();
                                                for (h488, t489) in zp::groups(&t483) {
                                                rt.tick();
                                                let mut k492 = rt.key(0x12d402a8aebf69e5);
                                                k492.byte(h488);
                                                k492.space(rt, &t489);
                                                k492.path(&p463);
                                                k492.path(a1);
                                                k492.path(a2);
                                                k492.path(a3);
                                                let r491 = match rt.look(&k492) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k516 = rt.key(0x3b1cdb4618e29d45);
                                                let hs517 = rt.token(&t489);
                                                k516.hash(hs517);
                                                k516.path(&p463);
                                                k516.path(a1);
                                                k516.path(a2);
                                                k516.path(a3);
                                                let s493 = match rt.look(&k516) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc496 = zp::Acc::new();
                                                for (h494, t495) in zp::groups(&t489) {
                                                rt.tick();
                                                let mut k498 = rt.key(0xc4e324b9e71d62ba);
                                                k498.byte(h494);
                                                k498.space(rt, &t495);
                                                k498.path(&p463);
                                                k498.path(a1);
                                                k498.path(a2);
                                                k498.path(a3);
                                                let r497 = match rt.look(&k498) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k514 = rt.key(0x8711d69ddda35076);
                                                let hs515 = rt.token(&t495);
                                                k514.hash(hs515);
                                                k514.path(&p463);
                                                k514.path(a1);
                                                k514.path(a2);
                                                k514.path(a3);
                                                let s499 = match rt.look(&k514) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc502 = zp::Acc::new();
                                                for (h500, t501) in zp::groups(&t495) {
                                                rt.tick();
                                                let mut k504 = rt.key(0x78ee2962225caf89);
                                                k504.byte(h500);
                                                k504.space(rt, &t501);
                                                k504.path(&p463);
                                                k504.path(a1);
                                                k504.path(a2);
                                                k504.path(a3);
                                                let r503 = match rt.look(&k504) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k512 = rt.key(0xf51851d59b95068d);
                                                let hs513 = rt.token(&t501);
                                                k512.hash(hs513);
                                                k512.path(&p463);
                                                k512.path(a1);
                                                k512.path(a2);
                                                k512.path(a3);
                                                let s505 = match rt.look(&k512) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc508 = zp::Acc::new();
                                                for (h506, t507) in zp::groups(&t501) {
                                                rt.tick();
                                                let mut k510 = rt.key(0x0ae7ae2a646af972);
                                                k510.byte(h506);
                                                k510.space(rt, &t507);
                                                k510.path(&p463);
                                                k510.path(a1);
                                                k510.path(a2);
                                                k510.path(a3);
                                                let r509 = match rt.look(&k510) {
                                                  Some(v) => v,
                                                  None => {
                                                let s511 = r7(rt, i, &p463, a1, a2, a3, &t507);
                                                let v = s511;
                                                rt.keep(k510, &v);
                                                v
                                                  }
                                                };
                                                acc508.add(r509);
                                                }
                                                acc508.done()
                                                    };
                                                    rt.keep(k512, &v);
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
                                                    rt.keep(k514, &v);
                                                    v
                                                  }
                                                };
                                                let v = s499;
                                                rt.keep(k498, &v);
                                                v
                                                  }
                                                };
                                                acc496.add(r497);
                                                }
                                                acc496.done()
                                                    };
                                                    rt.keep(k516, &v);
                                                    v
                                                  }
                                                };
                                                let v = s493;
                                                rt.keep(k492, &v);
                                                v
                                                  }
                                                };
                                                acc490.add(r491);
                                                }
                                                acc490.done()
                                                    };
                                                    rt.keep(k518, &v);
                                                    v
                                                  }
                                                };
                                                let v = s487;
                                                rt.keep(k486, &v);
                                                v
                                              }
                                            };
                                            acc484.add(r485);
                                          }
                                          acc484.done()
                                        };
                                        rt.keep(k520, &v);
                                        v
                                      }
                                    };
                                    let v = s481;
                                    rt.keep(k480, &v);
                                    v
                                  }
                                };
                                acc478.add(r479);
                              }
                              acc478.done()
                            };
                            rt.keep(k522, &v);
                            v
                          }
                        };
                        let v = s475;
                        rt.keep(k474, &v);
                        v
                      }
                    };
                    acc472.add(r473);
                  }
                  acc472.done()
                };
                rt.keep(k524, &v);
                v
              }
            };
            let v = s469;
            rt.keep(k468, &v);
            v
          }
        };
        acc466.add(r467);
      }
      acc466.done()
    };
    let s527 = zp::raf(b0, &i.l[1]);
    let s526 = {
      let mut acc530 = zp::Acc::new();
      for (h528, t529) in zp::groups(&s527) {
        rt.tick();
        let mut k532 = rt.key(0x59092e2165d1ec17);
        k532.byte(h528);
        k532.space(rt, &t529);
        k532.path(a0);
        k532.path(a1);
        k532.path(a2);
        k532.path(a3);
        let r531 = match rt.look(&k532) {
          Some(v) => v,
          None => {
            let hp534 = [h528];
            let mut k604 = rt.key(0x84a1b215d93146e8);
            let hs605 = rt.token(&t529);
            k604.hash(hs605);
            k604.path(&hp534);
            k604.path(a0);
            k604.path(a1);
            k604.path(a2);
            k604.path(a3);
            let s533 = match rt.look(&k604) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc537 = zp::Acc::new();
                  for (h535, t536) in zp::groups(&t529) {
                    rt.tick();
                    let mut k539 = rt.key(0x7b5e4dea26ceb917);
                    k539.byte(h535);
                    k539.space(rt, &t536);
                    k539.path(&hp534);
                    k539.path(a0);
                    k539.path(a1);
                    k539.path(a2);
                    k539.path(a3);
                    let r538 = match rt.look(&k539) {
                      Some(v) => v,
                      None => {
                        let hp541 = [h535];
                        let p542 = zp::cat_path(&hp534, &hp541);
                        let mut k602 = rt.key(0xd8c9faefb5831efd);
                        let hs603 = rt.token(&t536);
                        k602.hash(hs603);
                        k602.path(&p542);
                        k602.path(a0);
                        k602.path(a1);
                        k602.path(a2);
                        k602.path(a3);
                        let s540 = match rt.look(&k602) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc545 = zp::Acc::new();
                              for (h543, t544) in zp::groups(&t536) {
                                rt.tick();
                                let mut k547 = rt.key(0x273605104a7ce102);
                                k547.byte(h543);
                                k547.space(rt, &t544);
                                k547.path(&p542);
                                k547.path(a0);
                                k547.path(a1);
                                k547.path(a2);
                                k547.path(a3);
                                let r546 = match rt.look(&k547) {
                                  Some(v) => v,
                                  None => {
                                    let hp549 = [h543];
                                    let p550 = zp::cat_path(&p542, &hp549);
                                    let mut k600 = rt.key(0xae89e0494f421089);
                                    let hs601 = rt.token(&t544);
                                    k600.hash(hs601);
                                    k600.path(&p550);
                                    k600.path(a0);
                                    k600.path(a1);
                                    k600.path(a2);
                                    k600.path(a3);
                                    let s548 = match rt.look(&k600) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc553 = zp::Acc::new();
                                          for (h551, t552) in zp::groups(&t544) {
                                            rt.tick();
                                            let mut k555 = rt.key(0x51761fb6b0bdef76);
                                            k555.byte(h551);
                                            k555.space(rt, &t552);
                                            k555.path(&p550);
                                            k555.path(a0);
                                            k555.path(a1);
                                            k555.path(a2);
                                            k555.path(a3);
                                            let r554 = match rt.look(&k555) {
                                              Some(v) => v,
                                              None => {
                                                let hp557 = [h551];
                                                let p558 = zp::cat_path(&p550, &hp557);
                                                let mut k598 = rt.key(0x2409b2e1591eada5);
                                                let hs599 = rt.token(&t552);
                                                k598.hash(hs599);
                                                k598.path(&p558);
                                                k598.path(a0);
                                                k598.path(a1);
                                                k598.path(a2);
                                                k598.path(a3);
                                                let s556 = match rt.look(&k598) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc561 = zp::Acc::new();
                                                for (h559, t560) in zp::groups(&t552) {
                                                rt.tick();
                                                let mut k563 = rt.key(0xdbf64d1ea6e1525a);
                                                k563.byte(h559);
                                                k563.space(rt, &t560);
                                                k563.path(&p558);
                                                k563.path(a0);
                                                k563.path(a1);
                                                k563.path(a2);
                                                k563.path(a3);
                                                let r562 = match rt.look(&k563) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp565 = [h559];
                                                let p566 = zp::cat_path(&p558, &hp565);
                                                let mut k596 = rt.key(0xfeb83024b279e0c3);
                                                let hs597 = rt.token(&t560);
                                                k596.hash(hs597);
                                                k596.path(&p566);
                                                k596.path(a0);
                                                k596.path(a1);
                                                k596.path(a2);
                                                k596.path(a3);
                                                let s564 = match rt.look(&k596) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc569 = zp::Acc::new();
                                                for (h567, t568) in zp::groups(&t560) {
                                                rt.tick();
                                                let mut k571 = rt.key(0x0147cfdb4d861f3c);
                                                k571.byte(h567);
                                                k571.space(rt, &t568);
                                                k571.path(&p566);
                                                k571.path(a0);
                                                k571.path(a1);
                                                k571.path(a2);
                                                k571.path(a3);
                                                let r570 = match rt.look(&k571) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp573 = [h567];
                                                let p574 = zp::cat_path(&p566, &hp573);
                                                let mut k594 = rt.key(0x41c400338fe3973b);
                                                let hs595 = rt.token(&t568);
                                                k594.hash(hs595);
                                                k594.path(&p574);
                                                k594.path(a0);
                                                k594.path(a1);
                                                k594.path(a2);
                                                k594.path(a3);
                                                let s572 = match rt.look(&k594) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc577 = zp::Acc::new();
                                                for (h575, t576) in zp::groups(&t568) {
                                                rt.tick();
                                                let mut k579 = rt.key(0xbe3bffcc701c68c4);
                                                k579.byte(h575);
                                                k579.space(rt, &t576);
                                                k579.path(&p574);
                                                k579.path(a0);
                                                k579.path(a1);
                                                k579.path(a2);
                                                k579.path(a3);
                                                let r578 = match rt.look(&k579) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp581 = [h575];
                                                let p582 = zp::cat_path(&p574, &hp581);
                                                let mut k592 = rt.key(0x1918ec20a0171d3d);
                                                let hs593 = rt.token(&t576);
                                                k592.hash(hs593);
                                                k592.path(&p582);
                                                k592.path(a0);
                                                k592.path(a1);
                                                k592.path(a2);
                                                k592.path(a3);
                                                let s580 = match rt.look(&k592) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc585 = zp::Acc::new();
                                                for (h583, t584) in zp::groups(&t576) {
                                                rt.tick();
                                                let mut k587 = rt.key(0xe6e713df5fe8e2c2);
                                                k587.byte(h583);
                                                k587.space(rt, &t584);
                                                k587.path(&p582);
                                                k587.path(a0);
                                                k587.path(a1);
                                                k587.path(a2);
                                                k587.path(a3);
                                                let r586 = match rt.look(&k587) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp588 = [h583];
                                                let p589 = zp::cat_path(&p582, &hp588);
                                                let p590 = zp::cat_path(a0, &p589);
                                                let s591 = r6(rt, i, &p590, a1, a2, a3, &t584);
                                                let v = s591;
                                                rt.keep(k587, &v);
                                                v
                                                  }
                                                };
                                                acc585.add(r586);
                                                }
                                                acc585.done()
                                                    };
                                                    rt.keep(k592, &v);
                                                    v
                                                  }
                                                };
                                                let v = s580;
                                                rt.keep(k579, &v);
                                                v
                                                  }
                                                };
                                                acc577.add(r578);
                                                }
                                                acc577.done()
                                                    };
                                                    rt.keep(k594, &v);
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
                                                    rt.keep(k596, &v);
                                                    v
                                                  }
                                                };
                                                let v = s564;
                                                rt.keep(k563, &v);
                                                v
                                                  }
                                                };
                                                acc561.add(r562);
                                                }
                                                acc561.done()
                                                    };
                                                    rt.keep(k598, &v);
                                                    v
                                                  }
                                                };
                                                let v = s556;
                                                rt.keep(k555, &v);
                                                v
                                              }
                                            };
                                            acc553.add(r554);
                                          }
                                          acc553.done()
                                        };
                                        rt.keep(k600, &v);
                                        v
                                      }
                                    };
                                    let v = s548;
                                    rt.keep(k547, &v);
                                    v
                                  }
                                };
                                acc545.add(r546);
                              }
                              acc545.done()
                            };
                            rt.keep(k602, &v);
                            v
                          }
                        };
                        let v = s540;
                        rt.keep(k539, &v);
                        v
                      }
                    };
                    acc537.add(r538);
                  }
                  acc537.done()
                };
                rt.keep(k604, &v);
                v
              }
            };
            let v = s533;
            rt.keep(k532, &v);
            v
          }
        };
        acc530.add(r531);
      }
      acc530.done()
    };
    let s606 = zp::union(&s461, &s526);
    let res460 = s606;
    rt.leave();
    rt.keep(k459, &res460);
    res460
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k607 = rt.key(8);
    k607.path(a0);
    k607.path(a1);
    k607.path(a2);
    k607.path(a3);
    k607.space(rt, b0);
    if let Some(v) = rt.look(&k607) {
        return v;
    }
    rt.enter();
    let s609 = zp::single(a3);
    let s610 = zp::inter(&s609, &i.l[2]);
    let s611 = r8(rt, i, &s610);
    let p612 = zp::cat_path(a1, a2);
    let p613 = zp::cat_path(&p612, a0);
    let s614 = zp::single(&p613);
    let s615 = r9(rt, i, &i.k[0], &s614);
    let s616 = zp::cat(&s611, &s615);
    let s617 = zp::inter(&s609, &i.l[3]);
    let s618 = r8(rt, i, &s617);
    let s619 = r10(rt, i, &i.k[0], &s614);
    let s620 = zp::cat(&s618, &s619);
    let s621 = zp::inter(&s609, &i.l[4]);
    let s622 = r8(rt, i, &s621);
    let s623 = r11(rt, i, &i.k[0], &s614);
    let s624 = zp::cat(&s622, &s623);
    let s625 = zp::inter(&s609, &i.l[5]);
    let s626 = r8(rt, i, &s625);
    let s627 = r12(rt, i, &i.k[0], &s614);
    let s628 = zp::cat(&s626, &s627);
    let s629 = zp::union_all(&[&s616, &s620, &s624, &s628]);
    let s630 = r13(rt, i, &i.k[0], a3, &s629);
    let s631 = r14(rt, i, &i.k[0], a3, &s630);
    let res608 = s631;
    rt.leave();
    rt.keep(k607, &res608);
    res608
}

fn r8(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k632 = rt.key(9);
    k632.space(rt, b0);
    if let Some(v) = rt.look(&k632) {
        return v;
    }
    rt.enter();
    let s635 = zp::res(b0, &i.l[1]);
    let s634 = {
      let mut acc638 = zp::Acc::new();
      for (h636, t637) in zp::groups(&s635) {
        rt.tick();
        let mut k681 = rt.key(0x3a8152970114039f);
        let hs682 = rt.token(&t637);
        k681.hash(hs682);
        let s640 = match rt.look(&k681) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc643 = zp::Acc::new();
              for (h641, t642) in zp::groups(&t637) {
                rt.tick();
                let mut k679 = rt.key(0x319d9eb6fbeae2f9);
                let hs680 = rt.token(&t642);
                k679.hash(hs680);
                let s645 = match rt.look(&k679) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc648 = zp::Acc::new();
                      for (h646, t647) in zp::groups(&t642) {
                        rt.tick();
                        let mut k677 = rt.key(0x7cbcd582f876d68d);
                        let hs678 = rt.token(&t647);
                        k677.hash(hs678);
                        let s650 = match rt.look(&k677) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc653 = zp::Acc::new();
                              for (h651, t652) in zp::groups(&t647) {
                                rt.tick();
                                let mut k675 = rt.key(0xc7dc6c3eab0e3a3b);
                                let hs676 = rt.token(&t652);
                                k675.hash(hs676);
                                let s655 = match rt.look(&k675) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc658 = zp::Acc::new();
                                      for (h656, t657) in zp::groups(&t652) {
                                        rt.tick();
                                        let mut k673 = rt.key(0x8a5a899ac4a86d63);
                                        let hs674 = rt.token(&t657);
                                        k673.hash(hs674);
                                        let s660 = match rt.look(&k673) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc663 = zp::Acc::new();
                                              for (h661, t662) in zp::groups(&t657) {
                                                rt.tick();
                                                let mut k671 = rt.key(0x2d124d0ae19c22e5);
                                                let hs672 = rt.token(&t662);
                                                k671.hash(hs672);
                                                let s665 = match rt.look(&k671) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc668 = zp::Acc::new();
                                                for (h666, t667) in zp::groups(&t662) {
                                                rt.tick();
                                                let s670 = zp::tails_union(&t667);
                                                acc668.add(s670);
                                                }
                                                acc668.done()
                                                    };
                                                    rt.keep(k671, &v);
                                                    v
                                                  }
                                                };
                                                acc663.add(s665);
                                              }
                                              acc663.done()
                                            };
                                            rt.keep(k673, &v);
                                            v
                                          }
                                        };
                                        acc658.add(s660);
                                      }
                                      acc658.done()
                                    };
                                    rt.keep(k675, &v);
                                    v
                                  }
                                };
                                acc653.add(s655);
                              }
                              acc653.done()
                            };
                            rt.keep(k677, &v);
                            v
                          }
                        };
                        acc648.add(s650);
                      }
                      acc648.done()
                    };
                    rt.keep(k679, &v);
                    v
                  }
                };
                acc643.add(s645);
              }
              acc643.done()
            };
            rt.keep(k681, &v);
            v
          }
        };
        acc638.add(s640);
      }
      acc638.done()
    };
    let s684 = zp::raf(b0, &i.l[1]);
    let s683 = {
      let mut acc687 = zp::Acc::new();
      for (h685, t686) in zp::groups(&s684) {
        rt.tick();
        let mut k737 = rt.key(0x5b150cbd3e4ce176);
        let hs738 = rt.token(&t686);
        k737.hash(hs738);
        let s689 = match rt.look(&k737) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc692 = zp::Acc::new();
              for (h690, t691) in zp::groups(&t686) {
                rt.tick();
                let mut k735 = rt.key(0xb50158cbf3f69168);
                let hs736 = rt.token(&t691);
                k735.hash(hs736);
                let s694 = match rt.look(&k735) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc697 = zp::Acc::new();
                      for (h695, t696) in zp::groups(&t691) {
                        rt.tick();
                        let mut k733 = rt.key(0x1b28751b4b3393b8);
                        let hs734 = rt.token(&t696);
                        k733.hash(hs734);
                        let s699 = match rt.look(&k733) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc702 = zp::Acc::new();
                              for (h700, t701) in zp::groups(&t696) {
                                rt.tick();
                                let mut k731 = rt.key(0x3aff51a9a4cb5806);
                                let hs732 = rt.token(&t701);
                                k731.hash(hs732);
                                let s704 = match rt.look(&k731) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc707 = zp::Acc::new();
                                      for (h705, t706) in zp::groups(&t701) {
                                        rt.tick();
                                        let mut k729 = rt.key(0x82bb805f3467ac72);
                                        let hs730 = rt.token(&t706);
                                        k729.hash(hs730);
                                        let s709 = match rt.look(&k729) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc712 = zp::Acc::new();
                                              for (h710, t711) in zp::groups(&t706) {
                                                rt.tick();
                                                let mut k727 = rt.key(0x86b8b9076c8f6d9c);
                                                let hs728 = rt.token(&t711);
                                                k727.hash(hs728);
                                                let s714 = match rt.look(&k727) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc717 = zp::Acc::new();
                                                for (h715, t716) in zp::groups(&t711) {
                                                rt.tick();
                                                let mut k725 = rt.key(0x6d67d3fa3f1a96a4);
                                                let hs726 = rt.token(&t716);
                                                k725.hash(hs726);
                                                let s719 = match rt.look(&k725) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc722 = zp::Acc::new();
                                                for (h720, t721) in zp::groups(&t716) {
                                                rt.tick();
                                                let s724 = r8(rt, i, &t721);
                                                acc722.add(s724);
                                                }
                                                acc722.done()
                                                    };
                                                    rt.keep(k725, &v);
                                                    v
                                                  }
                                                };
                                                acc717.add(s719);
                                                }
                                                acc717.done()
                                                    };
                                                    rt.keep(k727, &v);
                                                    v
                                                  }
                                                };
                                                acc712.add(s714);
                                              }
                                              acc712.done()
                                            };
                                            rt.keep(k729, &v);
                                            v
                                          }
                                        };
                                        acc707.add(s709);
                                      }
                                      acc707.done()
                                    };
                                    rt.keep(k731, &v);
                                    v
                                  }
                                };
                                acc702.add(s704);
                              }
                              acc702.done()
                            };
                            rt.keep(k733, &v);
                            v
                          }
                        };
                        acc697.add(s699);
                      }
                      acc697.done()
                    };
                    rt.keep(k735, &v);
                    v
                  }
                };
                acc692.add(s694);
              }
              acc692.done()
            };
            rt.keep(k737, &v);
            v
          }
        };
        acc687.add(s689);
      }
      acc687.done()
    };
    let s739 = zp::union(&s634, &s683);
    let res633 = s739;
    rt.leave();
    rt.keep(k632, &res633);
    res633
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k740 = rt.key(10);
    k740.path(a0);
    k740.space(rt, b0);
    if let Some(v) = rt.look(&k740) {
        return v;
    }
    rt.enter();
    let s743 = zp::res(b0, &i.l[1]);
    let p749 = zp::cat_path(a0, &i.k[1]);
    let s742 = {
      let mut acc746 = zp::Acc::new();
      for (h744, t745) in zp::groups(&s743) {
        rt.tick();
        let mut k797 = rt.key(0xfebc60e88f18cf38);
        let hs798 = rt.token(&t745);
        k797.hash(hs798);
        k797.path(&p749);
        let s748 = match rt.look(&k797) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc752 = zp::Acc::new();
              for (h750, t751) in zp::groups(&t745) {
                rt.tick();
                let mut k795 = rt.key(0x22d4ab29cbea1dd0);
                let hs796 = rt.token(&t751);
                k795.hash(hs796);
                k795.path(&p749);
                let s754 = match rt.look(&k795) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc757 = zp::Acc::new();
                      for (h755, t756) in zp::groups(&t751) {
                        rt.tick();
                        let mut k793 = rt.key(0xc0e595903d47bb06);
                        let hs794 = rt.token(&t756);
                        k793.hash(hs794);
                        k793.path(&p749);
                        let s759 = match rt.look(&k793) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc762 = zp::Acc::new();
                              for (h760, t761) in zp::groups(&t756) {
                                rt.tick();
                                let mut k791 = rt.key(0xf22bc1cb6d1eb8fa);
                                let hs792 = rt.token(&t761);
                                k791.hash(hs792);
                                k791.path(&p749);
                                let s764 = match rt.look(&k791) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc767 = zp::Acc::new();
                                      for (h765, t766) in zp::groups(&t761) {
                                        rt.tick();
                                        let mut k789 = rt.key(0x2412ad611d50d04c);
                                        let hs790 = rt.token(&t766);
                                        k789.hash(hs790);
                                        k789.path(&p749);
                                        let s769 = match rt.look(&k789) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc772 = zp::Acc::new();
                                              for (h770, t771) in zp::groups(&t766) {
                                                rt.tick();
                                                let mut k787 = rt.key(0xe9444eee3f25f01c);
                                                let hs788 = rt.token(&t771);
                                                k787.hash(hs788);
                                                k787.path(&p749);
                                                let s774 = match rt.look(&k787) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc777 = zp::Acc::new();
                                                for (h775, t776) in zp::groups(&t771) {
                                                rt.tick();
                                                let mut k785 = rt.key(0x89f3c967b8172e0a);
                                                let hs786 = rt.token(&t776);
                                                k785.hash(hs786);
                                                k785.path(&p749);
                                                let s779 = match rt.look(&k785) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc782 = zp::Acc::new();
                                                for (h780, t781) in zp::groups(&t776) {
                                                rt.tick();
                                                let s784 = r15(rt, i, &p749, &t781);
                                                acc782.add(s784);
                                                }
                                                acc782.done()
                                                    };
                                                    rt.keep(k785, &v);
                                                    v
                                                  }
                                                };
                                                acc777.add(s779);
                                                }
                                                acc777.done()
                                                    };
                                                    rt.keep(k787, &v);
                                                    v
                                                  }
                                                };
                                                acc772.add(s774);
                                              }
                                              acc772.done()
                                            };
                                            rt.keep(k789, &v);
                                            v
                                          }
                                        };
                                        acc767.add(s769);
                                      }
                                      acc767.done()
                                    };
                                    rt.keep(k791, &v);
                                    v
                                  }
                                };
                                acc762.add(s764);
                              }
                              acc762.done()
                            };
                            rt.keep(k793, &v);
                            v
                          }
                        };
                        acc757.add(s759);
                      }
                      acc757.done()
                    };
                    rt.keep(k795, &v);
                    v
                  }
                };
                acc752.add(s754);
              }
              acc752.done()
            };
            rt.keep(k797, &v);
            v
          }
        };
        acc746.add(s748);
      }
      acc746.done()
    };
    let s800 = zp::raf(b0, &i.l[1]);
    let s799 = {
      let mut acc803 = zp::Acc::new();
      for (h801, t802) in zp::groups(&s800) {
        rt.tick();
        let hp806 = [h801];
        let mut k869 = rt.key(0x86c420f562bb58c3);
        let hs870 = rt.token(&t802);
        k869.hash(hs870);
        k869.path(&hp806);
        k869.path(a0);
        let s805 = match rt.look(&k869) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc809 = zp::Acc::new();
              for (h807, t808) in zp::groups(&t802) {
                rt.tick();
                let hp812 = [h807];
                let p813 = zp::cat_path(&hp806, &hp812);
                let mut k867 = rt.key(0x176e8b0da8226914);
                let hs868 = rt.token(&t808);
                k867.hash(hs868);
                k867.path(&p813);
                k867.path(a0);
                let s811 = match rt.look(&k867) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc816 = zp::Acc::new();
                      for (h814, t815) in zp::groups(&t808) {
                        rt.tick();
                        let hp819 = [h814];
                        let p820 = zp::cat_path(&p813, &hp819);
                        let mut k865 = rt.key(0x9b9ab14f53ac00b7);
                        let hs866 = rt.token(&t815);
                        k865.hash(hs866);
                        k865.path(&p820);
                        k865.path(a0);
                        let s818 = match rt.look(&k865) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc823 = zp::Acc::new();
                              for (h821, t822) in zp::groups(&t815) {
                                rt.tick();
                                let hp826 = [h821];
                                let p827 = zp::cat_path(&p820, &hp826);
                                let mut k863 = rt.key(0xac760601471f30ae);
                                let hs864 = rt.token(&t822);
                                k863.hash(hs864);
                                k863.path(&p827);
                                k863.path(a0);
                                let s825 = match rt.look(&k863) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc830 = zp::Acc::new();
                                      for (h828, t829) in zp::groups(&t822) {
                                        rt.tick();
                                        let hp833 = [h828];
                                        let p834 = zp::cat_path(&p827, &hp833);
                                        let mut k861 = rt.key(0x96dd61c6b7f393fd);
                                        let hs862 = rt.token(&t829);
                                        k861.hash(hs862);
                                        k861.path(&p834);
                                        k861.path(a0);
                                        let s832 = match rt.look(&k861) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc837 = zp::Acc::new();
                                              for (h835, t836) in zp::groups(&t829) {
                                                rt.tick();
                                                let hp840 = [h835];
                                                let p841 = zp::cat_path(&p834, &hp840);
                                                let mut k859 = rt.key(0x6f529c25b862bae8);
                                                let hs860 = rt.token(&t836);
                                                k859.hash(hs860);
                                                k859.path(&p841);
                                                k859.path(a0);
                                                let s839 = match rt.look(&k859) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc844 = zp::Acc::new();
                                                for (h842, t843) in zp::groups(&t836) {
                                                rt.tick();
                                                let hp847 = [h842];
                                                let p848 = zp::cat_path(&p841, &hp847);
                                                let mut k857 = rt.key(0x63b4fce11a545ce3);
                                                let hs858 = rt.token(&t843);
                                                k857.hash(hs858);
                                                k857.path(&p848);
                                                k857.path(a0);
                                                let s846 = match rt.look(&k857) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc851 = zp::Acc::new();
                                                for (h849, t850) in zp::groups(&t843) {
                                                rt.tick();
                                                let hp853 = [h849];
                                                let p854 = zp::cat_path(&p848, &hp853);
                                                let p855 = zp::cat_path(a0, &p854);
                                                let s856 = r9(rt, i, &p855, &t850);
                                                acc851.add(s856);
                                                }
                                                acc851.done()
                                                    };
                                                    rt.keep(k857, &v);
                                                    v
                                                  }
                                                };
                                                acc844.add(s846);
                                                }
                                                acc844.done()
                                                    };
                                                    rt.keep(k859, &v);
                                                    v
                                                  }
                                                };
                                                acc837.add(s839);
                                              }
                                              acc837.done()
                                            };
                                            rt.keep(k861, &v);
                                            v
                                          }
                                        };
                                        acc830.add(s832);
                                      }
                                      acc830.done()
                                    };
                                    rt.keep(k863, &v);
                                    v
                                  }
                                };
                                acc823.add(s825);
                              }
                              acc823.done()
                            };
                            rt.keep(k865, &v);
                            v
                          }
                        };
                        acc816.add(s818);
                      }
                      acc816.done()
                    };
                    rt.keep(k867, &v);
                    v
                  }
                };
                acc809.add(s811);
              }
              acc809.done()
            };
            rt.keep(k869, &v);
            v
          }
        };
        acc803.add(s805);
      }
      acc803.done()
    };
    let s871 = zp::union(&s742, &s799);
    let res741 = s871;
    rt.leave();
    rt.keep(k740, &res741);
    res741
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k872 = rt.key(11);
    k872.path(a0);
    k872.space(rt, b0);
    if let Some(v) = rt.look(&k872) {
        return v;
    }
    rt.enter();
    let s875 = zp::res(b0, &i.l[1]);
    let p881 = zp::cat_path(a0, &i.k[1]);
    let s874 = {
      let mut acc878 = zp::Acc::new();
      for (h876, t877) in zp::groups(&s875) {
        rt.tick();
        let mut k929 = rt.key(0x4d397fb05dc126cc);
        let hs930 = rt.token(&t877);
        k929.hash(hs930);
        k929.path(&p881);
        let s880 = match rt.look(&k929) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc884 = zp::Acc::new();
              for (h882, t883) in zp::groups(&t877) {
                rt.tick();
                let mut k927 = rt.key(0x7c492c7687da7965);
                let hs928 = rt.token(&t883);
                k927.hash(hs928);
                k927.path(&p881);
                let s886 = match rt.look(&k927) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc889 = zp::Acc::new();
                      for (h887, t888) in zp::groups(&t883) {
                        rt.tick();
                        let mut k925 = rt.key(0x957be63df1ce3a14);
                        let hs926 = rt.token(&t888);
                        k925.hash(hs926);
                        k925.path(&p881);
                        let s891 = match rt.look(&k925) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc894 = zp::Acc::new();
                              for (h892, t893) in zp::groups(&t888) {
                                rt.tick();
                                let mut k923 = rt.key(0xd06c7e7a9f66c339);
                                let hs924 = rt.token(&t893);
                                k923.hash(hs924);
                                k923.path(&p881);
                                let s896 = match rt.look(&k923) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc899 = zp::Acc::new();
                                      for (h897, t898) in zp::groups(&t893) {
                                        rt.tick();
                                        let mut k921 = rt.key(0xc5161b3c04e4b3b4);
                                        let hs922 = rt.token(&t898);
                                        k921.hash(hs922);
                                        k921.path(&p881);
                                        let s901 = match rt.look(&k921) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc904 = zp::Acc::new();
                                              for (h902, t903) in zp::groups(&t898) {
                                                rt.tick();
                                                let mut k919 = rt.key(0xe8e9b60141148ee5);
                                                let hs920 = rt.token(&t903);
                                                k919.hash(hs920);
                                                k919.path(&p881);
                                                let s906 = match rt.look(&k919) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc909 = zp::Acc::new();
                                                for (h907, t908) in zp::groups(&t903) {
                                                rt.tick();
                                                let mut k917 = rt.key(0xfd2be4c3c1953cac);
                                                let hs918 = rt.token(&t908);
                                                k917.hash(hs918);
                                                k917.path(&p881);
                                                let s911 = match rt.look(&k917) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc914 = zp::Acc::new();
                                                for (h912, t913) in zp::groups(&t908) {
                                                rt.tick();
                                                let s916 = r16(rt, i, &p881, &t913);
                                                acc914.add(s916);
                                                }
                                                acc914.done()
                                                    };
                                                    rt.keep(k917, &v);
                                                    v
                                                  }
                                                };
                                                acc909.add(s911);
                                                }
                                                acc909.done()
                                                    };
                                                    rt.keep(k919, &v);
                                                    v
                                                  }
                                                };
                                                acc904.add(s906);
                                              }
                                              acc904.done()
                                            };
                                            rt.keep(k921, &v);
                                            v
                                          }
                                        };
                                        acc899.add(s901);
                                      }
                                      acc899.done()
                                    };
                                    rt.keep(k923, &v);
                                    v
                                  }
                                };
                                acc894.add(s896);
                              }
                              acc894.done()
                            };
                            rt.keep(k925, &v);
                            v
                          }
                        };
                        acc889.add(s891);
                      }
                      acc889.done()
                    };
                    rt.keep(k927, &v);
                    v
                  }
                };
                acc884.add(s886);
              }
              acc884.done()
            };
            rt.keep(k929, &v);
            v
          }
        };
        acc878.add(s880);
      }
      acc878.done()
    };
    let s932 = zp::raf(b0, &i.l[1]);
    let s931 = {
      let mut acc935 = zp::Acc::new();
      for (h933, t934) in zp::groups(&s932) {
        rt.tick();
        let hp938 = [h933];
        let mut k1001 = rt.key(0x6a2f5b343c3b5b52);
        let hs1002 = rt.token(&t934);
        k1001.hash(hs1002);
        k1001.path(&hp938);
        k1001.path(a0);
        let s937 = match rt.look(&k1001) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc941 = zp::Acc::new();
              for (h939, t940) in zp::groups(&t934) {
                rt.tick();
                let hp944 = [h939];
                let p945 = zp::cat_path(&hp938, &hp944);
                let mut k999 = rt.key(0x4af73b3574f34c01);
                let hs1000 = rt.token(&t940);
                k999.hash(hs1000);
                k999.path(&p945);
                k999.path(a0);
                let s943 = match rt.look(&k999) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc948 = zp::Acc::new();
                      for (h946, t947) in zp::groups(&t940) {
                        rt.tick();
                        let hp951 = [h946];
                        let p952 = zp::cat_path(&p945, &hp951);
                        let mut k997 = rt.key(0xe633cd8a91d97583);
                        let hs998 = rt.token(&t947);
                        k997.hash(hs998);
                        k997.path(&p952);
                        k997.path(a0);
                        let s950 = match rt.look(&k997) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc955 = zp::Acc::new();
                              for (h953, t954) in zp::groups(&t947) {
                                rt.tick();
                                let hp958 = [h953];
                                let p959 = zp::cat_path(&p952, &hp958);
                                let mut k995 = rt.key(0xeb42e793b085fe61);
                                let hs996 = rt.token(&t954);
                                k995.hash(hs996);
                                k995.path(&p959);
                                k995.path(a0);
                                let s957 = match rt.look(&k995) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc962 = zp::Acc::new();
                                      for (h960, t961) in zp::groups(&t954) {
                                        rt.tick();
                                        let hp965 = [h960];
                                        let p966 = zp::cat_path(&p959, &hp965);
                                        let mut k993 = rt.key(0x822c51db67e17735);
                                        let hs994 = rt.token(&t961);
                                        k993.hash(hs994);
                                        k993.path(&p966);
                                        k993.path(a0);
                                        let s964 = match rt.look(&k993) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc969 = zp::Acc::new();
                                              for (h967, t968) in zp::groups(&t961) {
                                                rt.tick();
                                                let hp972 = [h967];
                                                let p973 = zp::cat_path(&p966, &hp972);
                                                let mut k991 = rt.key(0xaf324ea8bc90ae1f);
                                                let hs992 = rt.token(&t968);
                                                k991.hash(hs992);
                                                k991.path(&p973);
                                                k991.path(a0);
                                                let s971 = match rt.look(&k991) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc976 = zp::Acc::new();
                                                for (h974, t975) in zp::groups(&t968) {
                                                rt.tick();
                                                let hp979 = [h974];
                                                let p980 = zp::cat_path(&p973, &hp979);
                                                let mut k989 = rt.key(0x9d936bad43c44b67);
                                                let hs990 = rt.token(&t975);
                                                k989.hash(hs990);
                                                k989.path(&p980);
                                                k989.path(a0);
                                                let s978 = match rt.look(&k989) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc983 = zp::Acc::new();
                                                for (h981, t982) in zp::groups(&t975) {
                                                rt.tick();
                                                let hp985 = [h981];
                                                let p986 = zp::cat_path(&p980, &hp985);
                                                let p987 = zp::cat_path(a0, &p986);
                                                let s988 = r10(rt, i, &p987, &t982);
                                                acc983.add(s988);
                                                }
                                                acc983.done()
                                                    };
                                                    rt.keep(k989, &v);
                                                    v
                                                  }
                                                };
                                                acc976.add(s978);
                                                }
                                                acc976.done()
                                                    };
                                                    rt.keep(k991, &v);
                                                    v
                                                  }
                                                };
                                                acc969.add(s971);
                                              }
                                              acc969.done()
                                            };
                                            rt.keep(k993, &v);
                                            v
                                          }
                                        };
                                        acc962.add(s964);
                                      }
                                      acc962.done()
                                    };
                                    rt.keep(k995, &v);
                                    v
                                  }
                                };
                                acc955.add(s957);
                              }
                              acc955.done()
                            };
                            rt.keep(k997, &v);
                            v
                          }
                        };
                        acc948.add(s950);
                      }
                      acc948.done()
                    };
                    rt.keep(k999, &v);
                    v
                  }
                };
                acc941.add(s943);
              }
              acc941.done()
            };
            rt.keep(k1001, &v);
            v
          }
        };
        acc935.add(s937);
      }
      acc935.done()
    };
    let s1003 = zp::union(&s874, &s931);
    let res873 = s1003;
    rt.leave();
    rt.keep(k872, &res873);
    res873
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1004 = rt.key(12);
    k1004.path(a0);
    k1004.space(rt, b0);
    if let Some(v) = rt.look(&k1004) {
        return v;
    }
    rt.enter();
    let s1007 = zp::res(b0, &i.l[1]);
    let p1013 = zp::cat_path(a0, &i.k[1]);
    let s1006 = {
      let mut acc1010 = zp::Acc::new();
      for (h1008, t1009) in zp::groups(&s1007) {
        rt.tick();
        let mut k1061 = rt.key(0x5cec00a32ed48f5c);
        let hs1062 = rt.token(&t1009);
        k1061.hash(hs1062);
        k1061.path(&p1013);
        let s1012 = match rt.look(&k1061) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1016 = zp::Acc::new();
              for (h1014, t1015) in zp::groups(&t1009) {
                rt.tick();
                let mut k1059 = rt.key(0x8a99c472006d0a5e);
                let hs1060 = rt.token(&t1015);
                k1059.hash(hs1060);
                k1059.path(&p1013);
                let s1018 = match rt.look(&k1059) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1021 = zp::Acc::new();
                      for (h1019, t1020) in zp::groups(&t1015) {
                        rt.tick();
                        let mut k1057 = rt.key(0x1f80e075337cbbae);
                        let hs1058 = rt.token(&t1020);
                        k1057.hash(hs1058);
                        k1057.path(&p1013);
                        let s1023 = match rt.look(&k1057) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1026 = zp::Acc::new();
                              for (h1024, t1025) in zp::groups(&t1020) {
                                rt.tick();
                                let mut k1055 = rt.key(0x254e639602119fec);
                                let hs1056 = rt.token(&t1025);
                                k1055.hash(hs1056);
                                k1055.path(&p1013);
                                let s1028 = match rt.look(&k1055) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1031 = zp::Acc::new();
                                      for (h1029, t1030) in zp::groups(&t1025) {
                                        rt.tick();
                                        let mut k1053 = rt.key(0x2facaad66f51c638);
                                        let hs1054 = rt.token(&t1030);
                                        k1053.hash(hs1054);
                                        k1053.path(&p1013);
                                        let s1033 = match rt.look(&k1053) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1036 = zp::Acc::new();
                                              for (h1034, t1035) in zp::groups(&t1030) {
                                                rt.tick();
                                                let mut k1051 = rt.key(0x0c8c08b109896112);
                                                let hs1052 = rt.token(&t1035);
                                                k1051.hash(hs1052);
                                                k1051.path(&p1013);
                                                let s1038 = match rt.look(&k1051) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1041 = zp::Acc::new();
                                                for (h1039, t1040) in zp::groups(&t1035) {
                                                rt.tick();
                                                let mut k1049 = rt.key(0xf740bd504aee3cba);
                                                let hs1050 = rt.token(&t1040);
                                                k1049.hash(hs1050);
                                                k1049.path(&p1013);
                                                let s1043 = match rt.look(&k1049) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1046 = zp::Acc::new();
                                                for (h1044, t1045) in zp::groups(&t1040) {
                                                rt.tick();
                                                let s1048 = r17(rt, i, &p1013, &t1045);
                                                acc1046.add(s1048);
                                                }
                                                acc1046.done()
                                                    };
                                                    rt.keep(k1049, &v);
                                                    v
                                                  }
                                                };
                                                acc1041.add(s1043);
                                                }
                                                acc1041.done()
                                                    };
                                                    rt.keep(k1051, &v);
                                                    v
                                                  }
                                                };
                                                acc1036.add(s1038);
                                              }
                                              acc1036.done()
                                            };
                                            rt.keep(k1053, &v);
                                            v
                                          }
                                        };
                                        acc1031.add(s1033);
                                      }
                                      acc1031.done()
                                    };
                                    rt.keep(k1055, &v);
                                    v
                                  }
                                };
                                acc1026.add(s1028);
                              }
                              acc1026.done()
                            };
                            rt.keep(k1057, &v);
                            v
                          }
                        };
                        acc1021.add(s1023);
                      }
                      acc1021.done()
                    };
                    rt.keep(k1059, &v);
                    v
                  }
                };
                acc1016.add(s1018);
              }
              acc1016.done()
            };
            rt.keep(k1061, &v);
            v
          }
        };
        acc1010.add(s1012);
      }
      acc1010.done()
    };
    let s1064 = zp::raf(b0, &i.l[1]);
    let s1063 = {
      let mut acc1067 = zp::Acc::new();
      for (h1065, t1066) in zp::groups(&s1064) {
        rt.tick();
        let hp1070 = [h1065];
        let mut k1133 = rt.key(0x5d011298581fedbf);
        let hs1134 = rt.token(&t1066);
        k1133.hash(hs1134);
        k1133.path(&hp1070);
        k1133.path(a0);
        let s1069 = match rt.look(&k1133) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1073 = zp::Acc::new();
              for (h1071, t1072) in zp::groups(&t1066) {
                rt.tick();
                let hp1076 = [h1071];
                let p1077 = zp::cat_path(&hp1070, &hp1076);
                let mut k1131 = rt.key(0x1a009690d8db7ed7);
                let hs1132 = rt.token(&t1072);
                k1131.hash(hs1132);
                k1131.path(&p1077);
                k1131.path(a0);
                let s1075 = match rt.look(&k1131) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1080 = zp::Acc::new();
                      for (h1078, t1079) in zp::groups(&t1072) {
                        rt.tick();
                        let hp1083 = [h1078];
                        let p1084 = zp::cat_path(&p1077, &hp1083);
                        let mut k1129 = rt.key(0x90f4d68820e28d9f);
                        let hs1130 = rt.token(&t1079);
                        k1129.hash(hs1130);
                        k1129.path(&p1084);
                        k1129.path(a0);
                        let s1082 = match rt.look(&k1129) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1087 = zp::Acc::new();
                              for (h1085, t1086) in zp::groups(&t1079) {
                                rt.tick();
                                let hp1090 = [h1085];
                                let p1091 = zp::cat_path(&p1084, &hp1090);
                                let mut k1127 = rt.key(0x55193f61f6509075);
                                let hs1128 = rt.token(&t1086);
                                k1127.hash(hs1128);
                                k1127.path(&p1091);
                                k1127.path(a0);
                                let s1089 = match rt.look(&k1127) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1094 = zp::Acc::new();
                                      for (h1092, t1093) in zp::groups(&t1086) {
                                        rt.tick();
                                        let hp1097 = [h1092];
                                        let p1098 = zp::cat_path(&p1091, &hp1097);
                                        let mut k1125 = rt.key(0x1bc46c72d772b1b1);
                                        let hs1126 = rt.token(&t1093);
                                        k1125.hash(hs1126);
                                        k1125.path(&p1098);
                                        k1125.path(a0);
                                        let s1096 = match rt.look(&k1125) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1101 = zp::Acc::new();
                                              for (h1099, t1100) in zp::groups(&t1093) {
                                                rt.tick();
                                                let hp1104 = [h1099];
                                                let p1105 = zp::cat_path(&p1098, &hp1104);
                                                let mut k1123 = rt.key(0xda91c32408c71207);
                                                let hs1124 = rt.token(&t1100);
                                                k1123.hash(hs1124);
                                                k1123.path(&p1105);
                                                k1123.path(a0);
                                                let s1103 = match rt.look(&k1123) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1108 = zp::Acc::new();
                                                for (h1106, t1107) in zp::groups(&t1100) {
                                                rt.tick();
                                                let hp1111 = [h1106];
                                                let p1112 = zp::cat_path(&p1105, &hp1111);
                                                let mut k1121 = rt.key(0x2e3cd38131ac95d3);
                                                let hs1122 = rt.token(&t1107);
                                                k1121.hash(hs1122);
                                                k1121.path(&p1112);
                                                k1121.path(a0);
                                                let s1110 = match rt.look(&k1121) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1115 = zp::Acc::new();
                                                for (h1113, t1114) in zp::groups(&t1107) {
                                                rt.tick();
                                                let hp1117 = [h1113];
                                                let p1118 = zp::cat_path(&p1112, &hp1117);
                                                let p1119 = zp::cat_path(a0, &p1118);
                                                let s1120 = r11(rt, i, &p1119, &t1114);
                                                acc1115.add(s1120);
                                                }
                                                acc1115.done()
                                                    };
                                                    rt.keep(k1121, &v);
                                                    v
                                                  }
                                                };
                                                acc1108.add(s1110);
                                                }
                                                acc1108.done()
                                                    };
                                                    rt.keep(k1123, &v);
                                                    v
                                                  }
                                                };
                                                acc1101.add(s1103);
                                              }
                                              acc1101.done()
                                            };
                                            rt.keep(k1125, &v);
                                            v
                                          }
                                        };
                                        acc1094.add(s1096);
                                      }
                                      acc1094.done()
                                    };
                                    rt.keep(k1127, &v);
                                    v
                                  }
                                };
                                acc1087.add(s1089);
                              }
                              acc1087.done()
                            };
                            rt.keep(k1129, &v);
                            v
                          }
                        };
                        acc1080.add(s1082);
                      }
                      acc1080.done()
                    };
                    rt.keep(k1131, &v);
                    v
                  }
                };
                acc1073.add(s1075);
              }
              acc1073.done()
            };
            rt.keep(k1133, &v);
            v
          }
        };
        acc1067.add(s1069);
      }
      acc1067.done()
    };
    let s1135 = zp::union(&s1006, &s1063);
    let res1005 = s1135;
    rt.leave();
    rt.keep(k1004, &res1005);
    res1005
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1136 = rt.key(13);
    k1136.path(a0);
    k1136.space(rt, b0);
    if let Some(v) = rt.look(&k1136) {
        return v;
    }
    rt.enter();
    let s1139 = zp::res(b0, &i.l[1]);
    let p1145 = zp::cat_path(a0, &i.k[1]);
    let s1138 = {
      let mut acc1142 = zp::Acc::new();
      for (h1140, t1141) in zp::groups(&s1139) {
        rt.tick();
        let mut k1193 = rt.key(0xcd199aa8c916f2d3);
        let hs1194 = rt.token(&t1141);
        k1193.hash(hs1194);
        k1193.path(&p1145);
        let s1144 = match rt.look(&k1193) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1148 = zp::Acc::new();
              for (h1146, t1147) in zp::groups(&t1141) {
                rt.tick();
                let mut k1191 = rt.key(0x66a3748e17873ad5);
                let hs1192 = rt.token(&t1147);
                k1191.hash(hs1192);
                k1191.path(&p1145);
                let s1150 = match rt.look(&k1191) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1153 = zp::Acc::new();
                      for (h1151, t1152) in zp::groups(&t1147) {
                        rt.tick();
                        let mut k1189 = rt.key(0xeaff1946b809d125);
                        let hs1190 = rt.token(&t1152);
                        k1189.hash(hs1190);
                        k1189.path(&p1145);
                        let s1155 = match rt.look(&k1189) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1158 = zp::Acc::new();
                              for (h1156, t1157) in zp::groups(&t1152) {
                                rt.tick();
                                let mut k1187 = rt.key(0xa2fc1af05847f263);
                                let hs1188 = rt.token(&t1157);
                                k1187.hash(hs1188);
                                k1187.path(&p1145);
                                let s1160 = match rt.look(&k1187) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1163 = zp::Acc::new();
                                      for (h1161, t1162) in zp::groups(&t1157) {
                                        rt.tick();
                                        let mut k1185 = rt.key(0x25c3081ed488edaf);
                                        let hs1186 = rt.token(&t1162);
                                        k1185.hash(hs1186);
                                        k1185.path(&p1145);
                                        let s1165 = match rt.look(&k1185) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1168 = zp::Acc::new();
                                              for (h1166, t1167) in zp::groups(&t1162) {
                                                rt.tick();
                                                let mut k1183 = rt.key(0xc10f8039402254a9);
                                                let hs1184 = rt.token(&t1167);
                                                k1183.hash(hs1184);
                                                k1183.path(&p1145);
                                                let s1170 = match rt.look(&k1183) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1173 = zp::Acc::new();
                                                for (h1171, t1172) in zp::groups(&t1167) {
                                                rt.tick();
                                                let mut k1181 = rt.key(0x259ea1675bfc8b71);
                                                let hs1182 = rt.token(&t1172);
                                                k1181.hash(hs1182);
                                                k1181.path(&p1145);
                                                let s1175 = match rt.look(&k1181) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1178 = zp::Acc::new();
                                                for (h1176, t1177) in zp::groups(&t1172) {
                                                rt.tick();
                                                let s1180 = r18(rt, i, &p1145, &t1177);
                                                acc1178.add(s1180);
                                                }
                                                acc1178.done()
                                                    };
                                                    rt.keep(k1181, &v);
                                                    v
                                                  }
                                                };
                                                acc1173.add(s1175);
                                                }
                                                acc1173.done()
                                                    };
                                                    rt.keep(k1183, &v);
                                                    v
                                                  }
                                                };
                                                acc1168.add(s1170);
                                              }
                                              acc1168.done()
                                            };
                                            rt.keep(k1185, &v);
                                            v
                                          }
                                        };
                                        acc1163.add(s1165);
                                      }
                                      acc1163.done()
                                    };
                                    rt.keep(k1187, &v);
                                    v
                                  }
                                };
                                acc1158.add(s1160);
                              }
                              acc1158.done()
                            };
                            rt.keep(k1189, &v);
                            v
                          }
                        };
                        acc1153.add(s1155);
                      }
                      acc1153.done()
                    };
                    rt.keep(k1191, &v);
                    v
                  }
                };
                acc1148.add(s1150);
              }
              acc1148.done()
            };
            rt.keep(k1193, &v);
            v
          }
        };
        acc1142.add(s1144);
      }
      acc1142.done()
    };
    let s1196 = zp::raf(b0, &i.l[1]);
    let s1195 = {
      let mut acc1199 = zp::Acc::new();
      for (h1197, t1198) in zp::groups(&s1196) {
        rt.tick();
        let hp1202 = [h1197];
        let mut k1265 = rt.key(0x7433c85ba14d9b43);
        let hs1266 = rt.token(&t1198);
        k1265.hash(hs1266);
        k1265.path(&hp1202);
        k1265.path(a0);
        let s1201 = match rt.look(&k1265) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1205 = zp::Acc::new();
              for (h1203, t1204) in zp::groups(&t1198) {
                rt.tick();
                let hp1208 = [h1203];
                let p1209 = zp::cat_path(&hp1202, &hp1208);
                let mut k1263 = rt.key(0x35bfa9c97feaf9ef);
                let hs1264 = rt.token(&t1204);
                k1263.hash(hs1264);
                k1263.path(&p1209);
                k1263.path(a0);
                let s1207 = match rt.look(&k1263) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1212 = zp::Acc::new();
                      for (h1210, t1211) in zp::groups(&t1204) {
                        rt.tick();
                        let hp1215 = [h1210];
                        let p1216 = zp::cat_path(&p1209, &hp1215);
                        let mut k1261 = rt.key(0x2d73c7a16bcad733);
                        let hs1262 = rt.token(&t1211);
                        k1261.hash(hs1262);
                        k1261.path(&p1216);
                        k1261.path(a0);
                        let s1214 = match rt.look(&k1261) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1219 = zp::Acc::new();
                              for (h1217, t1218) in zp::groups(&t1211) {
                                rt.tick();
                                let hp1222 = [h1217];
                                let p1223 = zp::cat_path(&p1216, &hp1222);
                                let mut k1259 = rt.key(0x84039a59a31e6abd);
                                let hs1260 = rt.token(&t1218);
                                k1259.hash(hs1260);
                                k1259.path(&p1223);
                                k1259.path(a0);
                                let s1221 = match rt.look(&k1259) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1226 = zp::Acc::new();
                                      for (h1224, t1225) in zp::groups(&t1218) {
                                        rt.tick();
                                        let hp1229 = [h1224];
                                        let p1230 = zp::cat_path(&p1223, &hp1229);
                                        let mut k1257 = rt.key(0x2c591fbe9f3e50c2);
                                        let hs1258 = rt.token(&t1225);
                                        k1257.hash(hs1258);
                                        k1257.path(&p1230);
                                        k1257.path(a0);
                                        let s1228 = match rt.look(&k1257) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1233 = zp::Acc::new();
                                              for (h1231, t1232) in zp::groups(&t1225) {
                                                rt.tick();
                                                let hp1236 = [h1231];
                                                let p1237 = zp::cat_path(&p1230, &hp1236);
                                                let mut k1255 = rt.key(0x9cb30a7820ecd4ef);
                                                let hs1256 = rt.token(&t1232);
                                                k1255.hash(hs1256);
                                                k1255.path(&p1237);
                                                k1255.path(a0);
                                                let s1235 = match rt.look(&k1255) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1240 = zp::Acc::new();
                                                for (h1238, t1239) in zp::groups(&t1232) {
                                                rt.tick();
                                                let hp1243 = [h1238];
                                                let p1244 = zp::cat_path(&p1237, &hp1243);
                                                let mut k1253 = rt.key(0xcb95f25b25f01410);
                                                let hs1254 = rt.token(&t1239);
                                                k1253.hash(hs1254);
                                                k1253.path(&p1244);
                                                k1253.path(a0);
                                                let s1242 = match rt.look(&k1253) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1247 = zp::Acc::new();
                                                for (h1245, t1246) in zp::groups(&t1239) {
                                                rt.tick();
                                                let hp1249 = [h1245];
                                                let p1250 = zp::cat_path(&p1244, &hp1249);
                                                let p1251 = zp::cat_path(a0, &p1250);
                                                let s1252 = r12(rt, i, &p1251, &t1246);
                                                acc1247.add(s1252);
                                                }
                                                acc1247.done()
                                                    };
                                                    rt.keep(k1253, &v);
                                                    v
                                                  }
                                                };
                                                acc1240.add(s1242);
                                                }
                                                acc1240.done()
                                                    };
                                                    rt.keep(k1255, &v);
                                                    v
                                                  }
                                                };
                                                acc1233.add(s1235);
                                              }
                                              acc1233.done()
                                            };
                                            rt.keep(k1257, &v);
                                            v
                                          }
                                        };
                                        acc1226.add(s1228);
                                      }
                                      acc1226.done()
                                    };
                                    rt.keep(k1259, &v);
                                    v
                                  }
                                };
                                acc1219.add(s1221);
                              }
                              acc1219.done()
                            };
                            rt.keep(k1261, &v);
                            v
                          }
                        };
                        acc1212.add(s1214);
                      }
                      acc1212.done()
                    };
                    rt.keep(k1263, &v);
                    v
                  }
                };
                acc1205.add(s1207);
              }
              acc1205.done()
            };
            rt.keep(k1265, &v);
            v
          }
        };
        acc1199.add(s1201);
      }
      acc1199.done()
    };
    let s1267 = zp::union(&s1138, &s1195);
    let res1137 = s1267;
    rt.leave();
    rt.keep(k1136, &res1137);
    res1137
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1268 = rt.key(14);
    k1268.path(a0);
    k1268.path(a1);
    k1268.space(rt, b0);
    if let Some(v) = rt.look(&k1268) {
        return v;
    }
    rt.enter();
    let s1271 = zp::res(b0, &i.l[1]);
    let p1277 = zp::cat_path(a0, &i.k[1]);
    let s1270 = {
      let mut acc1274 = zp::Acc::new();
      for (h1272, t1273) in zp::groups(&s1271) {
        rt.tick();
        let mut k1325 = rt.key(0x14661f230473de4a);
        let hs1326 = rt.token(&t1273);
        k1325.hash(hs1326);
        k1325.path(&p1277);
        k1325.path(a1);
        let s1276 = match rt.look(&k1325) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1280 = zp::Acc::new();
              for (h1278, t1279) in zp::groups(&t1273) {
                rt.tick();
                let mut k1323 = rt.key(0x037e65c292e11919);
                let hs1324 = rt.token(&t1279);
                k1323.hash(hs1324);
                k1323.path(&p1277);
                k1323.path(a1);
                let s1282 = match rt.look(&k1323) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1285 = zp::Acc::new();
                      for (h1283, t1284) in zp::groups(&t1279) {
                        rt.tick();
                        let mut k1321 = rt.key(0x1caf1014d537b53e);
                        let hs1322 = rt.token(&t1284);
                        k1321.hash(hs1322);
                        k1321.path(&p1277);
                        k1321.path(a1);
                        let s1287 = match rt.look(&k1321) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1290 = zp::Acc::new();
                              for (h1288, t1289) in zp::groups(&t1284) {
                                rt.tick();
                                let mut k1319 = rt.key(0x8c5de1ee870e5b99);
                                let hs1320 = rt.token(&t1289);
                                k1319.hash(hs1320);
                                k1319.path(&p1277);
                                k1319.path(a1);
                                let s1292 = match rt.look(&k1319) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1295 = zp::Acc::new();
                                      for (h1293, t1294) in zp::groups(&t1289) {
                                        rt.tick();
                                        let mut k1317 = rt.key(0x15fe8f37a777c18a);
                                        let hs1318 = rt.token(&t1294);
                                        k1317.hash(hs1318);
                                        k1317.path(&p1277);
                                        k1317.path(a1);
                                        let s1297 = match rt.look(&k1317) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1300 = zp::Acc::new();
                                              for (h1298, t1299) in zp::groups(&t1294) {
                                                rt.tick();
                                                let mut k1315 = rt.key(0xde921d1b51cc28f1);
                                                let hs1316 = rt.token(&t1299);
                                                k1315.hash(hs1316);
                                                k1315.path(&p1277);
                                                k1315.path(a1);
                                                let s1302 = match rt.look(&k1315) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1305 = zp::Acc::new();
                                                for (h1303, t1304) in zp::groups(&t1299) {
                                                rt.tick();
                                                let mut k1313 = rt.key(0x1ed3500e0fd3c02e);
                                                let hs1314 = rt.token(&t1304);
                                                k1313.hash(hs1314);
                                                k1313.path(&p1277);
                                                k1313.path(a1);
                                                let s1307 = match rt.look(&k1313) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1310 = zp::Acc::new();
                                                for (h1308, t1309) in zp::groups(&t1304) {
                                                rt.tick();
                                                let s1312 = r19(rt, i, &p1277, a1, &t1309);
                                                acc1310.add(s1312);
                                                }
                                                acc1310.done()
                                                    };
                                                    rt.keep(k1313, &v);
                                                    v
                                                  }
                                                };
                                                acc1305.add(s1307);
                                                }
                                                acc1305.done()
                                                    };
                                                    rt.keep(k1315, &v);
                                                    v
                                                  }
                                                };
                                                acc1300.add(s1302);
                                              }
                                              acc1300.done()
                                            };
                                            rt.keep(k1317, &v);
                                            v
                                          }
                                        };
                                        acc1295.add(s1297);
                                      }
                                      acc1295.done()
                                    };
                                    rt.keep(k1319, &v);
                                    v
                                  }
                                };
                                acc1290.add(s1292);
                              }
                              acc1290.done()
                            };
                            rt.keep(k1321, &v);
                            v
                          }
                        };
                        acc1285.add(s1287);
                      }
                      acc1285.done()
                    };
                    rt.keep(k1323, &v);
                    v
                  }
                };
                acc1280.add(s1282);
              }
              acc1280.done()
            };
            rt.keep(k1325, &v);
            v
          }
        };
        acc1274.add(s1276);
      }
      acc1274.done()
    };
    let s1328 = zp::raf(b0, &i.l[1]);
    let s1327 = {
      let mut acc1331 = zp::Acc::new();
      for (h1329, t1330) in zp::groups(&s1328) {
        rt.tick();
        let hp1334 = [h1329];
        let mut k1397 = rt.key(0x1b48f28f6540e177);
        let hs1398 = rt.token(&t1330);
        k1397.hash(hs1398);
        k1397.path(&hp1334);
        k1397.path(a0);
        k1397.path(a1);
        let s1333 = match rt.look(&k1397) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1337 = zp::Acc::new();
              for (h1335, t1336) in zp::groups(&t1330) {
                rt.tick();
                let hp1340 = [h1335];
                let p1341 = zp::cat_path(&hp1334, &hp1340);
                let mut k1395 = rt.key(0x8e9774a3d526b2de);
                let hs1396 = rt.token(&t1336);
                k1395.hash(hs1396);
                k1395.path(&p1341);
                k1395.path(a0);
                k1395.path(a1);
                let s1339 = match rt.look(&k1395) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1344 = zp::Acc::new();
                      for (h1342, t1343) in zp::groups(&t1336) {
                        rt.tick();
                        let hp1347 = [h1342];
                        let p1348 = zp::cat_path(&p1341, &hp1347);
                        let mut k1393 = rt.key(0xa0846ee55eda1ce3);
                        let hs1394 = rt.token(&t1343);
                        k1393.hash(hs1394);
                        k1393.path(&p1348);
                        k1393.path(a0);
                        k1393.path(a1);
                        let s1346 = match rt.look(&k1393) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1351 = zp::Acc::new();
                              for (h1349, t1350) in zp::groups(&t1343) {
                                rt.tick();
                                let hp1354 = [h1349];
                                let p1355 = zp::cat_path(&p1348, &hp1354);
                                let mut k1391 = rt.key(0x151cee742de7fc50);
                                let hs1392 = rt.token(&t1350);
                                k1391.hash(hs1392);
                                k1391.path(&p1355);
                                k1391.path(a0);
                                k1391.path(a1);
                                let s1353 = match rt.look(&k1391) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1358 = zp::Acc::new();
                                      for (h1356, t1357) in zp::groups(&t1350) {
                                        rt.tick();
                                        let hp1361 = [h1356];
                                        let p1362 = zp::cat_path(&p1355, &hp1361);
                                        let mut k1389 = rt.key(0x568c5863646ec0c6);
                                        let hs1390 = rt.token(&t1357);
                                        k1389.hash(hs1390);
                                        k1389.path(&p1362);
                                        k1389.path(a0);
                                        k1389.path(a1);
                                        let s1360 = match rt.look(&k1389) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1365 = zp::Acc::new();
                                              for (h1363, t1364) in zp::groups(&t1357) {
                                                rt.tick();
                                                let hp1368 = [h1363];
                                                let p1369 = zp::cat_path(&p1362, &hp1368);
                                                let mut k1387 = rt.key(0x99ba215b81ca2466);
                                                let hs1388 = rt.token(&t1364);
                                                k1387.hash(hs1388);
                                                k1387.path(&p1369);
                                                k1387.path(a0);
                                                k1387.path(a1);
                                                let s1367 = match rt.look(&k1387) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1372 = zp::Acc::new();
                                                for (h1370, t1371) in zp::groups(&t1364) {
                                                rt.tick();
                                                let hp1375 = [h1370];
                                                let p1376 = zp::cat_path(&p1369, &hp1375);
                                                let mut k1385 = rt.key(0x1b847be9aae49140);
                                                let hs1386 = rt.token(&t1371);
                                                k1385.hash(hs1386);
                                                k1385.path(&p1376);
                                                k1385.path(a0);
                                                k1385.path(a1);
                                                let s1374 = match rt.look(&k1385) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1379 = zp::Acc::new();
                                                for (h1377, t1378) in zp::groups(&t1371) {
                                                rt.tick();
                                                let hp1381 = [h1377];
                                                let p1382 = zp::cat_path(&p1376, &hp1381);
                                                let p1383 = zp::cat_path(a0, &p1382);
                                                let s1384 = r13(rt, i, &p1383, a1, &t1378);
                                                acc1379.add(s1384);
                                                }
                                                acc1379.done()
                                                    };
                                                    rt.keep(k1385, &v);
                                                    v
                                                  }
                                                };
                                                acc1372.add(s1374);
                                                }
                                                acc1372.done()
                                                    };
                                                    rt.keep(k1387, &v);
                                                    v
                                                  }
                                                };
                                                acc1365.add(s1367);
                                              }
                                              acc1365.done()
                                            };
                                            rt.keep(k1389, &v);
                                            v
                                          }
                                        };
                                        acc1358.add(s1360);
                                      }
                                      acc1358.done()
                                    };
                                    rt.keep(k1391, &v);
                                    v
                                  }
                                };
                                acc1351.add(s1353);
                              }
                              acc1351.done()
                            };
                            rt.keep(k1393, &v);
                            v
                          }
                        };
                        acc1344.add(s1346);
                      }
                      acc1344.done()
                    };
                    rt.keep(k1395, &v);
                    v
                  }
                };
                acc1337.add(s1339);
              }
              acc1337.done()
            };
            rt.keep(k1397, &v);
            v
          }
        };
        acc1331.add(s1333);
      }
      acc1331.done()
    };
    let s1399 = zp::union(&s1270, &s1327);
    let res1269 = s1399;
    rt.leave();
    rt.keep(k1268, &res1269);
    res1269
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1400 = rt.key(15);
    k1400.path(a0);
    k1400.path(a1);
    k1400.space(rt, b0);
    if let Some(v) = rt.look(&k1400) {
        return v;
    }
    rt.enter();
    let s1403 = zp::res(b0, &i.l[1]);
    let p1404 = zp::cat_path(a0, &i.k[1]);
    let s1402 = {
      let mut acc1407 = zp::Acc::new();
      for (h1405, t1406) in zp::groups(&s1403) {
        rt.tick();
        let mut k1409 = rt.key(0x0650b422bca87976);
        k1409.byte(h1405);
        k1409.space(rt, &t1406);
        k1409.path(&p1404);
        k1409.path(a1);
        let r1408 = match rt.look(&k1409) {
          Some(v) => v,
          None => {
            let mut k1465 = rt.key(0xe9329a22224d05be);
            let hs1466 = rt.token(&t1406);
            k1465.hash(hs1466);
            k1465.path(&p1404);
            k1465.path(a1);
            let s1410 = match rt.look(&k1465) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1413 = zp::Acc::new();
                  for (h1411, t1412) in zp::groups(&t1406) {
                    rt.tick();
                    let mut k1415 = rt.key(0x16cd65ddddb2fa41);
                    k1415.byte(h1411);
                    k1415.space(rt, &t1412);
                    k1415.path(&p1404);
                    k1415.path(a1);
                    let r1414 = match rt.look(&k1415) {
                      Some(v) => v,
                      None => {
                        let mut k1463 = rt.key(0xc3ecb9305f7892e5);
                        let hs1464 = rt.token(&t1412);
                        k1463.hash(hs1464);
                        k1463.path(&p1404);
                        k1463.path(a1);
                        let s1416 = match rt.look(&k1463) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1419 = zp::Acc::new();
                              for (h1417, t1418) in zp::groups(&t1412) {
                                rt.tick();
                                let mut k1421 = rt.key(0x3c1346cfa0876d1a);
                                k1421.byte(h1417);
                                k1421.space(rt, &t1418);
                                k1421.path(&p1404);
                                k1421.path(a1);
                                let r1420 = match rt.look(&k1421) {
                                  Some(v) => v,
                                  None => {
                                    let mut k1461 = rt.key(0x1f123f14a187c2a2);
                                    let hs1462 = rt.token(&t1418);
                                    k1461.hash(hs1462);
                                    k1461.path(&p1404);
                                    k1461.path(a1);
                                    let s1422 = match rt.look(&k1461) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1425 = zp::Acc::new();
                                          for (h1423, t1424) in zp::groups(&t1418) {
                                            rt.tick();
                                            let mut k1427 = rt.key(0xe0edc0eb5e783d5d);
                                            k1427.byte(h1423);
                                            k1427.space(rt, &t1424);
                                            k1427.path(&p1404);
                                            k1427.path(a1);
                                            let r1426 = match rt.look(&k1427) {
                                              Some(v) => v,
                                              None => {
                                                let mut k1459 = rt.key(0x0c226331e36e93d5);
                                                let hs1460 = rt.token(&t1424);
                                                k1459.hash(hs1460);
                                                k1459.path(&p1404);
                                                k1459.path(a1);
                                                let s1428 = match rt.look(&k1459) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1431 = zp::Acc::new();
                                                for (h1429, t1430) in zp::groups(&t1424) {
                                                rt.tick();
                                                let mut k1433 = rt.key(0xf3dd9cce1c916c2a);
                                                k1433.byte(h1429);
                                                k1433.space(rt, &t1430);
                                                k1433.path(&p1404);
                                                k1433.path(a1);
                                                let r1432 = match rt.look(&k1433) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1457 = rt.key(0x2b7b0c546f8761de);
                                                let hs1458 = rt.token(&t1430);
                                                k1457.hash(hs1458);
                                                k1457.path(&p1404);
                                                k1457.path(a1);
                                                let s1434 = match rt.look(&k1457) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1437 = zp::Acc::new();
                                                for (h1435, t1436) in zp::groups(&t1430) {
                                                rt.tick();
                                                let mut k1439 = rt.key(0xd484f3ab90789e21);
                                                k1439.byte(h1435);
                                                k1439.space(rt, &t1436);
                                                k1439.path(&p1404);
                                                k1439.path(a1);
                                                let r1438 = match rt.look(&k1439) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1455 = rt.key(0xaeb3fddce49f9a5c);
                                                let hs1456 = rt.token(&t1436);
                                                k1455.hash(hs1456);
                                                k1455.path(&p1404);
                                                k1455.path(a1);
                                                let s1440 = match rt.look(&k1455) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1443 = zp::Acc::new();
                                                for (h1441, t1442) in zp::groups(&t1436) {
                                                rt.tick();
                                                let mut k1445 = rt.key(0x514c02231b6065a3);
                                                k1445.byte(h1441);
                                                k1445.space(rt, &t1442);
                                                k1445.path(&p1404);
                                                k1445.path(a1);
                                                let r1444 = match rt.look(&k1445) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1453 = rt.key(0xe6f0815dae99ae78);
                                                let hs1454 = rt.token(&t1442);
                                                k1453.hash(hs1454);
                                                k1453.path(&p1404);
                                                k1453.path(a1);
                                                let s1446 = match rt.look(&k1453) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1449 = zp::Acc::new();
                                                for (h1447, t1448) in zp::groups(&t1442) {
                                                rt.tick();
                                                let mut k1451 = rt.key(0x190f7ea251665187);
                                                k1451.byte(h1447);
                                                k1451.space(rt, &t1448);
                                                k1451.path(&p1404);
                                                k1451.path(a1);
                                                let r1450 = match rt.look(&k1451) {
                                                  Some(v) => v,
                                                  None => {
                                                let s1452 = r20(rt, i, &p1404, a1, &t1448);
                                                let v = s1452;
                                                rt.keep(k1451, &v);
                                                v
                                                  }
                                                };
                                                acc1449.add(r1450);
                                                }
                                                acc1449.done()
                                                    };
                                                    rt.keep(k1453, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1446;
                                                rt.keep(k1445, &v);
                                                v
                                                  }
                                                };
                                                acc1443.add(r1444);
                                                }
                                                acc1443.done()
                                                    };
                                                    rt.keep(k1455, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1440;
                                                rt.keep(k1439, &v);
                                                v
                                                  }
                                                };
                                                acc1437.add(r1438);
                                                }
                                                acc1437.done()
                                                    };
                                                    rt.keep(k1457, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1434;
                                                rt.keep(k1433, &v);
                                                v
                                                  }
                                                };
                                                acc1431.add(r1432);
                                                }
                                                acc1431.done()
                                                    };
                                                    rt.keep(k1459, &v);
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
                                        rt.keep(k1461, &v);
                                        v
                                      }
                                    };
                                    let v = s1422;
                                    rt.keep(k1421, &v);
                                    v
                                  }
                                };
                                acc1419.add(r1420);
                              }
                              acc1419.done()
                            };
                            rt.keep(k1463, &v);
                            v
                          }
                        };
                        let v = s1416;
                        rt.keep(k1415, &v);
                        v
                      }
                    };
                    acc1413.add(r1414);
                  }
                  acc1413.done()
                };
                rt.keep(k1465, &v);
                v
              }
            };
            let v = s1410;
            rt.keep(k1409, &v);
            v
          }
        };
        acc1407.add(r1408);
      }
      acc1407.done()
    };
    let s1468 = zp::raf(b0, &i.l[1]);
    let s1467 = {
      let mut acc1471 = zp::Acc::new();
      for (h1469, t1470) in zp::groups(&s1468) {
        rt.tick();
        let mut k1473 = rt.key(0xf03bd810003faa5c);
        k1473.byte(h1469);
        k1473.space(rt, &t1470);
        k1473.path(a0);
        k1473.path(a1);
        let r1472 = match rt.look(&k1473) {
          Some(v) => v,
          None => {
            let hp1475 = [h1469];
            let mut k1545 = rt.key(0x44a0c20eac0aba68);
            let hs1546 = rt.token(&t1470);
            k1545.hash(hs1546);
            k1545.path(&hp1475);
            k1545.path(a0);
            k1545.path(a1);
            let s1474 = match rt.look(&k1545) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1478 = zp::Acc::new();
                  for (h1476, t1477) in zp::groups(&t1470) {
                    rt.tick();
                    let mut k1480 = rt.key(0xbb5f3df153f54597);
                    k1480.byte(h1476);
                    k1480.space(rt, &t1477);
                    k1480.path(&hp1475);
                    k1480.path(a0);
                    k1480.path(a1);
                    let r1479 = match rt.look(&k1480) {
                      Some(v) => v,
                      None => {
                        let hp1482 = [h1476];
                        let p1483 = zp::cat_path(&hp1475, &hp1482);
                        let mut k1543 = rt.key(0x0e51fee96cf81d5c);
                        let hs1544 = rt.token(&t1477);
                        k1543.hash(hs1544);
                        k1543.path(&p1483);
                        k1543.path(a0);
                        k1543.path(a1);
                        let s1481 = match rt.look(&k1543) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1486 = zp::Acc::new();
                              for (h1484, t1485) in zp::groups(&t1477) {
                                rt.tick();
                                let mut k1488 = rt.key(0xf1ae01169307e2a3);
                                k1488.byte(h1484);
                                k1488.space(rt, &t1485);
                                k1488.path(&p1483);
                                k1488.path(a0);
                                k1488.path(a1);
                                let r1487 = match rt.look(&k1488) {
                                  Some(v) => v,
                                  None => {
                                    let hp1490 = [h1484];
                                    let p1491 = zp::cat_path(&p1483, &hp1490);
                                    let mut k1541 = rt.key(0x05ba3302ce3bf0f8);
                                    let hs1542 = rt.token(&t1485);
                                    k1541.hash(hs1542);
                                    k1541.path(&p1491);
                                    k1541.path(a0);
                                    k1541.path(a1);
                                    let s1489 = match rt.look(&k1541) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1494 = zp::Acc::new();
                                          for (h1492, t1493) in zp::groups(&t1485) {
                                            rt.tick();
                                            let mut k1496 = rt.key(0xfa45ccfd31c40f07);
                                            k1496.byte(h1492);
                                            k1496.space(rt, &t1493);
                                            k1496.path(&p1491);
                                            k1496.path(a0);
                                            k1496.path(a1);
                                            let r1495 = match rt.look(&k1496) {
                                              Some(v) => v,
                                              None => {
                                                let hp1498 = [h1492];
                                                let p1499 = zp::cat_path(&p1491, &hp1498);
                                                let mut k1539 = rt.key(0xdaea3b754e4550fa);
                                                let hs1540 = rt.token(&t1493);
                                                k1539.hash(hs1540);
                                                k1539.path(&p1499);
                                                k1539.path(a0);
                                                k1539.path(a1);
                                                let s1497 = match rt.look(&k1539) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1502 = zp::Acc::new();
                                                for (h1500, t1501) in zp::groups(&t1493) {
                                                rt.tick();
                                                let mut k1504 = rt.key(0x2515c48ab1baaf05);
                                                k1504.byte(h1500);
                                                k1504.space(rt, &t1501);
                                                k1504.path(&p1499);
                                                k1504.path(a0);
                                                k1504.path(a1);
                                                let r1503 = match rt.look(&k1504) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1506 = [h1500];
                                                let p1507 = zp::cat_path(&p1499, &hp1506);
                                                let mut k1537 = rt.key(0x3edbc561f43633ca);
                                                let hs1538 = rt.token(&t1501);
                                                k1537.hash(hs1538);
                                                k1537.path(&p1507);
                                                k1537.path(a0);
                                                k1537.path(a1);
                                                let s1505 = match rt.look(&k1537) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1510 = zp::Acc::new();
                                                for (h1508, t1509) in zp::groups(&t1501) {
                                                rt.tick();
                                                let mut k1512 = rt.key(0xc1243a9e0bc9cc35);
                                                k1512.byte(h1508);
                                                k1512.space(rt, &t1509);
                                                k1512.path(&p1507);
                                                k1512.path(a0);
                                                k1512.path(a1);
                                                let r1511 = match rt.look(&k1512) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1514 = [h1508];
                                                let p1515 = zp::cat_path(&p1507, &hp1514);
                                                let mut k1535 = rt.key(0xa0d96ad97b8db6b2);
                                                let hs1536 = rt.token(&t1509);
                                                k1535.hash(hs1536);
                                                k1535.path(&p1515);
                                                k1535.path(a0);
                                                k1535.path(a1);
                                                let s1513 = match rt.look(&k1535) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1518 = zp::Acc::new();
                                                for (h1516, t1517) in zp::groups(&t1509) {
                                                rt.tick();
                                                let mut k1520 = rt.key(0x5f2695268472494d);
                                                k1520.byte(h1516);
                                                k1520.space(rt, &t1517);
                                                k1520.path(&p1515);
                                                k1520.path(a0);
                                                k1520.path(a1);
                                                let r1519 = match rt.look(&k1520) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1522 = [h1516];
                                                let p1523 = zp::cat_path(&p1515, &hp1522);
                                                let mut k1533 = rt.key(0x28927ee4b5d4a2e4);
                                                let hs1534 = rt.token(&t1517);
                                                k1533.hash(hs1534);
                                                k1533.path(&p1523);
                                                k1533.path(a0);
                                                k1533.path(a1);
                                                let s1521 = match rt.look(&k1533) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1526 = zp::Acc::new();
                                                for (h1524, t1525) in zp::groups(&t1517) {
                                                rt.tick();
                                                let mut k1528 = rt.key(0xd76d811b4a2b5d1b);
                                                k1528.byte(h1524);
                                                k1528.space(rt, &t1525);
                                                k1528.path(&p1523);
                                                k1528.path(a0);
                                                k1528.path(a1);
                                                let r1527 = match rt.look(&k1528) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1529 = [h1524];
                                                let p1530 = zp::cat_path(&p1523, &hp1529);
                                                let p1531 = zp::cat_path(a0, &p1530);
                                                let s1532 = r14(rt, i, &p1531, a1, &t1525);
                                                let v = s1532;
                                                rt.keep(k1528, &v);
                                                v
                                                  }
                                                };
                                                acc1526.add(r1527);
                                                }
                                                acc1526.done()
                                                    };
                                                    rt.keep(k1533, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1521;
                                                rt.keep(k1520, &v);
                                                v
                                                  }
                                                };
                                                acc1518.add(r1519);
                                                }
                                                acc1518.done()
                                                    };
                                                    rt.keep(k1535, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1513;
                                                rt.keep(k1512, &v);
                                                v
                                                  }
                                                };
                                                acc1510.add(r1511);
                                                }
                                                acc1510.done()
                                                    };
                                                    rt.keep(k1537, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1505;
                                                rt.keep(k1504, &v);
                                                v
                                                  }
                                                };
                                                acc1502.add(r1503);
                                                }
                                                acc1502.done()
                                                    };
                                                    rt.keep(k1539, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1497;
                                                rt.keep(k1496, &v);
                                                v
                                              }
                                            };
                                            acc1494.add(r1495);
                                          }
                                          acc1494.done()
                                        };
                                        rt.keep(k1541, &v);
                                        v
                                      }
                                    };
                                    let v = s1489;
                                    rt.keep(k1488, &v);
                                    v
                                  }
                                };
                                acc1486.add(r1487);
                              }
                              acc1486.done()
                            };
                            rt.keep(k1543, &v);
                            v
                          }
                        };
                        let v = s1481;
                        rt.keep(k1480, &v);
                        v
                      }
                    };
                    acc1478.add(r1479);
                  }
                  acc1478.done()
                };
                rt.keep(k1545, &v);
                v
              }
            };
            let v = s1474;
            rt.keep(k1473, &v);
            v
          }
        };
        acc1471.add(r1472);
      }
      acc1471.done()
    };
    let s1547 = zp::union(&s1402, &s1467);
    let res1401 = s1547;
    rt.leave();
    rt.keep(k1400, &res1401);
    res1401
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1548 = rt.key(16);
    k1548.path(a0);
    k1548.space(rt, b0);
    if let Some(v) = rt.look(&k1548) {
        return v;
    }
    rt.enter();
    let s1550 = r21(rt, i, &i.k[0], a0, b0);
    let res1549 = s1550;
    rt.leave();
    rt.keep(k1548, &res1549);
    res1549
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1551 = rt.key(17);
    k1551.path(a0);
    k1551.space(rt, b0);
    if let Some(v) = rt.look(&k1551) {
        return v;
    }
    rt.enter();
    let s1553 = r22(rt, i, &i.k[0], a0, b0);
    let res1552 = s1553;
    rt.leave();
    rt.keep(k1551, &res1552);
    res1552
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1554 = rt.key(18);
    k1554.path(a0);
    k1554.space(rt, b0);
    if let Some(v) = rt.look(&k1554) {
        return v;
    }
    rt.enter();
    let s1556 = r23(rt, i, &i.k[0], a0, b0);
    let res1555 = s1556;
    rt.leave();
    rt.keep(k1554, &res1555);
    res1555
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1557 = rt.key(19);
    k1557.path(a0);
    k1557.space(rt, b0);
    if let Some(v) = rt.look(&k1557) {
        return v;
    }
    rt.enter();
    let s1559 = r24(rt, i, &i.k[0], a0, b0);
    let res1558 = s1559;
    rt.leave();
    rt.keep(k1557, &res1558);
    res1558
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1560 = rt.key(20);
    k1560.path(a0);
    k1560.path(a1);
    k1560.space(rt, b0);
    if let Some(v) = rt.look(&k1560) {
        return v;
    }
    rt.enter();
    let s1562 = zp::wrap(&i.l[6], &i.k[2]);
    let s1563 = zp::wrap(&i.l[7], &i.k[3]);
    let s1564 = zp::wrap(&i.l[8], &i.k[4]);
    let s1565 = zp::wrap(&i.l[7], &i.k[5]);
    let s1566 = zp::wrap(&i.l[6], &i.k[6]);
    let s1567 = zp::wrap(&i.l[9], &i.k[7]);
    let s1568 = zp::wrap(&i.l[8], &i.k[8]);
    let s1569 = zp::wrap(&i.l[9], &i.k[9]);
    let s1570 = zp::union_all(&[&s1562, &s1563, &s1564, &s1565, &s1566, &s1567, &s1568, &s1569]);
    let s1571 = r25(rt, i, &i.k[0], &s1570);
    let s1572 = zp::unwrap(&s1571, a1);
    let s1573 = r26(rt, i, &i.k[0], a0, &s1572, b0);
    let res1561 = s1573;
    rt.leave();
    rt.keep(k1560, &res1561);
    res1561
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1574 = rt.key(21);
    k1574.path(a0);
    k1574.path(a1);
    k1574.space(rt, b0);
    if let Some(v) = rt.look(&k1574) {
        return v;
    }
    rt.enter();
    let s1576 = zp::wrap(&i.l[6], &i.k[2]);
    let s1577 = zp::wrap(&i.l[7], &i.k[3]);
    let s1578 = zp::wrap(&i.l[8], &i.k[4]);
    let s1579 = zp::wrap(&i.l[7], &i.k[5]);
    let s1580 = zp::wrap(&i.l[6], &i.k[6]);
    let s1581 = zp::wrap(&i.l[9], &i.k[7]);
    let s1582 = zp::wrap(&i.l[8], &i.k[8]);
    let s1583 = zp::wrap(&i.l[9], &i.k[9]);
    let s1584 = zp::union_all(&[&s1576, &s1577, &s1578, &s1579, &s1580, &s1581, &s1582, &s1583]);
    let s1585 = r25(rt, i, &i.k[0], &s1584);
    let p1586 = zp::cat_path(a1, a0);
    let p1587 = zp::cat_path(&p1586, a1);
    let s1588 = zp::unwrap(&s1585, &p1587);
    let s1589 = r27(rt, i, &i.k[0], &s1588, b0);
    let res1575 = s1589;
    rt.leave();
    rt.keep(k1574, &res1575);
    res1575
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1590 = rt.key(22);
    k1590.path(a0);
    k1590.path(a1);
    k1590.space(rt, b0);
    if let Some(v) = rt.look(&k1590) {
        return v;
    }
    rt.enter();
    let s1593 = zp::res(b0, &i.l[1]);
    let p1599 = zp::cat_path(a0, &i.k[1]);
    let s1592 = {
      let mut acc1596 = zp::Acc::new();
      for (h1594, t1595) in zp::groups(&s1593) {
        rt.tick();
        let mut k1647 = rt.key(0x9a2769ca74659ae8);
        let hs1648 = rt.token(&t1595);
        k1647.hash(hs1648);
        k1647.path(&p1599);
        k1647.path(a1);
        let s1598 = match rt.look(&k1647) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1602 = zp::Acc::new();
              for (h1600, t1601) in zp::groups(&t1595) {
                rt.tick();
                let mut k1645 = rt.key(0x9e68c72c13def275);
                let hs1646 = rt.token(&t1601);
                k1645.hash(hs1646);
                k1645.path(&p1599);
                k1645.path(a1);
                let s1604 = match rt.look(&k1645) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1607 = zp::Acc::new();
                      for (h1605, t1606) in zp::groups(&t1601) {
                        rt.tick();
                        let mut k1643 = rt.key(0x66d413b0dae1e668);
                        let hs1644 = rt.token(&t1606);
                        k1643.hash(hs1644);
                        k1643.path(&p1599);
                        k1643.path(a1);
                        let s1609 = match rt.look(&k1643) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1612 = zp::Acc::new();
                              for (h1610, t1611) in zp::groups(&t1606) {
                                rt.tick();
                                let mut k1641 = rt.key(0xd36044c589a3af10);
                                let hs1642 = rt.token(&t1611);
                                k1641.hash(hs1642);
                                k1641.path(&p1599);
                                k1641.path(a1);
                                let s1614 = match rt.look(&k1641) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1617 = zp::Acc::new();
                                      for (h1615, t1616) in zp::groups(&t1611) {
                                        rt.tick();
                                        let mut k1639 = rt.key(0x3912392355f13e66);
                                        let hs1640 = rt.token(&t1616);
                                        k1639.hash(hs1640);
                                        k1639.path(&p1599);
                                        k1639.path(a1);
                                        let s1619 = match rt.look(&k1639) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1622 = zp::Acc::new();
                                              for (h1620, t1621) in zp::groups(&t1616) {
                                                rt.tick();
                                                let mut k1637 = rt.key(0x3abee996e61d118a);
                                                let hs1638 = rt.token(&t1621);
                                                k1637.hash(hs1638);
                                                k1637.path(&p1599);
                                                k1637.path(a1);
                                                let s1624 = match rt.look(&k1637) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1627 = zp::Acc::new();
                                                for (h1625, t1626) in zp::groups(&t1621) {
                                                rt.tick();
                                                let mut k1635 = rt.key(0xf04d4a225cca181c);
                                                let hs1636 = rt.token(&t1626);
                                                k1635.hash(hs1636);
                                                k1635.path(&p1599);
                                                k1635.path(a1);
                                                let s1629 = match rt.look(&k1635) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1632 = zp::Acc::new();
                                                for (h1630, t1631) in zp::groups(&t1626) {
                                                rt.tick();
                                                let s1634 = r28(rt, i, &p1599, a1, &t1631);
                                                acc1632.add(s1634);
                                                }
                                                acc1632.done()
                                                    };
                                                    rt.keep(k1635, &v);
                                                    v
                                                  }
                                                };
                                                acc1627.add(s1629);
                                                }
                                                acc1627.done()
                                                    };
                                                    rt.keep(k1637, &v);
                                                    v
                                                  }
                                                };
                                                acc1622.add(s1624);
                                              }
                                              acc1622.done()
                                            };
                                            rt.keep(k1639, &v);
                                            v
                                          }
                                        };
                                        acc1617.add(s1619);
                                      }
                                      acc1617.done()
                                    };
                                    rt.keep(k1641, &v);
                                    v
                                  }
                                };
                                acc1612.add(s1614);
                              }
                              acc1612.done()
                            };
                            rt.keep(k1643, &v);
                            v
                          }
                        };
                        acc1607.add(s1609);
                      }
                      acc1607.done()
                    };
                    rt.keep(k1645, &v);
                    v
                  }
                };
                acc1602.add(s1604);
              }
              acc1602.done()
            };
            rt.keep(k1647, &v);
            v
          }
        };
        acc1596.add(s1598);
      }
      acc1596.done()
    };
    let s1650 = zp::raf(b0, &i.l[1]);
    let s1649 = {
      let mut acc1653 = zp::Acc::new();
      for (h1651, t1652) in zp::groups(&s1650) {
        rt.tick();
        let hp1656 = [h1651];
        let mut k1719 = rt.key(0xb157853e11863e89);
        let hs1720 = rt.token(&t1652);
        k1719.hash(hs1720);
        k1719.path(&hp1656);
        k1719.path(a0);
        k1719.path(a1);
        let s1655 = match rt.look(&k1719) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1659 = zp::Acc::new();
              for (h1657, t1658) in zp::groups(&t1652) {
                rt.tick();
                let hp1662 = [h1657];
                let p1663 = zp::cat_path(&hp1656, &hp1662);
                let mut k1717 = rt.key(0xa20ba8e0d3455b93);
                let hs1718 = rt.token(&t1658);
                k1717.hash(hs1718);
                k1717.path(&p1663);
                k1717.path(a0);
                k1717.path(a1);
                let s1661 = match rt.look(&k1717) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1666 = zp::Acc::new();
                      for (h1664, t1665) in zp::groups(&t1658) {
                        rt.tick();
                        let hp1669 = [h1664];
                        let p1670 = zp::cat_path(&p1663, &hp1669);
                        let mut k1715 = rt.key(0xa52d3659e040c491);
                        let hs1716 = rt.token(&t1665);
                        k1715.hash(hs1716);
                        k1715.path(&p1670);
                        k1715.path(a0);
                        k1715.path(a1);
                        let s1668 = match rt.look(&k1715) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1673 = zp::Acc::new();
                              for (h1671, t1672) in zp::groups(&t1665) {
                                rt.tick();
                                let hp1676 = [h1671];
                                let p1677 = zp::cat_path(&p1670, &hp1676);
                                let mut k1713 = rt.key(0x1b8f490ff1f18019);
                                let hs1714 = rt.token(&t1672);
                                k1713.hash(hs1714);
                                k1713.path(&p1677);
                                k1713.path(a0);
                                k1713.path(a1);
                                let s1675 = match rt.look(&k1713) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1680 = zp::Acc::new();
                                      for (h1678, t1679) in zp::groups(&t1672) {
                                        rt.tick();
                                        let hp1683 = [h1678];
                                        let p1684 = zp::cat_path(&p1677, &hp1683);
                                        let mut k1711 = rt.key(0x03116e554eb4999b);
                                        let hs1712 = rt.token(&t1679);
                                        k1711.hash(hs1712);
                                        k1711.path(&p1684);
                                        k1711.path(a0);
                                        k1711.path(a1);
                                        let s1682 = match rt.look(&k1711) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1687 = zp::Acc::new();
                                              for (h1685, t1686) in zp::groups(&t1679) {
                                                rt.tick();
                                                let hp1690 = [h1685];
                                                let p1691 = zp::cat_path(&p1684, &hp1690);
                                                let mut k1709 = rt.key(0xe1b712fb37f1e49f);
                                                let hs1710 = rt.token(&t1686);
                                                k1709.hash(hs1710);
                                                k1709.path(&p1691);
                                                k1709.path(a0);
                                                k1709.path(a1);
                                                let s1689 = match rt.look(&k1709) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1694 = zp::Acc::new();
                                                for (h1692, t1693) in zp::groups(&t1686) {
                                                rt.tick();
                                                let hp1697 = [h1692];
                                                let p1698 = zp::cat_path(&p1691, &hp1697);
                                                let mut k1707 = rt.key(0x620ceb7963abbc82);
                                                let hs1708 = rt.token(&t1693);
                                                k1707.hash(hs1708);
                                                k1707.path(&p1698);
                                                k1707.path(a0);
                                                k1707.path(a1);
                                                let s1696 = match rt.look(&k1707) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1701 = zp::Acc::new();
                                                for (h1699, t1700) in zp::groups(&t1693) {
                                                rt.tick();
                                                let hp1703 = [h1699];
                                                let p1704 = zp::cat_path(&p1698, &hp1703);
                                                let p1705 = zp::cat_path(a0, &p1704);
                                                let s1706 = r21(rt, i, &p1705, a1, &t1700);
                                                acc1701.add(s1706);
                                                }
                                                acc1701.done()
                                                    };
                                                    rt.keep(k1707, &v);
                                                    v
                                                  }
                                                };
                                                acc1694.add(s1696);
                                                }
                                                acc1694.done()
                                                    };
                                                    rt.keep(k1709, &v);
                                                    v
                                                  }
                                                };
                                                acc1687.add(s1689);
                                              }
                                              acc1687.done()
                                            };
                                            rt.keep(k1711, &v);
                                            v
                                          }
                                        };
                                        acc1680.add(s1682);
                                      }
                                      acc1680.done()
                                    };
                                    rt.keep(k1713, &v);
                                    v
                                  }
                                };
                                acc1673.add(s1675);
                              }
                              acc1673.done()
                            };
                            rt.keep(k1715, &v);
                            v
                          }
                        };
                        acc1666.add(s1668);
                      }
                      acc1666.done()
                    };
                    rt.keep(k1717, &v);
                    v
                  }
                };
                acc1659.add(s1661);
              }
              acc1659.done()
            };
            rt.keep(k1719, &v);
            v
          }
        };
        acc1653.add(s1655);
      }
      acc1653.done()
    };
    let s1721 = zp::union(&s1592, &s1649);
    let res1591 = s1721;
    rt.leave();
    rt.keep(k1590, &res1591);
    res1591
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1722 = rt.key(23);
    k1722.path(a0);
    k1722.path(a1);
    k1722.space(rt, b0);
    if let Some(v) = rt.look(&k1722) {
        return v;
    }
    rt.enter();
    let s1725 = zp::res(b0, &i.l[1]);
    let p1731 = zp::cat_path(a0, &i.k[1]);
    let s1724 = {
      let mut acc1728 = zp::Acc::new();
      for (h1726, t1727) in zp::groups(&s1725) {
        rt.tick();
        let mut k1779 = rt.key(0x1fdb97e8d614fbe5);
        let hs1780 = rt.token(&t1727);
        k1779.hash(hs1780);
        k1779.path(&p1731);
        k1779.path(a1);
        let s1730 = match rt.look(&k1779) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1734 = zp::Acc::new();
              for (h1732, t1733) in zp::groups(&t1727) {
                rt.tick();
                let mut k1777 = rt.key(0x387b1cdbc6d0011a);
                let hs1778 = rt.token(&t1733);
                k1777.hash(hs1778);
                k1777.path(&p1731);
                k1777.path(a1);
                let s1736 = match rt.look(&k1777) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1739 = zp::Acc::new();
                      for (h1737, t1738) in zp::groups(&t1733) {
                        rt.tick();
                        let mut k1775 = rt.key(0xbef18dce8e1a6175);
                        let hs1776 = rt.token(&t1738);
                        k1775.hash(hs1776);
                        k1775.path(&p1731);
                        k1775.path(a1);
                        let s1741 = match rt.look(&k1775) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1744 = zp::Acc::new();
                              for (h1742, t1743) in zp::groups(&t1738) {
                                rt.tick();
                                let mut k1773 = rt.key(0xbd20eb7902d20f56);
                                let hs1774 = rt.token(&t1743);
                                k1773.hash(hs1774);
                                k1773.path(&p1731);
                                k1773.path(a1);
                                let s1746 = match rt.look(&k1773) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1749 = zp::Acc::new();
                                      for (h1747, t1748) in zp::groups(&t1743) {
                                        rt.tick();
                                        let mut k1771 = rt.key(0x253fe26eebd1fd9d);
                                        let hs1772 = rt.token(&t1748);
                                        k1771.hash(hs1772);
                                        k1771.path(&p1731);
                                        k1771.path(a1);
                                        let s1751 = match rt.look(&k1771) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1754 = zp::Acc::new();
                                              for (h1752, t1753) in zp::groups(&t1748) {
                                                rt.tick();
                                                let mut k1769 = rt.key(0x6c472f3db139ffaa);
                                                let hs1770 = rt.token(&t1753);
                                                k1769.hash(hs1770);
                                                k1769.path(&p1731);
                                                k1769.path(a1);
                                                let s1756 = match rt.look(&k1769) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1759 = zp::Acc::new();
                                                for (h1757, t1758) in zp::groups(&t1753) {
                                                rt.tick();
                                                let mut k1767 = rt.key(0x29da3f3b1bf4895d);
                                                let hs1768 = rt.token(&t1758);
                                                k1767.hash(hs1768);
                                                k1767.path(&p1731);
                                                k1767.path(a1);
                                                let s1761 = match rt.look(&k1767) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1764 = zp::Acc::new();
                                                for (h1762, t1763) in zp::groups(&t1758) {
                                                rt.tick();
                                                let s1766 = r29(rt, i, &p1731, a1, &t1763);
                                                acc1764.add(s1766);
                                                }
                                                acc1764.done()
                                                    };
                                                    rt.keep(k1767, &v);
                                                    v
                                                  }
                                                };
                                                acc1759.add(s1761);
                                                }
                                                acc1759.done()
                                                    };
                                                    rt.keep(k1769, &v);
                                                    v
                                                  }
                                                };
                                                acc1754.add(s1756);
                                              }
                                              acc1754.done()
                                            };
                                            rt.keep(k1771, &v);
                                            v
                                          }
                                        };
                                        acc1749.add(s1751);
                                      }
                                      acc1749.done()
                                    };
                                    rt.keep(k1773, &v);
                                    v
                                  }
                                };
                                acc1744.add(s1746);
                              }
                              acc1744.done()
                            };
                            rt.keep(k1775, &v);
                            v
                          }
                        };
                        acc1739.add(s1741);
                      }
                      acc1739.done()
                    };
                    rt.keep(k1777, &v);
                    v
                  }
                };
                acc1734.add(s1736);
              }
              acc1734.done()
            };
            rt.keep(k1779, &v);
            v
          }
        };
        acc1728.add(s1730);
      }
      acc1728.done()
    };
    let s1782 = zp::raf(b0, &i.l[1]);
    let s1781 = {
      let mut acc1785 = zp::Acc::new();
      for (h1783, t1784) in zp::groups(&s1782) {
        rt.tick();
        let hp1788 = [h1783];
        let mut k1851 = rt.key(0x947caa734c3df314);
        let hs1852 = rt.token(&t1784);
        k1851.hash(hs1852);
        k1851.path(&hp1788);
        k1851.path(a0);
        k1851.path(a1);
        let s1787 = match rt.look(&k1851) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1791 = zp::Acc::new();
              for (h1789, t1790) in zp::groups(&t1784) {
                rt.tick();
                let hp1794 = [h1789];
                let p1795 = zp::cat_path(&hp1788, &hp1794);
                let mut k1849 = rt.key(0x62a41d2eecda18d7);
                let hs1850 = rt.token(&t1790);
                k1849.hash(hs1850);
                k1849.path(&p1795);
                k1849.path(a0);
                k1849.path(a1);
                let s1793 = match rt.look(&k1849) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1798 = zp::Acc::new();
                      for (h1796, t1797) in zp::groups(&t1790) {
                        rt.tick();
                        let hp1801 = [h1796];
                        let p1802 = zp::cat_path(&p1795, &hp1801);
                        let mut k1847 = rt.key(0x1b91cad8cee74bfd);
                        let hs1848 = rt.token(&t1797);
                        k1847.hash(hs1848);
                        k1847.path(&p1802);
                        k1847.path(a0);
                        k1847.path(a1);
                        let s1800 = match rt.look(&k1847) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1805 = zp::Acc::new();
                              for (h1803, t1804) in zp::groups(&t1797) {
                                rt.tick();
                                let hp1808 = [h1803];
                                let p1809 = zp::cat_path(&p1802, &hp1808);
                                let mut k1845 = rt.key(0x559f224981994e47);
                                let hs1846 = rt.token(&t1804);
                                k1845.hash(hs1846);
                                k1845.path(&p1809);
                                k1845.path(a0);
                                k1845.path(a1);
                                let s1807 = match rt.look(&k1845) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1812 = zp::Acc::new();
                                      for (h1810, t1811) in zp::groups(&t1804) {
                                        rt.tick();
                                        let hp1815 = [h1810];
                                        let p1816 = zp::cat_path(&p1809, &hp1815);
                                        let mut k1843 = rt.key(0x1a9f27916ef2496f);
                                        let hs1844 = rt.token(&t1811);
                                        k1843.hash(hs1844);
                                        k1843.path(&p1816);
                                        k1843.path(a0);
                                        k1843.path(a1);
                                        let s1814 = match rt.look(&k1843) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1819 = zp::Acc::new();
                                              for (h1817, t1818) in zp::groups(&t1811) {
                                                rt.tick();
                                                let hp1822 = [h1817];
                                                let p1823 = zp::cat_path(&p1816, &hp1822);
                                                let mut k1841 = rt.key(0xd2b2c4dad2281385);
                                                let hs1842 = rt.token(&t1818);
                                                k1841.hash(hs1842);
                                                k1841.path(&p1823);
                                                k1841.path(a0);
                                                k1841.path(a1);
                                                let s1821 = match rt.look(&k1841) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1826 = zp::Acc::new();
                                                for (h1824, t1825) in zp::groups(&t1818) {
                                                rt.tick();
                                                let hp1829 = [h1824];
                                                let p1830 = zp::cat_path(&p1823, &hp1829);
                                                let mut k1839 = rt.key(0x9aafc961466e1ce1);
                                                let hs1840 = rt.token(&t1825);
                                                k1839.hash(hs1840);
                                                k1839.path(&p1830);
                                                k1839.path(a0);
                                                k1839.path(a1);
                                                let s1828 = match rt.look(&k1839) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1833 = zp::Acc::new();
                                                for (h1831, t1832) in zp::groups(&t1825) {
                                                rt.tick();
                                                let hp1835 = [h1831];
                                                let p1836 = zp::cat_path(&p1830, &hp1835);
                                                let p1837 = zp::cat_path(a0, &p1836);
                                                let s1838 = r22(rt, i, &p1837, a1, &t1832);
                                                acc1833.add(s1838);
                                                }
                                                acc1833.done()
                                                    };
                                                    rt.keep(k1839, &v);
                                                    v
                                                  }
                                                };
                                                acc1826.add(s1828);
                                                }
                                                acc1826.done()
                                                    };
                                                    rt.keep(k1841, &v);
                                                    v
                                                  }
                                                };
                                                acc1819.add(s1821);
                                              }
                                              acc1819.done()
                                            };
                                            rt.keep(k1843, &v);
                                            v
                                          }
                                        };
                                        acc1812.add(s1814);
                                      }
                                      acc1812.done()
                                    };
                                    rt.keep(k1845, &v);
                                    v
                                  }
                                };
                                acc1805.add(s1807);
                              }
                              acc1805.done()
                            };
                            rt.keep(k1847, &v);
                            v
                          }
                        };
                        acc1798.add(s1800);
                      }
                      acc1798.done()
                    };
                    rt.keep(k1849, &v);
                    v
                  }
                };
                acc1791.add(s1793);
              }
              acc1791.done()
            };
            rt.keep(k1851, &v);
            v
          }
        };
        acc1785.add(s1787);
      }
      acc1785.done()
    };
    let s1853 = zp::union(&s1724, &s1781);
    let res1723 = s1853;
    rt.leave();
    rt.keep(k1722, &res1723);
    res1723
}

fn r23(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1854 = rt.key(24);
    k1854.path(a0);
    k1854.path(a1);
    k1854.space(rt, b0);
    if let Some(v) = rt.look(&k1854) {
        return v;
    }
    rt.enter();
    let s1857 = zp::res(b0, &i.l[1]);
    let p1863 = zp::cat_path(a0, &i.k[1]);
    let s1856 = {
      let mut acc1860 = zp::Acc::new();
      for (h1858, t1859) in zp::groups(&s1857) {
        rt.tick();
        let mut k1911 = rt.key(0x645d0fe63e108016);
        let hs1912 = rt.token(&t1859);
        k1911.hash(hs1912);
        k1911.path(&p1863);
        k1911.path(a1);
        let s1862 = match rt.look(&k1911) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1866 = zp::Acc::new();
              for (h1864, t1865) in zp::groups(&t1859) {
                rt.tick();
                let mut k1909 = rt.key(0x925c5639a87300b4);
                let hs1910 = rt.token(&t1865);
                k1909.hash(hs1910);
                k1909.path(&p1863);
                k1909.path(a1);
                let s1868 = match rt.look(&k1909) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1871 = zp::Acc::new();
                      for (h1869, t1870) in zp::groups(&t1865) {
                        rt.tick();
                        let mut k1907 = rt.key(0x16bae5592a558cb0);
                        let hs1908 = rt.token(&t1870);
                        k1907.hash(hs1908);
                        k1907.path(&p1863);
                        k1907.path(a1);
                        let s1873 = match rt.look(&k1907) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1876 = zp::Acc::new();
                              for (h1874, t1875) in zp::groups(&t1870) {
                                rt.tick();
                                let mut k1905 = rt.key(0x7227dce0a64678aa);
                                let hs1906 = rt.token(&t1875);
                                k1905.hash(hs1906);
                                k1905.path(&p1863);
                                k1905.path(a1);
                                let s1878 = match rt.look(&k1905) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1881 = zp::Acc::new();
                                      for (h1879, t1880) in zp::groups(&t1875) {
                                        rt.tick();
                                        let mut k1903 = rt.key(0x8f13836b15ace7c2);
                                        let hs1904 = rt.token(&t1880);
                                        k1903.hash(hs1904);
                                        k1903.path(&p1863);
                                        k1903.path(a1);
                                        let s1883 = match rt.look(&k1903) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1886 = zp::Acc::new();
                                              for (h1884, t1885) in zp::groups(&t1880) {
                                                rt.tick();
                                                let mut k1901 = rt.key(0x7021e12e68cb3b98);
                                                let hs1902 = rt.token(&t1885);
                                                k1901.hash(hs1902);
                                                k1901.path(&p1863);
                                                k1901.path(a1);
                                                let s1888 = match rt.look(&k1901) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1891 = zp::Acc::new();
                                                for (h1889, t1890) in zp::groups(&t1885) {
                                                rt.tick();
                                                let mut k1899 = rt.key(0x3523b25f45e2e44c);
                                                let hs1900 = rt.token(&t1890);
                                                k1899.hash(hs1900);
                                                k1899.path(&p1863);
                                                k1899.path(a1);
                                                let s1893 = match rt.look(&k1899) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1896 = zp::Acc::new();
                                                for (h1894, t1895) in zp::groups(&t1890) {
                                                rt.tick();
                                                let s1898 = r30(rt, i, &p1863, a1, &t1895);
                                                acc1896.add(s1898);
                                                }
                                                acc1896.done()
                                                    };
                                                    rt.keep(k1899, &v);
                                                    v
                                                  }
                                                };
                                                acc1891.add(s1893);
                                                }
                                                acc1891.done()
                                                    };
                                                    rt.keep(k1901, &v);
                                                    v
                                                  }
                                                };
                                                acc1886.add(s1888);
                                              }
                                              acc1886.done()
                                            };
                                            rt.keep(k1903, &v);
                                            v
                                          }
                                        };
                                        acc1881.add(s1883);
                                      }
                                      acc1881.done()
                                    };
                                    rt.keep(k1905, &v);
                                    v
                                  }
                                };
                                acc1876.add(s1878);
                              }
                              acc1876.done()
                            };
                            rt.keep(k1907, &v);
                            v
                          }
                        };
                        acc1871.add(s1873);
                      }
                      acc1871.done()
                    };
                    rt.keep(k1909, &v);
                    v
                  }
                };
                acc1866.add(s1868);
              }
              acc1866.done()
            };
            rt.keep(k1911, &v);
            v
          }
        };
        acc1860.add(s1862);
      }
      acc1860.done()
    };
    let s1914 = zp::raf(b0, &i.l[1]);
    let s1913 = {
      let mut acc1917 = zp::Acc::new();
      for (h1915, t1916) in zp::groups(&s1914) {
        rt.tick();
        let hp1920 = [h1915];
        let mut k1983 = rt.key(0x2aa41804bbe1de99);
        let hs1984 = rt.token(&t1916);
        k1983.hash(hs1984);
        k1983.path(&hp1920);
        k1983.path(a0);
        k1983.path(a1);
        let s1919 = match rt.look(&k1983) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1923 = zp::Acc::new();
              for (h1921, t1922) in zp::groups(&t1916) {
                rt.tick();
                let hp1926 = [h1921];
                let p1927 = zp::cat_path(&hp1920, &hp1926);
                let mut k1981 = rt.key(0x623aa36b2e8baa9b);
                let hs1982 = rt.token(&t1922);
                k1981.hash(hs1982);
                k1981.path(&p1927);
                k1981.path(a0);
                k1981.path(a1);
                let s1925 = match rt.look(&k1981) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1930 = zp::Acc::new();
                      for (h1928, t1929) in zp::groups(&t1922) {
                        rt.tick();
                        let hp1933 = [h1928];
                        let p1934 = zp::cat_path(&p1927, &hp1933);
                        let mut k1979 = rt.key(0x3f1e115c675fe7ce);
                        let hs1980 = rt.token(&t1929);
                        k1979.hash(hs1980);
                        k1979.path(&p1934);
                        k1979.path(a0);
                        k1979.path(a1);
                        let s1932 = match rt.look(&k1979) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1937 = zp::Acc::new();
                              for (h1935, t1936) in zp::groups(&t1929) {
                                rt.tick();
                                let hp1940 = [h1935];
                                let p1941 = zp::cat_path(&p1934, &hp1940);
                                let mut k1977 = rt.key(0x1dabb157777d952f);
                                let hs1978 = rt.token(&t1936);
                                k1977.hash(hs1978);
                                k1977.path(&p1941);
                                k1977.path(a0);
                                k1977.path(a1);
                                let s1939 = match rt.look(&k1977) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1944 = zp::Acc::new();
                                      for (h1942, t1943) in zp::groups(&t1936) {
                                        rt.tick();
                                        let hp1947 = [h1942];
                                        let p1948 = zp::cat_path(&p1941, &hp1947);
                                        let mut k1975 = rt.key(0x1365422ea4eedd6c);
                                        let hs1976 = rt.token(&t1943);
                                        k1975.hash(hs1976);
                                        k1975.path(&p1948);
                                        k1975.path(a0);
                                        k1975.path(a1);
                                        let s1946 = match rt.look(&k1975) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1951 = zp::Acc::new();
                                              for (h1949, t1950) in zp::groups(&t1943) {
                                                rt.tick();
                                                let hp1954 = [h1949];
                                                let p1955 = zp::cat_path(&p1948, &hp1954);
                                                let mut k1973 = rt.key(0x8cf070295c47d131);
                                                let hs1974 = rt.token(&t1950);
                                                k1973.hash(hs1974);
                                                k1973.path(&p1955);
                                                k1973.path(a0);
                                                k1973.path(a1);
                                                let s1953 = match rt.look(&k1973) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1958 = zp::Acc::new();
                                                for (h1956, t1957) in zp::groups(&t1950) {
                                                rt.tick();
                                                let hp1961 = [h1956];
                                                let p1962 = zp::cat_path(&p1955, &hp1961);
                                                let mut k1971 = rt.key(0xcd02582c4e028bea);
                                                let hs1972 = rt.token(&t1957);
                                                k1971.hash(hs1972);
                                                k1971.path(&p1962);
                                                k1971.path(a0);
                                                k1971.path(a1);
                                                let s1960 = match rt.look(&k1971) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1965 = zp::Acc::new();
                                                for (h1963, t1964) in zp::groups(&t1957) {
                                                rt.tick();
                                                let hp1967 = [h1963];
                                                let p1968 = zp::cat_path(&p1962, &hp1967);
                                                let p1969 = zp::cat_path(a0, &p1968);
                                                let s1970 = r23(rt, i, &p1969, a1, &t1964);
                                                acc1965.add(s1970);
                                                }
                                                acc1965.done()
                                                    };
                                                    rt.keep(k1971, &v);
                                                    v
                                                  }
                                                };
                                                acc1958.add(s1960);
                                                }
                                                acc1958.done()
                                                    };
                                                    rt.keep(k1973, &v);
                                                    v
                                                  }
                                                };
                                                acc1951.add(s1953);
                                              }
                                              acc1951.done()
                                            };
                                            rt.keep(k1975, &v);
                                            v
                                          }
                                        };
                                        acc1944.add(s1946);
                                      }
                                      acc1944.done()
                                    };
                                    rt.keep(k1977, &v);
                                    v
                                  }
                                };
                                acc1937.add(s1939);
                              }
                              acc1937.done()
                            };
                            rt.keep(k1979, &v);
                            v
                          }
                        };
                        acc1930.add(s1932);
                      }
                      acc1930.done()
                    };
                    rt.keep(k1981, &v);
                    v
                  }
                };
                acc1923.add(s1925);
              }
              acc1923.done()
            };
            rt.keep(k1983, &v);
            v
          }
        };
        acc1917.add(s1919);
      }
      acc1917.done()
    };
    let s1985 = zp::union(&s1856, &s1913);
    let res1855 = s1985;
    rt.leave();
    rt.keep(k1854, &res1855);
    res1855
}

fn r24(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1986 = rt.key(25);
    k1986.path(a0);
    k1986.path(a1);
    k1986.space(rt, b0);
    if let Some(v) = rt.look(&k1986) {
        return v;
    }
    rt.enter();
    let s1989 = zp::res(b0, &i.l[1]);
    let p1995 = zp::cat_path(a0, &i.k[1]);
    let s1988 = {
      let mut acc1992 = zp::Acc::new();
      for (h1990, t1991) in zp::groups(&s1989) {
        rt.tick();
        let mut k2043 = rt.key(0x024625dc11e993c3);
        let hs2044 = rt.token(&t1991);
        k2043.hash(hs2044);
        k2043.path(&p1995);
        k2043.path(a1);
        let s1994 = match rt.look(&k2043) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1998 = zp::Acc::new();
              for (h1996, t1997) in zp::groups(&t1991) {
                rt.tick();
                let mut k2041 = rt.key(0xac8d110bcc0dd1f8);
                let hs2042 = rt.token(&t1997);
                k2041.hash(hs2042);
                k2041.path(&p1995);
                k2041.path(a1);
                let s2000 = match rt.look(&k2041) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2003 = zp::Acc::new();
                      for (h2001, t2002) in zp::groups(&t1997) {
                        rt.tick();
                        let mut k2039 = rt.key(0xf9423a92bb1b2353);
                        let hs2040 = rt.token(&t2002);
                        k2039.hash(hs2040);
                        k2039.path(&p1995);
                        k2039.path(a1);
                        let s2005 = match rt.look(&k2039) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2008 = zp::Acc::new();
                              for (h2006, t2007) in zp::groups(&t2002) {
                                rt.tick();
                                let mut k2037 = rt.key(0xdda91a0c8445ba34);
                                let hs2038 = rt.token(&t2007);
                                k2037.hash(hs2038);
                                k2037.path(&p1995);
                                k2037.path(a1);
                                let s2010 = match rt.look(&k2037) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2013 = zp::Acc::new();
                                      for (h2011, t2012) in zp::groups(&t2007) {
                                        rt.tick();
                                        let mut k2035 = rt.key(0x9ac7b404aeecc97b);
                                        let hs2036 = rt.token(&t2012);
                                        k2035.hash(hs2036);
                                        k2035.path(&p1995);
                                        k2035.path(a1);
                                        let s2015 = match rt.look(&k2035) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2018 = zp::Acc::new();
                                              for (h2016, t2017) in zp::groups(&t2012) {
                                                rt.tick();
                                                let mut k2033 = rt.key(0xc3ae71e72d726488);
                                                let hs2034 = rt.token(&t2017);
                                                k2033.hash(hs2034);
                                                k2033.path(&p1995);
                                                k2033.path(a1);
                                                let s2020 = match rt.look(&k2033) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2023 = zp::Acc::new();
                                                for (h2021, t2022) in zp::groups(&t2017) {
                                                rt.tick();
                                                let mut k2031 = rt.key(0x406d25836fd13f3b);
                                                let hs2032 = rt.token(&t2022);
                                                k2031.hash(hs2032);
                                                k2031.path(&p1995);
                                                k2031.path(a1);
                                                let s2025 = match rt.look(&k2031) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2028 = zp::Acc::new();
                                                for (h2026, t2027) in zp::groups(&t2022) {
                                                rt.tick();
                                                let s2030 = r31(rt, i, &p1995, a1, &t2027);
                                                acc2028.add(s2030);
                                                }
                                                acc2028.done()
                                                    };
                                                    rt.keep(k2031, &v);
                                                    v
                                                  }
                                                };
                                                acc2023.add(s2025);
                                                }
                                                acc2023.done()
                                                    };
                                                    rt.keep(k2033, &v);
                                                    v
                                                  }
                                                };
                                                acc2018.add(s2020);
                                              }
                                              acc2018.done()
                                            };
                                            rt.keep(k2035, &v);
                                            v
                                          }
                                        };
                                        acc2013.add(s2015);
                                      }
                                      acc2013.done()
                                    };
                                    rt.keep(k2037, &v);
                                    v
                                  }
                                };
                                acc2008.add(s2010);
                              }
                              acc2008.done()
                            };
                            rt.keep(k2039, &v);
                            v
                          }
                        };
                        acc2003.add(s2005);
                      }
                      acc2003.done()
                    };
                    rt.keep(k2041, &v);
                    v
                  }
                };
                acc1998.add(s2000);
              }
              acc1998.done()
            };
            rt.keep(k2043, &v);
            v
          }
        };
        acc1992.add(s1994);
      }
      acc1992.done()
    };
    let s2046 = zp::raf(b0, &i.l[1]);
    let s2045 = {
      let mut acc2049 = zp::Acc::new();
      for (h2047, t2048) in zp::groups(&s2046) {
        rt.tick();
        let hp2052 = [h2047];
        let mut k2115 = rt.key(0xa50b104598eaa004);
        let hs2116 = rt.token(&t2048);
        k2115.hash(hs2116);
        k2115.path(&hp2052);
        k2115.path(a0);
        k2115.path(a1);
        let s2051 = match rt.look(&k2115) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2055 = zp::Acc::new();
              for (h2053, t2054) in zp::groups(&t2048) {
                rt.tick();
                let hp2058 = [h2053];
                let p2059 = zp::cat_path(&hp2052, &hp2058);
                let mut k2113 = rt.key(0xcf6f2d056f5d8123);
                let hs2114 = rt.token(&t2054);
                k2113.hash(hs2114);
                k2113.path(&p2059);
                k2113.path(a0);
                k2113.path(a1);
                let s2057 = match rt.look(&k2113) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2062 = zp::Acc::new();
                      for (h2060, t2061) in zp::groups(&t2054) {
                        rt.tick();
                        let hp2065 = [h2060];
                        let p2066 = zp::cat_path(&p2059, &hp2065);
                        let mut k2111 = rt.key(0xa2a08f957c5c48d0);
                        let hs2112 = rt.token(&t2061);
                        k2111.hash(hs2112);
                        k2111.path(&p2066);
                        k2111.path(a0);
                        k2111.path(a1);
                        let s2064 = match rt.look(&k2111) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2069 = zp::Acc::new();
                              for (h2067, t2068) in zp::groups(&t2061) {
                                rt.tick();
                                let hp2072 = [h2067];
                                let p2073 = zp::cat_path(&p2066, &hp2072);
                                let mut k2109 = rt.key(0x019e6da0610ac4b5);
                                let hs2110 = rt.token(&t2068);
                                k2109.hash(hs2110);
                                k2109.path(&p2073);
                                k2109.path(a0);
                                k2109.path(a1);
                                let s2071 = match rt.look(&k2109) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2076 = zp::Acc::new();
                                      for (h2074, t2075) in zp::groups(&t2068) {
                                        rt.tick();
                                        let hp2079 = [h2074];
                                        let p2080 = zp::cat_path(&p2073, &hp2079);
                                        let mut k2107 = rt.key(0x8b9a8dba80df5113);
                                        let hs2108 = rt.token(&t2075);
                                        k2107.hash(hs2108);
                                        k2107.path(&p2080);
                                        k2107.path(a0);
                                        k2107.path(a1);
                                        let s2078 = match rt.look(&k2107) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2083 = zp::Acc::new();
                                              for (h2081, t2082) in zp::groups(&t2075) {
                                                rt.tick();
                                                let hp2086 = [h2081];
                                                let p2087 = zp::cat_path(&p2080, &hp2086);
                                                let mut k2105 = rt.key(0xe0810dd971609beb);
                                                let hs2106 = rt.token(&t2082);
                                                k2105.hash(hs2106);
                                                k2105.path(&p2087);
                                                k2105.path(a0);
                                                k2105.path(a1);
                                                let s2085 = match rt.look(&k2105) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2090 = zp::Acc::new();
                                                for (h2088, t2089) in zp::groups(&t2082) {
                                                rt.tick();
                                                let hp2093 = [h2088];
                                                let p2094 = zp::cat_path(&p2087, &hp2093);
                                                let mut k2103 = rt.key(0xda46cef84beb14ed);
                                                let hs2104 = rt.token(&t2089);
                                                k2103.hash(hs2104);
                                                k2103.path(&p2094);
                                                k2103.path(a0);
                                                k2103.path(a1);
                                                let s2092 = match rt.look(&k2103) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2097 = zp::Acc::new();
                                                for (h2095, t2096) in zp::groups(&t2089) {
                                                rt.tick();
                                                let hp2099 = [h2095];
                                                let p2100 = zp::cat_path(&p2094, &hp2099);
                                                let p2101 = zp::cat_path(a0, &p2100);
                                                let s2102 = r24(rt, i, &p2101, a1, &t2096);
                                                acc2097.add(s2102);
                                                }
                                                acc2097.done()
                                                    };
                                                    rt.keep(k2103, &v);
                                                    v
                                                  }
                                                };
                                                acc2090.add(s2092);
                                                }
                                                acc2090.done()
                                                    };
                                                    rt.keep(k2105, &v);
                                                    v
                                                  }
                                                };
                                                acc2083.add(s2085);
                                              }
                                              acc2083.done()
                                            };
                                            rt.keep(k2107, &v);
                                            v
                                          }
                                        };
                                        acc2076.add(s2078);
                                      }
                                      acc2076.done()
                                    };
                                    rt.keep(k2109, &v);
                                    v
                                  }
                                };
                                acc2069.add(s2071);
                              }
                              acc2069.done()
                            };
                            rt.keep(k2111, &v);
                            v
                          }
                        };
                        acc2062.add(s2064);
                      }
                      acc2062.done()
                    };
                    rt.keep(k2113, &v);
                    v
                  }
                };
                acc2055.add(s2057);
              }
              acc2055.done()
            };
            rt.keep(k2115, &v);
            v
          }
        };
        acc2049.add(s2051);
      }
      acc2049.done()
    };
    let s2117 = zp::union(&s1988, &s2045);
    let res1987 = s2117;
    rt.leave();
    rt.keep(k1986, &res1987);
    res1987
}

fn r25(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2118 = rt.key(26);
    k2118.path(a0);
    k2118.space(rt, b0);
    if let Some(v) = rt.look(&k2118) {
        return v;
    }
    rt.enter();
    let s2121 = zp::res(b0, &i.l[1]);
    let p2127 = zp::cat_path(a0, &i.k[1]);
    let s2120 = {
      let mut acc2124 = zp::Acc::new();
      for (h2122, t2123) in zp::groups(&s2121) {
        rt.tick();
        let mut k2175 = rt.key(0x81594e84fc4b4973);
        let hs2176 = rt.token(&t2123);
        k2175.hash(hs2176);
        k2175.path(&p2127);
        let s2126 = match rt.look(&k2175) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2130 = zp::Acc::new();
              for (h2128, t2129) in zp::groups(&t2123) {
                rt.tick();
                let mut k2173 = rt.key(0x5919c1472b9bff77);
                let hs2174 = rt.token(&t2129);
                k2173.hash(hs2174);
                k2173.path(&p2127);
                let s2132 = match rt.look(&k2173) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2135 = zp::Acc::new();
                      for (h2133, t2134) in zp::groups(&t2129) {
                        rt.tick();
                        let mut k2171 = rt.key(0xf4cff356e26512b9);
                        let hs2172 = rt.token(&t2134);
                        k2171.hash(hs2172);
                        k2171.path(&p2127);
                        let s2137 = match rt.look(&k2171) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2140 = zp::Acc::new();
                              for (h2138, t2139) in zp::groups(&t2134) {
                                rt.tick();
                                let mut k2169 = rt.key(0x29d95e6d7548cc10);
                                let hs2170 = rt.token(&t2139);
                                k2169.hash(hs2170);
                                k2169.path(&p2127);
                                let s2142 = match rt.look(&k2169) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2145 = zp::Acc::new();
                                      for (h2143, t2144) in zp::groups(&t2139) {
                                        rt.tick();
                                        let mut k2167 = rt.key(0x3abd9c09084cd22d);
                                        let hs2168 = rt.token(&t2144);
                                        k2167.hash(hs2168);
                                        k2167.path(&p2127);
                                        let s2147 = match rt.look(&k2167) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2150 = zp::Acc::new();
                                              for (h2148, t2149) in zp::groups(&t2144) {
                                                rt.tick();
                                                let mut k2165 = rt.key(0x4d82f178a34fc4f0);
                                                let hs2166 = rt.token(&t2149);
                                                k2165.hash(hs2166);
                                                k2165.path(&p2127);
                                                let s2152 = match rt.look(&k2165) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2155 = zp::Acc::new();
                                                for (h2153, t2154) in zp::groups(&t2149) {
                                                rt.tick();
                                                let mut k2163 = rt.key(0x025f05125a8384b9);
                                                let hs2164 = rt.token(&t2154);
                                                k2163.hash(hs2164);
                                                k2163.path(&p2127);
                                                let s2157 = match rt.look(&k2163) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2160 = zp::Acc::new();
                                                for (h2158, t2159) in zp::groups(&t2154) {
                                                rt.tick();
                                                let s2162 = r32(rt, i, &p2127, &t2159);
                                                acc2160.add(s2162);
                                                }
                                                acc2160.done()
                                                    };
                                                    rt.keep(k2163, &v);
                                                    v
                                                  }
                                                };
                                                acc2155.add(s2157);
                                                }
                                                acc2155.done()
                                                    };
                                                    rt.keep(k2165, &v);
                                                    v
                                                  }
                                                };
                                                acc2150.add(s2152);
                                              }
                                              acc2150.done()
                                            };
                                            rt.keep(k2167, &v);
                                            v
                                          }
                                        };
                                        acc2145.add(s2147);
                                      }
                                      acc2145.done()
                                    };
                                    rt.keep(k2169, &v);
                                    v
                                  }
                                };
                                acc2140.add(s2142);
                              }
                              acc2140.done()
                            };
                            rt.keep(k2171, &v);
                            v
                          }
                        };
                        acc2135.add(s2137);
                      }
                      acc2135.done()
                    };
                    rt.keep(k2173, &v);
                    v
                  }
                };
                acc2130.add(s2132);
              }
              acc2130.done()
            };
            rt.keep(k2175, &v);
            v
          }
        };
        acc2124.add(s2126);
      }
      acc2124.done()
    };
    let s2178 = zp::raf(b0, &i.l[1]);
    let s2177 = {
      let mut acc2181 = zp::Acc::new();
      for (h2179, t2180) in zp::groups(&s2178) {
        rt.tick();
        let hp2184 = [h2179];
        let mut k2247 = rt.key(0x8692092b3b7a80eb);
        let hs2248 = rt.token(&t2180);
        k2247.hash(hs2248);
        k2247.path(&hp2184);
        k2247.path(a0);
        let s2183 = match rt.look(&k2247) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2187 = zp::Acc::new();
              for (h2185, t2186) in zp::groups(&t2180) {
                rt.tick();
                let hp2190 = [h2185];
                let p2191 = zp::cat_path(&hp2184, &hp2190);
                let mut k2245 = rt.key(0xe67e52f4ec7ea76a);
                let hs2246 = rt.token(&t2186);
                k2245.hash(hs2246);
                k2245.path(&p2191);
                k2245.path(a0);
                let s2189 = match rt.look(&k2245) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2194 = zp::Acc::new();
                      for (h2192, t2193) in zp::groups(&t2186) {
                        rt.tick();
                        let hp2197 = [h2192];
                        let p2198 = zp::cat_path(&p2191, &hp2197);
                        let mut k2243 = rt.key(0x36dd55909d7e1937);
                        let hs2244 = rt.token(&t2193);
                        k2243.hash(hs2244);
                        k2243.path(&p2198);
                        k2243.path(a0);
                        let s2196 = match rt.look(&k2243) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2201 = zp::Acc::new();
                              for (h2199, t2200) in zp::groups(&t2193) {
                                rt.tick();
                                let hp2204 = [h2199];
                                let p2205 = zp::cat_path(&p2198, &hp2204);
                                let mut k2241 = rt.key(0xd0b1f234b9a35c8c);
                                let hs2242 = rt.token(&t2200);
                                k2241.hash(hs2242);
                                k2241.path(&p2205);
                                k2241.path(a0);
                                let s2203 = match rt.look(&k2241) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2208 = zp::Acc::new();
                                      for (h2206, t2207) in zp::groups(&t2200) {
                                        rt.tick();
                                        let hp2211 = [h2206];
                                        let p2212 = zp::cat_path(&p2205, &hp2211);
                                        let mut k2239 = rt.key(0xb2b3f87993b86295);
                                        let hs2240 = rt.token(&t2207);
                                        k2239.hash(hs2240);
                                        k2239.path(&p2212);
                                        k2239.path(a0);
                                        let s2210 = match rt.look(&k2239) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2215 = zp::Acc::new();
                                              for (h2213, t2214) in zp::groups(&t2207) {
                                                rt.tick();
                                                let hp2218 = [h2213];
                                                let p2219 = zp::cat_path(&p2212, &hp2218);
                                                let mut k2237 = rt.key(0x790b259c8d71198e);
                                                let hs2238 = rt.token(&t2214);
                                                k2237.hash(hs2238);
                                                k2237.path(&p2219);
                                                k2237.path(a0);
                                                let s2217 = match rt.look(&k2237) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2222 = zp::Acc::new();
                                                for (h2220, t2221) in zp::groups(&t2214) {
                                                rt.tick();
                                                let hp2225 = [h2220];
                                                let p2226 = zp::cat_path(&p2219, &hp2225);
                                                let mut k2235 = rt.key(0x9ac93057ddaf7a48);
                                                let hs2236 = rt.token(&t2221);
                                                k2235.hash(hs2236);
                                                k2235.path(&p2226);
                                                k2235.path(a0);
                                                let s2224 = match rt.look(&k2235) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2229 = zp::Acc::new();
                                                for (h2227, t2228) in zp::groups(&t2221) {
                                                rt.tick();
                                                let hp2231 = [h2227];
                                                let p2232 = zp::cat_path(&p2226, &hp2231);
                                                let p2233 = zp::cat_path(a0, &p2232);
                                                let s2234 = r25(rt, i, &p2233, &t2228);
                                                acc2229.add(s2234);
                                                }
                                                acc2229.done()
                                                    };
                                                    rt.keep(k2235, &v);
                                                    v
                                                  }
                                                };
                                                acc2222.add(s2224);
                                                }
                                                acc2222.done()
                                                    };
                                                    rt.keep(k2237, &v);
                                                    v
                                                  }
                                                };
                                                acc2215.add(s2217);
                                              }
                                              acc2215.done()
                                            };
                                            rt.keep(k2239, &v);
                                            v
                                          }
                                        };
                                        acc2208.add(s2210);
                                      }
                                      acc2208.done()
                                    };
                                    rt.keep(k2241, &v);
                                    v
                                  }
                                };
                                acc2201.add(s2203);
                              }
                              acc2201.done()
                            };
                            rt.keep(k2243, &v);
                            v
                          }
                        };
                        acc2194.add(s2196);
                      }
                      acc2194.done()
                    };
                    rt.keep(k2245, &v);
                    v
                  }
                };
                acc2187.add(s2189);
              }
              acc2187.done()
            };
            rt.keep(k2247, &v);
            v
          }
        };
        acc2181.add(s2183);
      }
      acc2181.done()
    };
    let s2249 = zp::union(&s2120, &s2177);
    let res2119 = s2249;
    rt.leave();
    rt.keep(k2118, &res2119);
    res2119
}

fn r26(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2250 = rt.key(27);
    k2250.path(a0);
    k2250.path(a1);
    k2250.space(rt, b0);
    k2250.space(rt, b1);
    if let Some(v) = rt.look(&k2250) {
        return v;
    }
    rt.enter();
    let s2253 = zp::res(b0, &i.l[1]);
    let p2259 = zp::cat_path(a0, &i.k[1]);
    let hs2297 = rt.token(b1);
    let s2252 = {
      let mut acc2256 = zp::Acc::new();
      for (h2254, t2255) in zp::groups(&s2253) {
        rt.tick();
        let mut k2308 = rt.key(0x9de942fbdcffd11a);
        let hs2309 = rt.token(&t2255);
        k2308.hash(hs2309);
        k2308.path(&p2259);
        k2308.path(a1);
        k2308.hash(hs2297);
        let s2258 = match rt.look(&k2308) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2262 = zp::Acc::new();
              for (h2260, t2261) in zp::groups(&t2255) {
                rt.tick();
                let mut k2306 = rt.key(0x6a15ecd4938ed5c8);
                let hs2307 = rt.token(&t2261);
                k2306.hash(hs2307);
                k2306.path(&p2259);
                k2306.path(a1);
                k2306.hash(hs2297);
                let s2264 = match rt.look(&k2306) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2267 = zp::Acc::new();
                      for (h2265, t2266) in zp::groups(&t2261) {
                        rt.tick();
                        let mut k2304 = rt.key(0x701fbbeb5bc534c4);
                        let hs2305 = rt.token(&t2266);
                        k2304.hash(hs2305);
                        k2304.path(&p2259);
                        k2304.path(a1);
                        k2304.hash(hs2297);
                        let s2269 = match rt.look(&k2304) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2272 = zp::Acc::new();
                              for (h2270, t2271) in zp::groups(&t2266) {
                                rt.tick();
                                let mut k2302 = rt.key(0x24b4d73bd7dfdfae);
                                let hs2303 = rt.token(&t2271);
                                k2302.hash(hs2303);
                                k2302.path(&p2259);
                                k2302.path(a1);
                                k2302.hash(hs2297);
                                let s2274 = match rt.look(&k2302) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2277 = zp::Acc::new();
                                      for (h2275, t2276) in zp::groups(&t2271) {
                                        rt.tick();
                                        let mut k2300 = rt.key(0x55fcd2bad5a68aa6);
                                        let hs2301 = rt.token(&t2276);
                                        k2300.hash(hs2301);
                                        k2300.path(&p2259);
                                        k2300.path(a1);
                                        k2300.hash(hs2297);
                                        let s2279 = match rt.look(&k2300) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2282 = zp::Acc::new();
                                              for (h2280, t2281) in zp::groups(&t2276) {
                                                rt.tick();
                                                let mut k2298 = rt.key(0x78a63fc54c880283);
                                                let hs2299 = rt.token(&t2281);
                                                k2298.hash(hs2299);
                                                k2298.path(&p2259);
                                                k2298.path(a1);
                                                k2298.hash(hs2297);
                                                let s2284 = match rt.look(&k2298) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2287 = zp::Acc::new();
                                                for (h2285, t2286) in zp::groups(&t2281) {
                                                rt.tick();
                                                let mut k2295 = rt.key(0x8710624be8d8bcf6);
                                                let hs2296 = rt.token(&t2286);
                                                k2295.hash(hs2296);
                                                k2295.path(&p2259);
                                                k2295.path(a1);
                                                k2295.hash(hs2297);
                                                let s2289 = match rt.look(&k2295) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2292 = zp::Acc::new();
                                                for (h2290, t2291) in zp::groups(&t2286) {
                                                rt.tick();
                                                let s2294 = r33(rt, i, &p2259, a1, &t2291, b1);
                                                acc2292.add(s2294);
                                                }
                                                acc2292.done()
                                                    };
                                                    rt.keep(k2295, &v);
                                                    v
                                                  }
                                                };
                                                acc2287.add(s2289);
                                                }
                                                acc2287.done()
                                                    };
                                                    rt.keep(k2298, &v);
                                                    v
                                                  }
                                                };
                                                acc2282.add(s2284);
                                              }
                                              acc2282.done()
                                            };
                                            rt.keep(k2300, &v);
                                            v
                                          }
                                        };
                                        acc2277.add(s2279);
                                      }
                                      acc2277.done()
                                    };
                                    rt.keep(k2302, &v);
                                    v
                                  }
                                };
                                acc2272.add(s2274);
                              }
                              acc2272.done()
                            };
                            rt.keep(k2304, &v);
                            v
                          }
                        };
                        acc2267.add(s2269);
                      }
                      acc2267.done()
                    };
                    rt.keep(k2306, &v);
                    v
                  }
                };
                acc2262.add(s2264);
              }
              acc2262.done()
            };
            rt.keep(k2308, &v);
            v
          }
        };
        acc2256.add(s2258);
      }
      acc2256.done()
    };
    let s2311 = zp::raf(b0, &i.l[1]);
    let s2310 = {
      let mut acc2314 = zp::Acc::new();
      for (h2312, t2313) in zp::groups(&s2311) {
        rt.tick();
        let hp2317 = [h2312];
        let mut k2380 = rt.key(0x84a563f4f0c51aa9);
        let hs2381 = rt.token(&t2313);
        k2380.hash(hs2381);
        k2380.path(&hp2317);
        k2380.path(a0);
        k2380.path(a1);
        k2380.hash(hs2297);
        let s2316 = match rt.look(&k2380) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2320 = zp::Acc::new();
              for (h2318, t2319) in zp::groups(&t2313) {
                rt.tick();
                let hp2323 = [h2318];
                let p2324 = zp::cat_path(&hp2317, &hp2323);
                let mut k2378 = rt.key(0xf4bf5325963c1886);
                let hs2379 = rt.token(&t2319);
                k2378.hash(hs2379);
                k2378.path(&p2324);
                k2378.path(a0);
                k2378.path(a1);
                k2378.hash(hs2297);
                let s2322 = match rt.look(&k2378) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2327 = zp::Acc::new();
                      for (h2325, t2326) in zp::groups(&t2319) {
                        rt.tick();
                        let hp2330 = [h2325];
                        let p2331 = zp::cat_path(&p2324, &hp2330);
                        let mut k2376 = rt.key(0x91d79c47b5a0a90d);
                        let hs2377 = rt.token(&t2326);
                        k2376.hash(hs2377);
                        k2376.path(&p2331);
                        k2376.path(a0);
                        k2376.path(a1);
                        k2376.hash(hs2297);
                        let s2329 = match rt.look(&k2376) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2334 = zp::Acc::new();
                              for (h2332, t2333) in zp::groups(&t2326) {
                                rt.tick();
                                let hp2337 = [h2332];
                                let p2338 = zp::cat_path(&p2331, &hp2337);
                                let mut k2374 = rt.key(0xec4fd93c7afa99d0);
                                let hs2375 = rt.token(&t2333);
                                k2374.hash(hs2375);
                                k2374.path(&p2338);
                                k2374.path(a0);
                                k2374.path(a1);
                                k2374.hash(hs2297);
                                let s2336 = match rt.look(&k2374) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2341 = zp::Acc::new();
                                      for (h2339, t2340) in zp::groups(&t2333) {
                                        rt.tick();
                                        let hp2344 = [h2339];
                                        let p2345 = zp::cat_path(&p2338, &hp2344);
                                        let mut k2372 = rt.key(0xae4b26ba66b669e3);
                                        let hs2373 = rt.token(&t2340);
                                        k2372.hash(hs2373);
                                        k2372.path(&p2345);
                                        k2372.path(a0);
                                        k2372.path(a1);
                                        k2372.hash(hs2297);
                                        let s2343 = match rt.look(&k2372) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2348 = zp::Acc::new();
                                              for (h2346, t2347) in zp::groups(&t2340) {
                                                rt.tick();
                                                let hp2351 = [h2346];
                                                let p2352 = zp::cat_path(&p2345, &hp2351);
                                                let mut k2370 = rt.key(0x20d53c1755721e64);
                                                let hs2371 = rt.token(&t2347);
                                                k2370.hash(hs2371);
                                                k2370.path(&p2352);
                                                k2370.path(a0);
                                                k2370.path(a1);
                                                k2370.hash(hs2297);
                                                let s2350 = match rt.look(&k2370) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2355 = zp::Acc::new();
                                                for (h2353, t2354) in zp::groups(&t2347) {
                                                rt.tick();
                                                let hp2358 = [h2353];
                                                let p2359 = zp::cat_path(&p2352, &hp2358);
                                                let mut k2368 = rt.key(0x131afe4289083b61);
                                                let hs2369 = rt.token(&t2354);
                                                k2368.hash(hs2369);
                                                k2368.path(&p2359);
                                                k2368.path(a0);
                                                k2368.path(a1);
                                                k2368.hash(hs2297);
                                                let s2357 = match rt.look(&k2368) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2362 = zp::Acc::new();
                                                for (h2360, t2361) in zp::groups(&t2354) {
                                                rt.tick();
                                                let hp2364 = [h2360];
                                                let p2365 = zp::cat_path(&p2359, &hp2364);
                                                let p2366 = zp::cat_path(a0, &p2365);
                                                let s2367 = r26(rt, i, &p2366, a1, &t2361, b1);
                                                acc2362.add(s2367);
                                                }
                                                acc2362.done()
                                                    };
                                                    rt.keep(k2368, &v);
                                                    v
                                                  }
                                                };
                                                acc2355.add(s2357);
                                                }
                                                acc2355.done()
                                                    };
                                                    rt.keep(k2370, &v);
                                                    v
                                                  }
                                                };
                                                acc2348.add(s2350);
                                              }
                                              acc2348.done()
                                            };
                                            rt.keep(k2372, &v);
                                            v
                                          }
                                        };
                                        acc2341.add(s2343);
                                      }
                                      acc2341.done()
                                    };
                                    rt.keep(k2374, &v);
                                    v
                                  }
                                };
                                acc2334.add(s2336);
                              }
                              acc2334.done()
                            };
                            rt.keep(k2376, &v);
                            v
                          }
                        };
                        acc2327.add(s2329);
                      }
                      acc2327.done()
                    };
                    rt.keep(k2378, &v);
                    v
                  }
                };
                acc2320.add(s2322);
              }
              acc2320.done()
            };
            rt.keep(k2380, &v);
            v
          }
        };
        acc2314.add(s2316);
      }
      acc2314.done()
    };
    let s2382 = zp::union(&s2252, &s2310);
    let res2251 = s2382;
    rt.leave();
    rt.keep(k2250, &res2251);
    res2251
}

fn r27(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2383 = rt.key(28);
    k2383.path(a0);
    k2383.space(rt, b0);
    k2383.space(rt, b1);
    if let Some(v) = rt.look(&k2383) {
        return v;
    }
    rt.enter();
    let s2386 = zp::res(b0, &i.l[1]);
    let p2387 = zp::cat_path(a0, &i.k[1]);
    let hs2393 = rt.token(b1);
    let s2385 = {
      let mut acc2390 = zp::Acc::new();
      for (h2388, t2389) in zp::groups(&s2386) {
        rt.tick();
        let mut k2392 = rt.key(0xf31d312b33c7d71b);
        k2392.byte(h2388);
        k2392.space(rt, &t2389);
        k2392.path(&p2387);
        k2392.hash(hs2393);
        let r2391 = match rt.look(&k2392) {
          Some(v) => v,
          None => {
            let mut k2449 = rt.key(0x34fb9e156a81da39);
            let hs2450 = rt.token(&t2389);
            k2449.hash(hs2450);
            k2449.path(&p2387);
            k2449.hash(hs2393);
            let s2394 = match rt.look(&k2449) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2397 = zp::Acc::new();
                  for (h2395, t2396) in zp::groups(&t2389) {
                    rt.tick();
                    let mut k2399 = rt.key(0xcb0461ea957e25c6);
                    k2399.byte(h2395);
                    k2399.space(rt, &t2396);
                    k2399.path(&p2387);
                    k2399.hash(hs2393);
                    let r2398 = match rt.look(&k2399) {
                      Some(v) => v,
                      None => {
                        let mut k2447 = rt.key(0x0eb423547f47999f);
                        let hs2448 = rt.token(&t2396);
                        k2447.hash(hs2448);
                        k2447.path(&p2387);
                        k2447.hash(hs2393);
                        let s2400 = match rt.look(&k2447) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2403 = zp::Acc::new();
                              for (h2401, t2402) in zp::groups(&t2396) {
                                rt.tick();
                                let mut k2405 = rt.key(0xf14bdcab80b86660);
                                k2405.byte(h2401);
                                k2405.space(rt, &t2402);
                                k2405.path(&p2387);
                                k2405.hash(hs2393);
                                let r2404 = match rt.look(&k2405) {
                                  Some(v) => v,
                                  None => {
                                    let mut k2445 = rt.key(0x29fcaf7a07060a23);
                                    let hs2446 = rt.token(&t2402);
                                    k2445.hash(hs2446);
                                    k2445.path(&p2387);
                                    k2445.hash(hs2393);
                                    let s2406 = match rt.look(&k2445) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2409 = zp::Acc::new();
                                          for (h2407, t2408) in zp::groups(&t2402) {
                                            rt.tick();
                                            let mut k2411 = rt.key(0xd6035085f8f9f5dc);
                                            k2411.byte(h2407);
                                            k2411.space(rt, &t2408);
                                            k2411.path(&p2387);
                                            k2411.hash(hs2393);
                                            let r2410 = match rt.look(&k2411) {
                                              Some(v) => v,
                                              None => {
                                                let mut k2443 = rt.key(0x3c6de776b1a37265);
                                                let hs2444 = rt.token(&t2408);
                                                k2443.hash(hs2444);
                                                k2443.path(&p2387);
                                                k2443.hash(hs2393);
                                                let s2412 = match rt.look(&k2443) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2415 = zp::Acc::new();
                                                for (h2413, t2414) in zp::groups(&t2408) {
                                                rt.tick();
                                                let mut k2417 = rt.key(0xc39218894e5c8d9a);
                                                k2417.byte(h2413);
                                                k2417.space(rt, &t2414);
                                                k2417.path(&p2387);
                                                k2417.hash(hs2393);
                                                let r2416 = match rt.look(&k2417) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k2441 = rt.key(0x1141e52b4ba65785);
                                                let hs2442 = rt.token(&t2414);
                                                k2441.hash(hs2442);
                                                k2441.path(&p2387);
                                                k2441.hash(hs2393);
                                                let s2418 = match rt.look(&k2441) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2421 = zp::Acc::new();
                                                for (h2419, t2420) in zp::groups(&t2414) {
                                                rt.tick();
                                                let mut k2423 = rt.key(0xeebe1ad4b459a87a);
                                                k2423.byte(h2419);
                                                k2423.space(rt, &t2420);
                                                k2423.path(&p2387);
                                                k2423.hash(hs2393);
                                                let r2422 = match rt.look(&k2423) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k2439 = rt.key(0x3fce621a68446d23);
                                                let hs2440 = rt.token(&t2420);
                                                k2439.hash(hs2440);
                                                k2439.path(&p2387);
                                                k2439.hash(hs2393);
                                                let s2424 = match rt.look(&k2439) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2427 = zp::Acc::new();
                                                for (h2425, t2426) in zp::groups(&t2420) {
                                                rt.tick();
                                                let mut k2429 = rt.key(0xc0319de597bb92dc);
                                                k2429.byte(h2425);
                                                k2429.space(rt, &t2426);
                                                k2429.path(&p2387);
                                                k2429.hash(hs2393);
                                                let r2428 = match rt.look(&k2429) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k2437 = rt.key(0x78a0d3d9b3eee55f);
                                                let hs2438 = rt.token(&t2426);
                                                k2437.hash(hs2438);
                                                k2437.path(&p2387);
                                                k2437.hash(hs2393);
                                                let s2430 = match rt.look(&k2437) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2433 = zp::Acc::new();
                                                for (h2431, t2432) in zp::groups(&t2426) {
                                                rt.tick();
                                                let mut k2435 = rt.key(0x875f2c264c111aa0);
                                                k2435.byte(h2431);
                                                k2435.space(rt, &t2432);
                                                k2435.path(&p2387);
                                                k2435.hash(hs2393);
                                                let r2434 = match rt.look(&k2435) {
                                                  Some(v) => v,
                                                  None => {
                                                let s2436 = r34(rt, i, &p2387, &t2432, b1);
                                                let v = s2436;
                                                rt.keep(k2435, &v);
                                                v
                                                  }
                                                };
                                                acc2433.add(r2434);
                                                }
                                                acc2433.done()
                                                    };
                                                    rt.keep(k2437, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2430;
                                                rt.keep(k2429, &v);
                                                v
                                                  }
                                                };
                                                acc2427.add(r2428);
                                                }
                                                acc2427.done()
                                                    };
                                                    rt.keep(k2439, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2424;
                                                rt.keep(k2423, &v);
                                                v
                                                  }
                                                };
                                                acc2421.add(r2422);
                                                }
                                                acc2421.done()
                                                    };
                                                    rt.keep(k2441, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2418;
                                                rt.keep(k2417, &v);
                                                v
                                                  }
                                                };
                                                acc2415.add(r2416);
                                                }
                                                acc2415.done()
                                                    };
                                                    rt.keep(k2443, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2412;
                                                rt.keep(k2411, &v);
                                                v
                                              }
                                            };
                                            acc2409.add(r2410);
                                          }
                                          acc2409.done()
                                        };
                                        rt.keep(k2445, &v);
                                        v
                                      }
                                    };
                                    let v = s2406;
                                    rt.keep(k2405, &v);
                                    v
                                  }
                                };
                                acc2403.add(r2404);
                              }
                              acc2403.done()
                            };
                            rt.keep(k2447, &v);
                            v
                          }
                        };
                        let v = s2400;
                        rt.keep(k2399, &v);
                        v
                      }
                    };
                    acc2397.add(r2398);
                  }
                  acc2397.done()
                };
                rt.keep(k2449, &v);
                v
              }
            };
            let v = s2394;
            rt.keep(k2392, &v);
            v
          }
        };
        acc2390.add(r2391);
      }
      acc2390.done()
    };
    let s2452 = zp::raf(b0, &i.l[1]);
    let s2451 = {
      let mut acc2455 = zp::Acc::new();
      for (h2453, t2454) in zp::groups(&s2452) {
        rt.tick();
        let mut k2457 = rt.key(0x6b2d3d1a4acc4a26);
        k2457.byte(h2453);
        k2457.space(rt, &t2454);
        k2457.path(a0);
        k2457.hash(hs2393);
        let r2456 = match rt.look(&k2457) {
          Some(v) => v,
          None => {
            let hp2459 = [h2453];
            let mut k2529 = rt.key(0x4f57512f8e001372);
            let hs2530 = rt.token(&t2454);
            k2529.hash(hs2530);
            k2529.path(&hp2459);
            k2529.path(a0);
            k2529.hash(hs2393);
            let s2458 = match rt.look(&k2529) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc2462 = zp::Acc::new();
                  for (h2460, t2461) in zp::groups(&t2454) {
                    rt.tick();
                    let mut k2464 = rt.key(0xb0a8aed071ffec8d);
                    k2464.byte(h2460);
                    k2464.space(rt, &t2461);
                    k2464.path(&hp2459);
                    k2464.path(a0);
                    k2464.hash(hs2393);
                    let r2463 = match rt.look(&k2464) {
                      Some(v) => v,
                      None => {
                        let hp2466 = [h2460];
                        let p2467 = zp::cat_path(&hp2459, &hp2466);
                        let mut k2527 = rt.key(0x5936ba992bd83e9a);
                        let hs2528 = rt.token(&t2461);
                        k2527.hash(hs2528);
                        k2527.path(&p2467);
                        k2527.path(a0);
                        k2527.hash(hs2393);
                        let s2465 = match rt.look(&k2527) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2470 = zp::Acc::new();
                              for (h2468, t2469) in zp::groups(&t2461) {
                                rt.tick();
                                let mut k2472 = rt.key(0xa6c94566d427c165);
                                k2472.byte(h2468);
                                k2472.space(rt, &t2469);
                                k2472.path(&p2467);
                                k2472.path(a0);
                                k2472.hash(hs2393);
                                let r2471 = match rt.look(&k2472) {
                                  Some(v) => v,
                                  None => {
                                    let hp2474 = [h2468];
                                    let p2475 = zp::cat_path(&p2467, &hp2474);
                                    let mut k2525 = rt.key(0x472df4935ec49e92);
                                    let hs2526 = rt.token(&t2469);
                                    k2525.hash(hs2526);
                                    k2525.path(&p2475);
                                    k2525.path(a0);
                                    k2525.hash(hs2393);
                                    let s2473 = match rt.look(&k2525) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc2478 = zp::Acc::new();
                                          for (h2476, t2477) in zp::groups(&t2469) {
                                            rt.tick();
                                            let mut k2480 = rt.key(0xb8d20b6ca13b616d);
                                            k2480.byte(h2476);
                                            k2480.space(rt, &t2477);
                                            k2480.path(&p2475);
                                            k2480.path(a0);
                                            k2480.hash(hs2393);
                                            let r2479 = match rt.look(&k2480) {
                                              Some(v) => v,
                                              None => {
                                                let hp2482 = [h2476];
                                                let p2483 = zp::cat_path(&p2475, &hp2482);
                                                let mut k2523 = rt.key(0x17462b97d066d2e8);
                                                let hs2524 = rt.token(&t2477);
                                                k2523.hash(hs2524);
                                                k2523.path(&p2483);
                                                k2523.path(a0);
                                                k2523.hash(hs2393);
                                                let s2481 = match rt.look(&k2523) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2486 = zp::Acc::new();
                                                for (h2484, t2485) in zp::groups(&t2477) {
                                                rt.tick();
                                                let mut k2488 = rt.key(0xe8b9d4682f992d17);
                                                k2488.byte(h2484);
                                                k2488.space(rt, &t2485);
                                                k2488.path(&p2483);
                                                k2488.path(a0);
                                                k2488.hash(hs2393);
                                                let r2487 = match rt.look(&k2488) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp2490 = [h2484];
                                                let p2491 = zp::cat_path(&p2483, &hp2490);
                                                let mut k2521 = rt.key(0x27fc09f7c6d54a49);
                                                let hs2522 = rt.token(&t2485);
                                                k2521.hash(hs2522);
                                                k2521.path(&p2491);
                                                k2521.path(a0);
                                                k2521.hash(hs2393);
                                                let s2489 = match rt.look(&k2521) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2494 = zp::Acc::new();
                                                for (h2492, t2493) in zp::groups(&t2485) {
                                                rt.tick();
                                                let mut k2496 = rt.key(0xd803f608392ab5b6);
                                                k2496.byte(h2492);
                                                k2496.space(rt, &t2493);
                                                k2496.path(&p2491);
                                                k2496.path(a0);
                                                k2496.hash(hs2393);
                                                let r2495 = match rt.look(&k2496) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp2498 = [h2492];
                                                let p2499 = zp::cat_path(&p2491, &hp2498);
                                                let mut k2519 = rt.key(0xa9b2423e900d843a);
                                                let hs2520 = rt.token(&t2493);
                                                k2519.hash(hs2520);
                                                k2519.path(&p2499);
                                                k2519.path(a0);
                                                k2519.hash(hs2393);
                                                let s2497 = match rt.look(&k2519) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2502 = zp::Acc::new();
                                                for (h2500, t2501) in zp::groups(&t2493) {
                                                rt.tick();
                                                let mut k2504 = rt.key(0x564dbdc16ff27bc5);
                                                k2504.byte(h2500);
                                                k2504.space(rt, &t2501);
                                                k2504.path(&p2499);
                                                k2504.path(a0);
                                                k2504.hash(hs2393);
                                                let r2503 = match rt.look(&k2504) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp2506 = [h2500];
                                                let p2507 = zp::cat_path(&p2499, &hp2506);
                                                let mut k2517 = rt.key(0xb367b9503bb33fb7);
                                                let hs2518 = rt.token(&t2501);
                                                k2517.hash(hs2518);
                                                k2517.path(&p2507);
                                                k2517.path(a0);
                                                k2517.hash(hs2393);
                                                let s2505 = match rt.look(&k2517) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2510 = zp::Acc::new();
                                                for (h2508, t2509) in zp::groups(&t2501) {
                                                rt.tick();
                                                let mut k2512 = rt.key(0x4c9846afc44cc048);
                                                k2512.byte(h2508);
                                                k2512.space(rt, &t2509);
                                                k2512.path(&p2507);
                                                k2512.path(a0);
                                                k2512.hash(hs2393);
                                                let r2511 = match rt.look(&k2512) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp2513 = [h2508];
                                                let p2514 = zp::cat_path(&p2507, &hp2513);
                                                let p2515 = zp::cat_path(a0, &p2514);
                                                let s2516 = r27(rt, i, &p2515, &t2509, b1);
                                                let v = s2516;
                                                rt.keep(k2512, &v);
                                                v
                                                  }
                                                };
                                                acc2510.add(r2511);
                                                }
                                                acc2510.done()
                                                    };
                                                    rt.keep(k2517, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2505;
                                                rt.keep(k2504, &v);
                                                v
                                                  }
                                                };
                                                acc2502.add(r2503);
                                                }
                                                acc2502.done()
                                                    };
                                                    rt.keep(k2519, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2497;
                                                rt.keep(k2496, &v);
                                                v
                                                  }
                                                };
                                                acc2494.add(r2495);
                                                }
                                                acc2494.done()
                                                    };
                                                    rt.keep(k2521, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2489;
                                                rt.keep(k2488, &v);
                                                v
                                                  }
                                                };
                                                acc2486.add(r2487);
                                                }
                                                acc2486.done()
                                                    };
                                                    rt.keep(k2523, &v);
                                                    v
                                                  }
                                                };
                                                let v = s2481;
                                                rt.keep(k2480, &v);
                                                v
                                              }
                                            };
                                            acc2478.add(r2479);
                                          }
                                          acc2478.done()
                                        };
                                        rt.keep(k2525, &v);
                                        v
                                      }
                                    };
                                    let v = s2473;
                                    rt.keep(k2472, &v);
                                    v
                                  }
                                };
                                acc2470.add(r2471);
                              }
                              acc2470.done()
                            };
                            rt.keep(k2527, &v);
                            v
                          }
                        };
                        let v = s2465;
                        rt.keep(k2464, &v);
                        v
                      }
                    };
                    acc2462.add(r2463);
                  }
                  acc2462.done()
                };
                rt.keep(k2529, &v);
                v
              }
            };
            let v = s2458;
            rt.keep(k2457, &v);
            v
          }
        };
        acc2455.add(r2456);
      }
      acc2455.done()
    };
    let s2531 = zp::union(&s2385, &s2451);
    let res2384 = s2531;
    rt.leave();
    rt.keep(k2383, &res2384);
    res2384
}

fn r28(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2532 = rt.key(29);
    k2532.path(a0);
    k2532.path(a1);
    k2532.space(rt, b0);
    if let Some(v) = rt.look(&k2532) {
        return v;
    }
    rt.enter();
    let s2534 = r35(rt, i, &i.k[0], a1, a0, b0);
    let res2533 = s2534;
    rt.leave();
    rt.keep(k2532, &res2533);
    res2533
}

fn r29(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2535 = rt.key(30);
    k2535.path(a0);
    k2535.path(a1);
    k2535.space(rt, b0);
    if let Some(v) = rt.look(&k2535) {
        return v;
    }
    rt.enter();
    let s2537 = r36(rt, i, &i.k[0], a1, a0, b0);
    let res2536 = s2537;
    rt.leave();
    rt.keep(k2535, &res2536);
    res2536
}

fn r30(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2538 = rt.key(31);
    k2538.path(a0);
    k2538.path(a1);
    k2538.space(rt, b0);
    if let Some(v) = rt.look(&k2538) {
        return v;
    }
    rt.enter();
    let s2540 = r37(rt, i, &i.k[0], a1, a0, b0);
    let res2539 = s2540;
    rt.leave();
    rt.keep(k2538, &res2539);
    res2539
}

fn r31(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2541 = rt.key(32);
    k2541.path(a0);
    k2541.path(a1);
    k2541.space(rt, b0);
    if let Some(v) = rt.look(&k2541) {
        return v;
    }
    rt.enter();
    let s2543 = r38(rt, i, &i.k[0], a0, a1, b0);
    let res2542 = s2543;
    rt.leave();
    rt.keep(k2541, &res2542);
    res2542
}

fn r32(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2544 = rt.key(33);
    k2544.path(a0);
    k2544.space(rt, b0);
    if let Some(v) = rt.look(&k2544) {
        return v;
    }
    rt.enter();
    let s2546 = r39(rt, i, &i.k[0], a0, b0);
    let res2545 = s2546;
    rt.leave();
    rt.keep(k2544, &res2545);
    res2545
}

fn r33(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let s2549 = zp::unwrap(b0, a1);
    let s2550 = zp::wrap(&s2549, a0);
    let s2551 = zp::cat(&s2550, b1);
    let res2548 = s2551;
    res2548
}

fn r34(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k2552 = rt.key(34);
    k2552.path(a0);
    k2552.space(rt, b0);
    k2552.space(rt, b1);
    if let Some(v) = rt.look(&k2552) {
        return v;
    }
    rt.enter();
    let s2554 = zp::single(a0);
    let s2555 = zp::inter(&s2554, &i.l[2]);
    let s2556 = zp::unwrap(b1, &i.k[10]);
    let s2557 = zp::unwrap(b1, &i.k[11]);
    let s2558 = zp::cat(&s2556, &s2557);
    let s2559 = zp::unwrap(b1, &i.k[12]);
    let s2560 = zp::cat(&s2558, &s2559);
    let s2561 = zp::cat(&s2555, &s2560);
    let s2562 = zp::inter(&s2554, &i.l[3]);
    let s2563 = zp::unwrap(b1, &i.k[13]);
    let s2564 = zp::cat(&s2563, &s2557);
    let s2565 = zp::cat(&s2564, &s2559);
    let s2566 = zp::cat(&s2562, &s2565);
    let s2567 = zp::inter(&s2554, &i.l[4]);
    let s2568 = zp::cat(&s2563, &s2556);
    let s2569 = zp::cat(&s2568, &s2559);
    let s2570 = zp::cat(&s2567, &s2569);
    let s2571 = zp::inter(&s2554, &i.l[5]);
    let s2572 = zp::cat(&s2568, &s2557);
    let s2573 = zp::cat(&s2571, &s2572);
    let s2574 = zp::union_all(&[&s2561, &s2566, &s2570, &s2573]);
    let res2553 = s2574;
    rt.leave();
    rt.keep(k2552, &res2553);
    res2553
}

fn r35(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2575 = rt.key(35);
    k2575.path(a0);
    k2575.path(a1);
    k2575.path(a2);
    k2575.space(rt, b0);
    if let Some(v) = rt.look(&k2575) {
        return v;
    }
    rt.enter();
    let s2578 = zp::res(b0, &i.l[1]);
    let p2584 = zp::cat_path(a0, &i.k[1]);
    let s2577 = {
      let mut acc2581 = zp::Acc::new();
      for (h2579, t2580) in zp::groups(&s2578) {
        rt.tick();
        let mut k2632 = rt.key(0x9a67773b510ed468);
        let hs2633 = rt.token(&t2580);
        k2632.hash(hs2633);
        k2632.path(&p2584);
        k2632.path(a1);
        k2632.path(a2);
        let s2583 = match rt.look(&k2632) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2587 = zp::Acc::new();
              for (h2585, t2586) in zp::groups(&t2580) {
                rt.tick();
                let mut k2630 = rt.key(0xba54373b3620b33b);
                let hs2631 = rt.token(&t2586);
                k2630.hash(hs2631);
                k2630.path(&p2584);
                k2630.path(a1);
                k2630.path(a2);
                let s2589 = match rt.look(&k2630) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2592 = zp::Acc::new();
                      for (h2590, t2591) in zp::groups(&t2586) {
                        rt.tick();
                        let mut k2628 = rt.key(0xf99b98ec1aaf48b4);
                        let hs2629 = rt.token(&t2591);
                        k2628.hash(hs2629);
                        k2628.path(&p2584);
                        k2628.path(a1);
                        k2628.path(a2);
                        let s2594 = match rt.look(&k2628) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2597 = zp::Acc::new();
                              for (h2595, t2596) in zp::groups(&t2591) {
                                rt.tick();
                                let mut k2626 = rt.key(0x26955356d03477b3);
                                let hs2627 = rt.token(&t2596);
                                k2626.hash(hs2627);
                                k2626.path(&p2584);
                                k2626.path(a1);
                                k2626.path(a2);
                                let s2599 = match rt.look(&k2626) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2602 = zp::Acc::new();
                                      for (h2600, t2601) in zp::groups(&t2596) {
                                        rt.tick();
                                        let mut k2624 = rt.key(0xa0fa53612ba4bb98);
                                        let hs2625 = rt.token(&t2601);
                                        k2624.hash(hs2625);
                                        k2624.path(&p2584);
                                        k2624.path(a1);
                                        k2624.path(a2);
                                        let s2604 = match rt.look(&k2624) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2607 = zp::Acc::new();
                                              for (h2605, t2606) in zp::groups(&t2601) {
                                                rt.tick();
                                                let mut k2622 = rt.key(0xb6eb1f76aca56843);
                                                let hs2623 = rt.token(&t2606);
                                                k2622.hash(hs2623);
                                                k2622.path(&p2584);
                                                k2622.path(a1);
                                                k2622.path(a2);
                                                let s2609 = match rt.look(&k2622) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2612 = zp::Acc::new();
                                                for (h2610, t2611) in zp::groups(&t2606) {
                                                rt.tick();
                                                let mut k2620 = rt.key(0xca6737544394ca14);
                                                let hs2621 = rt.token(&t2611);
                                                k2620.hash(hs2621);
                                                k2620.path(&p2584);
                                                k2620.path(a1);
                                                k2620.path(a2);
                                                let s2614 = match rt.look(&k2620) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2617 = zp::Acc::new();
                                                for (h2615, t2616) in zp::groups(&t2611) {
                                                rt.tick();
                                                let s2619 = r40(rt, i, &p2584, a1, a2, &t2616);
                                                acc2617.add(s2619);
                                                }
                                                acc2617.done()
                                                    };
                                                    rt.keep(k2620, &v);
                                                    v
                                                  }
                                                };
                                                acc2612.add(s2614);
                                                }
                                                acc2612.done()
                                                    };
                                                    rt.keep(k2622, &v);
                                                    v
                                                  }
                                                };
                                                acc2607.add(s2609);
                                              }
                                              acc2607.done()
                                            };
                                            rt.keep(k2624, &v);
                                            v
                                          }
                                        };
                                        acc2602.add(s2604);
                                      }
                                      acc2602.done()
                                    };
                                    rt.keep(k2626, &v);
                                    v
                                  }
                                };
                                acc2597.add(s2599);
                              }
                              acc2597.done()
                            };
                            rt.keep(k2628, &v);
                            v
                          }
                        };
                        acc2592.add(s2594);
                      }
                      acc2592.done()
                    };
                    rt.keep(k2630, &v);
                    v
                  }
                };
                acc2587.add(s2589);
              }
              acc2587.done()
            };
            rt.keep(k2632, &v);
            v
          }
        };
        acc2581.add(s2583);
      }
      acc2581.done()
    };
    let s2635 = zp::raf(b0, &i.l[1]);
    let s2634 = {
      let mut acc2638 = zp::Acc::new();
      for (h2636, t2637) in zp::groups(&s2635) {
        rt.tick();
        let hp2641 = [h2636];
        let mut k2704 = rt.key(0x68a96cb246749f6d);
        let hs2705 = rt.token(&t2637);
        k2704.hash(hs2705);
        k2704.path(&hp2641);
        k2704.path(a0);
        k2704.path(a1);
        k2704.path(a2);
        let s2640 = match rt.look(&k2704) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2644 = zp::Acc::new();
              for (h2642, t2643) in zp::groups(&t2637) {
                rt.tick();
                let hp2647 = [h2642];
                let p2648 = zp::cat_path(&hp2641, &hp2647);
                let mut k2702 = rt.key(0xa97e18681f1c77ba);
                let hs2703 = rt.token(&t2643);
                k2702.hash(hs2703);
                k2702.path(&p2648);
                k2702.path(a0);
                k2702.path(a1);
                k2702.path(a2);
                let s2646 = match rt.look(&k2702) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2651 = zp::Acc::new();
                      for (h2649, t2650) in zp::groups(&t2643) {
                        rt.tick();
                        let hp2654 = [h2649];
                        let p2655 = zp::cat_path(&p2648, &hp2654);
                        let mut k2700 = rt.key(0x4989760017f88491);
                        let hs2701 = rt.token(&t2650);
                        k2700.hash(hs2701);
                        k2700.path(&p2655);
                        k2700.path(a0);
                        k2700.path(a1);
                        k2700.path(a2);
                        let s2653 = match rt.look(&k2700) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2658 = zp::Acc::new();
                              for (h2656, t2657) in zp::groups(&t2650) {
                                rt.tick();
                                let hp2661 = [h2656];
                                let p2662 = zp::cat_path(&p2655, &hp2661);
                                let mut k2698 = rt.key(0xd3ae63ababeea144);
                                let hs2699 = rt.token(&t2657);
                                k2698.hash(hs2699);
                                k2698.path(&p2662);
                                k2698.path(a0);
                                k2698.path(a1);
                                k2698.path(a2);
                                let s2660 = match rt.look(&k2698) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2665 = zp::Acc::new();
                                      for (h2663, t2664) in zp::groups(&t2657) {
                                        rt.tick();
                                        let hp2668 = [h2663];
                                        let p2669 = zp::cat_path(&p2662, &hp2668);
                                        let mut k2696 = rt.key(0x10b564c780a8f224);
                                        let hs2697 = rt.token(&t2664);
                                        k2696.hash(hs2697);
                                        k2696.path(&p2669);
                                        k2696.path(a0);
                                        k2696.path(a1);
                                        k2696.path(a2);
                                        let s2667 = match rt.look(&k2696) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2672 = zp::Acc::new();
                                              for (h2670, t2671) in zp::groups(&t2664) {
                                                rt.tick();
                                                let hp2675 = [h2670];
                                                let p2676 = zp::cat_path(&p2669, &hp2675);
                                                let mut k2694 = rt.key(0x575c3851257169d2);
                                                let hs2695 = rt.token(&t2671);
                                                k2694.hash(hs2695);
                                                k2694.path(&p2676);
                                                k2694.path(a0);
                                                k2694.path(a1);
                                                k2694.path(a2);
                                                let s2674 = match rt.look(&k2694) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2679 = zp::Acc::new();
                                                for (h2677, t2678) in zp::groups(&t2671) {
                                                rt.tick();
                                                let hp2682 = [h2677];
                                                let p2683 = zp::cat_path(&p2676, &hp2682);
                                                let mut k2692 = rt.key(0xc5f84d5197ee2346);
                                                let hs2693 = rt.token(&t2678);
                                                k2692.hash(hs2693);
                                                k2692.path(&p2683);
                                                k2692.path(a0);
                                                k2692.path(a1);
                                                k2692.path(a2);
                                                let s2681 = match rt.look(&k2692) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2686 = zp::Acc::new();
                                                for (h2684, t2685) in zp::groups(&t2678) {
                                                rt.tick();
                                                let hp2688 = [h2684];
                                                let p2689 = zp::cat_path(&p2683, &hp2688);
                                                let p2690 = zp::cat_path(a0, &p2689);
                                                let s2691 = r35(rt, i, &p2690, a1, a2, &t2685);
                                                acc2686.add(s2691);
                                                }
                                                acc2686.done()
                                                    };
                                                    rt.keep(k2692, &v);
                                                    v
                                                  }
                                                };
                                                acc2679.add(s2681);
                                                }
                                                acc2679.done()
                                                    };
                                                    rt.keep(k2694, &v);
                                                    v
                                                  }
                                                };
                                                acc2672.add(s2674);
                                              }
                                              acc2672.done()
                                            };
                                            rt.keep(k2696, &v);
                                            v
                                          }
                                        };
                                        acc2665.add(s2667);
                                      }
                                      acc2665.done()
                                    };
                                    rt.keep(k2698, &v);
                                    v
                                  }
                                };
                                acc2658.add(s2660);
                              }
                              acc2658.done()
                            };
                            rt.keep(k2700, &v);
                            v
                          }
                        };
                        acc2651.add(s2653);
                      }
                      acc2651.done()
                    };
                    rt.keep(k2702, &v);
                    v
                  }
                };
                acc2644.add(s2646);
              }
              acc2644.done()
            };
            rt.keep(k2704, &v);
            v
          }
        };
        acc2638.add(s2640);
      }
      acc2638.done()
    };
    let s2706 = zp::union(&s2577, &s2634);
    let res2576 = s2706;
    rt.leave();
    rt.keep(k2575, &res2576);
    res2576
}

fn r36(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2707 = rt.key(36);
    k2707.path(a0);
    k2707.path(a1);
    k2707.path(a2);
    k2707.space(rt, b0);
    if let Some(v) = rt.look(&k2707) {
        return v;
    }
    rt.enter();
    let s2710 = zp::res(b0, &i.l[1]);
    let p2716 = zp::cat_path(a0, &i.k[1]);
    let s2709 = {
      let mut acc2713 = zp::Acc::new();
      for (h2711, t2712) in zp::groups(&s2710) {
        rt.tick();
        let mut k2764 = rt.key(0xfe23f27c2711716a);
        let hs2765 = rt.token(&t2712);
        k2764.hash(hs2765);
        k2764.path(&p2716);
        k2764.path(a1);
        k2764.path(a2);
        let s2715 = match rt.look(&k2764) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2719 = zp::Acc::new();
              for (h2717, t2718) in zp::groups(&t2712) {
                rt.tick();
                let mut k2762 = rt.key(0x000701a5462cb169);
                let hs2763 = rt.token(&t2718);
                k2762.hash(hs2763);
                k2762.path(&p2716);
                k2762.path(a1);
                k2762.path(a2);
                let s2721 = match rt.look(&k2762) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2724 = zp::Acc::new();
                      for (h2722, t2723) in zp::groups(&t2718) {
                        rt.tick();
                        let mut k2760 = rt.key(0xb4be533ab0d408ae);
                        let hs2761 = rt.token(&t2723);
                        k2760.hash(hs2761);
                        k2760.path(&p2716);
                        k2760.path(a1);
                        k2760.path(a2);
                        let s2726 = match rt.look(&k2760) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2729 = zp::Acc::new();
                              for (h2727, t2728) in zp::groups(&t2723) {
                                rt.tick();
                                let mut k2758 = rt.key(0x7b1a26b69c4f02f7);
                                let hs2759 = rt.token(&t2728);
                                k2758.hash(hs2759);
                                k2758.path(&p2716);
                                k2758.path(a1);
                                k2758.path(a2);
                                let s2731 = match rt.look(&k2758) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2734 = zp::Acc::new();
                                      for (h2732, t2733) in zp::groups(&t2728) {
                                        rt.tick();
                                        let mut k2756 = rt.key(0xe569f4e5bf9392d6);
                                        let hs2757 = rt.token(&t2733);
                                        k2756.hash(hs2757);
                                        k2756.path(&p2716);
                                        k2756.path(a1);
                                        k2756.path(a2);
                                        let s2736 = match rt.look(&k2756) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2739 = zp::Acc::new();
                                              for (h2737, t2738) in zp::groups(&t2733) {
                                                rt.tick();
                                                let mut k2754 = rt.key(0x2c07ef729f3eaeab);
                                                let hs2755 = rt.token(&t2738);
                                                k2754.hash(hs2755);
                                                k2754.path(&p2716);
                                                k2754.path(a1);
                                                k2754.path(a2);
                                                let s2741 = match rt.look(&k2754) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2744 = zp::Acc::new();
                                                for (h2742, t2743) in zp::groups(&t2738) {
                                                rt.tick();
                                                let mut k2752 = rt.key(0x96489203ddb7f156);
                                                let hs2753 = rt.token(&t2743);
                                                k2752.hash(hs2753);
                                                k2752.path(&p2716);
                                                k2752.path(a1);
                                                k2752.path(a2);
                                                let s2746 = match rt.look(&k2752) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2749 = zp::Acc::new();
                                                for (h2747, t2748) in zp::groups(&t2743) {
                                                rt.tick();
                                                let s2751 = r41(rt, i, &p2716, a1, a2, &t2748);
                                                acc2749.add(s2751);
                                                }
                                                acc2749.done()
                                                    };
                                                    rt.keep(k2752, &v);
                                                    v
                                                  }
                                                };
                                                acc2744.add(s2746);
                                                }
                                                acc2744.done()
                                                    };
                                                    rt.keep(k2754, &v);
                                                    v
                                                  }
                                                };
                                                acc2739.add(s2741);
                                              }
                                              acc2739.done()
                                            };
                                            rt.keep(k2756, &v);
                                            v
                                          }
                                        };
                                        acc2734.add(s2736);
                                      }
                                      acc2734.done()
                                    };
                                    rt.keep(k2758, &v);
                                    v
                                  }
                                };
                                acc2729.add(s2731);
                              }
                              acc2729.done()
                            };
                            rt.keep(k2760, &v);
                            v
                          }
                        };
                        acc2724.add(s2726);
                      }
                      acc2724.done()
                    };
                    rt.keep(k2762, &v);
                    v
                  }
                };
                acc2719.add(s2721);
              }
              acc2719.done()
            };
            rt.keep(k2764, &v);
            v
          }
        };
        acc2713.add(s2715);
      }
      acc2713.done()
    };
    let s2767 = zp::raf(b0, &i.l[1]);
    let s2766 = {
      let mut acc2770 = zp::Acc::new();
      for (h2768, t2769) in zp::groups(&s2767) {
        rt.tick();
        let hp2773 = [h2768];
        let mut k2836 = rt.key(0x2acca5e3e2326f72);
        let hs2837 = rt.token(&t2769);
        k2836.hash(hs2837);
        k2836.path(&hp2773);
        k2836.path(a0);
        k2836.path(a1);
        k2836.path(a2);
        let s2772 = match rt.look(&k2836) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2776 = zp::Acc::new();
              for (h2774, t2775) in zp::groups(&t2769) {
                rt.tick();
                let hp2779 = [h2774];
                let p2780 = zp::cat_path(&hp2773, &hp2779);
                let mut k2834 = rt.key(0x812dd7b04b8ab683);
                let hs2835 = rt.token(&t2775);
                k2834.hash(hs2835);
                k2834.path(&p2780);
                k2834.path(a0);
                k2834.path(a1);
                k2834.path(a2);
                let s2778 = match rt.look(&k2834) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2783 = zp::Acc::new();
                      for (h2781, t2782) in zp::groups(&t2775) {
                        rt.tick();
                        let hp2786 = [h2781];
                        let p2787 = zp::cat_path(&p2780, &hp2786);
                        let mut k2832 = rt.key(0x328e7c8416280666);
                        let hs2833 = rt.token(&t2782);
                        k2832.hash(hs2833);
                        k2832.path(&p2787);
                        k2832.path(a0);
                        k2832.path(a1);
                        k2832.path(a2);
                        let s2785 = match rt.look(&k2832) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2790 = zp::Acc::new();
                              for (h2788, t2789) in zp::groups(&t2782) {
                                rt.tick();
                                let hp2793 = [h2788];
                                let p2794 = zp::cat_path(&p2787, &hp2793);
                                let mut k2830 = rt.key(0xb5d7779e424a747d);
                                let hs2831 = rt.token(&t2789);
                                k2830.hash(hs2831);
                                k2830.path(&p2794);
                                k2830.path(a0);
                                k2830.path(a1);
                                k2830.path(a2);
                                let s2792 = match rt.look(&k2830) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2797 = zp::Acc::new();
                                      for (h2795, t2796) in zp::groups(&t2789) {
                                        rt.tick();
                                        let hp2800 = [h2795];
                                        let p2801 = zp::cat_path(&p2794, &hp2800);
                                        let mut k2828 = rt.key(0x569302cc649ef64c);
                                        let hs2829 = rt.token(&t2796);
                                        k2828.hash(hs2829);
                                        k2828.path(&p2801);
                                        k2828.path(a0);
                                        k2828.path(a1);
                                        k2828.path(a2);
                                        let s2799 = match rt.look(&k2828) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2804 = zp::Acc::new();
                                              for (h2802, t2803) in zp::groups(&t2796) {
                                                rt.tick();
                                                let hp2807 = [h2802];
                                                let p2808 = zp::cat_path(&p2801, &hp2807);
                                                let mut k2826 = rt.key(0x2566127153cf3117);
                                                let hs2827 = rt.token(&t2803);
                                                k2826.hash(hs2827);
                                                k2826.path(&p2808);
                                                k2826.path(a0);
                                                k2826.path(a1);
                                                k2826.path(a2);
                                                let s2806 = match rt.look(&k2826) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2811 = zp::Acc::new();
                                                for (h2809, t2810) in zp::groups(&t2803) {
                                                rt.tick();
                                                let hp2814 = [h2809];
                                                let p2815 = zp::cat_path(&p2808, &hp2814);
                                                let mut k2824 = rt.key(0x6cbd7f89a7e2e457);
                                                let hs2825 = rt.token(&t2810);
                                                k2824.hash(hs2825);
                                                k2824.path(&p2815);
                                                k2824.path(a0);
                                                k2824.path(a1);
                                                k2824.path(a2);
                                                let s2813 = match rt.look(&k2824) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2818 = zp::Acc::new();
                                                for (h2816, t2817) in zp::groups(&t2810) {
                                                rt.tick();
                                                let hp2820 = [h2816];
                                                let p2821 = zp::cat_path(&p2815, &hp2820);
                                                let p2822 = zp::cat_path(a0, &p2821);
                                                let s2823 = r36(rt, i, &p2822, a1, a2, &t2817);
                                                acc2818.add(s2823);
                                                }
                                                acc2818.done()
                                                    };
                                                    rt.keep(k2824, &v);
                                                    v
                                                  }
                                                };
                                                acc2811.add(s2813);
                                                }
                                                acc2811.done()
                                                    };
                                                    rt.keep(k2826, &v);
                                                    v
                                                  }
                                                };
                                                acc2804.add(s2806);
                                              }
                                              acc2804.done()
                                            };
                                            rt.keep(k2828, &v);
                                            v
                                          }
                                        };
                                        acc2797.add(s2799);
                                      }
                                      acc2797.done()
                                    };
                                    rt.keep(k2830, &v);
                                    v
                                  }
                                };
                                acc2790.add(s2792);
                              }
                              acc2790.done()
                            };
                            rt.keep(k2832, &v);
                            v
                          }
                        };
                        acc2783.add(s2785);
                      }
                      acc2783.done()
                    };
                    rt.keep(k2834, &v);
                    v
                  }
                };
                acc2776.add(s2778);
              }
              acc2776.done()
            };
            rt.keep(k2836, &v);
            v
          }
        };
        acc2770.add(s2772);
      }
      acc2770.done()
    };
    let s2838 = zp::union(&s2709, &s2766);
    let res2708 = s2838;
    rt.leave();
    rt.keep(k2707, &res2708);
    res2708
}

fn r37(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2839 = rt.key(37);
    k2839.path(a0);
    k2839.path(a1);
    k2839.path(a2);
    k2839.space(rt, b0);
    if let Some(v) = rt.look(&k2839) {
        return v;
    }
    rt.enter();
    let s2842 = zp::res(b0, &i.l[1]);
    let p2848 = zp::cat_path(a0, &i.k[1]);
    let s2841 = {
      let mut acc2845 = zp::Acc::new();
      for (h2843, t2844) in zp::groups(&s2842) {
        rt.tick();
        let mut k2896 = rt.key(0x94a47eff42194ad1);
        let hs2897 = rt.token(&t2844);
        k2896.hash(hs2897);
        k2896.path(&p2848);
        k2896.path(a1);
        k2896.path(a2);
        let s2847 = match rt.look(&k2896) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2851 = zp::Acc::new();
              for (h2849, t2850) in zp::groups(&t2844) {
                rt.tick();
                let mut k2894 = rt.key(0x843799c2102273c4);
                let hs2895 = rt.token(&t2850);
                k2894.hash(hs2895);
                k2894.path(&p2848);
                k2894.path(a1);
                k2894.path(a2);
                let s2853 = match rt.look(&k2894) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2856 = zp::Acc::new();
                      for (h2854, t2855) in zp::groups(&t2850) {
                        rt.tick();
                        let mut k2892 = rt.key(0x08c7852c9ed0f25d);
                        let hs2893 = rt.token(&t2855);
                        k2892.hash(hs2893);
                        k2892.path(&p2848);
                        k2892.path(a1);
                        k2892.path(a2);
                        let s2858 = match rt.look(&k2892) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2861 = zp::Acc::new();
                              for (h2859, t2860) in zp::groups(&t2855) {
                                rt.tick();
                                let mut k2890 = rt.key(0x1cc27d7cb9ca317c);
                                let hs2891 = rt.token(&t2860);
                                k2890.hash(hs2891);
                                k2890.path(&p2848);
                                k2890.path(a1);
                                k2890.path(a2);
                                let s2863 = match rt.look(&k2890) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2866 = zp::Acc::new();
                                      for (h2864, t2865) in zp::groups(&t2860) {
                                        rt.tick();
                                        let mut k2888 = rt.key(0xa5ab8a6fab0df481);
                                        let hs2889 = rt.token(&t2865);
                                        k2888.hash(hs2889);
                                        k2888.path(&p2848);
                                        k2888.path(a1);
                                        k2888.path(a2);
                                        let s2868 = match rt.look(&k2888) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2871 = zp::Acc::new();
                                              for (h2869, t2870) in zp::groups(&t2865) {
                                                rt.tick();
                                                let mut k2886 = rt.key(0xe282ab2d8b4e974c);
                                                let hs2887 = rt.token(&t2870);
                                                k2886.hash(hs2887);
                                                k2886.path(&p2848);
                                                k2886.path(a1);
                                                k2886.path(a2);
                                                let s2873 = match rt.look(&k2886) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2876 = zp::Acc::new();
                                                for (h2874, t2875) in zp::groups(&t2870) {
                                                rt.tick();
                                                let mut k2884 = rt.key(0xc31a1856570b2e3d);
                                                let hs2885 = rt.token(&t2875);
                                                k2884.hash(hs2885);
                                                k2884.path(&p2848);
                                                k2884.path(a1);
                                                k2884.path(a2);
                                                let s2878 = match rt.look(&k2884) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2881 = zp::Acc::new();
                                                for (h2879, t2880) in zp::groups(&t2875) {
                                                rt.tick();
                                                let s2883 = r42(rt, i, &p2848, a1, a2, &t2880);
                                                acc2881.add(s2883);
                                                }
                                                acc2881.done()
                                                    };
                                                    rt.keep(k2884, &v);
                                                    v
                                                  }
                                                };
                                                acc2876.add(s2878);
                                                }
                                                acc2876.done()
                                                    };
                                                    rt.keep(k2886, &v);
                                                    v
                                                  }
                                                };
                                                acc2871.add(s2873);
                                              }
                                              acc2871.done()
                                            };
                                            rt.keep(k2888, &v);
                                            v
                                          }
                                        };
                                        acc2866.add(s2868);
                                      }
                                      acc2866.done()
                                    };
                                    rt.keep(k2890, &v);
                                    v
                                  }
                                };
                                acc2861.add(s2863);
                              }
                              acc2861.done()
                            };
                            rt.keep(k2892, &v);
                            v
                          }
                        };
                        acc2856.add(s2858);
                      }
                      acc2856.done()
                    };
                    rt.keep(k2894, &v);
                    v
                  }
                };
                acc2851.add(s2853);
              }
              acc2851.done()
            };
            rt.keep(k2896, &v);
            v
          }
        };
        acc2845.add(s2847);
      }
      acc2845.done()
    };
    let s2899 = zp::raf(b0, &i.l[1]);
    let s2898 = {
      let mut acc2902 = zp::Acc::new();
      for (h2900, t2901) in zp::groups(&s2899) {
        rt.tick();
        let hp2905 = [h2900];
        let mut k2968 = rt.key(0xc91474cd247fcf02);
        let hs2969 = rt.token(&t2901);
        k2968.hash(hs2969);
        k2968.path(&hp2905);
        k2968.path(a0);
        k2968.path(a1);
        k2968.path(a2);
        let s2904 = match rt.look(&k2968) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2908 = zp::Acc::new();
              for (h2906, t2907) in zp::groups(&t2901) {
                rt.tick();
                let hp2911 = [h2906];
                let p2912 = zp::cat_path(&hp2905, &hp2911);
                let mut k2966 = rt.key(0xe61cab98e1a6b8f0);
                let hs2967 = rt.token(&t2907);
                k2966.hash(hs2967);
                k2966.path(&p2912);
                k2966.path(a0);
                k2966.path(a1);
                k2966.path(a2);
                let s2910 = match rt.look(&k2966) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2915 = zp::Acc::new();
                      for (h2913, t2914) in zp::groups(&t2907) {
                        rt.tick();
                        let hp2918 = [h2913];
                        let p2919 = zp::cat_path(&p2912, &hp2918);
                        let mut k2964 = rt.key(0xbbf7ab5f5c59cd5a);
                        let hs2965 = rt.token(&t2914);
                        k2964.hash(hs2965);
                        k2964.path(&p2919);
                        k2964.path(a0);
                        k2964.path(a1);
                        k2964.path(a2);
                        let s2917 = match rt.look(&k2964) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2922 = zp::Acc::new();
                              for (h2920, t2921) in zp::groups(&t2914) {
                                rt.tick();
                                let hp2925 = [h2920];
                                let p2926 = zp::cat_path(&p2919, &hp2925);
                                let mut k2962 = rt.key(0x68d9830ebb9f11d6);
                                let hs2963 = rt.token(&t2921);
                                k2962.hash(hs2963);
                                k2962.path(&p2926);
                                k2962.path(a0);
                                k2962.path(a1);
                                k2962.path(a2);
                                let s2924 = match rt.look(&k2962) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2929 = zp::Acc::new();
                                      for (h2927, t2928) in zp::groups(&t2921) {
                                        rt.tick();
                                        let hp2932 = [h2927];
                                        let p2933 = zp::cat_path(&p2926, &hp2932);
                                        let mut k2960 = rt.key(0x7896c96bf6290044);
                                        let hs2961 = rt.token(&t2928);
                                        k2960.hash(hs2961);
                                        k2960.path(&p2933);
                                        k2960.path(a0);
                                        k2960.path(a1);
                                        k2960.path(a2);
                                        let s2931 = match rt.look(&k2960) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc2936 = zp::Acc::new();
                                              for (h2934, t2935) in zp::groups(&t2928) {
                                                rt.tick();
                                                let hp2939 = [h2934];
                                                let p2940 = zp::cat_path(&p2933, &hp2939);
                                                let mut k2958 = rt.key(0xe5b587d45f9b7a3c);
                                                let hs2959 = rt.token(&t2935);
                                                k2958.hash(hs2959);
                                                k2958.path(&p2940);
                                                k2958.path(a0);
                                                k2958.path(a1);
                                                k2958.path(a2);
                                                let s2938 = match rt.look(&k2958) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2943 = zp::Acc::new();
                                                for (h2941, t2942) in zp::groups(&t2935) {
                                                rt.tick();
                                                let hp2946 = [h2941];
                                                let p2947 = zp::cat_path(&p2940, &hp2946);
                                                let mut k2956 = rt.key(0x7dc5e47d8588d56e);
                                                let hs2957 = rt.token(&t2942);
                                                k2956.hash(hs2957);
                                                k2956.path(&p2947);
                                                k2956.path(a0);
                                                k2956.path(a1);
                                                k2956.path(a2);
                                                let s2945 = match rt.look(&k2956) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc2950 = zp::Acc::new();
                                                for (h2948, t2949) in zp::groups(&t2942) {
                                                rt.tick();
                                                let hp2952 = [h2948];
                                                let p2953 = zp::cat_path(&p2947, &hp2952);
                                                let p2954 = zp::cat_path(a0, &p2953);
                                                let s2955 = r37(rt, i, &p2954, a1, a2, &t2949);
                                                acc2950.add(s2955);
                                                }
                                                acc2950.done()
                                                    };
                                                    rt.keep(k2956, &v);
                                                    v
                                                  }
                                                };
                                                acc2943.add(s2945);
                                                }
                                                acc2943.done()
                                                    };
                                                    rt.keep(k2958, &v);
                                                    v
                                                  }
                                                };
                                                acc2936.add(s2938);
                                              }
                                              acc2936.done()
                                            };
                                            rt.keep(k2960, &v);
                                            v
                                          }
                                        };
                                        acc2929.add(s2931);
                                      }
                                      acc2929.done()
                                    };
                                    rt.keep(k2962, &v);
                                    v
                                  }
                                };
                                acc2922.add(s2924);
                              }
                              acc2922.done()
                            };
                            rt.keep(k2964, &v);
                            v
                          }
                        };
                        acc2915.add(s2917);
                      }
                      acc2915.done()
                    };
                    rt.keep(k2966, &v);
                    v
                  }
                };
                acc2908.add(s2910);
              }
              acc2908.done()
            };
            rt.keep(k2968, &v);
            v
          }
        };
        acc2902.add(s2904);
      }
      acc2902.done()
    };
    let s2970 = zp::union(&s2841, &s2898);
    let res2840 = s2970;
    rt.leave();
    rt.keep(k2839, &res2840);
    res2840
}

fn r38(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k2971 = rt.key(38);
    k2971.path(a0);
    k2971.path(a1);
    k2971.path(a2);
    k2971.space(rt, b0);
    if let Some(v) = rt.look(&k2971) {
        return v;
    }
    rt.enter();
    let s2974 = zp::res(b0, &i.l[1]);
    let p2980 = zp::cat_path(a0, &i.k[1]);
    let s2973 = {
      let mut acc2977 = zp::Acc::new();
      for (h2975, t2976) in zp::groups(&s2974) {
        rt.tick();
        let mut k3028 = rt.key(0xb7f82fc5ecc5160a);
        let hs3029 = rt.token(&t2976);
        k3028.hash(hs3029);
        k3028.path(&p2980);
        k3028.path(a1);
        k3028.path(a2);
        let s2979 = match rt.look(&k3028) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc2983 = zp::Acc::new();
              for (h2981, t2982) in zp::groups(&t2976) {
                rt.tick();
                let mut k3026 = rt.key(0x5662229be91eaf2e);
                let hs3027 = rt.token(&t2982);
                k3026.hash(hs3027);
                k3026.path(&p2980);
                k3026.path(a1);
                k3026.path(a2);
                let s2985 = match rt.look(&k3026) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc2988 = zp::Acc::new();
                      for (h2986, t2987) in zp::groups(&t2982) {
                        rt.tick();
                        let mut k3024 = rt.key(0x67d3c89a9afe43f0);
                        let hs3025 = rt.token(&t2987);
                        k3024.hash(hs3025);
                        k3024.path(&p2980);
                        k3024.path(a1);
                        k3024.path(a2);
                        let s2990 = match rt.look(&k3024) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc2993 = zp::Acc::new();
                              for (h2991, t2992) in zp::groups(&t2987) {
                                rt.tick();
                                let mut k3022 = rt.key(0x9c058cf47baf1370);
                                let hs3023 = rt.token(&t2992);
                                k3022.hash(hs3023);
                                k3022.path(&p2980);
                                k3022.path(a1);
                                k3022.path(a2);
                                let s2995 = match rt.look(&k3022) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc2998 = zp::Acc::new();
                                      for (h2996, t2997) in zp::groups(&t2992) {
                                        rt.tick();
                                        let mut k3020 = rt.key(0xcedead661bcdf34e);
                                        let hs3021 = rt.token(&t2997);
                                        k3020.hash(hs3021);
                                        k3020.path(&p2980);
                                        k3020.path(a1);
                                        k3020.path(a2);
                                        let s3000 = match rt.look(&k3020) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3003 = zp::Acc::new();
                                              for (h3001, t3002) in zp::groups(&t2997) {
                                                rt.tick();
                                                let mut k3018 = rt.key(0xb606ac20dfc89faa);
                                                let hs3019 = rt.token(&t3002);
                                                k3018.hash(hs3019);
                                                k3018.path(&p2980);
                                                k3018.path(a1);
                                                k3018.path(a2);
                                                let s3005 = match rt.look(&k3018) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3008 = zp::Acc::new();
                                                for (h3006, t3007) in zp::groups(&t3002) {
                                                rt.tick();
                                                let mut k3016 = rt.key(0xefeb9ea8d05e6b24);
                                                let hs3017 = rt.token(&t3007);
                                                k3016.hash(hs3017);
                                                k3016.path(&p2980);
                                                k3016.path(a1);
                                                k3016.path(a2);
                                                let s3010 = match rt.look(&k3016) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3013 = zp::Acc::new();
                                                for (h3011, t3012) in zp::groups(&t3007) {
                                                rt.tick();
                                                let s3015 = r43(rt, i, &p2980, a1, a2, &t3012);
                                                acc3013.add(s3015);
                                                }
                                                acc3013.done()
                                                    };
                                                    rt.keep(k3016, &v);
                                                    v
                                                  }
                                                };
                                                acc3008.add(s3010);
                                                }
                                                acc3008.done()
                                                    };
                                                    rt.keep(k3018, &v);
                                                    v
                                                  }
                                                };
                                                acc3003.add(s3005);
                                              }
                                              acc3003.done()
                                            };
                                            rt.keep(k3020, &v);
                                            v
                                          }
                                        };
                                        acc2998.add(s3000);
                                      }
                                      acc2998.done()
                                    };
                                    rt.keep(k3022, &v);
                                    v
                                  }
                                };
                                acc2993.add(s2995);
                              }
                              acc2993.done()
                            };
                            rt.keep(k3024, &v);
                            v
                          }
                        };
                        acc2988.add(s2990);
                      }
                      acc2988.done()
                    };
                    rt.keep(k3026, &v);
                    v
                  }
                };
                acc2983.add(s2985);
              }
              acc2983.done()
            };
            rt.keep(k3028, &v);
            v
          }
        };
        acc2977.add(s2979);
      }
      acc2977.done()
    };
    let s3031 = zp::raf(b0, &i.l[1]);
    let s3030 = {
      let mut acc3034 = zp::Acc::new();
      for (h3032, t3033) in zp::groups(&s3031) {
        rt.tick();
        let hp3037 = [h3032];
        let mut k3100 = rt.key(0x112f3fca5a61ad7d);
        let hs3101 = rt.token(&t3033);
        k3100.hash(hs3101);
        k3100.path(&hp3037);
        k3100.path(a0);
        k3100.path(a1);
        k3100.path(a2);
        let s3036 = match rt.look(&k3100) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3040 = zp::Acc::new();
              for (h3038, t3039) in zp::groups(&t3033) {
                rt.tick();
                let hp3043 = [h3038];
                let p3044 = zp::cat_path(&hp3037, &hp3043);
                let mut k3098 = rt.key(0x93803ea4e2c7b74c);
                let hs3099 = rt.token(&t3039);
                k3098.hash(hs3099);
                k3098.path(&p3044);
                k3098.path(a0);
                k3098.path(a1);
                k3098.path(a2);
                let s3042 = match rt.look(&k3098) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3047 = zp::Acc::new();
                      for (h3045, t3046) in zp::groups(&t3039) {
                        rt.tick();
                        let hp3050 = [h3045];
                        let p3051 = zp::cat_path(&p3044, &hp3050);
                        let mut k3096 = rt.key(0xa282b256eac0ca09);
                        let hs3097 = rt.token(&t3046);
                        k3096.hash(hs3097);
                        k3096.path(&p3051);
                        k3096.path(a0);
                        k3096.path(a1);
                        k3096.path(a2);
                        let s3049 = match rt.look(&k3096) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3054 = zp::Acc::new();
                              for (h3052, t3053) in zp::groups(&t3046) {
                                rt.tick();
                                let hp3057 = [h3052];
                                let p3058 = zp::cat_path(&p3051, &hp3057);
                                let mut k3094 = rt.key(0x1d940c4fdacabe8e);
                                let hs3095 = rt.token(&t3053);
                                k3094.hash(hs3095);
                                k3094.path(&p3058);
                                k3094.path(a0);
                                k3094.path(a1);
                                k3094.path(a2);
                                let s3056 = match rt.look(&k3094) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3061 = zp::Acc::new();
                                      for (h3059, t3060) in zp::groups(&t3053) {
                                        rt.tick();
                                        let hp3064 = [h3059];
                                        let p3065 = zp::cat_path(&p3058, &hp3064);
                                        let mut k3092 = rt.key(0x7a5703e37fae9747);
                                        let hs3093 = rt.token(&t3060);
                                        k3092.hash(hs3093);
                                        k3092.path(&p3065);
                                        k3092.path(a0);
                                        k3092.path(a1);
                                        k3092.path(a2);
                                        let s3063 = match rt.look(&k3092) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3068 = zp::Acc::new();
                                              for (h3066, t3067) in zp::groups(&t3060) {
                                                rt.tick();
                                                let hp3071 = [h3066];
                                                let p3072 = zp::cat_path(&p3065, &hp3071);
                                                let mut k3090 = rt.key(0xb147d997b07a1fb0);
                                                let hs3091 = rt.token(&t3067);
                                                k3090.hash(hs3091);
                                                k3090.path(&p3072);
                                                k3090.path(a0);
                                                k3090.path(a1);
                                                k3090.path(a2);
                                                let s3070 = match rt.look(&k3090) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3075 = zp::Acc::new();
                                                for (h3073, t3074) in zp::groups(&t3067) {
                                                rt.tick();
                                                let hp3078 = [h3073];
                                                let p3079 = zp::cat_path(&p3072, &hp3078);
                                                let mut k3088 = rt.key(0xa1c50e569d5487e5);
                                                let hs3089 = rt.token(&t3074);
                                                k3088.hash(hs3089);
                                                k3088.path(&p3079);
                                                k3088.path(a0);
                                                k3088.path(a1);
                                                k3088.path(a2);
                                                let s3077 = match rt.look(&k3088) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3082 = zp::Acc::new();
                                                for (h3080, t3081) in zp::groups(&t3074) {
                                                rt.tick();
                                                let hp3084 = [h3080];
                                                let p3085 = zp::cat_path(&p3079, &hp3084);
                                                let p3086 = zp::cat_path(a0, &p3085);
                                                let s3087 = r38(rt, i, &p3086, a1, a2, &t3081);
                                                acc3082.add(s3087);
                                                }
                                                acc3082.done()
                                                    };
                                                    rt.keep(k3088, &v);
                                                    v
                                                  }
                                                };
                                                acc3075.add(s3077);
                                                }
                                                acc3075.done()
                                                    };
                                                    rt.keep(k3090, &v);
                                                    v
                                                  }
                                                };
                                                acc3068.add(s3070);
                                              }
                                              acc3068.done()
                                            };
                                            rt.keep(k3092, &v);
                                            v
                                          }
                                        };
                                        acc3061.add(s3063);
                                      }
                                      acc3061.done()
                                    };
                                    rt.keep(k3094, &v);
                                    v
                                  }
                                };
                                acc3054.add(s3056);
                              }
                              acc3054.done()
                            };
                            rt.keep(k3096, &v);
                            v
                          }
                        };
                        acc3047.add(s3049);
                      }
                      acc3047.done()
                    };
                    rt.keep(k3098, &v);
                    v
                  }
                };
                acc3040.add(s3042);
              }
              acc3040.done()
            };
            rt.keep(k3100, &v);
            v
          }
        };
        acc3034.add(s3036);
      }
      acc3034.done()
    };
    let s3102 = zp::union(&s2973, &s3030);
    let res2972 = s3102;
    rt.leave();
    rt.keep(k2971, &res2972);
    res2972
}

fn r39(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3103 = rt.key(39);
    k3103.path(a0);
    k3103.path(a1);
    k3103.space(rt, b0);
    if let Some(v) = rt.look(&k3103) {
        return v;
    }
    rt.enter();
    let s3106 = zp::res(b0, &i.l[1]);
    let p3112 = zp::cat_path(a0, &i.k[1]);
    let s3105 = {
      let mut acc3109 = zp::Acc::new();
      for (h3107, t3108) in zp::groups(&s3106) {
        rt.tick();
        let mut k3160 = rt.key(0xb8ab0737f289755f);
        let hs3161 = rt.token(&t3108);
        k3160.hash(hs3161);
        k3160.path(&p3112);
        k3160.path(a1);
        let s3111 = match rt.look(&k3160) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3115 = zp::Acc::new();
              for (h3113, t3114) in zp::groups(&t3108) {
                rt.tick();
                let mut k3158 = rt.key(0x39b8ca3221878ac9);
                let hs3159 = rt.token(&t3114);
                k3158.hash(hs3159);
                k3158.path(&p3112);
                k3158.path(a1);
                let s3117 = match rt.look(&k3158) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3120 = zp::Acc::new();
                      for (h3118, t3119) in zp::groups(&t3114) {
                        rt.tick();
                        let mut k3156 = rt.key(0x98a2e692ad519f31);
                        let hs3157 = rt.token(&t3119);
                        k3156.hash(hs3157);
                        k3156.path(&p3112);
                        k3156.path(a1);
                        let s3122 = match rt.look(&k3156) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3125 = zp::Acc::new();
                              for (h3123, t3124) in zp::groups(&t3119) {
                                rt.tick();
                                let mut k3154 = rt.key(0x1110f5bbaf049a37);
                                let hs3155 = rt.token(&t3124);
                                k3154.hash(hs3155);
                                k3154.path(&p3112);
                                k3154.path(a1);
                                let s3127 = match rt.look(&k3154) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3130 = zp::Acc::new();
                                      for (h3128, t3129) in zp::groups(&t3124) {
                                        rt.tick();
                                        let mut k3152 = rt.key(0xeaf92f9faf9819fb);
                                        let hs3153 = rt.token(&t3129);
                                        k3152.hash(hs3153);
                                        k3152.path(&p3112);
                                        k3152.path(a1);
                                        let s3132 = match rt.look(&k3152) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3135 = zp::Acc::new();
                                              for (h3133, t3134) in zp::groups(&t3129) {
                                                rt.tick();
                                                let mut k3150 = rt.key(0x25bf02a3259b58dc);
                                                let hs3151 = rt.token(&t3134);
                                                k3150.hash(hs3151);
                                                k3150.path(&p3112);
                                                k3150.path(a1);
                                                let s3137 = match rt.look(&k3150) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3140 = zp::Acc::new();
                                                for (h3138, t3139) in zp::groups(&t3134) {
                                                rt.tick();
                                                let mut k3148 = rt.key(0x509a90c754edcec3);
                                                let hs3149 = rt.token(&t3139);
                                                k3148.hash(hs3149);
                                                k3148.path(&p3112);
                                                k3148.path(a1);
                                                let s3142 = match rt.look(&k3148) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3145 = zp::Acc::new();
                                                for (h3143, t3144) in zp::groups(&t3139) {
                                                rt.tick();
                                                let s3147 = r44(rt, i, &p3112, a1, &t3144);
                                                acc3145.add(s3147);
                                                }
                                                acc3145.done()
                                                    };
                                                    rt.keep(k3148, &v);
                                                    v
                                                  }
                                                };
                                                acc3140.add(s3142);
                                                }
                                                acc3140.done()
                                                    };
                                                    rt.keep(k3150, &v);
                                                    v
                                                  }
                                                };
                                                acc3135.add(s3137);
                                              }
                                              acc3135.done()
                                            };
                                            rt.keep(k3152, &v);
                                            v
                                          }
                                        };
                                        acc3130.add(s3132);
                                      }
                                      acc3130.done()
                                    };
                                    rt.keep(k3154, &v);
                                    v
                                  }
                                };
                                acc3125.add(s3127);
                              }
                              acc3125.done()
                            };
                            rt.keep(k3156, &v);
                            v
                          }
                        };
                        acc3120.add(s3122);
                      }
                      acc3120.done()
                    };
                    rt.keep(k3158, &v);
                    v
                  }
                };
                acc3115.add(s3117);
              }
              acc3115.done()
            };
            rt.keep(k3160, &v);
            v
          }
        };
        acc3109.add(s3111);
      }
      acc3109.done()
    };
    let s3163 = zp::raf(b0, &i.l[1]);
    let s3162 = {
      let mut acc3166 = zp::Acc::new();
      for (h3164, t3165) in zp::groups(&s3163) {
        rt.tick();
        let hp3169 = [h3164];
        let mut k3232 = rt.key(0xbc35c4afc97d2e7d);
        let hs3233 = rt.token(&t3165);
        k3232.hash(hs3233);
        k3232.path(&hp3169);
        k3232.path(a0);
        k3232.path(a1);
        let s3168 = match rt.look(&k3232) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3172 = zp::Acc::new();
              for (h3170, t3171) in zp::groups(&t3165) {
                rt.tick();
                let hp3175 = [h3170];
                let p3176 = zp::cat_path(&hp3169, &hp3175);
                let mut k3230 = rt.key(0x988b406ddbcbe616);
                let hs3231 = rt.token(&t3171);
                k3230.hash(hs3231);
                k3230.path(&p3176);
                k3230.path(a0);
                k3230.path(a1);
                let s3174 = match rt.look(&k3230) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3179 = zp::Acc::new();
                      for (h3177, t3178) in zp::groups(&t3171) {
                        rt.tick();
                        let hp3182 = [h3177];
                        let p3183 = zp::cat_path(&p3176, &hp3182);
                        let mut k3228 = rt.key(0xedd9a734ccdc6d11);
                        let hs3229 = rt.token(&t3178);
                        k3228.hash(hs3229);
                        k3228.path(&p3183);
                        k3228.path(a0);
                        k3228.path(a1);
                        let s3181 = match rt.look(&k3228) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3186 = zp::Acc::new();
                              for (h3184, t3185) in zp::groups(&t3178) {
                                rt.tick();
                                let hp3189 = [h3184];
                                let p3190 = zp::cat_path(&p3183, &hp3189);
                                let mut k3226 = rt.key(0x3f6a2d6e2d0d8480);
                                let hs3227 = rt.token(&t3185);
                                k3226.hash(hs3227);
                                k3226.path(&p3190);
                                k3226.path(a0);
                                k3226.path(a1);
                                let s3188 = match rt.look(&k3226) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3193 = zp::Acc::new();
                                      for (h3191, t3192) in zp::groups(&t3185) {
                                        rt.tick();
                                        let hp3196 = [h3191];
                                        let p3197 = zp::cat_path(&p3190, &hp3196);
                                        let mut k3224 = rt.key(0x6d2e9e00429acc87);
                                        let hs3225 = rt.token(&t3192);
                                        k3224.hash(hs3225);
                                        k3224.path(&p3197);
                                        k3224.path(a0);
                                        k3224.path(a1);
                                        let s3195 = match rt.look(&k3224) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3200 = zp::Acc::new();
                                              for (h3198, t3199) in zp::groups(&t3192) {
                                                rt.tick();
                                                let hp3203 = [h3198];
                                                let p3204 = zp::cat_path(&p3197, &hp3203);
                                                let mut k3222 = rt.key(0xb01ed90f8b0b40e4);
                                                let hs3223 = rt.token(&t3199);
                                                k3222.hash(hs3223);
                                                k3222.path(&p3204);
                                                k3222.path(a0);
                                                k3222.path(a1);
                                                let s3202 = match rt.look(&k3222) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3207 = zp::Acc::new();
                                                for (h3205, t3206) in zp::groups(&t3199) {
                                                rt.tick();
                                                let hp3210 = [h3205];
                                                let p3211 = zp::cat_path(&p3204, &hp3210);
                                                let mut k3220 = rt.key(0x63cece8bbdabc5e5);
                                                let hs3221 = rt.token(&t3206);
                                                k3220.hash(hs3221);
                                                k3220.path(&p3211);
                                                k3220.path(a0);
                                                k3220.path(a1);
                                                let s3209 = match rt.look(&k3220) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3214 = zp::Acc::new();
                                                for (h3212, t3213) in zp::groups(&t3206) {
                                                rt.tick();
                                                let hp3216 = [h3212];
                                                let p3217 = zp::cat_path(&p3211, &hp3216);
                                                let p3218 = zp::cat_path(a0, &p3217);
                                                let s3219 = r39(rt, i, &p3218, a1, &t3213);
                                                acc3214.add(s3219);
                                                }
                                                acc3214.done()
                                                    };
                                                    rt.keep(k3220, &v);
                                                    v
                                                  }
                                                };
                                                acc3207.add(s3209);
                                                }
                                                acc3207.done()
                                                    };
                                                    rt.keep(k3222, &v);
                                                    v
                                                  }
                                                };
                                                acc3200.add(s3202);
                                              }
                                              acc3200.done()
                                            };
                                            rt.keep(k3224, &v);
                                            v
                                          }
                                        };
                                        acc3193.add(s3195);
                                      }
                                      acc3193.done()
                                    };
                                    rt.keep(k3226, &v);
                                    v
                                  }
                                };
                                acc3186.add(s3188);
                              }
                              acc3186.done()
                            };
                            rt.keep(k3228, &v);
                            v
                          }
                        };
                        acc3179.add(s3181);
                      }
                      acc3179.done()
                    };
                    rt.keep(k3230, &v);
                    v
                  }
                };
                acc3172.add(s3174);
              }
              acc3172.done()
            };
            rt.keep(k3232, &v);
            v
          }
        };
        acc3166.add(s3168);
      }
      acc3166.done()
    };
    let s3234 = zp::union(&s3105, &s3162);
    let res3104 = s3234;
    rt.leave();
    rt.keep(k3103, &res3104);
    res3104
}

fn r40(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3235 = rt.key(40);
    k3235.path(a0);
    k3235.path(a1);
    k3235.path(a2);
    k3235.space(rt, b0);
    if let Some(v) = rt.look(&k3235) {
        return v;
    }
    rt.enter();
    let s3237 = zp::single(a1);
    let s3238 = zp::wrap(&s3237, &i.k[10]);
    let s3239 = zp::single(a2);
    let s3240 = zp::wrap(&s3239, &i.k[11]);
    let s3241 = zp::single(a0);
    let s3242 = zp::wrap(&s3241, &i.k[12]);
    let s3243 = zp::union_all(&[&i.l[10], &s3238, &s3240, &s3242]);
    let res3236 = s3243;
    rt.leave();
    rt.keep(k3235, &res3236);
    res3236
}

fn r41(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3244 = rt.key(41);
    k3244.path(a0);
    k3244.path(a1);
    k3244.path(a2);
    k3244.space(rt, b0);
    if let Some(v) = rt.look(&k3244) {
        return v;
    }
    rt.enter();
    let s3246 = zp::single(a1);
    let s3247 = zp::wrap(&s3246, &i.k[13]);
    let s3248 = zp::single(a2);
    let s3249 = zp::wrap(&s3248, &i.k[11]);
    let s3250 = zp::single(a0);
    let s3251 = zp::wrap(&s3250, &i.k[12]);
    let s3252 = zp::union_all(&[&i.l[11], &s3247, &s3249, &s3251]);
    let res3245 = s3252;
    rt.leave();
    rt.keep(k3244, &res3245);
    res3245
}

fn r42(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3253 = rt.key(42);
    k3253.path(a0);
    k3253.path(a1);
    k3253.path(a2);
    k3253.space(rt, b0);
    if let Some(v) = rt.look(&k3253) {
        return v;
    }
    rt.enter();
    let s3255 = zp::single(a1);
    let s3256 = zp::wrap(&s3255, &i.k[13]);
    let s3257 = zp::single(a2);
    let s3258 = zp::wrap(&s3257, &i.k[10]);
    let s3259 = zp::single(a0);
    let s3260 = zp::wrap(&s3259, &i.k[12]);
    let s3261 = zp::union_all(&[&i.l[12], &s3256, &s3258, &s3260]);
    let res3254 = s3261;
    rt.leave();
    rt.keep(k3253, &res3254);
    res3254
}

fn r43(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3262 = rt.key(43);
    k3262.path(a0);
    k3262.path(a1);
    k3262.path(a2);
    k3262.space(rt, b0);
    if let Some(v) = rt.look(&k3262) {
        return v;
    }
    rt.enter();
    let s3264 = zp::single(a2);
    let s3265 = zp::wrap(&s3264, &i.k[13]);
    let s3266 = zp::single(a1);
    let s3267 = zp::wrap(&s3266, &i.k[10]);
    let s3268 = zp::single(a0);
    let s3269 = zp::wrap(&s3268, &i.k[11]);
    let s3270 = zp::union_all(&[&i.l[13], &s3265, &s3267, &s3269]);
    let res3263 = s3270;
    rt.leave();
    rt.keep(k3262, &res3263);
    res3263
}

fn r44(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3271 = rt.key(44);
    k3271.path(a0);
    k3271.path(a1);
    k3271.space(rt, b0);
    if let Some(v) = rt.look(&k3271) {
        return v;
    }
    rt.enter();
    let s3273 = r45(rt, i, &i.k[0], b0);
    let s3274 = zp::raf(&i.l[14], &s3273);
    let s3275 = zp::union(&s3274, b0);
    let p3276 = zp::cat_path(a1, a0);
    let s3277 = zp::wrap(&s3275, &p3276);
    let res3272 = s3277;
    rt.leave();
    rt.keep(k3271, &res3272);
    res3272
}

fn r45(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k3278 = rt.key(45);
    k3278.path(a0);
    k3278.space(rt, b0);
    if let Some(v) = rt.look(&k3278) {
        return v;
    }
    rt.enter();
    let s3281 = zp::res(b0, &i.l[1]);
    let p3287 = zp::cat_path(a0, &i.k[1]);
    let s3280 = {
      let mut acc3284 = zp::Acc::new();
      for (h3282, t3283) in zp::groups(&s3281) {
        rt.tick();
        let mut k3335 = rt.key(0x75198494cc7a7dd5);
        let hs3336 = rt.token(&t3283);
        k3335.hash(hs3336);
        k3335.path(&p3287);
        let s3286 = match rt.look(&k3335) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3290 = zp::Acc::new();
              for (h3288, t3289) in zp::groups(&t3283) {
                rt.tick();
                let mut k3333 = rt.key(0x0df74319f0e6bbba);
                let hs3334 = rt.token(&t3289);
                k3333.hash(hs3334);
                k3333.path(&p3287);
                let s3292 = match rt.look(&k3333) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3295 = zp::Acc::new();
                      for (h3293, t3294) in zp::groups(&t3289) {
                        rt.tick();
                        let mut k3331 = rt.key(0xed3b30688eb36755);
                        let hs3332 = rt.token(&t3294);
                        k3331.hash(hs3332);
                        k3331.path(&p3287);
                        let s3297 = match rt.look(&k3331) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3300 = zp::Acc::new();
                              for (h3298, t3299) in zp::groups(&t3294) {
                                rt.tick();
                                let mut k3329 = rt.key(0xceba8b2664630e06);
                                let hs3330 = rt.token(&t3299);
                                k3329.hash(hs3330);
                                k3329.path(&p3287);
                                let s3302 = match rt.look(&k3329) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3305 = zp::Acc::new();
                                      for (h3303, t3304) in zp::groups(&t3299) {
                                        rt.tick();
                                        let mut k3327 = rt.key(0xa13f847c2bd369ad);
                                        let hs3328 = rt.token(&t3304);
                                        k3327.hash(hs3328);
                                        k3327.path(&p3287);
                                        let s3307 = match rt.look(&k3327) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3310 = zp::Acc::new();
                                              for (h3308, t3309) in zp::groups(&t3304) {
                                                rt.tick();
                                                let mut k3325 = rt.key(0x699896d4f70b2fb1);
                                                let hs3326 = rt.token(&t3309);
                                                k3325.hash(hs3326);
                                                k3325.path(&p3287);
                                                let s3312 = match rt.look(&k3325) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3315 = zp::Acc::new();
                                                for (h3313, t3314) in zp::groups(&t3309) {
                                                rt.tick();
                                                let mut k3323 = rt.key(0x9a432ffe23c3c833);
                                                let hs3324 = rt.token(&t3314);
                                                k3323.hash(hs3324);
                                                k3323.path(&p3287);
                                                let s3317 = match rt.look(&k3323) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3320 = zp::Acc::new();
                                                for (h3318, t3319) in zp::groups(&t3314) {
                                                rt.tick();
                                                let s3322 = r46(rt, i, &p3287, &t3319);
                                                acc3320.add(s3322);
                                                }
                                                acc3320.done()
                                                    };
                                                    rt.keep(k3323, &v);
                                                    v
                                                  }
                                                };
                                                acc3315.add(s3317);
                                                }
                                                acc3315.done()
                                                    };
                                                    rt.keep(k3325, &v);
                                                    v
                                                  }
                                                };
                                                acc3310.add(s3312);
                                              }
                                              acc3310.done()
                                            };
                                            rt.keep(k3327, &v);
                                            v
                                          }
                                        };
                                        acc3305.add(s3307);
                                      }
                                      acc3305.done()
                                    };
                                    rt.keep(k3329, &v);
                                    v
                                  }
                                };
                                acc3300.add(s3302);
                              }
                              acc3300.done()
                            };
                            rt.keep(k3331, &v);
                            v
                          }
                        };
                        acc3295.add(s3297);
                      }
                      acc3295.done()
                    };
                    rt.keep(k3333, &v);
                    v
                  }
                };
                acc3290.add(s3292);
              }
              acc3290.done()
            };
            rt.keep(k3335, &v);
            v
          }
        };
        acc3284.add(s3286);
      }
      acc3284.done()
    };
    let s3338 = zp::raf(b0, &i.l[1]);
    let s3337 = {
      let mut acc3341 = zp::Acc::new();
      for (h3339, t3340) in zp::groups(&s3338) {
        rt.tick();
        let hp3344 = [h3339];
        let mut k3407 = rt.key(0x506a6258d931c468);
        let hs3408 = rt.token(&t3340);
        k3407.hash(hs3408);
        k3407.path(&hp3344);
        k3407.path(a0);
        let s3343 = match rt.look(&k3407) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc3347 = zp::Acc::new();
              for (h3345, t3346) in zp::groups(&t3340) {
                rt.tick();
                let hp3350 = [h3345];
                let p3351 = zp::cat_path(&hp3344, &hp3350);
                let mut k3405 = rt.key(0x144a4585649282b4);
                let hs3406 = rt.token(&t3346);
                k3405.hash(hs3406);
                k3405.path(&p3351);
                k3405.path(a0);
                let s3349 = match rt.look(&k3405) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc3354 = zp::Acc::new();
                      for (h3352, t3353) in zp::groups(&t3346) {
                        rt.tick();
                        let hp3357 = [h3352];
                        let p3358 = zp::cat_path(&p3351, &hp3357);
                        let mut k3403 = rt.key(0xf308206da11abcd8);
                        let hs3404 = rt.token(&t3353);
                        k3403.hash(hs3404);
                        k3403.path(&p3358);
                        k3403.path(a0);
                        let s3356 = match rt.look(&k3403) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc3361 = zp::Acc::new();
                              for (h3359, t3360) in zp::groups(&t3353) {
                                rt.tick();
                                let hp3364 = [h3359];
                                let p3365 = zp::cat_path(&p3358, &hp3364);
                                let mut k3401 = rt.key(0x9895d5b49ce4c102);
                                let hs3402 = rt.token(&t3360);
                                k3401.hash(hs3402);
                                k3401.path(&p3365);
                                k3401.path(a0);
                                let s3363 = match rt.look(&k3401) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc3368 = zp::Acc::new();
                                      for (h3366, t3367) in zp::groups(&t3360) {
                                        rt.tick();
                                        let hp3371 = [h3366];
                                        let p3372 = zp::cat_path(&p3365, &hp3371);
                                        let mut k3399 = rt.key(0xe5445cb54394dffa);
                                        let hs3400 = rt.token(&t3367);
                                        k3399.hash(hs3400);
                                        k3399.path(&p3372);
                                        k3399.path(a0);
                                        let s3370 = match rt.look(&k3399) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc3375 = zp::Acc::new();
                                              for (h3373, t3374) in zp::groups(&t3367) {
                                                rt.tick();
                                                let hp3378 = [h3373];
                                                let p3379 = zp::cat_path(&p3372, &hp3378);
                                                let mut k3397 = rt.key(0x8d1039e9ac779210);
                                                let hs3398 = rt.token(&t3374);
                                                k3397.hash(hs3398);
                                                k3397.path(&p3379);
                                                k3397.path(a0);
                                                let s3377 = match rt.look(&k3397) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3382 = zp::Acc::new();
                                                for (h3380, t3381) in zp::groups(&t3374) {
                                                rt.tick();
                                                let hp3385 = [h3380];
                                                let p3386 = zp::cat_path(&p3379, &hp3385);
                                                let mut k3395 = rt.key(0x70305e44463b3f1c);
                                                let hs3396 = rt.token(&t3381);
                                                k3395.hash(hs3396);
                                                k3395.path(&p3386);
                                                k3395.path(a0);
                                                let s3384 = match rt.look(&k3395) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc3389 = zp::Acc::new();
                                                for (h3387, t3388) in zp::groups(&t3381) {
                                                rt.tick();
                                                let hp3391 = [h3387];
                                                let p3392 = zp::cat_path(&p3386, &hp3391);
                                                let p3393 = zp::cat_path(a0, &p3392);
                                                let s3394 = r45(rt, i, &p3393, &t3388);
                                                acc3389.add(s3394);
                                                }
                                                acc3389.done()
                                                    };
                                                    rt.keep(k3395, &v);
                                                    v
                                                  }
                                                };
                                                acc3382.add(s3384);
                                                }
                                                acc3382.done()
                                                    };
                                                    rt.keep(k3397, &v);
                                                    v
                                                  }
                                                };
                                                acc3375.add(s3377);
                                              }
                                              acc3375.done()
                                            };
                                            rt.keep(k3399, &v);
                                            v
                                          }
                                        };
                                        acc3368.add(s3370);
                                      }
                                      acc3368.done()
                                    };
                                    rt.keep(k3401, &v);
                                    v
                                  }
                                };
                                acc3361.add(s3363);
                              }
                              acc3361.done()
                            };
                            rt.keep(k3403, &v);
                            v
                          }
                        };
                        acc3354.add(s3356);
                      }
                      acc3354.done()
                    };
                    rt.keep(k3405, &v);
                    v
                  }
                };
                acc3347.add(s3349);
              }
              acc3347.done()
            };
            rt.keep(k3407, &v);
            v
          }
        };
        acc3341.add(s3343);
      }
      acc3341.done()
    };
    let s3409 = zp::union(&s3280, &s3337);
    let res3279 = s3409;
    rt.leave();
    rt.keep(k3278, &res3279);
    res3279
}

fn r46(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s3412 = zp::single(a0);
    let res3411 = s3412;
    res3411
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = {
      let mut cur2 = i.l[0].clone();
      loop {
        rt.tick();
        let step3 = {
          let s4 = r0(rt, i, &i.k[0], &cur2);
          let s5 = zp::union(&cur2, &s4);
          s5
        };
        if !zp::grow(&mut cur2, step3) {
          break;
        }
      }
      cur2
    };
    s1
}
// inputs: K 14, L 15, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "7b9a5af40a1d4f4bfd89", run: p0::run, consts: 14, lits: 15, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
