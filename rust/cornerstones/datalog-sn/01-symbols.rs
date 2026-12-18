// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key d8c5038a8d51d2acd9c1
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = b2.read_zipper();
        for h5 in (rz4.child_mask()).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          wz3.descend_to_byte(h5);
          let s6 = rz4.make_map();
          let s7 = zp::res(b0, &s6);
          let s8 = zp::tails_union(&s7);
          wz3.join_map_into(s8);
          wz3.ascend_byte();
          rz4.ascend_byte();
        }
      }
    }
    let s9 = zp::sub(&s2, b1);
    let mut s10 = b1.clone();
    zp::grow(&mut s10, s9.clone());
    let s11 = if zp::equal(&s10, b1) && zp::equal(&s9, b2) { zp::Space::new() } else { r0(rt, b0, &s10, &s9) };
    let mut s12 = b1.clone();
    zp::grow(&mut s12, s11.clone());
    let res13 = s12;
    rt.leave();
    res13
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "d8c5038a8d51d2acd9c1", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
