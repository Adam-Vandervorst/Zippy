// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key ec37b3aa4976a2b40c99
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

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
          for h6 in (rz4.child_mask()).iter() {
            rt.tick();
            rz4.descend_to_byte(h6);
            for h7 in (rz4.child_mask()).iter() {
              rt.tick();
              rz4.descend_to_byte(h7);
              for h8 in (rz4.child_mask()).iter() {
                rt.tick();
                rz4.descend_to_byte(h8);
                wz3.descend_to(&rz4.path()[0..4]);
                let s9 = rz4.make_map();
                let s10 = zp::res(b0, &s9);
                let s11 = zp::tails_union(&s10);
                let s12 = zp::tails_union(&s11);
                let s13 = zp::tails_union(&s12);
                let s14 = zp::tails_union(&s13);
                wz3.join_map_into(s14);
                wz3.ascend(4);
                rz4.ascend_byte();
              }
              rz4.ascend_byte();
            }
            rz4.ascend_byte();
          }
          rz4.ascend_byte();
        }
      }
    }
    let s15 = zp::sub(&s2, b1);
    let mut s16 = b1.clone();
    zp::grow(&mut s16, s15.clone());
    let s17 = if zp::equal(&s16, b1) && zp::equal(&s15, b2) { zp::Space::new() } else { r0(rt, b0, &s16, &s15) };
    let mut s18 = b1.clone();
    zp::grow(&mut s18, s17.clone());
    let res19 = s18;
    rt.leave();
    res19
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "ec37b3aa4976a2b40c99", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
