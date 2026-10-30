// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key f8da415ff0767daba430
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.1.0.0.0.0.0.1.0.1.1.1.0.1.0.1.0.1.1.0.1.1.1.0.0.1.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[2] = "0.0.0.0.0.0.0.0"
//   K[3] = "0.1.1.1.0.0.0.0.0.1.1.0.0.0.0.1.0.1.1.1.0.0.1.0.0.1.1.0.0.1.0.1.0.1.1.0.1.1.1.0.0.1.1.1.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[4] = "0.1.1.0.0.0.1.1.0.1.1.0.1.0.0.0.0.1.1.0.1.0.0.1.0.1.1.0.1.1.0.0.0.1.1.0.0.1.0.0.0.0.0.0.0.0.0.0"
//   K[5] = "0.1.1.0.0.1.1.0.0.1.1.0.0.1.0.1.0.1.1.0.1.1.0.1.0.1.1.0.0.0.0.1.0.1.1.0.1.1.0.0.0.1.1.0.0.1.0.1.0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k3 = rt.key(1);
    k3.path(a0);
    k3.space(rt, b0);
    k3.space(rt, b1);
    if let Some(v) = rt.look(&k3) {
        return v;
    }
    rt.enter();
    let s6 = zp::res(b0, &i.l[0]);
    let p7 = zp::cat_path(a0, &i.k[2]);
    let hs13 = rt.token(b1);
    let s5 = {
      let mut acc10 = zp::Acc::new();
      for (h8, t9) in zp::groups(&s6) {
        rt.tick();
        let mut k12 = rt.key(0xf3b4de02529b56b3);
        k12.byte(h8);
        k12.space(rt, &t9);
        k12.path(&p7);
        k12.hash(hs13);
        let r11 = match rt.look(&k12) {
          Some(v) => v,
          None => {
            let mut k69 = rt.key(0x127f30e2d71bd7ef);
            let hs70 = rt.token(&t9);
            k69.hash(hs70);
            k69.path(&p7);
            k69.hash(hs13);
            let s14 = match rt.look(&k69) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc17 = zp::Acc::new();
                  for (h15, t16) in zp::groups(&t9) {
                    rt.tick();
                    let mut k19 = rt.key(0xed80cf1d28e42810);
                    k19.byte(h15);
                    k19.space(rt, &t16);
                    k19.path(&p7);
                    k19.hash(hs13);
                    let r18 = match rt.look(&k19) {
                      Some(v) => v,
                      None => {
                        let mut k67 = rt.key(0x521cee8e10580333);
                        let hs68 = rt.token(&t16);
                        k67.hash(hs68);
                        k67.path(&p7);
                        k67.hash(hs13);
                        let s20 = match rt.look(&k67) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc23 = zp::Acc::new();
                              for (h21, t22) in zp::groups(&t16) {
                                rt.tick();
                                let mut k25 = rt.key(0xade31171efa7fccc);
                                k25.byte(h21);
                                k25.space(rt, &t22);
                                k25.path(&p7);
                                k25.hash(hs13);
                                let r24 = match rt.look(&k25) {
                                  Some(v) => v,
                                  None => {
                                    let mut k65 = rt.key(0xc317d33ff57b11a5);
                                    let hs66 = rt.token(&t22);
                                    k65.hash(hs66);
                                    k65.path(&p7);
                                    k65.hash(hs13);
                                    let s26 = match rt.look(&k65) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc29 = zp::Acc::new();
                                          for (h27, t28) in zp::groups(&t22) {
                                            rt.tick();
                                            let mut k31 = rt.key(0x3ce82cc00a84ee5a);
                                            k31.byte(h27);
                                            k31.space(rt, &t28);
                                            k31.path(&p7);
                                            k31.hash(hs13);
                                            let r30 = match rt.look(&k31) {
                                              Some(v) => v,
                                              None => {
                                                let mut k63 = rt.key(0x22877f902d64b165);
                                                let hs64 = rt.token(&t28);
                                                k63.hash(hs64);
                                                k63.path(&p7);
                                                k63.hash(hs13);
                                                let s32 = match rt.look(&k63) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc35 = zp::Acc::new();
                                                for (h33, t34) in zp::groups(&t28) {
                                                rt.tick();
                                                let mut k37 = rt.key(0xdd78806fd29b4e9a);
                                                k37.byte(h33);
                                                k37.space(rt, &t34);
                                                k37.path(&p7);
                                                k37.hash(hs13);
                                                let r36 = match rt.look(&k37) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k61 = rt.key(0x8bc3572fd8f5d313);
                                                let hs62 = rt.token(&t34);
                                                k61.hash(hs62);
                                                k61.path(&p7);
                                                k61.hash(hs13);
                                                let s38 = match rt.look(&k61) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc41 = zp::Acc::new();
                                                for (h39, t40) in zp::groups(&t34) {
                                                rt.tick();
                                                let mut k43 = rt.key(0x743ca8d0270a2cec);
                                                k43.byte(h39);
                                                k43.space(rt, &t40);
                                                k43.path(&p7);
                                                k43.hash(hs13);
                                                let r42 = match rt.look(&k43) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k59 = rt.key(0x3861f2ec229579cf);
                                                let hs60 = rt.token(&t40);
                                                k59.hash(hs60);
                                                k59.path(&p7);
                                                k59.hash(hs13);
                                                let s44 = match rt.look(&k59) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc47 = zp::Acc::new();
                                                for (h45, t46) in zp::groups(&t40) {
                                                rt.tick();
                                                let mut k49 = rt.key(0xc79e0d13dd6a8630);
                                                k49.byte(h45);
                                                k49.space(rt, &t46);
                                                k49.path(&p7);
                                                k49.hash(hs13);
                                                let r48 = match rt.look(&k49) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k57 = rt.key(0xdac2c2220793eb39);
                                                let hs58 = rt.token(&t46);
                                                k57.hash(hs58);
                                                k57.path(&p7);
                                                k57.hash(hs13);
                                                let s50 = match rt.look(&k57) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc53 = zp::Acc::new();
                                                for (h51, t52) in zp::groups(&t46) {
                                                rt.tick();
                                                let mut k55 = rt.key(0x253d3dddf86c14c6);
                                                k55.byte(h51);
                                                k55.space(rt, &t52);
                                                k55.path(&p7);
                                                k55.hash(hs13);
                                                let r54 = match rt.look(&k55) {
                                                  Some(v) => v,
                                                  None => {
                                                let s56 = r1(rt, i, &p7, &t52, b1);
                                                let v = s56;
                                                rt.keep(k55, &v);
                                                v
                                                  }
                                                };
                                                acc53.add(r54);
                                                }
                                                acc53.done()
                                                    };
                                                    rt.keep(k57, &v);
                                                    v
                                                  }
                                                };
                                                let v = s50;
                                                rt.keep(k49, &v);
                                                v
                                                  }
                                                };
                                                acc47.add(r48);
                                                }
                                                acc47.done()
                                                    };
                                                    rt.keep(k59, &v);
                                                    v
                                                  }
                                                };
                                                let v = s44;
                                                rt.keep(k43, &v);
                                                v
                                                  }
                                                };
                                                acc41.add(r42);
                                                }
                                                acc41.done()
                                                    };
                                                    rt.keep(k61, &v);
                                                    v
                                                  }
                                                };
                                                let v = s38;
                                                rt.keep(k37, &v);
                                                v
                                                  }
                                                };
                                                acc35.add(r36);
                                                }
                                                acc35.done()
                                                    };
                                                    rt.keep(k63, &v);
                                                    v
                                                  }
                                                };
                                                let v = s32;
                                                rt.keep(k31, &v);
                                                v
                                              }
                                            };
                                            acc29.add(r30);
                                          }
                                          acc29.done()
                                        };
                                        rt.keep(k65, &v);
                                        v
                                      }
                                    };
                                    let v = s26;
                                    rt.keep(k25, &v);
                                    v
                                  }
                                };
                                acc23.add(r24);
                              }
                              acc23.done()
                            };
                            rt.keep(k67, &v);
                            v
                          }
                        };
                        let v = s20;
                        rt.keep(k19, &v);
                        v
                      }
                    };
                    acc17.add(r18);
                  }
                  acc17.done()
                };
                rt.keep(k69, &v);
                v
              }
            };
            let v = s14;
            rt.keep(k12, &v);
            v
          }
        };
        acc10.add(r11);
      }
      acc10.done()
    };
    let s72 = zp::raf(b0, &i.l[0]);
    let s71 = {
      let mut acc75 = zp::Acc::new();
      for (h73, t74) in zp::groups(&s72) {
        rt.tick();
        let mut k77 = rt.key(0xb16b9074a59e0e84);
        k77.byte(h73);
        k77.space(rt, &t74);
        k77.path(a0);
        k77.hash(hs13);
        let r76 = match rt.look(&k77) {
          Some(v) => v,
          None => {
            let hp79 = [h73];
            let mut k149 = rt.key(0x236c63e883193284);
            let hs150 = rt.token(&t74);
            k149.hash(hs150);
            k149.path(&hp79);
            k149.path(a0);
            k149.hash(hs13);
            let s78 = match rt.look(&k149) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc82 = zp::Acc::new();
                  for (h80, t81) in zp::groups(&t74) {
                    rt.tick();
                    let mut k84 = rt.key(0xdc939c177ce6cd7b);
                    k84.byte(h80);
                    k84.space(rt, &t81);
                    k84.path(&hp79);
                    k84.path(a0);
                    k84.hash(hs13);
                    let r83 = match rt.look(&k84) {
                      Some(v) => v,
                      None => {
                        let hp86 = [h80];
                        let p87 = zp::cat_path(&hp79, &hp86);
                        let mut k147 = rt.key(0x4b10be5423ef6d9c);
                        let hs148 = rt.token(&t81);
                        k147.hash(hs148);
                        k147.path(&p87);
                        k147.path(a0);
                        k147.hash(hs13);
                        let s85 = match rt.look(&k147) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc90 = zp::Acc::new();
                              for (h88, t89) in zp::groups(&t81) {
                                rt.tick();
                                let mut k92 = rt.key(0xb4ef41abdc109263);
                                k92.byte(h88);
                                k92.space(rt, &t89);
                                k92.path(&p87);
                                k92.path(a0);
                                k92.hash(hs13);
                                let r91 = match rt.look(&k92) {
                                  Some(v) => v,
                                  None => {
                                    let hp94 = [h88];
                                    let p95 = zp::cat_path(&p87, &hp94);
                                    let mut k145 = rt.key(0xb9bd2dd72d2db264);
                                    let hs146 = rt.token(&t89);
                                    k145.hash(hs146);
                                    k145.path(&p95);
                                    k145.path(a0);
                                    k145.hash(hs13);
                                    let s93 = match rt.look(&k145) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc98 = zp::Acc::new();
                                          for (h96, t97) in zp::groups(&t89) {
                                            rt.tick();
                                            let mut k100 = rt.key(0x4642d228d2d24d9b);
                                            k100.byte(h96);
                                            k100.space(rt, &t97);
                                            k100.path(&p95);
                                            k100.path(a0);
                                            k100.hash(hs13);
                                            let r99 = match rt.look(&k100) {
                                              Some(v) => v,
                                              None => {
                                                let hp102 = [h96];
                                                let p103 = zp::cat_path(&p95, &hp102);
                                                let mut k143 = rt.key(0x8d5bd24ca3dd242a);
                                                let hs144 = rt.token(&t97);
                                                k143.hash(hs144);
                                                k143.path(&p103);
                                                k143.path(a0);
                                                k143.hash(hs13);
                                                let s101 = match rt.look(&k143) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc106 = zp::Acc::new();
                                                for (h104, t105) in zp::groups(&t97) {
                                                rt.tick();
                                                let mut k108 = rt.key(0x72a42db35c22dbd5);
                                                k108.byte(h104);
                                                k108.space(rt, &t105);
                                                k108.path(&p103);
                                                k108.path(a0);
                                                k108.hash(hs13);
                                                let r107 = match rt.look(&k108) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp110 = [h104];
                                                let p111 = zp::cat_path(&p103, &hp110);
                                                let mut k141 = rt.key(0xd705fef2aff850db);
                                                let hs142 = rt.token(&t105);
                                                k141.hash(hs142);
                                                k141.path(&p111);
                                                k141.path(a0);
                                                k141.hash(hs13);
                                                let s109 = match rt.look(&k141) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc114 = zp::Acc::new();
                                                for (h112, t113) in zp::groups(&t105) {
                                                rt.tick();
                                                let mut k116 = rt.key(0x28fa010d5007af24);
                                                k116.byte(h112);
                                                k116.space(rt, &t113);
                                                k116.path(&p111);
                                                k116.path(a0);
                                                k116.hash(hs13);
                                                let r115 = match rt.look(&k116) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp118 = [h112];
                                                let p119 = zp::cat_path(&p111, &hp118);
                                                let mut k139 = rt.key(0x528c84b4f19791bc);
                                                let hs140 = rt.token(&t113);
                                                k139.hash(hs140);
                                                k139.path(&p119);
                                                k139.path(a0);
                                                k139.hash(hs13);
                                                let s117 = match rt.look(&k139) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc122 = zp::Acc::new();
                                                for (h120, t121) in zp::groups(&t113) {
                                                rt.tick();
                                                let mut k124 = rt.key(0xad737b4b0e686e43);
                                                k124.byte(h120);
                                                k124.space(rt, &t121);
                                                k124.path(&p119);
                                                k124.path(a0);
                                                k124.hash(hs13);
                                                let r123 = match rt.look(&k124) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp126 = [h120];
                                                let p127 = zp::cat_path(&p119, &hp126);
                                                let mut k137 = rt.key(0x13b42b79cd1fe709);
                                                let hs138 = rt.token(&t121);
                                                k137.hash(hs138);
                                                k137.path(&p127);
                                                k137.path(a0);
                                                k137.hash(hs13);
                                                let s125 = match rt.look(&k137) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc130 = zp::Acc::new();
                                                for (h128, t129) in zp::groups(&t121) {
                                                rt.tick();
                                                let mut k132 = rt.key(0xec4bd48632e018f6);
                                                k132.byte(h128);
                                                k132.space(rt, &t129);
                                                k132.path(&p127);
                                                k132.path(a0);
                                                k132.hash(hs13);
                                                let r131 = match rt.look(&k132) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp133 = [h128];
                                                let p134 = zp::cat_path(&p127, &hp133);
                                                let p135 = zp::cat_path(a0, &p134);
                                                let s136 = r0(rt, i, &p135, &t129, b1);
                                                let v = s136;
                                                rt.keep(k132, &v);
                                                v
                                                  }
                                                };
                                                acc130.add(r131);
                                                }
                                                acc130.done()
                                                    };
                                                    rt.keep(k137, &v);
                                                    v
                                                  }
                                                };
                                                let v = s125;
                                                rt.keep(k124, &v);
                                                v
                                                  }
                                                };
                                                acc122.add(r123);
                                                }
                                                acc122.done()
                                                    };
                                                    rt.keep(k139, &v);
                                                    v
                                                  }
                                                };
                                                let v = s117;
                                                rt.keep(k116, &v);
                                                v
                                                  }
                                                };
                                                acc114.add(r115);
                                                }
                                                acc114.done()
                                                    };
                                                    rt.keep(k141, &v);
                                                    v
                                                  }
                                                };
                                                let v = s109;
                                                rt.keep(k108, &v);
                                                v
                                                  }
                                                };
                                                acc106.add(r107);
                                                }
                                                acc106.done()
                                                    };
                                                    rt.keep(k143, &v);
                                                    v
                                                  }
                                                };
                                                let v = s101;
                                                rt.keep(k100, &v);
                                                v
                                              }
                                            };
                                            acc98.add(r99);
                                          }
                                          acc98.done()
                                        };
                                        rt.keep(k145, &v);
                                        v
                                      }
                                    };
                                    let v = s93;
                                    rt.keep(k92, &v);
                                    v
                                  }
                                };
                                acc90.add(r91);
                              }
                              acc90.done()
                            };
                            rt.keep(k147, &v);
                            v
                          }
                        };
                        let v = s85;
                        rt.keep(k84, &v);
                        v
                      }
                    };
                    acc82.add(r83);
                  }
                  acc82.done()
                };
                rt.keep(k149, &v);
                v
              }
            };
            let v = s78;
            rt.keep(k77, &v);
            v
          }
        };
        acc75.add(r76);
      }
      acc75.done()
    };
    let s151 = zp::union(&s5, &s71);
    let res4 = s151;
    rt.leave();
    rt.keep(k3, &res4);
    res4
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k152 = rt.key(2);
    k152.path(a0);
    k152.space(rt, b0);
    k152.space(rt, b1);
    if let Some(v) = rt.look(&k152) {
        return v;
    }
    rt.enter();
    let s154 = zp::unwrap(b1, &i.k[3]);
    let s155 = zp::unwrap(b1, &i.k[4]);
    let p156 = zp::cat_path(&i.k[4], a0);
    let s157 = zp::unwrap(b1, &p156);
    let s158 = zp::res(&s155, &s157);
    let s159 = r2(rt, i, &s158);
    let s160 = zp::res(&s154, &s159);
    let s161 = r2(rt, i, &s160);
    let s162 = zp::sub(&s161, &s157);
    let s163 = zp::unwrap(b1, &i.k[5]);
    let s164 = zp::inter(&s162, &s163);
    let s165 = zp::wrap(&s164, a0);
    let res153 = s165;
    rt.leave();
    rt.keep(k152, &res153);
    res153
}

fn r2(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k166 = rt.key(3);
    k166.space(rt, b0);
    if let Some(v) = rt.look(&k166) {
        return v;
    }
    rt.enter();
    let s169 = zp::res(b0, &i.l[0]);
    let s168 = {
      let mut acc172 = zp::Acc::new();
      for (h170, t171) in zp::groups(&s169) {
        rt.tick();
        let mut k174 = rt.key(0xba5d492386a570cd);
        k174.byte(h170);
        k174.space(rt, &t171);
        let r173 = match rt.look(&k174) {
          Some(v) => v,
          None => {
            let mut k222 = rt.key(0x9d39978c60325cfc);
            let hs223 = rt.token(&t171);
            k222.hash(hs223);
            let s175 = match rt.look(&k222) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc178 = zp::Acc::new();
                  for (h176, t177) in zp::groups(&t171) {
                    rt.tick();
                    let mut k180 = rt.key(0x62c668739fcda303);
                    k180.byte(h176);
                    k180.space(rt, &t177);
                    let r179 = match rt.look(&k180) {
                      Some(v) => v,
                      None => {
                        let mut k220 = rt.key(0x6696be686eca263a);
                        let hs221 = rt.token(&t177);
                        k220.hash(hs221);
                        let s181 = match rt.look(&k220) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc184 = zp::Acc::new();
                              for (h182, t183) in zp::groups(&t177) {
                                rt.tick();
                                let mut k186 = rt.key(0x996941979135d9c5);
                                k186.byte(h182);
                                k186.space(rt, &t183);
                                let r185 = match rt.look(&k186) {
                                  Some(v) => v,
                                  None => {
                                    let mut k218 = rt.key(0x11586d462b53c292);
                                    let hs219 = rt.token(&t183);
                                    k218.hash(hs219);
                                    let s187 = match rt.look(&k218) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc190 = zp::Acc::new();
                                          for (h188, t189) in zp::groups(&t183) {
                                            rt.tick();
                                            let mut k192 = rt.key(0xeea792b9d4ac3d6d);
                                            k192.byte(h188);
                                            k192.space(rt, &t189);
                                            let r191 = match rt.look(&k192) {
                                              Some(v) => v,
                                              None => {
                                                let mut k216 = rt.key(0x8c5a848d579826e4);
                                                let hs217 = rt.token(&t189);
                                                k216.hash(hs217);
                                                let s193 = match rt.look(&k216) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc196 = zp::Acc::new();
                                                for (h194, t195) in zp::groups(&t189) {
                                                rt.tick();
                                                let mut k198 = rt.key(0x73a57b72a867d91b);
                                                k198.byte(h194);
                                                k198.space(rt, &t195);
                                                let r197 = match rt.look(&k198) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k214 = rt.key(0x69752cd643600390);
                                                let hs215 = rt.token(&t195);
                                                k214.hash(hs215);
                                                let s199 = match rt.look(&k214) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc202 = zp::Acc::new();
                                                for (h200, t201) in zp::groups(&t195) {
                                                rt.tick();
                                                let mut k204 = rt.key(0x968ad329bc9ffc6f);
                                                k204.byte(h200);
                                                k204.space(rt, &t201);
                                                let r203 = match rt.look(&k204) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k212 = rt.key(0x9a054d154077c559);
                                                let hs213 = rt.token(&t201);
                                                k212.hash(hs213);
                                                let s205 = match rt.look(&k212) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc208 = zp::Acc::new();
                                                for (h206, t207) in zp::groups(&t201) {
                                                rt.tick();
                                                let mut k210 = rt.key(0x65fab2eabf883aa6);
                                                k210.byte(h206);
                                                k210.space(rt, &t207);
                                                let r209 = match rt.look(&k210) {
                                                  Some(v) => v,
                                                  None => {
                                                let s211 = zp::tails_union(&t207);
                                                let v = s211;
                                                rt.keep(k210, &v);
                                                v
                                                  }
                                                };
                                                acc208.add(r209);
                                                }
                                                acc208.done()
                                                    };
                                                    rt.keep(k212, &v);
                                                    v
                                                  }
                                                };
                                                let v = s205;
                                                rt.keep(k204, &v);
                                                v
                                                  }
                                                };
                                                acc202.add(r203);
                                                }
                                                acc202.done()
                                                    };
                                                    rt.keep(k214, &v);
                                                    v
                                                  }
                                                };
                                                let v = s199;
                                                rt.keep(k198, &v);
                                                v
                                                  }
                                                };
                                                acc196.add(r197);
                                                }
                                                acc196.done()
                                                    };
                                                    rt.keep(k216, &v);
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
                                        rt.keep(k218, &v);
                                        v
                                      }
                                    };
                                    let v = s187;
                                    rt.keep(k186, &v);
                                    v
                                  }
                                };
                                acc184.add(r185);
                              }
                              acc184.done()
                            };
                            rt.keep(k220, &v);
                            v
                          }
                        };
                        let v = s181;
                        rt.keep(k180, &v);
                        v
                      }
                    };
                    acc178.add(r179);
                  }
                  acc178.done()
                };
                rt.keep(k222, &v);
                v
              }
            };
            let v = s175;
            rt.keep(k174, &v);
            v
          }
        };
        acc172.add(r173);
      }
      acc172.done()
    };
    let s225 = zp::raf(b0, &i.l[0]);
    let s224 = {
      let mut acc228 = zp::Acc::new();
      for (h226, t227) in zp::groups(&s225) {
        rt.tick();
        let mut k230 = rt.key(0x24f9d302f31a8473);
        k230.byte(h226);
        k230.space(rt, &t227);
        let r229 = match rt.look(&k230) {
          Some(v) => v,
          None => {
            let mut k286 = rt.key(0xbe86ac03fc300473);
            let hs287 = rt.token(&t227);
            k286.hash(hs287);
            let s231 = match rt.look(&k286) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc234 = zp::Acc::new();
                  for (h232, t233) in zp::groups(&t227) {
                    rt.tick();
                    let mut k236 = rt.key(0x417953fc03cffb8c);
                    k236.byte(h232);
                    k236.space(rt, &t233);
                    let r235 = match rt.look(&k236) {
                      Some(v) => v,
                      None => {
                        let mut k284 = rt.key(0x1ccee3edd42695e3);
                        let hs285 = rt.token(&t233);
                        k284.hash(hs285);
                        let s237 = match rt.look(&k284) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc240 = zp::Acc::new();
                              for (h238, t239) in zp::groups(&t233) {
                                rt.tick();
                                let mut k242 = rt.key(0xe3311c122bd96a1c);
                                k242.byte(h238);
                                k242.space(rt, &t239);
                                let r241 = match rt.look(&k242) {
                                  Some(v) => v,
                                  None => {
                                    let mut k282 = rt.key(0xe74fe8b874182ec1);
                                    let hs283 = rt.token(&t239);
                                    k282.hash(hs283);
                                    let s243 = match rt.look(&k282) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc246 = zp::Acc::new();
                                          for (h244, t245) in zp::groups(&t239) {
                                            rt.tick();
                                            let mut k248 = rt.key(0x18b017478be7d13e);
                                            k248.byte(h244);
                                            k248.space(rt, &t245);
                                            let r247 = match rt.look(&k248) {
                                              Some(v) => v,
                                              None => {
                                                let mut k280 = rt.key(0x14e4e7531bf80e2d);
                                                let hs281 = rt.token(&t245);
                                                k280.hash(hs281);
                                                let s249 = match rt.look(&k280) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc252 = zp::Acc::new();
                                                for (h250, t251) in zp::groups(&t245) {
                                                rt.tick();
                                                let mut k254 = rt.key(0xeb1b18ace407f1d2);
                                                k254.byte(h250);
                                                k254.space(rt, &t251);
                                                let r253 = match rt.look(&k254) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k278 = rt.key(0x7512f3a3fb3595c7);
                                                let hs279 = rt.token(&t251);
                                                k278.hash(hs279);
                                                let s255 = match rt.look(&k278) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc258 = zp::Acc::new();
                                                for (h256, t257) in zp::groups(&t251) {
                                                rt.tick();
                                                let mut k260 = rt.key(0x8aed0c5c04ca6a38);
                                                k260.byte(h256);
                                                k260.space(rt, &t257);
                                                let r259 = match rt.look(&k260) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k276 = rt.key(0x3a98cc8f1c06d9af);
                                                let hs277 = rt.token(&t257);
                                                k276.hash(hs277);
                                                let s261 = match rt.look(&k276) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc264 = zp::Acc::new();
                                                for (h262, t263) in zp::groups(&t257) {
                                                rt.tick();
                                                let mut k266 = rt.key(0xc5673370e3f92650);
                                                k266.byte(h262);
                                                k266.space(rt, &t263);
                                                let r265 = match rt.look(&k266) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k274 = rt.key(0x52a3d14378bd9085);
                                                let hs275 = rt.token(&t263);
                                                k274.hash(hs275);
                                                let s267 = match rt.look(&k274) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc270 = zp::Acc::new();
                                                for (h268, t269) in zp::groups(&t263) {
                                                rt.tick();
                                                let mut k272 = rt.key(0xad5c2ebc87426f7a);
                                                k272.byte(h268);
                                                k272.space(rt, &t269);
                                                let r271 = match rt.look(&k272) {
                                                  Some(v) => v,
                                                  None => {
                                                let s273 = r2(rt, i, &t269);
                                                let v = s273;
                                                rt.keep(k272, &v);
                                                v
                                                  }
                                                };
                                                acc270.add(r271);
                                                }
                                                acc270.done()
                                                    };
                                                    rt.keep(k274, &v);
                                                    v
                                                  }
                                                };
                                                let v = s267;
                                                rt.keep(k266, &v);
                                                v
                                                  }
                                                };
                                                acc264.add(r265);
                                                }
                                                acc264.done()
                                                    };
                                                    rt.keep(k276, &v);
                                                    v
                                                  }
                                                };
                                                let v = s261;
                                                rt.keep(k260, &v);
                                                v
                                                  }
                                                };
                                                acc258.add(r259);
                                                }
                                                acc258.done()
                                                    };
                                                    rt.keep(k278, &v);
                                                    v
                                                  }
                                                };
                                                let v = s255;
                                                rt.keep(k254, &v);
                                                v
                                                  }
                                                };
                                                acc252.add(r253);
                                                }
                                                acc252.done()
                                                    };
                                                    rt.keep(k280, &v);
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
                                        rt.keep(k282, &v);
                                        v
                                      }
                                    };
                                    let v = s243;
                                    rt.keep(k242, &v);
                                    v
                                  }
                                };
                                acc240.add(r241);
                              }
                              acc240.done()
                            };
                            rt.keep(k284, &v);
                            v
                          }
                        };
                        let v = s237;
                        rt.keep(k236, &v);
                        v
                      }
                    };
                    acc234.add(r235);
                  }
                  acc234.done()
                };
                rt.keep(k286, &v);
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
    let s288 = zp::union(&s168, &s224);
    let res167 = s288;
    rt.leave();
    rt.keep(k166, &res167);
    res167
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.k[0], &i.m[0], &i.m[1]);
    let s2 = zp::wrap(&s1, &i.k[1]);
    s2
}
// inputs: K 6, L 1, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f8da415ff0767daba430", run: p0::run, consts: 6, lits: 1, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
