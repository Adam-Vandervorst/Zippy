// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 4dc1a443aae26152c05b
// inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = ""
//   K[1] = "0.0.0.0.0.0.0.0"
//   L[0] = a literal, 1 paths
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k2 = rt.key(1);
    k2.space(rt, b0);
    k2.space(rt, b1);
    k2.space(rt, b2);
    if let Some(v) = rt.look(&k2) {
        return v;
    }
    rt.enter();
    let s4 = r1(rt, i, &i.k[0], b2, b0);
    let s5 = zp::sub(&s4, b1);
    let s6 = zp::union(b1, &s5);
    let s7 = r2s(rt, i, b0, &s6, &s5);
    let s8 = zp::union(b1, &s7);
    let res3 = s8;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn r1(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k9 = rt.key(2);
    k9.path(a0);
    k9.space(rt, b0);
    k9.space(rt, b1);
    if let Some(v) = rt.look(&k9) {
        return v;
    }
    rt.enter();
    let s12 = zp::res(b0, &i.l[0]);
    let p18 = zp::cat_path(a0, &i.k[1]);
    let hs56 = rt.token(b1);
    let s11 = {
      let mut acc15 = zp::Acc::new();
      for (h13, t14) in zp::groups(&s12) {
        rt.tick();
        let mut k67 = rt.key(0x36027c1504697e8b);
        let hs68 = rt.token(&t14);
        k67.hash(hs68);
        k67.path(&p18);
        k67.hash(hs56);
        let s17 = match rt.look(&k67) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc21 = zp::Acc::new();
              for (h19, t20) in zp::groups(&t14) {
                rt.tick();
                let mut k65 = rt.key(0x9b56aa34ddb9934d);
                let hs66 = rt.token(&t20);
                k65.hash(hs66);
                k65.path(&p18);
                k65.hash(hs56);
                let s23 = match rt.look(&k65) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc26 = zp::Acc::new();
                      for (h24, t25) in zp::groups(&t20) {
                        rt.tick();
                        let mut k63 = rt.key(0x7b35ee4039b6c8f4);
                        let hs64 = rt.token(&t25);
                        k63.hash(hs64);
                        k63.path(&p18);
                        k63.hash(hs56);
                        let s28 = match rt.look(&k63) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc31 = zp::Acc::new();
                              for (h29, t30) in zp::groups(&t25) {
                                rt.tick();
                                let mut k61 = rt.key(0x3ce2c52d1432fbc1);
                                let hs62 = rt.token(&t30);
                                k61.hash(hs62);
                                k61.path(&p18);
                                k61.hash(hs56);
                                let s33 = match rt.look(&k61) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc36 = zp::Acc::new();
                                      for (h34, t35) in zp::groups(&t30) {
                                        rt.tick();
                                        let mut k59 = rt.key(0xf681e5de588bd194);
                                        let hs60 = rt.token(&t35);
                                        k59.hash(hs60);
                                        k59.path(&p18);
                                        k59.hash(hs56);
                                        let s38 = match rt.look(&k59) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc41 = zp::Acc::new();
                                              for (h39, t40) in zp::groups(&t35) {
                                                rt.tick();
                                                let mut k57 = rt.key(0x24cd75d28ab4b8cd);
                                                let hs58 = rt.token(&t40);
                                                k57.hash(hs58);
                                                k57.path(&p18);
                                                k57.hash(hs56);
                                                let s43 = match rt.look(&k57) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc46 = zp::Acc::new();
                                                for (h44, t45) in zp::groups(&t40) {
                                                rt.tick();
                                                let mut k54 = rt.key(0xa9b1cafdddc1684c);
                                                let hs55 = rt.token(&t45);
                                                k54.hash(hs55);
                                                k54.path(&p18);
                                                k54.hash(hs56);
                                                let s48 = match rt.look(&k54) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc51 = zp::Acc::new();
                                                for (h49, t50) in zp::groups(&t45) {
                                                rt.tick();
                                                let s53 = r3(rt, i, &p18, &t50, b1);
                                                acc51.add(s53);
                                                }
                                                acc51.done()
                                                    };
                                                    rt.keep(k54, &v);
                                                    v
                                                  }
                                                };
                                                acc46.add(s48);
                                                }
                                                acc46.done()
                                                    };
                                                    rt.keep(k57, &v);
                                                    v
                                                  }
                                                };
                                                acc41.add(s43);
                                              }
                                              acc41.done()
                                            };
                                            rt.keep(k59, &v);
                                            v
                                          }
                                        };
                                        acc36.add(s38);
                                      }
                                      acc36.done()
                                    };
                                    rt.keep(k61, &v);
                                    v
                                  }
                                };
                                acc31.add(s33);
                              }
                              acc31.done()
                            };
                            rt.keep(k63, &v);
                            v
                          }
                        };
                        acc26.add(s28);
                      }
                      acc26.done()
                    };
                    rt.keep(k65, &v);
                    v
                  }
                };
                acc21.add(s23);
              }
              acc21.done()
            };
            rt.keep(k67, &v);
            v
          }
        };
        acc15.add(s17);
      }
      acc15.done()
    };
    let s70 = zp::raf(b0, &i.l[0]);
    let s69 = {
      let mut acc73 = zp::Acc::new();
      for (h71, t72) in zp::groups(&s70) {
        rt.tick();
        let hp76 = [h71];
        let mut k139 = rt.key(0x062df4ea6b534fb8);
        let hs140 = rt.token(&t72);
        k139.hash(hs140);
        k139.path(&hp76);
        k139.path(a0);
        k139.hash(hs56);
        let s75 = match rt.look(&k139) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc79 = zp::Acc::new();
              for (h77, t78) in zp::groups(&t72) {
                rt.tick();
                let hp82 = [h77];
                let p83 = zp::cat_path(&hp76, &hp82);
                let mut k137 = rt.key(0x9077010a1cf5338d);
                let hs138 = rt.token(&t78);
                k137.hash(hs138);
                k137.path(&p83);
                k137.path(a0);
                k137.hash(hs56);
                let s81 = match rt.look(&k137) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc86 = zp::Acc::new();
                      for (h84, t85) in zp::groups(&t78) {
                        rt.tick();
                        let hp89 = [h84];
                        let p90 = zp::cat_path(&p83, &hp89);
                        let mut k135 = rt.key(0xf63b10463d45d87c);
                        let hs136 = rt.token(&t85);
                        k135.hash(hs136);
                        k135.path(&p90);
                        k135.path(a0);
                        k135.hash(hs56);
                        let s88 = match rt.look(&k135) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc93 = zp::Acc::new();
                              for (h91, t92) in zp::groups(&t85) {
                                rt.tick();
                                let hp96 = [h91];
                                let p97 = zp::cat_path(&p90, &hp96);
                                let mut k133 = rt.key(0x8b2bdbb429f57187);
                                let hs134 = rt.token(&t92);
                                k133.hash(hs134);
                                k133.path(&p97);
                                k133.path(a0);
                                k133.hash(hs56);
                                let s95 = match rt.look(&k133) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc100 = zp::Acc::new();
                                      for (h98, t99) in zp::groups(&t92) {
                                        rt.tick();
                                        let hp103 = [h98];
                                        let p104 = zp::cat_path(&p97, &hp103);
                                        let mut k131 = rt.key(0x8eab28f859c709a2);
                                        let hs132 = rt.token(&t99);
                                        k131.hash(hs132);
                                        k131.path(&p104);
                                        k131.path(a0);
                                        k131.hash(hs56);
                                        let s102 = match rt.look(&k131) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc107 = zp::Acc::new();
                                              for (h105, t106) in zp::groups(&t99) {
                                                rt.tick();
                                                let hp110 = [h105];
                                                let p111 = zp::cat_path(&p104, &hp110);
                                                let mut k129 = rt.key(0x6c6ed9573df8dd90);
                                                let hs130 = rt.token(&t106);
                                                k129.hash(hs130);
                                                k129.path(&p111);
                                                k129.path(a0);
                                                k129.hash(hs56);
                                                let s109 = match rt.look(&k129) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc114 = zp::Acc::new();
                                                for (h112, t113) in zp::groups(&t106) {
                                                rt.tick();
                                                let hp117 = [h112];
                                                let p118 = zp::cat_path(&p111, &hp117);
                                                let mut k127 = rt.key(0x3130a5845f11a8f4);
                                                let hs128 = rt.token(&t113);
                                                k127.hash(hs128);
                                                k127.path(&p118);
                                                k127.path(a0);
                                                k127.hash(hs56);
                                                let s116 = match rt.look(&k127) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc121 = zp::Acc::new();
                                                for (h119, t120) in zp::groups(&t113) {
                                                rt.tick();
                                                let hp123 = [h119];
                                                let p124 = zp::cat_path(&p118, &hp123);
                                                let p125 = zp::cat_path(a0, &p124);
                                                let s126 = r1(rt, i, &p125, &t120, b1);
                                                acc121.add(s126);
                                                }
                                                acc121.done()
                                                    };
                                                    rt.keep(k127, &v);
                                                    v
                                                  }
                                                };
                                                acc114.add(s116);
                                                }
                                                acc114.done()
                                                    };
                                                    rt.keep(k129, &v);
                                                    v
                                                  }
                                                };
                                                acc107.add(s109);
                                              }
                                              acc107.done()
                                            };
                                            rt.keep(k131, &v);
                                            v
                                          }
                                        };
                                        acc100.add(s102);
                                      }
                                      acc100.done()
                                    };
                                    rt.keep(k133, &v);
                                    v
                                  }
                                };
                                acc93.add(s95);
                              }
                              acc93.done()
                            };
                            rt.keep(k135, &v);
                            v
                          }
                        };
                        acc86.add(s88);
                      }
                      acc86.done()
                    };
                    rt.keep(k137, &v);
                    v
                  }
                };
                acc79.add(s81);
              }
              acc79.done()
            };
            rt.keep(k139, &v);
            v
          }
        };
        acc73.add(s75);
      }
      acc73.done()
    };
    let s141 = zp::union(&s11, &s69);
    let res10 = s141;
    rt.leave();
    rt.keep(k9, &res10);
    res10
}

fn r2s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k142 = rt.key(3);
    k142.space(rt, b0);
    k142.space(rt, b1);
    k142.space(rt, b2);
    if let Some(v) = rt.look(&k142) {
        return v;
    }
    rt.enter();
    let mut same144 = true;
    if same144 {
        let s145 = r1(rt, i, &i.k[0], b2, b0);
        let s146 = zp::sub(&s145, b1);
        let s147 = zp::union(b1, &s146);
        same144 = rt.same(&s147, b1);
    }
    if same144 {
        let s148 = r1(rt, i, &i.k[0], b2, b0);
        let s149 = zp::sub(&s148, b1);
        same144 = rt.same(&s149, b2);
    }
    let res143 = if same144 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k142, &res143);
    res143
}

fn r3(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    let mut k150 = rt.key(4);
    k150.path(a0);
    k150.space(rt, b0);
    k150.space(rt, b1);
    if let Some(v) = rt.look(&k150) {
        return v;
    }
    rt.enter();
    let s152 = zp::res(b1, b0);
    let s153 = r4(rt, i, &s152);
    let s154 = zp::wrap(&s153, a0);
    let res151 = s154;
    rt.leave();
    rt.keep(k150, &res151);
    res151
}

fn r4(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space) -> zp::Space {
    let mut k155 = rt.key(5);
    k155.space(rt, b0);
    if let Some(v) = rt.look(&k155) {
        return v;
    }
    rt.enter();
    let s158 = zp::res(b0, &i.l[0]);
    let s157 = {
      let mut acc161 = zp::Acc::new();
      for (h159, t160) in zp::groups(&s158) {
        rt.tick();
        let mut k204 = rt.key(0x36c15a00ae33d97d);
        let hs205 = rt.token(&t160);
        k204.hash(hs205);
        let s163 = match rt.look(&k204) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc166 = zp::Acc::new();
              for (h164, t165) in zp::groups(&t160) {
                rt.tick();
                let mut k202 = rt.key(0xc2a244f42b3c5942);
                let hs203 = rt.token(&t165);
                k202.hash(hs203);
                let s168 = match rt.look(&k202) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc171 = zp::Acc::new();
                      for (h169, t170) in zp::groups(&t165) {
                        rt.tick();
                        let mut k200 = rt.key(0xa9775ade6be77469);
                        let hs201 = rt.token(&t170);
                        k200.hash(hs201);
                        let s173 = match rt.look(&k200) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc176 = zp::Acc::new();
                              for (h174, t175) in zp::groups(&t170) {
                                rt.tick();
                                let mut k198 = rt.key(0xb93a473546a5b992);
                                let hs199 = rt.token(&t175);
                                k198.hash(hs199);
                                let s178 = match rt.look(&k198) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc181 = zp::Acc::new();
                                      for (h179, t180) in zp::groups(&t175) {
                                        rt.tick();
                                        let mut k196 = rt.key(0x09781c0e894dc4dd);
                                        let hs197 = rt.token(&t180);
                                        k196.hash(hs197);
                                        let s183 = match rt.look(&k196) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc186 = zp::Acc::new();
                                              for (h184, t185) in zp::groups(&t180) {
                                                rt.tick();
                                                let mut k194 = rt.key(0x5959165791ad3fea);
                                                let hs195 = rt.token(&t185);
                                                k194.hash(hs195);
                                                let s188 = match rt.look(&k194) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc191 = zp::Acc::new();
                                                for (h189, t190) in zp::groups(&t185) {
                                                rt.tick();
                                                let s193 = zp::tails_union(&t190);
                                                acc191.add(s193);
                                                }
                                                acc191.done()
                                                    };
                                                    rt.keep(k194, &v);
                                                    v
                                                  }
                                                };
                                                acc186.add(s188);
                                              }
                                              acc186.done()
                                            };
                                            rt.keep(k196, &v);
                                            v
                                          }
                                        };
                                        acc181.add(s183);
                                      }
                                      acc181.done()
                                    };
                                    rt.keep(k198, &v);
                                    v
                                  }
                                };
                                acc176.add(s178);
                              }
                              acc176.done()
                            };
                            rt.keep(k200, &v);
                            v
                          }
                        };
                        acc171.add(s173);
                      }
                      acc171.done()
                    };
                    rt.keep(k202, &v);
                    v
                  }
                };
                acc166.add(s168);
              }
              acc166.done()
            };
            rt.keep(k204, &v);
            v
          }
        };
        acc161.add(s163);
      }
      acc161.done()
    };
    let s207 = zp::raf(b0, &i.l[0]);
    let s206 = {
      let mut acc210 = zp::Acc::new();
      for (h208, t209) in zp::groups(&s207) {
        rt.tick();
        let mut k260 = rt.key(0x679fdd95aa8387bd);
        let hs261 = rt.token(&t209);
        k260.hash(hs261);
        let s212 = match rt.look(&k260) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc215 = zp::Acc::new();
              for (h213, t214) in zp::groups(&t209) {
                rt.tick();
                let mut k258 = rt.key(0x662f38cc5e3190ba);
                let hs259 = rt.token(&t214);
                k258.hash(hs259);
                let s217 = match rt.look(&k258) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc220 = zp::Acc::new();
                      for (h218, t219) in zp::groups(&t214) {
                        rt.tick();
                        let mut k256 = rt.key(0x35424c1035965e3d);
                        let hs257 = rt.token(&t219);
                        k256.hash(hs257);
                        let s222 = match rt.look(&k256) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc225 = zp::Acc::new();
                              for (h223, t224) in zp::groups(&t219) {
                                rt.tick();
                                let mut k254 = rt.key(0xaab3a44d41aebaa6);
                                let hs255 = rt.token(&t224);
                                k254.hash(hs255);
                                let s227 = match rt.look(&k254) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc230 = zp::Acc::new();
                                      for (h228, t229) in zp::groups(&t224) {
                                        rt.tick();
                                        let mut k252 = rt.key(0xe47a16762cb198d5);
                                        let hs253 = rt.token(&t229);
                                        k252.hash(hs253);
                                        let s232 = match rt.look(&k252) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc235 = zp::Acc::new();
                                              for (h233, t234) in zp::groups(&t229) {
                                                rt.tick();
                                                let mut k250 = rt.key(0x84484b9bd9e7742a);
                                                let hs251 = rt.token(&t234);
                                                k250.hash(hs251);
                                                let s237 = match rt.look(&k250) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc240 = zp::Acc::new();
                                                for (h238, t239) in zp::groups(&t234) {
                                                rt.tick();
                                                let mut k248 = rt.key(0x52a3d14378bd9085);
                                                let hs249 = rt.token(&t239);
                                                k248.hash(hs249);
                                                let s242 = match rt.look(&k248) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc245 = zp::Acc::new();
                                                for (h243, t244) in zp::groups(&t239) {
                                                rt.tick();
                                                let s247 = r4(rt, i, &t244);
                                                acc245.add(s247);
                                                }
                                                acc245.done()
                                                    };
                                                    rt.keep(k248, &v);
                                                    v
                                                  }
                                                };
                                                acc240.add(s242);
                                                }
                                                acc240.done()
                                                    };
                                                    rt.keep(k250, &v);
                                                    v
                                                  }
                                                };
                                                acc235.add(s237);
                                              }
                                              acc235.done()
                                            };
                                            rt.keep(k252, &v);
                                            v
                                          }
                                        };
                                        acc230.add(s232);
                                      }
                                      acc230.done()
                                    };
                                    rt.keep(k254, &v);
                                    v
                                  }
                                };
                                acc225.add(s227);
                              }
                              acc225.done()
                            };
                            rt.keep(k256, &v);
                            v
                          }
                        };
                        acc220.add(s222);
                      }
                      acc220.done()
                    };
                    rt.keep(k258, &v);
                    v
                  }
                };
                acc215.add(s217);
              }
              acc215.done()
            };
            rt.keep(k260, &v);
            v
          }
        };
        acc210.add(s212);
      }
      acc210.done()
    };
    let s262 = zp::union(&s157, &s206);
    let res156 = s262;
    rt.leave();
    rt.keep(k155, &res156);
    res156
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 2, L 1, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "4dc1a443aae26152c05b", run: p0::run, consts: 2, lits: 1, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
