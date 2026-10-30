// cornerstone temperature: a spatial range query: two prefix restrictions of a bit-coded world, unioned
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 4b3d6661beb0d8af9bae
// inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then K/L/R/M lines, `E`):
//   L[0] = a literal, 2 paths
//   L[1] = a literal, 1 paths
//   M[0] = S"world", 16 paths
// value: 9 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--no-memo | --counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;

pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::res(&i.m[0], &i.l[0]);
    let s2 = zp::res(&i.m[0], &i.l[1]);
    let s3 = zp::union(&s1, &s2);
    s3
}
// inputs: K 0, L 2, R 0, M 1
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "4b3d6661beb0d8af9bae", run: p0::run, consts: 0, lits: 2, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
