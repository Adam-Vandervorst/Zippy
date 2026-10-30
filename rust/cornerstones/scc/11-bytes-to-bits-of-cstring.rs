// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key c2126914e8819a3579d4
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.1.1.0.0.1.0.1.0.1.1.0.0.1.0.0.0.1.1.0.0.1.1.1.0.1.1.0.0.1.0.1.0.0.0.0.0.0.0.0"
//   K[1] = ""
//   K[2] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"g", 12 paths
// value: 6 paths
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
    let s10 = zp::res(b0, &i.l[0]);
    let p16 = zp::cat_path(a0, &i.k[2]);
    let s9 = {
      let mut acc13 = zp::Acc::new();
      for (h11, t12) in zp::groups(&s10) {
        rt.tick();
        let mut k64 = rt.key(0xc7f810dd77ea7f89);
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
                let mut k62 = rt.key(0xe909ca4131d649f9);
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
                        let mut k60 = rt.key(0xa7b9115a32b29847);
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
                                let mut k58 = rt.key(0x00bf977340803293);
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
                                        let mut k56 = rt.key(0x770822d28668d9fc);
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
                                                let mut k54 = rt.key(0x1c1f04f6cdedbdab);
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
                                                let mut k52 = rt.key(0x0a274c64ad967100);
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
    let s67 = zp::raf(b0, &i.l[0]);
    let s66 = {
      let mut acc70 = zp::Acc::new();
      for (h68, t69) in zp::groups(&s67) {
        rt.tick();
        let hp73 = [h68];
        let mut k136 = rt.key(0x53dac9c960f4ce2f);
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
                let mut k134 = rt.key(0x54ad2baf2846a762);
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
                        let mut k132 = rt.key(0x81738584013a9d0b);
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
                                let mut k130 = rt.key(0x9ea16f5027dcc334);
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
                                        let mut k128 = rt.key(0x5d37499b05cb7379);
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
                                                let mut k126 = rt.key(0x2ca2217db8666266);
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
                                                let mut k124 = rt.key(0xca911e5a492745c7);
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
    let s142 = zp::res(b0, &i.l[0]);
    let p148 = zp::cat_path(a0, &i.k[2]);
    let s141 = {
      let mut acc145 = zp::Acc::new();
      for (h143, t144) in zp::groups(&s142) {
        rt.tick();
        let mut k196 = rt.key(0x69a58e22ecac41db);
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
                let mut k194 = rt.key(0xf53174a5caef01b4);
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
                        let mut k192 = rt.key(0x1f09a6b0025a25a3);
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
                                let mut k190 = rt.key(0xf51c963602cd5808);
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
                                        let mut k188 = rt.key(0x00193810954c07c3);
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
                                                let mut k186 = rt.key(0x0116ebd8d9e70834);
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
                                                let mut k184 = rt.key(0x3f6c25b254e9448a);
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
    let s199 = zp::raf(b0, &i.l[0]);
    let s198 = {
      let mut acc202 = zp::Acc::new();
      for (h200, t201) in zp::groups(&s199) {
        rt.tick();
        let hp205 = [h200];
        let mut k268 = rt.key(0x06d1da700326c1e9);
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
                let mut k266 = rt.key(0xda085b78a8bcf5af);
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
                        let mut k264 = rt.key(0x52616bac4d4d1c21);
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
                                let mut k262 = rt.key(0xe6feb1fd07a640cf);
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
                                        let mut k260 = rt.key(0x909c31e3dea8ec13);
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
                                                let mut k258 = rt.key(0xea60f6ca856f274d);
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
                                                let mut k256 = rt.key(0x66648945626b0885);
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
    let s274 = zp::res(b0, &i.l[0]);
    let p280 = zp::cat_path(a0, &i.k[2]);
    let s273 = {
      let mut acc277 = zp::Acc::new();
      for (h275, t276) in zp::groups(&s274) {
        rt.tick();
        let mut k328 = rt.key(0x84c28c567913d47b);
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
                let mut k326 = rt.key(0x7133266ae6e65d53);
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
                        let mut k324 = rt.key(0x0f5e11c9932e42c9);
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
                                let mut k322 = rt.key(0x8df613d6e78926fd);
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
                                        let mut k320 = rt.key(0x4e98aa73d3bcd28f);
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
                                                let mut k318 = rt.key(0x21a2f56a19ccc49f);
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
                                                let mut k316 = rt.key(0xf37a103c704922cd);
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
    let s331 = zp::raf(b0, &i.l[0]);
    let s330 = {
      let mut acc334 = zp::Acc::new();
      for (h332, t333) in zp::groups(&s331) {
        rt.tick();
        let hp337 = [h332];
        let mut k400 = rt.key(0x2ae5765e6e4a49de);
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
                let mut k398 = rt.key(0x0dc7c417cb8a2c2c);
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
                        let mut k396 = rt.key(0x68c9e3ae0bfafbb6);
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
                                let mut k394 = rt.key(0x1bafbf80661d1411);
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
                                        let mut k392 = rt.key(0x5561e1a338f6454c);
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
                                                let mut k390 = rt.key(0xd104f745b2e1583b);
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
                                                let mut k388 = rt.key(0x250ceb05d98dd102);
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

fn r3(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k403 = rt.key(4);
    k403.space(rt, b0);
    k403.space(rt, b1);
    k403.space(rt, b2);
    if let Some(v) = rt.look(&k403) {
        return v;
    }
    rt.enter();
    let s405 = zp::range(b2, 1, 2);
    let s406 = r7(rt, i, &i.k[1], &s405, b1, b0, b2);
    let res404 = s406;
    rt.leave();
    rt.keep(k403, &res404);
    res404
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k407 = rt.key(5);
    k407.path(a0);
    k407.space(rt, b0);
    if let Some(v) = rt.look(&k407) {
        return v;
    }
    rt.enter();
    let s409 = r8(rt, i, &i.k[1], a0, b0);
    let res408 = s409;
    rt.leave();
    rt.keep(k407, &res408);
    res408
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s412 = zp::single(a0);
    let res411 = s412;
    res411
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let s415 = zp::single(a0);
    let res414 = s415;
    res414
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k416 = rt.key(6);
    k416.path(a0);
    k416.space(rt, b0);
    k416.space(rt, b1);
    k416.space(rt, b2);
    k416.space(rt, b3);
    if let Some(v) = rt.look(&k416) {
        return v;
    }
    rt.enter();
    let s419 = zp::res(b0, &i.l[0]);
    let p420 = zp::cat_path(a0, &i.k[2]);
    let hs426 = rt.token(b1);
    let hs427 = rt.token(b2);
    let hs428 = rt.token(b3);
    let s418 = {
      let mut acc423 = zp::Acc::new();
      for (h421, t422) in zp::groups(&s419) {
        rt.tick();
        let mut k425 = rt.key(0x5a2d2f27219c260e);
        k425.byte(h421);
        k425.space(rt, &t422);
        k425.path(&p420);
        k425.hash(hs426);
        k425.hash(hs427);
        k425.hash(hs428);
        let r424 = match rt.look(&k425) {
          Some(v) => v,
          None => {
            let mut k484 = rt.key(0x417145062eddc4b8);
            let hs485 = rt.token(&t422);
            k484.hash(hs485);
            k484.path(&p420);
            k484.hash(hs426);
            k484.hash(hs427);
            k484.hash(hs428);
            let s429 = match rt.look(&k484) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc432 = zp::Acc::new();
                  for (h430, t431) in zp::groups(&t422) {
                    rt.tick();
                    let mut k434 = rt.key(0xbe8ebaf9d1223b47);
                    k434.byte(h430);
                    k434.space(rt, &t431);
                    k434.path(&p420);
                    k434.hash(hs426);
                    k434.hash(hs427);
                    k434.hash(hs428);
                    let r433 = match rt.look(&k434) {
                      Some(v) => v,
                      None => {
                        let mut k482 = rt.key(0xdb98b1e5b74c134f);
                        let hs483 = rt.token(&t431);
                        k482.hash(hs483);
                        k482.path(&p420);
                        k482.hash(hs426);
                        k482.hash(hs427);
                        k482.hash(hs428);
                        let s435 = match rt.look(&k482) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc438 = zp::Acc::new();
                              for (h436, t437) in zp::groups(&t431) {
                                rt.tick();
                                let mut k440 = rt.key(0x24674e1a48b3ecb0);
                                k440.byte(h436);
                                k440.space(rt, &t437);
                                k440.path(&p420);
                                k440.hash(hs426);
                                k440.hash(hs427);
                                k440.hash(hs428);
                                let r439 = match rt.look(&k440) {
                                  Some(v) => v,
                                  None => {
                                    let mut k480 = rt.key(0xa704d375395d535c);
                                    let hs481 = rt.token(&t437);
                                    k480.hash(hs481);
                                    k480.path(&p420);
                                    k480.hash(hs426);
                                    k480.hash(hs427);
                                    k480.hash(hs428);
                                    let s441 = match rt.look(&k480) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc444 = zp::Acc::new();
                                          for (h442, t443) in zp::groups(&t437) {
                                            rt.tick();
                                            let mut k446 = rt.key(0x58fb2c8ac6a2aca3);
                                            k446.byte(h442);
                                            k446.space(rt, &t443);
                                            k446.path(&p420);
                                            k446.hash(hs426);
                                            k446.hash(hs427);
                                            k446.hash(hs428);
                                            let r445 = match rt.look(&k446) {
                                              Some(v) => v,
                                              None => {
                                                let mut k478 = rt.key(0x21a7f020c2d9d9bf);
                                                let hs479 = rt.token(&t443);
                                                k478.hash(hs479);
                                                k478.path(&p420);
                                                k478.hash(hs426);
                                                k478.hash(hs427);
                                                k478.hash(hs428);
                                                let s447 = match rt.look(&k478) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc450 = zp::Acc::new();
                                                for (h448, t449) in zp::groups(&t443) {
                                                rt.tick();
                                                let mut k452 = rt.key(0xde580fdf3d262640);
                                                k452.byte(h448);
                                                k452.space(rt, &t449);
                                                k452.path(&p420);
                                                k452.hash(hs426);
                                                k452.hash(hs427);
                                                k452.hash(hs428);
                                                let r451 = match rt.look(&k452) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k476 = rt.key(0x4e4e37086fd23fd8);
                                                let hs477 = rt.token(&t449);
                                                k476.hash(hs477);
                                                k476.path(&p420);
                                                k476.hash(hs426);
                                                k476.hash(hs427);
                                                k476.hash(hs428);
                                                let s453 = match rt.look(&k476) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc456 = zp::Acc::new();
                                                for (h454, t455) in zp::groups(&t449) {
                                                rt.tick();
                                                let mut k458 = rt.key(0xb1b1c8f7902dc027);
                                                k458.byte(h454);
                                                k458.space(rt, &t455);
                                                k458.path(&p420);
                                                k458.hash(hs426);
                                                k458.hash(hs427);
                                                k458.hash(hs428);
                                                let r457 = match rt.look(&k458) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k474 = rt.key(0xf2e0974911a26387);
                                                let hs475 = rt.token(&t455);
                                                k474.hash(hs475);
                                                k474.path(&p420);
                                                k474.hash(hs426);
                                                k474.hash(hs427);
                                                k474.hash(hs428);
                                                let s459 = match rt.look(&k474) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc462 = zp::Acc::new();
                                                for (h460, t461) in zp::groups(&t455) {
                                                rt.tick();
                                                let mut k464 = rt.key(0x0d1f68b6ee5d9c78);
                                                k464.byte(h460);
                                                k464.space(rt, &t461);
                                                k464.path(&p420);
                                                k464.hash(hs426);
                                                k464.hash(hs427);
                                                k464.hash(hs428);
                                                let r463 = match rt.look(&k464) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k472 = rt.key(0xb6035487af6f472c);
                                                let hs473 = rt.token(&t461);
                                                k472.hash(hs473);
                                                k472.path(&p420);
                                                k472.hash(hs426);
                                                k472.hash(hs427);
                                                k472.hash(hs428);
                                                let s465 = match rt.look(&k472) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc468 = zp::Acc::new();
                                                for (h466, t467) in zp::groups(&t461) {
                                                rt.tick();
                                                let mut k470 = rt.key(0x49fcab785090b8d3);
                                                k470.byte(h466);
                                                k470.space(rt, &t467);
                                                k470.path(&p420);
                                                k470.hash(hs426);
                                                k470.hash(hs427);
                                                k470.hash(hs428);
                                                let r469 = match rt.look(&k470) {
                                                  Some(v) => v,
                                                  None => {
                                                let s471 = r9(rt, i, &p420, &t467, b1, b2, b3);
                                                let v = s471;
                                                rt.keep(k470, &v);
                                                v
                                                  }
                                                };
                                                acc468.add(r469);
                                                }
                                                acc468.done()
                                                    };
                                                    rt.keep(k472, &v);
                                                    v
                                                  }
                                                };
                                                let v = s465;
                                                rt.keep(k464, &v);
                                                v
                                                  }
                                                };
                                                acc462.add(r463);
                                                }
                                                acc462.done()
                                                    };
                                                    rt.keep(k474, &v);
                                                    v
                                                  }
                                                };
                                                let v = s459;
                                                rt.keep(k458, &v);
                                                v
                                                  }
                                                };
                                                acc456.add(r457);
                                                }
                                                acc456.done()
                                                    };
                                                    rt.keep(k476, &v);
                                                    v
                                                  }
                                                };
                                                let v = s453;
                                                rt.keep(k452, &v);
                                                v
                                                  }
                                                };
                                                acc450.add(r451);
                                                }
                                                acc450.done()
                                                    };
                                                    rt.keep(k478, &v);
                                                    v
                                                  }
                                                };
                                                let v = s447;
                                                rt.keep(k446, &v);
                                                v
                                              }
                                            };
                                            acc444.add(r445);
                                          }
                                          acc444.done()
                                        };
                                        rt.keep(k480, &v);
                                        v
                                      }
                                    };
                                    let v = s441;
                                    rt.keep(k440, &v);
                                    v
                                  }
                                };
                                acc438.add(r439);
                              }
                              acc438.done()
                            };
                            rt.keep(k482, &v);
                            v
                          }
                        };
                        let v = s435;
                        rt.keep(k434, &v);
                        v
                      }
                    };
                    acc432.add(r433);
                  }
                  acc432.done()
                };
                rt.keep(k484, &v);
                v
              }
            };
            let v = s429;
            rt.keep(k425, &v);
            v
          }
        };
        acc423.add(r424);
      }
      acc423.done()
    };
    let s487 = zp::raf(b0, &i.l[0]);
    let s486 = {
      let mut acc490 = zp::Acc::new();
      for (h488, t489) in zp::groups(&s487) {
        rt.tick();
        let mut k492 = rt.key(0x1a266c99d0c33761);
        k492.byte(h488);
        k492.space(rt, &t489);
        k492.path(a0);
        k492.hash(hs426);
        k492.hash(hs427);
        k492.hash(hs428);
        let r491 = match rt.look(&k492) {
          Some(v) => v,
          None => {
            let hp494 = [h488];
            let mut k564 = rt.key(0x52d0a32db67ff652);
            let hs565 = rt.token(&t489);
            k564.hash(hs565);
            k564.path(&hp494);
            k564.path(a0);
            k564.hash(hs426);
            k564.hash(hs427);
            k564.hash(hs428);
            let s493 = match rt.look(&k564) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc497 = zp::Acc::new();
                  for (h495, t496) in zp::groups(&t489) {
                    rt.tick();
                    let mut k499 = rt.key(0xad2f5cd2498009ad);
                    k499.byte(h495);
                    k499.space(rt, &t496);
                    k499.path(&hp494);
                    k499.path(a0);
                    k499.hash(hs426);
                    k499.hash(hs427);
                    k499.hash(hs428);
                    let r498 = match rt.look(&k499) {
                      Some(v) => v,
                      None => {
                        let hp501 = [h495];
                        let p502 = zp::cat_path(&hp494, &hp501);
                        let mut k562 = rt.key(0x884739c3e77996aa);
                        let hs563 = rt.token(&t496);
                        k562.hash(hs563);
                        k562.path(&p502);
                        k562.path(a0);
                        k562.hash(hs426);
                        k562.hash(hs427);
                        k562.hash(hs428);
                        let s500 = match rt.look(&k562) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc505 = zp::Acc::new();
                              for (h503, t504) in zp::groups(&t496) {
                                rt.tick();
                                let mut k507 = rt.key(0x77b8c63c18866955);
                                k507.byte(h503);
                                k507.space(rt, &t504);
                                k507.path(&p502);
                                k507.path(a0);
                                k507.hash(hs426);
                                k507.hash(hs427);
                                k507.hash(hs428);
                                let r506 = match rt.look(&k507) {
                                  Some(v) => v,
                                  None => {
                                    let hp509 = [h503];
                                    let p510 = zp::cat_path(&p502, &hp509);
                                    let mut k560 = rt.key(0x160c7cc5c0979732);
                                    let hs561 = rt.token(&t504);
                                    k560.hash(hs561);
                                    k560.path(&p510);
                                    k560.path(a0);
                                    k560.hash(hs426);
                                    k560.hash(hs427);
                                    k560.hash(hs428);
                                    let s508 = match rt.look(&k560) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc513 = zp::Acc::new();
                                          for (h511, t512) in zp::groups(&t504) {
                                            rt.tick();
                                            let mut k515 = rt.key(0xe9f3833a3f6868cd);
                                            k515.byte(h511);
                                            k515.space(rt, &t512);
                                            k515.path(&p510);
                                            k515.path(a0);
                                            k515.hash(hs426);
                                            k515.hash(hs427);
                                            k515.hash(hs428);
                                            let r514 = match rt.look(&k515) {
                                              Some(v) => v,
                                              None => {
                                                let hp517 = [h511];
                                                let p518 = zp::cat_path(&p510, &hp517);
                                                let mut k558 = rt.key(0x38d6a005656a9498);
                                                let hs559 = rt.token(&t512);
                                                k558.hash(hs559);
                                                k558.path(&p518);
                                                k558.path(a0);
                                                k558.hash(hs426);
                                                k558.hash(hs427);
                                                k558.hash(hs428);
                                                let s516 = match rt.look(&k558) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc521 = zp::Acc::new();
                                                for (h519, t520) in zp::groups(&t512) {
                                                rt.tick();
                                                let mut k523 = rt.key(0xc7295ffa9a956b67);
                                                k523.byte(h519);
                                                k523.space(rt, &t520);
                                                k523.path(&p518);
                                                k523.path(a0);
                                                k523.hash(hs426);
                                                k523.hash(hs427);
                                                k523.hash(hs428);
                                                let r522 = match rt.look(&k523) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp525 = [h519];
                                                let p526 = zp::cat_path(&p518, &hp525);
                                                let mut k556 = rt.key(0x5f93db709ab42374);
                                                let hs557 = rt.token(&t520);
                                                k556.hash(hs557);
                                                k556.path(&p526);
                                                k556.path(a0);
                                                k556.hash(hs426);
                                                k556.hash(hs427);
                                                k556.hash(hs428);
                                                let s524 = match rt.look(&k556) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc529 = zp::Acc::new();
                                                for (h527, t528) in zp::groups(&t520) {
                                                rt.tick();
                                                let mut k531 = rt.key(0xa06c248f654bdc8b);
                                                k531.byte(h527);
                                                k531.space(rt, &t528);
                                                k531.path(&p526);
                                                k531.path(a0);
                                                k531.hash(hs426);
                                                k531.hash(hs427);
                                                k531.hash(hs428);
                                                let r530 = match rt.look(&k531) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp533 = [h527];
                                                let p534 = zp::cat_path(&p526, &hp533);
                                                let mut k554 = rt.key(0x71eba678869897c6);
                                                let hs555 = rt.token(&t528);
                                                k554.hash(hs555);
                                                k554.path(&p534);
                                                k554.path(a0);
                                                k554.hash(hs426);
                                                k554.hash(hs427);
                                                k554.hash(hs428);
                                                let s532 = match rt.look(&k554) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc537 = zp::Acc::new();
                                                for (h535, t536) in zp::groups(&t528) {
                                                rt.tick();
                                                let mut k539 = rt.key(0x8e14598779676839);
                                                k539.byte(h535);
                                                k539.space(rt, &t536);
                                                k539.path(&p534);
                                                k539.path(a0);
                                                k539.hash(hs426);
                                                k539.hash(hs427);
                                                k539.hash(hs428);
                                                let r538 = match rt.look(&k539) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp541 = [h535];
                                                let p542 = zp::cat_path(&p534, &hp541);
                                                let mut k552 = rt.key(0x5f3a9b23f1592536);
                                                let hs553 = rt.token(&t536);
                                                k552.hash(hs553);
                                                k552.path(&p542);
                                                k552.path(a0);
                                                k552.hash(hs426);
                                                k552.hash(hs427);
                                                k552.hash(hs428);
                                                let s540 = match rt.look(&k552) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc545 = zp::Acc::new();
                                                for (h543, t544) in zp::groups(&t536) {
                                                rt.tick();
                                                let mut k547 = rt.key(0xa0c564dc0ea6dac9);
                                                k547.byte(h543);
                                                k547.space(rt, &t544);
                                                k547.path(&p542);
                                                k547.path(a0);
                                                k547.hash(hs426);
                                                k547.hash(hs427);
                                                k547.hash(hs428);
                                                let r546 = match rt.look(&k547) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp548 = [h543];
                                                let p549 = zp::cat_path(&p542, &hp548);
                                                let p550 = zp::cat_path(a0, &p549);
                                                let s551 = r7(rt, i, &p550, &t544, b1, b2, b3);
                                                let v = s551;
                                                rt.keep(k547, &v);
                                                v
                                                  }
                                                };
                                                acc545.add(r546);
                                                }
                                                acc545.done()
                                                    };
                                                    rt.keep(k552, &v);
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
                                                    rt.keep(k554, &v);
                                                    v
                                                  }
                                                };
                                                let v = s532;
                                                rt.keep(k531, &v);
                                                v
                                                  }
                                                };
                                                acc529.add(r530);
                                                }
                                                acc529.done()
                                                    };
                                                    rt.keep(k556, &v);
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
                                                    rt.keep(k558, &v);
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
                                        rt.keep(k560, &v);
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
                            rt.keep(k562, &v);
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
                rt.keep(k564, &v);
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
    let s566 = zp::union(&s418, &s486);
    let res417 = s566;
    rt.leave();
    rt.keep(k416, &res417);
    res417
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k567 = rt.key(7);
    k567.path(a0);
    k567.path(a1);
    k567.space(rt, b0);
    if let Some(v) = rt.look(&k567) {
        return v;
    }
    rt.enter();
    let s570 = zp::res(b0, &i.l[0]);
    let p576 = zp::cat_path(a0, &i.k[2]);
    let s569 = {
      let mut acc573 = zp::Acc::new();
      for (h571, t572) in zp::groups(&s570) {
        rt.tick();
        let mut k624 = rt.key(0xf3ca3e964facaaf5);
        let hs625 = rt.token(&t572);
        k624.hash(hs625);
        k624.path(&p576);
        k624.path(a1);
        let s575 = match rt.look(&k624) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc579 = zp::Acc::new();
              for (h577, t578) in zp::groups(&t572) {
                rt.tick();
                let mut k622 = rt.key(0x8e8569e2a32eea2b);
                let hs623 = rt.token(&t578);
                k622.hash(hs623);
                k622.path(&p576);
                k622.path(a1);
                let s581 = match rt.look(&k622) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc584 = zp::Acc::new();
                      for (h582, t583) in zp::groups(&t578) {
                        rt.tick();
                        let mut k620 = rt.key(0x42b1fdaa9a79f3ff);
                        let hs621 = rt.token(&t583);
                        k620.hash(hs621);
                        k620.path(&p576);
                        k620.path(a1);
                        let s586 = match rt.look(&k620) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc589 = zp::Acc::new();
                              for (h587, t588) in zp::groups(&t583) {
                                rt.tick();
                                let mut k618 = rt.key(0x9c57fde355468311);
                                let hs619 = rt.token(&t588);
                                k618.hash(hs619);
                                k618.path(&p576);
                                k618.path(a1);
                                let s591 = match rt.look(&k618) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc594 = zp::Acc::new();
                                      for (h592, t593) in zp::groups(&t588) {
                                        rt.tick();
                                        let mut k616 = rt.key(0x2fa9414c851ff081);
                                        let hs617 = rt.token(&t593);
                                        k616.hash(hs617);
                                        k616.path(&p576);
                                        k616.path(a1);
                                        let s596 = match rt.look(&k616) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc599 = zp::Acc::new();
                                              for (h597, t598) in zp::groups(&t593) {
                                                rt.tick();
                                                let mut k614 = rt.key(0x07d8aab66cb023ef);
                                                let hs615 = rt.token(&t598);
                                                k614.hash(hs615);
                                                k614.path(&p576);
                                                k614.path(a1);
                                                let s601 = match rt.look(&k614) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc604 = zp::Acc::new();
                                                for (h602, t603) in zp::groups(&t598) {
                                                rt.tick();
                                                let mut k612 = rt.key(0x16cb17b777f5cbc2);
                                                let hs613 = rt.token(&t603);
                                                k612.hash(hs613);
                                                k612.path(&p576);
                                                k612.path(a1);
                                                let s606 = match rt.look(&k612) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc609 = zp::Acc::new();
                                                for (h607, t608) in zp::groups(&t603) {
                                                rt.tick();
                                                let s611 = r10(rt, i, &p576, a1, &t608);
                                                acc609.add(s611);
                                                }
                                                acc609.done()
                                                    };
                                                    rt.keep(k612, &v);
                                                    v
                                                  }
                                                };
                                                acc604.add(s606);
                                                }
                                                acc604.done()
                                                    };
                                                    rt.keep(k614, &v);
                                                    v
                                                  }
                                                };
                                                acc599.add(s601);
                                              }
                                              acc599.done()
                                            };
                                            rt.keep(k616, &v);
                                            v
                                          }
                                        };
                                        acc594.add(s596);
                                      }
                                      acc594.done()
                                    };
                                    rt.keep(k618, &v);
                                    v
                                  }
                                };
                                acc589.add(s591);
                              }
                              acc589.done()
                            };
                            rt.keep(k620, &v);
                            v
                          }
                        };
                        acc584.add(s586);
                      }
                      acc584.done()
                    };
                    rt.keep(k622, &v);
                    v
                  }
                };
                acc579.add(s581);
              }
              acc579.done()
            };
            rt.keep(k624, &v);
            v
          }
        };
        acc573.add(s575);
      }
      acc573.done()
    };
    let s627 = zp::raf(b0, &i.l[0]);
    let s626 = {
      let mut acc630 = zp::Acc::new();
      for (h628, t629) in zp::groups(&s627) {
        rt.tick();
        let hp633 = [h628];
        let mut k696 = rt.key(0x427f1cfd5964a314);
        let hs697 = rt.token(&t629);
        k696.hash(hs697);
        k696.path(&hp633);
        k696.path(a0);
        k696.path(a1);
        let s632 = match rt.look(&k696) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc636 = zp::Acc::new();
              for (h634, t635) in zp::groups(&t629) {
                rt.tick();
                let hp639 = [h634];
                let p640 = zp::cat_path(&hp633, &hp639);
                let mut k694 = rt.key(0x0456bd48e38fb725);
                let hs695 = rt.token(&t635);
                k694.hash(hs695);
                k694.path(&p640);
                k694.path(a0);
                k694.path(a1);
                let s638 = match rt.look(&k694) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc643 = zp::Acc::new();
                      for (h641, t642) in zp::groups(&t635) {
                        rt.tick();
                        let hp646 = [h641];
                        let p647 = zp::cat_path(&p640, &hp646);
                        let mut k692 = rt.key(0x27f4d3c050b54608);
                        let hs693 = rt.token(&t642);
                        k692.hash(hs693);
                        k692.path(&p647);
                        k692.path(a0);
                        k692.path(a1);
                        let s645 = match rt.look(&k692) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc650 = zp::Acc::new();
                              for (h648, t649) in zp::groups(&t642) {
                                rt.tick();
                                let hp653 = [h648];
                                let p654 = zp::cat_path(&p647, &hp653);
                                let mut k690 = rt.key(0x749d1947de5e04af);
                                let hs691 = rt.token(&t649);
                                k690.hash(hs691);
                                k690.path(&p654);
                                k690.path(a0);
                                k690.path(a1);
                                let s652 = match rt.look(&k690) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc657 = zp::Acc::new();
                                      for (h655, t656) in zp::groups(&t649) {
                                        rt.tick();
                                        let hp660 = [h655];
                                        let p661 = zp::cat_path(&p654, &hp660);
                                        let mut k688 = rt.key(0x2aa5c2f7278498de);
                                        let hs689 = rt.token(&t656);
                                        k688.hash(hs689);
                                        k688.path(&p661);
                                        k688.path(a0);
                                        k688.path(a1);
                                        let s659 = match rt.look(&k688) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc664 = zp::Acc::new();
                                              for (h662, t663) in zp::groups(&t656) {
                                                rt.tick();
                                                let hp667 = [h662];
                                                let p668 = zp::cat_path(&p661, &hp667);
                                                let mut k686 = rt.key(0xd0f6fad1c5fd799f);
                                                let hs687 = rt.token(&t663);
                                                k686.hash(hs687);
                                                k686.path(&p668);
                                                k686.path(a0);
                                                k686.path(a1);
                                                let s666 = match rt.look(&k686) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc671 = zp::Acc::new();
                                                for (h669, t670) in zp::groups(&t663) {
                                                rt.tick();
                                                let hp674 = [h669];
                                                let p675 = zp::cat_path(&p668, &hp674);
                                                let mut k684 = rt.key(0xd688c96f890a188c);
                                                let hs685 = rt.token(&t670);
                                                k684.hash(hs685);
                                                k684.path(&p675);
                                                k684.path(a0);
                                                k684.path(a1);
                                                let s673 = match rt.look(&k684) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc678 = zp::Acc::new();
                                                for (h676, t677) in zp::groups(&t670) {
                                                rt.tick();
                                                let hp680 = [h676];
                                                let p681 = zp::cat_path(&p675, &hp680);
                                                let p682 = zp::cat_path(a0, &p681);
                                                let s683 = r8(rt, i, &p682, a1, &t677);
                                                acc678.add(s683);
                                                }
                                                acc678.done()
                                                    };
                                                    rt.keep(k684, &v);
                                                    v
                                                  }
                                                };
                                                acc671.add(s673);
                                                }
                                                acc671.done()
                                                    };
                                                    rt.keep(k686, &v);
                                                    v
                                                  }
                                                };
                                                acc664.add(s666);
                                              }
                                              acc664.done()
                                            };
                                            rt.keep(k688, &v);
                                            v
                                          }
                                        };
                                        acc657.add(s659);
                                      }
                                      acc657.done()
                                    };
                                    rt.keep(k690, &v);
                                    v
                                  }
                                };
                                acc650.add(s652);
                              }
                              acc650.done()
                            };
                            rt.keep(k692, &v);
                            v
                          }
                        };
                        acc643.add(s645);
                      }
                      acc643.done()
                    };
                    rt.keep(k694, &v);
                    v
                  }
                };
                acc636.add(s638);
              }
              acc636.done()
            };
            rt.keep(k696, &v);
            v
          }
        };
        acc630.add(s632);
      }
      acc630.done()
    };
    let s698 = zp::union(&s569, &s626);
    let res568 = s698;
    rt.leave();
    rt.keep(k567, &res568);
    res568
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let mut k699 = rt.key(8);
    k699.path(a0);
    k699.space(rt, b0);
    k699.space(rt, b1);
    k699.space(rt, b2);
    k699.space(rt, b3);
    if let Some(v) = rt.look(&k699) {
        return v;
    }
    rt.enter();
    let s702 = zp::single(a0);
    let s701 = {
      let mut cur703 = s702.clone();
      loop {
        rt.tick();
        let step704 = {
          let s705 = zp::inter(&cur703, b3);
          let s706 = zp::inter(&cur703, b3);
          let s707 = zp::res(b2, &s706);
          let s708 = r11(rt, i, &s707);
          let s709 = zp::inter(&s708, b3);
          let s710 = zp::union(&s705, &s709);
          s710
        };
        if !zp::grow(&mut cur703, step704) {
          break;
        }
      }
      cur703
    };
    let s711 = {
      let mut cur712 = s702.clone();
      loop {
        rt.tick();
        let step713 = {
          let s714 = zp::inter(&cur712, b3);
          let s715 = zp::inter(&cur712, b3);
          let s716 = zp::res(b1, &s715);
          let s717 = r11(rt, i, &s716);
          let s718 = zp::inter(&s717, b3);
          let s719 = zp::union(&s714, &s718);
          s719
        };
        if !zp::grow(&mut cur712, step713) {
          break;
        }
      }
      cur712
    };
    let s720 = zp::inter(&s701, &s711);
    let s721 = zp::sub(&s720, &s702);
    let s722 = zp::wrap(&s721, a0);
    let s723 = zp::sub(&s701, &s711);
    let s724 = r3(rt, i, b2, b1, &s723);
    let s725 = zp::sub(&s711, &s701);
    let s726 = r3(rt, i, b2, b1, &s725);
    let s727 = zp::sub(b3, &s701);
    let s728 = zp::sub(&s727, &s711);
    let s729 = r3(rt, i, b2, b1, &s728);
    let s730 = zp::union_all(&[&s722, &s724, &s726, &s729]);
    let res700 = s730;
    rt.leave();
    rt.keep(k699, &res700);
    res700
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let p733 = zp::cat_path(a0, a1);
    let s734 = zp::single(&p733);
    let res732 = s734;
    res732
}

fn r11(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k735 = rt.key(9);
    k735.space(rt, b0);
    if let Some(v) = rt.look(&k735) {
        return v;
    }
    rt.enter();
    let s738 = zp::res(b0, &i.l[0]);
    let s737 = {
      let mut acc741 = zp::Acc::new();
      for (h739, t740) in zp::groups(&s738) {
        rt.tick();
        let mut k784 = rt.key(0x078ab62733f55db4);
        let hs785 = rt.token(&t740);
        k784.hash(hs785);
        let s743 = match rt.look(&k784) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc746 = zp::Acc::new();
              for (h744, t745) in zp::groups(&t740) {
                rt.tick();
                let mut k782 = rt.key(0x85d0a6d8447d4a81);
                let hs783 = rt.token(&t745);
                k782.hash(hs783);
                let s748 = match rt.look(&k782) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc751 = zp::Acc::new();
                      for (h749, t750) in zp::groups(&t745) {
                        rt.tick();
                        let mut k780 = rt.key(0x5d104576d5f87f75);
                        let hs781 = rt.token(&t750);
                        k780.hash(hs781);
                        let s753 = match rt.look(&k780) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc756 = zp::Acc::new();
                              for (h754, t755) in zp::groups(&t750) {
                                rt.tick();
                                let mut k778 = rt.key(0xa0b505ff94bc6983);
                                let hs779 = rt.token(&t755);
                                k778.hash(hs779);
                                let s758 = match rt.look(&k778) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc761 = zp::Acc::new();
                                      for (h759, t760) in zp::groups(&t755) {
                                        rt.tick();
                                        let mut k776 = rt.key(0x592efd91fa73c00b);
                                        let hs777 = rt.token(&t760);
                                        k776.hash(hs777);
                                        let s763 = match rt.look(&k776) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc766 = zp::Acc::new();
                                              for (h764, t765) in zp::groups(&t760) {
                                                rt.tick();
                                                let mut k774 = rt.key(0x05bf308422e1cded);
                                                let hs775 = rt.token(&t765);
                                                k774.hash(hs775);
                                                let s768 = match rt.look(&k774) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc771 = zp::Acc::new();
                                                for (h769, t770) in zp::groups(&t765) {
                                                rt.tick();
                                                let s773 = zp::tails_union(&t770);
                                                acc771.add(s773);
                                                }
                                                acc771.done()
                                                    };
                                                    rt.keep(k774, &v);
                                                    v
                                                  }
                                                };
                                                acc766.add(s768);
                                              }
                                              acc766.done()
                                            };
                                            rt.keep(k776, &v);
                                            v
                                          }
                                        };
                                        acc761.add(s763);
                                      }
                                      acc761.done()
                                    };
                                    rt.keep(k778, &v);
                                    v
                                  }
                                };
                                acc756.add(s758);
                              }
                              acc756.done()
                            };
                            rt.keep(k780, &v);
                            v
                          }
                        };
                        acc751.add(s753);
                      }
                      acc751.done()
                    };
                    rt.keep(k782, &v);
                    v
                  }
                };
                acc746.add(s748);
              }
              acc746.done()
            };
            rt.keep(k784, &v);
            v
          }
        };
        acc741.add(s743);
      }
      acc741.done()
    };
    let s787 = zp::raf(b0, &i.l[0]);
    let s786 = {
      let mut acc790 = zp::Acc::new();
      for (h788, t789) in zp::groups(&s787) {
        rt.tick();
        let mut k840 = rt.key(0x1455180792b7931a);
        let hs841 = rt.token(&t789);
        k840.hash(hs841);
        let s792 = match rt.look(&k840) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc795 = zp::Acc::new();
              for (h793, t794) in zp::groups(&t789) {
                rt.tick();
                let mut k838 = rt.key(0xc08d596da118c9bd);
                let hs839 = rt.token(&t794);
                k838.hash(hs839);
                let s797 = match rt.look(&k838) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc800 = zp::Acc::new();
                      for (h798, t799) in zp::groups(&t794) {
                        rt.tick();
                        let mut k836 = rt.key(0x61f8b1712cca04b6);
                        let hs837 = rt.token(&t799);
                        k836.hash(hs837);
                        let s802 = match rt.look(&k836) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc805 = zp::Acc::new();
                              for (h803, t804) in zp::groups(&t799) {
                                rt.tick();
                                let mut k834 = rt.key(0x509aedd0625227e5);
                                let hs835 = rt.token(&t804);
                                k834.hash(hs835);
                                let s807 = match rt.look(&k834) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc810 = zp::Acc::new();
                                      for (h808, t809) in zp::groups(&t804) {
                                        rt.tick();
                                        let mut k832 = rt.key(0x71171e464474b3aa);
                                        let hs833 = rt.token(&t809);
                                        k832.hash(hs833);
                                        let s812 = match rt.look(&k832) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc815 = zp::Acc::new();
                                              for (h813, t814) in zp::groups(&t809) {
                                                rt.tick();
                                                let mut k830 = rt.key(0xe24dfb863b7b18f4);
                                                let hs831 = rt.token(&t814);
                                                k830.hash(hs831);
                                                let s817 = match rt.look(&k830) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc820 = zp::Acc::new();
                                                for (h818, t819) in zp::groups(&t814) {
                                                rt.tick();
                                                let mut k828 = rt.key(0xbb4dae8261a5b51c);
                                                let hs829 = rt.token(&t819);
                                                k828.hash(hs829);
                                                let s822 = match rt.look(&k828) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc825 = zp::Acc::new();
                                                for (h823, t824) in zp::groups(&t819) {
                                                rt.tick();
                                                let s827 = r11(rt, i, &t824);
                                                acc825.add(s827);
                                                }
                                                acc825.done()
                                                    };
                                                    rt.keep(k828, &v);
                                                    v
                                                  }
                                                };
                                                acc820.add(s822);
                                                }
                                                acc820.done()
                                                    };
                                                    rt.keep(k830, &v);
                                                    v
                                                  }
                                                };
                                                acc815.add(s817);
                                              }
                                              acc815.done()
                                            };
                                            rt.keep(k832, &v);
                                            v
                                          }
                                        };
                                        acc810.add(s812);
                                      }
                                      acc810.done()
                                    };
                                    rt.keep(k834, &v);
                                    v
                                  }
                                };
                                acc805.add(s807);
                              }
                              acc805.done()
                            };
                            rt.keep(k836, &v);
                            v
                          }
                        };
                        acc800.add(s802);
                      }
                      acc800.done()
                    };
                    rt.keep(k838, &v);
                    v
                  }
                };
                acc795.add(s797);
              }
              acc795.done()
            };
            rt.keep(k840, &v);
            v
          }
        };
        acc790.add(s792);
      }
      acc790.done()
    };
    let s842 = zp::union(&s737, &s786);
    let res736 = s842;
    rt.leave();
    rt.keep(k735, &res736);
    res736
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[0]);
    let s2 = r0(rt, i, &i.k[1], &s1);
    let s3 = r1(rt, i, &i.k[1], &s1);
    let s4 = r2(rt, i, &i.k[1], &s2);
    let s5 = zp::union(&s3, &s4);
    let s6 = r3(rt, i, &s1, &s2, &s5);
    s6
}
// inputs: K 3, L 1, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "c2126914e8819a3579d4", run: p0::run, consts: 3, lits: 1, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
