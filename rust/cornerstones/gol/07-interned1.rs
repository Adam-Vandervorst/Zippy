// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned1 (bytes dialect), compiled from the optimized graph in 07-interned1.graph; program key 9b3ee8ddfac8178d3aea
// inputs, bound by position from 07-interned1.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "07"
//   L[0] = a literal, 6 paths
//   L[1] = a literal, 7 paths
//   L[2] = a literal, 6 paths
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-interned1.rs -o 07-interned1
// run:   ./07-interned1 07-interned1.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

fn r0(rt: &mut zp::Rt, i: &zp::In, a0: &[u8], a1: &[u8]) -> zp::Space {
    let mut k92 = rt.key(1);
    k92.path(a0);
    k92.path(a1);
    if let Some(v) = rt.look(&k92) {
        return v;
    }
    rt.enter();
    let s94 = zp::unwrap(&i.l[0], a0);
    let s95 = zp::unwrap(&i.l[0], a1);
    let s96 = zp::cat(&s94, &s95);
    let s97 = zp::unwrap(&i.l[1], a1);
    let s98 = zp::cat(&s94, &s97);
    let s99 = zp::unwrap(&i.l[2], a1);
    let s100 = zp::cat(&s94, &s99);
    let s101 = zp::unwrap(&i.l[1], a0);
    let s102 = zp::cat(&s101, &s95);
    let s103 = zp::cat(&s101, &s97);
    let s104 = zp::cat(&s101, &s99);
    let s105 = zp::unwrap(&i.l[2], a0);
    let s106 = zp::cat(&s105, &s95);
    let s107 = zp::cat(&s105, &s97);
    let s108 = zp::cat(&s105, &s99);
    let s109 = zp::union_all(&[&s96, &s98, &s100, &s102, &s103, &s104, &s106, &s107, &s108]);
    let s110 = zp::single(a1);
    let s111 = zp::wrap(&s110, a0);
    let s112 = zp::sub(&s109, &s111);
    let res93 = s112;
    rt.leave();
    rt.keep(k92, &res93);
    res93
}

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s2 = zp::unwrap(&i.m[0], &i.k[0]);
    let hs38 = rt.token(&s2);
    let s1 = {
      let mut acc5 = zp::Acc::new();
      for (h3, t4) in zp::groups(&s2) {
        rt.tick();
        let hp8 = [h3];
        let mut k36 = rt.key(0x3a8d5b678469f4b8);
        let hs37 = rt.token(&t4);
        k36.hash(hs37);
        k36.path(&hp8);
        k36.hash(hs38);
        let s7 = match rt.look(&k36) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc11 = zp::Acc::new();
              for (h9, t10) in zp::groups(&t4) {
                rt.tick();
                let hp14 = [h9];
                let s15 = r0(rt, i, &hp8, &hp14);
                let s16 = zp::inter(&s15, &s2);
                let s17 = zp::range(&s16, 2, 3);
                let p18 = zp::cat_path(&hp8, &hp14);
                let mut k24 = rt.key(0xb9d57d3dadcf1118);
                let hs25 = rt.token(&s17);
                k24.hash(hs25);
                k24.path(&p18);
                let s13 = match rt.look(&k24) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc21 = zp::Acc::new();
                      for (h19, t20) in zp::groups(&s17) {
                        rt.tick();
                        let s23 = zp::single(&p18);
                        acc21.add(s23);
                      }
                      acc21.done()
                    };
                    rt.keep(k24, &v);
                    v
                  }
                };
                let s27 = zp::range(&s16, 3, 4);
                let mut k33 = rt.key(0xe8df7beb00d620bd);
                let hs34 = rt.token(&s27);
                k33.hash(hs34);
                k33.path(&p18);
                let s26 = match rt.look(&k33) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc30 = zp::Acc::new();
                      for (h28, t29) in zp::groups(&s27) {
                        rt.tick();
                        let s32 = zp::single(&p18);
                        acc30.add(s32);
                      }
                      acc30.done()
                    };
                    rt.keep(k33, &v);
                    v
                  }
                };
                let s35 = zp::sub(&s13, &s26);
                acc11.add(s35);
              }
              acc11.done()
            };
            rt.keep(k36, &v);
            v
          }
        };
        acc5.add(s7);
      }
      acc5.done()
    };
    let s40 = {
      let mut acc43 = zp::Acc::new();
      for (h41, t42) in zp::groups(&s2) {
        rt.tick();
        let hp46 = [h41];
        let mut k53 = rt.key(0x413e211a0ddb28b7);
        let hs54 = rt.token(&t42);
        k53.hash(hs54);
        k53.path(&hp46);
        let s45 = match rt.look(&k53) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc49 = zp::Acc::new();
              for (h47, t48) in zp::groups(&t42) {
                rt.tick();
                let hp51 = [h47];
                let s52 = r0(rt, i, &hp46, &hp51);
                acc49.add(s52);
              }
              acc49.done()
            };
            rt.keep(k53, &v);
            v
          }
        };
        acc43.add(s45);
      }
      acc43.done()
    };
    let s39 = {
      let mut acc57 = zp::Acc::new();
      for (h55, t56) in zp::groups(&s40) {
        rt.tick();
        let hp60 = [h55];
        let mut k88 = rt.key(0xe39ffb9cf15e2fb0);
        let hs89 = rt.token(&t56);
        k88.hash(hs89);
        k88.path(&hp60);
        k88.hash(hs38);
        let s59 = match rt.look(&k88) {
          Some(v) => v,
          None => {
            let v = {
              let mut acc63 = zp::Acc::new();
              for (h61, t62) in zp::groups(&t56) {
                rt.tick();
                let hp66 = [h61];
                let s67 = r0(rt, i, &hp60, &hp66);
                let s68 = zp::inter(&s67, &s2);
                let s69 = zp::range(&s68, 3, 4);
                let p70 = zp::cat_path(&hp60, &hp66);
                let mut k76 = rt.key(0xb9d57d3dadcf1118);
                let hs77 = rt.token(&s69);
                k76.hash(hs77);
                k76.path(&p70);
                let s65 = match rt.look(&k76) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc73 = zp::Acc::new();
                      for (h71, t72) in zp::groups(&s69) {
                        rt.tick();
                        let s75 = zp::single(&p70);
                        acc73.add(s75);
                      }
                      acc73.done()
                    };
                    rt.keep(k76, &v);
                    v
                  }
                };
                let s79 = zp::range(&s68, 4, 5);
                let mut k85 = rt.key(0xe8df7beb00d620bd);
                let hs86 = rt.token(&s79);
                k85.hash(hs86);
                k85.path(&p70);
                let s78 = match rt.look(&k85) {
                  Some(v) => v,
                  None => {
                    let v = {
                      let mut acc82 = zp::Acc::new();
                      for (h80, t81) in zp::groups(&s79) {
                        rt.tick();
                        let s84 = zp::single(&p70);
                        acc82.add(s84);
                      }
                      acc82.done()
                    };
                    rt.keep(k85, &v);
                    v
                  }
                };
                let s87 = zp::sub(&s65, &s78);
                acc63.add(s87);
              }
              acc63.done()
            };
            rt.keep(k88, &v);
            v
          }
        };
        acc57.add(s59);
      }
      acc57.done()
    };
    let s90 = zp::union(&s1, &s39);
    let s91 = zp::wrap(&s90, &i.k[0]);
    s91
}
// inputs: K 1, L 3, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "9b3ee8ddfac8178d3aea", run: p0::run, consts: 1, lits: 3, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
