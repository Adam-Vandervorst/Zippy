// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 5283f32038fc286ca1cd
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.0.0.0.0.1.1.0.1.1.0.0.1.0.1.0.1.1.0.1.1.0.0.0.1.1.0.1.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 6 paths
//   L[2] = a literal, 7 paths
//   L[3] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k7 = rt.key(1);
    k7.path(a0);
    k7.space(rt, b0);
    k7.space(rt, b1);
    if let Some(v) = rt.look(&k7) {
        return v;
    }
    rt.enter();
    let s10 = zp::res(b0, &i.l[0]);
    let p11 = zp::cat_path(a0, &i.k[2]);
    let hs17 = rt.token(b1);
    let s9 = {
      let mut acc14 = zp::Acc::new();
      for (h12, t13) in zp::groups(&s10) {
        rt.tick();
        let mut k16 = rt.key(0x17fc558561a66724);
        k16.byte(h12);
        k16.space(rt, &t13);
        k16.path(&p11);
        k16.hash(hs17);
        let r15 = match rt.look(&k16) {
          Some(v) => v,
          None => {
            let mut k73 = rt.key(0x79fa53f7380347c6);
            let hs74 = rt.token(&t13);
            k73.hash(hs74);
            k73.path(&p11);
            k73.hash(hs17);
            let s18 = match rt.look(&k73) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc21 = zp::Acc::new();
                  for (h19, t20) in zp::groups(&t13) {
                    rt.tick();
                    let mut k23 = rt.key(0x8605ac08c7fcb839);
                    k23.byte(h19);
                    k23.space(rt, &t20);
                    k23.path(&p11);
                    k23.hash(hs17);
                    let r22 = match rt.look(&k23) {
                      Some(v) => v,
                      None => {
                        let mut k71 = rt.key(0xbb1b00f972772bf3);
                        let hs72 = rt.token(&t20);
                        k71.hash(hs72);
                        k71.path(&p11);
                        k71.hash(hs17);
                        let s24 = match rt.look(&k71) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc27 = zp::Acc::new();
                              for (h25, t26) in zp::groups(&t20) {
                                rt.tick();
                                let mut k29 = rt.key(0x44e4ff068d88d40c);
                                k29.byte(h25);
                                k29.space(rt, &t26);
                                k29.path(&p11);
                                k29.hash(hs17);
                                let r28 = match rt.look(&k29) {
                                  Some(v) => v,
                                  None => {
                                    let mut k69 = rt.key(0x2650f1413c81f786);
                                    let hs70 = rt.token(&t26);
                                    k69.hash(hs70);
                                    k69.path(&p11);
                                    k69.hash(hs17);
                                    let s30 = match rt.look(&k69) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc33 = zp::Acc::new();
                                          for (h31, t32) in zp::groups(&t26) {
                                            rt.tick();
                                            let mut k35 = rt.key(0xd9af0ebec37e0879);
                                            k35.byte(h31);
                                            k35.space(rt, &t32);
                                            k35.path(&p11);
                                            k35.hash(hs17);
                                            let r34 = match rt.look(&k35) {
                                              Some(v) => v,
                                              None => {
                                                let mut k67 = rt.key(0xcfbe7692e80f1adf);
                                                let hs68 = rt.token(&t32);
                                                k67.hash(hs68);
                                                k67.path(&p11);
                                                k67.hash(hs17);
                                                let s36 = match rt.look(&k67) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc39 = zp::Acc::new();
                                                for (h37, t38) in zp::groups(&t32) {
                                                rt.tick();
                                                let mut k41 = rt.key(0x3041896d17f0e520);
                                                k41.byte(h37);
                                                k41.space(rt, &t38);
                                                k41.path(&p11);
                                                k41.hash(hs17);
                                                let r40 = match rt.look(&k41) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k65 = rt.key(0x2efe2e97975c16de);
                                                let hs66 = rt.token(&t38);
                                                k65.hash(hs66);
                                                k65.path(&p11);
                                                k65.hash(hs17);
                                                let s42 = match rt.look(&k65) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc45 = zp::Acc::new();
                                                for (h43, t44) in zp::groups(&t38) {
                                                rt.tick();
                                                let mut k47 = rt.key(0xd101d16868a3e921);
                                                k47.byte(h43);
                                                k47.space(rt, &t44);
                                                k47.path(&p11);
                                                k47.hash(hs17);
                                                let r46 = match rt.look(&k47) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k63 = rt.key(0xeb58dfb2050fdce3);
                                                let hs64 = rt.token(&t44);
                                                k63.hash(hs64);
                                                k63.path(&p11);
                                                k63.hash(hs17);
                                                let s48 = match rt.look(&k63) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc51 = zp::Acc::new();
                                                for (h49, t50) in zp::groups(&t44) {
                                                rt.tick();
                                                let mut k53 = rt.key(0x14a7204dfaf0231c);
                                                k53.byte(h49);
                                                k53.space(rt, &t50);
                                                k53.path(&p11);
                                                k53.hash(hs17);
                                                let r52 = match rt.look(&k53) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k61 = rt.key(0xb083a28a1528f715);
                                                let hs62 = rt.token(&t50);
                                                k61.hash(hs62);
                                                k61.path(&p11);
                                                k61.hash(hs17);
                                                let s54 = match rt.look(&k61) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc57 = zp::Acc::new();
                                                for (h55, t56) in zp::groups(&t50) {
                                                rt.tick();
                                                let mut k59 = rt.key(0x4f7c5d75ead708ea);
                                                k59.byte(h55);
                                                k59.space(rt, &t56);
                                                k59.path(&p11);
                                                k59.hash(hs17);
                                                let r58 = match rt.look(&k59) {
                                                  Some(v) => v,
                                                  None => {
                                                let s60 = r3(rt, i, &p11, &t56, b1);
                                                let v = s60;
                                                rt.keep(k59, &v);
                                                v
                                                  }
                                                };
                                                acc57.add(r58);
                                                }
                                                acc57.done()
                                                    };
                                                    rt.keep(k61, &v);
                                                    v
                                                  }
                                                };
                                                let v = s54;
                                                rt.keep(k53, &v);
                                                v
                                                  }
                                                };
                                                acc51.add(r52);
                                                }
                                                acc51.done()
                                                    };
                                                    rt.keep(k63, &v);
                                                    v
                                                  }
                                                };
                                                let v = s48;
                                                rt.keep(k47, &v);
                                                v
                                                  }
                                                };
                                                acc45.add(r46);
                                                }
                                                acc45.done()
                                                    };
                                                    rt.keep(k65, &v);
                                                    v
                                                  }
                                                };
                                                let v = s42;
                                                rt.keep(k41, &v);
                                                v
                                                  }
                                                };
                                                acc39.add(r40);
                                                }
                                                acc39.done()
                                                    };
                                                    rt.keep(k67, &v);
                                                    v
                                                  }
                                                };
                                                let v = s36;
                                                rt.keep(k35, &v);
                                                v
                                              }
                                            };
                                            acc33.add(r34);
                                          }
                                          acc33.done()
                                        };
                                        rt.keep(k69, &v);
                                        v
                                      }
                                    };
                                    let v = s30;
                                    rt.keep(k29, &v);
                                    v
                                  }
                                };
                                acc27.add(r28);
                              }
                              acc27.done()
                            };
                            rt.keep(k71, &v);
                            v
                          }
                        };
                        let v = s24;
                        rt.keep(k23, &v);
                        v
                      }
                    };
                    acc21.add(r22);
                  }
                  acc21.done()
                };
                rt.keep(k73, &v);
                v
              }
            };
            let v = s18;
            rt.keep(k16, &v);
            v
          }
        };
        acc14.add(r15);
      }
      acc14.done()
    };
    let s76 = zp::raf(b0, &i.l[0]);
    let s75 = {
      let mut acc79 = zp::Acc::new();
      for (h77, t78) in zp::groups(&s76) {
        rt.tick();
        let mut k81 = rt.key(0xaad4c3285b18e157);
        k81.byte(h77);
        k81.space(rt, &t78);
        k81.path(a0);
        k81.hash(hs17);
        let r80 = match rt.look(&k81) {
          Some(v) => v,
          None => {
            let hp83 = [h77];
            let mut k153 = rt.key(0xea4fd8b858050a09);
            let hs154 = rt.token(&t78);
            k153.hash(hs154);
            k153.path(&hp83);
            k153.path(a0);
            k153.hash(hs17);
            let s82 = match rt.look(&k153) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc86 = zp::Acc::new();
                  for (h84, t85) in zp::groups(&t78) {
                    rt.tick();
                    let mut k88 = rt.key(0x15b02747a7faf5f6);
                    k88.byte(h84);
                    k88.space(rt, &t85);
                    k88.path(&hp83);
                    k88.path(a0);
                    k88.hash(hs17);
                    let r87 = match rt.look(&k88) {
                      Some(v) => v,
                      None => {
                        let hp90 = [h84];
                        let p91 = zp::cat_path(&hp83, &hp90);
                        let mut k151 = rt.key(0x2e4c6291b8cd70b9);
                        let hs152 = rt.token(&t85);
                        k151.hash(hs152);
                        k151.path(&p91);
                        k151.path(a0);
                        k151.hash(hs17);
                        let s89 = match rt.look(&k151) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc94 = zp::Acc::new();
                              for (h92, t93) in zp::groups(&t85) {
                                rt.tick();
                                let mut k96 = rt.key(0xd1b39d6e47328f46);
                                k96.byte(h92);
                                k96.space(rt, &t93);
                                k96.path(&p91);
                                k96.path(a0);
                                k96.hash(hs17);
                                let r95 = match rt.look(&k96) {
                                  Some(v) => v,
                                  None => {
                                    let hp98 = [h92];
                                    let p99 = zp::cat_path(&p91, &hp98);
                                    let mut k149 = rt.key(0x2ece7790739310c9);
                                    let hs150 = rt.token(&t93);
                                    k149.hash(hs150);
                                    k149.path(&p99);
                                    k149.path(a0);
                                    k149.hash(hs17);
                                    let s97 = match rt.look(&k149) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc102 = zp::Acc::new();
                                          for (h100, t101) in zp::groups(&t93) {
                                            rt.tick();
                                            let mut k104 = rt.key(0xd131886f8c6cef36);
                                            k104.byte(h100);
                                            k104.space(rt, &t101);
                                            k104.path(&p99);
                                            k104.path(a0);
                                            k104.hash(hs17);
                                            let r103 = match rt.look(&k104) {
                                              Some(v) => v,
                                              None => {
                                                let hp106 = [h100];
                                                let p107 = zp::cat_path(&p99, &hp106);
                                                let mut k147 = rt.key(0xde693aeb65f9f5e7);
                                                let hs148 = rt.token(&t101);
                                                k147.hash(hs148);
                                                k147.path(&p107);
                                                k147.path(a0);
                                                k147.hash(hs17);
                                                let s105 = match rt.look(&k147) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc110 = zp::Acc::new();
                                                for (h108, t109) in zp::groups(&t101) {
                                                rt.tick();
                                                let mut k112 = rt.key(0x2196c5149a060a18);
                                                k112.byte(h108);
                                                k112.space(rt, &t109);
                                                k112.path(&p107);
                                                k112.path(a0);
                                                k112.hash(hs17);
                                                let r111 = match rt.look(&k112) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp114 = [h108];
                                                let p115 = zp::cat_path(&p107, &hp114);
                                                let mut k145 = rt.key(0x0a22a1cbed549b4b);
                                                let hs146 = rt.token(&t109);
                                                k145.hash(hs146);
                                                k145.path(&p115);
                                                k145.path(a0);
                                                k145.hash(hs17);
                                                let s113 = match rt.look(&k145) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc118 = zp::Acc::new();
                                                for (h116, t117) in zp::groups(&t109) {
                                                rt.tick();
                                                let mut k120 = rt.key(0xf5dd5e3412ab64b4);
                                                k120.byte(h116);
                                                k120.space(rt, &t117);
                                                k120.path(&p115);
                                                k120.path(a0);
                                                k120.hash(hs17);
                                                let r119 = match rt.look(&k120) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp122 = [h116];
                                                let p123 = zp::cat_path(&p115, &hp122);
                                                let mut k143 = rt.key(0x6a9f033c27649d55);
                                                let hs144 = rt.token(&t117);
                                                k143.hash(hs144);
                                                k143.path(&p123);
                                                k143.path(a0);
                                                k143.hash(hs17);
                                                let s121 = match rt.look(&k143) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc126 = zp::Acc::new();
                                                for (h124, t125) in zp::groups(&t117) {
                                                rt.tick();
                                                let mut k128 = rt.key(0x9560fcc3d89b62aa);
                                                k128.byte(h124);
                                                k128.space(rt, &t125);
                                                k128.path(&p123);
                                                k128.path(a0);
                                                k128.hash(hs17);
                                                let r127 = match rt.look(&k128) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp130 = [h124];
                                                let p131 = zp::cat_path(&p123, &hp130);
                                                let mut k141 = rt.key(0xff64b2ecb510573b);
                                                let hs142 = rt.token(&t125);
                                                k141.hash(hs142);
                                                k141.path(&p131);
                                                k141.path(a0);
                                                k141.hash(hs17);
                                                let s129 = match rt.look(&k141) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc134 = zp::Acc::new();
                                                for (h132, t133) in zp::groups(&t125) {
                                                rt.tick();
                                                let mut k136 = rt.key(0x009b4d134aefa8c4);
                                                k136.byte(h132);
                                                k136.space(rt, &t133);
                                                k136.path(&p131);
                                                k136.path(a0);
                                                k136.hash(hs17);
                                                let r135 = match rt.look(&k136) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp137 = [h132];
                                                let p138 = zp::cat_path(&p131, &hp137);
                                                let p139 = zp::cat_path(a0, &p138);
                                                let s140 = r0(rt, i, &p139, &t133, b1);
                                                let v = s140;
                                                rt.keep(k136, &v);
                                                v
                                                  }
                                                };
                                                acc134.add(r135);
                                                }
                                                acc134.done()
                                                    };
                                                    rt.keep(k141, &v);
                                                    v
                                                  }
                                                };
                                                let v = s129;
                                                rt.keep(k128, &v);
                                                v
                                                  }
                                                };
                                                acc126.add(r127);
                                                }
                                                acc126.done()
                                                    };
                                                    rt.keep(k143, &v);
                                                    v
                                                  }
                                                };
                                                let v = s121;
                                                rt.keep(k120, &v);
                                                v
                                                  }
                                                };
                                                acc118.add(r119);
                                                }
                                                acc118.done()
                                                    };
                                                    rt.keep(k145, &v);
                                                    v
                                                  }
                                                };
                                                let v = s113;
                                                rt.keep(k112, &v);
                                                v
                                                  }
                                                };
                                                acc110.add(r111);
                                                }
                                                acc110.done()
                                                    };
                                                    rt.keep(k147, &v);
                                                    v
                                                  }
                                                };
                                                let v = s105;
                                                rt.keep(k104, &v);
                                                v
                                              }
                                            };
                                            acc102.add(r103);
                                          }
                                          acc102.done()
                                        };
                                        rt.keep(k149, &v);
                                        v
                                      }
                                    };
                                    let v = s97;
                                    rt.keep(k96, &v);
                                    v
                                  }
                                };
                                acc94.add(r95);
                              }
                              acc94.done()
                            };
                            rt.keep(k151, &v);
                            v
                          }
                        };
                        let v = s89;
                        rt.keep(k88, &v);
                        v
                      }
                    };
                    acc86.add(r87);
                  }
                  acc86.done()
                };
                rt.keep(k153, &v);
                v
              }
            };
            let v = s82;
            rt.keep(k81, &v);
            v
          }
        };
        acc79.add(r80);
      }
      acc79.done()
    };
    let s155 = zp::union(&s9, &s75);
    let res8 = s155;
    rt.leave();
    rt.keep(k7, &res8);
    res8
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k156 = rt.key(2);
    k156.path(a0);
    k156.space(rt, b0);
    if let Some(v) = rt.look(&k156) {
        return v;
    }
    rt.enter();
    let s159 = zp::res(b0, &i.l[0]);
    let p165 = zp::cat_path(a0, &i.k[2]);
    let s158 = {
      let mut acc162 = zp::Acc::new();
      for (h160, t161) in zp::groups(&s159) {
        rt.tick();
        let mut k213 = rt.key(0xc7ba9c24502ee288);
        let hs214 = rt.token(&t161);
        k213.hash(hs214);
        k213.path(&p165);
        let s164 = match rt.look(&k213) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc168 = zp::Acc::new();
              for (h166, t167) in zp::groups(&t161) {
                rt.tick();
                let mut k211 = rt.key(0xc4932bf5e9008476);
                let hs212 = rt.token(&t167);
                k211.hash(hs212);
                k211.path(&p165);
                let s170 = match rt.look(&k211) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc173 = zp::Acc::new();
                      for (h171, t172) in zp::groups(&t167) {
                        rt.tick();
                        let mut k209 = rt.key(0x2194cae95b67af52);
                        let hs210 = rt.token(&t172);
                        k209.hash(hs210);
                        k209.path(&p165);
                        let s175 = match rt.look(&k209) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc178 = zp::Acc::new();
                              for (h176, t177) in zp::groups(&t172) {
                                rt.tick();
                                let mut k207 = rt.key(0x8f3b23ad1ffe7abc);
                                let hs208 = rt.token(&t177);
                                k207.hash(hs208);
                                k207.path(&p165);
                                let s180 = match rt.look(&k207) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc183 = zp::Acc::new();
                                      for (h181, t182) in zp::groups(&t177) {
                                        rt.tick();
                                        let mut k205 = rt.key(0xa4926a7974c8b8d4);
                                        let hs206 = rt.token(&t182);
                                        k205.hash(hs206);
                                        k205.path(&p165);
                                        let s185 = match rt.look(&k205) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc188 = zp::Acc::new();
                                              for (h186, t187) in zp::groups(&t182) {
                                                rt.tick();
                                                let mut k203 = rt.key(0x31185506b372e63a);
                                                let hs204 = rt.token(&t187);
                                                k203.hash(hs204);
                                                k203.path(&p165);
                                                let s190 = match rt.look(&k203) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc193 = zp::Acc::new();
                                                for (h191, t192) in zp::groups(&t187) {
                                                rt.tick();
                                                let mut k201 = rt.key(0x7daacc626fcf7a0e);
                                                let hs202 = rt.token(&t192);
                                                k201.hash(hs202);
                                                k201.path(&p165);
                                                let s195 = match rt.look(&k201) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc198 = zp::Acc::new();
                                                for (h196, t197) in zp::groups(&t192) {
                                                rt.tick();
                                                let s200 = r4(rt, i, &p165, &t197);
                                                acc198.add(s200);
                                                }
                                                acc198.done()
                                                    };
                                                    rt.keep(k201, &v);
                                                    v
                                                  }
                                                };
                                                acc193.add(s195);
                                                }
                                                acc193.done()
                                                    };
                                                    rt.keep(k203, &v);
                                                    v
                                                  }
                                                };
                                                acc188.add(s190);
                                              }
                                              acc188.done()
                                            };
                                            rt.keep(k205, &v);
                                            v
                                          }
                                        };
                                        acc183.add(s185);
                                      }
                                      acc183.done()
                                    };
                                    rt.keep(k207, &v);
                                    v
                                  }
                                };
                                acc178.add(s180);
                              }
                              acc178.done()
                            };
                            rt.keep(k209, &v);
                            v
                          }
                        };
                        acc173.add(s175);
                      }
                      acc173.done()
                    };
                    rt.keep(k211, &v);
                    v
                  }
                };
                acc168.add(s170);
              }
              acc168.done()
            };
            rt.keep(k213, &v);
            v
          }
        };
        acc162.add(s164);
      }
      acc162.done()
    };
    let s216 = zp::raf(b0, &i.l[0]);
    let s215 = {
      let mut acc219 = zp::Acc::new();
      for (h217, t218) in zp::groups(&s216) {
        rt.tick();
        let hp222 = [h217];
        let mut k285 = rt.key(0x07d15bc3ca68b519);
        let hs286 = rt.token(&t218);
        k285.hash(hs286);
        k285.path(&hp222);
        k285.path(a0);
        let s221 = match rt.look(&k285) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc225 = zp::Acc::new();
              for (h223, t224) in zp::groups(&t218) {
                rt.tick();
                let hp228 = [h223];
                let p229 = zp::cat_path(&hp222, &hp228);
                let mut k283 = rt.key(0x9d0a807d860fd846);
                let hs284 = rt.token(&t224);
                k283.hash(hs284);
                k283.path(&p229);
                k283.path(a0);
                let s227 = match rt.look(&k283) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc232 = zp::Acc::new();
                      for (h230, t231) in zp::groups(&t224) {
                        rt.tick();
                        let hp235 = [h230];
                        let p236 = zp::cat_path(&p229, &hp235);
                        let mut k281 = rt.key(0xd6c6ac1a9af74fbd);
                        let hs282 = rt.token(&t231);
                        k281.hash(hs282);
                        k281.path(&p236);
                        k281.path(a0);
                        let s234 = match rt.look(&k281) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc239 = zp::Acc::new();
                              for (h237, t238) in zp::groups(&t231) {
                                rt.tick();
                                let hp242 = [h237];
                                let p243 = zp::cat_path(&p236, &hp242);
                                let mut k279 = rt.key(0x634a34a841f910f0);
                                let hs280 = rt.token(&t238);
                                k279.hash(hs280);
                                k279.path(&p243);
                                k279.path(a0);
                                let s241 = match rt.look(&k279) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc246 = zp::Acc::new();
                                      for (h244, t245) in zp::groups(&t238) {
                                        rt.tick();
                                        let hp249 = [h244];
                                        let p250 = zp::cat_path(&p243, &hp249);
                                        let mut k277 = rt.key(0xfdbf42eb65193133);
                                        let hs278 = rt.token(&t245);
                                        k277.hash(hs278);
                                        k277.path(&p250);
                                        k277.path(a0);
                                        let s248 = match rt.look(&k277) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc253 = zp::Acc::new();
                                              for (h251, t252) in zp::groups(&t245) {
                                                rt.tick();
                                                let hp256 = [h251];
                                                let p257 = zp::cat_path(&p250, &hp256);
                                                let mut k275 = rt.key(0x9064c79ac67306ba);
                                                let hs276 = rt.token(&t252);
                                                k275.hash(hs276);
                                                k275.path(&p257);
                                                k275.path(a0);
                                                let s255 = match rt.look(&k275) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc260 = zp::Acc::new();
                                                for (h258, t259) in zp::groups(&t252) {
                                                rt.tick();
                                                let hp263 = [h258];
                                                let p264 = zp::cat_path(&p257, &hp263);
                                                let mut k273 = rt.key(0x672d5fb118706fc9);
                                                let hs274 = rt.token(&t259);
                                                k273.hash(hs274);
                                                k273.path(&p264);
                                                k273.path(a0);
                                                let s262 = match rt.look(&k273) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc267 = zp::Acc::new();
                                                for (h265, t266) in zp::groups(&t259) {
                                                rt.tick();
                                                let hp269 = [h265];
                                                let p270 = zp::cat_path(&p264, &hp269);
                                                let p271 = zp::cat_path(a0, &p270);
                                                let s272 = r1(rt, i, &p271, &t266);
                                                acc267.add(s272);
                                                }
                                                acc267.done()
                                                    };
                                                    rt.keep(k273, &v);
                                                    v
                                                  }
                                                };
                                                acc260.add(s262);
                                                }
                                                acc260.done()
                                                    };
                                                    rt.keep(k275, &v);
                                                    v
                                                  }
                                                };
                                                acc253.add(s255);
                                              }
                                              acc253.done()
                                            };
                                            rt.keep(k277, &v);
                                            v
                                          }
                                        };
                                        acc246.add(s248);
                                      }
                                      acc246.done()
                                    };
                                    rt.keep(k279, &v);
                                    v
                                  }
                                };
                                acc239.add(s241);
                              }
                              acc239.done()
                            };
                            rt.keep(k281, &v);
                            v
                          }
                        };
                        acc232.add(s234);
                      }
                      acc232.done()
                    };
                    rt.keep(k283, &v);
                    v
                  }
                };
                acc225.add(s227);
              }
              acc225.done()
            };
            rt.keep(k285, &v);
            v
          }
        };
        acc219.add(s221);
      }
      acc219.done()
    };
    let s287 = zp::union(&s158, &s215);
    let res157 = s287;
    rt.leave();
    rt.keep(k156, &res157);
    res157
}

fn r2(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k288 = rt.key(3);
    k288.path(a0);
    k288.space(rt, b0);
    k288.space(rt, b1);
    if let Some(v) = rt.look(&k288) {
        return v;
    }
    rt.enter();
    let s291 = zp::res(b0, &i.l[0]);
    let p292 = zp::cat_path(a0, &i.k[2]);
    let hs298 = rt.token(b1);
    let s290 = {
      let mut acc295 = zp::Acc::new();
      for (h293, t294) in zp::groups(&s291) {
        rt.tick();
        let mut k297 = rt.key(0xe4360c15a97af3dd);
        k297.byte(h293);
        k297.space(rt, &t294);
        k297.path(&p292);
        k297.hash(hs298);
        let r296 = match rt.look(&k297) {
          Some(v) => v,
          None => {
            let mut k354 = rt.key(0x3f85496ece295c9e);
            let hs355 = rt.token(&t294);
            k354.hash(hs355);
            k354.path(&p292);
            k354.hash(hs298);
            let s299 = match rt.look(&k354) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc302 = zp::Acc::new();
                  for (h300, t301) in zp::groups(&t294) {
                    rt.tick();
                    let mut k304 = rt.key(0xc07ab69131d6a361);
                    k304.byte(h300);
                    k304.space(rt, &t301);
                    k304.path(&p292);
                    k304.hash(hs298);
                    let r303 = match rt.look(&k304) {
                      Some(v) => v,
                      None => {
                        let mut k352 = rt.key(0x2d60cf2bdb664d54);
                        let hs353 = rt.token(&t301);
                        k352.hash(hs353);
                        k352.path(&p292);
                        k352.hash(hs298);
                        let s305 = match rt.look(&k352) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc308 = zp::Acc::new();
                              for (h306, t307) in zp::groups(&t301) {
                                rt.tick();
                                let mut k310 = rt.key(0xd29f30d42499b2ab);
                                k310.byte(h306);
                                k310.space(rt, &t307);
                                k310.path(&p292);
                                k310.hash(hs298);
                                let r309 = match rt.look(&k310) {
                                  Some(v) => v,
                                  None => {
                                    let mut k350 = rt.key(0x56a1e3e1a5b8854f);
                                    let hs351 = rt.token(&t307);
                                    k350.hash(hs351);
                                    k350.path(&p292);
                                    k350.hash(hs298);
                                    let s311 = match rt.look(&k350) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc314 = zp::Acc::new();
                                          for (h312, t313) in zp::groups(&t307) {
                                            rt.tick();
                                            let mut k316 = rt.key(0xa95e1c1e5a477ab0);
                                            k316.byte(h312);
                                            k316.space(rt, &t313);
                                            k316.path(&p292);
                                            k316.hash(hs298);
                                            let r315 = match rt.look(&k316) {
                                              Some(v) => v,
                                              None => {
                                                let mut k348 = rt.key(0x82ae16efc1357dd0);
                                                let hs349 = rt.token(&t313);
                                                k348.hash(hs349);
                                                k348.path(&p292);
                                                k348.hash(hs298);
                                                let s317 = match rt.look(&k348) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc320 = zp::Acc::new();
                                                for (h318, t319) in zp::groups(&t313) {
                                                rt.tick();
                                                let mut k322 = rt.key(0x7d51e9103eca822f);
                                                k322.byte(h318);
                                                k322.space(rt, &t319);
                                                k322.path(&p292);
                                                k322.hash(hs298);
                                                let r321 = match rt.look(&k322) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k346 = rt.key(0x4c35d31b04d311b7);
                                                let hs347 = rt.token(&t319);
                                                k346.hash(hs347);
                                                k346.path(&p292);
                                                k346.hash(hs298);
                                                let s323 = match rt.look(&k346) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc326 = zp::Acc::new();
                                                for (h324, t325) in zp::groups(&t319) {
                                                rt.tick();
                                                let mut k328 = rt.key(0xb3ca2ce4fb2cee48);
                                                k328.byte(h324);
                                                k328.space(rt, &t325);
                                                k328.path(&p292);
                                                k328.hash(hs298);
                                                let r327 = match rt.look(&k328) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k344 = rt.key(0xaabb17fa9480bc64);
                                                let hs345 = rt.token(&t325);
                                                k344.hash(hs345);
                                                k344.path(&p292);
                                                k344.hash(hs298);
                                                let s329 = match rt.look(&k344) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc332 = zp::Acc::new();
                                                for (h330, t331) in zp::groups(&t325) {
                                                rt.tick();
                                                let mut k334 = rt.key(0x5544e8056b7f439b);
                                                k334.byte(h330);
                                                k334.space(rt, &t331);
                                                k334.path(&p292);
                                                k334.hash(hs298);
                                                let r333 = match rt.look(&k334) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k342 = rt.key(0x77ea8a4498a759b7);
                                                let hs343 = rt.token(&t331);
                                                k342.hash(hs343);
                                                k342.path(&p292);
                                                k342.hash(hs298);
                                                let s335 = match rt.look(&k342) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc338 = zp::Acc::new();
                                                for (h336, t337) in zp::groups(&t331) {
                                                rt.tick();
                                                let mut k340 = rt.key(0x881575bb6758a648);
                                                k340.byte(h336);
                                                k340.space(rt, &t337);
                                                k340.path(&p292);
                                                k340.hash(hs298);
                                                let r339 = match rt.look(&k340) {
                                                  Some(v) => v,
                                                  None => {
                                                let s341 = r5(rt, i, &p292, &t337, b1);
                                                let v = s341;
                                                rt.keep(k340, &v);
                                                v
                                                  }
                                                };
                                                acc338.add(r339);
                                                }
                                                acc338.done()
                                                    };
                                                    rt.keep(k342, &v);
                                                    v
                                                  }
                                                };
                                                let v = s335;
                                                rt.keep(k334, &v);
                                                v
                                                  }
                                                };
                                                acc332.add(r333);
                                                }
                                                acc332.done()
                                                    };
                                                    rt.keep(k344, &v);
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
                                                    rt.keep(k346, &v);
                                                    v
                                                  }
                                                };
                                                let v = s323;
                                                rt.keep(k322, &v);
                                                v
                                                  }
                                                };
                                                acc320.add(r321);
                                                }
                                                acc320.done()
                                                    };
                                                    rt.keep(k348, &v);
                                                    v
                                                  }
                                                };
                                                let v = s317;
                                                rt.keep(k316, &v);
                                                v
                                              }
                                            };
                                            acc314.add(r315);
                                          }
                                          acc314.done()
                                        };
                                        rt.keep(k350, &v);
                                        v
                                      }
                                    };
                                    let v = s311;
                                    rt.keep(k310, &v);
                                    v
                                  }
                                };
                                acc308.add(r309);
                              }
                              acc308.done()
                            };
                            rt.keep(k352, &v);
                            v
                          }
                        };
                        let v = s305;
                        rt.keep(k304, &v);
                        v
                      }
                    };
                    acc302.add(r303);
                  }
                  acc302.done()
                };
                rt.keep(k354, &v);
                v
              }
            };
            let v = s299;
            rt.keep(k297, &v);
            v
          }
        };
        acc295.add(r296);
      }
      acc295.done()
    };
    let s357 = zp::raf(b0, &i.l[0]);
    let s356 = {
      let mut acc360 = zp::Acc::new();
      for (h358, t359) in zp::groups(&s357) {
        rt.tick();
        let mut k362 = rt.key(0xea8cfa44e8ce5162);
        k362.byte(h358);
        k362.space(rt, &t359);
        k362.path(a0);
        k362.hash(hs298);
        let r361 = match rt.look(&k362) {
          Some(v) => v,
          None => {
            let hp364 = [h358];
            let mut k434 = rt.key(0xb682f1069410a049);
            let hs435 = rt.token(&t359);
            k434.hash(hs435);
            k434.path(&hp364);
            k434.path(a0);
            k434.hash(hs298);
            let s363 = match rt.look(&k434) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc367 = zp::Acc::new();
                  for (h365, t366) in zp::groups(&t359) {
                    rt.tick();
                    let mut k369 = rt.key(0x497d0ef96bef5fb6);
                    k369.byte(h365);
                    k369.space(rt, &t366);
                    k369.path(&hp364);
                    k369.path(a0);
                    k369.hash(hs298);
                    let r368 = match rt.look(&k369) {
                      Some(v) => v,
                      None => {
                        let hp371 = [h365];
                        let p372 = zp::cat_path(&hp364, &hp371);
                        let mut k432 = rt.key(0xa41cc019a3d1756c);
                        let hs433 = rt.token(&t366);
                        k432.hash(hs433);
                        k432.path(&p372);
                        k432.path(a0);
                        k432.hash(hs298);
                        let s370 = match rt.look(&k432) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc375 = zp::Acc::new();
                              for (h373, t374) in zp::groups(&t366) {
                                rt.tick();
                                let mut k377 = rt.key(0x5be33fe65c2e8a93);
                                k377.byte(h373);
                                k377.space(rt, &t374);
                                k377.path(&p372);
                                k377.path(a0);
                                k377.hash(hs298);
                                let r376 = match rt.look(&k377) {
                                  Some(v) => v,
                                  None => {
                                    let hp379 = [h373];
                                    let p380 = zp::cat_path(&p372, &hp379);
                                    let mut k430 = rt.key(0xbf239b408706abe5);
                                    let hs431 = rt.token(&t374);
                                    k430.hash(hs431);
                                    k430.path(&p380);
                                    k430.path(a0);
                                    k430.hash(hs298);
                                    let s378 = match rt.look(&k430) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc383 = zp::Acc::new();
                                          for (h381, t382) in zp::groups(&t374) {
                                            rt.tick();
                                            let mut k385 = rt.key(0x40dc64bf78f9541a);
                                            k385.byte(h381);
                                            k385.space(rt, &t382);
                                            k385.path(&p380);
                                            k385.path(a0);
                                            k385.hash(hs298);
                                            let r384 = match rt.look(&k385) {
                                              Some(v) => v,
                                              None => {
                                                let hp387 = [h381];
                                                let p388 = zp::cat_path(&p380, &hp387);
                                                let mut k428 = rt.key(0x0e26d5b7c872106e);
                                                let hs429 = rt.token(&t382);
                                                k428.hash(hs429);
                                                k428.path(&p388);
                                                k428.path(a0);
                                                k428.hash(hs298);
                                                let s386 = match rt.look(&k428) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc391 = zp::Acc::new();
                                                for (h389, t390) in zp::groups(&t382) {
                                                rt.tick();
                                                let mut k393 = rt.key(0xf1d92a48378def91);
                                                k393.byte(h389);
                                                k393.space(rt, &t390);
                                                k393.path(&p388);
                                                k393.path(a0);
                                                k393.hash(hs298);
                                                let r392 = match rt.look(&k393) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp395 = [h389];
                                                let p396 = zp::cat_path(&p388, &hp395);
                                                let mut k426 = rt.key(0x5463bbbd76d689a3);
                                                let hs427 = rt.token(&t390);
                                                k426.hash(hs427);
                                                k426.path(&p396);
                                                k426.path(a0);
                                                k426.hash(hs298);
                                                let s394 = match rt.look(&k426) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc399 = zp::Acc::new();
                                                for (h397, t398) in zp::groups(&t390) {
                                                rt.tick();
                                                let mut k401 = rt.key(0xab9c44428929765c);
                                                k401.byte(h397);
                                                k401.space(rt, &t398);
                                                k401.path(&p396);
                                                k401.path(a0);
                                                k401.hash(hs298);
                                                let r400 = match rt.look(&k401) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp403 = [h397];
                                                let p404 = zp::cat_path(&p396, &hp403);
                                                let mut k424 = rt.key(0x8e4e15d12adf0abf);
                                                let hs425 = rt.token(&t398);
                                                k424.hash(hs425);
                                                k424.path(&p404);
                                                k424.path(a0);
                                                k424.hash(hs298);
                                                let s402 = match rt.look(&k424) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc407 = zp::Acc::new();
                                                for (h405, t406) in zp::groups(&t398) {
                                                rt.tick();
                                                let mut k409 = rt.key(0x71b1ea2ed520f540);
                                                k409.byte(h405);
                                                k409.space(rt, &t406);
                                                k409.path(&p404);
                                                k409.path(a0);
                                                k409.hash(hs298);
                                                let r408 = match rt.look(&k409) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp411 = [h405];
                                                let p412 = zp::cat_path(&p404, &hp411);
                                                let mut k422 = rt.key(0x1d250c04a75e454d);
                                                let hs423 = rt.token(&t406);
                                                k422.hash(hs423);
                                                k422.path(&p412);
                                                k422.path(a0);
                                                k422.hash(hs298);
                                                let s410 = match rt.look(&k422) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc415 = zp::Acc::new();
                                                for (h413, t414) in zp::groups(&t406) {
                                                rt.tick();
                                                let mut k417 = rt.key(0xe2daf3fb58a1bab2);
                                                k417.byte(h413);
                                                k417.space(rt, &t414);
                                                k417.path(&p412);
                                                k417.path(a0);
                                                k417.hash(hs298);
                                                let r416 = match rt.look(&k417) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp418 = [h413];
                                                let p419 = zp::cat_path(&p412, &hp418);
                                                let p420 = zp::cat_path(a0, &p419);
                                                let s421 = r2(rt, i, &p420, &t414, b1);
                                                let v = s421;
                                                rt.keep(k417, &v);
                                                v
                                                  }
                                                };
                                                acc415.add(r416);
                                                }
                                                acc415.done()
                                                    };
                                                    rt.keep(k422, &v);
                                                    v
                                                  }
                                                };
                                                let v = s410;
                                                rt.keep(k409, &v);
                                                v
                                                  }
                                                };
                                                acc407.add(r408);
                                                }
                                                acc407.done()
                                                    };
                                                    rt.keep(k424, &v);
                                                    v
                                                  }
                                                };
                                                let v = s402;
                                                rt.keep(k401, &v);
                                                v
                                                  }
                                                };
                                                acc399.add(r400);
                                                }
                                                acc399.done()
                                                    };
                                                    rt.keep(k426, &v);
                                                    v
                                                  }
                                                };
                                                let v = s394;
                                                rt.keep(k393, &v);
                                                v
                                                  }
                                                };
                                                acc391.add(r392);
                                                }
                                                acc391.done()
                                                    };
                                                    rt.keep(k428, &v);
                                                    v
                                                  }
                                                };
                                                let v = s386;
                                                rt.keep(k385, &v);
                                                v
                                              }
                                            };
                                            acc383.add(r384);
                                          }
                                          acc383.done()
                                        };
                                        rt.keep(k430, &v);
                                        v
                                      }
                                    };
                                    let v = s378;
                                    rt.keep(k377, &v);
                                    v
                                  }
                                };
                                acc375.add(r376);
                              }
                              acc375.done()
                            };
                            rt.keep(k432, &v);
                            v
                          }
                        };
                        let v = s370;
                        rt.keep(k369, &v);
                        v
                      }
                    };
                    acc367.add(r368);
                  }
                  acc367.done()
                };
                rt.keep(k434, &v);
                v
              }
            };
            let v = s363;
            rt.keep(k362, &v);
            v
          }
        };
        acc360.add(r361);
      }
      acc360.done()
    };
    let s436 = zp::union(&s290, &s356);
    let res289 = s436;
    rt.leave();
    rt.keep(k288, &res289);
    res289
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k437 = rt.key(4);
    k437.path(a0);
    k437.space(rt, b0);
    k437.space(rt, b1);
    if let Some(v) = rt.look(&k437) {
        return v;
    }
    rt.enter();
    let s439 = r6(rt, i, &i.k[0], a0, b0, b1);
    let res438 = s439;
    rt.leave();
    rt.keep(k437, &res438);
    res438
}

fn r4(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k440 = rt.key(5);
    k440.path(a0);
    k440.space(rt, b0);
    if let Some(v) = rt.look(&k440) {
        return v;
    }
    rt.enter();
    let s442 = r7(rt, i, &i.k[0], a0, b0);
    let res441 = s442;
    rt.leave();
    rt.keep(k440, &res441);
    res441
}

fn r5(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k443 = rt.key(6);
    k443.path(a0);
    k443.space(rt, b0);
    k443.space(rt, b1);
    if let Some(v) = rt.look(&k443) {
        return v;
    }
    rt.enter();
    let s445 = r8(rt, i, &i.k[0], a0, b0, b1);
    let res444 = s445;
    rt.leave();
    rt.keep(k443, &res444);
    res444
}

fn r6(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k446 = rt.key(7);
    k446.path(a0);
    k446.path(a1);
    k446.space(rt, b0);
    k446.space(rt, b1);
    if let Some(v) = rt.look(&k446) {
        return v;
    }
    rt.enter();
    let s449 = zp::res(b0, &i.l[0]);
    let p450 = zp::cat_path(a0, &i.k[2]);
    let hs456 = rt.token(b1);
    let s448 = {
      let mut acc453 = zp::Acc::new();
      for (h451, t452) in zp::groups(&s449) {
        rt.tick();
        let mut k455 = rt.key(0x0247bea33239241a);
        k455.byte(h451);
        k455.space(rt, &t452);
        k455.path(&p450);
        k455.path(a1);
        k455.hash(hs456);
        let r454 = match rt.look(&k455) {
          Some(v) => v,
          None => {
            let mut k512 = rt.key(0xd7215503e84dd84f);
            let hs513 = rt.token(&t452);
            k512.hash(hs513);
            k512.path(&p450);
            k512.path(a1);
            k512.hash(hs456);
            let s457 = match rt.look(&k512) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc460 = zp::Acc::new();
                  for (h458, t459) in zp::groups(&t452) {
                    rt.tick();
                    let mut k462 = rt.key(0x28deaafc17b227b0);
                    k462.byte(h458);
                    k462.space(rt, &t459);
                    k462.path(&p450);
                    k462.path(a1);
                    k462.hash(hs456);
                    let r461 = match rt.look(&k462) {
                      Some(v) => v,
                      None => {
                        let mut k510 = rt.key(0xe01bfa831154dc2b);
                        let hs511 = rt.token(&t459);
                        k510.hash(hs511);
                        k510.path(&p450);
                        k510.path(a1);
                        k510.hash(hs456);
                        let s463 = match rt.look(&k510) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc466 = zp::Acc::new();
                              for (h464, t465) in zp::groups(&t459) {
                                rt.tick();
                                let mut k468 = rt.key(0x1fe4057ceeab23d4);
                                k468.byte(h464);
                                k468.space(rt, &t465);
                                k468.path(&p450);
                                k468.path(a1);
                                k468.hash(hs456);
                                let r467 = match rt.look(&k468) {
                                  Some(v) => v,
                                  None => {
                                    let mut k508 = rt.key(0x06cb2ba5d5ef29e5);
                                    let hs509 = rt.token(&t465);
                                    k508.hash(hs509);
                                    k508.path(&p450);
                                    k508.path(a1);
                                    k508.hash(hs456);
                                    let s469 = match rt.look(&k508) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc472 = zp::Acc::new();
                                          for (h470, t471) in zp::groups(&t465) {
                                            rt.tick();
                                            let mut k474 = rt.key(0xf934d45a2a10d61a);
                                            k474.byte(h470);
                                            k474.space(rt, &t471);
                                            k474.path(&p450);
                                            k474.path(a1);
                                            k474.hash(hs456);
                                            let r473 = match rt.look(&k474) {
                                              Some(v) => v,
                                              None => {
                                                let mut k506 = rt.key(0xcfa3c499cfe66e9d);
                                                let hs507 = rt.token(&t471);
                                                k506.hash(hs507);
                                                k506.path(&p450);
                                                k506.path(a1);
                                                k506.hash(hs456);
                                                let s475 = match rt.look(&k506) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc478 = zp::Acc::new();
                                                for (h476, t477) in zp::groups(&t471) {
                                                rt.tick();
                                                let mut k480 = rt.key(0x305c3b6630199162);
                                                k480.byte(h476);
                                                k480.space(rt, &t477);
                                                k480.path(&p450);
                                                k480.path(a1);
                                                k480.hash(hs456);
                                                let r479 = match rt.look(&k480) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k504 = rt.key(0x2f4f4a9278477522);
                                                let hs505 = rt.token(&t477);
                                                k504.hash(hs505);
                                                k504.path(&p450);
                                                k504.path(a1);
                                                k504.hash(hs456);
                                                let s481 = match rt.look(&k504) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc484 = zp::Acc::new();
                                                for (h482, t483) in zp::groups(&t477) {
                                                rt.tick();
                                                let mut k486 = rt.key(0xd0b0b56d87b88add);
                                                k486.byte(h482);
                                                k486.space(rt, &t483);
                                                k486.path(&p450);
                                                k486.path(a1);
                                                k486.hash(hs456);
                                                let r485 = match rt.look(&k486) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k502 = rt.key(0x6038e9fe10f97f6d);
                                                let hs503 = rt.token(&t483);
                                                k502.hash(hs503);
                                                k502.path(&p450);
                                                k502.path(a1);
                                                k502.hash(hs456);
                                                let s487 = match rt.look(&k502) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc490 = zp::Acc::new();
                                                for (h488, t489) in zp::groups(&t483) {
                                                rt.tick();
                                                let mut k492 = rt.key(0x9fc71601ef068092);
                                                k492.byte(h488);
                                                k492.space(rt, &t489);
                                                k492.path(&p450);
                                                k492.path(a1);
                                                k492.hash(hs456);
                                                let r491 = match rt.look(&k492) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k500 = rt.key(0x7c474c452ac881de);
                                                let hs501 = rt.token(&t489);
                                                k500.hash(hs501);
                                                k500.path(&p450);
                                                k500.path(a1);
                                                k500.hash(hs456);
                                                let s493 = match rt.look(&k500) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc496 = zp::Acc::new();
                                                for (h494, t495) in zp::groups(&t489) {
                                                rt.tick();
                                                let mut k498 = rt.key(0x83b8b3bad5377e21);
                                                k498.byte(h494);
                                                k498.space(rt, &t495);
                                                k498.path(&p450);
                                                k498.path(a1);
                                                k498.hash(hs456);
                                                let r497 = match rt.look(&k498) {
                                                  Some(v) => v,
                                                  None => {
                                                let s499 = r9(rt, i, &p450, a1, &t495, b1);
                                                let v = s499;
                                                rt.keep(k498, &v);
                                                v
                                                  }
                                                };
                                                acc496.add(r497);
                                                }
                                                acc496.done()
                                                    };
                                                    rt.keep(k500, &v);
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
                                                    rt.keep(k502, &v);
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
                                                    rt.keep(k504, &v);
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
                                                    rt.keep(k506, &v);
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
                                        rt.keep(k508, &v);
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
                            rt.keep(k510, &v);
                            v
                          }
                        };
                        let v = s463;
                        rt.keep(k462, &v);
                        v
                      }
                    };
                    acc460.add(r461);
                  }
                  acc460.done()
                };
                rt.keep(k512, &v);
                v
              }
            };
            let v = s457;
            rt.keep(k455, &v);
            v
          }
        };
        acc453.add(r454);
      }
      acc453.done()
    };
    let s515 = zp::raf(b0, &i.l[0]);
    let s514 = {
      let mut acc518 = zp::Acc::new();
      for (h516, t517) in zp::groups(&s515) {
        rt.tick();
        let mut k520 = rt.key(0x57cc39b2757ea7ad);
        k520.byte(h516);
        k520.space(rt, &t517);
        k520.path(a0);
        k520.path(a1);
        k520.hash(hs456);
        let r519 = match rt.look(&k520) {
          Some(v) => v,
          None => {
            let hp522 = [h516];
            let mut k592 = rt.key(0x9802a5f7b55f3fbd);
            let hs593 = rt.token(&t517);
            k592.hash(hs593);
            k592.path(&hp522);
            k592.path(a0);
            k592.path(a1);
            k592.hash(hs456);
            let s521 = match rt.look(&k592) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc525 = zp::Acc::new();
                  for (h523, t524) in zp::groups(&t517) {
                    rt.tick();
                    let mut k527 = rt.key(0x67fd5a084aa0c042);
                    k527.byte(h523);
                    k527.space(rt, &t524);
                    k527.path(&hp522);
                    k527.path(a0);
                    k527.path(a1);
                    k527.hash(hs456);
                    let r526 = match rt.look(&k527) {
                      Some(v) => v,
                      None => {
                        let hp529 = [h523];
                        let p530 = zp::cat_path(&hp522, &hp529);
                        let mut k590 = rt.key(0x1aa598e7054fae6e);
                        let hs591 = rt.token(&t524);
                        k590.hash(hs591);
                        k590.path(&p530);
                        k590.path(a0);
                        k590.path(a1);
                        k590.hash(hs456);
                        let s528 = match rt.look(&k590) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc533 = zp::Acc::new();
                              for (h531, t532) in zp::groups(&t524) {
                                rt.tick();
                                let mut k535 = rt.key(0xe55a6718fab05191);
                                k535.byte(h531);
                                k535.space(rt, &t532);
                                k535.path(&p530);
                                k535.path(a0);
                                k535.path(a1);
                                k535.hash(hs456);
                                let r534 = match rt.look(&k535) {
                                  Some(v) => v,
                                  None => {
                                    let hp537 = [h531];
                                    let p538 = zp::cat_path(&p530, &hp537);
                                    let mut k588 = rt.key(0x9388f4dfd0fd3331);
                                    let hs589 = rt.token(&t532);
                                    k588.hash(hs589);
                                    k588.path(&p538);
                                    k588.path(a0);
                                    k588.path(a1);
                                    k588.hash(hs456);
                                    let s536 = match rt.look(&k588) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc541 = zp::Acc::new();
                                          for (h539, t540) in zp::groups(&t532) {
                                            rt.tick();
                                            let mut k543 = rt.key(0x6c770b202f02ccce);
                                            k543.byte(h539);
                                            k543.space(rt, &t540);
                                            k543.path(&p538);
                                            k543.path(a0);
                                            k543.path(a1);
                                            k543.hash(hs456);
                                            let r542 = match rt.look(&k543) {
                                              Some(v) => v,
                                              None => {
                                                let hp545 = [h539];
                                                let p546 = zp::cat_path(&p538, &hp545);
                                                let mut k586 = rt.key(0xf56a7eedca1219e8);
                                                let hs587 = rt.token(&t540);
                                                k586.hash(hs587);
                                                k586.path(&p546);
                                                k586.path(a0);
                                                k586.path(a1);
                                                k586.hash(hs456);
                                                let s544 = match rt.look(&k586) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc549 = zp::Acc::new();
                                                for (h547, t548) in zp::groups(&t540) {
                                                rt.tick();
                                                let mut k551 = rt.key(0x0a95811235ede617);
                                                k551.byte(h547);
                                                k551.space(rt, &t548);
                                                k551.path(&p546);
                                                k551.path(a0);
                                                k551.path(a1);
                                                k551.hash(hs456);
                                                let r550 = match rt.look(&k551) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp553 = [h547];
                                                let p554 = zp::cat_path(&p546, &hp553);
                                                let mut k584 = rt.key(0xc6d7fec0b41a50c9);
                                                let hs585 = rt.token(&t548);
                                                k584.hash(hs585);
                                                k584.path(&p554);
                                                k584.path(a0);
                                                k584.path(a1);
                                                k584.hash(hs456);
                                                let s552 = match rt.look(&k584) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc557 = zp::Acc::new();
                                                for (h555, t556) in zp::groups(&t548) {
                                                rt.tick();
                                                let mut k559 = rt.key(0x3928013f4be5af36);
                                                k559.byte(h555);
                                                k559.space(rt, &t556);
                                                k559.path(&p554);
                                                k559.path(a0);
                                                k559.path(a1);
                                                k559.hash(hs456);
                                                let r558 = match rt.look(&k559) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp561 = [h555];
                                                let p562 = zp::cat_path(&p554, &hp561);
                                                let mut k582 = rt.key(0xafe55bb4fddbcf2a);
                                                let hs583 = rt.token(&t556);
                                                k582.hash(hs583);
                                                k582.path(&p562);
                                                k582.path(a0);
                                                k582.path(a1);
                                                k582.hash(hs456);
                                                let s560 = match rt.look(&k582) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc565 = zp::Acc::new();
                                                for (h563, t564) in zp::groups(&t556) {
                                                rt.tick();
                                                let mut k567 = rt.key(0x501aa44b022430d5);
                                                k567.byte(h563);
                                                k567.space(rt, &t564);
                                                k567.path(&p562);
                                                k567.path(a0);
                                                k567.path(a1);
                                                k567.hash(hs456);
                                                let r566 = match rt.look(&k567) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp569 = [h563];
                                                let p570 = zp::cat_path(&p562, &hp569);
                                                let mut k580 = rt.key(0x070111eec45f93c7);
                                                let hs581 = rt.token(&t564);
                                                k580.hash(hs581);
                                                k580.path(&p570);
                                                k580.path(a0);
                                                k580.path(a1);
                                                k580.hash(hs456);
                                                let s568 = match rt.look(&k580) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc573 = zp::Acc::new();
                                                for (h571, t572) in zp::groups(&t564) {
                                                rt.tick();
                                                let mut k575 = rt.key(0xf8feee113ba06c38);
                                                k575.byte(h571);
                                                k575.space(rt, &t572);
                                                k575.path(&p570);
                                                k575.path(a0);
                                                k575.path(a1);
                                                k575.hash(hs456);
                                                let r574 = match rt.look(&k575) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp576 = [h571];
                                                let p577 = zp::cat_path(&p570, &hp576);
                                                let p578 = zp::cat_path(a0, &p577);
                                                let s579 = r6(rt, i, &p578, a1, &t572, b1);
                                                let v = s579;
                                                rt.keep(k575, &v);
                                                v
                                                  }
                                                };
                                                acc573.add(r574);
                                                }
                                                acc573.done()
                                                    };
                                                    rt.keep(k580, &v);
                                                    v
                                                  }
                                                };
                                                let v = s568;
                                                rt.keep(k567, &v);
                                                v
                                                  }
                                                };
                                                acc565.add(r566);
                                                }
                                                acc565.done()
                                                    };
                                                    rt.keep(k582, &v);
                                                    v
                                                  }
                                                };
                                                let v = s560;
                                                rt.keep(k559, &v);
                                                v
                                                  }
                                                };
                                                acc557.add(r558);
                                                }
                                                acc557.done()
                                                    };
                                                    rt.keep(k584, &v);
                                                    v
                                                  }
                                                };
                                                let v = s552;
                                                rt.keep(k551, &v);
                                                v
                                                  }
                                                };
                                                acc549.add(r550);
                                                }
                                                acc549.done()
                                                    };
                                                    rt.keep(k586, &v);
                                                    v
                                                  }
                                                };
                                                let v = s544;
                                                rt.keep(k543, &v);
                                                v
                                              }
                                            };
                                            acc541.add(r542);
                                          }
                                          acc541.done()
                                        };
                                        rt.keep(k588, &v);
                                        v
                                      }
                                    };
                                    let v = s536;
                                    rt.keep(k535, &v);
                                    v
                                  }
                                };
                                acc533.add(r534);
                              }
                              acc533.done()
                            };
                            rt.keep(k590, &v);
                            v
                          }
                        };
                        let v = s528;
                        rt.keep(k527, &v);
                        v
                      }
                    };
                    acc525.add(r526);
                  }
                  acc525.done()
                };
                rt.keep(k592, &v);
                v
              }
            };
            let v = s521;
            rt.keep(k520, &v);
            v
          }
        };
        acc518.add(r519);
      }
      acc518.done()
    };
    let s594 = zp::union(&s448, &s514);
    let res447 = s594;
    rt.leave();
    rt.keep(k446, &res447);
    res447
}

fn r7(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k595 = rt.key(8);
    k595.path(a0);
    k595.path(a1);
    k595.space(rt, b0);
    if let Some(v) = rt.look(&k595) {
        return v;
    }
    rt.enter();
    let s598 = zp::res(b0, &i.l[0]);
    let p604 = zp::cat_path(a0, &i.k[2]);
    let s597 = {
      let mut acc601 = zp::Acc::new();
      for (h599, t600) in zp::groups(&s598) {
        rt.tick();
        let mut k652 = rt.key(0x814aad5c1627e34a);
        let hs653 = rt.token(&t600);
        k652.hash(hs653);
        k652.path(&p604);
        k652.path(a1);
        let s603 = match rt.look(&k652) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc607 = zp::Acc::new();
              for (h605, t606) in zp::groups(&t600) {
                rt.tick();
                let mut k650 = rt.key(0x5a81dd13521bb788);
                let hs651 = rt.token(&t606);
                k650.hash(hs651);
                k650.path(&p604);
                k650.path(a1);
                let s609 = match rt.look(&k650) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc612 = zp::Acc::new();
                      for (h610, t611) in zp::groups(&t606) {
                        rt.tick();
                        let mut k648 = rt.key(0xbb6c5761af432a24);
                        let hs649 = rt.token(&t611);
                        k648.hash(hs649);
                        k648.path(&p604);
                        k648.path(a1);
                        let s614 = match rt.look(&k648) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc617 = zp::Acc::new();
                              for (h615, t616) in zp::groups(&t611) {
                                rt.tick();
                                let mut k646 = rt.key(0x5e7ea27d7d8677be);
                                let hs647 = rt.token(&t616);
                                k646.hash(hs647);
                                k646.path(&p604);
                                k646.path(a1);
                                let s619 = match rt.look(&k646) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc622 = zp::Acc::new();
                                      for (h620, t621) in zp::groups(&t616) {
                                        rt.tick();
                                        let mut k644 = rt.key(0x87d36b3b05e36b76);
                                        let hs645 = rt.token(&t621);
                                        k644.hash(hs645);
                                        k644.path(&p604);
                                        k644.path(a1);
                                        let s624 = match rt.look(&k644) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc627 = zp::Acc::new();
                                              for (h625, t626) in zp::groups(&t621) {
                                                rt.tick();
                                                let mut k642 = rt.key(0x9e804ffb6a29ceec);
                                                let hs643 = rt.token(&t626);
                                                k642.hash(hs643);
                                                k642.path(&p604);
                                                k642.path(a1);
                                                let s629 = match rt.look(&k642) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc632 = zp::Acc::new();
                                                for (h630, t631) in zp::groups(&t626) {
                                                rt.tick();
                                                let mut k640 = rt.key(0xb3f2dfda09093a40);
                                                let hs641 = rt.token(&t631);
                                                k640.hash(hs641);
                                                k640.path(&p604);
                                                k640.path(a1);
                                                let s634 = match rt.look(&k640) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc637 = zp::Acc::new();
                                                for (h635, t636) in zp::groups(&t631) {
                                                rt.tick();
                                                let s639 = r10(rt, i, &p604, a1, &t636);
                                                acc637.add(s639);
                                                }
                                                acc637.done()
                                                    };
                                                    rt.keep(k640, &v);
                                                    v
                                                  }
                                                };
                                                acc632.add(s634);
                                                }
                                                acc632.done()
                                                    };
                                                    rt.keep(k642, &v);
                                                    v
                                                  }
                                                };
                                                acc627.add(s629);
                                              }
                                              acc627.done()
                                            };
                                            rt.keep(k644, &v);
                                            v
                                          }
                                        };
                                        acc622.add(s624);
                                      }
                                      acc622.done()
                                    };
                                    rt.keep(k646, &v);
                                    v
                                  }
                                };
                                acc617.add(s619);
                              }
                              acc617.done()
                            };
                            rt.keep(k648, &v);
                            v
                          }
                        };
                        acc612.add(s614);
                      }
                      acc612.done()
                    };
                    rt.keep(k650, &v);
                    v
                  }
                };
                acc607.add(s609);
              }
              acc607.done()
            };
            rt.keep(k652, &v);
            v
          }
        };
        acc601.add(s603);
      }
      acc601.done()
    };
    let s655 = zp::raf(b0, &i.l[0]);
    let s654 = {
      let mut acc658 = zp::Acc::new();
      for (h656, t657) in zp::groups(&s655) {
        rt.tick();
        let hp661 = [h656];
        let mut k724 = rt.key(0xcbe9c4b4e130a69e);
        let hs725 = rt.token(&t657);
        k724.hash(hs725);
        k724.path(&hp661);
        k724.path(a0);
        k724.path(a1);
        let s660 = match rt.look(&k724) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc664 = zp::Acc::new();
              for (h662, t663) in zp::groups(&t657) {
                rt.tick();
                let hp667 = [h662];
                let p668 = zp::cat_path(&hp661, &hp667);
                let mut k722 = rt.key(0xecd7934687f8e6ee);
                let hs723 = rt.token(&t663);
                k722.hash(hs723);
                k722.path(&p668);
                k722.path(a0);
                k722.path(a1);
                let s666 = match rt.look(&k722) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc671 = zp::Acc::new();
                      for (h669, t670) in zp::groups(&t663) {
                        rt.tick();
                        let hp674 = [h669];
                        let p675 = zp::cat_path(&p668, &hp674);
                        let mut k720 = rt.key(0x39403073cb7831de);
                        let hs721 = rt.token(&t670);
                        k720.hash(hs721);
                        k720.path(&p675);
                        k720.path(a0);
                        k720.path(a1);
                        let s673 = match rt.look(&k720) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc678 = zp::Acc::new();
                              for (h676, t677) in zp::groups(&t670) {
                                rt.tick();
                                let hp681 = [h676];
                                let p682 = zp::cat_path(&p675, &hp681);
                                let mut k718 = rt.key(0x6cb0e94aca43d8f3);
                                let hs719 = rt.token(&t677);
                                k718.hash(hs719);
                                k718.path(&p682);
                                k718.path(a0);
                                k718.path(a1);
                                let s680 = match rt.look(&k718) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc685 = zp::Acc::new();
                                      for (h683, t684) in zp::groups(&t677) {
                                        rt.tick();
                                        let hp688 = [h683];
                                        let p689 = zp::cat_path(&p682, &hp688);
                                        let mut k716 = rt.key(0x0c87d3f466f1834a);
                                        let hs717 = rt.token(&t684);
                                        k716.hash(hs717);
                                        k716.path(&p689);
                                        k716.path(a0);
                                        k716.path(a1);
                                        let s687 = match rt.look(&k716) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc692 = zp::Acc::new();
                                              for (h690, t691) in zp::groups(&t684) {
                                                rt.tick();
                                                let hp695 = [h690];
                                                let p696 = zp::cat_path(&p689, &hp695);
                                                let mut k714 = rt.key(0xc1e626caebda573d);
                                                let hs715 = rt.token(&t691);
                                                k714.hash(hs715);
                                                k714.path(&p696);
                                                k714.path(a0);
                                                k714.path(a1);
                                                let s694 = match rt.look(&k714) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc699 = zp::Acc::new();
                                                for (h697, t698) in zp::groups(&t691) {
                                                rt.tick();
                                                let hp702 = [h697];
                                                let p703 = zp::cat_path(&p696, &hp702);
                                                let mut k712 = rt.key(0x5cc38d2c4ad62a20);
                                                let hs713 = rt.token(&t698);
                                                k712.hash(hs713);
                                                k712.path(&p703);
                                                k712.path(a0);
                                                k712.path(a1);
                                                let s701 = match rt.look(&k712) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc706 = zp::Acc::new();
                                                for (h704, t705) in zp::groups(&t698) {
                                                rt.tick();
                                                let hp708 = [h704];
                                                let p709 = zp::cat_path(&p703, &hp708);
                                                let p710 = zp::cat_path(a0, &p709);
                                                let s711 = r7(rt, i, &p710, a1, &t705);
                                                acc706.add(s711);
                                                }
                                                acc706.done()
                                                    };
                                                    rt.keep(k712, &v);
                                                    v
                                                  }
                                                };
                                                acc699.add(s701);
                                                }
                                                acc699.done()
                                                    };
                                                    rt.keep(k714, &v);
                                                    v
                                                  }
                                                };
                                                acc692.add(s694);
                                              }
                                              acc692.done()
                                            };
                                            rt.keep(k716, &v);
                                            v
                                          }
                                        };
                                        acc685.add(s687);
                                      }
                                      acc685.done()
                                    };
                                    rt.keep(k718, &v);
                                    v
                                  }
                                };
                                acc678.add(s680);
                              }
                              acc678.done()
                            };
                            rt.keep(k720, &v);
                            v
                          }
                        };
                        acc671.add(s673);
                      }
                      acc671.done()
                    };
                    rt.keep(k722, &v);
                    v
                  }
                };
                acc664.add(s666);
              }
              acc664.done()
            };
            rt.keep(k724, &v);
            v
          }
        };
        acc658.add(s660);
      }
      acc658.done()
    };
    let s726 = zp::union(&s597, &s654);
    let res596 = s726;
    rt.leave();
    rt.keep(k595, &res596);
    res596
}

fn r8(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k727 = rt.key(9);
    k727.path(a0);
    k727.path(a1);
    k727.space(rt, b0);
    k727.space(rt, b1);
    if let Some(v) = rt.look(&k727) {
        return v;
    }
    rt.enter();
    let s730 = zp::res(b0, &i.l[0]);
    let p731 = zp::cat_path(a0, &i.k[2]);
    let hs737 = rt.token(b1);
    let s729 = {
      let mut acc734 = zp::Acc::new();
      for (h732, t733) in zp::groups(&s730) {
        rt.tick();
        let mut k736 = rt.key(0x781dc515299eb1d5);
        k736.byte(h732);
        k736.space(rt, &t733);
        k736.path(&p731);
        k736.path(a1);
        k736.hash(hs737);
        let r735 = match rt.look(&k736) {
          Some(v) => v,
          None => {
            let mut k793 = rt.key(0x2bb47cbbd1860ae0);
            let hs794 = rt.token(&t733);
            k793.hash(hs794);
            k793.path(&p731);
            k793.path(a1);
            k793.hash(hs737);
            let s738 = match rt.look(&k793) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc741 = zp::Acc::new();
                  for (h739, t740) in zp::groups(&t733) {
                    rt.tick();
                    let mut k743 = rt.key(0xd44b83442e79f51f);
                    k743.byte(h739);
                    k743.space(rt, &t740);
                    k743.path(&p731);
                    k743.path(a1);
                    k743.hash(hs737);
                    let r742 = match rt.look(&k743) {
                      Some(v) => v,
                      None => {
                        let mut k791 = rt.key(0x11b75d6a57b02b7f);
                        let hs792 = rt.token(&t740);
                        k791.hash(hs792);
                        k791.path(&p731);
                        k791.path(a1);
                        k791.hash(hs737);
                        let s744 = match rt.look(&k791) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc747 = zp::Acc::new();
                              for (h745, t746) in zp::groups(&t740) {
                                rt.tick();
                                let mut k749 = rt.key(0xee48a295a84fd480);
                                k749.byte(h745);
                                k749.space(rt, &t746);
                                k749.path(&p731);
                                k749.path(a1);
                                k749.hash(hs737);
                                let r748 = match rt.look(&k749) {
                                  Some(v) => v,
                                  None => {
                                    let mut k789 = rt.key(0x4f6c9c6f7ba70e64);
                                    let hs790 = rt.token(&t746);
                                    k789.hash(hs790);
                                    k789.path(&p731);
                                    k789.path(a1);
                                    k789.hash(hs737);
                                    let s750 = match rt.look(&k789) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc753 = zp::Acc::new();
                                          for (h751, t752) in zp::groups(&t746) {
                                            rt.tick();
                                            let mut k755 = rt.key(0xb09363908458f19b);
                                            k755.byte(h751);
                                            k755.space(rt, &t752);
                                            k755.path(&p731);
                                            k755.path(a1);
                                            k755.hash(hs737);
                                            let r754 = match rt.look(&k755) {
                                              Some(v) => v,
                                              None => {
                                                let mut k787 = rt.key(0x11d3d9618146696f);
                                                let hs788 = rt.token(&t752);
                                                k787.hash(hs788);
                                                k787.path(&p731);
                                                k787.path(a1);
                                                k787.hash(hs737);
                                                let s756 = match rt.look(&k787) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc759 = zp::Acc::new();
                                                for (h757, t758) in zp::groups(&t752) {
                                                rt.tick();
                                                let mut k761 = rt.key(0xee2c269e7eb99690);
                                                k761.byte(h757);
                                                k761.space(rt, &t758);
                                                k761.path(&p731);
                                                k761.path(a1);
                                                k761.hash(hs737);
                                                let r760 = match rt.look(&k761) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k785 = rt.key(0xb5e8f50da0486a2f);
                                                let hs786 = rt.token(&t758);
                                                k785.hash(hs786);
                                                k785.path(&p731);
                                                k785.path(a1);
                                                k785.hash(hs737);
                                                let s762 = match rt.look(&k785) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc765 = zp::Acc::new();
                                                for (h763, t764) in zp::groups(&t758) {
                                                rt.tick();
                                                let mut k767 = rt.key(0x4a170af25fb795d0);
                                                k767.byte(h763);
                                                k767.space(rt, &t764);
                                                k767.path(&p731);
                                                k767.path(a1);
                                                k767.hash(hs737);
                                                let r766 = match rt.look(&k767) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k783 = rt.key(0xc4c2681371d53f5d);
                                                let hs784 = rt.token(&t764);
                                                k783.hash(hs784);
                                                k783.path(&p731);
                                                k783.path(a1);
                                                k783.hash(hs737);
                                                let s768 = match rt.look(&k783) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc771 = zp::Acc::new();
                                                for (h769, t770) in zp::groups(&t764) {
                                                rt.tick();
                                                let mut k773 = rt.key(0x3b3d97ec8e2ac0a2);
                                                k773.byte(h769);
                                                k773.space(rt, &t770);
                                                k773.path(&p731);
                                                k773.path(a1);
                                                k773.hash(hs737);
                                                let r772 = match rt.look(&k773) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k781 = rt.key(0x0227afadeaac0419);
                                                let hs782 = rt.token(&t770);
                                                k781.hash(hs782);
                                                k781.path(&p731);
                                                k781.path(a1);
                                                k781.hash(hs737);
                                                let s774 = match rt.look(&k781) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc777 = zp::Acc::new();
                                                for (h775, t776) in zp::groups(&t770) {
                                                rt.tick();
                                                let mut k779 = rt.key(0xfdd850521553fbe6);
                                                k779.byte(h775);
                                                k779.space(rt, &t776);
                                                k779.path(&p731);
                                                k779.path(a1);
                                                k779.hash(hs737);
                                                let r778 = match rt.look(&k779) {
                                                  Some(v) => v,
                                                  None => {
                                                let s780 = r11(rt, i, &p731, a1, &t776, b1);
                                                let v = s780;
                                                rt.keep(k779, &v);
                                                v
                                                  }
                                                };
                                                acc777.add(r778);
                                                }
                                                acc777.done()
                                                    };
                                                    rt.keep(k781, &v);
                                                    v
                                                  }
                                                };
                                                let v = s774;
                                                rt.keep(k773, &v);
                                                v
                                                  }
                                                };
                                                acc771.add(r772);
                                                }
                                                acc771.done()
                                                    };
                                                    rt.keep(k783, &v);
                                                    v
                                                  }
                                                };
                                                let v = s768;
                                                rt.keep(k767, &v);
                                                v
                                                  }
                                                };
                                                acc765.add(r766);
                                                }
                                                acc765.done()
                                                    };
                                                    rt.keep(k785, &v);
                                                    v
                                                  }
                                                };
                                                let v = s762;
                                                rt.keep(k761, &v);
                                                v
                                                  }
                                                };
                                                acc759.add(r760);
                                                }
                                                acc759.done()
                                                    };
                                                    rt.keep(k787, &v);
                                                    v
                                                  }
                                                };
                                                let v = s756;
                                                rt.keep(k755, &v);
                                                v
                                              }
                                            };
                                            acc753.add(r754);
                                          }
                                          acc753.done()
                                        };
                                        rt.keep(k789, &v);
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
                            rt.keep(k791, &v);
                            v
                          }
                        };
                        let v = s744;
                        rt.keep(k743, &v);
                        v
                      }
                    };
                    acc741.add(r742);
                  }
                  acc741.done()
                };
                rt.keep(k793, &v);
                v
              }
            };
            let v = s738;
            rt.keep(k736, &v);
            v
          }
        };
        acc734.add(r735);
      }
      acc734.done()
    };
    let s796 = zp::raf(b0, &i.l[0]);
    let s795 = {
      let mut acc799 = zp::Acc::new();
      for (h797, t798) in zp::groups(&s796) {
        rt.tick();
        let mut k801 = rt.key(0x62a26f8ea5a8d47d);
        k801.byte(h797);
        k801.space(rt, &t798);
        k801.path(a0);
        k801.path(a1);
        k801.hash(hs737);
        let r800 = match rt.look(&k801) {
          Some(v) => v,
          None => {
            let hp803 = [h797];
            let mut k873 = rt.key(0x3bd095a026a6a4a2);
            let hs874 = rt.token(&t798);
            k873.hash(hs874);
            k873.path(&hp803);
            k873.path(a0);
            k873.path(a1);
            k873.hash(hs737);
            let s802 = match rt.look(&k873) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc806 = zp::Acc::new();
                  for (h804, t805) in zp::groups(&t798) {
                    rt.tick();
                    let mut k808 = rt.key(0xc42f6a5fd9595b5d);
                    k808.byte(h804);
                    k808.space(rt, &t805);
                    k808.path(&hp803);
                    k808.path(a0);
                    k808.path(a1);
                    k808.hash(hs737);
                    let r807 = match rt.look(&k808) {
                      Some(v) => v,
                      None => {
                        let hp810 = [h804];
                        let p811 = zp::cat_path(&hp803, &hp810);
                        let mut k871 = rt.key(0xff6d689665f07ce0);
                        let hs872 = rt.token(&t805);
                        k871.hash(hs872);
                        k871.path(&p811);
                        k871.path(a0);
                        k871.path(a1);
                        k871.hash(hs737);
                        let s809 = match rt.look(&k871) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc814 = zp::Acc::new();
                              for (h812, t813) in zp::groups(&t805) {
                                rt.tick();
                                let mut k816 = rt.key(0x009297699a0f831f);
                                k816.byte(h812);
                                k816.space(rt, &t813);
                                k816.path(&p811);
                                k816.path(a0);
                                k816.path(a1);
                                k816.hash(hs737);
                                let r815 = match rt.look(&k816) {
                                  Some(v) => v,
                                  None => {
                                    let hp818 = [h812];
                                    let p819 = zp::cat_path(&p811, &hp818);
                                    let mut k869 = rt.key(0x0a151769cbe5c1b8);
                                    let hs870 = rt.token(&t813);
                                    k869.hash(hs870);
                                    k869.path(&p819);
                                    k869.path(a0);
                                    k869.path(a1);
                                    k869.hash(hs737);
                                    let s817 = match rt.look(&k869) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc822 = zp::Acc::new();
                                          for (h820, t821) in zp::groups(&t813) {
                                            rt.tick();
                                            let mut k824 = rt.key(0xf5eae896341a3e47);
                                            k824.byte(h820);
                                            k824.space(rt, &t821);
                                            k824.path(&p819);
                                            k824.path(a0);
                                            k824.path(a1);
                                            k824.hash(hs737);
                                            let r823 = match rt.look(&k824) {
                                              Some(v) => v,
                                              None => {
                                                let hp826 = [h820];
                                                let p827 = zp::cat_path(&p819, &hp826);
                                                let mut k867 = rt.key(0x4b1eb90e16a73b1e);
                                                let hs868 = rt.token(&t821);
                                                k867.hash(hs868);
                                                k867.path(&p827);
                                                k867.path(a0);
                                                k867.path(a1);
                                                k867.hash(hs737);
                                                let s825 = match rt.look(&k867) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc830 = zp::Acc::new();
                                                for (h828, t829) in zp::groups(&t821) {
                                                rt.tick();
                                                let mut k832 = rt.key(0xb4e146f1e958c4e1);
                                                k832.byte(h828);
                                                k832.space(rt, &t829);
                                                k832.path(&p827);
                                                k832.path(a0);
                                                k832.path(a1);
                                                k832.hash(hs737);
                                                let r831 = match rt.look(&k832) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp834 = [h828];
                                                let p835 = zp::cat_path(&p827, &hp834);
                                                let mut k865 = rt.key(0x048a5c9f5b83b12a);
                                                let hs866 = rt.token(&t829);
                                                k865.hash(hs866);
                                                k865.path(&p835);
                                                k865.path(a0);
                                                k865.path(a1);
                                                k865.hash(hs737);
                                                let s833 = match rt.look(&k865) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc838 = zp::Acc::new();
                                                for (h836, t837) in zp::groups(&t829) {
                                                rt.tick();
                                                let mut k840 = rt.key(0xfb75a360a47c4ed5);
                                                k840.byte(h836);
                                                k840.space(rt, &t837);
                                                k840.path(&p835);
                                                k840.path(a0);
                                                k840.path(a1);
                                                k840.hash(hs737);
                                                let r839 = match rt.look(&k840) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp842 = [h836];
                                                let p843 = zp::cat_path(&p835, &hp842);
                                                let mut k863 = rt.key(0x2946bfb54f45169c);
                                                let hs864 = rt.token(&t837);
                                                k863.hash(hs864);
                                                k863.path(&p843);
                                                k863.path(a0);
                                                k863.path(a1);
                                                k863.hash(hs737);
                                                let s841 = match rt.look(&k863) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc846 = zp::Acc::new();
                                                for (h844, t845) in zp::groups(&t837) {
                                                rt.tick();
                                                let mut k848 = rt.key(0xd6b9404ab0bae963);
                                                k848.byte(h844);
                                                k848.space(rt, &t845);
                                                k848.path(&p843);
                                                k848.path(a0);
                                                k848.path(a1);
                                                k848.hash(hs737);
                                                let r847 = match rt.look(&k848) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp850 = [h844];
                                                let p851 = zp::cat_path(&p843, &hp850);
                                                let mut k861 = rt.key(0x1cf3408210ffe01c);
                                                let hs862 = rt.token(&t845);
                                                k861.hash(hs862);
                                                k861.path(&p851);
                                                k861.path(a0);
                                                k861.path(a1);
                                                k861.hash(hs737);
                                                let s849 = match rt.look(&k861) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc854 = zp::Acc::new();
                                                for (h852, t853) in zp::groups(&t845) {
                                                rt.tick();
                                                let mut k856 = rt.key(0xe30cbf7def001fe3);
                                                k856.byte(h852);
                                                k856.space(rt, &t853);
                                                k856.path(&p851);
                                                k856.path(a0);
                                                k856.path(a1);
                                                k856.hash(hs737);
                                                let r855 = match rt.look(&k856) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp857 = [h852];
                                                let p858 = zp::cat_path(&p851, &hp857);
                                                let p859 = zp::cat_path(a0, &p858);
                                                let s860 = r8(rt, i, &p859, a1, &t853, b1);
                                                let v = s860;
                                                rt.keep(k856, &v);
                                                v
                                                  }
                                                };
                                                acc854.add(r855);
                                                }
                                                acc854.done()
                                                    };
                                                    rt.keep(k861, &v);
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
                                                    rt.keep(k863, &v);
                                                    v
                                                  }
                                                };
                                                let v = s841;
                                                rt.keep(k840, &v);
                                                v
                                                  }
                                                };
                                                acc838.add(r839);
                                                }
                                                acc838.done()
                                                    };
                                                    rt.keep(k865, &v);
                                                    v
                                                  }
                                                };
                                                let v = s833;
                                                rt.keep(k832, &v);
                                                v
                                                  }
                                                };
                                                acc830.add(r831);
                                                }
                                                acc830.done()
                                                    };
                                                    rt.keep(k867, &v);
                                                    v
                                                  }
                                                };
                                                let v = s825;
                                                rt.keep(k824, &v);
                                                v
                                              }
                                            };
                                            acc822.add(r823);
                                          }
                                          acc822.done()
                                        };
                                        rt.keep(k869, &v);
                                        v
                                      }
                                    };
                                    let v = s817;
                                    rt.keep(k816, &v);
                                    v
                                  }
                                };
                                acc814.add(r815);
                              }
                              acc814.done()
                            };
                            rt.keep(k871, &v);
                            v
                          }
                        };
                        let v = s809;
                        rt.keep(k808, &v);
                        v
                      }
                    };
                    acc806.add(r807);
                  }
                  acc806.done()
                };
                rt.keep(k873, &v);
                v
              }
            };
            let v = s802;
            rt.keep(k801, &v);
            v
          }
        };
        acc799.add(r800);
      }
      acc799.done()
    };
    let s875 = zp::union(&s729, &s795);
    let res728 = s875;
    rt.leave();
    rt.keep(k727, &res728);
    res728
}

fn r9(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k876 = rt.key(10);
    k876.path(a0);
    k876.path(a1);
    k876.space(rt, b0);
    k876.space(rt, b1);
    if let Some(v) = rt.look(&k876) {
        return v;
    }
    rt.enter();
    let s878 = r12(rt, i, a1, a0);
    let s879 = zp::unwrap(b1, &i.k[1]);
    let s880 = zp::inter(&s878, &s879);
    let s881 = zp::range(&s880, 2, 3);
    let s882 = r13(rt, i, a1, a0, &s881);
    let s883 = zp::range(&s880, 3, 4);
    let s884 = r13(rt, i, a1, a0, &s883);
    let s885 = zp::sub(&s882, &s884);
    let res877 = s885;
    rt.leave();
    rt.keep(k876, &res877);
    res877
}

fn r10(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k886 = rt.key(11);
    k886.path(a0);
    k886.path(a1);
    k886.space(rt, b0);
    if let Some(v) = rt.look(&k886) {
        return v;
    }
    rt.enter();
    let s888 = r12(rt, i, a1, a0);
    let res887 = s888;
    rt.leave();
    rt.keep(k886, &res887);
    res887
}

fn r11(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k889 = rt.key(12);
    k889.path(a0);
    k889.path(a1);
    k889.space(rt, b0);
    k889.space(rt, b1);
    if let Some(v) = rt.look(&k889) {
        return v;
    }
    rt.enter();
    let s891 = r12(rt, i, a1, a0);
    let s892 = zp::unwrap(b1, &i.k[1]);
    let s893 = zp::inter(&s891, &s892);
    let s894 = zp::range(&s893, 3, 4);
    let s895 = r13(rt, i, a1, a0, &s894);
    let s896 = zp::range(&s893, 4, 5);
    let s897 = r13(rt, i, a1, a0, &s896);
    let s898 = zp::sub(&s895, &s897);
    let res890 = s898;
    rt.leave();
    rt.keep(k889, &res890);
    res890
}

fn r12(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k899 = rt.key(13);
    k899.path(a0);
    k899.path(a1);
    if let Some(v) = rt.look(&k899) {
        return v;
    }
    rt.enter();
    let s901 = zp::unwrap(&i.l[1], a0);
    let s902 = zp::unwrap(&i.l[1], a1);
    let s903 = zp::cat(&s901, &s902);
    let s904 = zp::unwrap(&i.l[2], a1);
    let s905 = zp::cat(&s901, &s904);
    let s906 = zp::unwrap(&i.l[3], a1);
    let s907 = zp::cat(&s901, &s906);
    let s908 = zp::unwrap(&i.l[2], a0);
    let s909 = zp::cat(&s908, &s902);
    let s910 = zp::cat(&s908, &s904);
    let s911 = zp::cat(&s908, &s906);
    let s912 = zp::unwrap(&i.l[3], a0);
    let s913 = zp::cat(&s912, &s902);
    let s914 = zp::cat(&s912, &s904);
    let s915 = zp::cat(&s912, &s906);
    let s916 = zp::union_all(&[&s903, &s905, &s907, &s909, &s910, &s911, &s913, &s914, &s915]);
    let s917 = zp::single(a1);
    let s918 = zp::wrap(&s917, a0);
    let s919 = zp::sub(&s916, &s918);
    let res900 = s919;
    rt.leave();
    rt.keep(k899, &res900);
    res900
}

fn r13(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    let mut k920 = rt.key(14);
    k920.path(a0);
    k920.path(a1);
    k920.space(rt, b0);
    if let Some(v) = rt.look(&k920) {
        return v;
    }
    rt.enter();
    let s923 = zp::res(b0, &i.l[0]);
    let p924 = zp::cat_path(a0, a1);
    let s922 = {
      let mut acc927 = zp::Acc::new();
      for (h925, t926) in zp::groups(&s923) {
        rt.tick();
        let mut k929 = rt.key(0xc221eb34beec2fb2);
        k929.byte(h925);
        k929.space(rt, &t926);
        k929.path(&p924);
        let r928 = match rt.look(&k929) {
          Some(v) => v,
          None => {
            let mut k984 = rt.key(0x03d3bcceca05ed87);
            let hs985 = rt.token(&t926);
            k984.hash(hs985);
            k984.path(&p924);
            let s930 = match rt.look(&k984) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc933 = zp::Acc::new();
                  for (h931, t932) in zp::groups(&t926) {
                    rt.tick();
                    let mut k935 = rt.key(0xfc2c433135fa1278);
                    k935.byte(h931);
                    k935.space(rt, &t932);
                    k935.path(&p924);
                    let r934 = match rt.look(&k935) {
                      Some(v) => v,
                      None => {
                        let mut k982 = rt.key(0xd16faeb522fc79eb);
                        let hs983 = rt.token(&t932);
                        k982.hash(hs983);
                        k982.path(&p924);
                        let s936 = match rt.look(&k982) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc939 = zp::Acc::new();
                              for (h937, t938) in zp::groups(&t932) {
                                rt.tick();
                                let mut k941 = rt.key(0x2e90514add038614);
                                k941.byte(h937);
                                k941.space(rt, &t938);
                                k941.path(&p924);
                                let r940 = match rt.look(&k941) {
                                  Some(v) => v,
                                  None => {
                                    let mut k980 = rt.key(0x89b54f16c3edbc1d);
                                    let hs981 = rt.token(&t938);
                                    k980.hash(hs981);
                                    k980.path(&p924);
                                    let s942 = match rt.look(&k980) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc945 = zp::Acc::new();
                                          for (h943, t944) in zp::groups(&t938) {
                                            rt.tick();
                                            let mut k947 = rt.key(0x764ab0e93c1243e2);
                                            k947.byte(h943);
                                            k947.space(rt, &t944);
                                            k947.path(&p924);
                                            let r946 = match rt.look(&k947) {
                                              Some(v) => v,
                                              None => {
                                                let mut k978 = rt.key(0xdfa54ba1ee90503d);
                                                let hs979 = rt.token(&t944);
                                                k978.hash(hs979);
                                                k978.path(&p924);
                                                let s948 = match rt.look(&k978) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc951 = zp::Acc::new();
                                                for (h949, t950) in zp::groups(&t944) {
                                                rt.tick();
                                                let mut k953 = rt.key(0x205ab45e116fafc2);
                                                k953.byte(h949);
                                                k953.space(rt, &t950);
                                                k953.path(&p924);
                                                let r952 = match rt.look(&k953) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k976 = rt.key(0x401b79500b8d8ceb);
                                                let hs977 = rt.token(&t950);
                                                k976.hash(hs977);
                                                k976.path(&p924);
                                                let s954 = match rt.look(&k976) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc957 = zp::Acc::new();
                                                for (h955, t956) in zp::groups(&t950) {
                                                rt.tick();
                                                let mut k959 = rt.key(0xbfe486aff4727314);
                                                k959.byte(h955);
                                                k959.space(rt, &t956);
                                                k959.path(&p924);
                                                let r958 = match rt.look(&k959) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k974 = rt.key(0xdcabb48244cb5347);
                                                let hs975 = rt.token(&t956);
                                                k974.hash(hs975);
                                                k974.path(&p924);
                                                let s960 = match rt.look(&k974) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc963 = zp::Acc::new();
                                                for (h961, t962) in zp::groups(&t956) {
                                                rt.tick();
                                                let mut k965 = rt.key(0x23544b7dbb34acb8);
                                                k965.byte(h961);
                                                k965.space(rt, &t962);
                                                k965.path(&p924);
                                                let r964 = match rt.look(&k965) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k972 = rt.key(0x39d8803322263ef1);
                                                let hs973 = rt.token(&t962);
                                                k972.hash(hs973);
                                                k972.path(&p924);
                                                let s966 = match rt.look(&k972) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc969 = zp::Acc::new();
                                                for (h967, t968) in zp::groups(&t962) {
                                                rt.tick();
                                                let s971 = zp::single(&p924);
                                                acc969.add(s971);
                                                }
                                                acc969.done()
                                                    };
                                                    rt.keep(k972, &v);
                                                    v
                                                  }
                                                };
                                                let v = s966;
                                                rt.keep(k965, &v);
                                                v
                                                  }
                                                };
                                                acc963.add(r964);
                                                }
                                                acc963.done()
                                                    };
                                                    rt.keep(k974, &v);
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
                                                    rt.keep(k976, &v);
                                                    v
                                                  }
                                                };
                                                let v = s954;
                                                rt.keep(k953, &v);
                                                v
                                                  }
                                                };
                                                acc951.add(r952);
                                                }
                                                acc951.done()
                                                    };
                                                    rt.keep(k978, &v);
                                                    v
                                                  }
                                                };
                                                let v = s948;
                                                rt.keep(k947, &v);
                                                v
                                              }
                                            };
                                            acc945.add(r946);
                                          }
                                          acc945.done()
                                        };
                                        rt.keep(k980, &v);
                                        v
                                      }
                                    };
                                    let v = s942;
                                    rt.keep(k941, &v);
                                    v
                                  }
                                };
                                acc939.add(r940);
                              }
                              acc939.done()
                            };
                            rt.keep(k982, &v);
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
                rt.keep(k984, &v);
                v
              }
            };
            let v = s930;
            rt.keep(k929, &v);
            v
          }
        };
        acc927.add(r928);
      }
      acc927.done()
    };
    let s987 = zp::raf(b0, &i.l[0]);
    let s986 = {
      let mut acc990 = zp::Acc::new();
      for (h988, t989) in zp::groups(&s987) {
        rt.tick();
        let mut k992 = rt.key(0xbaa32601ff3341ad);
        k992.byte(h988);
        k992.space(rt, &t989);
        k992.path(a0);
        k992.path(a1);
        let r991 = match rt.look(&k992) {
          Some(v) => v,
          None => {
            let mut k1048 = rt.key(0x4bafe219d5568b0d);
            let hs1049 = rt.token(&t989);
            k1048.hash(hs1049);
            k1048.path(a0);
            k1048.path(a1);
            let s993 = match rt.look(&k1048) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc996 = zp::Acc::new();
                  for (h994, t995) in zp::groups(&t989) {
                    rt.tick();
                    let mut k998 = rt.key(0xb4501de62aa974f2);
                    k998.byte(h994);
                    k998.space(rt, &t995);
                    k998.path(a0);
                    k998.path(a1);
                    let r997 = match rt.look(&k998) {
                      Some(v) => v,
                      None => {
                        let mut k1046 = rt.key(0x02a17b5367299866);
                        let hs1047 = rt.token(&t995);
                        k1046.hash(hs1047);
                        k1046.path(a0);
                        k1046.path(a1);
                        let s999 = match rt.look(&k1046) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc1002 = zp::Acc::new();
                              for (h1000, t1001) in zp::groups(&t995) {
                                rt.tick();
                                let mut k1004 = rt.key(0xfd5e84ac98d66799);
                                k1004.byte(h1000);
                                k1004.space(rt, &t1001);
                                k1004.path(a0);
                                k1004.path(a1);
                                let r1003 = match rt.look(&k1004) {
                                  Some(v) => v,
                                  None => {
                                    let mut k1044 = rt.key(0x8ed1d9643110adc5);
                                    let hs1045 = rt.token(&t1001);
                                    k1044.hash(hs1045);
                                    k1044.path(a0);
                                    k1044.path(a1);
                                    let s1005 = match rt.look(&k1044) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc1008 = zp::Acc::new();
                                          for (h1006, t1007) in zp::groups(&t1001) {
                                            rt.tick();
                                            let mut k1010 = rt.key(0x712e269bceef523a);
                                            k1010.byte(h1006);
                                            k1010.space(rt, &t1007);
                                            k1010.path(a0);
                                            k1010.path(a1);
                                            let r1009 = match rt.look(&k1010) {
                                              Some(v) => v,
                                              None => {
                                                let mut k1042 = rt.key(0xe7eb88fe4e9fd679);
                                                let hs1043 = rt.token(&t1007);
                                                k1042.hash(hs1043);
                                                k1042.path(a0);
                                                k1042.path(a1);
                                                let s1011 = match rt.look(&k1042) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1014 = zp::Acc::new();
                                                for (h1012, t1013) in zp::groups(&t1007) {
                                                rt.tick();
                                                let mut k1016 = rt.key(0x18147701b1602986);
                                                k1016.byte(h1012);
                                                k1016.space(rt, &t1013);
                                                k1016.path(a0);
                                                k1016.path(a1);
                                                let r1015 = match rt.look(&k1016) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1040 = rt.key(0x79e2407e2b62bf7b);
                                                let hs1041 = rt.token(&t1013);
                                                k1040.hash(hs1041);
                                                k1040.path(a0);
                                                k1040.path(a1);
                                                let s1017 = match rt.look(&k1040) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1020 = zp::Acc::new();
                                                for (h1018, t1019) in zp::groups(&t1013) {
                                                rt.tick();
                                                let mut k1022 = rt.key(0x861dbf81d49d4084);
                                                k1022.byte(h1018);
                                                k1022.space(rt, &t1019);
                                                k1022.path(a0);
                                                k1022.path(a1);
                                                let r1021 = match rt.look(&k1022) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1038 = rt.key(0xc1f79f1ff4d748eb);
                                                let hs1039 = rt.token(&t1019);
                                                k1038.hash(hs1039);
                                                k1038.path(a0);
                                                k1038.path(a1);
                                                let s1023 = match rt.look(&k1038) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1026 = zp::Acc::new();
                                                for (h1024, t1025) in zp::groups(&t1019) {
                                                rt.tick();
                                                let mut k1028 = rt.key(0x3e0860e00b28b714);
                                                k1028.byte(h1024);
                                                k1028.space(rt, &t1025);
                                                k1028.path(a0);
                                                k1028.path(a1);
                                                let r1027 = match rt.look(&k1028) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k1036 = rt.key(0x4d8508d00e7f2d69);
                                                let hs1037 = rt.token(&t1025);
                                                k1036.hash(hs1037);
                                                k1036.path(a0);
                                                k1036.path(a1);
                                                let s1029 = match rt.look(&k1036) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc1032 = zp::Acc::new();
                                                for (h1030, t1031) in zp::groups(&t1025) {
                                                rt.tick();
                                                let mut k1034 = rt.key(0xb27af72ff180d296);
                                                k1034.byte(h1030);
                                                k1034.space(rt, &t1031);
                                                k1034.path(a0);
                                                k1034.path(a1);
                                                let r1033 = match rt.look(&k1034) {
                                                  Some(v) => v,
                                                  None => {
                                                let s1035 = r13(rt, i, a0, a1, &t1031);
                                                let v = s1035;
                                                rt.keep(k1034, &v);
                                                v
                                                  }
                                                };
                                                acc1032.add(r1033);
                                                }
                                                acc1032.done()
                                                    };
                                                    rt.keep(k1036, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1029;
                                                rt.keep(k1028, &v);
                                                v
                                                  }
                                                };
                                                acc1026.add(r1027);
                                                }
                                                acc1026.done()
                                                    };
                                                    rt.keep(k1038, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1023;
                                                rt.keep(k1022, &v);
                                                v
                                                  }
                                                };
                                                acc1020.add(r1021);
                                                }
                                                acc1020.done()
                                                    };
                                                    rt.keep(k1040, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1017;
                                                rt.keep(k1016, &v);
                                                v
                                                  }
                                                };
                                                acc1014.add(r1015);
                                                }
                                                acc1014.done()
                                                    };
                                                    rt.keep(k1042, &v);
                                                    v
                                                  }
                                                };
                                                let v = s1011;
                                                rt.keep(k1010, &v);
                                                v
                                              }
                                            };
                                            acc1008.add(r1009);
                                          }
                                          acc1008.done()
                                        };
                                        rt.keep(k1044, &v);
                                        v
                                      }
                                    };
                                    let v = s1005;
                                    rt.keep(k1004, &v);
                                    v
                                  }
                                };
                                acc1002.add(r1003);
                              }
                              acc1002.done()
                            };
                            rt.keep(k1046, &v);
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
                rt.keep(k1048, &v);
                v
              }
            };
            let v = s993;
            rt.keep(k992, &v);
            v
          }
        };
        acc990.add(r991);
      }
      acc990.done()
    };
    let s1050 = zp::union(&s922, &s986);
    let res921 = s1050;
    rt.leave();
    rt.keep(k920, &res921);
    res921
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[1]);
    let s2 = r0(rt, i, &i.k[0], &s1, &i.m[0]);
    let s3 = r1(rt, i, &i.k[0], &s1);
    let s4 = r2(rt, i, &i.k[0], &s3, &i.m[0]);
    let s5 = zp::union(&s2, &s4);
    let s6 = zp::wrap(&s5, &i.k[1]);
    s6
}
// inputs: K 3, L 4, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "5283f32038fc286ca1cd", run: p0::run, consts: 3, lits: 4, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
