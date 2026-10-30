// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 60accf8b9c9f7a4381bf
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "04"
//   K[1] = "01"
//   K[2] = ""
//   K[3] = "02"
//   K[4] = "03"
//   L[0] = a literal, 10 paths
//   L[1] = a literal, 16 paths
//   L[2] = a literal, 10 paths
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-interned1.rs -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    let mut k99 = rt.key(1);
    k99.path(a0);
    k99.path(a1);
    k99.path(a2);
    if let Some(v) = rt.look(&k99) {
        return v;
    }
    rt.enter();
    let s102 = zp::unwrap(&i.l[0], a2);
    let s110 = zp::single(a0);
    let s112 = zp::unwrap(&i.l[1], a1);
    let s114 = zp::unwrap(&i.l[1], a0);
    let s117 = zp::unwrap(&i.l[2], a0);
    let s120 = zp::unwrap(&i.l[2], a1);
    let s101 = {
      let mut acc105 = zp::Acc::new();
      for (h103, t104) in zp::groups(&s102) {
        rt.tick();
        let hp107 = [h103];
        let s108 = zp::single(&hp107);
        let s109 = zp::wrap(&s108, a1);
        let s111 = zp::wrap(&s110, &hp107);
        let s113 = zp::unwrap(&s112, &hp107);
        let s115 = zp::unwrap(&s114, &hp107);
        let s116 = zp::cat(&s113, &s115);
        let s118 = zp::unwrap(&s117, &hp107);
        let s119 = zp::cat(&s113, &s118);
        let s121 = zp::unwrap(&s120, &hp107);
        let s122 = zp::cat(&s121, &s115);
        let s123 = zp::cat(&s121, &s118);
        let s124 = zp::union_all(&[&s109, &s111, &s116, &s119, &s122, &s123]);
        acc105.add(s124);
      }
      acc105.done()
    };
    let s125 = zp::cat(&s102, &s102);
    let s126 = zp::inter(&s101, &s125);
    let res100 = s126;
    rt.leave();
    rt.keep(k99, &res100);
    res100
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s5 = zp::unwrap(&i.l[0], &i.k[0]);
    let s6 = zp::sub(&s5, &zp::EMPTY);
    let s4 = {
      let mut acc9 = zp::Acc::new();
      for (h7, t8) in zp::groups(&s6) {
        rt.tick();
        let hp11 = [h7];
        let s12 = r0(rt, i, &hp11, &i.k[1], &i.k[0]);
        let s13 = zp::wrap(&s12, &i.k[2]);
        acc9.arc(h7, s13);
      }
      acc9.done()
    };
    let s3 = {
      let mut acc16 = zp::Acc::new();
      for (h14, t15) in zp::groups(&s4) {
        rt.tick();
        let s19 = zp::unwrap(&t15, &i.k[3]);
        let s20 = zp::sub(&s5, &s19);
        let hp21 = [h14];
        let mut k30 = rt.key(0xe10eef14a97dafdf);
        let hs31 = rt.token(&s20);
        k30.hash(hs31);
        let hs32 = rt.token(&t15);
        k30.hash(hs32);
        k30.path(&hp21);
        let s18 = match rt.look(&k30) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc24 = zp::Acc::new();
              for (h22, t23) in zp::groups(&s20) {
                rt.tick();
                let hp26 = [h22];
                let s27 = r0(rt, i, &hp26, &i.k[3], &i.k[0]);
                let s28 = zp::union(&s27, &t15);
                let s29 = zp::wrap(&s28, &hp21);
                acc24.arc(h22, s29);
              }
              acc24.done()
            };
            rt.keep(k30, &v);
            v
          }
        };
        acc16.add(s18);
      }
      acc16.done()
    };
    let hs61 = rt.token(&s5);
    let s2 = {
      let mut acc35 = zp::Acc::new();
      for (h33, t34) in zp::groups(&s3) {
        rt.tick();
        let hp38 = [h33];
        let mut k59 = rt.key(0x2e4dafd9a5f7915b);
        let hs60 = rt.token(&t34);
        k59.hash(hs60);
        k59.hash(hs61);
        k59.path(&hp38);
        let s37 = match rt.look(&k59) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc41 = zp::Acc::new();
              for (h39, t40) in zp::groups(&t34) {
                rt.tick();
                let s44 = zp::unwrap(&t40, &i.k[4]);
                let s45 = zp::sub(&s5, &s44);
                let hp46 = [h39];
                let p47 = zp::cat_path(&hp38, &hp46);
                let mut k56 = rt.key(0xc5ed5b0093bd811d);
                let hs57 = rt.token(&s45);
                k56.hash(hs57);
                let hs58 = rt.token(&t40);
                k56.hash(hs58);
                k56.path(&p47);
                let s43 = match rt.look(&k56) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc50 = zp::Acc::new();
                      for (h48, t49) in zp::groups(&s45) {
                        rt.tick();
                        let hp52 = [h48];
                        let s53 = r0(rt, i, &hp52, &i.k[4], &i.k[0]);
                        let s54 = zp::union(&s53, &t40);
                        let s55 = zp::wrap(&s54, &p47);
                        acc50.arc(h48, s55);
                      }
                      acc50.done()
                    };
                    rt.keep(k56, &v);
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
        acc35.add(s37);
      }
      acc35.done()
    };
    let s1 = {
      let mut acc64 = zp::Acc::new();
      for (h62, t63) in zp::groups(&s2) {
        rt.tick();
        let hp67 = [h62];
        let mut k97 = rt.key(0x475839d68022e35d);
        let hs98 = rt.token(&t63);
        k97.hash(hs98);
        k97.path(&hp67);
        k97.hash(hs61);
        let s66 = match rt.look(&k97) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc70 = zp::Acc::new();
              for (h68, t69) in zp::groups(&t63) {
                rt.tick();
                let hp73 = [h68];
                let p74 = zp::cat_path(&hp67, &hp73);
                let mut k95 = rt.key(0xd22e776fa9c05c6c);
                let hs96 = rt.token(&t69);
                k95.hash(hs96);
                k95.hash(hs61);
                k95.path(&p74);
                let s72 = match rt.look(&k95) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc77 = zp::Acc::new();
                      for (h75, t76) in zp::groups(&t69) {
                        rt.tick();
                        let s80 = zp::unwrap(&t76, &i.k[0]);
                        let s81 = zp::sub(&s5, &s80);
                        let hp82 = [h75];
                        let p83 = zp::cat_path(&p74, &hp82);
                        let mut k92 = rt.key(0x54f8207baab3b8cb);
                        let hs93 = rt.token(&s81);
                        k92.hash(hs93);
                        let hs94 = rt.token(&t76);
                        k92.hash(hs94);
                        k92.path(&p83);
                        let s79 = match rt.look(&k92) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc86 = zp::Acc::new();
                              for (h84, t85) in zp::groups(&s81) {
                                rt.tick();
                                let hp88 = [h84];
                                let s89 = r0(rt, i, &hp88, &i.k[0], &i.k[0]);
                                let s90 = zp::union(&s89, &t76);
                                let s91 = zp::wrap(&s90, &p83);
                                acc86.arc(h84, s91);
                              }
                              acc86.done()
                            };
                            rt.keep(k92, &v);
                            v
                          }
                        };
                        acc77.add(s79);
                      }
                      acc77.done()
                    };
                    rt.keep(k95, &v);
                    v
                  }
                };
                acc70.add(s72);
              }
              acc70.done()
            };
            rt.keep(k97, &v);
            v
          }
        };
        acc64.add(s66);
      }
      acc64.done()
    };
    s1
}
// inputs: K 5, L 3, R 0, M 0
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "60accf8b9c9f7a4381bf", run: p0::run, consts: 5, lits: 3, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
