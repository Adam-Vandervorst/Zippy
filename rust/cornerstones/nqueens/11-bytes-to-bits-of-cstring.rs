// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 118e4ffad135e2d8bed4
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.0.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.0.0.0.0.0.0"
//   K[3] = "0.0.1.1.0.0.0.1.0.0.0.0.0.0.0.0"
//   K[4] = "0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0"
//   K[5] = "0.0.1.1.0.0.1.1.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 16 paths
//   L[3] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k7 = rt.key(1);
    k7.path(a0);
    k7.space(rt, b0);
    if let Some(v) = rt.look(&k7) {
        return v;
    }
    rt.enter();
    let s10 = zp::res(b0, &i.l[1]);
    let p16 = zp::cat_path(a0, &i.k[2]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let mut k64 = rt.key(0x37c0bd7ce8e72280);
        let hs65 = rt.token(&t12);
        k64.hash(hs65);
        k64.path(&p16);
        let s15 = match rt.look(&k64) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc19 = zp::Acc::new();
              for (h17, t18) in zp::groups(&t12) {
                rt.tick();
                let mut k62 = rt.key(0x9bfd5cb2c13a1ecd);
                let hs63 = rt.token(&t18);
                k62.hash(hs63);
                k62.path(&p16);
                let s21 = match rt.look(&k62) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc24 = zp::Acc::new();
                      for (h22, t23) in zp::groups(&t18) {
                        rt.tick();
                        let mut k60 = rt.key(0x5abcee470a726190);
                        let hs61 = rt.token(&t23);
                        k60.hash(hs61);
                        k60.path(&p16);
                        let s26 = match rt.look(&k60) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc29 = zp::Acc::new();
                              for (h27, t28) in zp::groups(&t23) {
                                rt.tick();
                                let mut k58 = rt.key(0x61cdc4f926af5229);
                                let hs59 = rt.token(&t28);
                                k58.hash(hs59);
                                k58.path(&p16);
                                let s31 = match rt.look(&k58) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc34 = zp::Acc::new();
                                      for (h32, t33) in zp::groups(&t28) {
                                        rt.tick();
                                        let mut k56 = rt.key(0x7816037e5e97b478);
                                        let hs57 = rt.token(&t33);
                                        k56.hash(hs57);
                                        k56.path(&p16);
                                        let s36 = match rt.look(&k56) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc39 = zp::Acc::new();
                                              for (h37, t38) in zp::groups(&t33) {
                                                rt.tick();
                                                let mut k54 = rt.key(0x6e627ea9285a88dd);
                                                let hs55 = rt.token(&t38);
                                                k54.hash(hs55);
                                                k54.path(&p16);
                                                let s41 = match rt.look(&k54) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc44 = zp::Acc::new();
                                                for (h42, t43) in zp::groups(&t38) {
                                                rt.tick();
                                                let mut k52 = rt.key(0x82dbeb36cbe6cc38);
                                                let hs53 = rt.token(&t43);
                                                k52.hash(hs53);
                                                k52.path(&p16);
                                                let s46 = match rt.look(&k52) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc49 = zp::Acc::new();
                                                for (h47, t48) in zp::groups(&t43) {
                                                rt.tick();
                                                let s51 = r4(rt, i, &p16, &t48);
                                                acc49.add(s51);
                                                }
                                                acc49.done()
                                                    };
                                                    rt.keep(k52, &v);
                                                    v
                                                  }
                                                };
                                                acc44.add(s46);
                                                }
                                                acc44.done()
                                                    };
                                                    rt.keep(k54, &v);
                                                    v
                                                  }
                                                };
                                                acc39.add(s41);
                                              }
                                              acc39.done()
                                            };
                                            rt.keep(k56, &v);
                                            v
                                          }
                                        };
                                        acc34.add(s36);
                                      }
                                      acc34.done()
                                    };
                                    rt.keep(k58, &v);
                                    v
                                  }
                                };
                                acc29.add(s31);
                              }
                              acc29.done()
                            };
                            rt.keep(k60, &v);
                            v
                          }
                        };
                        acc24.add(s26);
                      }
                      acc24.done()
                    };
                    rt.keep(k62, &v);
                    v
                  }
                };
                acc19.add(s21);
              }
              acc19.done()
            };
            rt.keep(k64, &v);
            v
          }
        };
        acc13.add(s15);
      }
      acc13.done()
    };
    let s67 = zp::raf(b0, &i.l[1]);
    let s66 = {
      let mut acc70 = zp::Acc::new();
      for (h68, t69) in zp::groups(&s67) {
        rt.tick();
        let hp73 = [h68];
        let mut k136 = rt.key(0x89f9fd779adc656e);
        let hs137 = rt.token(&t69);
        k136.hash(hs137);
        k136.path(&hp73);
        k136.path(a0);
        let s72 = match rt.look(&k136) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc76 = zp::Acc::new();
              for (h74, t75) in zp::groups(&t69) {
                rt.tick();
                let hp79 = [h74];
                let p80 = zp::cat_path(&hp73, &hp79);
                let mut k134 = rt.key(0xac8e591812f485dd);
                let hs135 = rt.token(&t75);
                k134.hash(hs135);
                k134.path(&p80);
                k134.path(a0);
                let s78 = match rt.look(&k134) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc83 = zp::Acc::new();
                      for (h81, t82) in zp::groups(&t75) {
                        rt.tick();
                        let hp86 = [h81];
                        let p87 = zp::cat_path(&p80, &hp86);
                        let mut k132 = rt.key(0x28d8e1a6e3207a7a);
                        let hs133 = rt.token(&t82);
                        k132.hash(hs133);
                        k132.path(&p87);
                        k132.path(a0);
                        let s85 = match rt.look(&k132) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc90 = zp::Acc::new();
                              for (h88, t89) in zp::groups(&t82) {
                                rt.tick();
                                let hp93 = [h88];
                                let p94 = zp::cat_path(&p87, &hp93);
                                let mut k130 = rt.key(0xd20237936b47753f);
                                let hs131 = rt.token(&t89);
                                k130.hash(hs131);
                                k130.path(&p94);
                                k130.path(a0);
                                let s92 = match rt.look(&k130) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc97 = zp::Acc::new();
                                      for (h95, t96) in zp::groups(&t89) {
                                        rt.tick();
                                        let hp100 = [h95];
                                        let p101 = zp::cat_path(&p94, &hp100);
                                        let mut k128 = rt.key(0x30f6d7a8bb838585);
                                        let hs129 = rt.token(&t96);
                                        k128.hash(hs129);
                                        k128.path(&p101);
                                        k128.path(a0);
                                        let s99 = match rt.look(&k128) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc104 = zp::Acc::new();
                                              for (h102, t103) in zp::groups(&t96) {
                                                rt.tick();
                                                let hp107 = [h102];
                                                let p108 = zp::cat_path(&p101, &hp107);
                                                let mut k126 = rt.key(0x6bd1530e8fadc82f);
                                                let hs127 = rt.token(&t103);
                                                k126.hash(hs127);
                                                k126.path(&p108);
                                                k126.path(a0);
                                                let s106 = match rt.look(&k126) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc111 = zp::Acc::new();
                                                for (h109, t110) in zp::groups(&t103) {
                                                rt.tick();
                                                let hp114 = [h109];
                                                let p115 = zp::cat_path(&p108, &hp114);
                                                let mut k124 = rt.key(0x46b92ee7f20d9cb7);
                                                let hs125 = rt.token(&t110);
                                                k124.hash(hs125);
                                                k124.path(&p115);
                                                k124.path(a0);
                                                let s113 = match rt.look(&k124) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc118 = zp::Acc::new();
                                                for (h116, t117) in zp::groups(&t110) {
                                                rt.tick();
                                                let hp120 = [h116];
                                                let p121 = zp::cat_path(&p115, &hp120);
                                                let p122 = zp::cat_path(a0, &p121);
                                                let s123 = r0(rt, i, &p122, &t117);
                                                acc118.add(s123);
                                                }
                                                acc118.done()
                                                    };
                                                    rt.keep(k124, &v);
                                                    v
                                                  }
                                                };
                                                acc111.add(s113);
                                                }
                                                acc111.done()
                                                    };
                                                    rt.keep(k126, &v);
                                                    v
                                                  }
                                                };
                                                acc104.add(s106);
                                              }
                                              acc104.done()
                                            };
                                            rt.keep(k128, &v);
                                            v
                                          }
                                        };
                                        acc97.add(s99);
                                      }
                                      acc97.done()
                                    };
                                    rt.keep(k130, &v);
                                    v
                                  }
                                };
                                acc90.add(s92);
                              }
                              acc90.done()
                            };
                            rt.keep(k132, &v);
                            v
                          }
                        };
                        acc83.add(s85);
                      }
                      acc83.done()
                    };
                    rt.keep(k134, &v);
                    v
                  }
                };
                acc76.add(s78);
              }
              acc76.done()
            };
            rt.keep(k136, &v);
            v
          }
        };
        acc70.add(s72);
      }
      acc70.done()
    };
    let s138 = zp::union(&s9, &s66);
    let res8 = s138;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k139 = rt.key(2);
    k139.path(a0);
    k139.space(rt, b0);
    if let Some(v) = rt.look(&k139) {
        return v;
    }
    rt.enter();
    let s142 = zp::res(b0, &i.l[1]);
    let p148 = zp::cat_path(a0, &i.k[2]);
    let s141 = {
      let mut acc145 = zp::Acc::new();
      for (h143, t144) in zp::groups(&s142) {
        rt.tick();
        let mut k196 = rt.key(0xa7c3b1ac4a466dbf);
        let hs197 = rt.token(&t144);
        k196.hash(hs197);
        k196.path(&p148);
        let s147 = match rt.look(&k196) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc151 = zp::Acc::new();
              for (h149, t150) in zp::groups(&t144) {
                rt.tick();
                let mut k194 = rt.key(0xc246825ff2508fed);
                let hs195 = rt.token(&t150);
                k194.hash(hs195);
                k194.path(&p148);
                let s153 = match rt.look(&k194) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc156 = zp::Acc::new();
                      for (h154, t155) in zp::groups(&t150) {
                        rt.tick();
                        let mut k192 = rt.key(0x69813b29a1fc1909);
                        let hs193 = rt.token(&t155);
                        k192.hash(hs193);
                        k192.path(&p148);
                        let s158 = match rt.look(&k192) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc161 = zp::Acc::new();
                              for (h159, t160) in zp::groups(&t155) {
                                rt.tick();
                                let mut k190 = rt.key(0xc640107f331530b3);
                                let hs191 = rt.token(&t160);
                                k190.hash(hs191);
                                k190.path(&p148);
                                let s163 = match rt.look(&k190) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc166 = zp::Acc::new();
                                      for (h164, t165) in zp::groups(&t160) {
                                        rt.tick();
                                        let mut k188 = rt.key(0x1fafa06a2639390b);
                                        let hs189 = rt.token(&t165);
                                        k188.hash(hs189);
                                        k188.path(&p148);
                                        let s168 = match rt.look(&k188) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc171 = zp::Acc::new();
                                              for (h169, t170) in zp::groups(&t165) {
                                                rt.tick();
                                                let mut k186 = rt.key(0x3f74fbd01a19beb1);
                                                let hs187 = rt.token(&t170);
                                                k186.hash(hs187);
                                                k186.path(&p148);
                                                let s173 = match rt.look(&k186) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc176 = zp::Acc::new();
                                                for (h174, t175) in zp::groups(&t170) {
                                                rt.tick();
                                                let mut k184 = rt.key(0xac08b07980ddc8c5);
                                                let hs185 = rt.token(&t175);
                                                k184.hash(hs185);
                                                k184.path(&p148);
                                                let s178 = match rt.look(&k184) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc181 = zp::Acc::new();
                                                for (h179, t180) in zp::groups(&t175) {
                                                rt.tick();
                                                let s183 = r5(rt, i, &p148, &t180);
                                                acc181.add(s183);
                                                }
                                                acc181.done()
                                                    };
                                                    rt.keep(k184, &v);
                                                    v
                                                  }
                                                };
                                                acc176.add(s178);
                                                }
                                                acc176.done()
                                                    };
                                                    rt.keep(k186, &v);
                                                    v
                                                  }
                                                };
                                                acc171.add(s173);
                                              }
                                              acc171.done()
                                            };
                                            rt.keep(k188, &v);
                                            v
                                          }
                                        };
                                        acc166.add(s168);
                                      }
                                      acc166.done()
                                    };
                                    rt.keep(k190, &v);
                                    v
                                  }
                                };
                                acc161.add(s163);
                              }
                              acc161.done()
                            };
                            rt.keep(k192, &v);
                            v
                          }
                        };
                        acc156.add(s158);
                      }
                      acc156.done()
                    };
                    rt.keep(k194, &v);
                    v
                  }
                };
                acc151.add(s153);
              }
              acc151.done()
            };
            rt.keep(k196, &v);
            v
          }
        };
        acc145.add(s147);
      }
      acc145.done()
    };
    let s199 = zp::raf(b0, &i.l[1]);
    let s198 = {
      let mut acc202 = zp::Acc::new();
      for (h200, t201) in zp::groups(&s199) {
        rt.tick();
        let hp205 = [h200];
        let mut k268 = rt.key(0x045498ef5976d79f);
        let hs269 = rt.token(&t201);
        k268.hash(hs269);
        k268.path(&hp205);
        k268.path(a0);
        let s204 = match rt.look(&k268) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc208 = zp::Acc::new();
              for (h206, t207) in zp::groups(&t201) {
                rt.tick();
                let hp211 = [h206];
                let p212 = zp::cat_path(&hp205, &hp211);
                let mut k266 = rt.key(0x483456767c9f46fd);
                let hs267 = rt.token(&t207);
                k266.hash(hs267);
                k266.path(&p212);
                k266.path(a0);
                let s210 = match rt.look(&k266) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc215 = zp::Acc::new();
                      for (h213, t214) in zp::groups(&t207) {
                        rt.tick();
                        let hp218 = [h213];
                        let p219 = zp::cat_path(&p212, &hp218);
                        let mut k264 = rt.key(0x28ed79baa15090dc);
                        let hs265 = rt.token(&t214);
                        k264.hash(hs265);
                        k264.path(&p219);
                        k264.path(a0);
                        let s217 = match rt.look(&k264) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc222 = zp::Acc::new();
                              for (h220, t221) in zp::groups(&t214) {
                                rt.tick();
                                let hp225 = [h220];
                                let p226 = zp::cat_path(&p219, &hp225);
                                let mut k262 = rt.key(0x2a2ae27a74d590c7);
                                let hs263 = rt.token(&t221);
                                k262.hash(hs263);
                                k262.path(&p226);
                                k262.path(a0);
                                let s224 = match rt.look(&k262) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc229 = zp::Acc::new();
                                      for (h227, t228) in zp::groups(&t221) {
                                        rt.tick();
                                        let hp232 = [h227];
                                        let p233 = zp::cat_path(&p226, &hp232);
                                        let mut k260 = rt.key(0x3253c3936eefebb2);
                                        let hs261 = rt.token(&t228);
                                        k260.hash(hs261);
                                        k260.path(&p233);
                                        k260.path(a0);
                                        let s231 = match rt.look(&k260) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc236 = zp::Acc::new();
                                              for (h234, t235) in zp::groups(&t228) {
                                                rt.tick();
                                                let hp239 = [h234];
                                                let p240 = zp::cat_path(&p233, &hp239);
                                                let mut k258 = rt.key(0x0fca83e77312e4b1);
                                                let hs259 = rt.token(&t235);
                                                k258.hash(hs259);
                                                k258.path(&p240);
                                                k258.path(a0);
                                                let s238 = match rt.look(&k258) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc243 = zp::Acc::new();
                                                for (h241, t242) in zp::groups(&t235) {
                                                rt.tick();
                                                let hp246 = [h241];
                                                let p247 = zp::cat_path(&p240, &hp246);
                                                let mut k256 = rt.key(0x2596275b9c207aa8);
                                                let hs257 = rt.token(&t242);
                                                k256.hash(hs257);
                                                k256.path(&p247);
                                                k256.path(a0);
                                                let s245 = match rt.look(&k256) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc250 = zp::Acc::new();
                                                for (h248, t249) in zp::groups(&t242) {
                                                rt.tick();
                                                let hp252 = [h248];
                                                let p253 = zp::cat_path(&p247, &hp252);
                                                let p254 = zp::cat_path(a0, &p253);
                                                let s255 = r1(rt, i, &p254, &t249);
                                                acc250.add(s255);
                                                }
                                                acc250.done()
                                                    };
                                                    rt.keep(k256, &v);
                                                    v
                                                  }
                                                };
                                                acc243.add(s245);
                                                }
                                                acc243.done()
                                                    };
                                                    rt.keep(k258, &v);
                                                    v
                                                  }
                                                };
                                                acc236.add(s238);
                                              }
                                              acc236.done()
                                            };
                                            rt.keep(k260, &v);
                                            v
                                          }
                                        };
                                        acc229.add(s231);
                                      }
                                      acc229.done()
                                    };
                                    rt.keep(k262, &v);
                                    v
                                  }
                                };
                                acc222.add(s224);
                              }
                              acc222.done()
                            };
                            rt.keep(k264, &v);
                            v
                          }
                        };
                        acc215.add(s217);
                      }
                      acc215.done()
                    };
                    rt.keep(k266, &v);
                    v
                  }
                };
                acc208.add(s210);
              }
              acc208.done()
            };
            rt.keep(k268, &v);
            v
          }
        };
        acc202.add(s204);
      }
      acc202.done()
    };
    let s270 = zp::union(&s141, &s198);
    let res140 = s270;
    rt.leave();
    rt.keep(k139, &res140);
    res140
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k271 = rt.key(3);
    k271.path(a0);
    k271.space(rt, b0);
    if let Some(v) = rt.look(&k271) {
        return v;
    }
    rt.enter();
    let s274 = zp::res(b0, &i.l[1]);
    let p280 = zp::cat_path(a0, &i.k[2]);
    let s273 = {
      let mut acc277 = zp::Acc::new();
      for (h275, t276) in zp::groups(&s274) {
        rt.tick();
        let mut k328 = rt.key(0x84e1167425867a8d);
        let hs329 = rt.token(&t276);
        k328.hash(hs329);
        k328.path(&p280);
        let s279 = match rt.look(&k328) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc283 = zp::Acc::new();
              for (h281, t282) in zp::groups(&t276) {
                rt.tick();
                let mut k326 = rt.key(0x09de1446f1e79224);
                let hs327 = rt.token(&t282);
                k326.hash(hs327);
                k326.path(&p280);
                let s285 = match rt.look(&k326) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc288 = zp::Acc::new();
                      for (h286, t287) in zp::groups(&t282) {
                        rt.tick();
                        let mut k324 = rt.key(0x1c41b801d821f0e1);
                        let hs325 = rt.token(&t287);
                        k324.hash(hs325);
                        k324.path(&p280);
                        let s290 = match rt.look(&k324) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc293 = zp::Acc::new();
                              for (h291, t292) in zp::groups(&t287) {
                                rt.tick();
                                let mut k322 = rt.key(0xf60cf6c45be0a0a4);
                                let hs323 = rt.token(&t292);
                                k322.hash(hs323);
                                k322.path(&p280);
                                let s295 = match rt.look(&k322) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc298 = zp::Acc::new();
                                      for (h296, t297) in zp::groups(&t292) {
                                        rt.tick();
                                        let mut k320 = rt.key(0xdd99d71c65c7b3cd);
                                        let hs321 = rt.token(&t297);
                                        k320.hash(hs321);
                                        k320.path(&p280);
                                        let s300 = match rt.look(&k320) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc303 = zp::Acc::new();
                                              for (h301, t302) in zp::groups(&t297) {
                                                rt.tick();
                                                let mut k318 = rt.key(0x74d80fd78911c53c);
                                                let hs319 = rt.token(&t302);
                                                k318.hash(hs319);
                                                k318.path(&p280);
                                                let s305 = match rt.look(&k318) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc308 = zp::Acc::new();
                                                for (h306, t307) in zp::groups(&t302) {
                                                rt.tick();
                                                let mut k316 = rt.key(0x31b8b6ec8b2f5851);
                                                let hs317 = rt.token(&t307);
                                                k316.hash(hs317);
                                                k316.path(&p280);
                                                let s310 = match rt.look(&k316) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc313 = zp::Acc::new();
                                                for (h311, t312) in zp::groups(&t307) {
                                                rt.tick();
                                                let s315 = r6(rt, i, &p280, &t312);
                                                acc313.add(s315);
                                                }
                                                acc313.done()
                                                    };
                                                    rt.keep(k316, &v);
                                                    v
                                                  }
                                                };
                                                acc308.add(s310);
                                                }
                                                acc308.done()
                                                    };
                                                    rt.keep(k318, &v);
                                                    v
                                                  }
                                                };
                                                acc303.add(s305);
                                              }
                                              acc303.done()
                                            };
                                            rt.keep(k320, &v);
                                            v
                                          }
                                        };
                                        acc298.add(s300);
                                      }
                                      acc298.done()
                                    };
                                    rt.keep(k322, &v);
                                    v
                                  }
                                };
                                acc293.add(s295);
                              }
                              acc293.done()
                            };
                            rt.keep(k324, &v);
                            v
                          }
                        };
                        acc288.add(s290);
                      }
                      acc288.done()
                    };
                    rt.keep(k326, &v);
                    v
                  }
                };
                acc283.add(s285);
              }
              acc283.done()
            };
            rt.keep(k328, &v);
            v
          }
        };
        acc277.add(s279);
      }
      acc277.done()
    };
    let s331 = zp::raf(b0, &i.l[1]);
    let s330 = {
      let mut acc334 = zp::Acc::new();
      for (h332, t333) in zp::groups(&s331) {
        rt.tick();
        let hp337 = [h332];
        let mut k400 = rt.key(0x5b428fb4a88fdf8f);
        let hs401 = rt.token(&t333);
        k400.hash(hs401);
        k400.path(&hp337);
        k400.path(a0);
        let s336 = match rt.look(&k400) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc340 = zp::Acc::new();
              for (h338, t339) in zp::groups(&t333) {
                rt.tick();
                let hp343 = [h338];
                let p344 = zp::cat_path(&hp337, &hp343);
                let mut k398 = rt.key(0x71866c5ea9fca980);
                let hs399 = rt.token(&t339);
                k398.hash(hs399);
                k398.path(&p344);
                k398.path(a0);
                let s342 = match rt.look(&k398) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc347 = zp::Acc::new();
                      for (h345, t346) in zp::groups(&t339) {
                        rt.tick();
                        let hp350 = [h345];
                        let p351 = zp::cat_path(&p344, &hp350);
                        let mut k396 = rt.key(0x264e59b275db8c03);
                        let hs397 = rt.token(&t346);
                        k396.hash(hs397);
                        k396.path(&p351);
                        k396.path(a0);
                        let s349 = match rt.look(&k396) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc354 = zp::Acc::new();
                              for (h352, t353) in zp::groups(&t346) {
                                rt.tick();
                                let hp357 = [h352];
                                let p358 = zp::cat_path(&p351, &hp357);
                                let mut k394 = rt.key(0x790c7b216207969a);
                                let hs395 = rt.token(&t353);
                                k394.hash(hs395);
                                k394.path(&p358);
                                k394.path(a0);
                                let s356 = match rt.look(&k394) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc361 = zp::Acc::new();
                                      for (h359, t360) in zp::groups(&t353) {
                                        rt.tick();
                                        let hp364 = [h359];
                                        let p365 = zp::cat_path(&p358, &hp364);
                                        let mut k392 = rt.key(0x92a17757a0e65eb6);
                                        let hs393 = rt.token(&t360);
                                        k392.hash(hs393);
                                        k392.path(&p365);
                                        k392.path(a0);
                                        let s363 = match rt.look(&k392) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc368 = zp::Acc::new();
                                              for (h366, t367) in zp::groups(&t360) {
                                                rt.tick();
                                                let hp371 = [h366];
                                                let p372 = zp::cat_path(&p365, &hp371);
                                                let mut k390 = rt.key(0xfa7224af9934a402);
                                                let hs391 = rt.token(&t367);
                                                k390.hash(hs391);
                                                k390.path(&p372);
                                                k390.path(a0);
                                                let s370 = match rt.look(&k390) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc375 = zp::Acc::new();
                                                for (h373, t374) in zp::groups(&t367) {
                                                rt.tick();
                                                let hp378 = [h373];
                                                let p379 = zp::cat_path(&p372, &hp378);
                                                let mut k388 = rt.key(0xee525dc20e7d37d0);
                                                let hs389 = rt.token(&t374);
                                                k388.hash(hs389);
                                                k388.path(&p379);
                                                k388.path(a0);
                                                let s377 = match rt.look(&k388) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc382 = zp::Acc::new();
                                                for (h380, t381) in zp::groups(&t374) {
                                                rt.tick();
                                                let hp384 = [h380];
                                                let p385 = zp::cat_path(&p379, &hp384);
                                                let p386 = zp::cat_path(a0, &p385);
                                                let s387 = r2(rt, i, &p386, &t381);
                                                acc382.add(s387);
                                                }
                                                acc382.done()
                                                    };
                                                    rt.keep(k388, &v);
                                                    v
                                                  }
                                                };
                                                acc375.add(s377);
                                                }
                                                acc375.done()
                                                    };
                                                    rt.keep(k390, &v);
                                                    v
                                                  }
                                                };
                                                acc368.add(s370);
                                              }
                                              acc368.done()
                                            };
                                            rt.keep(k392, &v);
                                            v
                                          }
                                        };
                                        acc361.add(s363);
                                      }
                                      acc361.done()
                                    };
                                    rt.keep(k394, &v);
                                    v
                                  }
                                };
                                acc354.add(s356);
                              }
                              acc354.done()
                            };
                            rt.keep(k396, &v);
                            v
                          }
                        };
                        acc347.add(s349);
                      }
                      acc347.done()
                    };
                    rt.keep(k398, &v);
                    v
                  }
                };
                acc340.add(s342);
              }
              acc340.done()
            };
            rt.keep(k400, &v);
            v
          }
        };
        acc334.add(s336);
      }
      acc334.done()
    };
    let s402 = zp::union(&s273, &s330);
    let res272 = s402;
    rt.leave();
    rt.keep(k271, &res272);
    res272
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k403 = rt.key(4);
    k403.path(a0);
    k403.space(rt, b0);
    if let Some(v) = rt.look(&k403) {
        return v;
    }
    rt.enter();
    let s406 = zp::res(b0, &i.l[1]);
    let p407 = zp::cat_path(a0, &i.k[2]);
    let s405 = {
      let mut acc410 = zp::Acc::new();
      for (h408, t409) in zp::groups(&s406) {
        rt.tick();
        let mut k412 = rt.key(0x554346a795a12b5d);
        k412.byte(h408);
        k412.space(rt, &t409);
        k412.path(&p407);
        let r411 = match rt.look(&k412) {
          Some(v) => v,
          None => {
            let mut k468 = rt.key(0x0e28e89f5b812d7d);
            let hs469 = rt.token(&t409);
            k468.hash(hs469);
            k468.path(&p407);
            let s413 = match rt.look(&k468) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc416 = zp::Acc::new();
                  for (h414, t415) in zp::groups(&t409) {
                    rt.tick();
                    let mut k418 = rt.key(0xf1d71760a47ed282);
                    k418.byte(h414);
                    k418.space(rt, &t415);
                    k418.path(&p407);
                    let r417 = match rt.look(&k418) {
                      Some(v) => v,
                      None => {
                        let mut k466 = rt.key(0x1180d443a44460cb);
                        let hs467 = rt.token(&t415);
                        k466.hash(hs467);
                        k466.path(&p407);
                        let s419 = match rt.look(&k466) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc422 = zp::Acc::new();
                              for (h420, t421) in zp::groups(&t415) {
                                rt.tick();
                                let mut k424 = rt.key(0xee7f2bbc5bbb9f34);
                                k424.byte(h420);
                                k424.space(rt, &t421);
                                k424.path(&p407);
                                let r423 = match rt.look(&k424) {
                                  Some(v) => v,
                                  None => {
                                    let mut k464 = rt.key(0x5bedac83789fe207);
                                    let hs465 = rt.token(&t421);
                                    k464.hash(hs465);
                                    k464.path(&p407);
                                    let s425 = match rt.look(&k464) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc428 = zp::Acc::new();
                                          for (h426, t427) in zp::groups(&t421) {
                                            rt.tick();
                                            let mut k430 = rt.key(0xa412537c87601df8);
                                            k430.byte(h426);
                                            k430.space(rt, &t427);
                                            k430.path(&p407);
                                            let r429 = match rt.look(&k430) {
                                              Some(v) => v,
                                              None => {
                                                let mut k462 = rt.key(0xba7970ae40f520d1);
                                                let hs463 = rt.token(&t427);
                                                k462.hash(hs463);
                                                k462.path(&p407);
                                                let s431 = match rt.look(&k462) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc434 = zp::Acc::new();
                                                for (h432, t433) in zp::groups(&t427) {
                                                rt.tick();
                                                let mut k436 = rt.key(0x45868f51bf0adf2e);
                                                k436.byte(h432);
                                                k436.space(rt, &t433);
                                                k436.path(&p407);
                                                let r435 = match rt.look(&k436) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k460 = rt.key(0x1b1bba711f288749);
                                                let hs461 = rt.token(&t433);
                                                k460.hash(hs461);
                                                k460.path(&p407);
                                                let s437 = match rt.look(&k460) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc440 = zp::Acc::new();
                                                for (h438, t439) in zp::groups(&t433) {
                                                rt.tick();
                                                let mut k442 = rt.key(0xe4e4458ee0d778b6);
                                                k442.byte(h438);
                                                k442.space(rt, &t439);
                                                k442.path(&p407);
                                                let r441 = match rt.look(&k442) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k458 = rt.key(0x3f5b9e6de7766a0f);
                                                let hs459 = rt.token(&t439);
                                                k458.hash(hs459);
                                                k458.path(&p407);
                                                let s443 = match rt.look(&k458) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc446 = zp::Acc::new();
                                                for (h444, t445) in zp::groups(&t439) {
                                                rt.tick();
                                                let mut k448 = rt.key(0xc0a46192188995f0);
                                                k448.byte(h444);
                                                k448.space(rt, &t445);
                                                k448.path(&p407);
                                                let r447 = match rt.look(&k448) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k456 = rt.key(0x37a3de6001d65843);
                                                let hs457 = rt.token(&t445);
                                                k456.hash(hs457);
                                                k456.path(&p407);
                                                let s449 = match rt.look(&k456) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc452 = zp::Acc::new();
                                                for (h450, t451) in zp::groups(&t445) {
                                                rt.tick();
                                                let mut k454 = rt.key(0xc85c219ffe29a7bc);
                                                k454.byte(h450);
                                                k454.space(rt, &t451);
                                                k454.path(&p407);
                                                let r453 = match rt.look(&k454) {
                                                  Some(v) => v,
                                                  None => {
                                                let s455 = r7(rt, i, &p407, &t451);
                                                let v = s455;
                                                rt.keep(k454, &v);
                                                v
                                                  }
                                                };
                                                acc452.add(r453);
                                                }
                                                acc452.done()
                                                    };
                                                    rt.keep(k456, &v);
                                                    v
                                                  }
                                                };
                                                let v = s449;
                                                rt.keep(k448, &v);
                                                v
                                                  }
                                                };
                                                acc446.add(r447);
                                                }
                                                acc446.done()
                                                    };
                                                    rt.keep(k458, &v);
                                                    v
                                                  }
                                                };
                                                let v = s443;
                                                rt.keep(k442, &v);
                                                v
                                                  }
                                                };
                                                acc440.add(r441);
                                                }
                                                acc440.done()
                                                    };
                                                    rt.keep(k460, &v);
                                                    v
                                                  }
                                                };
                                                let v = s437;
                                                rt.keep(k436, &v);
                                                v
                                                  }
                                                };
                                                acc434.add(r435);
                                                }
                                                acc434.done()
                                                    };
                                                    rt.keep(k462, &v);
                                                    v
                                                  }
                                                };
                                                let v = s431;
                                                rt.keep(k430, &v);
                                                v
                                              }
                                            };
                                            acc428.add(r429);
                                          }
                                          acc428.done()
                                        };
                                        rt.keep(k464, &v);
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
                            rt.keep(k466, &v);
                            v
                          }
                        };
                        let v = s419;
                        rt.keep(k418, &v);
                        v
                      }
                    };
                    acc416.add(r417);
                  }
                  acc416.done()
                };
                rt.keep(k468, &v);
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
    let s471 = zp::raf(b0, &i.l[1]);
    let s470 = {
      let mut acc474 = zp::Acc::new();
      for (h472, t473) in zp::groups(&s471) {
        rt.tick();
        let mut k476 = rt.key(0x514eff5758d0e700);
        k476.byte(h472);
        k476.space(rt, &t473);
        k476.path(a0);
        let r475 = match rt.look(&k476) {
          Some(v) => v,
          None => {
            let hp478 = [h472];
            let mut k548 = rt.key(0x93a59ff9ebf58f98);
            let hs549 = rt.token(&t473);
            k548.hash(hs549);
            k548.path(&hp478);
            k548.path(a0);
            let s477 = match rt.look(&k548) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc481 = zp::Acc::new();
                  for (h479, t480) in zp::groups(&t473) {
                    rt.tick();
                    let mut k483 = rt.key(0x6c5a6006140a7067);
                    k483.byte(h479);
                    k483.space(rt, &t480);
                    k483.path(&hp478);
                    k483.path(a0);
                    let r482 = match rt.look(&k483) {
                      Some(v) => v,
                      None => {
                        let hp485 = [h479];
                        let p486 = zp::cat_path(&hp478, &hp485);
                        let mut k546 = rt.key(0xb4ee1133740514e9);
                        let hs547 = rt.token(&t480);
                        k546.hash(hs547);
                        k546.path(&p486);
                        k546.path(a0);
                        let s484 = match rt.look(&k546) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc489 = zp::Acc::new();
                              for (h487, t488) in zp::groups(&t480) {
                                rt.tick();
                                let mut k491 = rt.key(0x4b11eecc8bfaeb16);
                                k491.byte(h487);
                                k491.space(rt, &t488);
                                k491.path(&p486);
                                k491.path(a0);
                                let r490 = match rt.look(&k491) {
                                  Some(v) => v,
                                  None => {
                                    let hp493 = [h487];
                                    let p494 = zp::cat_path(&p486, &hp493);
                                    let mut k544 = rt.key(0xd6f84bd2d01c7b8c);
                                    let hs545 = rt.token(&t488);
                                    k544.hash(hs545);
                                    k544.path(&p494);
                                    k544.path(a0);
                                    let s492 = match rt.look(&k544) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc497 = zp::Acc::new();
                                          for (h495, t496) in zp::groups(&t488) {
                                            rt.tick();
                                            let mut k499 = rt.key(0x2907b42d2fe38473);
                                            k499.byte(h495);
                                            k499.space(rt, &t496);
                                            k499.path(&p494);
                                            k499.path(a0);
                                            let r498 = match rt.look(&k499) {
                                              Some(v) => v,
                                              None => {
                                                let hp501 = [h495];
                                                let p502 = zp::cat_path(&p494, &hp501);
                                                let mut k542 = rt.key(0x15d993c58bc36883);
                                                let hs543 = rt.token(&t496);
                                                k542.hash(hs543);
                                                k542.path(&p502);
                                                k542.path(a0);
                                                let s500 = match rt.look(&k542) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc505 = zp::Acc::new();
                                                for (h503, t504) in zp::groups(&t496) {
                                                rt.tick();
                                                let mut k507 = rt.key(0xea266c3a743c977c);
                                                k507.byte(h503);
                                                k507.space(rt, &t504);
                                                k507.path(&p502);
                                                k507.path(a0);
                                                let r506 = match rt.look(&k507) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp509 = [h503];
                                                let p510 = zp::cat_path(&p502, &hp509);
                                                let mut k540 = rt.key(0xe4b9919ee028f2d2);
                                                let hs541 = rt.token(&t504);
                                                k540.hash(hs541);
                                                k540.path(&p510);
                                                k540.path(a0);
                                                let s508 = match rt.look(&k540) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc513 = zp::Acc::new();
                                                for (h511, t512) in zp::groups(&t504) {
                                                rt.tick();
                                                let mut k515 = rt.key(0x1b466e611fd70d2d);
                                                k515.byte(h511);
                                                k515.space(rt, &t512);
                                                k515.path(&p510);
                                                k515.path(a0);
                                                let r514 = match rt.look(&k515) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp517 = [h511];
                                                let p518 = zp::cat_path(&p510, &hp517);
                                                let mut k538 = rt.key(0xb6afbd311a025ebd);
                                                let hs539 = rt.token(&t512);
                                                k538.hash(hs539);
                                                k538.path(&p518);
                                                k538.path(a0);
                                                let s516 = match rt.look(&k538) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc521 = zp::Acc::new();
                                                for (h519, t520) in zp::groups(&t512) {
                                                rt.tick();
                                                let mut k523 = rt.key(0x495042cee5fda142);
                                                k523.byte(h519);
                                                k523.space(rt, &t520);
                                                k523.path(&p518);
                                                k523.path(a0);
                                                let r522 = match rt.look(&k523) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp525 = [h519];
                                                let p526 = zp::cat_path(&p518, &hp525);
                                                let mut k536 = rt.key(0x1c006d0564463fb8);
                                                let hs537 = rt.token(&t520);
                                                k536.hash(hs537);
                                                k536.path(&p526);
                                                k536.path(a0);
                                                let s524 = match rt.look(&k536) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc529 = zp::Acc::new();
                                                for (h527, t528) in zp::groups(&t520) {
                                                rt.tick();
                                                let mut k531 = rt.key(0xe3ff92fa9bb9c047);
                                                k531.byte(h527);
                                                k531.space(rt, &t528);
                                                k531.path(&p526);
                                                k531.path(a0);
                                                let r530 = match rt.look(&k531) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp532 = [h527];
                                                let p533 = zp::cat_path(&p526, &hp532);
                                                let p534 = zp::cat_path(a0, &p533);
                                                let s535 = r3(rt, i, &p534, &t528);
                                                let v = s535;
                                                rt.keep(k531, &v);
                                                v
                                                  }
                                                };
                                                acc529.add(r530);
                                                }
                                                acc529.done()
                                                    };
                                                    rt.keep(k536, &v);
                                                    v
                                                  }
                                                };
                                                let v = s524;
                                                rt.keep(k523, &v);
                                                v
                                                  }
                                                };
                                                acc521.add(r522);
                                                }
                                                acc521.done()
                                                    };
                                                    rt.keep(k538, &v);
                                                    v
                                                  }
                                                };
                                                let v = s516;
                                                rt.keep(k515, &v);
                                                v
                                                  }
                                                };
                                                acc513.add(r514);
                                                }
                                                acc513.done()
                                                    };
                                                    rt.keep(k540, &v);
                                                    v
                                                  }
                                                };
                                                let v = s508;
                                                rt.keep(k507, &v);
                                                v
                                                  }
                                                };
                                                acc505.add(r506);
                                                }
                                                acc505.done()
                                                    };
                                                    rt.keep(k542, &v);
                                                    v
                                                  }
                                                };
                                                let v = s500;
                                                rt.keep(k499, &v);
                                                v
                                              }
                                            };
                                            acc497.add(r498);
                                          }
                                          acc497.done()
                                        };
                                        rt.keep(k544, &v);
                                        v
                                      }
                                    };
                                    let v = s492;
                                    rt.keep(k491, &v);
                                    v
                                  }
                                };
                                acc489.add(r490);
                              }
                              acc489.done()
                            };
                            rt.keep(k546, &v);
                            v
                          }
                        };
                        let v = s484;
                        rt.keep(k483, &v);
                        v
                      }
                    };
                    acc481.add(r482);
                  }
                  acc481.done()
                };
                rt.keep(k548, &v);
                v
              }
            };
            let v = s477;
            rt.keep(k476, &v);
            v
          }
        };
        acc474.add(r475);
      }
      acc474.done()
    };
    let s550 = zp::union(&s405, &s470);
    let res404 = s550;
    rt.leave();
    rt.keep(k403, &res404);
    res404
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k551 = rt.key(5);
    k551.path(a0);
    k551.space(rt, b0);
    if let Some(v) = rt.look(&k551) {
        return v;
    }
    rt.enter();
    let s553 = r8(rt, i, a0, &i.k[3], &i.k[1]);
    let s554 = zp::wrap(&s553, &i.k[0]);
    let s555 = zp::wrap(&s554, a0);
    let res552 = s555;
    rt.leave();
    rt.keep(k551, &res552);
    res552
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k556 = rt.key(6);
    k556.path(a0);
    k556.space(rt, b0);
    if let Some(v) = rt.look(&k556) {
        return v;
    }
    rt.enter();
    let s558 = zp::unwrap(&i.l[0], &i.k[1]);
    let s559 = zp::unwrap(b0, &i.k[4]);
    let s560 = zp::sub(&s558, &s559);
    let s561 = r9(rt, i, &i.k[0], a0, &s560, b0);
    let res557 = s561;
    rt.leave();
    rt.keep(k556, &res557);
    res557
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k562 = rt.key(7);
    k562.path(a0);
    k562.space(rt, b0);
    if let Some(v) = rt.look(&k562) {
        return v;
    }
    rt.enter();
    let s564 = r10(rt, i, &i.k[0], a0, b0);
    let res563 = s564;
    rt.leave();
    rt.keep(k562, &res563);
    res563
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k565 = rt.key(8);
    k565.path(a0);
    k565.space(rt, b0);
    if let Some(v) = rt.look(&k565) {
        return v;
    }
    rt.enter();
    let s567 = r11(rt, i, &i.k[0], a0, b0);
    let res566 = s567;
    rt.leave();
    rt.keep(k565, &res566);
    res566
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k568 = rt.key(9);
    k568.path(a0);
    k568.path(a1);
    k568.path(a2);
    if let Some(v) = rt.look(&k568) {
        return v;
    }
    rt.enter();
    let s570 = zp::unwrap(&i.l[0], a2);
    let s571 = r12(rt, i, &i.k[0], a1, a0, &s570);
    let s572 = zp::cat(&s570, &s570);
    let s573 = zp::inter(&s571, &s572);
    let res569 = s573;
    rt.leave();
    rt.keep(k568, &res569);
    res569
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k574 = rt.key(10);
    k574.path(a0);
    k574.path(a1);
    k574.space(rt, b0);
    k574.space(rt, b1);
    if let Some(v) = rt.look(&k574) {
        return v;
    }
    rt.enter();
    let s577 = zp::res(b0, &i.l[1]);
    let p583 = zp::cat_path(a0, &i.k[2]);
    let hs621 = rt.token(b1);
    let s576 = {
      let mut acc580 = zp::Acc::new();
      for (h578, t579) in zp::groups(&s577) {
        rt.tick();
        let mut k632 = rt.key(0xe709513654c80098);
        let hs633 = rt.token(&t579);
        k632.hash(hs633);
        k632.path(&p583);
        k632.path(a1);
        k632.hash(hs621);
        let s582 = match rt.look(&k632) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc586 = zp::Acc::new();
              for (h584, t585) in zp::groups(&t579) {
                rt.tick();
                let mut k630 = rt.key(0x3cac7686a2661abc);
                let hs631 = rt.token(&t585);
                k630.hash(hs631);
                k630.path(&p583);
                k630.path(a1);
                k630.hash(hs621);
                let s588 = match rt.look(&k630) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc591 = zp::Acc::new();
                      for (h589, t590) in zp::groups(&t585) {
                        rt.tick();
                        let mut k628 = rt.key(0x2aa15ab62965a87e);
                        let hs629 = rt.token(&t590);
                        k628.hash(hs629);
                        k628.path(&p583);
                        k628.path(a1);
                        k628.hash(hs621);
                        let s593 = match rt.look(&k628) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc596 = zp::Acc::new();
                              for (h594, t595) in zp::groups(&t590) {
                                rt.tick();
                                let mut k626 = rt.key(0xa68a81abb47a28fe);
                                let hs627 = rt.token(&t595);
                                k626.hash(hs627);
                                k626.path(&p583);
                                k626.path(a1);
                                k626.hash(hs621);
                                let s598 = match rt.look(&k626) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc601 = zp::Acc::new();
                                      for (h599, t600) in zp::groups(&t595) {
                                        rt.tick();
                                        let mut k624 = rt.key(0x7d40370af646b1dc);
                                        let hs625 = rt.token(&t600);
                                        k624.hash(hs625);
                                        k624.path(&p583);
                                        k624.path(a1);
                                        k624.hash(hs621);
                                        let s603 = match rt.look(&k624) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc606 = zp::Acc::new();
                                              for (h604, t605) in zp::groups(&t600) {
                                                rt.tick();
                                                let mut k622 = rt.key(0x792d1a27f1ed3f38);
                                                let hs623 = rt.token(&t605);
                                                k622.hash(hs623);
                                                k622.path(&p583);
                                                k622.path(a1);
                                                k622.hash(hs621);
                                                let s608 = match rt.look(&k622) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc611 = zp::Acc::new();
                                                for (h609, t610) in zp::groups(&t605) {
                                                rt.tick();
                                                let mut k619 = rt.key(0x5b1a26560f1f63b2);
                                                let hs620 = rt.token(&t610);
                                                k619.hash(hs620);
                                                k619.path(&p583);
                                                k619.path(a1);
                                                k619.hash(hs621);
                                                let s613 = match rt.look(&k619) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc616 = zp::Acc::new();
                                                for (h614, t615) in zp::groups(&t610) {
                                                rt.tick();
                                                let s618 = r13(rt, i, &p583, a1, &t615, b1);
                                                acc616.add(s618);
                                                }
                                                acc616.done()
                                                    };
                                                    rt.keep(k619, &v);
                                                    v
                                                  }
                                                };
                                                acc611.add(s613);
                                                }
                                                acc611.done()
                                                    };
                                                    rt.keep(k622, &v);
                                                    v
                                                  }
                                                };
                                                acc606.add(s608);
                                              }
                                              acc606.done()
                                            };
                                            rt.keep(k624, &v);
                                            v
                                          }
                                        };
                                        acc601.add(s603);
                                      }
                                      acc601.done()
                                    };
                                    rt.keep(k626, &v);
                                    v
                                  }
                                };
                                acc596.add(s598);
                              }
                              acc596.done()
                            };
                            rt.keep(k628, &v);
                            v
                          }
                        };
                        acc591.add(s593);
                      }
                      acc591.done()
                    };
                    rt.keep(k630, &v);
                    v
                  }
                };
                acc586.add(s588);
              }
              acc586.done()
            };
            rt.keep(k632, &v);
            v
          }
        };
        acc580.add(s582);
      }
      acc580.done()
    };
    let s635 = zp::raf(b0, &i.l[1]);
    let s634 = {
      let mut acc638 = zp::Acc::new();
      for (h636, t637) in zp::groups(&s635) {
        rt.tick();
        let hp641 = [h636];
        let mut k704 = rt.key(0x94678cf7d8fbf27e);
        let hs705 = rt.token(&t637);
        k704.hash(hs705);
        k704.path(&hp641);
        k704.path(a0);
        k704.path(a1);
        k704.hash(hs621);
        let s640 = match rt.look(&k704) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc644 = zp::Acc::new();
              for (h642, t643) in zp::groups(&t637) {
                rt.tick();
                let hp647 = [h642];
                let p648 = zp::cat_path(&hp641, &hp647);
                let mut k702 = rt.key(0x06bae8e9ca3fe11a);
                let hs703 = rt.token(&t643);
                k702.hash(hs703);
                k702.path(&p648);
                k702.path(a0);
                k702.path(a1);
                k702.hash(hs621);
                let s646 = match rt.look(&k702) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc651 = zp::Acc::new();
                      for (h649, t650) in zp::groups(&t643) {
                        rt.tick();
                        let hp654 = [h649];
                        let p655 = zp::cat_path(&p648, &hp654);
                        let mut k700 = rt.key(0x9a65f00059f5b5e3);
                        let hs701 = rt.token(&t650);
                        k700.hash(hs701);
                        k700.path(&p655);
                        k700.path(a0);
                        k700.path(a1);
                        k700.hash(hs621);
                        let s653 = match rt.look(&k700) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc658 = zp::Acc::new();
                              for (h656, t657) in zp::groups(&t650) {
                                rt.tick();
                                let hp661 = [h656];
                                let p662 = zp::cat_path(&p655, &hp661);
                                let mut k698 = rt.key(0x886916f6edd1c8cc);
                                let hs699 = rt.token(&t657);
                                k698.hash(hs699);
                                k698.path(&p662);
                                k698.path(a0);
                                k698.path(a1);
                                k698.hash(hs621);
                                let s660 = match rt.look(&k698) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc665 = zp::Acc::new();
                                      for (h663, t664) in zp::groups(&t657) {
                                        rt.tick();
                                        let hp668 = [h663];
                                        let p669 = zp::cat_path(&p662, &hp668);
                                        let mut k696 = rt.key(0xb10041ce41513171);
                                        let hs697 = rt.token(&t664);
                                        k696.hash(hs697);
                                        k696.path(&p669);
                                        k696.path(a0);
                                        k696.path(a1);
                                        k696.hash(hs621);
                                        let s667 = match rt.look(&k696) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc672 = zp::Acc::new();
                                              for (h670, t671) in zp::groups(&t664) {
                                                rt.tick();
                                                let hp675 = [h670];
                                                let p676 = zp::cat_path(&p669, &hp675);
                                                let mut k694 = rt.key(0x8a82b0e66a6a4bde);
                                                let hs695 = rt.token(&t671);
                                                k694.hash(hs695);
                                                k694.path(&p676);
                                                k694.path(a0);
                                                k694.path(a1);
                                                k694.hash(hs621);
                                                let s674 = match rt.look(&k694) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc679 = zp::Acc::new();
                                                for (h677, t678) in zp::groups(&t671) {
                                                rt.tick();
                                                let hp682 = [h677];
                                                let p683 = zp::cat_path(&p676, &hp682);
                                                let mut k692 = rt.key(0xa8c20184b44e9cdf);
                                                let hs693 = rt.token(&t678);
                                                k692.hash(hs693);
                                                k692.path(&p683);
                                                k692.path(a0);
                                                k692.path(a1);
                                                k692.hash(hs621);
                                                let s681 = match rt.look(&k692) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc686 = zp::Acc::new();
                                                for (h684, t685) in zp::groups(&t678) {
                                                rt.tick();
                                                let hp688 = [h684];
                                                let p689 = zp::cat_path(&p683, &hp688);
                                                let p690 = zp::cat_path(a0, &p689);
                                                let s691 = r9(rt, i, &p690, a1, &t685, b1);
                                                acc686.add(s691);
                                                }
                                                acc686.done()
                                                    };
                                                    rt.keep(k692, &v);
                                                    v
                                                  }
                                                };
                                                acc679.add(s681);
                                                }
                                                acc679.done()
                                                    };
                                                    rt.keep(k694, &v);
                                                    v
                                                  }
                                                };
                                                acc672.add(s674);
                                              }
                                              acc672.done()
                                            };
                                            rt.keep(k696, &v);
                                            v
                                          }
                                        };
                                        acc665.add(s667);
                                      }
                                      acc665.done()
                                    };
                                    rt.keep(k698, &v);
                                    v
                                  }
                                };
                                acc658.add(s660);
                              }
                              acc658.done()
                            };
                            rt.keep(k700, &v);
                            v
                          }
                        };
                        acc651.add(s653);
                      }
                      acc651.done()
                    };
                    rt.keep(k702, &v);
                    v
                  }
                };
                acc644.add(s646);
              }
              acc644.done()
            };
            rt.keep(k704, &v);
            v
          }
        };
        acc638.add(s640);
      }
      acc638.done()
    };
    let s706 = zp::union(&s576, &s634);
    let res575 = s706;
    rt.leave();
    rt.keep(k574, &res575);
    res575
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k707 = rt.key(11);
    k707.path(a0);
    k707.path(a1);
    k707.space(rt, b0);
    if let Some(v) = rt.look(&k707) {
        return v;
    }
    rt.enter();
    let s710 = zp::res(b0, &i.l[1]);
    let p716 = zp::cat_path(a0, &i.k[2]);
    let s709 = {
      let mut acc713 = zp::Acc::new();
      for (h711, t712) in zp::groups(&s710) {
        rt.tick();
        let mut k764 = rt.key(0x14eb41715aedf18f);
        let hs765 = rt.token(&t712);
        k764.hash(hs765);
        k764.path(&p716);
        k764.path(a1);
        let s715 = match rt.look(&k764) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc719 = zp::Acc::new();
              for (h717, t718) in zp::groups(&t712) {
                rt.tick();
                let mut k762 = rt.key(0x18a7de16baa448d6);
                let hs763 = rt.token(&t718);
                k762.hash(hs763);
                k762.path(&p716);
                k762.path(a1);
                let s721 = match rt.look(&k762) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc724 = zp::Acc::new();
                      for (h722, t723) in zp::groups(&t718) {
                        rt.tick();
                        let mut k760 = rt.key(0x12eaf5272a0ae1b3);
                        let hs761 = rt.token(&t723);
                        k760.hash(hs761);
                        k760.path(&p716);
                        k760.path(a1);
                        let s726 = match rt.look(&k760) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc729 = zp::Acc::new();
                              for (h727, t728) in zp::groups(&t723) {
                                rt.tick();
                                let mut k758 = rt.key(0xdcb4c018e005e874);
                                let hs759 = rt.token(&t728);
                                k758.hash(hs759);
                                k758.path(&p716);
                                k758.path(a1);
                                let s731 = match rt.look(&k758) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc734 = zp::Acc::new();
                                      for (h732, t733) in zp::groups(&t728) {
                                        rt.tick();
                                        let mut k756 = rt.key(0xf733640b32b9f89b);
                                        let hs757 = rt.token(&t733);
                                        k756.hash(hs757);
                                        k756.path(&p716);
                                        k756.path(a1);
                                        let s736 = match rt.look(&k756) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc739 = zp::Acc::new();
                                              for (h737, t738) in zp::groups(&t733) {
                                                rt.tick();
                                                let mut k754 = rt.key(0x92e72573509c1d88);
                                                let hs755 = rt.token(&t738);
                                                k754.hash(hs755);
                                                k754.path(&p716);
                                                k754.path(a1);
                                                let s741 = match rt.look(&k754) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc744 = zp::Acc::new();
                                                for (h742, t743) in zp::groups(&t738) {
                                                rt.tick();
                                                let mut k752 = rt.key(0x4fe4473239a6431b);
                                                let hs753 = rt.token(&t743);
                                                k752.hash(hs753);
                                                k752.path(&p716);
                                                k752.path(a1);
                                                let s746 = match rt.look(&k752) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc749 = zp::Acc::new();
                                                for (h747, t748) in zp::groups(&t743) {
                                                rt.tick();
                                                let s751 = r14(rt, i, &p716, a1, &t748);
                                                acc749.add(s751);
                                                }
                                                acc749.done()
                                                    };
                                                    rt.keep(k752, &v);
                                                    v
                                                  }
                                                };
                                                acc744.add(s746);
                                                }
                                                acc744.done()
                                                    };
                                                    rt.keep(k754, &v);
                                                    v
                                                  }
                                                };
                                                acc739.add(s741);
                                              }
                                              acc739.done()
                                            };
                                            rt.keep(k756, &v);
                                            v
                                          }
                                        };
                                        acc734.add(s736);
                                      }
                                      acc734.done()
                                    };
                                    rt.keep(k758, &v);
                                    v
                                  }
                                };
                                acc729.add(s731);
                              }
                              acc729.done()
                            };
                            rt.keep(k760, &v);
                            v
                          }
                        };
                        acc724.add(s726);
                      }
                      acc724.done()
                    };
                    rt.keep(k762, &v);
                    v
                  }
                };
                acc719.add(s721);
              }
              acc719.done()
            };
            rt.keep(k764, &v);
            v
          }
        };
        acc713.add(s715);
      }
      acc713.done()
    };
    let s767 = zp::raf(b0, &i.l[1]);
    let s766 = {
      let mut acc770 = zp::Acc::new();
      for (h768, t769) in zp::groups(&s767) {
        rt.tick();
        let hp773 = [h768];
        let mut k836 = rt.key(0x524581ba0bb8010c);
        let hs837 = rt.token(&t769);
        k836.hash(hs837);
        k836.path(&hp773);
        k836.path(a0);
        k836.path(a1);
        let s772 = match rt.look(&k836) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc776 = zp::Acc::new();
              for (h774, t775) in zp::groups(&t769) {
                rt.tick();
                let hp779 = [h774];
                let p780 = zp::cat_path(&hp773, &hp779);
                let mut k834 = rt.key(0x7f861c3b2fafd1e7);
                let hs835 = rt.token(&t775);
                k834.hash(hs835);
                k834.path(&p780);
                k834.path(a0);
                k834.path(a1);
                let s778 = match rt.look(&k834) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc783 = zp::Acc::new();
                      for (h781, t782) in zp::groups(&t775) {
                        rt.tick();
                        let hp786 = [h781];
                        let p787 = zp::cat_path(&p780, &hp786);
                        let mut k832 = rt.key(0x6ad88ec8d3f06a08);
                        let hs833 = rt.token(&t782);
                        k832.hash(hs833);
                        k832.path(&p787);
                        k832.path(a0);
                        k832.path(a1);
                        let s785 = match rt.look(&k832) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc790 = zp::Acc::new();
                              for (h788, t789) in zp::groups(&t782) {
                                rt.tick();
                                let hp793 = [h788];
                                let p794 = zp::cat_path(&p787, &hp793);
                                let mut k830 = rt.key(0x45cd93557d0f3709);
                                let hs831 = rt.token(&t789);
                                k830.hash(hs831);
                                k830.path(&p794);
                                k830.path(a0);
                                k830.path(a1);
                                let s792 = match rt.look(&k830) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc797 = zp::Acc::new();
                                      for (h795, t796) in zp::groups(&t789) {
                                        rt.tick();
                                        let hp800 = [h795];
                                        let p801 = zp::cat_path(&p794, &hp800);
                                        let mut k828 = rt.key(0x4836cdb075561c26);
                                        let hs829 = rt.token(&t796);
                                        k828.hash(hs829);
                                        k828.path(&p801);
                                        k828.path(a0);
                                        k828.path(a1);
                                        let s799 = match rt.look(&k828) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc804 = zp::Acc::new();
                                              for (h802, t803) in zp::groups(&t796) {
                                                rt.tick();
                                                let hp807 = [h802];
                                                let p808 = zp::cat_path(&p801, &hp807);
                                                let mut k826 = rt.key(0x6e6c08d0cfc9408b);
                                                let hs827 = rt.token(&t803);
                                                k826.hash(hs827);
                                                k826.path(&p808);
                                                k826.path(a0);
                                                k826.path(a1);
                                                let s806 = match rt.look(&k826) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc811 = zp::Acc::new();
                                                for (h809, t810) in zp::groups(&t803) {
                                                rt.tick();
                                                let hp814 = [h809];
                                                let p815 = zp::cat_path(&p808, &hp814);
                                                let mut k824 = rt.key(0x8e75c8be577acb41);
                                                let hs825 = rt.token(&t810);
                                                k824.hash(hs825);
                                                k824.path(&p815);
                                                k824.path(a0);
                                                k824.path(a1);
                                                let s813 = match rt.look(&k824) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc818 = zp::Acc::new();
                                                for (h816, t817) in zp::groups(&t810) {
                                                rt.tick();
                                                let hp820 = [h816];
                                                let p821 = zp::cat_path(&p815, &hp820);
                                                let p822 = zp::cat_path(a0, &p821);
                                                let s823 = r10(rt, i, &p822, a1, &t817);
                                                acc818.add(s823);
                                                }
                                                acc818.done()
                                                    };
                                                    rt.keep(k824, &v);
                                                    v
                                                  }
                                                };
                                                acc811.add(s813);
                                                }
                                                acc811.done()
                                                    };
                                                    rt.keep(k826, &v);
                                                    v
                                                  }
                                                };
                                                acc804.add(s806);
                                              }
                                              acc804.done()
                                            };
                                            rt.keep(k828, &v);
                                            v
                                          }
                                        };
                                        acc797.add(s799);
                                      }
                                      acc797.done()
                                    };
                                    rt.keep(k830, &v);
                                    v
                                  }
                                };
                                acc790.add(s792);
                              }
                              acc790.done()
                            };
                            rt.keep(k832, &v);
                            v
                          }
                        };
                        acc783.add(s785);
                      }
                      acc783.done()
                    };
                    rt.keep(k834, &v);
                    v
                  }
                };
                acc776.add(s778);
              }
              acc776.done()
            };
            rt.keep(k836, &v);
            v
          }
        };
        acc770.add(s772);
      }
      acc770.done()
    };
    let s838 = zp::union(&s709, &s766);
    let res708 = s838;
    rt.leave();
    rt.keep(k707, &res708);
    res708
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k839 = rt.key(12);
    k839.path(a0);
    k839.path(a1);
    k839.space(rt, b0);
    if let Some(v) = rt.look(&k839) {
        return v;
    }
    rt.enter();
    let s842 = zp::res(b0, &i.l[1]);
    let p843 = zp::cat_path(a0, &i.k[2]);
    let s841 = {
      let mut acc846 = zp::Acc::new();
      for (h844, t845) in zp::groups(&s842) {
        rt.tick();
        let mut k848 = rt.key(0x00b53d60e5b75050);
        k848.byte(h844);
        k848.space(rt, &t845);
        k848.path(&p843);
        k848.path(a1);
        let r847 = match rt.look(&k848) {
          Some(v) => v,
          None => {
            let mut k904 = rt.key(0xeece10e3f93e2ee4);
            let hs905 = rt.token(&t845);
            k904.hash(hs905);
            k904.path(&p843);
            k904.path(a1);
            let s849 = match rt.look(&k904) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc852 = zp::Acc::new();
                  for (h850, t851) in zp::groups(&t845) {
                    rt.tick();
                    let mut k854 = rt.key(0x1131ef1c06c1d11b);
                    k854.byte(h850);
                    k854.space(rt, &t851);
                    k854.path(&p843);
                    k854.path(a1);
                    let r853 = match rt.look(&k854) {
                      Some(v) => v,
                      None => {
                        let mut k902 = rt.key(0xc9882ff23669bc0b);
                        let hs903 = rt.token(&t851);
                        k902.hash(hs903);
                        k902.path(&p843);
                        k902.path(a1);
                        let s855 = match rt.look(&k902) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc858 = zp::Acc::new();
                              for (h856, t857) in zp::groups(&t851) {
                                rt.tick();
                                let mut k860 = rt.key(0x3677d00dc99643f4);
                                k860.byte(h856);
                                k860.space(rt, &t857);
                                k860.path(&p843);
                                k860.path(a1);
                                let r859 = match rt.look(&k860) {
                                  Some(v) => v,
                                  None => {
                                    let mut k900 = rt.key(0x24adb5d67878ebc8);
                                    let hs901 = rt.token(&t857);
                                    k900.hash(hs901);
                                    k900.path(&p843);
                                    k900.path(a1);
                                    let s861 = match rt.look(&k900) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc864 = zp::Acc::new();
                                          for (h862, t863) in zp::groups(&t857) {
                                            rt.tick();
                                            let mut k866 = rt.key(0xdb524a2987871437);
                                            k866.byte(h862);
                                            k866.space(rt, &t863);
                                            k866.path(&p843);
                                            k866.path(a1);
                                            let r865 = match rt.look(&k866) {
                                              Some(v) => v,
                                              None => {
                                                let mut k898 = rt.key(0x11bdd9f3ba5fbcfb);
                                                let hs899 = rt.token(&t863);
                                                k898.hash(hs899);
                                                k898.path(&p843);
                                                k898.path(a1);
                                                let s867 = match rt.look(&k898) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc870 = zp::Acc::new();
                                                for (h868, t869) in zp::groups(&t863) {
                                                rt.tick();
                                                let mut k872 = rt.key(0xee42260c45a04304);
                                                k872.byte(h868);
                                                k872.space(rt, &t869);
                                                k872.path(&p843);
                                                k872.path(a1);
                                                let r871 = match rt.look(&k872) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k896 = rt.key(0x3116831646788b04);
                                                let hs897 = rt.token(&t869);
                                                k896.hash(hs897);
                                                k896.path(&p843);
                                                k896.path(a1);
                                                let s873 = match rt.look(&k896) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc876 = zp::Acc::new();
                                                for (h874, t875) in zp::groups(&t869) {
                                                rt.tick();
                                                let mut k878 = rt.key(0xcee97ce9b98774fb);
                                                k878.byte(h874);
                                                k878.space(rt, &t875);
                                                k878.path(&p843);
                                                k878.path(a1);
                                                let r877 = match rt.look(&k878) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k894 = rt.key(0xb44f749ebb90c382);
                                                let hs895 = rt.token(&t875);
                                                k894.hash(hs895);
                                                k894.path(&p843);
                                                k894.path(a1);
                                                let s879 = match rt.look(&k894) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc882 = zp::Acc::new();
                                                for (h880, t881) in zp::groups(&t875) {
                                                rt.tick();
                                                let mut k884 = rt.key(0x4bb08b61446f3c7d);
                                                k884.byte(h880);
                                                k884.space(rt, &t881);
                                                k884.path(&p843);
                                                k884.path(a1);
                                                let r883 = match rt.look(&k884) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k892 = rt.key(0xec8bf81f858ad79e);
                                                let hs893 = rt.token(&t881);
                                                k892.hash(hs893);
                                                k892.path(&p843);
                                                k892.path(a1);
                                                let s885 = match rt.look(&k892) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc888 = zp::Acc::new();
                                                for (h886, t887) in zp::groups(&t881) {
                                                rt.tick();
                                                let mut k890 = rt.key(0x137407e07a752861);
                                                k890.byte(h886);
                                                k890.space(rt, &t887);
                                                k890.path(&p843);
                                                k890.path(a1);
                                                let r889 = match rt.look(&k890) {
                                                  Some(v) => v,
                                                  None => {
                                                let s891 = r15(rt, i, &p843, a1, &t887);
                                                let v = s891;
                                                rt.keep(k890, &v);
                                                v
                                                  }
                                                };
                                                acc888.add(r889);
                                                }
                                                acc888.done()
                                                    };
                                                    rt.keep(k892, &v);
                                                    v
                                                  }
                                                };
                                                let v = s885;
                                                rt.keep(k884, &v);
                                                v
                                                  }
                                                };
                                                acc882.add(r883);
                                                }
                                                acc882.done()
                                                    };
                                                    rt.keep(k894, &v);
                                                    v
                                                  }
                                                };
                                                let v = s879;
                                                rt.keep(k878, &v);
                                                v
                                                  }
                                                };
                                                acc876.add(r877);
                                                }
                                                acc876.done()
                                                    };
                                                    rt.keep(k896, &v);
                                                    v
                                                  }
                                                };
                                                let v = s873;
                                                rt.keep(k872, &v);
                                                v
                                                  }
                                                };
                                                acc870.add(r871);
                                                }
                                                acc870.done()
                                                    };
                                                    rt.keep(k898, &v);
                                                    v
                                                  }
                                                };
                                                let v = s867;
                                                rt.keep(k866, &v);
                                                v
                                              }
                                            };
                                            acc864.add(r865);
                                          }
                                          acc864.done()
                                        };
                                        rt.keep(k900, &v);
                                        v
                                      }
                                    };
                                    let v = s861;
                                    rt.keep(k860, &v);
                                    v
                                  }
                                };
                                acc858.add(r859);
                              }
                              acc858.done()
                            };
                            rt.keep(k902, &v);
                            v
                          }
                        };
                        let v = s855;
                        rt.keep(k854, &v);
                        v
                      }
                    };
                    acc852.add(r853);
                  }
                  acc852.done()
                };
                rt.keep(k904, &v);
                v
              }
            };
            let v = s849;
            rt.keep(k848, &v);
            v
          }
        };
        acc846.add(r847);
      }
      acc846.done()
    };
    let s907 = zp::raf(b0, &i.l[1]);
    let s906 = {
      let mut acc910 = zp::Acc::new();
      for (h908, t909) in zp::groups(&s907) {
        rt.tick();
        let mut k912 = rt.key(0x1dad64d52eacc0e2);
        k912.byte(h908);
        k912.space(rt, &t909);
        k912.path(a0);
        k912.path(a1);
        let r911 = match rt.look(&k912) {
          Some(v) => v,
          None => {
            let hp914 = [h908];
            let mut k984 = rt.key(0xebc0fc501b6fdf84);
            let hs985 = rt.token(&t909);
            k984.hash(hs985);
            k984.path(&hp914);
            k984.path(a0);
            k984.path(a1);
            let s913 = match rt.look(&k984) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc917 = zp::Acc::new();
                  for (h915, t916) in zp::groups(&t909) {
                    rt.tick();
                    let mut k919 = rt.key(0x143f03afe490207b);
                    k919.byte(h915);
                    k919.space(rt, &t916);
                    k919.path(&hp914);
                    k919.path(a0);
                    k919.path(a1);
                    let r918 = match rt.look(&k919) {
                      Some(v) => v,
                      None => {
                        let hp921 = [h915];
                        let p922 = zp::cat_path(&hp914, &hp921);
                        let mut k982 = rt.key(0x888f975e6c88500a);
                        let hs983 = rt.token(&t916);
                        k982.hash(hs983);
                        k982.path(&p922);
                        k982.path(a0);
                        k982.path(a1);
                        let s920 = match rt.look(&k982) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc925 = zp::Acc::new();
                              for (h923, t924) in zp::groups(&t916) {
                                rt.tick();
                                let mut k927 = rt.key(0x777068a19377aff5);
                                k927.byte(h923);
                                k927.space(rt, &t924);
                                k927.path(&p922);
                                k927.path(a0);
                                k927.path(a1);
                                let r926 = match rt.look(&k927) {
                                  Some(v) => v,
                                  None => {
                                    let hp929 = [h923];
                                    let p930 = zp::cat_path(&p922, &hp929);
                                    let mut k980 = rt.key(0x4432f0450e4a48bc);
                                    let hs981 = rt.token(&t924);
                                    k980.hash(hs981);
                                    k980.path(&p930);
                                    k980.path(a0);
                                    k980.path(a1);
                                    let s928 = match rt.look(&k980) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc933 = zp::Acc::new();
                                          for (h931, t932) in zp::groups(&t924) {
                                            rt.tick();
                                            let mut k935 = rt.key(0xbbcd0fbaf1b5b743);
                                            k935.byte(h931);
                                            k935.space(rt, &t932);
                                            k935.path(&p930);
                                            k935.path(a0);
                                            k935.path(a1);
                                            let r934 = match rt.look(&k935) {
                                              Some(v) => v,
                                              None => {
                                                let hp937 = [h931];
                                                let p938 = zp::cat_path(&p930, &hp937);
                                                let mut k978 = rt.key(0x823bb0a8a76edbea);
                                                let hs979 = rt.token(&t932);
                                                k978.hash(hs979);
                                                k978.path(&p938);
                                                k978.path(a0);
                                                k978.path(a1);
                                                let s936 = match rt.look(&k978) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc941 = zp::Acc::new();
                                                for (h939, t940) in zp::groups(&t932) {
                                                rt.tick();
                                                let mut k943 = rt.key(0x7dc44f5758912415);
                                                k943.byte(h939);
                                                k943.space(rt, &t940);
                                                k943.path(&p938);
                                                k943.path(a0);
                                                k943.path(a1);
                                                let r942 = match rt.look(&k943) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp945 = [h939];
                                                let p946 = zp::cat_path(&p938, &hp945);
                                                let mut k976 = rt.key(0x7ca64a2b5755767e);
                                                let hs977 = rt.token(&t940);
                                                k976.hash(hs977);
                                                k976.path(&p946);
                                                k976.path(a0);
                                                k976.path(a1);
                                                let s944 = match rt.look(&k976) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc949 = zp::Acc::new();
                                                for (h947, t948) in zp::groups(&t940) {
                                                rt.tick();
                                                let mut k951 = rt.key(0x8359b5d4a8aa8981);
                                                k951.byte(h947);
                                                k951.space(rt, &t948);
                                                k951.path(&p946);
                                                k951.path(a0);
                                                k951.path(a1);
                                                let r950 = match rt.look(&k951) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp953 = [h947];
                                                let p954 = zp::cat_path(&p946, &hp953);
                                                let mut k974 = rt.key(0x64bbf56bfbbfa918);
                                                let hs975 = rt.token(&t948);
                                                k974.hash(hs975);
                                                k974.path(&p954);
                                                k974.path(a0);
                                                k974.path(a1);
                                                let s952 = match rt.look(&k974) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc957 = zp::Acc::new();
                                                for (h955, t956) in zp::groups(&t948) {
                                                rt.tick();
                                                let mut k959 = rt.key(0x9b440a94044056e7);
                                                k959.byte(h955);
                                                k959.space(rt, &t956);
                                                k959.path(&p954);
                                                k959.path(a0);
                                                k959.path(a1);
                                                let r958 = match rt.look(&k959) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp961 = [h955];
                                                let p962 = zp::cat_path(&p954, &hp961);
                                                let mut k972 = rt.key(0x14140d6a148996c0);
                                                let hs973 = rt.token(&t956);
                                                k972.hash(hs973);
                                                k972.path(&p962);
                                                k972.path(a0);
                                                k972.path(a1);
                                                let s960 = match rt.look(&k972) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc965 = zp::Acc::new();
                                                for (h963, t964) in zp::groups(&t956) {
                                                rt.tick();
                                                let mut k967 = rt.key(0xebebf295eb76693f);
                                                k967.byte(h963);
                                                k967.space(rt, &t964);
                                                k967.path(&p962);
                                                k967.path(a0);
                                                k967.path(a1);
                                                let r966 = match rt.look(&k967) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp968 = [h963];
                                                let p969 = zp::cat_path(&p962, &hp968);
                                                let p970 = zp::cat_path(a0, &p969);
                                                let s971 = r11(rt, i, &p970, a1, &t964);
                                                let v = s971;
                                                rt.keep(k967, &v);
                                                v
                                                  }
                                                };
                                                acc965.add(r966);
                                                }
                                                acc965.done()
                                                    };
                                                    rt.keep(k972, &v);
                                                    v
                                                  }
                                                };
                                                let v = s960;
                                                rt.keep(k959, &v);
                                                v
                                                  }
                                                };
                                                acc957.add(r958);
                                                }
                                                acc957.done()
                                                    };
                                                    rt.keep(k974, &v);
                                                    v
                                                  }
                                                };
                                                let v = s952;
                                                rt.keep(k951, &v);
                                                v
                                                  }
                                                };
                                                acc949.add(r950);
                                                }
                                                acc949.done()
                                                    };
                                                    rt.keep(k976, &v);
                                                    v
                                                  }
                                                };
                                                let v = s944;
                                                rt.keep(k943, &v);
                                                v
                                                  }
                                                };
                                                acc941.add(r942);
                                                }
                                                acc941.done()
                                                    };
                                                    rt.keep(k978, &v);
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
                                        rt.keep(k980, &v);
                                        v
                                      }
                                    };
                                    let v = s928;
                                    rt.keep(k927, &v);
                                    v
                                  }
                                };
                                acc925.add(r926);
                              }
                              acc925.done()
                            };
                            rt.keep(k982, &v);
                            v
                          }
                        };
                        let v = s920;
                        rt.keep(k919, &v);
                        v
                      }
                    };
                    acc917.add(r918);
                  }
                  acc917.done()
                };
                rt.keep(k984, &v);
                v
              }
            };
            let v = s913;
            rt.keep(k912, &v);
            v
          }
        };
        acc910.add(r911);
      }
      acc910.done()
    };
    let s986 = zp::union(&s841, &s906);
    let res840 = s986;
    rt.leave();
    rt.keep(k839, &res840);
    res840
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k987 = rt.key(13);
    k987.path(a0);
    k987.path(a1);
    k987.path(a2);
    k987.space(rt, b0);
    if let Some(v) = rt.look(&k987) {
        return v;
    }
    rt.enter();
    let s990 = zp::res(b0, &i.l[1]);
    let p991 = zp::cat_path(a0, &i.k[2]);
    let s989 = {
      let mut acc994 = zp::Acc::new();
      for (h992, t993) in zp::groups(&s990) {
        rt.tick();
        let mut k996 = rt.key(0x27addfd8ea38c095);
        k996.byte(h992);
        k996.space(rt, &t993);
        k996.path(&p991);
        k996.path(a1);
        k996.path(a2);
        let r995 = match rt.look(&k996) {
          Some(v) => v,
          None => {
            let mut k1052 = rt.key(0xeb61708372772b26);
            let hs1053 = rt.token(&t993);
            k1052.hash(hs1053);
            k1052.path(&p991);
            k1052.path(a1);
            k1052.path(a2);
            let s997 = match rt.look(&k1052) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1000 = zp::Acc::new();
                  for (h998, t999) in zp::groups(&t993) {
                    rt.tick();
                    let mut k1002 = rt.key(0x149e8f7c8d88d4d9);
                    k1002.byte(h998);
                    k1002.space(rt, &t999);
                    k1002.path(&p991);
                    k1002.path(a1);
                    k1002.path(a2);
                    let r1001 = match rt.look(&k1002) {
                      Some(v) => v,
                      None => {
                        let mut k1050 = rt.key(0xbf81c8a9d75cff9b);
                        let hs1051 = rt.token(&t999);
                        k1050.hash(hs1051);
                        k1050.path(&p991);
                        k1050.path(a1);
                        k1050.path(a2);
                        let s1003 = match rt.look(&k1050) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1006 = zp::Acc::new();
                              for (h1004, t1005) in zp::groups(&t999) {
                                rt.tick();
                                let mut k1008 = rt.key(0x407e375628a30064);
                                k1008.byte(h1004);
                                k1008.space(rt, &t1005);
                                k1008.path(&p991);
                                k1008.path(a1);
                                k1008.path(a2);
                                let r1007 = match rt.look(&k1008) {
                                  Some(v) => v,
                                  None => {
                                    let mut k1048 = rt.key(0x7fa0f1272bad8ca6);
                                    let hs1049 = rt.token(&t1005);
                                    k1048.hash(hs1049);
                                    k1048.path(&p991);
                                    k1048.path(a1);
                                    k1048.path(a2);
                                    let s1009 = match rt.look(&k1048) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1012 = zp::Acc::new();
                                          for (h1010, t1011) in zp::groups(&t1005) {
                                            rt.tick();
                                            let mut k1014 = rt.key(0x805f0ed8d4527359);
                                            k1014.byte(h1010);
                                            k1014.space(rt, &t1011);
                                            k1014.path(&p991);
                                            k1014.path(a1);
                                            k1014.path(a2);
                                            let r1013 = match rt.look(&k1014) {
                                              Some(v) => v,
                                              None => {
                                                let mut k1046 = rt.key(0x02c2220be1edada7);
                                                let hs1047 = rt.token(&t1011);
                                                k1046.hash(hs1047);
                                                k1046.path(&p991);
                                                k1046.path(a1);
                                                k1046.path(a2);
                                                let s1015 = match rt.look(&k1046) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1018 = zp::Acc::new();
                                                for (h1016, t1017) in zp::groups(&t1011) {
                                                rt.tick();
                                                let mut k1020 = rt.key(0xfd3dddf41e125258);
                                                k1020.byte(h1016);
                                                k1020.space(rt, &t1017);
                                                k1020.path(&p991);
                                                k1020.path(a1);
                                                k1020.path(a2);
                                                let r1019 = match rt.look(&k1020) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1044 = rt.key(0x91ebf7d26868d27e);
                                                let hs1045 = rt.token(&t1017);
                                                k1044.hash(hs1045);
                                                k1044.path(&p991);
                                                k1044.path(a1);
                                                k1044.path(a2);
                                                let s1021 = match rt.look(&k1044) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1024 = zp::Acc::new();
                                                for (h1022, t1023) in zp::groups(&t1017) {
                                                rt.tick();
                                                let mut k1026 = rt.key(0x6e14082d97972d81);
                                                k1026.byte(h1022);
                                                k1026.space(rt, &t1023);
                                                k1026.path(&p991);
                                                k1026.path(a1);
                                                k1026.path(a2);
                                                let r1025 = match rt.look(&k1026) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1042 = rt.key(0x42fdf8c49c05c5c2);
                                                let hs1043 = rt.token(&t1023);
                                                k1042.hash(hs1043);
                                                k1042.path(&p991);
                                                k1042.path(a1);
                                                k1042.path(a2);
                                                let s1027 = match rt.look(&k1042) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1030 = zp::Acc::new();
                                                for (h1028, t1029) in zp::groups(&t1023) {
                                                rt.tick();
                                                let mut k1032 = rt.key(0xbd02073b63fa3a3d);
                                                k1032.byte(h1028);
                                                k1032.space(rt, &t1029);
                                                k1032.path(&p991);
                                                k1032.path(a1);
                                                k1032.path(a2);
                                                let r1031 = match rt.look(&k1032) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1040 = rt.key(0xfbf92f9ce2422ce4);
                                                let hs1041 = rt.token(&t1029);
                                                k1040.hash(hs1041);
                                                k1040.path(&p991);
                                                k1040.path(a1);
                                                k1040.path(a2);
                                                let s1033 = match rt.look(&k1040) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1036 = zp::Acc::new();
                                                for (h1034, t1035) in zp::groups(&t1029) {
                                                rt.tick();
                                                let mut k1038 = rt.key(0x0406d0631dbdd31b);
                                                k1038.byte(h1034);
                                                k1038.space(rt, &t1035);
                                                k1038.path(&p991);
                                                k1038.path(a1);
                                                k1038.path(a2);
                                                let r1037 = match rt.look(&k1038) {
                                                  Some(v) => v,
                                                  None => {
                                                let s1039 = r16(rt, i, &p991, a1, a2, &t1035);
                                                let v = s1039;
                                                rt.keep(k1038, &v);
                                                v
                                                  }
                                                };
                                                acc1036.add(r1037);
                                                }
                                                acc1036.done()
                                                    };
                                                    rt.keep(k1040, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1033;
                                                rt.keep(k1032, &v);
                                                v
                                                  }
                                                };
                                                acc1030.add(r1031);
                                                }
                                                acc1030.done()
                                                    };
                                                    rt.keep(k1042, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1027;
                                                rt.keep(k1026, &v);
                                                v
                                                  }
                                                };
                                                acc1024.add(r1025);
                                                }
                                                acc1024.done()
                                                    };
                                                    rt.keep(k1044, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1021;
                                                rt.keep(k1020, &v);
                                                v
                                                  }
                                                };
                                                acc1018.add(r1019);
                                                }
                                                acc1018.done()
                                                    };
                                                    rt.keep(k1046, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1015;
                                                rt.keep(k1014, &v);
                                                v
                                              }
                                            };
                                            acc1012.add(r1013);
                                          }
                                          acc1012.done()
                                        };
                                        rt.keep(k1048, &v);
                                        v
                                      }
                                    };
                                    let v = s1009;
                                    rt.keep(k1008, &v);
                                    v
                                  }
                                };
                                acc1006.add(r1007);
                              }
                              acc1006.done()
                            };
                            rt.keep(k1050, &v);
                            v
                          }
                        };
                        let v = s1003;
                        rt.keep(k1002, &v);
                        v
                      }
                    };
                    acc1000.add(r1001);
                  }
                  acc1000.done()
                };
                rt.keep(k1052, &v);
                v
              }
            };
            let v = s997;
            rt.keep(k996, &v);
            v
          }
        };
        acc994.add(r995);
      }
      acc994.done()
    };
    let s1055 = zp::raf(b0, &i.l[1]);
    let s1054 = {
      let mut acc1058 = zp::Acc::new();
      for (h1056, t1057) in zp::groups(&s1055) {
        rt.tick();
        let mut k1060 = rt.key(0x1df50442650494ba);
        k1060.byte(h1056);
        k1060.space(rt, &t1057);
        k1060.path(a0);
        k1060.path(a1);
        k1060.path(a2);
        let r1059 = match rt.look(&k1060) {
          Some(v) => v,
          None => {
            let hp1062 = [h1056];
            let mut k1132 = rt.key(0xfe3a443ec56ad0eb);
            let hs1133 = rt.token(&t1057);
            k1132.hash(hs1133);
            k1132.path(&hp1062);
            k1132.path(a0);
            k1132.path(a1);
            k1132.path(a2);
            let s1061 = match rt.look(&k1132) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1065 = zp::Acc::new();
                  for (h1063, t1064) in zp::groups(&t1057) {
                    rt.tick();
                    let mut k1067 = rt.key(0x01c5bbc13a952f14);
                    k1067.byte(h1063);
                    k1067.space(rt, &t1064);
                    k1067.path(&hp1062);
                    k1067.path(a0);
                    k1067.path(a1);
                    k1067.path(a2);
                    let r1066 = match rt.look(&k1067) {
                      Some(v) => v,
                      None => {
                        let hp1069 = [h1063];
                        let p1070 = zp::cat_path(&hp1062, &hp1069);
                        let mut k1130 = rt.key(0xcda81ff178606e7f);
                        let hs1131 = rt.token(&t1064);
                        k1130.hash(hs1131);
                        k1130.path(&p1070);
                        k1130.path(a0);
                        k1130.path(a1);
                        k1130.path(a2);
                        let s1068 = match rt.look(&k1130) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1073 = zp::Acc::new();
                              for (h1071, t1072) in zp::groups(&t1064) {
                                rt.tick();
                                let mut k1075 = rt.key(0x3257e00e879f9180);
                                k1075.byte(h1071);
                                k1075.space(rt, &t1072);
                                k1075.path(&p1070);
                                k1075.path(a0);
                                k1075.path(a1);
                                k1075.path(a2);
                                let r1074 = match rt.look(&k1075) {
                                  Some(v) => v,
                                  None => {
                                    let hp1077 = [h1071];
                                    let p1078 = zp::cat_path(&p1070, &hp1077);
                                    let mut k1128 = rt.key(0xd31812c6a06ed7fb);
                                    let hs1129 = rt.token(&t1072);
                                    k1128.hash(hs1129);
                                    k1128.path(&p1078);
                                    k1128.path(a0);
                                    k1128.path(a1);
                                    k1128.path(a2);
                                    let s1076 = match rt.look(&k1128) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1081 = zp::Acc::new();
                                          for (h1079, t1080) in zp::groups(&t1072) {
                                            rt.tick();
                                            let mut k1083 = rt.key(0x2ce7ed395f912804);
                                            k1083.byte(h1079);
                                            k1083.space(rt, &t1080);
                                            k1083.path(&p1078);
                                            k1083.path(a0);
                                            k1083.path(a1);
                                            k1083.path(a2);
                                            let r1082 = match rt.look(&k1083) {
                                              Some(v) => v,
                                              None => {
                                                let hp1085 = [h1079];
                                                let p1086 = zp::cat_path(&p1078, &hp1085);
                                                let mut k1126 = rt.key(0x4ae18b5546d7ba27);
                                                let hs1127 = rt.token(&t1080);
                                                k1126.hash(hs1127);
                                                k1126.path(&p1086);
                                                k1126.path(a0);
                                                k1126.path(a1);
                                                k1126.path(a2);
                                                let s1084 = match rt.look(&k1126) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1089 = zp::Acc::new();
                                                for (h1087, t1088) in zp::groups(&t1080) {
                                                rt.tick();
                                                let mut k1091 = rt.key(0xb51e74aab92845d8);
                                                k1091.byte(h1087);
                                                k1091.space(rt, &t1088);
                                                k1091.path(&p1086);
                                                k1091.path(a0);
                                                k1091.path(a1);
                                                k1091.path(a2);
                                                let r1090 = match rt.look(&k1091) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1093 = [h1087];
                                                let p1094 = zp::cat_path(&p1086, &hp1093);
                                                let mut k1124 = rt.key(0x9334aca46a80aaa5);
                                                let hs1125 = rt.token(&t1088);
                                                k1124.hash(hs1125);
                                                k1124.path(&p1094);
                                                k1124.path(a0);
                                                k1124.path(a1);
                                                k1124.path(a2);
                                                let s1092 = match rt.look(&k1124) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1097 = zp::Acc::new();
                                                for (h1095, t1096) in zp::groups(&t1088) {
                                                rt.tick();
                                                let mut k1099 = rt.key(0x6ccb535b957f555a);
                                                k1099.byte(h1095);
                                                k1099.space(rt, &t1096);
                                                k1099.path(&p1094);
                                                k1099.path(a0);
                                                k1099.path(a1);
                                                k1099.path(a2);
                                                let r1098 = match rt.look(&k1099) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1101 = [h1095];
                                                let p1102 = zp::cat_path(&p1094, &hp1101);
                                                let mut k1122 = rt.key(0x5d011de71f9cd5cd);
                                                let hs1123 = rt.token(&t1096);
                                                k1122.hash(hs1123);
                                                k1122.path(&p1102);
                                                k1122.path(a0);
                                                k1122.path(a1);
                                                k1122.path(a2);
                                                let s1100 = match rt.look(&k1122) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1105 = zp::Acc::new();
                                                for (h1103, t1104) in zp::groups(&t1096) {
                                                rt.tick();
                                                let mut k1107 = rt.key(0xa2fee218e0632a32);
                                                k1107.byte(h1103);
                                                k1107.space(rt, &t1104);
                                                k1107.path(&p1102);
                                                k1107.path(a0);
                                                k1107.path(a1);
                                                k1107.path(a2);
                                                let r1106 = match rt.look(&k1107) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1109 = [h1103];
                                                let p1110 = zp::cat_path(&p1102, &hp1109);
                                                let mut k1120 = rt.key(0xfd218e43e3ded58f);
                                                let hs1121 = rt.token(&t1104);
                                                k1120.hash(hs1121);
                                                k1120.path(&p1110);
                                                k1120.path(a0);
                                                k1120.path(a1);
                                                k1120.path(a2);
                                                let s1108 = match rt.look(&k1120) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1113 = zp::Acc::new();
                                                for (h1111, t1112) in zp::groups(&t1104) {
                                                rt.tick();
                                                let mut k1115 = rt.key(0x02de71bc1c212a70);
                                                k1115.byte(h1111);
                                                k1115.space(rt, &t1112);
                                                k1115.path(&p1110);
                                                k1115.path(a0);
                                                k1115.path(a1);
                                                k1115.path(a2);
                                                let r1114 = match rt.look(&k1115) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1116 = [h1111];
                                                let p1117 = zp::cat_path(&p1110, &hp1116);
                                                let p1118 = zp::cat_path(a0, &p1117);
                                                let s1119 = r12(rt, i, &p1118, a1, a2, &t1112);
                                                let v = s1119;
                                                rt.keep(k1115, &v);
                                                v
                                                  }
                                                };
                                                acc1113.add(r1114);
                                                }
                                                acc1113.done()
                                                    };
                                                    rt.keep(k1120, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1108;
                                                rt.keep(k1107, &v);
                                                v
                                                  }
                                                };
                                                acc1105.add(r1106);
                                                }
                                                acc1105.done()
                                                    };
                                                    rt.keep(k1122, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1100;
                                                rt.keep(k1099, &v);
                                                v
                                                  }
                                                };
                                                acc1097.add(r1098);
                                                }
                                                acc1097.done()
                                                    };
                                                    rt.keep(k1124, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1092;
                                                rt.keep(k1091, &v);
                                                v
                                                  }
                                                };
                                                acc1089.add(r1090);
                                                }
                                                acc1089.done()
                                                    };
                                                    rt.keep(k1126, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1084;
                                                rt.keep(k1083, &v);
                                                v
                                              }
                                            };
                                            acc1081.add(r1082);
                                          }
                                          acc1081.done()
                                        };
                                        rt.keep(k1128, &v);
                                        v
                                      }
                                    };
                                    let v = s1076;
                                    rt.keep(k1075, &v);
                                    v
                                  }
                                };
                                acc1073.add(r1074);
                              }
                              acc1073.done()
                            };
                            rt.keep(k1130, &v);
                            v
                          }
                        };
                        let v = s1068;
                        rt.keep(k1067, &v);
                        v
                      }
                    };
                    acc1065.add(r1066);
                  }
                  acc1065.done()
                };
                rt.keep(k1132, &v);
                v
              }
            };
            let v = s1061;
            rt.keep(k1060, &v);
            v
          }
        };
        acc1058.add(r1059);
      }
      acc1058.done()
    };
    let s1134 = zp::union(&s989, &s1054);
    let res988 = s1134;
    rt.leave();
    rt.keep(k987, &res988);
    res988
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1135 = rt.key(14);
    k1135.path(a0);
    k1135.path(a1);
    k1135.space(rt, b0);
    k1135.space(rt, b1);
    if let Some(v) = rt.look(&k1135) {
        return v;
    }
    rt.enter();
    let s1137 = r8(rt, i, a0, &i.k[4], &i.k[1]);
    let s1138 = zp::union(&s1137, b1);
    let s1139 = zp::wrap(&s1138, a1);
    let s1140 = zp::wrap(&s1139, a0);
    let res1136 = s1140;
    rt.leave();
    rt.keep(k1135, &res1136);
    res1136
}

fn r14(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1141 = rt.key(15);
    k1141.path(a0);
    k1141.path(a1);
    k1141.space(rt, b0);
    if let Some(v) = rt.look(&k1141) {
        return v;
    }
    rt.enter();
    let s1143 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1144 = zp::unwrap(b0, &i.k[5]);
    let s1145 = zp::sub(&s1143, &s1144);
    let s1146 = r17(rt, i, &i.k[0], a1, a0, &s1145, b0);
    let res1142 = s1146;
    rt.leave();
    rt.keep(k1141, &res1142);
    res1142
}

fn r15(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1147 = rt.key(16);
    k1147.path(a0);
    k1147.path(a1);
    k1147.space(rt, b0);
    if let Some(v) = rt.look(&k1147) {
        return v;
    }
    rt.enter();
    let s1149 = r18(rt, i, &i.k[0], a1, a0, b0);
    let res1148 = s1149;
    rt.leave();
    rt.keep(k1147, &res1148);
    res1148
}

fn r16(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1150 = rt.key(17);
    k1150.path(a0);
    k1150.path(a1);
    k1150.path(a2);
    k1150.space(rt, b0);
    if let Some(v) = rt.look(&k1150) {
        return v;
    }
    rt.enter();
    let s1152 = zp::single(a0);
    let s1153 = zp::wrap(&s1152, a1);
    let s1154 = zp::single(a2);
    let s1155 = zp::wrap(&s1154, a0);
    let s1156 = zp::unwrap(&i.l[2], a1);
    let s1157 = zp::unwrap(&s1156, a0);
    let s1158 = zp::unwrap(&i.l[2], a2);
    let s1159 = zp::unwrap(&s1158, a0);
    let s1160 = zp::cat(&s1157, &s1159);
    let s1161 = zp::unwrap(&i.l[3], a2);
    let s1162 = zp::unwrap(&s1161, a0);
    let s1163 = zp::cat(&s1157, &s1162);
    let s1164 = zp::unwrap(&i.l[3], a1);
    let s1165 = zp::unwrap(&s1164, a0);
    let s1166 = zp::cat(&s1165, &s1159);
    let s1167 = zp::cat(&s1165, &s1162);
    let s1168 = zp::union_all(&[&s1153, &s1155, &s1160, &s1163, &s1166, &s1167]);
    let res1151 = s1168;
    rt.leave();
    rt.keep(k1150, &res1151);
    res1151
}

fn r17(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1169 = rt.key(18);
    k1169.path(a0);
    k1169.path(a1);
    k1169.path(a2);
    k1169.space(rt, b0);
    k1169.space(rt, b1);
    if let Some(v) = rt.look(&k1169) {
        return v;
    }
    rt.enter();
    let s1172 = zp::res(b0, &i.l[1]);
    let p1178 = zp::cat_path(a0, &i.k[2]);
    let hs1216 = rt.token(b1);
    let s1171 = {
      let mut acc1175 = zp::Acc::new();
      for (h1173, t1174) in zp::groups(&s1172) {
        rt.tick();
        let mut k1227 = rt.key(0x32a45c7ca9b72adc);
        let hs1228 = rt.token(&t1174);
        k1227.hash(hs1228);
        k1227.path(&p1178);
        k1227.path(a1);
        k1227.path(a2);
        k1227.hash(hs1216);
        let s1177 = match rt.look(&k1227) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1181 = zp::Acc::new();
              for (h1179, t1180) in zp::groups(&t1174) {
                rt.tick();
                let mut k1225 = rt.key(0x175de1581edd45b4);
                let hs1226 = rt.token(&t1180);
                k1225.hash(hs1226);
                k1225.path(&p1178);
                k1225.path(a1);
                k1225.path(a2);
                k1225.hash(hs1216);
                let s1183 = match rt.look(&k1225) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1186 = zp::Acc::new();
                      for (h1184, t1185) in zp::groups(&t1180) {
                        rt.tick();
                        let mut k1223 = rt.key(0x0498d97a7ba20f7a);
                        let hs1224 = rt.token(&t1185);
                        k1223.hash(hs1224);
                        k1223.path(&p1178);
                        k1223.path(a1);
                        k1223.path(a2);
                        k1223.hash(hs1216);
                        let s1188 = match rt.look(&k1223) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1191 = zp::Acc::new();
                              for (h1189, t1190) in zp::groups(&t1185) {
                                rt.tick();
                                let mut k1221 = rt.key(0x01169d7022ef354e);
                                let hs1222 = rt.token(&t1190);
                                k1221.hash(hs1222);
                                k1221.path(&p1178);
                                k1221.path(a1);
                                k1221.path(a2);
                                k1221.hash(hs1216);
                                let s1193 = match rt.look(&k1221) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1196 = zp::Acc::new();
                                      for (h1194, t1195) in zp::groups(&t1190) {
                                        rt.tick();
                                        let mut k1219 = rt.key(0x42c7b10c464fc6d0);
                                        let hs1220 = rt.token(&t1195);
                                        k1219.hash(hs1220);
                                        k1219.path(&p1178);
                                        k1219.path(a1);
                                        k1219.path(a2);
                                        k1219.hash(hs1216);
                                        let s1198 = match rt.look(&k1219) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1201 = zp::Acc::new();
                                              for (h1199, t1200) in zp::groups(&t1195) {
                                                rt.tick();
                                                let mut k1217 = rt.key(0xb7d46642851b4620);
                                                let hs1218 = rt.token(&t1200);
                                                k1217.hash(hs1218);
                                                k1217.path(&p1178);
                                                k1217.path(a1);
                                                k1217.path(a2);
                                                k1217.hash(hs1216);
                                                let s1203 = match rt.look(&k1217) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1206 = zp::Acc::new();
                                                for (h1204, t1205) in zp::groups(&t1200) {
                                                rt.tick();
                                                let mut k1214 = rt.key(0xc20b0a5293d317de);
                                                let hs1215 = rt.token(&t1205);
                                                k1214.hash(hs1215);
                                                k1214.path(&p1178);
                                                k1214.path(a1);
                                                k1214.path(a2);
                                                k1214.hash(hs1216);
                                                let s1208 = match rt.look(&k1214) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1211 = zp::Acc::new();
                                                for (h1209, t1210) in zp::groups(&t1205) {
                                                rt.tick();
                                                let s1213 = r19(rt, i, &p1178, a1, a2, &t1210, b1);
                                                acc1211.add(s1213);
                                                }
                                                acc1211.done()
                                                    };
                                                    rt.keep(k1214, &v);
                                                    v
                                                  }
                                                };
                                                acc1206.add(s1208);
                                                }
                                                acc1206.done()
                                                    };
                                                    rt.keep(k1217, &v);
                                                    v
                                                  }
                                                };
                                                acc1201.add(s1203);
                                              }
                                              acc1201.done()
                                            };
                                            rt.keep(k1219, &v);
                                            v
                                          }
                                        };
                                        acc1196.add(s1198);
                                      }
                                      acc1196.done()
                                    };
                                    rt.keep(k1221, &v);
                                    v
                                  }
                                };
                                acc1191.add(s1193);
                              }
                              acc1191.done()
                            };
                            rt.keep(k1223, &v);
                            v
                          }
                        };
                        acc1186.add(s1188);
                      }
                      acc1186.done()
                    };
                    rt.keep(k1225, &v);
                    v
                  }
                };
                acc1181.add(s1183);
              }
              acc1181.done()
            };
            rt.keep(k1227, &v);
            v
          }
        };
        acc1175.add(s1177);
      }
      acc1175.done()
    };
    let s1230 = zp::raf(b0, &i.l[1]);
    let s1229 = {
      let mut acc1233 = zp::Acc::new();
      for (h1231, t1232) in zp::groups(&s1230) {
        rt.tick();
        let hp1236 = [h1231];
        let mut k1299 = rt.key(0xfb0742b7426291d6);
        let hs1300 = rt.token(&t1232);
        k1299.hash(hs1300);
        k1299.path(&hp1236);
        k1299.path(a0);
        k1299.path(a1);
        k1299.path(a2);
        k1299.hash(hs1216);
        let s1235 = match rt.look(&k1299) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc1239 = zp::Acc::new();
              for (h1237, t1238) in zp::groups(&t1232) {
                rt.tick();
                let hp1242 = [h1237];
                let p1243 = zp::cat_path(&hp1236, &hp1242);
                let mut k1297 = rt.key(0xa1de8ffb0d921231);
                let hs1298 = rt.token(&t1238);
                k1297.hash(hs1298);
                k1297.path(&p1243);
                k1297.path(a0);
                k1297.path(a1);
                k1297.path(a2);
                k1297.hash(hs1216);
                let s1241 = match rt.look(&k1297) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc1246 = zp::Acc::new();
                      for (h1244, t1245) in zp::groups(&t1238) {
                        rt.tick();
                        let hp1249 = [h1244];
                        let p1250 = zp::cat_path(&p1243, &hp1249);
                        let mut k1295 = rt.key(0xeab3322f903750d2);
                        let hs1296 = rt.token(&t1245);
                        k1295.hash(hs1296);
                        k1295.path(&p1250);
                        k1295.path(a0);
                        k1295.path(a1);
                        k1295.path(a2);
                        k1295.hash(hs1216);
                        let s1248 = match rt.look(&k1295) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1253 = zp::Acc::new();
                              for (h1251, t1252) in zp::groups(&t1245) {
                                rt.tick();
                                let hp1256 = [h1251];
                                let p1257 = zp::cat_path(&p1250, &hp1256);
                                let mut k1293 = rt.key(0x1298e3745ed8cdb3);
                                let hs1294 = rt.token(&t1252);
                                k1293.hash(hs1294);
                                k1293.path(&p1257);
                                k1293.path(a0);
                                k1293.path(a1);
                                k1293.path(a2);
                                k1293.hash(hs1216);
                                let s1255 = match rt.look(&k1293) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc1260 = zp::Acc::new();
                                      for (h1258, t1259) in zp::groups(&t1252) {
                                        rt.tick();
                                        let hp1263 = [h1258];
                                        let p1264 = zp::cat_path(&p1257, &hp1263);
                                        let mut k1291 = rt.key(0x43394e362afd7b90);
                                        let hs1292 = rt.token(&t1259);
                                        k1291.hash(hs1292);
                                        k1291.path(&p1264);
                                        k1291.path(a0);
                                        k1291.path(a1);
                                        k1291.path(a2);
                                        k1291.hash(hs1216);
                                        let s1262 = match rt.look(&k1291) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc1267 = zp::Acc::new();
                                              for (h1265, t1266) in zp::groups(&t1259) {
                                                rt.tick();
                                                let hp1270 = [h1265];
                                                let p1271 = zp::cat_path(&p1264, &hp1270);
                                                let mut k1289 = rt.key(0x1d526e88c22dd195);
                                                let hs1290 = rt.token(&t1266);
                                                k1289.hash(hs1290);
                                                k1289.path(&p1271);
                                                k1289.path(a0);
                                                k1289.path(a1);
                                                k1289.path(a2);
                                                k1289.hash(hs1216);
                                                let s1269 = match rt.look(&k1289) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1274 = zp::Acc::new();
                                                for (h1272, t1273) in zp::groups(&t1266) {
                                                rt.tick();
                                                let hp1277 = [h1272];
                                                let p1278 = zp::cat_path(&p1271, &hp1277);
                                                let mut k1287 = rt.key(0x1b0c06fab4608b2e);
                                                let hs1288 = rt.token(&t1273);
                                                k1287.hash(hs1288);
                                                k1287.path(&p1278);
                                                k1287.path(a0);
                                                k1287.path(a1);
                                                k1287.path(a2);
                                                k1287.hash(hs1216);
                                                let s1276 = match rt.look(&k1287) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1281 = zp::Acc::new();
                                                for (h1279, t1280) in zp::groups(&t1273) {
                                                rt.tick();
                                                let hp1283 = [h1279];
                                                let p1284 = zp::cat_path(&p1278, &hp1283);
                                                let p1285 = zp::cat_path(a0, &p1284);
                                                let s1286 = r17(rt, i, &p1285, a1, a2, &t1280, b1);
                                                acc1281.add(s1286);
                                                }
                                                acc1281.done()
                                                    };
                                                    rt.keep(k1287, &v);
                                                    v
                                                  }
                                                };
                                                acc1274.add(s1276);
                                                }
                                                acc1274.done()
                                                    };
                                                    rt.keep(k1289, &v);
                                                    v
                                                  }
                                                };
                                                acc1267.add(s1269);
                                              }
                                              acc1267.done()
                                            };
                                            rt.keep(k1291, &v);
                                            v
                                          }
                                        };
                                        acc1260.add(s1262);
                                      }
                                      acc1260.done()
                                    };
                                    rt.keep(k1293, &v);
                                    v
                                  }
                                };
                                acc1253.add(s1255);
                              }
                              acc1253.done()
                            };
                            rt.keep(k1295, &v);
                            v
                          }
                        };
                        acc1246.add(s1248);
                      }
                      acc1246.done()
                    };
                    rt.keep(k1297, &v);
                    v
                  }
                };
                acc1239.add(s1241);
              }
              acc1239.done()
            };
            rt.keep(k1299, &v);
            v
          }
        };
        acc1233.add(s1235);
      }
      acc1233.done()
    };
    let s1301 = zp::union(&s1171, &s1229);
    let res1170 = s1301;
    rt.leave();
    rt.keep(k1169, &res1170);
    res1170
}

fn r18(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1302 = rt.key(19);
    k1302.path(a0);
    k1302.path(a1);
    k1302.path(a2);
    k1302.space(rt, b0);
    if let Some(v) = rt.look(&k1302) {
        return v;
    }
    rt.enter();
    let s1305 = zp::res(b0, &i.l[1]);
    let p1306 = zp::cat_path(a0, &i.k[2]);
    let s1304 = {
      let mut acc1309 = zp::Acc::new();
      for (h1307, t1308) in zp::groups(&s1305) {
        rt.tick();
        let mut k1311 = rt.key(0x30bba4ef67318d5c);
        k1311.byte(h1307);
        k1311.space(rt, &t1308);
        k1311.path(&p1306);
        k1311.path(a1);
        k1311.path(a2);
        let r1310 = match rt.look(&k1311) {
          Some(v) => v,
          None => {
            let mut k1367 = rt.key(0x32c675ebba4308f3);
            let hs1368 = rt.token(&t1308);
            k1367.hash(hs1368);
            k1367.path(&p1306);
            k1367.path(a1);
            k1367.path(a2);
            let s1312 = match rt.look(&k1367) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1315 = zp::Acc::new();
                  for (h1313, t1314) in zp::groups(&t1308) {
                    rt.tick();
                    let mut k1317 = rt.key(0xcd398a1445bcf70c);
                    k1317.byte(h1313);
                    k1317.space(rt, &t1314);
                    k1317.path(&p1306);
                    k1317.path(a1);
                    k1317.path(a2);
                    let r1316 = match rt.look(&k1317) {
                      Some(v) => v,
                      None => {
                        let mut k1365 = rt.key(0xdb8caeda5957e95c);
                        let hs1366 = rt.token(&t1314);
                        k1365.hash(hs1366);
                        k1365.path(&p1306);
                        k1365.path(a1);
                        k1365.path(a2);
                        let s1318 = match rt.look(&k1365) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1321 = zp::Acc::new();
                              for (h1319, t1320) in zp::groups(&t1314) {
                                rt.tick();
                                let mut k1323 = rt.key(0x24735125a6a816a3);
                                k1323.byte(h1319);
                                k1323.space(rt, &t1320);
                                k1323.path(&p1306);
                                k1323.path(a1);
                                k1323.path(a2);
                                let r1322 = match rt.look(&k1323) {
                                  Some(v) => v,
                                  None => {
                                    let mut k1363 = rt.key(0x6310619d5b1628bb);
                                    let hs1364 = rt.token(&t1320);
                                    k1363.hash(hs1364);
                                    k1363.path(&p1306);
                                    k1363.path(a1);
                                    k1363.path(a2);
                                    let s1324 = match rt.look(&k1363) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1327 = zp::Acc::new();
                                          for (h1325, t1326) in zp::groups(&t1320) {
                                            rt.tick();
                                            let mut k1329 = rt.key(0x9cef9e62a4e9d744);
                                            k1329.byte(h1325);
                                            k1329.space(rt, &t1326);
                                            k1329.path(&p1306);
                                            k1329.path(a1);
                                            k1329.path(a2);
                                            let r1328 = match rt.look(&k1329) {
                                              Some(v) => v,
                                              None => {
                                                let mut k1361 = rt.key(0x22fad91752393957);
                                                let hs1362 = rt.token(&t1326);
                                                k1361.hash(hs1362);
                                                k1361.path(&p1306);
                                                k1361.path(a1);
                                                k1361.path(a2);
                                                let s1330 = match rt.look(&k1361) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1333 = zp::Acc::new();
                                                for (h1331, t1332) in zp::groups(&t1326) {
                                                rt.tick();
                                                let mut k1335 = rt.key(0xdd0526e8adc6c6a8);
                                                k1335.byte(h1331);
                                                k1335.space(rt, &t1332);
                                                k1335.path(&p1306);
                                                k1335.path(a1);
                                                k1335.path(a2);
                                                let r1334 = match rt.look(&k1335) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1359 = rt.key(0xd1b43cf9ec1ec371);
                                                let hs1360 = rt.token(&t1332);
                                                k1359.hash(hs1360);
                                                k1359.path(&p1306);
                                                k1359.path(a1);
                                                k1359.path(a2);
                                                let s1336 = match rt.look(&k1359) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1339 = zp::Acc::new();
                                                for (h1337, t1338) in zp::groups(&t1332) {
                                                rt.tick();
                                                let mut k1341 = rt.key(0x2e4bc30613e13c8e);
                                                k1341.byte(h1337);
                                                k1341.space(rt, &t1338);
                                                k1341.path(&p1306);
                                                k1341.path(a1);
                                                k1341.path(a2);
                                                let r1340 = match rt.look(&k1341) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1357 = rt.key(0xf6420b2104a4aa29);
                                                let hs1358 = rt.token(&t1338);
                                                k1357.hash(hs1358);
                                                k1357.path(&p1306);
                                                k1357.path(a1);
                                                k1357.path(a2);
                                                let s1342 = match rt.look(&k1357) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1345 = zp::Acc::new();
                                                for (h1343, t1344) in zp::groups(&t1338) {
                                                rt.tick();
                                                let mut k1347 = rt.key(0x09bdf4defb5b55d6);
                                                k1347.byte(h1343);
                                                k1347.space(rt, &t1344);
                                                k1347.path(&p1306);
                                                k1347.path(a1);
                                                k1347.path(a2);
                                                let r1346 = match rt.look(&k1347) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1355 = rt.key(0x81d99305a225af1f);
                                                let hs1356 = rt.token(&t1344);
                                                k1355.hash(hs1356);
                                                k1355.path(&p1306);
                                                k1355.path(a1);
                                                k1355.path(a2);
                                                let s1348 = match rt.look(&k1355) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1351 = zp::Acc::new();
                                                for (h1349, t1350) in zp::groups(&t1344) {
                                                rt.tick();
                                                let mut k1353 = rt.key(0x7e266cfa5dda50e0);
                                                k1353.byte(h1349);
                                                k1353.space(rt, &t1350);
                                                k1353.path(&p1306);
                                                k1353.path(a1);
                                                k1353.path(a2);
                                                let r1352 = match rt.look(&k1353) {
                                                  Some(v) => v,
                                                  None => {
                                                let s1354 = r20(rt, i, &p1306, a1, a2, &t1350);
                                                let v = s1354;
                                                rt.keep(k1353, &v);
                                                v
                                                  }
                                                };
                                                acc1351.add(r1352);
                                                }
                                                acc1351.done()
                                                    };
                                                    rt.keep(k1355, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1348;
                                                rt.keep(k1347, &v);
                                                v
                                                  }
                                                };
                                                acc1345.add(r1346);
                                                }
                                                acc1345.done()
                                                    };
                                                    rt.keep(k1357, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1342;
                                                rt.keep(k1341, &v);
                                                v
                                                  }
                                                };
                                                acc1339.add(r1340);
                                                }
                                                acc1339.done()
                                                    };
                                                    rt.keep(k1359, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1336;
                                                rt.keep(k1335, &v);
                                                v
                                                  }
                                                };
                                                acc1333.add(r1334);
                                                }
                                                acc1333.done()
                                                    };
                                                    rt.keep(k1361, &v);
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
                                        rt.keep(k1363, &v);
                                        v
                                      }
                                    };
                                    let v = s1324;
                                    rt.keep(k1323, &v);
                                    v
                                  }
                                };
                                acc1321.add(r1322);
                              }
                              acc1321.done()
                            };
                            rt.keep(k1365, &v);
                            v
                          }
                        };
                        let v = s1318;
                        rt.keep(k1317, &v);
                        v
                      }
                    };
                    acc1315.add(r1316);
                  }
                  acc1315.done()
                };
                rt.keep(k1367, &v);
                v
              }
            };
            let v = s1312;
            rt.keep(k1311, &v);
            v
          }
        };
        acc1309.add(r1310);
      }
      acc1309.done()
    };
    let s1370 = zp::raf(b0, &i.l[1]);
    let s1369 = {
      let mut acc1373 = zp::Acc::new();
      for (h1371, t1372) in zp::groups(&s1370) {
        rt.tick();
        let mut k1375 = rt.key(0x55abecb20b1f21aa);
        k1375.byte(h1371);
        k1375.space(rt, &t1372);
        k1375.path(a0);
        k1375.path(a1);
        k1375.path(a2);
        let r1374 = match rt.look(&k1375) {
          Some(v) => v,
          None => {
            let hp1377 = [h1371];
            let mut k1447 = rt.key(0x8fa3c56c9a052805);
            let hs1448 = rt.token(&t1372);
            k1447.hash(hs1448);
            k1447.path(&hp1377);
            k1447.path(a0);
            k1447.path(a1);
            k1447.path(a2);
            let s1376 = match rt.look(&k1447) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1380 = zp::Acc::new();
                  for (h1378, t1379) in zp::groups(&t1372) {
                    rt.tick();
                    let mut k1382 = rt.key(0x705c3a9365fad7fa);
                    k1382.byte(h1378);
                    k1382.space(rt, &t1379);
                    k1382.path(&hp1377);
                    k1382.path(a0);
                    k1382.path(a1);
                    k1382.path(a2);
                    let r1381 = match rt.look(&k1382) {
                      Some(v) => v,
                      None => {
                        let hp1384 = [h1378];
                        let p1385 = zp::cat_path(&hp1377, &hp1384);
                        let mut k1445 = rt.key(0x69169a9b86390453);
                        let hs1446 = rt.token(&t1379);
                        k1445.hash(hs1446);
                        k1445.path(&p1385);
                        k1445.path(a0);
                        k1445.path(a1);
                        k1445.path(a2);
                        let s1383 = match rt.look(&k1445) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1388 = zp::Acc::new();
                              for (h1386, t1387) in zp::groups(&t1379) {
                                rt.tick();
                                let mut k1390 = rt.key(0x96e9656479c6fbac);
                                k1390.byte(h1386);
                                k1390.space(rt, &t1387);
                                k1390.path(&p1385);
                                k1390.path(a0);
                                k1390.path(a1);
                                k1390.path(a2);
                                let r1389 = match rt.look(&k1390) {
                                  Some(v) => v,
                                  None => {
                                    let hp1392 = [h1386];
                                    let p1393 = zp::cat_path(&p1385, &hp1392);
                                    let mut k1443 = rt.key(0x471121c1159511dd);
                                    let hs1444 = rt.token(&t1387);
                                    k1443.hash(hs1444);
                                    k1443.path(&p1393);
                                    k1443.path(a0);
                                    k1443.path(a1);
                                    k1443.path(a2);
                                    let s1391 = match rt.look(&k1443) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1396 = zp::Acc::new();
                                          for (h1394, t1395) in zp::groups(&t1387) {
                                            rt.tick();
                                            let mut k1398 = rt.key(0xb8eede3eea6aee22);
                                            k1398.byte(h1394);
                                            k1398.space(rt, &t1395);
                                            k1398.path(&p1393);
                                            k1398.path(a0);
                                            k1398.path(a1);
                                            k1398.path(a2);
                                            let r1397 = match rt.look(&k1398) {
                                              Some(v) => v,
                                              None => {
                                                let hp1400 = [h1394];
                                                let p1401 = zp::cat_path(&p1393, &hp1400);
                                                let mut k1441 = rt.key(0x5eb4df1a93bb07b9);
                                                let hs1442 = rt.token(&t1395);
                                                k1441.hash(hs1442);
                                                k1441.path(&p1401);
                                                k1441.path(a0);
                                                k1441.path(a1);
                                                k1441.path(a2);
                                                let s1399 = match rt.look(&k1441) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1404 = zp::Acc::new();
                                                for (h1402, t1403) in zp::groups(&t1395) {
                                                rt.tick();
                                                let mut k1406 = rt.key(0xa14b20e56c44f846);
                                                k1406.byte(h1402);
                                                k1406.space(rt, &t1403);
                                                k1406.path(&p1401);
                                                k1406.path(a0);
                                                k1406.path(a1);
                                                k1406.path(a2);
                                                let r1405 = match rt.look(&k1406) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1408 = [h1402];
                                                let p1409 = zp::cat_path(&p1401, &hp1408);
                                                let mut k1439 = rt.key(0x4c7576928dc87c47);
                                                let hs1440 = rt.token(&t1403);
                                                k1439.hash(hs1440);
                                                k1439.path(&p1409);
                                                k1439.path(a0);
                                                k1439.path(a1);
                                                k1439.path(a2);
                                                let s1407 = match rt.look(&k1439) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1412 = zp::Acc::new();
                                                for (h1410, t1411) in zp::groups(&t1403) {
                                                rt.tick();
                                                let mut k1414 = rt.key(0xb38a896d723783b8);
                                                k1414.byte(h1410);
                                                k1414.space(rt, &t1411);
                                                k1414.path(&p1409);
                                                k1414.path(a0);
                                                k1414.path(a1);
                                                k1414.path(a2);
                                                let r1413 = match rt.look(&k1414) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1416 = [h1410];
                                                let p1417 = zp::cat_path(&p1409, &hp1416);
                                                let mut k1437 = rt.key(0x6c90b988a6903e9f);
                                                let hs1438 = rt.token(&t1411);
                                                k1437.hash(hs1438);
                                                k1437.path(&p1417);
                                                k1437.path(a0);
                                                k1437.path(a1);
                                                k1437.path(a2);
                                                let s1415 = match rt.look(&k1437) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1420 = zp::Acc::new();
                                                for (h1418, t1419) in zp::groups(&t1411) {
                                                rt.tick();
                                                let mut k1422 = rt.key(0x936f4677596fc160);
                                                k1422.byte(h1418);
                                                k1422.space(rt, &t1419);
                                                k1422.path(&p1417);
                                                k1422.path(a0);
                                                k1422.path(a1);
                                                k1422.path(a2);
                                                let r1421 = match rt.look(&k1422) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1424 = [h1418];
                                                let p1425 = zp::cat_path(&p1417, &hp1424);
                                                let mut k1435 = rt.key(0x76d2d137a2d55d76);
                                                let hs1436 = rt.token(&t1419);
                                                k1435.hash(hs1436);
                                                k1435.path(&p1425);
                                                k1435.path(a0);
                                                k1435.path(a1);
                                                k1435.path(a2);
                                                let s1423 = match rt.look(&k1435) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1428 = zp::Acc::new();
                                                for (h1426, t1427) in zp::groups(&t1419) {
                                                rt.tick();
                                                let mut k1430 = rt.key(0x892d2ec85d2aa289);
                                                k1430.byte(h1426);
                                                k1430.space(rt, &t1427);
                                                k1430.path(&p1425);
                                                k1430.path(a0);
                                                k1430.path(a1);
                                                k1430.path(a2);
                                                let r1429 = match rt.look(&k1430) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1431 = [h1426];
                                                let p1432 = zp::cat_path(&p1425, &hp1431);
                                                let p1433 = zp::cat_path(a0, &p1432);
                                                let s1434 = r18(rt, i, &p1433, a1, a2, &t1427);
                                                let v = s1434;
                                                rt.keep(k1430, &v);
                                                v
                                                  }
                                                };
                                                acc1428.add(r1429);
                                                }
                                                acc1428.done()
                                                    };
                                                    rt.keep(k1435, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1423;
                                                rt.keep(k1422, &v);
                                                v
                                                  }
                                                };
                                                acc1420.add(r1421);
                                                }
                                                acc1420.done()
                                                    };
                                                    rt.keep(k1437, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1415;
                                                rt.keep(k1414, &v);
                                                v
                                                  }
                                                };
                                                acc1412.add(r1413);
                                                }
                                                acc1412.done()
                                                    };
                                                    rt.keep(k1439, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1407;
                                                rt.keep(k1406, &v);
                                                v
                                                  }
                                                };
                                                acc1404.add(r1405);
                                                }
                                                acc1404.done()
                                                    };
                                                    rt.keep(k1441, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1399;
                                                rt.keep(k1398, &v);
                                                v
                                              }
                                            };
                                            acc1396.add(r1397);
                                          }
                                          acc1396.done()
                                        };
                                        rt.keep(k1443, &v);
                                        v
                                      }
                                    };
                                    let v = s1391;
                                    rt.keep(k1390, &v);
                                    v
                                  }
                                };
                                acc1388.add(r1389);
                              }
                              acc1388.done()
                            };
                            rt.keep(k1445, &v);
                            v
                          }
                        };
                        let v = s1383;
                        rt.keep(k1382, &v);
                        v
                      }
                    };
                    acc1380.add(r1381);
                  }
                  acc1380.done()
                };
                rt.keep(k1447, &v);
                v
              }
            };
            let v = s1376;
            rt.keep(k1375, &v);
            v
          }
        };
        acc1373.add(r1374);
      }
      acc1373.done()
    };
    let s1449 = zp::union(&s1304, &s1369);
    let res1303 = s1449;
    rt.leave();
    rt.keep(k1302, &res1303);
    res1303
}

fn r19(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1450 = rt.key(20);
    k1450.path(a0);
    k1450.path(a1);
    k1450.path(a2);
    k1450.space(rt, b0);
    k1450.space(rt, b1);
    if let Some(v) = rt.look(&k1450) {
        return v;
    }
    rt.enter();
    let s1452 = r8(rt, i, a0, &i.k[5], &i.k[1]);
    let s1453 = zp::union(&s1452, b1);
    let p1454 = zp::cat_path(a1, a2);
    let s1455 = zp::wrap(&s1453, &p1454);
    let s1456 = zp::wrap(&s1455, a0);
    let res1451 = s1456;
    rt.leave();
    rt.keep(k1450, &res1451);
    res1451
}

fn r20(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k1457 = rt.key(21);
    k1457.path(a0);
    k1457.path(a1);
    k1457.path(a2);
    k1457.space(rt, b0);
    if let Some(v) = rt.look(&k1457) {
        return v;
    }
    rt.enter();
    let s1459 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1460 = zp::unwrap(b0, &i.k[1]);
    let s1461 = zp::sub(&s1459, &s1460);
    let s1462 = r21(rt, i, &i.k[0], a1, a2, a0, &s1461, b0);
    let res1458 = s1462;
    rt.leave();
    rt.keep(k1457, &res1458);
    res1458
}

fn r21(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1463 = rt.key(22);
    k1463.path(a0);
    k1463.path(a1);
    k1463.path(a2);
    k1463.path(a3);
    k1463.space(rt, b0);
    k1463.space(rt, b1);
    if let Some(v) = rt.look(&k1463) {
        return v;
    }
    rt.enter();
    let s1466 = zp::res(b0, &i.l[1]);
    let p1467 = zp::cat_path(a0, &i.k[2]);
    let hs1473 = rt.token(b1);
    let s1465 = {
      let mut acc1470 = zp::Acc::new();
      for (h1468, t1469) in zp::groups(&s1466) {
        rt.tick();
        let mut k1472 = rt.key(0xe9ee5afaf6bd077a);
        k1472.byte(h1468);
        k1472.space(rt, &t1469);
        k1472.path(&p1467);
        k1472.path(a1);
        k1472.path(a2);
        k1472.path(a3);
        k1472.hash(hs1473);
        let r1471 = match rt.look(&k1472) {
          Some(v) => v,
          None => {
            let mut k1529 = rt.key(0xf414d757e09b26c2);
            let hs1530 = rt.token(&t1469);
            k1529.hash(hs1530);
            k1529.path(&p1467);
            k1529.path(a1);
            k1529.path(a2);
            k1529.path(a3);
            k1529.hash(hs1473);
            let s1474 = match rt.look(&k1529) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1477 = zp::Acc::new();
                  for (h1475, t1476) in zp::groups(&t1469) {
                    rt.tick();
                    let mut k1479 = rt.key(0x0beb28a81f64d93d);
                    k1479.byte(h1475);
                    k1479.space(rt, &t1476);
                    k1479.path(&p1467);
                    k1479.path(a1);
                    k1479.path(a2);
                    k1479.path(a3);
                    k1479.hash(hs1473);
                    let r1478 = match rt.look(&k1479) {
                      Some(v) => v,
                      None => {
                        let mut k1527 = rt.key(0x69ac3fe5f706c0be);
                        let hs1528 = rt.token(&t1476);
                        k1527.hash(hs1528);
                        k1527.path(&p1467);
                        k1527.path(a1);
                        k1527.path(a2);
                        k1527.path(a3);
                        k1527.hash(hs1473);
                        let s1480 = match rt.look(&k1527) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1483 = zp::Acc::new();
                              for (h1481, t1482) in zp::groups(&t1476) {
                                rt.tick();
                                let mut k1485 = rt.key(0x9653c01a08f93f41);
                                k1485.byte(h1481);
                                k1485.space(rt, &t1482);
                                k1485.path(&p1467);
                                k1485.path(a1);
                                k1485.path(a2);
                                k1485.path(a3);
                                k1485.hash(hs1473);
                                let r1484 = match rt.look(&k1485) {
                                  Some(v) => v,
                                  None => {
                                    let mut k1525 = rt.key(0xcc3185cfa51698f8);
                                    let hs1526 = rt.token(&t1482);
                                    k1525.hash(hs1526);
                                    k1525.path(&p1467);
                                    k1525.path(a1);
                                    k1525.path(a2);
                                    k1525.path(a3);
                                    k1525.hash(hs1473);
                                    let s1486 = match rt.look(&k1525) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1489 = zp::Acc::new();
                                          for (h1487, t1488) in zp::groups(&t1482) {
                                            rt.tick();
                                            let mut k1491 = rt.key(0x33ce7a305ae96707);
                                            k1491.byte(h1487);
                                            k1491.space(rt, &t1488);
                                            k1491.path(&p1467);
                                            k1491.path(a1);
                                            k1491.path(a2);
                                            k1491.path(a3);
                                            k1491.hash(hs1473);
                                            let r1490 = match rt.look(&k1491) {
                                              Some(v) => v,
                                              None => {
                                                let mut k1523 = rt.key(0x749ca071037425a7);
                                                let hs1524 = rt.token(&t1488);
                                                k1523.hash(hs1524);
                                                k1523.path(&p1467);
                                                k1523.path(a1);
                                                k1523.path(a2);
                                                k1523.path(a3);
                                                k1523.hash(hs1473);
                                                let s1492 = match rt.look(&k1523) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1495 = zp::Acc::new();
                                                for (h1493, t1494) in zp::groups(&t1488) {
                                                rt.tick();
                                                let mut k1497 = rt.key(0x8b635f8efc8bda58);
                                                k1497.byte(h1493);
                                                k1497.space(rt, &t1494);
                                                k1497.path(&p1467);
                                                k1497.path(a1);
                                                k1497.path(a2);
                                                k1497.path(a3);
                                                k1497.hash(hs1473);
                                                let r1496 = match rt.look(&k1497) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1521 = rt.key(0x08202ffb534f591c);
                                                let hs1522 = rt.token(&t1494);
                                                k1521.hash(hs1522);
                                                k1521.path(&p1467);
                                                k1521.path(a1);
                                                k1521.path(a2);
                                                k1521.path(a3);
                                                k1521.hash(hs1473);
                                                let s1498 = match rt.look(&k1521) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1501 = zp::Acc::new();
                                                for (h1499, t1500) in zp::groups(&t1494) {
                                                rt.tick();
                                                let mut k1503 = rt.key(0xf7dfd004acb0a6e3);
                                                k1503.byte(h1499);
                                                k1503.space(rt, &t1500);
                                                k1503.path(&p1467);
                                                k1503.path(a1);
                                                k1503.path(a2);
                                                k1503.path(a3);
                                                k1503.hash(hs1473);
                                                let r1502 = match rt.look(&k1503) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1519 = rt.key(0x3cb081ce2fd19d37);
                                                let hs1520 = rt.token(&t1500);
                                                k1519.hash(hs1520);
                                                k1519.path(&p1467);
                                                k1519.path(a1);
                                                k1519.path(a2);
                                                k1519.path(a3);
                                                k1519.hash(hs1473);
                                                let s1504 = match rt.look(&k1519) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1507 = zp::Acc::new();
                                                for (h1505, t1506) in zp::groups(&t1500) {
                                                rt.tick();
                                                let mut k1509 = rt.key(0xc34f7e31d02e62c8);
                                                k1509.byte(h1505);
                                                k1509.space(rt, &t1506);
                                                k1509.path(&p1467);
                                                k1509.path(a1);
                                                k1509.path(a2);
                                                k1509.path(a3);
                                                k1509.hash(hs1473);
                                                let r1508 = match rt.look(&k1509) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1517 = rt.key(0xe06b2573b55a7c58);
                                                let hs1518 = rt.token(&t1506);
                                                k1517.hash(hs1518);
                                                k1517.path(&p1467);
                                                k1517.path(a1);
                                                k1517.path(a2);
                                                k1517.path(a3);
                                                k1517.hash(hs1473);
                                                let s1510 = match rt.look(&k1517) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1513 = zp::Acc::new();
                                                for (h1511, t1512) in zp::groups(&t1506) {
                                                rt.tick();
                                                let mut k1515 = rt.key(0x1f94da8c4aa583a7);
                                                k1515.byte(h1511);
                                                k1515.space(rt, &t1512);
                                                k1515.path(&p1467);
                                                k1515.path(a1);
                                                k1515.path(a2);
                                                k1515.path(a3);
                                                k1515.hash(hs1473);
                                                let r1514 = match rt.look(&k1515) {
                                                  Some(v) => v,
                                                  None => {
                                                let s1516 = r22(rt, i, &p1467, a1, a2, a3, &t1512, b1);
                                                let v = s1516;
                                                rt.keep(k1515, &v);
                                                v
                                                  }
                                                };
                                                acc1513.add(r1514);
                                                }
                                                acc1513.done()
                                                    };
                                                    rt.keep(k1517, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1510;
                                                rt.keep(k1509, &v);
                                                v
                                                  }
                                                };
                                                acc1507.add(r1508);
                                                }
                                                acc1507.done()
                                                    };
                                                    rt.keep(k1519, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1504;
                                                rt.keep(k1503, &v);
                                                v
                                                  }
                                                };
                                                acc1501.add(r1502);
                                                }
                                                acc1501.done()
                                                    };
                                                    rt.keep(k1521, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1498;
                                                rt.keep(k1497, &v);
                                                v
                                                  }
                                                };
                                                acc1495.add(r1496);
                                                }
                                                acc1495.done()
                                                    };
                                                    rt.keep(k1523, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1492;
                                                rt.keep(k1491, &v);
                                                v
                                              }
                                            };
                                            acc1489.add(r1490);
                                          }
                                          acc1489.done()
                                        };
                                        rt.keep(k1525, &v);
                                        v
                                      }
                                    };
                                    let v = s1486;
                                    rt.keep(k1485, &v);
                                    v
                                  }
                                };
                                acc1483.add(r1484);
                              }
                              acc1483.done()
                            };
                            rt.keep(k1527, &v);
                            v
                          }
                        };
                        let v = s1480;
                        rt.keep(k1479, &v);
                        v
                      }
                    };
                    acc1477.add(r1478);
                  }
                  acc1477.done()
                };
                rt.keep(k1529, &v);
                v
              }
            };
            let v = s1474;
            rt.keep(k1472, &v);
            v
          }
        };
        acc1470.add(r1471);
      }
      acc1470.done()
    };
    let s1532 = zp::raf(b0, &i.l[1]);
    let s1531 = {
      let mut acc1535 = zp::Acc::new();
      for (h1533, t1534) in zp::groups(&s1532) {
        rt.tick();
        let mut k1537 = rt.key(0xac83649eaf89f030);
        k1537.byte(h1533);
        k1537.space(rt, &t1534);
        k1537.path(a0);
        k1537.path(a1);
        k1537.path(a2);
        k1537.path(a3);
        k1537.hash(hs1473);
        let r1536 = match rt.look(&k1537) {
          Some(v) => v,
          None => {
            let hp1539 = [h1533];
            let mut k1609 = rt.key(0x7b490243e20c961c);
            let hs1610 = rt.token(&t1534);
            k1609.hash(hs1610);
            k1609.path(&hp1539);
            k1609.path(a0);
            k1609.path(a1);
            k1609.path(a2);
            k1609.path(a3);
            k1609.hash(hs1473);
            let s1538 = match rt.look(&k1609) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc1542 = zp::Acc::new();
                  for (h1540, t1541) in zp::groups(&t1534) {
                    rt.tick();
                    let mut k1544 = rt.key(0x84b6fdbc1df369e3);
                    k1544.byte(h1540);
                    k1544.space(rt, &t1541);
                    k1544.path(&hp1539);
                    k1544.path(a0);
                    k1544.path(a1);
                    k1544.path(a2);
                    k1544.path(a3);
                    k1544.hash(hs1473);
                    let r1543 = match rt.look(&k1544) {
                      Some(v) => v,
                      None => {
                        let hp1546 = [h1540];
                        let p1547 = zp::cat_path(&hp1539, &hp1546);
                        let mut k1607 = rt.key(0x862bc448eea32a7d);
                        let hs1608 = rt.token(&t1541);
                        k1607.hash(hs1608);
                        k1607.path(&p1547);
                        k1607.path(a0);
                        k1607.path(a1);
                        k1607.path(a2);
                        k1607.path(a3);
                        k1607.hash(hs1473);
                        let s1545 = match rt.look(&k1607) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1550 = zp::Acc::new();
                              for (h1548, t1549) in zp::groups(&t1541) {
                                rt.tick();
                                let mut k1552 = rt.key(0x79d43bb7115cd582);
                                k1552.byte(h1548);
                                k1552.space(rt, &t1549);
                                k1552.path(&p1547);
                                k1552.path(a0);
                                k1552.path(a1);
                                k1552.path(a2);
                                k1552.path(a3);
                                k1552.hash(hs1473);
                                let r1551 = match rt.look(&k1552) {
                                  Some(v) => v,
                                  None => {
                                    let hp1554 = [h1548];
                                    let p1555 = zp::cat_path(&p1547, &hp1554);
                                    let mut k1605 = rt.key(0x7b7df117bbc33950);
                                    let hs1606 = rt.token(&t1549);
                                    k1605.hash(hs1606);
                                    k1605.path(&p1555);
                                    k1605.path(a0);
                                    k1605.path(a1);
                                    k1605.path(a2);
                                    k1605.path(a3);
                                    k1605.hash(hs1473);
                                    let s1553 = match rt.look(&k1605) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1558 = zp::Acc::new();
                                          for (h1556, t1557) in zp::groups(&t1549) {
                                            rt.tick();
                                            let mut k1560 = rt.key(0x84820ee8443cc6af);
                                            k1560.byte(h1556);
                                            k1560.space(rt, &t1557);
                                            k1560.path(&p1555);
                                            k1560.path(a0);
                                            k1560.path(a1);
                                            k1560.path(a2);
                                            k1560.path(a3);
                                            k1560.hash(hs1473);
                                            let r1559 = match rt.look(&k1560) {
                                              Some(v) => v,
                                              None => {
                                                let hp1562 = [h1556];
                                                let p1563 = zp::cat_path(&p1555, &hp1562);
                                                let mut k1603 = rt.key(0x6f00c49803ed6097);
                                                let hs1604 = rt.token(&t1557);
                                                k1603.hash(hs1604);
                                                k1603.path(&p1563);
                                                k1603.path(a0);
                                                k1603.path(a1);
                                                k1603.path(a2);
                                                k1603.path(a3);
                                                k1603.hash(hs1473);
                                                let s1561 = match rt.look(&k1603) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1566 = zp::Acc::new();
                                                for (h1564, t1565) in zp::groups(&t1557) {
                                                rt.tick();
                                                let mut k1568 = rt.key(0x90ff3b67fc129f68);
                                                k1568.byte(h1564);
                                                k1568.space(rt, &t1565);
                                                k1568.path(&p1563);
                                                k1568.path(a0);
                                                k1568.path(a1);
                                                k1568.path(a2);
                                                k1568.path(a3);
                                                k1568.hash(hs1473);
                                                let r1567 = match rt.look(&k1568) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1570 = [h1564];
                                                let p1571 = zp::cat_path(&p1563, &hp1570);
                                                let mut k1601 = rt.key(0xd5b46508bf221716);
                                                let hs1602 = rt.token(&t1565);
                                                k1601.hash(hs1602);
                                                k1601.path(&p1571);
                                                k1601.path(a0);
                                                k1601.path(a1);
                                                k1601.path(a2);
                                                k1601.path(a3);
                                                k1601.hash(hs1473);
                                                let s1569 = match rt.look(&k1601) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1574 = zp::Acc::new();
                                                for (h1572, t1573) in zp::groups(&t1565) {
                                                rt.tick();
                                                let mut k1576 = rt.key(0x2a4b9af740dde8e9);
                                                k1576.byte(h1572);
                                                k1576.space(rt, &t1573);
                                                k1576.path(&p1571);
                                                k1576.path(a0);
                                                k1576.path(a1);
                                                k1576.path(a2);
                                                k1576.path(a3);
                                                k1576.hash(hs1473);
                                                let r1575 = match rt.look(&k1576) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1578 = [h1572];
                                                let p1579 = zp::cat_path(&p1571, &hp1578);
                                                let mut k1599 = rt.key(0x0ba9692bbf3fe751);
                                                let hs1600 = rt.token(&t1573);
                                                k1599.hash(hs1600);
                                                k1599.path(&p1579);
                                                k1599.path(a0);
                                                k1599.path(a1);
                                                k1599.path(a2);
                                                k1599.path(a3);
                                                k1599.hash(hs1473);
                                                let s1577 = match rt.look(&k1599) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1582 = zp::Acc::new();
                                                for (h1580, t1581) in zp::groups(&t1573) {
                                                rt.tick();
                                                let mut k1584 = rt.key(0xf45696d440c018ae);
                                                k1584.byte(h1580);
                                                k1584.space(rt, &t1581);
                                                k1584.path(&p1579);
                                                k1584.path(a0);
                                                k1584.path(a1);
                                                k1584.path(a2);
                                                k1584.path(a3);
                                                k1584.hash(hs1473);
                                                let r1583 = match rt.look(&k1584) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1586 = [h1580];
                                                let p1587 = zp::cat_path(&p1579, &hp1586);
                                                let mut k1597 = rt.key(0xbac56c8e4db3fd91);
                                                let hs1598 = rt.token(&t1581);
                                                k1597.hash(hs1598);
                                                k1597.path(&p1587);
                                                k1597.path(a0);
                                                k1597.path(a1);
                                                k1597.path(a2);
                                                k1597.path(a3);
                                                k1597.hash(hs1473);
                                                let s1585 = match rt.look(&k1597) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1590 = zp::Acc::new();
                                                for (h1588, t1589) in zp::groups(&t1581) {
                                                rt.tick();
                                                let mut k1592 = rt.key(0x453a9371b24c026e);
                                                k1592.byte(h1588);
                                                k1592.space(rt, &t1589);
                                                k1592.path(&p1587);
                                                k1592.path(a0);
                                                k1592.path(a1);
                                                k1592.path(a2);
                                                k1592.path(a3);
                                                k1592.hash(hs1473);
                                                let r1591 = match rt.look(&k1592) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp1593 = [h1588];
                                                let p1594 = zp::cat_path(&p1587, &hp1593);
                                                let p1595 = zp::cat_path(a0, &p1594);
                                                let s1596 = r21(rt, i, &p1595, a1, a2, a3, &t1589, b1);
                                                let v = s1596;
                                                rt.keep(k1592, &v);
                                                v
                                                  }
                                                };
                                                acc1590.add(r1591);
                                                }
                                                acc1590.done()
                                                    };
                                                    rt.keep(k1597, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1585;
                                                rt.keep(k1584, &v);
                                                v
                                                  }
                                                };
                                                acc1582.add(r1583);
                                                }
                                                acc1582.done()
                                                    };
                                                    rt.keep(k1599, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1577;
                                                rt.keep(k1576, &v);
                                                v
                                                  }
                                                };
                                                acc1574.add(r1575);
                                                }
                                                acc1574.done()
                                                    };
                                                    rt.keep(k1601, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1569;
                                                rt.keep(k1568, &v);
                                                v
                                                  }
                                                };
                                                acc1566.add(r1567);
                                                }
                                                acc1566.done()
                                                    };
                                                    rt.keep(k1603, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1561;
                                                rt.keep(k1560, &v);
                                                v
                                              }
                                            };
                                            acc1558.add(r1559);
                                          }
                                          acc1558.done()
                                        };
                                        rt.keep(k1605, &v);
                                        v
                                      }
                                    };
                                    let v = s1553;
                                    rt.keep(k1552, &v);
                                    v
                                  }
                                };
                                acc1550.add(r1551);
                              }
                              acc1550.done()
                            };
                            rt.keep(k1607, &v);
                            v
                          }
                        };
                        let v = s1545;
                        rt.keep(k1544, &v);
                        v
                      }
                    };
                    acc1542.add(r1543);
                  }
                  acc1542.done()
                };
                rt.keep(k1609, &v);
                v
              }
            };
            let v = s1538;
            rt.keep(k1537, &v);
            v
          }
        };
        acc1535.add(r1536);
      }
      acc1535.done()
    };
    let s1611 = zp::union(&s1465, &s1531);
    let res1464 = s1611;
    rt.leave();
    rt.keep(k1463, &res1464);
    res1464
}

fn r22(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k1612 = rt.key(23);
    k1612.path(a0);
    k1612.path(a1);
    k1612.path(a2);
    k1612.path(a3);
    k1612.space(rt, b0);
    k1612.space(rt, b1);
    if let Some(v) = rt.look(&k1612) {
        return v;
    }
    rt.enter();
    let s1614 = zp::unwrap(&i.l[0], &i.k[1]);
    let s1615 = r12(rt, i, &i.k[0], &i.k[1], a0, &s1614);
    let s1616 = zp::cat(&s1614, &s1614);
    let s1617 = zp::inter(&s1615, &s1616);
    let s1618 = zp::union(&s1617, b1);
    let p1619 = zp::cat_path(a1, a2);
    let p1620 = zp::cat_path(&p1619, a3);
    let s1621 = zp::wrap(&s1618, &p1620);
    let s1622 = zp::wrap(&s1621, a0);
    let res1613 = s1622;
    rt.leave();
    rt.keep(k1612, &res1613);
    res1613
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.l[0], &i.k[1]);
    let s2 = zp::sub(&s1, &zp::EMPTY);
    let s3 = r0(rt, i, &i.k[0], &s2);
    let s4 = r1(rt, i, &i.k[0], &s3);
    let s5 = r2(rt, i, &i.k[0], &s4);
    let s6 = r3(rt, i, &i.k[0], &s5);
    s6
}
// inputs: K 6, L 4, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "118e4ffad135e2d8bed4", run: p0::run, consts: 6, lits: 4, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
