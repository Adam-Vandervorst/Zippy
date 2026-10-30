// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key f5d93ac6a18fd289e9b2
// inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0.0"
//   K[1] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.1.1"
//   K[2] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1.0.0.1"
//   K[3] = "0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.0.1"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn f149(rt: &mut zp::Rt, i: &zp::In, q140: &zp::Space, q143: &[u8], q144: &[u8], q145: &zp::Space, q146: &zp::Space, q147: &zp::Space, q148: &zp::Space) -> zp::Space {
    let hs308 = rt.token(q145);
    let hs309 = rt.token(q146);
    let hs310 = rt.token(q147);
    let hs311 = rt.token(q148);
    let mut k332 = rt.key(0xd65d2fd685f22924);
    let hs333 = rt.token(q140);
    k332.hash(hs333);
    k332.path(q143);
    k332.path(q144);
    k332.hash(hs308);
    k332.hash(hs309);
    k332.hash(hs310);
    k332.hash(hs311);
    let s150 = match rt.look(&k332) {
      Some(v) => v,
      None => {
        let v = {
          let mut acc153 = zp::Acc::new();
          for (h151, t152) in zp::groups(q140) {
            rt.tick();
            let hp156 = [h151];
            let p157 = zp::cat_path(q143, &hp156);
            let mut k330 = rt.key(0x2165703e2971043f);
            let hs331 = rt.token(&t152);
            k330.hash(hs331);
            k330.path(&p157);
            k330.path(q144);
            k330.hash(hs308);
            k330.hash(hs309);
            k330.hash(hs310);
            k330.hash(hs311);
            let s155 = match rt.look(&k330) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc160 = zp::Acc::new();
                  for (h158, t159) in zp::groups(&t152) {
                    rt.tick();
                    let hp163 = [h158];
                    let p164 = zp::cat_path(&p157, &hp163);
                    let mut k328 = rt.key(0x70151cd1549a875e);
                    let hs329 = rt.token(&t159);
                    k328.hash(hs329);
                    k328.path(&p164);
                    k328.path(q144);
                    k328.hash(hs308);
                    k328.hash(hs309);
                    k328.hash(hs310);
                    k328.hash(hs311);
                    let s162 = match rt.look(&k328) {
                      Some(v) => v,
                      None => {
                        let v = {
                          let mut acc167 = zp::Acc::new();
                          for (h165, t166) in zp::groups(&t159) {
                            rt.tick();
                            let hp170 = [h165];
                            let p171 = zp::cat_path(&p164, &hp170);
                            let mut k326 = rt.key(0x4b85ffe1b2b7ce65);
                            let hs327 = rt.token(&t166);
                            k326.hash(hs327);
                            k326.path(&p171);
                            k326.path(q144);
                            k326.hash(hs308);
                            k326.hash(hs309);
                            k326.hash(hs310);
                            k326.hash(hs311);
                            let s169 = match rt.look(&k326) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc174 = zp::Acc::new();
                                  for (h172, t173) in zp::groups(&t166) {
                                    rt.tick();
                                    let hp177 = [h172];
                                    let p178 = zp::cat_path(&p171, &hp177);
                                    let p179 = zp::cat_path(q144, &p178);
                                    let mut k324 = rt.key(0x03995849f95112e5);
                                    let hs325 = rt.token(&t173);
                                    k324.hash(hs325);
                                    k324.path(&p179);
                                    k324.hash(hs308);
                                    k324.hash(hs309);
                                    k324.hash(hs310);
                                    k324.hash(hs311);
                                    let s176 = match rt.look(&k324) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc182 = zp::Acc::new();
                                          for (h180, t181) in zp::groups(&t173) {
                                            rt.tick();
                                            let hp185 = [h180];
                                            let mut k322 = rt.key(0xe05eda82d3747877);
                                            let hs323 = rt.token(&t181);
                                            k322.hash(hs323);
                                            k322.path(&hp185);
                                            k322.path(&p179);
                                            k322.hash(hs308);
                                            k322.hash(hs309);
                                            k322.hash(hs310);
                                            k322.hash(hs311);
                                            let s184 = match rt.look(&k322) {
                                              Some(v) => v,
                                              None => {
                                                let v = {
                                                let mut acc188 = zp::Acc::new();
                                                for (h186, t187) in zp::groups(&t181) {
                                                rt.tick();
                                                let hp191 = [h186];
                                                let p192 = zp::cat_path(&hp185, &hp191);
                                                let mut k320 = rt.key(0xd53633bb7e7839d8);
                                                let hs321 = rt.token(&t187);
                                                k320.hash(hs321);
                                                k320.path(&p192);
                                                k320.path(&p179);
                                                k320.hash(hs308);
                                                k320.hash(hs309);
                                                k320.hash(hs310);
                                                k320.hash(hs311);
                                                let s190 = match rt.look(&k320) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc195 = zp::Acc::new();
                                                for (h193, t194) in zp::groups(&t187) {
                                                rt.tick();
                                                let hp198 = [h193];
                                                let p199 = zp::cat_path(&p192, &hp198);
                                                let mut k318 = rt.key(0xfbdd14da65f067ab);
                                                let hs319 = rt.token(&t194);
                                                k318.hash(hs319);
                                                k318.path(&p199);
                                                k318.path(&p179);
                                                k318.hash(hs308);
                                                k318.hash(hs309);
                                                k318.hash(hs310);
                                                k318.hash(hs311);
                                                let s197 = match rt.look(&k318) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc202 = zp::Acc::new();
                                                for (h200, t201) in zp::groups(&t194) {
                                                rt.tick();
                                                let hp205 = [h200];
                                                let p206 = zp::cat_path(&p199, &hp205);
                                                let mut k316 = rt.key(0x63b3bea8bdcb1f02);
                                                let hs317 = rt.token(&t201);
                                                k316.hash(hs317);
                                                k316.path(&p206);
                                                k316.path(&p179);
                                                k316.hash(hs308);
                                                k316.hash(hs309);
                                                k316.hash(hs310);
                                                k316.hash(hs311);
                                                let s204 = match rt.look(&k316) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc209 = zp::Acc::new();
                                                for (h207, t208) in zp::groups(&t201) {
                                                rt.tick();
                                                let hp212 = [h207];
                                                let p213 = zp::cat_path(&p206, &hp212);
                                                let mut k314 = rt.key(0x3accf0f1b607d4e1);
                                                let hs315 = rt.token(&t208);
                                                k314.hash(hs315);
                                                k314.path(&p213);
                                                k314.path(&p179);
                                                k314.hash(hs308);
                                                k314.hash(hs309);
                                                k314.hash(hs310);
                                                k314.hash(hs311);
                                                let s211 = match rt.look(&k314) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc216 = zp::Acc::new();
                                                for (h214, t215) in zp::groups(&t208) {
                                                rt.tick();
                                                let hp219 = [h214];
                                                let p220 = zp::cat_path(&p213, &hp219);
                                                let mut k312 = rt.key(0x23a16b8153c962cc);
                                                let hs313 = rt.token(&t215);
                                                k312.hash(hs313);
                                                k312.path(&p220);
                                                k312.path(&p179);
                                                k312.hash(hs308);
                                                k312.hash(hs309);
                                                k312.hash(hs310);
                                                k312.hash(hs311);
                                                let s218 = match rt.look(&k312) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc223 = zp::Acc::new();
                                                for (h221, t222) in zp::groups(&t215) {
                                                rt.tick();
                                                let hp226 = [h221];
                                                let p227 = zp::cat_path(&p220, &hp226);
                                                let mut k306 = rt.key(0xe72179552b8ab549);
                                                let hs307 = rt.token(&t222);
                                                k306.hash(hs307);
                                                k306.path(&p227);
                                                k306.path(&p179);
                                                k306.hash(hs308);
                                                k306.hash(hs309);
                                                k306.hash(hs310);
                                                k306.hash(hs311);
                                                let s225 = match rt.look(&k306) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc230 = zp::Acc::new();
                                                for (h228, t229) in zp::groups(&t222) {
                                                rt.tick();
                                                let hp232 = [h228];
                                                let p233 = zp::cat_path(&p227, &hp232);
                                                let p234 = zp::cat_path(&p179, &p233);
                                                let p235 = zp::cat_path(&i.k[0], &p234);
                                                let s236 = zp::unwrap(q145, &p235);
                                                let s237 = zp::res(q146, &s236);
                                                let s238 = zp::tails_union(&s237);
                                                let s239 = zp::tails_union(&s238);
                                                let s240 = zp::tails_union(&s239);
                                                let s241 = zp::tails_union(&s240);
                                                let s242 = zp::tails_union(&s241);
                                                let s243 = zp::tails_union(&s242);
                                                let s244 = zp::tails_union(&s243);
                                                let s245 = zp::tails_union(&s244);
                                                let s246 = zp::tails_union(&s245);
                                                let s247 = zp::tails_union(&s246);
                                                let s248 = zp::tails_union(&s247);
                                                let s249 = zp::tails_union(&s248);
                                                let s250 = zp::tails_union(&s249);
                                                let s251 = zp::tails_union(&s250);
                                                let s252 = zp::tails_union(&s251);
                                                let s253 = zp::tails_union(&s252);
                                                let s254 = zp::tails_union(&s253);
                                                let s255 = zp::tails_union(&s254);
                                                let s256 = zp::tails_union(&s255);
                                                let s257 = zp::tails_union(&s256);
                                                let s258 = zp::tails_union(&s257);
                                                let s259 = zp::tails_union(&s258);
                                                let s260 = zp::tails_union(&s259);
                                                let s261 = zp::tails_union(&s260);
                                                let s262 = zp::tails_union(&s261);
                                                let s263 = zp::tails_union(&s262);
                                                let s264 = zp::tails_union(&s263);
                                                let s265 = zp::tails_union(&s264);
                                                let s266 = zp::tails_union(&s265);
                                                let s267 = zp::tails_union(&s266);
                                                let s268 = zp::tails_union(&s267);
                                                let s269 = zp::tails_union(&s268);
                                                let s270 = zp::res(q147, &s269);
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
                                                let s295 = zp::tails_union(&s294);
                                                let s296 = zp::tails_union(&s295);
                                                let s297 = zp::tails_union(&s296);
                                                let s298 = zp::tails_union(&s297);
                                                let s299 = zp::tails_union(&s298);
                                                let s300 = zp::tails_union(&s299);
                                                let s301 = zp::tails_union(&s300);
                                                let s302 = zp::tails_union(&s301);
                                                let s303 = zp::sub(&s302, &s236);
                                                let s304 = zp::inter(&s303, q148);
                                                let s305 = zp::wrap(&s304, &p234);
                                                acc230.add(s305);
                                                }
                                                acc230.done()
                                                    };
                                                    rt.keep(k306, &v);
                                                    v
                                                  }
                                                };
                                                acc223.add(s225);
                                                }
                                                acc223.done()
                                                    };
                                                    rt.keep(k312, &v);
                                                    v
                                                  }
                                                };
                                                acc216.add(s218);
                                                }
                                                acc216.done()
                                                    };
                                                    rt.keep(k314, &v);
                                                    v
                                                  }
                                                };
                                                acc209.add(s211);
                                                }
                                                acc209.done()
                                                    };
                                                    rt.keep(k316, &v);
                                                    v
                                                  }
                                                };
                                                acc202.add(s204);
                                                }
                                                acc202.done()
                                                    };
                                                    rt.keep(k318, &v);
                                                    v
                                                  }
                                                };
                                                acc195.add(s197);
                                                }
                                                acc195.done()
                                                    };
                                                    rt.keep(k320, &v);
                                                    v
                                                  }
                                                };
                                                acc188.add(s190);
                                                }
                                                acc188.done()
                                                };
                                                rt.keep(k322, &v);
                                                v
                                              }
                                            };
                                            acc182.add(s184);
                                          }
                                          acc182.done()
                                        };
                                        rt.keep(k324, &v);
                                        v
                                      }
                                    };
                                    acc174.add(s176);
                                  }
                                  acc174.done()
                                };
                                rt.keep(k326, &v);
                                v
                              }
                            };
                            acc167.add(s169);
                          }
                          acc167.done()
                        };
                        rt.keep(k328, &v);
                        v
                      }
                    };
                    acc160.add(s162);
                  }
                  acc160.done()
                };
                rt.keep(k330, &v);
                v
              }
            };
            acc153.add(s155);
          }
          acc153.done()
        };
        rt.keep(k332, &v);
        v
      }
    };
    s150
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s8 = zp::unwrap(&i.m[1], &i.k[0]);
    let s9 = zp::unwrap(&i.m[1], &i.k[1]);
    let s10 = zp::unwrap(&i.m[1], &i.k[2]);
    let hs337 = rt.token(&i.m[1]);
    let hs338 = rt.token(&s8);
    let hs339 = rt.token(&s9);
    let hs340 = rt.token(&s10);
    let s1 = {
      let mut acc4 = zp::Acc::new();
      for (h2, t3) in zp::groups(&i.m[0]) {
        rt.tick();
        let hp7 = [h2];
        let mut k375 = rt.key(0x12309769441502d4);
        let hs376 = rt.token(&t3);
        k375.hash(hs376);
        k375.path(&hp7);
        k375.hash(hs337);
        k375.hash(hs338);
        k375.hash(hs339);
        k375.hash(hs340);
        let s6 = match rt.look(&k375) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc13 = zp::Acc::new();
              for (h11, t12) in zp::groups(&t3) {
                rt.tick();
                let hp16 = [h11];
                let p17 = zp::cat_path(&hp7, &hp16);
                let mut k373 = rt.key(0x625a31c94a1e731c);
                let hs374 = rt.token(&t12);
                k373.hash(hs374);
                k373.path(&p17);
                k373.hash(hs337);
                k373.hash(hs338);
                k373.hash(hs339);
                k373.hash(hs340);
                let s15 = match rt.look(&k373) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc20 = zp::Acc::new();
                      for (h18, t19) in zp::groups(&t12) {
                        rt.tick();
                        let hp23 = [h18];
                        let p24 = zp::cat_path(&p17, &hp23);
                        let mut k371 = rt.key(0xa3e87b4090eed4ee);
                        let hs372 = rt.token(&t19);
                        k371.hash(hs372);
                        k371.path(&p24);
                        k371.hash(hs337);
                        k371.hash(hs338);
                        k371.hash(hs339);
                        k371.hash(hs340);
                        let s22 = match rt.look(&k371) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc27 = zp::Acc::new();
                              for (h25, t26) in zp::groups(&t19) {
                                rt.tick();
                                let hp30 = [h25];
                                let p31 = zp::cat_path(&p24, &hp30);
                                let mut k369 = rt.key(0xe7001b7df953c8de);
                                let hs370 = rt.token(&t26);
                                k369.hash(hs370);
                                k369.path(&p31);
                                k369.hash(hs337);
                                k369.hash(hs338);
                                k369.hash(hs339);
                                k369.hash(hs340);
                                let s29 = match rt.look(&k369) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc34 = zp::Acc::new();
                                      for (h32, t33) in zp::groups(&t26) {
                                        rt.tick();
                                        let hp37 = [h32];
                                        let p38 = zp::cat_path(&p31, &hp37);
                                        let mut k367 = rt.key(0x66518ed52bcc45dc);
                                        let hs368 = rt.token(&t33);
                                        k367.hash(hs368);
                                        k367.path(&p38);
                                        k367.hash(hs337);
                                        k367.hash(hs338);
                                        k367.hash(hs339);
                                        k367.hash(hs340);
                                        let s36 = match rt.look(&k367) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc41 = zp::Acc::new();
                                              for (h39, t40) in zp::groups(&t33) {
                                                rt.tick();
                                                let hp44 = [h39];
                                                let p45 = zp::cat_path(&p38, &hp44);
                                                let mut k365 = rt.key(0xccb4cb8436327fa0);
                                                let hs366 = rt.token(&t40);
                                                k365.hash(hs366);
                                                k365.path(&p45);
                                                k365.hash(hs337);
                                                k365.hash(hs338);
                                                k365.hash(hs339);
                                                k365.hash(hs340);
                                                let s43 = match rt.look(&k365) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc48 = zp::Acc::new();
                                                for (h46, t47) in zp::groups(&t40) {
                                                rt.tick();
                                                let hp51 = [h46];
                                                let p52 = zp::cat_path(&p45, &hp51);
                                                let mut k363 = rt.key(0x6f64c0ffef90d719);
                                                let hs364 = rt.token(&t47);
                                                k363.hash(hs364);
                                                k363.path(&p52);
                                                k363.hash(hs337);
                                                k363.hash(hs338);
                                                k363.hash(hs339);
                                                k363.hash(hs340);
                                                let s50 = match rt.look(&k363) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc55 = zp::Acc::new();
                                                for (h53, t54) in zp::groups(&t47) {
                                                rt.tick();
                                                let hp58 = [h53];
                                                let p59 = zp::cat_path(&p52, &hp58);
                                                let mut k361 = rt.key(0x235454f55e2917ea);
                                                let hs362 = rt.token(&t54);
                                                k361.hash(hs362);
                                                k361.path(&p59);
                                                k361.hash(hs337);
                                                k361.hash(hs338);
                                                k361.hash(hs339);
                                                k361.hash(hs340);
                                                let s57 = match rt.look(&k361) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc62 = zp::Acc::new();
                                                for (h60, t61) in zp::groups(&t54) {
                                                rt.tick();
                                                let hp65 = [h60];
                                                let mut k359 = rt.key(0x5e430a80cdd3624f);
                                                let hs360 = rt.token(&t61);
                                                k359.hash(hs360);
                                                k359.path(&hp65);
                                                k359.path(&p59);
                                                k359.hash(hs337);
                                                k359.hash(hs338);
                                                k359.hash(hs339);
                                                k359.hash(hs340);
                                                let s64 = match rt.look(&k359) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc68 = zp::Acc::new();
                                                for (h66, t67) in zp::groups(&t61) {
                                                rt.tick();
                                                let hp71 = [h66];
                                                let p72 = zp::cat_path(&hp65, &hp71);
                                                let mut k357 = rt.key(0xe1718458b13843cb);
                                                let hs358 = rt.token(&t67);
                                                k357.hash(hs358);
                                                k357.path(&p72);
                                                k357.path(&p59);
                                                k357.hash(hs337);
                                                k357.hash(hs338);
                                                k357.hash(hs339);
                                                k357.hash(hs340);
                                                let s70 = match rt.look(&k357) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc75 = zp::Acc::new();
                                                for (h73, t74) in zp::groups(&t67) {
                                                rt.tick();
                                                let hp78 = [h73];
                                                let p79 = zp::cat_path(&p72, &hp78);
                                                let mut k355 = rt.key(0xc7279bb28339a07f);
                                                let hs356 = rt.token(&t74);
                                                k355.hash(hs356);
                                                k355.path(&p79);
                                                k355.path(&p59);
                                                k355.hash(hs337);
                                                k355.hash(hs338);
                                                k355.hash(hs339);
                                                k355.hash(hs340);
                                                let s77 = match rt.look(&k355) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc82 = zp::Acc::new();
                                                for (h80, t81) in zp::groups(&t74) {
                                                rt.tick();
                                                let hp85 = [h80];
                                                let p86 = zp::cat_path(&p79, &hp85);
                                                let mut k353 = rt.key(0x28231fd9c19c6eb0);
                                                let hs354 = rt.token(&t81);
                                                k353.hash(hs354);
                                                k353.path(&p86);
                                                k353.path(&p59);
                                                k353.hash(hs337);
                                                k353.hash(hs338);
                                                k353.hash(hs339);
                                                k353.hash(hs340);
                                                let s84 = match rt.look(&k353) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc89 = zp::Acc::new();
                                                for (h87, t88) in zp::groups(&t81) {
                                                rt.tick();
                                                let hp92 = [h87];
                                                let p93 = zp::cat_path(&p86, &hp92);
                                                let mut k351 = rt.key(0xc2456de057fe747d);
                                                let hs352 = rt.token(&t88);
                                                k351.hash(hs352);
                                                k351.path(&p93);
                                                k351.path(&p59);
                                                k351.hash(hs337);
                                                k351.hash(hs338);
                                                k351.hash(hs339);
                                                k351.hash(hs340);
                                                let s91 = match rt.look(&k351) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc96 = zp::Acc::new();
                                                for (h94, t95) in zp::groups(&t88) {
                                                rt.tick();
                                                let hp99 = [h94];
                                                let p100 = zp::cat_path(&p93, &hp99);
                                                let mut k349 = rt.key(0xfaabe7927e15ae52);
                                                let hs350 = rt.token(&t95);
                                                k349.hash(hs350);
                                                k349.path(&p100);
                                                k349.path(&p59);
                                                k349.hash(hs337);
                                                k349.hash(hs338);
                                                k349.hash(hs339);
                                                k349.hash(hs340);
                                                let s98 = match rt.look(&k349) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc103 = zp::Acc::new();
                                                for (h101, t102) in zp::groups(&t95) {
                                                rt.tick();
                                                let hp106 = [h101];
                                                let p107 = zp::cat_path(&p100, &hp106);
                                                let mut k347 = rt.key(0xa41fc8c6503fb75b);
                                                let hs348 = rt.token(&t102);
                                                k347.hash(hs348);
                                                k347.path(&p107);
                                                k347.path(&p59);
                                                k347.hash(hs337);
                                                k347.hash(hs338);
                                                k347.hash(hs339);
                                                k347.hash(hs340);
                                                let s105 = match rt.look(&k347) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc110 = zp::Acc::new();
                                                for (h108, t109) in zp::groups(&t102) {
                                                rt.tick();
                                                let hp113 = [h108];
                                                let p114 = zp::cat_path(&p107, &hp113);
                                                let p115 = zp::cat_path(&p59, &p114);
                                                let mut k345 = rt.key(0x67ac3a062805023f);
                                                let hs346 = rt.token(&t109);
                                                k345.hash(hs346);
                                                k345.path(&p115);
                                                k345.hash(hs337);
                                                k345.hash(hs338);
                                                k345.hash(hs339);
                                                k345.hash(hs340);
                                                let s112 = match rt.look(&k345) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc118 = zp::Acc::new();
                                                for (h116, t117) in zp::groups(&t109) {
                                                rt.tick();
                                                let hp121 = [h116];
                                                let mut k343 = rt.key(0x005219ce453ef875);
                                                let hs344 = rt.token(&t117);
                                                k343.hash(hs344);
                                                k343.path(&hp121);
                                                k343.path(&p115);
                                                k343.hash(hs337);
                                                k343.hash(hs338);
                                                k343.hash(hs339);
                                                k343.hash(hs340);
                                                let s120 = match rt.look(&k343) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc124 = zp::Acc::new();
                                                for (h122, t123) in zp::groups(&t117) {
                                                rt.tick();
                                                let hp127 = [h122];
                                                let p128 = zp::cat_path(&hp121, &hp127);
                                                let mut k341 = rt.key(0xca36a1012df2cd0a);
                                                let hs342 = rt.token(&t123);
                                                k341.hash(hs342);
                                                k341.path(&p128);
                                                k341.path(&p115);
                                                k341.hash(hs337);
                                                k341.hash(hs338);
                                                k341.hash(hs339);
                                                k341.hash(hs340);
                                                let s126 = match rt.look(&k341) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc131 = zp::Acc::new();
                                                for (h129, t130) in zp::groups(&t123) {
                                                rt.tick();
                                                let hp134 = [h129];
                                                let p135 = zp::cat_path(&p128, &hp134);
                                                let mut k335 = rt.key(0x3c80d0e803f09839);
                                                let hs336 = rt.token(&t130);
                                                k335.hash(hs336);
                                                k335.path(&p135);
                                                k335.path(&p115);
                                                k335.hash(hs337);
                                                k335.hash(hs338);
                                                k335.hash(hs339);
                                                k335.hash(hs340);
                                                let s133 = match rt.look(&k335) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc138 = zp::Acc::new();
                                                for (h136, t137) in zp::groups(&t130) {
                                                rt.tick();
                                                let hp141 = [h136];
                                                let p142 = zp::cat_path(&p135, &hp141);
                                                let s334 = f149(rt, i, &t137, &p142, &p115, &i.m[1], &s8, &s9, &s10);
                                                acc138.add(s334);
                                                }
                                                acc138.done()
                                                    };
                                                    rt.keep(k335, &v);
                                                    v
                                                  }
                                                };
                                                acc131.add(s133);
                                                }
                                                acc131.done()
                                                    };
                                                    rt.keep(k341, &v);
                                                    v
                                                  }
                                                };
                                                acc124.add(s126);
                                                }
                                                acc124.done()
                                                    };
                                                    rt.keep(k343, &v);
                                                    v
                                                  }
                                                };
                                                acc118.add(s120);
                                                }
                                                acc118.done()
                                                    };
                                                    rt.keep(k345, &v);
                                                    v
                                                  }
                                                };
                                                acc110.add(s112);
                                                }
                                                acc110.done()
                                                    };
                                                    rt.keep(k347, &v);
                                                    v
                                                  }
                                                };
                                                acc103.add(s105);
                                                }
                                                acc103.done()
                                                    };
                                                    rt.keep(k349, &v);
                                                    v
                                                  }
                                                };
                                                acc96.add(s98);
                                                }
                                                acc96.done()
                                                    };
                                                    rt.keep(k351, &v);
                                                    v
                                                  }
                                                };
                                                acc89.add(s91);
                                                }
                                                acc89.done()
                                                    };
                                                    rt.keep(k353, &v);
                                                    v
                                                  }
                                                };
                                                acc82.add(s84);
                                                }
                                                acc82.done()
                                                    };
                                                    rt.keep(k355, &v);
                                                    v
                                                  }
                                                };
                                                acc75.add(s77);
                                                }
                                                acc75.done()
                                                    };
                                                    rt.keep(k357, &v);
                                                    v
                                                  }
                                                };
                                                acc68.add(s70);
                                                }
                                                acc68.done()
                                                    };
                                                    rt.keep(k359, &v);
                                                    v
                                                  }
                                                };
                                                acc62.add(s64);
                                                }
                                                acc62.done()
                                                    };
                                                    rt.keep(k361, &v);
                                                    v
                                                  }
                                                };
                                                acc55.add(s57);
                                                }
                                                acc55.done()
                                                    };
                                                    rt.keep(k363, &v);
                                                    v
                                                  }
                                                };
                                                acc48.add(s50);
                                                }
                                                acc48.done()
                                                    };
                                                    rt.keep(k365, &v);
                                                    v
                                                  }
                                                };
                                                acc41.add(s43);
                                              }
                                              acc41.done()
                                            };
                                            rt.keep(k367, &v);
                                            v
                                          }
                                        };
                                        acc34.add(s36);
                                      }
                                      acc34.done()
                                    };
                                    rt.keep(k369, &v);
                                    v
                                  }
                                };
                                acc27.add(s29);
                              }
                              acc27.done()
                            };
                            rt.keep(k371, &v);
                            v
                          }
                        };
                        acc20.add(s22);
                      }
                      acc20.done()
                    };
                    rt.keep(k373, &v);
                    v
                  }
                };
                acc13.add(s15);
              }
              acc13.done()
            };
            rt.keep(k375, &v);
            v
          }
        };
        acc4.add(s6);
      }
      acc4.done()
    };
    let s377 = zp::wrap(&s1, &i.k[3]);
    s377
}
// inputs: K 4, L 0, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f5d93ac6a18fd289e9b2", run: p0::run, consts: 4, lits: 0, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
