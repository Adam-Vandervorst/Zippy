// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 1639abccda9e87d77459
// inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "00.00.00.08"
//   K[1] = "00.00.00.0b"
//   K[2] = "00.00.00.09"
//   K[3] = "00.00.00.01"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s8 = zp::unwrap(&i.m[1], &i.k[0]);
    let s9 = zp::unwrap(&i.m[1], &i.k[1]);
    let s10 = zp::unwrap(&i.m[1], &i.k[2]);
    let hs48 = rt.token(&i.m[1]);
    let hs49 = rt.token(&s8);
    let hs50 = rt.token(&s9);
    let hs51 = rt.token(&s10);
    let s1 = {
      let mut acc4 = zp::Acc::new();
      for (h2, t3) in zp::groups(&i.m[0]) {
        rt.tick();
        let hp7 = [h2];
        let mut k54 = rt.key(0xe7c7449382e7e12b);
        let hs55 = rt.token(&t3);
        k54.hash(hs55);
        k54.path(&hp7);
        k54.hash(hs48);
        k54.hash(hs49);
        k54.hash(hs50);
        k54.hash(hs51);
        let s6 = match rt.look(&k54) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc13 = zp::Acc::new();
              for (h11, t12) in zp::groups(&t3) {
                rt.tick();
                let hp16 = [h11];
                let p17 = zp::cat_path(&hp7, &hp16);
                let mut k52 = rt.key(0x94a32d96d53598a3);
                let hs53 = rt.token(&t12);
                k52.hash(hs53);
                k52.path(&p17);
                k52.hash(hs48);
                k52.hash(hs49);
                k52.hash(hs50);
                k52.hash(hs51);
                let s15 = match rt.look(&k52) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc20 = zp::Acc::new();
                      for (h18, t19) in zp::groups(&t12) {
                        rt.tick();
                        let hp23 = [h18];
                        let p24 = zp::cat_path(&p17, &hp23);
                        let mut k46 = rt.key(0xefffa721631b928b);
                        let hs47 = rt.token(&t19);
                        k46.hash(hs47);
                        k46.path(&p24);
                        k46.hash(hs48);
                        k46.hash(hs49);
                        k46.hash(hs50);
                        k46.hash(hs51);
                        let s22 = match rt.look(&k46) {
                          Some(v) => v,
                          None => {
                            let v = {
                              let mut acc27 = zp::Acc::new();
                              for (h25, t26) in zp::groups(&t19) {
                                rt.tick();
                                let hp29 = [h25];
                                let p30 = zp::cat_path(&p24, &hp29);
                                let p31 = zp::cat_path(&i.k[0], &p30);
                                let s32 = zp::unwrap(&i.m[1], &p31);
                                let s33 = zp::res(&s8, &s32);
                                let s34 = zp::tails_union(&s33);
                                let s35 = zp::tails_union(&s34);
                                let s36 = zp::tails_union(&s35);
                                let s37 = zp::tails_union(&s36);
                                let s38 = zp::res(&s9, &s37);
                                let s39 = zp::tails_union(&s38);
                                let s40 = zp::tails_union(&s39);
                                let s41 = zp::tails_union(&s40);
                                let s42 = zp::tails_union(&s41);
                                let s43 = zp::sub(&s42, &s32);
                                let s44 = zp::inter(&s43, &s10);
                                let s45 = zp::wrap(&s44, &p30);
                                acc27.add(s45);
                              }
                              acc27.done()
                            };
                            rt.keep(k46, &v);
                            v
                          }
                        };
                        acc20.add(s22);
                      }
                      acc20.done()
                    };
                    rt.keep(k52, &v);
                    v
                  }
                };
                acc13.add(s15);
              }
              acc13.done()
            };
            rt.keep(k54, &v);
            v
          }
        };
        acc4.add(s6);
      }
      acc4.done()
    };
    let s56 = zp::wrap(&s1, &i.k[3]);
    s56
}
// inputs: K 4, L 0, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "1639abccda9e87d77459", run: p0::run, consts: 4, lits: 0, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
