// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key ab9083c4cea3aeaa3e77
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04.06"
//   K[1] = "04.05"
//   K[2] = "05.07"
//   K[3] = "05.04"
//   K[4] = "06.04"
//   K[5] = "06.07"
//   K[6] = "07.05"
//   K[7] = "07.06"
//   K[8] = "05"
//   K[9] = "06"
//   K[10] = "07"
//   K[11] = ""
//   K[12] = "04"
//   L[0] = a literal, 1 paths
//   L[1] = a literal, 1 paths
//   L[2] = a literal, 1 paths
//   L[3] = a literal, 1 paths
//   L[4] = a literal, 1 paths
//   L[5] = a literal, 2 paths
//   L[6] = a literal, 2 paths
//   L[7] = a literal, 2 paths
//   L[8] = a literal, 2 paths
//   L[9] = a literal, 4 paths
//   L[10] = a literal, 1 paths
//   L[11] = a literal, 1 paths
//   L[12] = a literal, 1 paths
//   L[13] = a literal, 1 paths
//   L[14] = a literal, 1 paths
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-interned1.rs -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s6 = zp::wrap(&i.l[5], &i.k[0]);
    let s7 = zp::wrap(&i.l[6], &i.k[1]);
    let s8 = zp::wrap(&i.l[7], &i.k[2]);
    let s9 = zp::wrap(&i.l[6], &i.k[3]);
    let s10 = zp::wrap(&i.l[5], &i.k[4]);
    let s11 = zp::wrap(&i.l[8], &i.k[5]);
    let s12 = zp::wrap(&i.l[7], &i.k[6]);
    let s13 = zp::wrap(&i.l[8], &i.k[7]);
    let s14 = zp::union_all(&[&s6, &s7, &s8, &s9, &s10, &s11, &s12, &s13]);
    let s5 = {
      let mut acc17 = zp::Acc::new();
      for (h15, t16) in zp::groups(&s14) {
        rt.tick();
        let hp20 = [h15];
        let mut k31 = rt.key(0xc95bf4009e531818);
        let hs32 = rt.token(&t16);
        k31.hash(hs32);
        k31.path(&hp20);
        let s19 = match rt.look(&k31) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc23 = zp::Acc::new();
              for (h21, t22) in zp::groups(&t16) {
                rt.tick();
                let s25 = zp::head(&t22);
                let s26 = zp::raf(&i.l[9], &s25);
                let s27 = zp::union(&s26, &t22);
                let hp28 = [h21];
                let p29 = zp::cat_path(&hp20, &hp28);
                let s30 = zp::wrap(&s27, &p29);
                acc23.add(s30);
              }
              acc23.done()
            };
            rt.keep(k31, &v);
            v
          }
        };
        acc17.add(s19);
      }
      acc17.done()
    };
    let hs38 = rt.token(&s5);
    let s1 = {
      let mut cur2 = i.l[0].clone();
      loop {
        rt.tick();
        let step3 = {
          let s4 = {
            let mut acc35 = zp::Acc::new();
            for (h33, t34) in zp::groups(&cur2) {
              rt.tick();
              let mut k37 = rt.key(0xa8404e9af2e83ea4);
              k37.byte(h33);
              k37.space(rt, &t34);
              k37.hash(hs38);
              let r36 = match rt.look(&k37) {
                Some(v) => v,
                None => {
                  let hp40 = [h33];
                  let s41 = zp::single(&hp40);
                  let s42 = zp::inter(&s41, &i.l[1]);
                  let s43 = zp::tails_union(&s42);
                  let s44 = zp::inter(&s41, &i.l[2]);
                  let s45 = zp::tails_union(&s44);
                  let s46 = zp::inter(&s41, &i.l[3]);
                  let s47 = zp::tails_union(&s46);
                  let s48 = zp::inter(&s41, &i.l[4]);
                  let s49 = zp::tails_union(&s48);
                  let s50 = zp::unwrap(&s5, &hp40);
                  let hs56 = rt.token(&s43);
                  let hs57 = rt.token(&s45);
                  let hs58 = rt.token(&s47);
                  let hs59 = rt.token(&s49);
                  let hs60 = rt.token(&s50);
                  let mut k327 = rt.key(0x379fa6bfd1f74b58);
                  let hs328 = rt.token(&t34);
                  k327.hash(hs328);
                  k327.hash(hs56);
                  k327.hash(hs57);
                  k327.hash(hs58);
                  k327.hash(hs59);
                  k327.hash(hs60);
                  k327.path(&hp40);
                  k327.hash(hs38);
                  let s39 = match rt.look(&k327) {
                    Some(v) => v,
                    None => {
                      let v = {
                        let mut acc53 = zp::Acc::new();
                        for (h51, t52) in zp::groups(&t34) {
                          rt.tick();
                          let mut k55 = rt.key(0xc86059402e08b4a7);
                          k55.byte(h51);
                          k55.space(rt, &t52);
                          k55.hash(hs56);
                          k55.hash(hs57);
                          k55.hash(hs58);
                          k55.hash(hs59);
                          k55.hash(hs60);
                          k55.path(&hp40);
                          k55.hash(hs38);
                          let r54 = match rt.look(&k55) {
                            Some(v) => v,
                            None => {
                              let hp62 = [h51];
                              let mut k325 = rt.key(0xb97a0536a5b09268);
                              let hs326 = rt.token(&t52);
                              k325.hash(hs326);
                              k325.path(&hp62);
                              k325.hash(hs56);
                              k325.hash(hs57);
                              k325.hash(hs58);
                              k325.hash(hs59);
                              k325.hash(hs60);
                              k325.path(&hp40);
                              k325.hash(hs38);
                              let s61 = match rt.look(&k325) {
                                Some(v) => v,
                                None => {
                                  let v = {
                                    let mut acc65 = zp::Acc::new();
                                    for (h63, t64) in zp::groups(&t52) {
                                      rt.tick();
                                      let mut k67 = rt.key(0x4685fac95a4f6d97);
                                      k67.byte(h63);
                                      k67.space(rt, &t64);
                                      k67.path(&hp62);
                                      k67.hash(hs56);
                                      k67.hash(hs57);
                                      k67.hash(hs58);
                                      k67.hash(hs59);
                                      k67.hash(hs60);
                                      k67.path(&hp40);
                                      k67.hash(hs38);
                                      let r66 = match rt.look(&k67) {
                                        Some(v) => v,
                                        None => {
                                          let hp69 = [h63];
                                          let p70 = zp::cat_path(&hp62, &hp69);
                                          let mut k323 = rt.key(0xd1907f31a1ab8511);
                                          let hs324 = rt.token(&t64);
                                          k323.hash(hs324);
                                          k323.path(&p70);
                                          k323.hash(hs56);
                                          k323.hash(hs57);
                                          k323.hash(hs58);
                                          k323.hash(hs59);
                                          k323.hash(hs60);
                                          k323.path(&hp40);
                                          k323.hash(hs38);
                                          let s68 = match rt.look(&k323) {
                                            Some(v) => v,
                                            None => {
                                              let v = {
                                                let mut acc73 = zp::Acc::new();
                                                for (h71, t72) in zp::groups(&t64) {
                                                rt.tick();
                                                let mut k75 = rt.key(0x2e6f80ce5e547aee);
                                                k75.byte(h71);
                                                k75.space(rt, &t72);
                                                k75.path(&p70);
                                                k75.hash(hs56);
                                                k75.hash(hs57);
                                                k75.hash(hs58);
                                                k75.hash(hs59);
                                                k75.hash(hs60);
                                                k75.path(&hp40);
                                                k75.hash(hs38);
                                                let r74 = match rt.look(&k75) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp79 = [h71];
                                                let p80 = zp::cat_path(&p70, &hp79);
                                                let s81 = zp::single(&p80);
                                                let mut k124 = rt.key(0x8fcad71814c3a250);
                                                let hs125 = rt.token(&s81);
                                                k124.hash(hs125);
                                                let s78 = match rt.look(&k124) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc84 = zp::Acc::new();
                                                for (h82, t83) in zp::groups(&s81) {
                                                rt.tick();
                                                let mut k86 = rt.key(0x703528e7eb3c5daf);
                                                k86.byte(h82);
                                                k86.space(rt, &t83);
                                                let r85 = match rt.look(&k86) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp88 = [h82];
                                                let s89 = zp::single(&hp88);
                                                let s90 = zp::wrap(&s89, &i.k[8]);
                                                let s91 = zp::union(&i.l[10], &s90);
                                                let hs97 = rt.token(&s91);
                                                let mut k122 = rt.key(0xaf270b868dc05f82);
                                                let hs123 = rt.token(&t83);
                                                k122.hash(hs123);
                                                k122.hash(hs97);
                                                let s87 = match rt.look(&k122) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc94 = zp::Acc::new();
                                                for (h92, t93) in zp::groups(&t83) {
                                                rt.tick();
                                                let mut k96 = rt.key(0x50d8f479723fa07d);
                                                k96.byte(h92);
                                                k96.space(rt, &t93);
                                                k96.hash(hs97);
                                                let r95 = match rt.look(&k96) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k106 = rt.key(0xddf84660c09c54dc);
                                                let hs107 = rt.token(&t93);
                                                k106.hash(hs107);
                                                let s98 = match rt.look(&k106) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc101 = zp::Acc::new();
                                                for (h99, t100) in zp::groups(&t93) {
                                                rt.tick();
                                                let hp103 = [h99];
                                                let s104 = zp::single(&hp103);
                                                let s105 = zp::wrap(&s104, &i.k[10]);
                                                acc101.add(s105);
                                                }
                                                acc101.done()
                                                    };
                                                    rt.keep(k106, &v);
                                                    v
                                                  }
                                                };
                                                let s109 = zp::range(&t93, -1, 0);
                                                let mut k114 = rt.key(0x883e7dfeac8758d3);
                                                let hs115 = rt.token(&s109);
                                                k114.hash(hs115);
                                                let s108 = match rt.look(&k114) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc112 = zp::Acc::new();
                                                for (h110, t111) in zp::groups(&s109) {
                                                rt.tick();
                                                acc112.add(i.l[14].clone());
                                                }
                                                acc112.done()
                                                    };
                                                    rt.keep(k114, &v);
                                                    v
                                                  }
                                                };
                                                let hp116 = [h92];
                                                let s117 = zp::single(&hp116);
                                                let s118 = zp::wrap(&s117, &i.k[9]);
                                                let s119 = zp::union(&s91, &s118);
                                                let s120 = zp::cat(&s108, &s119);
                                                let s121 = zp::union(&s98, &s120);
                                                let v = s121;
                                                rt.keep(k96, &v);
                                                v
                                                  }
                                                };
                                                acc94.add(r95);
                                                }
                                                acc94.done()
                                                    };
                                                    rt.keep(k122, &v);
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
                                                    rt.keep(k124, &v);
                                                    v
                                                  }
                                                };
                                                let s126 = zp::cat(&s43, &s78);
                                                let mut k170 = rt.key(0xcfbaa8a8204423e6);
                                                k170.hash(hs125);
                                                let s127 = match rt.look(&k170) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc130 = zp::Acc::new();
                                                for (h128, t129) in zp::groups(&s81) {
                                                rt.tick();
                                                let mut k132 = rt.key(0x30455757dfbbdc19);
                                                k132.byte(h128);
                                                k132.space(rt, &t129);
                                                let r131 = match rt.look(&k132) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp134 = [h128];
                                                let s135 = zp::single(&hp134);
                                                let s136 = zp::wrap(&s135, &i.k[12]);
                                                let s137 = zp::union(&i.l[11], &s136);
                                                let hs143 = rt.token(&s137);
                                                let mut k168 = rt.key(0x50b425fab83aee85);
                                                let hs169 = rt.token(&t129);
                                                k168.hash(hs169);
                                                k168.hash(hs143);
                                                let s133 = match rt.look(&k168) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc140 = zp::Acc::new();
                                                for (h138, t139) in zp::groups(&t129) {
                                                rt.tick();
                                                let mut k142 = rt.key(0xaf4bda0547c5117a);
                                                k142.byte(h138);
                                                k142.space(rt, &t139);
                                                k142.hash(hs143);
                                                let r141 = match rt.look(&k142) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k152 = rt.key(0x99814934e156bef6);
                                                let hs153 = rt.token(&t139);
                                                k152.hash(hs153);
                                                let s144 = match rt.look(&k152) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc147 = zp::Acc::new();
                                                for (h145, t146) in zp::groups(&t139) {
                                                rt.tick();
                                                let hp149 = [h145];
                                                let s150 = zp::single(&hp149);
                                                let s151 = zp::wrap(&s150, &i.k[10]);
                                                acc147.add(s151);
                                                }
                                                acc147.done()
                                                    };
                                                    rt.keep(k152, &v);
                                                    v
                                                  }
                                                };
                                                let s155 = zp::range(&t139, -1, 0);
                                                let mut k160 = rt.key(0x883e7dfeac8758d3);
                                                let hs161 = rt.token(&s155);
                                                k160.hash(hs161);
                                                let s154 = match rt.look(&k160) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc158 = zp::Acc::new();
                                                for (h156, t157) in zp::groups(&s155) {
                                                rt.tick();
                                                acc158.add(i.l[14].clone());
                                                }
                                                acc158.done()
                                                    };
                                                    rt.keep(k160, &v);
                                                    v
                                                  }
                                                };
                                                let hp162 = [h138];
                                                let s163 = zp::single(&hp162);
                                                let s164 = zp::wrap(&s163, &i.k[9]);
                                                let s165 = zp::union(&s137, &s164);
                                                let s166 = zp::cat(&s154, &s165);
                                                let s167 = zp::union(&s144, &s166);
                                                let v = s167;
                                                rt.keep(k142, &v);
                                                v
                                                  }
                                                };
                                                acc140.add(r141);
                                                }
                                                acc140.done()
                                                    };
                                                    rt.keep(k168, &v);
                                                    v
                                                  }
                                                };
                                                let v = s133;
                                                rt.keep(k132, &v);
                                                v
                                                  }
                                                };
                                                acc130.add(r131);
                                                }
                                                acc130.done()
                                                    };
                                                    rt.keep(k170, &v);
                                                    v
                                                  }
                                                };
                                                let s171 = zp::cat(&s45, &s127);
                                                let mut k215 = rt.key(0xa6695cdd484a1a46);
                                                k215.hash(hs125);
                                                let s172 = match rt.look(&k215) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc175 = zp::Acc::new();
                                                for (h173, t174) in zp::groups(&s81) {
                                                rt.tick();
                                                let mut k177 = rt.key(0x5996a322b7b5e5b9);
                                                k177.byte(h173);
                                                k177.space(rt, &t174);
                                                let r176 = match rt.look(&k177) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp179 = [h173];
                                                let s180 = zp::single(&hp179);
                                                let s181 = zp::wrap(&s180, &i.k[12]);
                                                let s182 = zp::union(&i.l[12], &s181);
                                                let hs188 = rt.token(&s182);
                                                let mut k213 = rt.key(0xa6e728d3a5823842);
                                                let hs214 = rt.token(&t174);
                                                k213.hash(hs214);
                                                k213.hash(hs188);
                                                let s178 = match rt.look(&k213) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc185 = zp::Acc::new();
                                                for (h183, t184) in zp::groups(&t174) {
                                                rt.tick();
                                                let mut k187 = rt.key(0x5918d72c5a7dc7bd);
                                                k187.byte(h183);
                                                k187.space(rt, &t184);
                                                k187.hash(hs188);
                                                let r186 = match rt.look(&k187) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k197 = rt.key(0x550a4c0902112910);
                                                let hs198 = rt.token(&t184);
                                                k197.hash(hs198);
                                                let s189 = match rt.look(&k197) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc192 = zp::Acc::new();
                                                for (h190, t191) in zp::groups(&t184) {
                                                rt.tick();
                                                let hp194 = [h190];
                                                let s195 = zp::single(&hp194);
                                                let s196 = zp::wrap(&s195, &i.k[10]);
                                                acc192.add(s196);
                                                }
                                                acc192.done()
                                                    };
                                                    rt.keep(k197, &v);
                                                    v
                                                  }
                                                };
                                                let s200 = zp::range(&t184, -1, 0);
                                                let mut k205 = rt.key(0x883e7dfeac8758d3);
                                                let hs206 = rt.token(&s200);
                                                k205.hash(hs206);
                                                let s199 = match rt.look(&k205) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc203 = zp::Acc::new();
                                                for (h201, t202) in zp::groups(&s200) {
                                                rt.tick();
                                                acc203.add(i.l[14].clone());
                                                }
                                                acc203.done()
                                                    };
                                                    rt.keep(k205, &v);
                                                    v
                                                  }
                                                };
                                                let hp207 = [h183];
                                                let s208 = zp::single(&hp207);
                                                let s209 = zp::wrap(&s208, &i.k[8]);
                                                let s210 = zp::union(&s182, &s209);
                                                let s211 = zp::cat(&s199, &s210);
                                                let s212 = zp::union(&s189, &s211);
                                                let v = s212;
                                                rt.keep(k187, &v);
                                                v
                                                  }
                                                };
                                                acc185.add(r186);
                                                }
                                                acc185.done()
                                                    };
                                                    rt.keep(k213, &v);
                                                    v
                                                  }
                                                };
                                                let v = s178;
                                                rt.keep(k177, &v);
                                                v
                                                  }
                                                };
                                                acc175.add(r176);
                                                }
                                                acc175.done()
                                                    };
                                                    rt.keep(k215, &v);
                                                    v
                                                  }
                                                };
                                                let s216 = zp::cat(&s47, &s172);
                                                let mut k260 = rt.key(0xc6d2625124cf9de4);
                                                k260.hash(hs125);
                                                let s217 = match rt.look(&k260) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc220 = zp::Acc::new();
                                                for (h218, t219) in zp::groups(&s81) {
                                                rt.tick();
                                                let mut k222 = rt.key(0x392d9daedb30621b);
                                                k222.byte(h218);
                                                k222.space(rt, &t219);
                                                let r221 = match rt.look(&k222) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp224 = [h218];
                                                let s225 = zp::single(&hp224);
                                                let s226 = zp::wrap(&s225, &i.k[12]);
                                                let s227 = zp::union(&i.l[13], &s226);
                                                let hs233 = rt.token(&s227);
                                                let mut k258 = rt.key(0x63f85d38de7af1f4);
                                                let hs259 = rt.token(&t219);
                                                k258.hash(hs259);
                                                k258.hash(hs233);
                                                let s223 = match rt.look(&k258) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc230 = zp::Acc::new();
                                                for (h228, t229) in zp::groups(&t219) {
                                                rt.tick();
                                                let mut k232 = rt.key(0x9c07a2c721850e0b);
                                                k232.byte(h228);
                                                k232.space(rt, &t229);
                                                k232.hash(hs233);
                                                let r231 = match rt.look(&k232) {
                                                  Some(v) => v,
                                                  None => {
                                                let mut k242 = rt.key(0x0ae8b737a3b9759b);
                                                let hs243 = rt.token(&t229);
                                                k242.hash(hs243);
                                                let s234 = match rt.look(&k242) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc237 = zp::Acc::new();
                                                for (h235, t236) in zp::groups(&t229) {
                                                rt.tick();
                                                let hp239 = [h235];
                                                let s240 = zp::single(&hp239);
                                                let s241 = zp::wrap(&s240, &i.k[9]);
                                                acc237.add(s241);
                                                }
                                                acc237.done()
                                                    };
                                                    rt.keep(k242, &v);
                                                    v
                                                  }
                                                };
                                                let s245 = zp::range(&t229, -1, 0);
                                                let mut k250 = rt.key(0x883e7dfeac8758d3);
                                                let hs251 = rt.token(&s245);
                                                k250.hash(hs251);
                                                let s244 = match rt.look(&k250) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc248 = zp::Acc::new();
                                                for (h246, t247) in zp::groups(&s245) {
                                                rt.tick();
                                                acc248.add(i.l[14].clone());
                                                }
                                                acc248.done()
                                                    };
                                                    rt.keep(k250, &v);
                                                    v
                                                  }
                                                };
                                                let hp252 = [h228];
                                                let s253 = zp::single(&hp252);
                                                let s254 = zp::wrap(&s253, &i.k[8]);
                                                let s255 = zp::union(&s227, &s254);
                                                let s256 = zp::cat(&s244, &s255);
                                                let s257 = zp::union(&s234, &s256);
                                                let v = s257;
                                                rt.keep(k232, &v);
                                                v
                                                  }
                                                };
                                                acc230.add(r231);
                                                }
                                                acc230.done()
                                                    };
                                                    rt.keep(k258, &v);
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
                                                    rt.keep(k260, &v);
                                                    v
                                                  }
                                                };
                                                let s261 = zp::cat(&s49, &s217);
                                                let s262 = zp::union_all(&[&s126, &s171, &s216, &s261]);
                                                let mut k277 = rt.key(0xe7963c669ff503a5);
                                                let hs278 = rt.token(&s262);
                                                k277.hash(hs278);
                                                k277.hash(hs60);
                                                let s77 = match rt.look(&k277) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc265 = zp::Acc::new();
                                                for (h263, t264) in zp::groups(&s262) {
                                                rt.tick();
                                                let mut k267 = rt.key(0x1869c399600afc5a);
                                                k267.byte(h263);
                                                k267.space(rt, &t264);
                                                k267.hash(hs60);
                                                let r266 = match rt.look(&k267) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp269 = [h263];
                                                let mut k275 = rt.key(0x22e5e91f0d36cb75);
                                                k275.hash(hs60);
                                                k275.path(&hp269);
                                                let s268 = match rt.look(&k275) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc272 = zp::Acc::new();
                                                for (h270, t271) in zp::groups(&s50) {
                                                rt.tick();
                                                let s274 = zp::unwrap(&t271, &hp269);
                                                acc272.arc(h270, s274);
                                                }
                                                acc272.done()
                                                    };
                                                    rt.keep(k275, &v);
                                                    v
                                                  }
                                                };
                                                let s276 = zp::cat(&s268, &t264);
                                                let v = s276;
                                                rt.keep(k267, &v);
                                                v
                                                  }
                                                };
                                                acc265.add(r266);
                                                }
                                                acc265.done()
                                                    };
                                                    rt.keep(k277, &v);
                                                    v
                                                  }
                                                };
                                                let mut k321 = rt.key(0xaa5fde7799617ddf);
                                                let hs322 = rt.token(&s77);
                                                k321.hash(hs322);
                                                k321.path(&hp40);
                                                k321.hash(hs38);
                                                let s76 = match rt.look(&k321) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc281 = zp::Acc::new();
                                                for (h279, t280) in zp::groups(&s77) {
                                                rt.tick();
                                                let mut k283 = rt.key(0x55a02188669e8220);
                                                k283.byte(h279);
                                                k283.space(rt, &t280);
                                                k283.path(&hp40);
                                                k283.hash(hs38);
                                                let r282 = match rt.look(&k283) {
                                                  Some(v) => v,
                                                  None => {
                                                let hp285 = [h279];
                                                let p286 = zp::cat_path(&hp40, &hp285);
                                                let p287 = zp::cat_path(&p286, &hp40);
                                                let s288 = zp::unwrap(&s5, &p287);
                                                let s289 = zp::unwrap(&t280, &i.k[8]);
                                                let s290 = zp::unwrap(&t280, &i.k[9]);
                                                let s291 = zp::cat(&s289, &s290);
                                                let s292 = zp::unwrap(&t280, &i.k[10]);
                                                let s293 = zp::cat(&s291, &s292);
                                                let s294 = zp::unwrap(&t280, &i.k[12]);
                                                let s295 = zp::cat(&s294, &s290);
                                                let s296 = zp::cat(&s295, &s292);
                                                let s297 = zp::cat(&s294, &s289);
                                                let s298 = zp::cat(&s297, &s292);
                                                let s299 = zp::cat(&s297, &s290);
                                                let mut k315 = rt.key(0xb4e885fd50f4ddde);
                                                let hs316 = rt.token(&s288);
                                                k315.hash(hs316);
                                                let hs317 = rt.token(&s293);
                                                k315.hash(hs317);
                                                let hs318 = rt.token(&s296);
                                                k315.hash(hs318);
                                                let hs319 = rt.token(&s298);
                                                k315.hash(hs319);
                                                let hs320 = rt.token(&s299);
                                                k315.hash(hs320);
                                                let s284 = match rt.look(&k315) {
                                                  Some(v) => v,
                                                  None => {
                                                    let v = {
                                                let mut acc302 = zp::Acc::new();
                                                for (h300, t301) in zp::groups(&s288) {
                                                rt.tick();
                                                let hp304 = [h300];
                                                let s305 = zp::single(&hp304);
                                                let s306 = zp::inter(&s305, &i.l[1]);
                                                let s307 = zp::cat(&s306, &s293);
                                                let s308 = zp::inter(&s305, &i.l[2]);
                                                let s309 = zp::cat(&s308, &s296);
                                                let s310 = zp::inter(&s305, &i.l[3]);
                                                let s311 = zp::cat(&s310, &s298);
                                                let s312 = zp::inter(&s305, &i.l[4]);
                                                let s313 = zp::cat(&s312, &s299);
                                                let s314 = zp::union_all(&[&s307, &s309, &s311, &s313]);
                                                acc302.add(s314);
                                                }
                                                acc302.done()
                                                    };
                                                    rt.keep(k315, &v);
                                                    v
                                                  }
                                                };
                                                let v = s284;
                                                rt.keep(k283, &v);
                                                v
                                                  }
                                                };
                                                acc281.add(r282);
                                                }
                                                acc281.done()
                                                    };
                                                    rt.keep(k321, &v);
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
                                              rt.keep(k323, &v);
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
                                  rt.keep(k325, &v);
                                  v
                                }
                              };
                              let v = s61;
                              rt.keep(k55, &v);
                              v
                            }
                          };
                          acc53.add(r54);
                        }
                        acc53.done()
                      };
                      rt.keep(k327, &v);
                      v
                    }
                  };
                  let v = s39;
                  rt.keep(k37, &v);
                  v
                }
              };
              acc35.add(r36);
            }
            acc35.done()
          };
          let s329 = zp::union(&cur2, &s4);
          s329
        };
        if !zp::grow(&mut cur2, step3) {
          break;
        }
      }
      cur2
    };
    s1
}
// inputs: K 13, L 15, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "ab9083c4cea3aeaa3e77", run: p0::run, consts: 13, lits: 15, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
