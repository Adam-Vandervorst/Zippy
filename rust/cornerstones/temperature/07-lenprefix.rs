// cornerstone temperature: a spatial range query: two prefix restrictions of a bit-coded world, unioned
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 0b20d0fe2ae5d2737d08
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"world", 16 paths
// value: 9 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-lenprefix.rs -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x30\x01\x30" as &[u8], b"\x01\x30\x01\x31\x01\x30\x01\x30" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x31\x01\x31" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::res(&i.m[0], &L0);
    let s2 = zp::res(&i.m[0], &L1);
    let mut s3 = s1.clone();
    zp::grow(&mut s3, s2.clone());
    s3
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "0b20d0fe2ae5d2737d08", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
