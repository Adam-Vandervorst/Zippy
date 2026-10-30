// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key ec2c4d4746b8aec226e7
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.04"
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k142 = rt.key(1);
    k142.space(rt, b0);
    k142.space(rt, b1);
    k142.space(rt, b2);
    if let Some(v) = rt.look(&k142) {
        return v;
    }
    rt.enter();
    let s145 = zp::range(b2, 1, 2);
    let hs151 = rt.token(b0);
    let hs152 = rt.token(b2);
    let hs153 = rt.token(b1);
    let s144 = {
      let mut acc148 = zp::Acc::new();
      for (h146, t147) in zp::groups(&s145) {
        rt.tick();
        let mut k150 = rt.key(0x46d5a092845e2532);
        k150.byte(h146);
        k150.space(rt, &t147);
        k150.hash(hs151);
        k150.hash(hs152);
        k150.hash(hs153);
        let r149 = match rt.look(&k150) {
          Some(v) => v,
          None => {
            let hp155 = [h146];
            let mut k197 = rt.key(0xbede82af1c725420);
            let hs198 = rt.token(&t147);
            k197.hash(hs198);
            k197.path(&hp155);
            k197.hash(hs151);
            k197.hash(hs152);
            k197.hash(hs153);
            let s154 = match rt.look(&k197) {
              Some(v) => v,
              None => {
                let v = {
                  let mut acc158 = zp::Acc::new();
                  for (h156, t157) in zp::groups(&t147) {
                    rt.tick();
                    let mut k160 = rt.key(0x41217d50e38dabdf);
                    k160.byte(h156);
                    k160.space(rt, &t157);
                    k160.path(&hp155);
                    k160.hash(hs151);
                    k160.hash(hs152);
                    k160.hash(hs153);
                    let r159 = match rt.look(&k160) {
                      Some(v) => v,
                      None => {
                        let hp162 = [h156];
                        let p163 = zp::cat_path(&hp155, &hp162);
                        let mut k195 = rt.key(0x6c87870cd9db6c88);
                        let hs196 = rt.token(&t157);
                        k195.hash(hs196);
                        k195.path(&p163);
                        k195.hash(hs151);
                        k195.hash(hs152);
                        k195.hash(hs153);
                        let s161 = match rt.look(&k195) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc166 = zp::Acc::new();
                              for (h164, t165) in zp::groups(&t157) {
                                rt.tick();
                                let mut k168 = rt.key(0x937878f326249377);
                                k168.byte(h164);
                                k168.space(rt, &t165);
                                k168.path(&p163);
                                k168.hash(hs151);
                                k168.hash(hs152);
                                k168.hash(hs153);
                                let r167 = match rt.look(&k168) {
                                  Some(v) => v,
                                  None => {
                                    let hp170 = [h164];
                                    let p171 = zp::cat_path(&p163, &hp170);
                                    let mut k193 = rt.key(0x845341e65b5d5040);
                                    let hs194 = rt.token(&t165);
                                    k193.hash(hs194);
                                    k193.path(&p171);
                                    k193.hash(hs151);
                                    k193.hash(hs152);
                                    k193.hash(hs153);
                                    let s169 = match rt.look(&k193) {
                                      Some(v) => v,
                                      None => {
                                        let v = {
                                          let mut acc174 = zp::Acc::new();
                                          for (h172, t173) in zp::groups(&t165) {
                                            rt.tick();
                                            let mut k176 = rt.key(0x7bacbe19a4a2afbf);
                                            k176.byte(h172);
                                            k176.space(rt, &t173);
                                            k176.path(&p171);
                                            k176.hash(hs151);
                                            k176.hash(hs152);
                                            k176.hash(hs153);
                                            let r175 = match rt.look(&k176) {
                                              Some(v) => v,
                                              None => {
                                                let hp177 = [h172];
                                                let p178 = zp::cat_path(&p171, &hp177);
                                                let s179 = zp::single(&p178);
                                                let s180 = r1(rt, i, b0, b2, &s179);
                                                let s181 = r1(rt, i, b1, b2, &s179);
                                                let s182 = zp::inter(&s180, &s181);
                                                let s183 = zp::sub(&s182, &s179);
                                                let s184 = zp::wrap(&s183, &p178);
                                                let s185 = zp::sub(&s180, &s181);
                                                let s186 = r0(rt, i, b0, b1, &s185);
                                                let s187 = zp::sub(&s181, &s180);
                                                let s188 = r0(rt, i, b0, b1, &s187);
                                                let s189 = zp::sub(b2, &s180);
                                                let s190 = zp::sub(&s189, &s181);
                                                let s191 = r0(rt, i, b0, b1, &s190);
                                                let s192 = zp::union_all(&[&s184, &s186, &s188, &s191]);
                                                let v = s192;
                                                rt.keep(k176, &v);
                                                v
                                              }
                                            };
                                            acc174.add(r175);
                                          }
                                          acc174.done()
                                        };
                                        rt.keep(k193, &v);
                                        v
                                      }
                                    };
                                    let v = s169;
                                    rt.keep(k168, &v);
                                    v
                                  }
                                };
                                acc166.add(r167);
                              }
                              acc166.done()
                            };
                            rt.keep(k195, &v);
                            v
                          }
                        };
                        let v = s161;
                        rt.keep(k160, &v);
                        v
                      }
                    };
                    acc158.add(r159);
                  }
                  acc158.done()
                };
                rt.keep(k197, &v);
                v
              }
            };
            let v = s154;
            rt.keep(k150, &v);
            v
          }
        };
        acc148.add(r149);
      }
      acc148.done()
    };
    let res143 = s144;
    rt.leave();
    rt.keep(k142, &res143);
    res143
}

fn r1(rt: &mut zp::Rt, i: &zp::In, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let mut k199 = rt.key(2);
    k199.space(rt, b0);
    k199.space(rt, b1);
    k199.space(rt, b2);
    if let Some(v) = rt.look(&k199) {
        return v;
    }
    rt.enter();
    let s201 = {
      let mut cur202 = b2.clone();
      loop {
        rt.tick();
        let step203 = {
          let s204 = zp::inter(&cur202, b1);
          let s205 = zp::inter(&cur202, b1);
          let s206 = zp::res(b0, &s205);
          let s207 = zp::tails_union(&s206);
          let s208 = zp::tails_union(&s207);
          let s209 = zp::tails_union(&s208);
          let s210 = zp::tails_union(&s209);
          let s211 = zp::inter(&s210, b1);
          let s212 = zp::union(&s204, &s211);
          s212
        };
        if !zp::grow(&mut cur202, step203) {
          break;
        }
      }
      cur202
    };
    let res200 = s201;
    rt.leave();
    rt.keep(k199, &res200);
    res200
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], &i.k[0]);
    let s2 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s1) {
        rt.tick();
        let hp8 = [h3];
        let mut k70 = rt.key(0x89d40ed1274818d3);
        let hs71 = rt.token(&t4);
        k70.hash(hs71);
        k70.path(&hp8);
        let s7 = match rt.look(&k70) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp14 = [h9];
                let p15 = zp::cat_path(&hp8, &hp14);
                let mut k68 = rt.key(0x76d15552e4881a61);
                let hs69 = rt.token(&t10);
                k68.hash(hs69);
                k68.path(&p15);
                let s13 = match rt.look(&k68) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc18 = zp::Acc::new();
                      for (h16, t17) in zp::groups(&t10) {
                        rt.tick();
                        let hp21 = [h16];
                        let p22 = zp::cat_path(&p15, &hp21);
                        let mut k66 = rt.key(0xfb7ddceed760f251);
                        let hs67 = rt.token(&t17);
                        k66.hash(hs67);
                        k66.path(&p22);
                        let s20 = match rt.look(&k66) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc25 = zp::Acc::new();
                              for (h23, t24) in zp::groups(&t17) {
                                rt.tick();
                                let hp28 = [h23];
                                let p29 = zp::cat_path(&p22, &hp28);
                                let mut k64 = rt.key(0x91ffebe4d1cf3f9f);
                                let hs65 = rt.token(&t24);
                                k64.hash(hs65);
                                k64.path(&p29);
                                let s27 = match rt.look(&k64) {
                                  Some(v) => v,
                                  None => {
                                    let v = {
                                      let mut acc32 = zp::Acc::new();
                                      for (h30, t31) in zp::groups(&t24) {
                                        rt.tick();
                                        let hp35 = [h30];
                                        let mut k62 = rt.key(0xe132a2cc05e7dd15);
                                        let hs63 = rt.token(&t31);
                                        k62.hash(hs63);
                                        k62.path(&hp35);
                                        k62.path(&p29);
                                        let s34 = match rt.look(&k62) {
                                          Some(v) => v,
                                          None => {
                                            let v = {
                                              let mut acc38 = zp::Acc::new();
                                              for (h36, t37) in zp::groups(&t31) {
                                                rt.tick();
                                                let hp41 = [h36];
                                                let p42 = zp::cat_path(&hp35, &hp41);
                                                let mut k60 = rt.key(0x6f4321fc9951c872);
                                                let hs61 = rt.token(&t37);
                                                k60.hash(hs61);
                                                k60.path(&p42);
                                                k60.path(&p29);
                                                let s40 = match rt.look(&k60) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc45 = zp::Acc::new();
                                                for (h43, t44) in zp::groups(&t37) {
                                                rt.tick();
                                                let hp48 = [h43];
                                                let p49 = zp::cat_path(&p42, &hp48);
                                                let mut k58 = rt.key(0x081e24ab50ff1179);
                                                let hs59 = rt.token(&t44);
                                                k58.hash(hs59);
                                                k58.path(&p49);
                                                k58.path(&p29);
                                                let s47 = match rt.look(&k58) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc52 = zp::Acc::new();
                                                for (h50, t51) in zp::groups(&t44) {
                                                rt.tick();
                                                let hp54 = [h50];
                                                let p55 = zp::cat_path(&p49, &hp54);
                                                let p56 = zp::cat_path(&p55, &p29);
                                                let s57 = zp::single(&p56);
                                                acc52.add(s57);
                                                }
                                                acc52.done()
                                                    };
                                                    rt.keep(k58, &v);
                                                    v
                                                  }
                                                };
                                                acc45.add(s47);
                                                }
                                                acc45.done()
                                                    };
                                                    rt.keep(k60, &v);
                                                    v
                                                  }
                                                };
                                                acc38.add(s40);
                                              }
                                              acc38.done()
                                            };
                                            rt.keep(k62, &v);
                                            v
                                          }
                                        };
                                        acc32.add(s34);
                                      }
                                      acc32.done()
                                    };
                                    rt.keep(k64, &v);
                                    v
                                  }
                                };
                                acc25.add(s27);
                              }
                              acc25.done()
                            };
                            rt.keep(k66, &v);
                            v
                          }
                        };
                        acc18.add(s20);
                      }
                      acc18.done()
                    };
                    rt.keep(k68, &v);
                    v
                  }
                };
                acc11.add(s13);
              }
              acc11.done()
            };
            rt.keep(k70, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s72 = {
      let mut acc75 = zp::Acc::new();
      for (h73, t74) in zp::groups(&s1) {
        rt.tick();
        let hp78 = [h73];
        let mut k104 = rt.key(0xc9703ca84b2002b3);
        let hs105 = rt.token(&t74);
        k104.hash(hs105);
        k104.path(&hp78);
        let s77 = match rt.look(&k104) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc81 = zp::Acc::new();
              for (h79, t80) in zp::groups(&t74) {
                rt.tick();
                let hp84 = [h79];
                let p85 = zp::cat_path(&hp78, &hp84);
                let mut k102 = rt.key(0xfd7fbea61b37def9);
                let hs103 = rt.token(&t80);
                k102.hash(hs103);
                k102.path(&p85);
                let s83 = match rt.look(&k102) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc88 = zp::Acc::new();
                      for (h86, t87) in zp::groups(&t80) {
                        rt.tick();
                        let hp91 = [h86];
                        let p92 = zp::cat_path(&p85, &hp91);
                        let mut k100 = rt.key(0x10e6290c941aaceb);
                        let hs101 = rt.token(&t87);
                        k100.hash(hs101);
                        k100.path(&p92);
                        let s90 = match rt.look(&k100) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc95 = zp::Acc::new();
                              for (h93, t94) in zp::groups(&t87) {
                                rt.tick();
                                let hp97 = [h93];
                                let p98 = zp::cat_path(&p92, &hp97);
                                let s99 = zp::single(&p98);
                                acc95.add(s99);
                              }
                              acc95.done()
                            };
                            rt.keep(k100, &v);
                            v
                          }
                        };
                        acc88.add(s90);
                      }
                      acc88.done()
                    };
                    rt.keep(k102, &v);
                    v
                  }
                };
                acc81.add(s83);
              }
              acc81.done()
            };
            rt.keep(k104, &v);
            v
          }
        };
        acc75.add(s77);
      }
      acc75.done()
    };
    let s106 = {
      let mut acc109 = zp::Acc::new();
      for (h107, t108) in zp::groups(&s2) {
        rt.tick();
        let hp112 = [h107];
        let mut k138 = rt.key(0xed5f314bd9a06796);
        let hs139 = rt.token(&t108);
        k138.hash(hs139);
        k138.path(&hp112);
        let s111 = match rt.look(&k138) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc115 = zp::Acc::new();
              for (h113, t114) in zp::groups(&t108) {
                rt.tick();
                let hp118 = [h113];
                let p119 = zp::cat_path(&hp112, &hp118);
                let mut k136 = rt.key(0x72edd79342794dd7);
                let hs137 = rt.token(&t114);
                k136.hash(hs137);
                k136.path(&p119);
                let s117 = match rt.look(&k136) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc122 = zp::Acc::new();
                      for (h120, t121) in zp::groups(&t114) {
                        rt.tick();
                        let hp125 = [h120];
                        let p126 = zp::cat_path(&p119, &hp125);
                        let mut k134 = rt.key(0x8f0ec528e870124a);
                        let hs135 = rt.token(&t121);
                        k134.hash(hs135);
                        k134.path(&p126);
                        let s124 = match rt.look(&k134) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc129 = zp::Acc::new();
                              for (h127, t128) in zp::groups(&t121) {
                                rt.tick();
                                let hp131 = [h127];
                                let p132 = zp::cat_path(&p126, &hp131);
                                let s133 = zp::single(&p132);
                                acc129.add(s133);
                              }
                              acc129.done()
                            };
                            rt.keep(k134, &v);
                            v
                          }
                        };
                        acc122.add(s124);
                      }
                      acc122.done()
                    };
                    rt.keep(k136, &v);
                    v
                  }
                };
                acc115.add(s117);
              }
              acc115.done()
            };
            rt.keep(k138, &v);
            v
          }
        };
        acc109.add(s111);
      }
      acc109.done()
    };
    let s140 = zp::union(&s72, &s106);
    let s141 = r0(rt, i, &s1, &s2, &s140);
    s141
}
// inputs: K 1, L 0, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "ec2c4d4746b8aec226e7", run: p0::run, consts: 1, lits: 0, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
