// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 17106145ab5ea9b00cff
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f167(rt: &mut zp::Rt, i: &zp::In, q161: &zp::Space, q164: &[u8], q165: &[u8], q166: &zp::Space) -> zp::Space {
    let hs174 = rt.token(q166);
    let mut k321 = rt.key(0xc22f57fbe2127967);
    let hs322 = rt.token(q161);
    k321.hash(hs322);
    k321.path(q164);
    k321.path(q165);
    k321.hash(hs174);
    let s168 = match rt.look(&k321) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc171 = zp::Acc::new();
          for (h169, t170) in zp::groups(q161) {
            rt.tick();
            let mut k173 = rt.key(0x3dd0a8041ded8698);
            k173.byte(h169);
            k173.space(rt, &t170);
            k173.path(q164);
            k173.path(q165);
            k173.hash(hs174);
            let r172 = match rt.look(&k173) {
              Some(v) => v,
              None => {
                let hp176 = [h169];
                let p177 = zp::cat_path(q164, &hp176);
                let mut k319 = rt.key(0xecca77c1b2fa7840);
                let hs320 = rt.token(&t170);
                k319.hash(hs320);
                k319.path(&p177);
                k319.path(q165);
                k319.hash(hs174);
                let s175 = match rt.look(&k319) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc180 = zp::Acc::new();
                      for (h178, t179) in zp::groups(&t170) {
                        rt.tick();
                        let mut k182 = rt.key(0x1335883e4d0587bf);
                        k182.byte(h178);
                        k182.space(rt, &t179);
                        k182.path(&p177);
                        k182.path(q165);
                        k182.hash(hs174);
                        let r181 = match rt.look(&k182) {
                          Some(v) => v,
                          None => {
                            let hp184 = [h178];
                            let p185 = zp::cat_path(&p177, &hp184);
                            let mut k317 = rt.key(0x1d24fb2634299385);
                            let hs318 = rt.token(&t179);
                            k317.hash(hs318);
                            k317.path(&p185);
                            k317.path(q165);
                            k317.hash(hs174);
                            let s183 = match rt.look(&k317) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc188 = zp::Acc::new();
                                  for (h186, t187) in zp::groups(&t179) {
                                    rt.tick();
                                    let mut k190 = rt.key(0xe2db04d9cbd66c7a);
                                    k190.byte(h186);
                                    k190.space(rt, &t187);
                                    k190.path(&p185);
                                    k190.path(q165);
                                    k190.hash(hs174);
                                    let r189 = match rt.look(&k190) {
                                      Some(v) => v,
                                      None => {
                                        let hp192 = [h186];
                                        let p193 = zp::cat_path(&p185, &hp192);
                                        let mut k315 = rt.key(0xe282a13d0cf60042);
                                        let hs316 = rt.token(&t187);
                                        k315.hash(hs316);
                                        k315.path(&p193);
                                        k315.path(q165);
                                        k315.hash(hs174);
                                        let s191 = match rt.look(&k315) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc196 = zp::Acc::new();
                                              for (h194, t195) in zp::groups(&t187) {
                                                rt.tick();
                                                let mut k198 = rt.key(0x1d7d5ec2f309ffbd);
                                                k198.byte(h194);
                                                k198.space(rt, &t195);
                                                k198.path(&p193);
                                                k198.path(q165);
                                                k198.hash(hs174);
                                                let r197 = match rt.look(&k198) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp200 = [h194];
                                                let p201 = zp::cat_path(&p193, &hp200);
                                                let p202 = zp::cat_path(q165, &p201);
                                                let mut k313 = rt.key(0x5d77065621b0b9c2);
                                                let hs314 = rt.token(&t195);
                                                k313.hash(hs314);
                                                k313.hash(hs174);
                                                k313.path(&p202);
                                                let s199 = match rt.look(&k313) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc205 = zp::Acc::new();
                                                for (h203, t204) in zp::groups(&t195) {
                                                rt.tick();
                                                let mut k207 = rt.key(0xa288f9a9de4f463d);
                                                k207.byte(h203);
                                                k207.space(rt, &t204);
                                                k207.hash(hs174);
                                                k207.path(&p202);
                                                let r206 = match rt.look(&k207) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp209 = [h203];
                                                let mut k311 = rt.key(0xbc82269946e33228);
                                                let hs312 = rt.token(&t204);
                                                k311.hash(hs312);
                                                k311.path(&hp209);
                                                k311.hash(hs174);
                                                k311.path(&p202);
                                                let s208 = match rt.look(&k311) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc212 = zp::Acc::new();
                                                for (h210, t211) in zp::groups(&t204) {
                                                rt.tick();
                                                let mut k214 = rt.key(0x437dd966b91ccdd7);
                                                k214.byte(h210);
                                                k214.space(rt, &t211);
                                                k214.path(&hp209);
                                                k214.hash(hs174);
                                                k214.path(&p202);
                                                let r213 = match rt.look(&k214) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp216 = [h210];
                                                let p217 = zp::cat_path(&hp209, &hp216);
                                                let mut k309 = rt.key(0x190caf4e730ad063);
                                                let hs310 = rt.token(&t211);
                                                k309.hash(hs310);
                                                k309.path(&p217);
                                                k309.hash(hs174);
                                                k309.path(&p202);
                                                let s215 = match rt.look(&k309) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc220 = zp::Acc::new();
                                                for (h218, t219) in zp::groups(&t211) {
                                                rt.tick();
                                                let mut k222 = rt.key(0xe6f350b18cf52f9c);
                                                k222.byte(h218);
                                                k222.space(rt, &t219);
                                                k222.path(&p217);
                                                k222.hash(hs174);
                                                k222.path(&p202);
                                                let r221 = match rt.look(&k222) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp224 = [h218];
                                                let p225 = zp::cat_path(&p217, &hp224);
                                                let mut k307 = rt.key(0x08fe4c3a4be480a4);
                                                let hs308 = rt.token(&t219);
                                                k307.hash(hs308);
                                                k307.path(&p225);
                                                k307.hash(hs174);
                                                k307.path(&p202);
                                                let s223 = match rt.look(&k307) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc228 = zp::Acc::new();
                                                for (h226, t227) in zp::groups(&t219) {
                                                rt.tick();
                                                let mut k230 = rt.key(0xf701b3c5b41b7f5b);
                                                k230.byte(h226);
                                                k230.space(rt, &t227);
                                                k230.path(&p225);
                                                k230.hash(hs174);
                                                k230.path(&p202);
                                                let r229 = match rt.look(&k230) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp232 = [h226];
                                                let p233 = zp::cat_path(&p225, &hp232);
                                                let mut k305 = rt.key(0x1a8edc8fb10f95d1);
                                                let hs306 = rt.token(&t227);
                                                k305.hash(hs306);
                                                k305.path(&p233);
                                                k305.hash(hs174);
                                                k305.path(&p202);
                                                let s231 = match rt.look(&k305) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc236 = zp::Acc::new();
                                                for (h234, t235) in zp::groups(&t227) {
                                                rt.tick();
                                                let mut k238 = rt.key(0xe57123704ef06a2e);
                                                k238.byte(h234);
                                                k238.space(rt, &t235);
                                                k238.path(&p233);
                                                k238.hash(hs174);
                                                k238.path(&p202);
                                                let r237 = match rt.look(&k238) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp240 = [h234];
                                                let p241 = zp::cat_path(&p233, &hp240);
                                                let mut k303 = rt.key(0xf7cce3f40089cb56);
                                                let hs304 = rt.token(&t235);
                                                k303.hash(hs304);
                                                k303.path(&p241);
                                                k303.hash(hs174);
                                                k303.path(&p202);
                                                let s239 = match rt.look(&k303) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc244 = zp::Acc::new();
                                                for (h242, t243) in zp::groups(&t235) {
                                                rt.tick();
                                                let mut k246 = rt.key(0x08331c0bff7634a9);
                                                k246.byte(h242);
                                                k246.space(rt, &t243);
                                                k246.path(&p241);
                                                k246.hash(hs174);
                                                k246.path(&p202);
                                                let r245 = match rt.look(&k246) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp248 = [h242];
                                                let p249 = zp::cat_path(&p241, &hp248);
                                                let mut k301 = rt.key(0xab90e5bcaabcf61f);
                                                let hs302 = rt.token(&t243);
                                                k301.hash(hs302);
                                                k301.path(&p249);
                                                k301.hash(hs174);
                                                k301.path(&p202);
                                                let s247 = match rt.look(&k301) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc252 = zp::Acc::new();
                                                for (h250, t251) in zp::groups(&t243) {
                                                rt.tick();
                                                let mut k254 = rt.key(0x546f1a43554309e0);
                                                k254.byte(h250);
                                                k254.space(rt, &t251);
                                                k254.path(&p249);
                                                k254.hash(hs174);
                                                k254.path(&p202);
                                                let r253 = match rt.look(&k254) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp256 = [h250];
                                                let p257 = zp::cat_path(&p249, &hp256);
                                                let mut k299 = rt.key(0x5547702dcbe79e4e);
                                                let hs300 = rt.token(&t251);
                                                k299.hash(hs300);
                                                k299.hash(hs174);
                                                k299.path(&p257);
                                                k299.path(&p202);
                                                let s255 = match rt.look(&k299) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc260 = zp::Acc::new();
                                                for (h258, t259) in zp::groups(&t251) {
                                                rt.tick();
                                                let s262 = zp::res(q166, &t259);
                                                let s263 = zp::tails_union(&s262);
                                                let s264 = zp::tails_union(&s263);
                                                let s265 = zp::tails_union(&s264);
                                                let s266 = zp::tails_union(&s265);
                                                let s267 = zp::tails_union(&s266);
                                                let s268 = zp::tails_union(&s267);
                                                let s269 = zp::tails_union(&s268);
                                                let s270 = zp::tails_union(&s269);
                                                let s271 = zp::tails_union(&s270);
                                                let s272 = zp::tails_union(&s271);
                                                let s273 = zp::tails_union(&s272);
                                                let s274 = zp::tails_union(&s273);
                                                let s275 = zp::tails_union(&s274);
                                                let s276 = zp::tails_union(&s275);
                                                let s277 = zp::tails_union(&s276);
                                                let s278 = zp::tails_union(&s277);
                                                let s279 = zp::tails_union(&s278);
                                                let s280 = zp::tails_union(&s279);
                                                let s281 = zp::tails_union(&s280);
                                                let s282 = zp::tails_union(&s281);
                                                let s283 = zp::tails_union(&s282);
                                                let s284 = zp::tails_union(&s283);
                                                let s285 = zp::tails_union(&s284);
                                                let s286 = zp::tails_union(&s285);
                                                let s287 = zp::tails_union(&s286);
                                                let s288 = zp::tails_union(&s287);
                                                let s289 = zp::tails_union(&s288);
                                                let s290 = zp::tails_union(&s289);
                                                let s291 = zp::tails_union(&s290);
                                                let s292 = zp::tails_union(&s291);
                                                let s293 = zp::tails_union(&s292);
                                                let s294 = zp::tails_union(&s293);
                                                let hp295 = [h258];
                                                let p296 = zp::cat_path(&p257, &hp295);
                                                let p297 = zp::cat_path(&p202, &p296);
                                                let s298 = zp::wrap(&s294, &p297);
                                                acc260.add(s298);
                                                }
                                                acc260.done()
                                                    };
                                                    rt.keep(k299, &v);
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
                                                    rt.keep(k301, &v);
                                                    v
                                                  }
                                                };
                                                let v = s247;
                                                rt.keep(k246, &v);
                                                v
                                                  }
                                                };
                                                acc244.add(r245);
                                                }
                                                acc244.done()
                                                    };
                                                    rt.keep(k303, &v);
                                                    v
                                                  }
                                                };
                                                let v = s239;
                                                rt.keep(k238, &v);
                                                v
                                                  }
                                                };
                                                acc236.add(r237);
                                                }
                                                acc236.done()
                                                    };
                                                    rt.keep(k305, &v);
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
                                                    rt.keep(k307, &v);
                                                    v
                                                  }
                                                };
                                                let v = s223;
                                                rt.keep(k222, &v);
                                                v
                                                  }
                                                };
                                                acc220.add(r221);
                                                }
                                                acc220.done()
                                                    };
                                                    rt.keep(k309, &v);
                                                    v
                                                  }
                                                };
                                                let v = s215;
                                                rt.keep(k214, &v);
                                                v
                                                  }
                                                };
                                                acc212.add(r213);
                                                }
                                                acc212.done()
                                                    };
                                                    rt.keep(k311, &v);
                                                    v
                                                  }
                                                };
                                                let v = s208;
                                                rt.keep(k207, &v);
                                                v
                                                  }
                                                };
                                                acc205.add(r206);
                                                }
                                                acc205.done()
                                                    };
                                                    rt.keep(k313, &v);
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
                                            rt.keep(k315, &v);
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
                                rt.keep(k317, &v);
                                v
                              }
                            };
                            let v = s183;
                            rt.keep(k182, &v);
                            v
                          }
                        };
                        acc180.add(r181);
                      }
                      acc180.done()
                    };
                    rt.keep(k319, &v);
                    v
                  }
                };
                let v = s175;
                rt.keep(k173, &v);
                v
              }
            };
            acc171.add(r172);
          }
          acc171.done()
        };
        rt.keep(k321, &v);
        v
      }
    };
    s168
}

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k2 = rt.key(1);
    k2.space(rt, b0);
    k2.space(rt, b1);
    k2.space(rt, b2);
    if let Some(v) = rt.look(&k2) {
        return v;
    }
    rt.enter();
    let hs10 = rt.token(b0);
    let s4 = {
      let mut acc7 = zp::Acc::new();
      for (h5, t6) in zp::groups(b2) {
        rt.tick();
        let mut k9 = rt.key(0xc156d8454c1e802a);
        k9.byte(h5);
        k9.space(rt, &t6);
        k9.hash(hs10);
        let r8 = match rt.look(&k9) {
          Some(v) => v,
          None => {
            let hp12 = [h5];
            let mut k360 = rt.key(0xc8aae15dbf159ef7);
            let hs361 = rt.token(&t6);
            k360.hash(hs361);
            k360.path(&hp12);
            k360.hash(hs10);
            let s11 = match rt.look(&k360) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc15 = zp::Acc::new();
                  for (h13, t14) in zp::groups(&t6) {
                    rt.tick();
                    let mut k17 = rt.key(0x37551ea240ea6108);
                    k17.byte(h13);
                    k17.space(rt, &t14);
                    k17.path(&hp12);
                    k17.hash(hs10);
                    let r16 = match rt.look(&k17) {
                      Some(v) => v,
                      None => {
                        let hp19 = [h13];
                        let p20 = zp::cat_path(&hp12, &hp19);
                        let mut k358 = rt.key(0xe040f838c1b97e8f);
                        let hs359 = rt.token(&t14);
                        k358.hash(hs359);
                        k358.path(&p20);
                        k358.hash(hs10);
                        let s18 = match rt.look(&k358) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc23 = zp::Acc::new();
                              for (h21, t22) in zp::groups(&t14) {
                                rt.tick();
                                let mut k25 = rt.key(0x1fbf07c73e468170);
                                k25.byte(h21);
                                k25.space(rt, &t22);
                                k25.path(&p20);
                                k25.hash(hs10);
                                let r24 = match rt.look(&k25) {
                                  Some(v) => v,
                                  None => {
                                    let hp27 = [h21];
                                    let p28 = zp::cat_path(&p20, &hp27);
                                    let mut k356 = rt.key(0x94c4bb9430bcd1b5);
                                    let hs357 = rt.token(&t22);
                                    k356.hash(hs357);
                                    k356.path(&p28);
                                    k356.hash(hs10);
                                    let s26 = match rt.look(&k356) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc31 = zp::Acc::new();
                                          for (h29, t30) in zp::groups(&t22) {
                                            rt.tick();
                                            let mut k33 = rt.key(0x6b3b446bcf432e4a);
                                            k33.byte(h29);
                                            k33.space(rt, &t30);
                                            k33.path(&p28);
                                            k33.hash(hs10);
                                            let r32 = match rt.look(&k33) {
                                              Some(v) => v,
                                              None => {
                                                let hp35 = [h29];
                                                let p36 = zp::cat_path(&p28, &hp35);
                                                let mut k354 = rt.key(0x7a12bfe5aeb8fc05);
                                                let hs355 = rt.token(&t30);
                                                k354.hash(hs355);
                                                k354.path(&p36);
                                                k354.hash(hs10);
                                                let s34 = match rt.look(&k354) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc39 = zp::Acc::new();
                                                for (h37, t38) in zp::groups(&t30) {
                                                rt.tick();
                                                let mut k41 = rt.key(0x85ed401a514703fa);
                                                k41.byte(h37);
                                                k41.space(rt, &t38);
                                                k41.path(&p36);
                                                k41.hash(hs10);
                                                let r40 = match rt.look(&k41) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp43 = [h37];
                                                let p44 = zp::cat_path(&p36, &hp43);
                                                let mut k352 = rt.key(0x00b1c7fc2df378cf);
                                                let hs353 = rt.token(&t38);
                                                k352.hash(hs353);
                                                k352.path(&p44);
                                                k352.hash(hs10);
                                                let s42 = match rt.look(&k352) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc47 = zp::Acc::new();
                                                for (h45, t46) in zp::groups(&t38) {
                                                rt.tick();
                                                let mut k49 = rt.key(0xff4e3803d20c8730);
                                                k49.byte(h45);
                                                k49.space(rt, &t46);
                                                k49.path(&p44);
                                                k49.hash(hs10);
                                                let r48 = match rt.look(&k49) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp51 = [h45];
                                                let p52 = zp::cat_path(&p44, &hp51);
                                                let mut k350 = rt.key(0x53cb390cf6ceb47b);
                                                let hs351 = rt.token(&t46);
                                                k350.hash(hs351);
                                                k350.path(&p52);
                                                k350.hash(hs10);
                                                let s50 = match rt.look(&k350) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc55 = zp::Acc::new();
                                                for (h53, t54) in zp::groups(&t46) {
                                                rt.tick();
                                                let mut k57 = rt.key(0xac34c6f309314b84);
                                                k57.byte(h53);
                                                k57.space(rt, &t54);
                                                k57.path(&p52);
                                                k57.hash(hs10);
                                                let r56 = match rt.look(&k57) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp59 = [h53];
                                                let p60 = zp::cat_path(&p52, &hp59);
                                                let mut k348 = rt.key(0xf9eea3176ee67f3e);
                                                let hs349 = rt.token(&t54);
                                                k348.hash(hs349);
                                                k348.path(&p60);
                                                k348.hash(hs10);
                                                let s58 = match rt.look(&k348) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc63 = zp::Acc::new();
                                                for (h61, t62) in zp::groups(&t54) {
                                                rt.tick();
                                                let mut k65 = rt.key(0x06115ce8911980c1);
                                                k65.byte(h61);
                                                k65.space(rt, &t62);
                                                k65.path(&p60);
                                                k65.hash(hs10);
                                                let r64 = match rt.look(&k65) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp67 = [h61];
                                                let p68 = zp::cat_path(&p60, &hp67);
                                                let mut k346 = rt.key(0x6c6ac83afccd7e49);
                                                let hs347 = rt.token(&t62);
                                                k346.hash(hs347);
                                                k346.path(&p68);
                                                k346.hash(hs10);
                                                let s66 = match rt.look(&k346) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc71 = zp::Acc::new();
                                                for (h69, t70) in zp::groups(&t62) {
                                                rt.tick();
                                                let mut k73 = rt.key(0x939537c5033281b6);
                                                k73.byte(h69);
                                                k73.space(rt, &t70);
                                                k73.path(&p68);
                                                k73.hash(hs10);
                                                let r72 = match rt.look(&k73) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp75 = [h69];
                                                let mut k344 = rt.key(0x05949fe92085f3f0);
                                                let hs345 = rt.token(&t70);
                                                k344.hash(hs345);
                                                k344.path(&hp75);
                                                k344.path(&p68);
                                                k344.hash(hs10);
                                                let s74 = match rt.look(&k344) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc78 = zp::Acc::new();
                                                for (h76, t77) in zp::groups(&t70) {
                                                rt.tick();
                                                let mut k80 = rt.key(0xfa6b6016df7a0c0f);
                                                k80.byte(h76);
                                                k80.space(rt, &t77);
                                                k80.path(&hp75);
                                                k80.path(&p68);
                                                k80.hash(hs10);
                                                let r79 = match rt.look(&k80) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp82 = [h76];
                                                let p83 = zp::cat_path(&hp75, &hp82);
                                                let mut k342 = rt.key(0x35eb971970efd804);
                                                let hs343 = rt.token(&t77);
                                                k342.hash(hs343);
                                                k342.path(&p83);
                                                k342.path(&p68);
                                                k342.hash(hs10);
                                                let s81 = match rt.look(&k342) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc86 = zp::Acc::new();
                                                for (h84, t85) in zp::groups(&t77) {
                                                rt.tick();
                                                let mut k88 = rt.key(0xca1468e68f1027fb);
                                                k88.byte(h84);
                                                k88.space(rt, &t85);
                                                k88.path(&p83);
                                                k88.path(&p68);
                                                k88.hash(hs10);
                                                let r87 = match rt.look(&k88) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp90 = [h84];
                                                let p91 = zp::cat_path(&p83, &hp90);
                                                let mut k340 = rt.key(0xb2e4ec75c9553300);
                                                let hs341 = rt.token(&t85);
                                                k340.hash(hs341);
                                                k340.path(&p91);
                                                k340.path(&p68);
                                                k340.hash(hs10);
                                                let s89 = match rt.look(&k340) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc94 = zp::Acc::new();
                                                for (h92, t93) in zp::groups(&t85) {
                                                rt.tick();
                                                let mut k96 = rt.key(0x4d1b138a36aaccff);
                                                k96.byte(h92);
                                                k96.space(rt, &t93);
                                                k96.path(&p91);
                                                k96.path(&p68);
                                                k96.hash(hs10);
                                                let r95 = match rt.look(&k96) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp98 = [h92];
                                                let p99 = zp::cat_path(&p91, &hp98);
                                                let mut k338 = rt.key(0x7bdf7390530f7b2b);
                                                let hs339 = rt.token(&t93);
                                                k338.hash(hs339);
                                                k338.path(&p99);
                                                k338.path(&p68);
                                                k338.hash(hs10);
                                                let s97 = match rt.look(&k338) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc102 = zp::Acc::new();
                                                for (h100, t101) in zp::groups(&t93) {
                                                rt.tick();
                                                let mut k104 = rt.key(0x84208c6facf084d4);
                                                k104.byte(h100);
                                                k104.space(rt, &t101);
                                                k104.path(&p99);
                                                k104.path(&p68);
                                                k104.hash(hs10);
                                                let r103 = match rt.look(&k104) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp106 = [h100];
                                                let p107 = zp::cat_path(&p99, &hp106);
                                                let mut k336 = rt.key(0xb2596780cd5bdcca);
                                                let hs337 = rt.token(&t101);
                                                k336.hash(hs337);
                                                k336.path(&p107);
                                                k336.path(&p68);
                                                k336.hash(hs10);
                                                let s105 = match rt.look(&k336) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc110 = zp::Acc::new();
                                                for (h108, t109) in zp::groups(&t101) {
                                                rt.tick();
                                                let mut k112 = rt.key(0x4da6987f32a42335);
                                                k112.byte(h108);
                                                k112.space(rt, &t109);
                                                k112.path(&p107);
                                                k112.path(&p68);
                                                k112.hash(hs10);
                                                let r111 = match rt.look(&k112) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp114 = [h108];
                                                let p115 = zp::cat_path(&p107, &hp114);
                                                let mut k334 = rt.key(0xefad52a376978341);
                                                let hs335 = rt.token(&t109);
                                                k334.hash(hs335);
                                                k334.path(&p115);
                                                k334.path(&p68);
                                                k334.hash(hs10);
                                                let s113 = match rt.look(&k334) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc118 = zp::Acc::new();
                                                for (h116, t117) in zp::groups(&t109) {
                                                rt.tick();
                                                let mut k120 = rt.key(0x1052ad5c89687cbe);
                                                k120.byte(h116);
                                                k120.space(rt, &t117);
                                                k120.path(&p115);
                                                k120.path(&p68);
                                                k120.hash(hs10);
                                                let r119 = match rt.look(&k120) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp122 = [h116];
                                                let p123 = zp::cat_path(&p115, &hp122);
                                                let mut k332 = rt.key(0xdf98c0f2db9e1834);
                                                let hs333 = rt.token(&t117);
                                                k332.hash(hs333);
                                                k332.path(&p123);
                                                k332.path(&p68);
                                                k332.hash(hs10);
                                                let s121 = match rt.look(&k332) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc126 = zp::Acc::new();
                                                for (h124, t125) in zp::groups(&t117) {
                                                rt.tick();
                                                let mut k128 = rt.key(0x20673f0d2461e7cb);
                                                k128.byte(h124);
                                                k128.space(rt, &t125);
                                                k128.path(&p123);
                                                k128.path(&p68);
                                                k128.hash(hs10);
                                                let r127 = match rt.look(&k128) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp130 = [h124];
                                                let p131 = zp::cat_path(&p123, &hp130);
                                                let p132 = zp::cat_path(&p68, &p131);
                                                let mut k330 = rt.key(0xb2ba89a090e44240);
                                                let hs331 = rt.token(&t125);
                                                k330.hash(hs331);
                                                k330.path(&p132);
                                                k330.hash(hs10);
                                                let s129 = match rt.look(&k330) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc135 = zp::Acc::new();
                                                for (h133, t134) in zp::groups(&t125) {
                                                rt.tick();
                                                let mut k137 = rt.key(0x4d45765f6f1bbdbf);
                                                k137.byte(h133);
                                                k137.space(rt, &t134);
                                                k137.path(&p132);
                                                k137.hash(hs10);
                                                let r136 = match rt.look(&k137) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp139 = [h133];
                                                let mut k328 = rt.key(0x5286fbf59d4efff2);
                                                let hs329 = rt.token(&t134);
                                                k328.hash(hs329);
                                                k328.path(&hp139);
                                                k328.path(&p132);
                                                k328.hash(hs10);
                                                let s138 = match rt.look(&k328) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc142 = zp::Acc::new();
                                                for (h140, t141) in zp::groups(&t134) {
                                                rt.tick();
                                                let mut k144 = rt.key(0xad79040a62b1000d);
                                                k144.byte(h140);
                                                k144.space(rt, &t141);
                                                k144.path(&hp139);
                                                k144.path(&p132);
                                                k144.hash(hs10);
                                                let r143 = match rt.look(&k144) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp146 = [h140];
                                                let p147 = zp::cat_path(&hp139, &hp146);
                                                let mut k326 = rt.key(0xb32e3266cb7bb8a9);
                                                let hs327 = rt.token(&t141);
                                                k326.hash(hs327);
                                                k326.path(&p147);
                                                k326.path(&p132);
                                                k326.hash(hs10);
                                                let s145 = match rt.look(&k326) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc150 = zp::Acc::new();
                                                for (h148, t149) in zp::groups(&t141) {
                                                rt.tick();
                                                let mut k152 = rt.key(0x4cd1cd9934844756);
                                                k152.byte(h148);
                                                k152.space(rt, &t149);
                                                k152.path(&p147);
                                                k152.path(&p132);
                                                k152.hash(hs10);
                                                let r151 = match rt.look(&k152) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp154 = [h148];
                                                let p155 = zp::cat_path(&p147, &hp154);
                                                let mut k324 = rt.key(0xf2a270be3d93fd9e);
                                                let hs325 = rt.token(&t149);
                                                k324.hash(hs325);
                                                k324.path(&p155);
                                                k324.path(&p132);
                                                k324.hash(hs10);
                                                let s153 = match rt.look(&k324) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc158 = zp::Acc::new();
                                                for (h156, t157) in zp::groups(&t149) {
                                                rt.tick();
                                                let mut k160 = rt.key(0x0d5d8f41c26c0261);
                                                k160.byte(h156);
                                                k160.space(rt, &t157);
                                                k160.path(&p155);
                                                k160.path(&p132);
                                                k160.hash(hs10);
                                                let r159 = match rt.look(&k160) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp162 = [h156];
                                                let p163 = zp::cat_path(&p155, &hp162);
                                                let s323 = f167(rt, i, &t157, &p163, &p132, b0);
                                                let v = s323;
                                                rt.keep(k160, &v);
                                                v
                                                  }
                                                };
                                                acc158.add(r159);
                                                }
                                                acc158.done()
                                                    };
                                                    rt.keep(k324, &v);
                                                    v
                                                  }
                                                };
                                                let v = s153;
                                                rt.keep(k152, &v);
                                                v
                                                  }
                                                };
                                                acc150.add(r151);
                                                }
                                                acc150.done()
                                                    };
                                                    rt.keep(k326, &v);
                                                    v
                                                  }
                                                };
                                                let v = s145;
                                                rt.keep(k144, &v);
                                                v
                                                  }
                                                };
                                                acc142.add(r143);
                                                }
                                                acc142.done()
                                                    };
                                                    rt.keep(k328, &v);
                                                    v
                                                  }
                                                };
                                                let v = s138;
                                                rt.keep(k137, &v);
                                                v
                                                  }
                                                };
                                                acc135.add(r136);
                                                }
                                                acc135.done()
                                                    };
                                                    rt.keep(k330, &v);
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
                                                    rt.keep(k332, &v);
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
                                                    rt.keep(k334, &v);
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
                                                    rt.keep(k336, &v);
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
                                                    rt.keep(k338, &v);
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
                                                    rt.keep(k340, &v);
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
                                                    rt.keep(k342, &v);
                                                    v
                                                  }
                                                };
                                                let v = s81;
                                                rt.keep(k80, &v);
                                                v
                                                  }
                                                };
                                                acc78.add(r79);
                                                }
                                                acc78.done()
                                                    };
                                                    rt.keep(k344, &v);
                                                    v
                                                  }
                                                };
                                                let v = s74;
                                                rt.keep(k73, &v);
                                                v
                                                  }
                                                };
                                                acc71.add(r72);
                                                }
                                                acc71.done()
                                                    };
                                                    rt.keep(k346, &v);
                                                    v
                                                  }
                                                };
                                                let v = s66;
                                                rt.keep(k65, &v);
                                                v
                                                  }
                                                };
                                                acc63.add(r64);
                                                }
                                                acc63.done()
                                                    };
                                                    rt.keep(k348, &v);
                                                    v
                                                  }
                                                };
                                                let v = s58;
                                                rt.keep(k57, &v);
                                                v
                                                  }
                                                };
                                                acc55.add(r56);
                                                }
                                                acc55.done()
                                                    };
                                                    rt.keep(k350, &v);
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
                                                    rt.keep(k352, &v);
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
                                                    rt.keep(k354, &v);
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
                                        rt.keep(k356, &v);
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
                            rt.keep(k358, &v);
                            v
                          }
                        };
                        let v = s18;
                        rt.keep(k17, &v);
                        v
                      }
                    };
                    acc15.add(r16);
                  }
                  acc15.done()
                };
                rt.keep(k360, &v);
                v
              }
            };
            let v = s11;
            rt.keep(k9, &v);
            v
          }
        };
        acc7.add(r8);
      }
      acc7.done()
    };
    let s362 = zp::sub(&s4, b1);
    let s363 = zp::union(b1, &s362);
    let s364 = r1s(rt, i, b0, &s363, &s362);
    let s365 = zp::union(b1, &s364);
    let res3 = s365;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn f532(rt: &mut zp::Rt, i: &zp::In, q526: &zp::Space, q529: &[u8], q530: &[u8], q531: &zp::Space) -> zp::Space {
    let hs539 = rt.token(q531);
    let mut k686 = rt.key(0xc22f57fbe2127967);
    let hs687 = rt.token(q526);
    k686.hash(hs687);
    k686.path(q529);
    k686.path(q530);
    k686.hash(hs539);
    let s533 = match rt.look(&k686) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc536 = zp::Acc::new();
          for (h534, t535) in zp::groups(q526) {
            rt.tick();
            let mut k538 = rt.key(0x3dd0a8041ded8698);
            k538.byte(h534);
            k538.space(rt, &t535);
            k538.path(q529);
            k538.path(q530);
            k538.hash(hs539);
            let r537 = match rt.look(&k538) {
              Some(v) => v,
              None => {
                let hp541 = [h534];
                let p542 = zp::cat_path(q529, &hp541);
                let mut k684 = rt.key(0xecca77c1b2fa7840);
                let hs685 = rt.token(&t535);
                k684.hash(hs685);
                k684.path(&p542);
                k684.path(q530);
                k684.hash(hs539);
                let s540 = match rt.look(&k684) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc545 = zp::Acc::new();
                      for (h543, t544) in zp::groups(&t535) {
                        rt.tick();
                        let mut k547 = rt.key(0x1335883e4d0587bf);
                        k547.byte(h543);
                        k547.space(rt, &t544);
                        k547.path(&p542);
                        k547.path(q530);
                        k547.hash(hs539);
                        let r546 = match rt.look(&k547) {
                          Some(v) => v,
                          None => {
                            let hp549 = [h543];
                            let p550 = zp::cat_path(&p542, &hp549);
                            let mut k682 = rt.key(0x1d24fb2634299385);
                            let hs683 = rt.token(&t544);
                            k682.hash(hs683);
                            k682.path(&p550);
                            k682.path(q530);
                            k682.hash(hs539);
                            let s548 = match rt.look(&k682) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc553 = zp::Acc::new();
                                  for (h551, t552) in zp::groups(&t544) {
                                    rt.tick();
                                    let mut k555 = rt.key(0xe2db04d9cbd66c7a);
                                    k555.byte(h551);
                                    k555.space(rt, &t552);
                                    k555.path(&p550);
                                    k555.path(q530);
                                    k555.hash(hs539);
                                    let r554 = match rt.look(&k555) {
                                      Some(v) => v,
                                      None => {
                                        let hp557 = [h551];
                                        let p558 = zp::cat_path(&p550, &hp557);
                                        let mut k680 = rt.key(0xe282a13d0cf60042);
                                        let hs681 = rt.token(&t552);
                                        k680.hash(hs681);
                                        k680.path(&p558);
                                        k680.path(q530);
                                        k680.hash(hs539);
                                        let s556 = match rt.look(&k680) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc561 = zp::Acc::new();
                                              for (h559, t560) in zp::groups(&t552) {
                                                rt.tick();
                                                let mut k563 = rt.key(0x1d7d5ec2f309ffbd);
                                                k563.byte(h559);
                                                k563.space(rt, &t560);
                                                k563.path(&p558);
                                                k563.path(q530);
                                                k563.hash(hs539);
                                                let r562 = match rt.look(&k563) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp565 = [h559];
                                                let p566 = zp::cat_path(&p558, &hp565);
                                                let p567 = zp::cat_path(q530, &p566);
                                                let mut k678 = rt.key(0x5d77065621b0b9c2);
                                                let hs679 = rt.token(&t560);
                                                k678.hash(hs679);
                                                k678.hash(hs539);
                                                k678.path(&p567);
                                                let s564 = match rt.look(&k678) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc570 = zp::Acc::new();
                                                for (h568, t569) in zp::groups(&t560) {
                                                rt.tick();
                                                let mut k572 = rt.key(0xa288f9a9de4f463d);
                                                k572.byte(h568);
                                                k572.space(rt, &t569);
                                                k572.hash(hs539);
                                                k572.path(&p567);
                                                let r571 = match rt.look(&k572) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp574 = [h568];
                                                let mut k676 = rt.key(0xbc82269946e33228);
                                                let hs677 = rt.token(&t569);
                                                k676.hash(hs677);
                                                k676.path(&hp574);
                                                k676.hash(hs539);
                                                k676.path(&p567);
                                                let s573 = match rt.look(&k676) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc577 = zp::Acc::new();
                                                for (h575, t576) in zp::groups(&t569) {
                                                rt.tick();
                                                let mut k579 = rt.key(0x437dd966b91ccdd7);
                                                k579.byte(h575);
                                                k579.space(rt, &t576);
                                                k579.path(&hp574);
                                                k579.hash(hs539);
                                                k579.path(&p567);
                                                let r578 = match rt.look(&k579) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp581 = [h575];
                                                let p582 = zp::cat_path(&hp574, &hp581);
                                                let mut k674 = rt.key(0x190caf4e730ad063);
                                                let hs675 = rt.token(&t576);
                                                k674.hash(hs675);
                                                k674.path(&p582);
                                                k674.hash(hs539);
                                                k674.path(&p567);
                                                let s580 = match rt.look(&k674) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc585 = zp::Acc::new();
                                                for (h583, t584) in zp::groups(&t576) {
                                                rt.tick();
                                                let mut k587 = rt.key(0xe6f350b18cf52f9c);
                                                k587.byte(h583);
                                                k587.space(rt, &t584);
                                                k587.path(&p582);
                                                k587.hash(hs539);
                                                k587.path(&p567);
                                                let r586 = match rt.look(&k587) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp589 = [h583];
                                                let p590 = zp::cat_path(&p582, &hp589);
                                                let mut k672 = rt.key(0x08fe4c3a4be480a4);
                                                let hs673 = rt.token(&t584);
                                                k672.hash(hs673);
                                                k672.path(&p590);
                                                k672.hash(hs539);
                                                k672.path(&p567);
                                                let s588 = match rt.look(&k672) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc593 = zp::Acc::new();
                                                for (h591, t592) in zp::groups(&t584) {
                                                rt.tick();
                                                let mut k595 = rt.key(0xf701b3c5b41b7f5b);
                                                k595.byte(h591);
                                                k595.space(rt, &t592);
                                                k595.path(&p590);
                                                k595.hash(hs539);
                                                k595.path(&p567);
                                                let r594 = match rt.look(&k595) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp597 = [h591];
                                                let p598 = zp::cat_path(&p590, &hp597);
                                                let mut k670 = rt.key(0x1a8edc8fb10f95d1);
                                                let hs671 = rt.token(&t592);
                                                k670.hash(hs671);
                                                k670.path(&p598);
                                                k670.hash(hs539);
                                                k670.path(&p567);
                                                let s596 = match rt.look(&k670) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc601 = zp::Acc::new();
                                                for (h599, t600) in zp::groups(&t592) {
                                                rt.tick();
                                                let mut k603 = rt.key(0xe57123704ef06a2e);
                                                k603.byte(h599);
                                                k603.space(rt, &t600);
                                                k603.path(&p598);
                                                k603.hash(hs539);
                                                k603.path(&p567);
                                                let r602 = match rt.look(&k603) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp605 = [h599];
                                                let p606 = zp::cat_path(&p598, &hp605);
                                                let mut k668 = rt.key(0xf7cce3f40089cb56);
                                                let hs669 = rt.token(&t600);
                                                k668.hash(hs669);
                                                k668.path(&p606);
                                                k668.hash(hs539);
                                                k668.path(&p567);
                                                let s604 = match rt.look(&k668) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc609 = zp::Acc::new();
                                                for (h607, t608) in zp::groups(&t600) {
                                                rt.tick();
                                                let mut k611 = rt.key(0x08331c0bff7634a9);
                                                k611.byte(h607);
                                                k611.space(rt, &t608);
                                                k611.path(&p606);
                                                k611.hash(hs539);
                                                k611.path(&p567);
                                                let r610 = match rt.look(&k611) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp613 = [h607];
                                                let p614 = zp::cat_path(&p606, &hp613);
                                                let mut k666 = rt.key(0xab90e5bcaabcf61f);
                                                let hs667 = rt.token(&t608);
                                                k666.hash(hs667);
                                                k666.path(&p614);
                                                k666.hash(hs539);
                                                k666.path(&p567);
                                                let s612 = match rt.look(&k666) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc617 = zp::Acc::new();
                                                for (h615, t616) in zp::groups(&t608) {
                                                rt.tick();
                                                let mut k619 = rt.key(0x546f1a43554309e0);
                                                k619.byte(h615);
                                                k619.space(rt, &t616);
                                                k619.path(&p614);
                                                k619.hash(hs539);
                                                k619.path(&p567);
                                                let r618 = match rt.look(&k619) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp621 = [h615];
                                                let p622 = zp::cat_path(&p614, &hp621);
                                                let mut k664 = rt.key(0x5547702dcbe79e4e);
                                                let hs665 = rt.token(&t616);
                                                k664.hash(hs665);
                                                k664.hash(hs539);
                                                k664.path(&p622);
                                                k664.path(&p567);
                                                let s620 = match rt.look(&k664) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc625 = zp::Acc::new();
                                                for (h623, t624) in zp::groups(&t616) {
                                                rt.tick();
                                                let s627 = zp::res(q531, &t624);
                                                let s628 = zp::tails_union(&s627);
                                                let s629 = zp::tails_union(&s628);
                                                let s630 = zp::tails_union(&s629);
                                                let s631 = zp::tails_union(&s630);
                                                let s632 = zp::tails_union(&s631);
                                                let s633 = zp::tails_union(&s632);
                                                let s634 = zp::tails_union(&s633);
                                                let s635 = zp::tails_union(&s634);
                                                let s636 = zp::tails_union(&s635);
                                                let s637 = zp::tails_union(&s636);
                                                let s638 = zp::tails_union(&s637);
                                                let s639 = zp::tails_union(&s638);
                                                let s640 = zp::tails_union(&s639);
                                                let s641 = zp::tails_union(&s640);
                                                let s642 = zp::tails_union(&s641);
                                                let s643 = zp::tails_union(&s642);
                                                let s644 = zp::tails_union(&s643);
                                                let s645 = zp::tails_union(&s644);
                                                let s646 = zp::tails_union(&s645);
                                                let s647 = zp::tails_union(&s646);
                                                let s648 = zp::tails_union(&s647);
                                                let s649 = zp::tails_union(&s648);
                                                let s650 = zp::tails_union(&s649);
                                                let s651 = zp::tails_union(&s650);
                                                let s652 = zp::tails_union(&s651);
                                                let s653 = zp::tails_union(&s652);
                                                let s654 = zp::tails_union(&s653);
                                                let s655 = zp::tails_union(&s654);
                                                let s656 = zp::tails_union(&s655);
                                                let s657 = zp::tails_union(&s656);
                                                let s658 = zp::tails_union(&s657);
                                                let s659 = zp::tails_union(&s658);
                                                let hp660 = [h623];
                                                let p661 = zp::cat_path(&p622, &hp660);
                                                let p662 = zp::cat_path(&p567, &p661);
                                                let s663 = zp::wrap(&s659, &p662);
                                                acc625.add(s663);
                                                }
                                                acc625.done()
                                                    };
                                                    rt.keep(k664, &v);
                                                    v
                                                  }
                                                };
                                                let v = s620;
                                                rt.keep(k619, &v);
                                                v
                                                  }
                                                };
                                                acc617.add(r618);
                                                }
                                                acc617.done()
                                                    };
                                                    rt.keep(k666, &v);
                                                    v
                                                  }
                                                };
                                                let v = s612;
                                                rt.keep(k611, &v);
                                                v
                                                  }
                                                };
                                                acc609.add(r610);
                                                }
                                                acc609.done()
                                                    };
                                                    rt.keep(k668, &v);
                                                    v
                                                  }
                                                };
                                                let v = s604;
                                                rt.keep(k603, &v);
                                                v
                                                  }
                                                };
                                                acc601.add(r602);
                                                }
                                                acc601.done()
                                                    };
                                                    rt.keep(k670, &v);
                                                    v
                                                  }
                                                };
                                                let v = s596;
                                                rt.keep(k595, &v);
                                                v
                                                  }
                                                };
                                                acc593.add(r594);
                                                }
                                                acc593.done()
                                                    };
                                                    rt.keep(k672, &v);
                                                    v
                                                  }
                                                };
                                                let v = s588;
                                                rt.keep(k587, &v);
                                                v
                                                  }
                                                };
                                                acc585.add(r586);
                                                }
                                                acc585.done()
                                                    };
                                                    rt.keep(k674, &v);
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
                                                    rt.keep(k676, &v);
                                                    v
                                                  }
                                                };
                                                let v = s573;
                                                rt.keep(k572, &v);
                                                v
                                                  }
                                                };
                                                acc570.add(r571);
                                                }
                                                acc570.done()
                                                    };
                                                    rt.keep(k678, &v);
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
                                            rt.keep(k680, &v);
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
                                rt.keep(k682, &v);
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
                    rt.keep(k684, &v);
                    v
                  }
                };
                let v = s540;
                rt.keep(k538, &v);
                v
              }
            };
            acc536.add(r537);
          }
          acc536.done()
        };
        rt.keep(k686, &v);
        v
      }
    };
    s533
}

fn f892(rt: &mut zp::Rt, i: &zp::In, q886: &zp::Space, q889: &[u8], q890: &[u8], q891: &zp::Space) -> zp::Space {
    let hs899 = rt.token(q891);
    let mut k1046 = rt.key(0xc22f57fbe2127967);
    let hs1047 = rt.token(q886);
    k1046.hash(hs1047);
    k1046.path(q889);
    k1046.path(q890);
    k1046.hash(hs899);
    let s893 = match rt.look(&k1046) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc896 = zp::Acc::new();
          for (h894, t895) in zp::groups(q886) {
            rt.tick();
            let mut k898 = rt.key(0x3dd0a8041ded8698);
            k898.byte(h894);
            k898.space(rt, &t895);
            k898.path(q889);
            k898.path(q890);
            k898.hash(hs899);
            let r897 = match rt.look(&k898) {
              Some(v) => v,
              None => {
                let hp901 = [h894];
                let p902 = zp::cat_path(q889, &hp901);
                let mut k1044 = rt.key(0xecca77c1b2fa7840);
                let hs1045 = rt.token(&t895);
                k1044.hash(hs1045);
                k1044.path(&p902);
                k1044.path(q890);
                k1044.hash(hs899);
                let s900 = match rt.look(&k1044) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc905 = zp::Acc::new();
                      for (h903, t904) in zp::groups(&t895) {
                        rt.tick();
                        let mut k907 = rt.key(0x1335883e4d0587bf);
                        k907.byte(h903);
                        k907.space(rt, &t904);
                        k907.path(&p902);
                        k907.path(q890);
                        k907.hash(hs899);
                        let r906 = match rt.look(&k907) {
                          Some(v) => v,
                          None => {
                            let hp909 = [h903];
                            let p910 = zp::cat_path(&p902, &hp909);
                            let mut k1042 = rt.key(0x1d24fb2634299385);
                            let hs1043 = rt.token(&t904);
                            k1042.hash(hs1043);
                            k1042.path(&p910);
                            k1042.path(q890);
                            k1042.hash(hs899);
                            let s908 = match rt.look(&k1042) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc913 = zp::Acc::new();
                                  for (h911, t912) in zp::groups(&t904) {
                                    rt.tick();
                                    let mut k915 = rt.key(0xe2db04d9cbd66c7a);
                                    k915.byte(h911);
                                    k915.space(rt, &t912);
                                    k915.path(&p910);
                                    k915.path(q890);
                                    k915.hash(hs899);
                                    let r914 = match rt.look(&k915) {
                                      Some(v) => v,
                                      None => {
                                        let hp917 = [h911];
                                        let p918 = zp::cat_path(&p910, &hp917);
                                        let mut k1040 = rt.key(0xe282a13d0cf60042);
                                        let hs1041 = rt.token(&t912);
                                        k1040.hash(hs1041);
                                        k1040.path(&p918);
                                        k1040.path(q890);
                                        k1040.hash(hs899);
                                        let s916 = match rt.look(&k1040) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc921 = zp::Acc::new();
                                              for (h919, t920) in zp::groups(&t912) {
                                                rt.tick();
                                                let mut k923 = rt.key(0x1d7d5ec2f309ffbd);
                                                k923.byte(h919);
                                                k923.space(rt, &t920);
                                                k923.path(&p918);
                                                k923.path(q890);
                                                k923.hash(hs899);
                                                let r922 = match rt.look(&k923) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp925 = [h919];
                                                let p926 = zp::cat_path(&p918, &hp925);
                                                let p927 = zp::cat_path(q890, &p926);
                                                let mut k1038 = rt.key(0x5d77065621b0b9c2);
                                                let hs1039 = rt.token(&t920);
                                                k1038.hash(hs1039);
                                                k1038.hash(hs899);
                                                k1038.path(&p927);
                                                let s924 = match rt.look(&k1038) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc930 = zp::Acc::new();
                                                for (h928, t929) in zp::groups(&t920) {
                                                rt.tick();
                                                let mut k932 = rt.key(0xa288f9a9de4f463d);
                                                k932.byte(h928);
                                                k932.space(rt, &t929);
                                                k932.hash(hs899);
                                                k932.path(&p927);
                                                let r931 = match rt.look(&k932) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp934 = [h928];
                                                let mut k1036 = rt.key(0xbc82269946e33228);
                                                let hs1037 = rt.token(&t929);
                                                k1036.hash(hs1037);
                                                k1036.path(&hp934);
                                                k1036.hash(hs899);
                                                k1036.path(&p927);
                                                let s933 = match rt.look(&k1036) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc937 = zp::Acc::new();
                                                for (h935, t936) in zp::groups(&t929) {
                                                rt.tick();
                                                let mut k939 = rt.key(0x437dd966b91ccdd7);
                                                k939.byte(h935);
                                                k939.space(rt, &t936);
                                                k939.path(&hp934);
                                                k939.hash(hs899);
                                                k939.path(&p927);
                                                let r938 = match rt.look(&k939) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp941 = [h935];
                                                let p942 = zp::cat_path(&hp934, &hp941);
                                                let mut k1034 = rt.key(0x190caf4e730ad063);
                                                let hs1035 = rt.token(&t936);
                                                k1034.hash(hs1035);
                                                k1034.path(&p942);
                                                k1034.hash(hs899);
                                                k1034.path(&p927);
                                                let s940 = match rt.look(&k1034) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc945 = zp::Acc::new();
                                                for (h943, t944) in zp::groups(&t936) {
                                                rt.tick();
                                                let mut k947 = rt.key(0xe6f350b18cf52f9c);
                                                k947.byte(h943);
                                                k947.space(rt, &t944);
                                                k947.path(&p942);
                                                k947.hash(hs899);
                                                k947.path(&p927);
                                                let r946 = match rt.look(&k947) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp949 = [h943];
                                                let p950 = zp::cat_path(&p942, &hp949);
                                                let mut k1032 = rt.key(0x08fe4c3a4be480a4);
                                                let hs1033 = rt.token(&t944);
                                                k1032.hash(hs1033);
                                                k1032.path(&p950);
                                                k1032.hash(hs899);
                                                k1032.path(&p927);
                                                let s948 = match rt.look(&k1032) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc953 = zp::Acc::new();
                                                for (h951, t952) in zp::groups(&t944) {
                                                rt.tick();
                                                let mut k955 = rt.key(0xf701b3c5b41b7f5b);
                                                k955.byte(h951);
                                                k955.space(rt, &t952);
                                                k955.path(&p950);
                                                k955.hash(hs899);
                                                k955.path(&p927);
                                                let r954 = match rt.look(&k955) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp957 = [h951];
                                                let p958 = zp::cat_path(&p950, &hp957);
                                                let mut k1030 = rt.key(0x1a8edc8fb10f95d1);
                                                let hs1031 = rt.token(&t952);
                                                k1030.hash(hs1031);
                                                k1030.path(&p958);
                                                k1030.hash(hs899);
                                                k1030.path(&p927);
                                                let s956 = match rt.look(&k1030) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc961 = zp::Acc::new();
                                                for (h959, t960) in zp::groups(&t952) {
                                                rt.tick();
                                                let mut k963 = rt.key(0xe57123704ef06a2e);
                                                k963.byte(h959);
                                                k963.space(rt, &t960);
                                                k963.path(&p958);
                                                k963.hash(hs899);
                                                k963.path(&p927);
                                                let r962 = match rt.look(&k963) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp965 = [h959];
                                                let p966 = zp::cat_path(&p958, &hp965);
                                                let mut k1028 = rt.key(0xf7cce3f40089cb56);
                                                let hs1029 = rt.token(&t960);
                                                k1028.hash(hs1029);
                                                k1028.path(&p966);
                                                k1028.hash(hs899);
                                                k1028.path(&p927);
                                                let s964 = match rt.look(&k1028) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc969 = zp::Acc::new();
                                                for (h967, t968) in zp::groups(&t960) {
                                                rt.tick();
                                                let mut k971 = rt.key(0x08331c0bff7634a9);
                                                k971.byte(h967);
                                                k971.space(rt, &t968);
                                                k971.path(&p966);
                                                k971.hash(hs899);
                                                k971.path(&p927);
                                                let r970 = match rt.look(&k971) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp973 = [h967];
                                                let p974 = zp::cat_path(&p966, &hp973);
                                                let mut k1026 = rt.key(0xab90e5bcaabcf61f);
                                                let hs1027 = rt.token(&t968);
                                                k1026.hash(hs1027);
                                                k1026.path(&p974);
                                                k1026.hash(hs899);
                                                k1026.path(&p927);
                                                let s972 = match rt.look(&k1026) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc977 = zp::Acc::new();
                                                for (h975, t976) in zp::groups(&t968) {
                                                rt.tick();
                                                let mut k979 = rt.key(0x546f1a43554309e0);
                                                k979.byte(h975);
                                                k979.space(rt, &t976);
                                                k979.path(&p974);
                                                k979.hash(hs899);
                                                k979.path(&p927);
                                                let r978 = match rt.look(&k979) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp981 = [h975];
                                                let p982 = zp::cat_path(&p974, &hp981);
                                                let mut k1024 = rt.key(0x5547702dcbe79e4e);
                                                let hs1025 = rt.token(&t976);
                                                k1024.hash(hs1025);
                                                k1024.hash(hs899);
                                                k1024.path(&p982);
                                                k1024.path(&p927);
                                                let s980 = match rt.look(&k1024) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc985 = zp::Acc::new();
                                                for (h983, t984) in zp::groups(&t976) {
                                                rt.tick();
                                                let s987 = zp::res(q891, &t984);
                                                let s988 = zp::tails_union(&s987);
                                                let s989 = zp::tails_union(&s988);
                                                let s990 = zp::tails_union(&s989);
                                                let s991 = zp::tails_union(&s990);
                                                let s992 = zp::tails_union(&s991);
                                                let s993 = zp::tails_union(&s992);
                                                let s994 = zp::tails_union(&s993);
                                                let s995 = zp::tails_union(&s994);
                                                let s996 = zp::tails_union(&s995);
                                                let s997 = zp::tails_union(&s996);
                                                let s998 = zp::tails_union(&s997);
                                                let s999 = zp::tails_union(&s998);
                                                let s1000 = zp::tails_union(&s999);
                                                let s1001 = zp::tails_union(&s1000);
                                                let s1002 = zp::tails_union(&s1001);
                                                let s1003 = zp::tails_union(&s1002);
                                                let s1004 = zp::tails_union(&s1003);
                                                let s1005 = zp::tails_union(&s1004);
                                                let s1006 = zp::tails_union(&s1005);
                                                let s1007 = zp::tails_union(&s1006);
                                                let s1008 = zp::tails_union(&s1007);
                                                let s1009 = zp::tails_union(&s1008);
                                                let s1010 = zp::tails_union(&s1009);
                                                let s1011 = zp::tails_union(&s1010);
                                                let s1012 = zp::tails_union(&s1011);
                                                let s1013 = zp::tails_union(&s1012);
                                                let s1014 = zp::tails_union(&s1013);
                                                let s1015 = zp::tails_union(&s1014);
                                                let s1016 = zp::tails_union(&s1015);
                                                let s1017 = zp::tails_union(&s1016);
                                                let s1018 = zp::tails_union(&s1017);
                                                let s1019 = zp::tails_union(&s1018);
                                                let hp1020 = [h983];
                                                let p1021 = zp::cat_path(&p982, &hp1020);
                                                let p1022 = zp::cat_path(&p927, &p1021);
                                                let s1023 = zp::wrap(&s1019, &p1022);
                                                acc985.add(s1023);
                                                }
                                                acc985.done()
                                                    };
                                                    rt.keep(k1024, &v);
                                                    v
                                                  }
                                                };
                                                let v = s980;
                                                rt.keep(k979, &v);
                                                v
                                                  }
                                                };
                                                acc977.add(r978);
                                                }
                                                acc977.done()
                                                    };
                                                    rt.keep(k1026, &v);
                                                    v
                                                  }
                                                };
                                                let v = s972;
                                                rt.keep(k971, &v);
                                                v
                                                  }
                                                };
                                                acc969.add(r970);
                                                }
                                                acc969.done()
                                                    };
                                                    rt.keep(k1028, &v);
                                                    v
                                                  }
                                                };
                                                let v = s964;
                                                rt.keep(k963, &v);
                                                v
                                                  }
                                                };
                                                acc961.add(r962);
                                                }
                                                acc961.done()
                                                    };
                                                    rt.keep(k1030, &v);
                                                    v
                                                  }
                                                };
                                                let v = s956;
                                                rt.keep(k955, &v);
                                                v
                                                  }
                                                };
                                                acc953.add(r954);
                                                }
                                                acc953.done()
                                                    };
                                                    rt.keep(k1032, &v);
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
                                                    rt.keep(k1034, &v);
                                                    v
                                                  }
                                                };
                                                let v = s940;
                                                rt.keep(k939, &v);
                                                v
                                                  }
                                                };
                                                acc937.add(r938);
                                                }
                                                acc937.done()
                                                    };
                                                    rt.keep(k1036, &v);
                                                    v
                                                  }
                                                };
                                                let v = s933;
                                                rt.keep(k932, &v);
                                                v
                                                  }
                                                };
                                                acc930.add(r931);
                                                }
                                                acc930.done()
                                                    };
                                                    rt.keep(k1038, &v);
                                                    v
                                                  }
                                                };
                                                let v = s924;
                                                rt.keep(k923, &v);
                                                v
                                                  }
                                                };
                                                acc921.add(r922);
                                              }
                                              acc921.done()
                                            };
                                            rt.keep(k1040, &v);
                                            v
                                          }
                                        };
                                        let v = s916;
                                        rt.keep(k915, &v);
                                        v
                                      }
                                    };
                                    acc913.add(r914);
                                  }
                                  acc913.done()
                                };
                                rt.keep(k1042, &v);
                                v
                              }
                            };
                            let v = s908;
                            rt.keep(k907, &v);
                            v
                          }
                        };
                        acc905.add(r906);
                      }
                      acc905.done()
                    };
                    rt.keep(k1044, &v);
                    v
                  }
                };
                let v = s900;
                rt.keep(k898, &v);
                v
              }
            };
            acc896.add(r897);
          }
          acc896.done()
        };
        rt.keep(k1046, &v);
        v
      }
    };
    s893
}

fn r1s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k366 = rt.key(2);
    k366.space(rt, b0);
    k366.space(rt, b1);
    k366.space(rt, b2);
    if let Some(v) = rt.look(&k366) {
        return v;
    }
    rt.enter();
    let mut same368 = true;
    if same368 {
        let hs375 = rt.token(b0);
        let s369 = {
          let mut acc372 = zp::Acc::new();
          for (h370, t371) in zp::groups(b2) {
            rt.tick();
            let mut k374 = rt.key(0xc156d8454c1e802a);
            k374.byte(h370);
            k374.space(rt, &t371);
            k374.hash(hs375);
            let r373 = match rt.look(&k374) {
              Some(v) => v,
              None => {
                let hp377 = [h370];
                let mut k725 = rt.key(0xc8aae15dbf159ef7);
                let hs726 = rt.token(&t371);
                k725.hash(hs726);
                k725.path(&hp377);
                k725.hash(hs375);
                let s376 = match rt.look(&k725) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc380 = zp::Acc::new();
                      for (h378, t379) in zp::groups(&t371) {
                        rt.tick();
                        let mut k382 = rt.key(0x37551ea240ea6108);
                        k382.byte(h378);
                        k382.space(rt, &t379);
                        k382.path(&hp377);
                        k382.hash(hs375);
                        let r381 = match rt.look(&k382) {
                          Some(v) => v,
                          None => {
                            let hp384 = [h378];
                            let p385 = zp::cat_path(&hp377, &hp384);
                            let mut k723 = rt.key(0xe040f838c1b97e8f);
                            let hs724 = rt.token(&t379);
                            k723.hash(hs724);
                            k723.path(&p385);
                            k723.hash(hs375);
                            let s383 = match rt.look(&k723) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc388 = zp::Acc::new();
                                  for (h386, t387) in zp::groups(&t379) {
                                    rt.tick();
                                    let mut k390 = rt.key(0x1fbf07c73e468170);
                                    k390.byte(h386);
                                    k390.space(rt, &t387);
                                    k390.path(&p385);
                                    k390.hash(hs375);
                                    let r389 = match rt.look(&k390) {
                                      Some(v) => v,
                                      None => {
                                        let hp392 = [h386];
                                        let p393 = zp::cat_path(&p385, &hp392);
                                        let mut k721 = rt.key(0x94c4bb9430bcd1b5);
                                        let hs722 = rt.token(&t387);
                                        k721.hash(hs722);
                                        k721.path(&p393);
                                        k721.hash(hs375);
                                        let s391 = match rt.look(&k721) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc396 = zp::Acc::new();
                                              for (h394, t395) in zp::groups(&t387) {
                                                rt.tick();
                                                let mut k398 = rt.key(0x6b3b446bcf432e4a);
                                                k398.byte(h394);
                                                k398.space(rt, &t395);
                                                k398.path(&p393);
                                                k398.hash(hs375);
                                                let r397 = match rt.look(&k398) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp400 = [h394];
                                                let p401 = zp::cat_path(&p393, &hp400);
                                                let mut k719 = rt.key(0x7a12bfe5aeb8fc05);
                                                let hs720 = rt.token(&t395);
                                                k719.hash(hs720);
                                                k719.path(&p401);
                                                k719.hash(hs375);
                                                let s399 = match rt.look(&k719) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc404 = zp::Acc::new();
                                                for (h402, t403) in zp::groups(&t395) {
                                                rt.tick();
                                                let mut k406 = rt.key(0x85ed401a514703fa);
                                                k406.byte(h402);
                                                k406.space(rt, &t403);
                                                k406.path(&p401);
                                                k406.hash(hs375);
                                                let r405 = match rt.look(&k406) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp408 = [h402];
                                                let p409 = zp::cat_path(&p401, &hp408);
                                                let mut k717 = rt.key(0x00b1c7fc2df378cf);
                                                let hs718 = rt.token(&t403);
                                                k717.hash(hs718);
                                                k717.path(&p409);
                                                k717.hash(hs375);
                                                let s407 = match rt.look(&k717) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc412 = zp::Acc::new();
                                                for (h410, t411) in zp::groups(&t403) {
                                                rt.tick();
                                                let mut k414 = rt.key(0xff4e3803d20c8730);
                                                k414.byte(h410);
                                                k414.space(rt, &t411);
                                                k414.path(&p409);
                                                k414.hash(hs375);
                                                let r413 = match rt.look(&k414) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp416 = [h410];
                                                let p417 = zp::cat_path(&p409, &hp416);
                                                let mut k715 = rt.key(0x53cb390cf6ceb47b);
                                                let hs716 = rt.token(&t411);
                                                k715.hash(hs716);
                                                k715.path(&p417);
                                                k715.hash(hs375);
                                                let s415 = match rt.look(&k715) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc420 = zp::Acc::new();
                                                for (h418, t419) in zp::groups(&t411) {
                                                rt.tick();
                                                let mut k422 = rt.key(0xac34c6f309314b84);
                                                k422.byte(h418);
                                                k422.space(rt, &t419);
                                                k422.path(&p417);
                                                k422.hash(hs375);
                                                let r421 = match rt.look(&k422) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp424 = [h418];
                                                let p425 = zp::cat_path(&p417, &hp424);
                                                let mut k713 = rt.key(0xf9eea3176ee67f3e);
                                                let hs714 = rt.token(&t419);
                                                k713.hash(hs714);
                                                k713.path(&p425);
                                                k713.hash(hs375);
                                                let s423 = match rt.look(&k713) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc428 = zp::Acc::new();
                                                for (h426, t427) in zp::groups(&t419) {
                                                rt.tick();
                                                let mut k430 = rt.key(0x06115ce8911980c1);
                                                k430.byte(h426);
                                                k430.space(rt, &t427);
                                                k430.path(&p425);
                                                k430.hash(hs375);
                                                let r429 = match rt.look(&k430) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp432 = [h426];
                                                let p433 = zp::cat_path(&p425, &hp432);
                                                let mut k711 = rt.key(0x6c6ac83afccd7e49);
                                                let hs712 = rt.token(&t427);
                                                k711.hash(hs712);
                                                k711.path(&p433);
                                                k711.hash(hs375);
                                                let s431 = match rt.look(&k711) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc436 = zp::Acc::new();
                                                for (h434, t435) in zp::groups(&t427) {
                                                rt.tick();
                                                let mut k438 = rt.key(0x939537c5033281b6);
                                                k438.byte(h434);
                                                k438.space(rt, &t435);
                                                k438.path(&p433);
                                                k438.hash(hs375);
                                                let r437 = match rt.look(&k438) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp440 = [h434];
                                                let mut k709 = rt.key(0x05949fe92085f3f0);
                                                let hs710 = rt.token(&t435);
                                                k709.hash(hs710);
                                                k709.path(&hp440);
                                                k709.path(&p433);
                                                k709.hash(hs375);
                                                let s439 = match rt.look(&k709) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc443 = zp::Acc::new();
                                                for (h441, t442) in zp::groups(&t435) {
                                                rt.tick();
                                                let mut k445 = rt.key(0xfa6b6016df7a0c0f);
                                                k445.byte(h441);
                                                k445.space(rt, &t442);
                                                k445.path(&hp440);
                                                k445.path(&p433);
                                                k445.hash(hs375);
                                                let r444 = match rt.look(&k445) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp447 = [h441];
                                                let p448 = zp::cat_path(&hp440, &hp447);
                                                let mut k707 = rt.key(0x35eb971970efd804);
                                                let hs708 = rt.token(&t442);
                                                k707.hash(hs708);
                                                k707.path(&p448);
                                                k707.path(&p433);
                                                k707.hash(hs375);
                                                let s446 = match rt.look(&k707) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc451 = zp::Acc::new();
                                                for (h449, t450) in zp::groups(&t442) {
                                                rt.tick();
                                                let mut k453 = rt.key(0xca1468e68f1027fb);
                                                k453.byte(h449);
                                                k453.space(rt, &t450);
                                                k453.path(&p448);
                                                k453.path(&p433);
                                                k453.hash(hs375);
                                                let r452 = match rt.look(&k453) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp455 = [h449];
                                                let p456 = zp::cat_path(&p448, &hp455);
                                                let mut k705 = rt.key(0xb2e4ec75c9553300);
                                                let hs706 = rt.token(&t450);
                                                k705.hash(hs706);
                                                k705.path(&p456);
                                                k705.path(&p433);
                                                k705.hash(hs375);
                                                let s454 = match rt.look(&k705) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc459 = zp::Acc::new();
                                                for (h457, t458) in zp::groups(&t450) {
                                                rt.tick();
                                                let mut k461 = rt.key(0x4d1b138a36aaccff);
                                                k461.byte(h457);
                                                k461.space(rt, &t458);
                                                k461.path(&p456);
                                                k461.path(&p433);
                                                k461.hash(hs375);
                                                let r460 = match rt.look(&k461) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp463 = [h457];
                                                let p464 = zp::cat_path(&p456, &hp463);
                                                let mut k703 = rt.key(0x7bdf7390530f7b2b);
                                                let hs704 = rt.token(&t458);
                                                k703.hash(hs704);
                                                k703.path(&p464);
                                                k703.path(&p433);
                                                k703.hash(hs375);
                                                let s462 = match rt.look(&k703) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc467 = zp::Acc::new();
                                                for (h465, t466) in zp::groups(&t458) {
                                                rt.tick();
                                                let mut k469 = rt.key(0x84208c6facf084d4);
                                                k469.byte(h465);
                                                k469.space(rt, &t466);
                                                k469.path(&p464);
                                                k469.path(&p433);
                                                k469.hash(hs375);
                                                let r468 = match rt.look(&k469) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp471 = [h465];
                                                let p472 = zp::cat_path(&p464, &hp471);
                                                let mut k701 = rt.key(0xb2596780cd5bdcca);
                                                let hs702 = rt.token(&t466);
                                                k701.hash(hs702);
                                                k701.path(&p472);
                                                k701.path(&p433);
                                                k701.hash(hs375);
                                                let s470 = match rt.look(&k701) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc475 = zp::Acc::new();
                                                for (h473, t474) in zp::groups(&t466) {
                                                rt.tick();
                                                let mut k477 = rt.key(0x4da6987f32a42335);
                                                k477.byte(h473);
                                                k477.space(rt, &t474);
                                                k477.path(&p472);
                                                k477.path(&p433);
                                                k477.hash(hs375);
                                                let r476 = match rt.look(&k477) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp479 = [h473];
                                                let p480 = zp::cat_path(&p472, &hp479);
                                                let mut k699 = rt.key(0xefad52a376978341);
                                                let hs700 = rt.token(&t474);
                                                k699.hash(hs700);
                                                k699.path(&p480);
                                                k699.path(&p433);
                                                k699.hash(hs375);
                                                let s478 = match rt.look(&k699) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc483 = zp::Acc::new();
                                                for (h481, t482) in zp::groups(&t474) {
                                                rt.tick();
                                                let mut k485 = rt.key(0x1052ad5c89687cbe);
                                                k485.byte(h481);
                                                k485.space(rt, &t482);
                                                k485.path(&p480);
                                                k485.path(&p433);
                                                k485.hash(hs375);
                                                let r484 = match rt.look(&k485) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp487 = [h481];
                                                let p488 = zp::cat_path(&p480, &hp487);
                                                let mut k697 = rt.key(0xdf98c0f2db9e1834);
                                                let hs698 = rt.token(&t482);
                                                k697.hash(hs698);
                                                k697.path(&p488);
                                                k697.path(&p433);
                                                k697.hash(hs375);
                                                let s486 = match rt.look(&k697) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc491 = zp::Acc::new();
                                                for (h489, t490) in zp::groups(&t482) {
                                                rt.tick();
                                                let mut k493 = rt.key(0x20673f0d2461e7cb);
                                                k493.byte(h489);
                                                k493.space(rt, &t490);
                                                k493.path(&p488);
                                                k493.path(&p433);
                                                k493.hash(hs375);
                                                let r492 = match rt.look(&k493) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp495 = [h489];
                                                let p496 = zp::cat_path(&p488, &hp495);
                                                let p497 = zp::cat_path(&p433, &p496);
                                                let mut k695 = rt.key(0xb2ba89a090e44240);
                                                let hs696 = rt.token(&t490);
                                                k695.hash(hs696);
                                                k695.path(&p497);
                                                k695.hash(hs375);
                                                let s494 = match rt.look(&k695) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc500 = zp::Acc::new();
                                                for (h498, t499) in zp::groups(&t490) {
                                                rt.tick();
                                                let mut k502 = rt.key(0x4d45765f6f1bbdbf);
                                                k502.byte(h498);
                                                k502.space(rt, &t499);
                                                k502.path(&p497);
                                                k502.hash(hs375);
                                                let r501 = match rt.look(&k502) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp504 = [h498];
                                                let mut k693 = rt.key(0x5286fbf59d4efff2);
                                                let hs694 = rt.token(&t499);
                                                k693.hash(hs694);
                                                k693.path(&hp504);
                                                k693.path(&p497);
                                                k693.hash(hs375);
                                                let s503 = match rt.look(&k693) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc507 = zp::Acc::new();
                                                for (h505, t506) in zp::groups(&t499) {
                                                rt.tick();
                                                let mut k509 = rt.key(0xad79040a62b1000d);
                                                k509.byte(h505);
                                                k509.space(rt, &t506);
                                                k509.path(&hp504);
                                                k509.path(&p497);
                                                k509.hash(hs375);
                                                let r508 = match rt.look(&k509) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp511 = [h505];
                                                let p512 = zp::cat_path(&hp504, &hp511);
                                                let mut k691 = rt.key(0xb32e3266cb7bb8a9);
                                                let hs692 = rt.token(&t506);
                                                k691.hash(hs692);
                                                k691.path(&p512);
                                                k691.path(&p497);
                                                k691.hash(hs375);
                                                let s510 = match rt.look(&k691) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc515 = zp::Acc::new();
                                                for (h513, t514) in zp::groups(&t506) {
                                                rt.tick();
                                                let mut k517 = rt.key(0x4cd1cd9934844756);
                                                k517.byte(h513);
                                                k517.space(rt, &t514);
                                                k517.path(&p512);
                                                k517.path(&p497);
                                                k517.hash(hs375);
                                                let r516 = match rt.look(&k517) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp519 = [h513];
                                                let p520 = zp::cat_path(&p512, &hp519);
                                                let mut k689 = rt.key(0xf2a270be3d93fd9e);
                                                let hs690 = rt.token(&t514);
                                                k689.hash(hs690);
                                                k689.path(&p520);
                                                k689.path(&p497);
                                                k689.hash(hs375);
                                                let s518 = match rt.look(&k689) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc523 = zp::Acc::new();
                                                for (h521, t522) in zp::groups(&t514) {
                                                rt.tick();
                                                let mut k525 = rt.key(0x0d5d8f41c26c0261);
                                                k525.byte(h521);
                                                k525.space(rt, &t522);
                                                k525.path(&p520);
                                                k525.path(&p497);
                                                k525.hash(hs375);
                                                let r524 = match rt.look(&k525) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp527 = [h521];
                                                let p528 = zp::cat_path(&p520, &hp527);
                                                let s688 = f532(rt, i, &t522, &p528, &p497, b0);
                                                let v = s688;
                                                rt.keep(k525, &v);
                                                v
                                                  }
                                                };
                                                acc523.add(r524);
                                                }
                                                acc523.done()
                                                    };
                                                    rt.keep(k689, &v);
                                                    v
                                                  }
                                                };
                                                let v = s518;
                                                rt.keep(k517, &v);
                                                v
                                                  }
                                                };
                                                acc515.add(r516);
                                                }
                                                acc515.done()
                                                    };
                                                    rt.keep(k691, &v);
                                                    v
                                                  }
                                                };
                                                let v = s510;
                                                rt.keep(k509, &v);
                                                v
                                                  }
                                                };
                                                acc507.add(r508);
                                                }
                                                acc507.done()
                                                    };
                                                    rt.keep(k693, &v);
                                                    v
                                                  }
                                                };
                                                let v = s503;
                                                rt.keep(k502, &v);
                                                v
                                                  }
                                                };
                                                acc500.add(r501);
                                                }
                                                acc500.done()
                                                    };
                                                    rt.keep(k695, &v);
                                                    v
                                                  }
                                                };
                                                let v = s494;
                                                rt.keep(k493, &v);
                                                v
                                                  }
                                                };
                                                acc491.add(r492);
                                                }
                                                acc491.done()
                                                    };
                                                    rt.keep(k697, &v);
                                                    v
                                                  }
                                                };
                                                let v = s486;
                                                rt.keep(k485, &v);
                                                v
                                                  }
                                                };
                                                acc483.add(r484);
                                                }
                                                acc483.done()
                                                    };
                                                    rt.keep(k699, &v);
                                                    v
                                                  }
                                                };
                                                let v = s478;
                                                rt.keep(k477, &v);
                                                v
                                                  }
                                                };
                                                acc475.add(r476);
                                                }
                                                acc475.done()
                                                    };
                                                    rt.keep(k701, &v);
                                                    v
                                                  }
                                                };
                                                let v = s470;
                                                rt.keep(k469, &v);
                                                v
                                                  }
                                                };
                                                acc467.add(r468);
                                                }
                                                acc467.done()
                                                    };
                                                    rt.keep(k703, &v);
                                                    v
                                                  }
                                                };
                                                let v = s462;
                                                rt.keep(k461, &v);
                                                v
                                                  }
                                                };
                                                acc459.add(r460);
                                                }
                                                acc459.done()
                                                    };
                                                    rt.keep(k705, &v);
                                                    v
                                                  }
                                                };
                                                let v = s454;
                                                rt.keep(k453, &v);
                                                v
                                                  }
                                                };
                                                acc451.add(r452);
                                                }
                                                acc451.done()
                                                    };
                                                    rt.keep(k707, &v);
                                                    v
                                                  }
                                                };
                                                let v = s446;
                                                rt.keep(k445, &v);
                                                v
                                                  }
                                                };
                                                acc443.add(r444);
                                                }
                                                acc443.done()
                                                    };
                                                    rt.keep(k709, &v);
                                                    v
                                                  }
                                                };
                                                let v = s439;
                                                rt.keep(k438, &v);
                                                v
                                                  }
                                                };
                                                acc436.add(r437);
                                                }
                                                acc436.done()
                                                    };
                                                    rt.keep(k711, &v);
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
                                                    rt.keep(k713, &v);
                                                    v
                                                  }
                                                };
                                                let v = s423;
                                                rt.keep(k422, &v);
                                                v
                                                  }
                                                };
                                                acc420.add(r421);
                                                }
                                                acc420.done()
                                                    };
                                                    rt.keep(k715, &v);
                                                    v
                                                  }
                                                };
                                                let v = s415;
                                                rt.keep(k414, &v);
                                                v
                                                  }
                                                };
                                                acc412.add(r413);
                                                }
                                                acc412.done()
                                                    };
                                                    rt.keep(k717, &v);
                                                    v
                                                  }
                                                };
                                                let v = s407;
                                                rt.keep(k406, &v);
                                                v
                                                  }
                                                };
                                                acc404.add(r405);
                                                }
                                                acc404.done()
                                                    };
                                                    rt.keep(k719, &v);
                                                    v
                                                  }
                                                };
                                                let v = s399;
                                                rt.keep(k398, &v);
                                                v
                                                  }
                                                };
                                                acc396.add(r397);
                                              }
                                              acc396.done()
                                            };
                                            rt.keep(k721, &v);
                                            v
                                          }
                                        };
                                        let v = s391;
                                        rt.keep(k390, &v);
                                        v
                                      }
                                    };
                                    acc388.add(r389);
                                  }
                                  acc388.done()
                                };
                                rt.keep(k723, &v);
                                v
                              }
                            };
                            let v = s383;
                            rt.keep(k382, &v);
                            v
                          }
                        };
                        acc380.add(r381);
                      }
                      acc380.done()
                    };
                    rt.keep(k725, &v);
                    v
                  }
                };
                let v = s376;
                rt.keep(k374, &v);
                v
              }
            };
            acc372.add(r373);
          }
          acc372.done()
        };
        let s727 = zp::sub(&s369, b1);
        let s728 = zp::union(b1, &s727);
        same368 = rt.same(&s728, b1);
    }
    if same368 {
        let hs735 = rt.token(b0);
        let s729 = {
          let mut acc732 = zp::Acc::new();
          for (h730, t731) in zp::groups(b2) {
            rt.tick();
            let mut k734 = rt.key(0xc156d8454c1e802a);
            k734.byte(h730);
            k734.space(rt, &t731);
            k734.hash(hs735);
            let r733 = match rt.look(&k734) {
              Some(v) => v,
              None => {
                let hp737 = [h730];
                let mut k1085 = rt.key(0xc8aae15dbf159ef7);
                let hs1086 = rt.token(&t731);
                k1085.hash(hs1086);
                k1085.path(&hp737);
                k1085.hash(hs735);
                let s736 = match rt.look(&k1085) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc740 = zp::Acc::new();
                      for (h738, t739) in zp::groups(&t731) {
                        rt.tick();
                        let mut k742 = rt.key(0x37551ea240ea6108);
                        k742.byte(h738);
                        k742.space(rt, &t739);
                        k742.path(&hp737);
                        k742.hash(hs735);
                        let r741 = match rt.look(&k742) {
                          Some(v) => v,
                          None => {
                            let hp744 = [h738];
                            let p745 = zp::cat_path(&hp737, &hp744);
                            let mut k1083 = rt.key(0xe040f838c1b97e8f);
                            let hs1084 = rt.token(&t739);
                            k1083.hash(hs1084);
                            k1083.path(&p745);
                            k1083.hash(hs735);
                            let s743 = match rt.look(&k1083) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc748 = zp::Acc::new();
                                  for (h746, t747) in zp::groups(&t739) {
                                    rt.tick();
                                    let mut k750 = rt.key(0x1fbf07c73e468170);
                                    k750.byte(h746);
                                    k750.space(rt, &t747);
                                    k750.path(&p745);
                                    k750.hash(hs735);
                                    let r749 = match rt.look(&k750) {
                                      Some(v) => v,
                                      None => {
                                        let hp752 = [h746];
                                        let p753 = zp::cat_path(&p745, &hp752);
                                        let mut k1081 = rt.key(0x94c4bb9430bcd1b5);
                                        let hs1082 = rt.token(&t747);
                                        k1081.hash(hs1082);
                                        k1081.path(&p753);
                                        k1081.hash(hs735);
                                        let s751 = match rt.look(&k1081) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc756 = zp::Acc::new();
                                              for (h754, t755) in zp::groups(&t747) {
                                                rt.tick();
                                                let mut k758 = rt.key(0x6b3b446bcf432e4a);
                                                k758.byte(h754);
                                                k758.space(rt, &t755);
                                                k758.path(&p753);
                                                k758.hash(hs735);
                                                let r757 = match rt.look(&k758) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp760 = [h754];
                                                let p761 = zp::cat_path(&p753, &hp760);
                                                let mut k1079 = rt.key(0x7a12bfe5aeb8fc05);
                                                let hs1080 = rt.token(&t755);
                                                k1079.hash(hs1080);
                                                k1079.path(&p761);
                                                k1079.hash(hs735);
                                                let s759 = match rt.look(&k1079) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc764 = zp::Acc::new();
                                                for (h762, t763) in zp::groups(&t755) {
                                                rt.tick();
                                                let mut k766 = rt.key(0x85ed401a514703fa);
                                                k766.byte(h762);
                                                k766.space(rt, &t763);
                                                k766.path(&p761);
                                                k766.hash(hs735);
                                                let r765 = match rt.look(&k766) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp768 = [h762];
                                                let p769 = zp::cat_path(&p761, &hp768);
                                                let mut k1077 = rt.key(0x00b1c7fc2df378cf);
                                                let hs1078 = rt.token(&t763);
                                                k1077.hash(hs1078);
                                                k1077.path(&p769);
                                                k1077.hash(hs735);
                                                let s767 = match rt.look(&k1077) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc772 = zp::Acc::new();
                                                for (h770, t771) in zp::groups(&t763) {
                                                rt.tick();
                                                let mut k774 = rt.key(0xff4e3803d20c8730);
                                                k774.byte(h770);
                                                k774.space(rt, &t771);
                                                k774.path(&p769);
                                                k774.hash(hs735);
                                                let r773 = match rt.look(&k774) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp776 = [h770];
                                                let p777 = zp::cat_path(&p769, &hp776);
                                                let mut k1075 = rt.key(0x53cb390cf6ceb47b);
                                                let hs1076 = rt.token(&t771);
                                                k1075.hash(hs1076);
                                                k1075.path(&p777);
                                                k1075.hash(hs735);
                                                let s775 = match rt.look(&k1075) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc780 = zp::Acc::new();
                                                for (h778, t779) in zp::groups(&t771) {
                                                rt.tick();
                                                let mut k782 = rt.key(0xac34c6f309314b84);
                                                k782.byte(h778);
                                                k782.space(rt, &t779);
                                                k782.path(&p777);
                                                k782.hash(hs735);
                                                let r781 = match rt.look(&k782) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp784 = [h778];
                                                let p785 = zp::cat_path(&p777, &hp784);
                                                let mut k1073 = rt.key(0xf9eea3176ee67f3e);
                                                let hs1074 = rt.token(&t779);
                                                k1073.hash(hs1074);
                                                k1073.path(&p785);
                                                k1073.hash(hs735);
                                                let s783 = match rt.look(&k1073) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc788 = zp::Acc::new();
                                                for (h786, t787) in zp::groups(&t779) {
                                                rt.tick();
                                                let mut k790 = rt.key(0x06115ce8911980c1);
                                                k790.byte(h786);
                                                k790.space(rt, &t787);
                                                k790.path(&p785);
                                                k790.hash(hs735);
                                                let r789 = match rt.look(&k790) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp792 = [h786];
                                                let p793 = zp::cat_path(&p785, &hp792);
                                                let mut k1071 = rt.key(0x6c6ac83afccd7e49);
                                                let hs1072 = rt.token(&t787);
                                                k1071.hash(hs1072);
                                                k1071.path(&p793);
                                                k1071.hash(hs735);
                                                let s791 = match rt.look(&k1071) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc796 = zp::Acc::new();
                                                for (h794, t795) in zp::groups(&t787) {
                                                rt.tick();
                                                let mut k798 = rt.key(0x939537c5033281b6);
                                                k798.byte(h794);
                                                k798.space(rt, &t795);
                                                k798.path(&p793);
                                                k798.hash(hs735);
                                                let r797 = match rt.look(&k798) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp800 = [h794];
                                                let mut k1069 = rt.key(0x05949fe92085f3f0);
                                                let hs1070 = rt.token(&t795);
                                                k1069.hash(hs1070);
                                                k1069.path(&hp800);
                                                k1069.path(&p793);
                                                k1069.hash(hs735);
                                                let s799 = match rt.look(&k1069) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc803 = zp::Acc::new();
                                                for (h801, t802) in zp::groups(&t795) {
                                                rt.tick();
                                                let mut k805 = rt.key(0xfa6b6016df7a0c0f);
                                                k805.byte(h801);
                                                k805.space(rt, &t802);
                                                k805.path(&hp800);
                                                k805.path(&p793);
                                                k805.hash(hs735);
                                                let r804 = match rt.look(&k805) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp807 = [h801];
                                                let p808 = zp::cat_path(&hp800, &hp807);
                                                let mut k1067 = rt.key(0x35eb971970efd804);
                                                let hs1068 = rt.token(&t802);
                                                k1067.hash(hs1068);
                                                k1067.path(&p808);
                                                k1067.path(&p793);
                                                k1067.hash(hs735);
                                                let s806 = match rt.look(&k1067) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc811 = zp::Acc::new();
                                                for (h809, t810) in zp::groups(&t802) {
                                                rt.tick();
                                                let mut k813 = rt.key(0xca1468e68f1027fb);
                                                k813.byte(h809);
                                                k813.space(rt, &t810);
                                                k813.path(&p808);
                                                k813.path(&p793);
                                                k813.hash(hs735);
                                                let r812 = match rt.look(&k813) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp815 = [h809];
                                                let p816 = zp::cat_path(&p808, &hp815);
                                                let mut k1065 = rt.key(0xb2e4ec75c9553300);
                                                let hs1066 = rt.token(&t810);
                                                k1065.hash(hs1066);
                                                k1065.path(&p816);
                                                k1065.path(&p793);
                                                k1065.hash(hs735);
                                                let s814 = match rt.look(&k1065) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc819 = zp::Acc::new();
                                                for (h817, t818) in zp::groups(&t810) {
                                                rt.tick();
                                                let mut k821 = rt.key(0x4d1b138a36aaccff);
                                                k821.byte(h817);
                                                k821.space(rt, &t818);
                                                k821.path(&p816);
                                                k821.path(&p793);
                                                k821.hash(hs735);
                                                let r820 = match rt.look(&k821) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp823 = [h817];
                                                let p824 = zp::cat_path(&p816, &hp823);
                                                let mut k1063 = rt.key(0x7bdf7390530f7b2b);
                                                let hs1064 = rt.token(&t818);
                                                k1063.hash(hs1064);
                                                k1063.path(&p824);
                                                k1063.path(&p793);
                                                k1063.hash(hs735);
                                                let s822 = match rt.look(&k1063) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc827 = zp::Acc::new();
                                                for (h825, t826) in zp::groups(&t818) {
                                                rt.tick();
                                                let mut k829 = rt.key(0x84208c6facf084d4);
                                                k829.byte(h825);
                                                k829.space(rt, &t826);
                                                k829.path(&p824);
                                                k829.path(&p793);
                                                k829.hash(hs735);
                                                let r828 = match rt.look(&k829) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp831 = [h825];
                                                let p832 = zp::cat_path(&p824, &hp831);
                                                let mut k1061 = rt.key(0xb2596780cd5bdcca);
                                                let hs1062 = rt.token(&t826);
                                                k1061.hash(hs1062);
                                                k1061.path(&p832);
                                                k1061.path(&p793);
                                                k1061.hash(hs735);
                                                let s830 = match rt.look(&k1061) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc835 = zp::Acc::new();
                                                for (h833, t834) in zp::groups(&t826) {
                                                rt.tick();
                                                let mut k837 = rt.key(0x4da6987f32a42335);
                                                k837.byte(h833);
                                                k837.space(rt, &t834);
                                                k837.path(&p832);
                                                k837.path(&p793);
                                                k837.hash(hs735);
                                                let r836 = match rt.look(&k837) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp839 = [h833];
                                                let p840 = zp::cat_path(&p832, &hp839);
                                                let mut k1059 = rt.key(0xefad52a376978341);
                                                let hs1060 = rt.token(&t834);
                                                k1059.hash(hs1060);
                                                k1059.path(&p840);
                                                k1059.path(&p793);
                                                k1059.hash(hs735);
                                                let s838 = match rt.look(&k1059) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc843 = zp::Acc::new();
                                                for (h841, t842) in zp::groups(&t834) {
                                                rt.tick();
                                                let mut k845 = rt.key(0x1052ad5c89687cbe);
                                                k845.byte(h841);
                                                k845.space(rt, &t842);
                                                k845.path(&p840);
                                                k845.path(&p793);
                                                k845.hash(hs735);
                                                let r844 = match rt.look(&k845) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp847 = [h841];
                                                let p848 = zp::cat_path(&p840, &hp847);
                                                let mut k1057 = rt.key(0xdf98c0f2db9e1834);
                                                let hs1058 = rt.token(&t842);
                                                k1057.hash(hs1058);
                                                k1057.path(&p848);
                                                k1057.path(&p793);
                                                k1057.hash(hs735);
                                                let s846 = match rt.look(&k1057) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc851 = zp::Acc::new();
                                                for (h849, t850) in zp::groups(&t842) {
                                                rt.tick();
                                                let mut k853 = rt.key(0x20673f0d2461e7cb);
                                                k853.byte(h849);
                                                k853.space(rt, &t850);
                                                k853.path(&p848);
                                                k853.path(&p793);
                                                k853.hash(hs735);
                                                let r852 = match rt.look(&k853) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp855 = [h849];
                                                let p856 = zp::cat_path(&p848, &hp855);
                                                let p857 = zp::cat_path(&p793, &p856);
                                                let mut k1055 = rt.key(0xb2ba89a090e44240);
                                                let hs1056 = rt.token(&t850);
                                                k1055.hash(hs1056);
                                                k1055.path(&p857);
                                                k1055.hash(hs735);
                                                let s854 = match rt.look(&k1055) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc860 = zp::Acc::new();
                                                for (h858, t859) in zp::groups(&t850) {
                                                rt.tick();
                                                let mut k862 = rt.key(0x4d45765f6f1bbdbf);
                                                k862.byte(h858);
                                                k862.space(rt, &t859);
                                                k862.path(&p857);
                                                k862.hash(hs735);
                                                let r861 = match rt.look(&k862) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp864 = [h858];
                                                let mut k1053 = rt.key(0x5286fbf59d4efff2);
                                                let hs1054 = rt.token(&t859);
                                                k1053.hash(hs1054);
                                                k1053.path(&hp864);
                                                k1053.path(&p857);
                                                k1053.hash(hs735);
                                                let s863 = match rt.look(&k1053) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc867 = zp::Acc::new();
                                                for (h865, t866) in zp::groups(&t859) {
                                                rt.tick();
                                                let mut k869 = rt.key(0xad79040a62b1000d);
                                                k869.byte(h865);
                                                k869.space(rt, &t866);
                                                k869.path(&hp864);
                                                k869.path(&p857);
                                                k869.hash(hs735);
                                                let r868 = match rt.look(&k869) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp871 = [h865];
                                                let p872 = zp::cat_path(&hp864, &hp871);
                                                let mut k1051 = rt.key(0xb32e3266cb7bb8a9);
                                                let hs1052 = rt.token(&t866);
                                                k1051.hash(hs1052);
                                                k1051.path(&p872);
                                                k1051.path(&p857);
                                                k1051.hash(hs735);
                                                let s870 = match rt.look(&k1051) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc875 = zp::Acc::new();
                                                for (h873, t874) in zp::groups(&t866) {
                                                rt.tick();
                                                let mut k877 = rt.key(0x4cd1cd9934844756);
                                                k877.byte(h873);
                                                k877.space(rt, &t874);
                                                k877.path(&p872);
                                                k877.path(&p857);
                                                k877.hash(hs735);
                                                let r876 = match rt.look(&k877) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp879 = [h873];
                                                let p880 = zp::cat_path(&p872, &hp879);
                                                let mut k1049 = rt.key(0xf2a270be3d93fd9e);
                                                let hs1050 = rt.token(&t874);
                                                k1049.hash(hs1050);
                                                k1049.path(&p880);
                                                k1049.path(&p857);
                                                k1049.hash(hs735);
                                                let s878 = match rt.look(&k1049) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc883 = zp::Acc::new();
                                                for (h881, t882) in zp::groups(&t874) {
                                                rt.tick();
                                                let mut k885 = rt.key(0x0d5d8f41c26c0261);
                                                k885.byte(h881);
                                                k885.space(rt, &t882);
                                                k885.path(&p880);
                                                k885.path(&p857);
                                                k885.hash(hs735);
                                                let r884 = match rt.look(&k885) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp887 = [h881];
                                                let p888 = zp::cat_path(&p880, &hp887);
                                                let s1048 = f892(rt, i, &t882, &p888, &p857, b0);
                                                let v = s1048;
                                                rt.keep(k885, &v);
                                                v
                                                  }
                                                };
                                                acc883.add(r884);
                                                }
                                                acc883.done()
                                                    };
                                                    rt.keep(k1049, &v);
                                                    v
                                                  }
                                                };
                                                let v = s878;
                                                rt.keep(k877, &v);
                                                v
                                                  }
                                                };
                                                acc875.add(r876);
                                                }
                                                acc875.done()
                                                    };
                                                    rt.keep(k1051, &v);
                                                    v
                                                  }
                                                };
                                                let v = s870;
                                                rt.keep(k869, &v);
                                                v
                                                  }
                                                };
                                                acc867.add(r868);
                                                }
                                                acc867.done()
                                                    };
                                                    rt.keep(k1053, &v);
                                                    v
                                                  }
                                                };
                                                let v = s863;
                                                rt.keep(k862, &v);
                                                v
                                                  }
                                                };
                                                acc860.add(r861);
                                                }
                                                acc860.done()
                                                    };
                                                    rt.keep(k1055, &v);
                                                    v
                                                  }
                                                };
                                                let v = s854;
                                                rt.keep(k853, &v);
                                                v
                                                  }
                                                };
                                                acc851.add(r852);
                                                }
                                                acc851.done()
                                                    };
                                                    rt.keep(k1057, &v);
                                                    v
                                                  }
                                                };
                                                let v = s846;
                                                rt.keep(k845, &v);
                                                v
                                                  }
                                                };
                                                acc843.add(r844);
                                                }
                                                acc843.done()
                                                    };
                                                    rt.keep(k1059, &v);
                                                    v
                                                  }
                                                };
                                                let v = s838;
                                                rt.keep(k837, &v);
                                                v
                                                  }
                                                };
                                                acc835.add(r836);
                                                }
                                                acc835.done()
                                                    };
                                                    rt.keep(k1061, &v);
                                                    v
                                                  }
                                                };
                                                let v = s830;
                                                rt.keep(k829, &v);
                                                v
                                                  }
                                                };
                                                acc827.add(r828);
                                                }
                                                acc827.done()
                                                    };
                                                    rt.keep(k1063, &v);
                                                    v
                                                  }
                                                };
                                                let v = s822;
                                                rt.keep(k821, &v);
                                                v
                                                  }
                                                };
                                                acc819.add(r820);
                                                }
                                                acc819.done()
                                                    };
                                                    rt.keep(k1065, &v);
                                                    v
                                                  }
                                                };
                                                let v = s814;
                                                rt.keep(k813, &v);
                                                v
                                                  }
                                                };
                                                acc811.add(r812);
                                                }
                                                acc811.done()
                                                    };
                                                    rt.keep(k1067, &v);
                                                    v
                                                  }
                                                };
                                                let v = s806;
                                                rt.keep(k805, &v);
                                                v
                                                  }
                                                };
                                                acc803.add(r804);
                                                }
                                                acc803.done()
                                                    };
                                                    rt.keep(k1069, &v);
                                                    v
                                                  }
                                                };
                                                let v = s799;
                                                rt.keep(k798, &v);
                                                v
                                                  }
                                                };
                                                acc796.add(r797);
                                                }
                                                acc796.done()
                                                    };
                                                    rt.keep(k1071, &v);
                                                    v
                                                  }
                                                };
                                                let v = s791;
                                                rt.keep(k790, &v);
                                                v
                                                  }
                                                };
                                                acc788.add(r789);
                                                }
                                                acc788.done()
                                                    };
                                                    rt.keep(k1073, &v);
                                                    v
                                                  }
                                                };
                                                let v = s783;
                                                rt.keep(k782, &v);
                                                v
                                                  }
                                                };
                                                acc780.add(r781);
                                                }
                                                acc780.done()
                                                    };
                                                    rt.keep(k1075, &v);
                                                    v
                                                  }
                                                };
                                                let v = s775;
                                                rt.keep(k774, &v);
                                                v
                                                  }
                                                };
                                                acc772.add(r773);
                                                }
                                                acc772.done()
                                                    };
                                                    rt.keep(k1077, &v);
                                                    v
                                                  }
                                                };
                                                let v = s767;
                                                rt.keep(k766, &v);
                                                v
                                                  }
                                                };
                                                acc764.add(r765);
                                                }
                                                acc764.done()
                                                    };
                                                    rt.keep(k1079, &v);
                                                    v
                                                  }
                                                };
                                                let v = s759;
                                                rt.keep(k758, &v);
                                                v
                                                  }
                                                };
                                                acc756.add(r757);
                                              }
                                              acc756.done()
                                            };
                                            rt.keep(k1081, &v);
                                            v
                                          }
                                        };
                                        let v = s751;
                                        rt.keep(k750, &v);
                                        v
                                      }
                                    };
                                    acc748.add(r749);
                                  }
                                  acc748.done()
                                };
                                rt.keep(k1083, &v);
                                v
                              }
                            };
                            let v = s743;
                            rt.keep(k742, &v);
                            v
                          }
                        };
                        acc740.add(r741);
                      }
                      acc740.done()
                    };
                    rt.keep(k1085, &v);
                    v
                  }
                };
                let v = s736;
                rt.keep(k734, &v);
                v
              }
            };
            acc732.add(r733);
          }
          acc732.done()
        };
        let s1087 = zp::sub(&s729, b1);
        same368 = rt.same(&s1087, b2);
    }
    let res367 = if same368 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k366, &res367);
    res367
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 0, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "17106145ab5ea9b00cff", run: p0::run, consts: 0, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
