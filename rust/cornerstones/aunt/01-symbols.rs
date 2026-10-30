// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 1c80e07fb19fb817a6cd
// inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   K[0] = "parent"
//   K[1] = "child"
//   K[2] = "female"
//   K[3] = "Aunt"
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s6 = zp::unwrap(&i.m[1], &i.k[0]);
    let s7 = zp::unwrap(&i.m[1], &i.k[1]);
    let s16 = zp::unwrap(&i.m[1], &i.k[2]);
    let s1 = {
      let mut acc4 = zp::Acc::new();
      for (h2, t3) in zp::groups(&i.m[0]) {
        rt.tick();
        let hp8 = [h2];
        let p9 = zp::cat_path(&i.k[1], &hp8);
        let s10 = zp::unwrap(&i.m[1], &p9);
        let s11 = zp::res(&s7, &s10);
        let s12 = zp::tails_union(&s11);
        let s13 = zp::res(&s6, &s12);
        let s14 = zp::tails_union(&s13);
        let s15 = zp::sub(&s14, &s10);
        let s17 = zp::inter(&s15, &s16);
        acc4.arc(h2, s17);
      }
      acc4.done()
    };
    let s18 = zp::wrap(&s1, &i.k[3]);
    s18
}
// inputs: K 4, L 0, R 0, M 2
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "1c80e07fb19fb817a6cd", run: p0::run, consts: 4, lits: 0, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
