// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key b26a6173a1f7fc410b66
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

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
    let hs10 = rt.token(b0);
    let s4 = {
      let mut acc7 = zp::Acc::new();
      for (h5, t6) in zp::groups(b2) {
        rt.tick();
        let mut k9 = rt.key(0xfb509b5ee6d0ca90);
        k9.byte(h5);
        k9.space(rt, &t6);
        k9.hash(hs10);
        let r8 = match rt.look(&k9) {
          Some(v) => v,
          None => {
            let hp12 = [h5];
            let mut k45 = rt.key(0x1868cc4f121c71e1);
            let hs46 = rt.token(&t6);
            k45.hash(hs46);
            k45.path(&hp12);
            k45.hash(hs10);
            let s11 = match rt.look(&k45) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc15 = zp::Acc::new();
                  for (h13, t14) in zp::groups(&t6) {
                    rt.tick();
                    let mut k17 = rt.key(0xe79733b0ede38e1e);
                    k17.byte(h13);
                    k17.space(rt, &t14);
                    k17.path(&hp12);
                    k17.hash(hs10);
                    let r16 = match rt.look(&k17) {
                      Some(v) => v,
                      None => {
                        let hp19 = [h13];
                        let p20 = zp::cat_path(&hp12, &hp19);
                        let mut k43 = rt.key(0x0ff5acb25d5b9809);
                        let hs44 = rt.token(&t14);
                        k43.hash(hs44);
                        k43.path(&p20);
                        k43.hash(hs10);
                        let s18 = match rt.look(&k43) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc23 = zp::Acc::new();
                              for (h21, t22) in zp::groups(&t14) {
                                rt.tick();
                                let mut k25 = rt.key(0xf00a534da2a467f6);
                                k25.byte(h21);
                                k25.space(rt, &t22);
                                k25.path(&p20);
                                k25.hash(hs10);
                                let r24 = match rt.look(&k25) {
                                  Some(v) => v,
                                  None => {
                                    let hp27 = [h21];
                                    let p28 = zp::cat_path(&p20, &hp27);
                                    let mut k41 = rt.key(0x544f565d5bcc6101);
                                    let hs42 = rt.token(&t22);
                                    k41.hash(hs42);
                                    k41.hash(hs10);
                                    k41.path(&p28);
                                    let s26 = match rt.look(&k41) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc31 = zp::Acc::new();
                                          for (h29, t30) in zp::groups(&t22) {
                                            rt.tick();
                                            let s33 = zp::res(b0, &t30);
                                            let s34 = zp::tails_union(&s33);
                                            let s35 = zp::tails_union(&s34);
                                            let s36 = zp::tails_union(&s35);
                                            let s37 = zp::tails_union(&s36);
                                            let hp38 = [h29];
                                            let p39 = zp::cat_path(&p28, &hp38);
                                            let s40 = zp::wrap(&s37, &p39);
                                            acc31.add(s40);
                                          }
                                          acc31.done()
                                        };
                                        rt.keep(k41, &v);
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
                            rt.keep(k43, &v);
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
                rt.keep(k45, &v);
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
    let s47 = zp::sub(&s4, b1);
    let s48 = zp::union(b1, &s47);
    let s49 = r1s(rt, i, b0, &s48, &s47);
    let s50 = zp::union(b1, &s49);
    let res3 = s50;
    rt.leave();
    rt.keep(k2, &res3);
    res3
}

fn r1s(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k51 = rt.key(2);
    k51.space(rt, b0);
    k51.space(rt, b1);
    k51.space(rt, b2);
    if let Some(v) = rt.look(&k51) {
        return v;
    }
    rt.enter();
    let mut same53 = true;
    if same53 {
        let hs60 = rt.token(b0);
        let s54 = {
          let mut acc57 = zp::Acc::new();
          for (h55, t56) in zp::groups(b2) {
            rt.tick();
            let mut k59 = rt.key(0xfb509b5ee6d0ca90);
            k59.byte(h55);
            k59.space(rt, &t56);
            k59.hash(hs60);
            let r58 = match rt.look(&k59) {
              Some(v) => v,
              None => {
                let hp62 = [h55];
                let mut k95 = rt.key(0x1868cc4f121c71e1);
                let hs96 = rt.token(&t56);
                k95.hash(hs96);
                k95.path(&hp62);
                k95.hash(hs60);
                let s61 = match rt.look(&k95) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc65 = zp::Acc::new();
                      for (h63, t64) in zp::groups(&t56) {
                        rt.tick();
                        let mut k67 = rt.key(0xe79733b0ede38e1e);
                        k67.byte(h63);
                        k67.space(rt, &t64);
                        k67.path(&hp62);
                        k67.hash(hs60);
                        let r66 = match rt.look(&k67) {
                          Some(v) => v,
                          None => {
                            let hp69 = [h63];
                            let p70 = zp::cat_path(&hp62, &hp69);
                            let mut k93 = rt.key(0x0ff5acb25d5b9809);
                            let hs94 = rt.token(&t64);
                            k93.hash(hs94);
                            k93.path(&p70);
                            k93.hash(hs60);
                            let s68 = match rt.look(&k93) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc73 = zp::Acc::new();
                                  for (h71, t72) in zp::groups(&t64) {
                                    rt.tick();
                                    let mut k75 = rt.key(0xf00a534da2a467f6);
                                    k75.byte(h71);
                                    k75.space(rt, &t72);
                                    k75.path(&p70);
                                    k75.hash(hs60);
                                    let r74 = match rt.look(&k75) {
                                      Some(v) => v,
                                      None => {
                                        let hp77 = [h71];
                                        let p78 = zp::cat_path(&p70, &hp77);
                                        let mut k91 = rt.key(0x544f565d5bcc6101);
                                        let hs92 = rt.token(&t72);
                                        k91.hash(hs92);
                                        k91.hash(hs60);
                                        k91.path(&p78);
                                        let s76 = match rt.look(&k91) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc81 = zp::Acc::new();
                                              for (h79, t80) in zp::groups(&t72) {
                                                rt.tick();
                                                let s83 = zp::res(b0, &t80);
                                                let s84 = zp::tails_union(&s83);
                                                let s85 = zp::tails_union(&s84);
                                                let s86 = zp::tails_union(&s85);
                                                let s87 = zp::tails_union(&s86);
                                                let hp88 = [h79];
                                                let p89 = zp::cat_path(&p78, &hp88);
                                                let s90 = zp::wrap(&s87, &p89);
                                                acc81.add(s90);
                                              }
                                              acc81.done()
                                            };
                                            rt.keep(k91, &v);
                                            v
                                          }
                                        };
                                        let v = s76;
                                        rt.keep(k75, &v);
                                        v
                                      }
                                    };
                                    acc73.add(r74);
                                  }
                                  acc73.done()
                                };
                                rt.keep(k93, &v);
                                v
                              }
                            };
                            let v = s68;
                            rt.keep(k67, &v);
                            v
                          }
                        };
                        acc65.add(r66);
                      }
                      acc65.done()
                    };
                    rt.keep(k95, &v);
                    v
                  }
                };
                let v = s61;
                rt.keep(k59, &v);
                v
              }
            };
            acc57.add(r58);
          }
          acc57.done()
        };
        let s97 = zp::sub(&s54, b1);
        let s98 = zp::union(b1, &s97);
        same53 = rt.same(&s98, b1);
    }
    if same53 {
        let hs105 = rt.token(b0);
        let s99 = {
          let mut acc102 = zp::Acc::new();
          for (h100, t101) in zp::groups(b2) {
            rt.tick();
            let mut k104 = rt.key(0xfb509b5ee6d0ca90);
            k104.byte(h100);
            k104.space(rt, &t101);
            k104.hash(hs105);
            let r103 = match rt.look(&k104) {
              Some(v) => v,
              None => {
                let hp107 = [h100];
                let mut k140 = rt.key(0x1868cc4f121c71e1);
                let hs141 = rt.token(&t101);
                k140.hash(hs141);
                k140.path(&hp107);
                k140.hash(hs105);
                let s106 = match rt.look(&k140) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc110 = zp::Acc::new();
                      for (h108, t109) in zp::groups(&t101) {
                        rt.tick();
                        let mut k112 = rt.key(0xe79733b0ede38e1e);
                        k112.byte(h108);
                        k112.space(rt, &t109);
                        k112.path(&hp107);
                        k112.hash(hs105);
                        let r111 = match rt.look(&k112) {
                          Some(v) => v,
                          None => {
                            let hp114 = [h108];
                            let p115 = zp::cat_path(&hp107, &hp114);
                            let mut k138 = rt.key(0x0ff5acb25d5b9809);
                            let hs139 = rt.token(&t109);
                            k138.hash(hs139);
                            k138.path(&p115);
                            k138.hash(hs105);
                            let s113 = match rt.look(&k138) {
                              Some(v) => v,
                              None => {
                                let v = {
                                  let mut acc118 = zp::Acc::new();
                                  for (h116, t117) in zp::groups(&t109) {
                                    rt.tick();
                                    let mut k120 = rt.key(0xf00a534da2a467f6);
                                    k120.byte(h116);
                                    k120.space(rt, &t117);
                                    k120.path(&p115);
                                    k120.hash(hs105);
                                    let r119 = match rt.look(&k120) {
                                      Some(v) => v,
                                      None => {
                                        let hp122 = [h116];
                                        let p123 = zp::cat_path(&p115, &hp122);
                                        let mut k136 = rt.key(0x544f565d5bcc6101);
                                        let hs137 = rt.token(&t117);
                                        k136.hash(hs137);
                                        k136.hash(hs105);
                                        k136.path(&p123);
                                        let s121 = match rt.look(&k136) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc126 = zp::Acc::new();
                                              for (h124, t125) in zp::groups(&t117) {
                                                rt.tick();
                                                let s128 = zp::res(b0, &t125);
                                                let s129 = zp::tails_union(&s128);
                                                let s130 = zp::tails_union(&s129);
                                                let s131 = zp::tails_union(&s130);
                                                let s132 = zp::tails_union(&s131);
                                                let hp133 = [h124];
                                                let p134 = zp::cat_path(&p123, &hp133);
                                                let s135 = zp::wrap(&s132, &p134);
                                                acc126.add(s135);
                                              }
                                              acc126.done()
                                            };
                                            rt.keep(k136, &v);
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
                                rt.keep(k138, &v);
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
                    rt.keep(k140, &v);
                    v
                  }
                };
                let v = s106;
                rt.keep(k104, &v);
                v
              }
            };
            acc102.add(r103);
          }
          acc102.done()
        };
        let s142 = zp::sub(&s99, b1);
        same53 = rt.same(&s142, b2);
    }
    let res52 = if same53 {
        b1.clone()
    } else {
        r0(rt, i, b0, b1, b2)
    };
    rt.leave();
    rt.keep(k51, &res52);
    res52
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, i, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
// inputs: K 0, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "b26a6173a1f7fc410b66", run: p0::run, consts: 0, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
