// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 1df23400cd894a0c4efa
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-lenprefix.rs -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--counts | --check]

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
        for h5 in (rz4.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          wz3.descend_to(b"\x00");
          let s6 = rz4.make_map();
          let s7 = zp::res(b0, &s6);
          {
            let mut rz8 = s7.read_zipper();
            rz8.descend_to(b"\x00");
            wz3.join_into(&rz8);
          }
          let s9 = zp::unwrap(&s7, b"\x01");
          let s10 = zp::tails_union(&s9);
          wz3.join_map_into(s10);
          wz3.ascend(1);
          rz4.ascend_byte();
        }
      }
      {
        let mut rz11 = b2.read_zipper();
        for h12 in (rz11.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz11.descend_to_byte(h12);
          for h13 in (rz11.child_mask()).iter() {
            rt.tick();
            rz11.descend_to_byte(h13);
            wz3.descend_to(&rz11.path()[0..2]);
            let s14 = rz11.make_map();
            let s15 = zp::res(b0, &s14);
            {
              let mut rz16 = s15.read_zipper();
              rz16.descend_to(b"\x00");
              wz3.join_into(&rz16);
            }
            let s17 = zp::unwrap(&s15, b"\x01");
            let s18 = zp::tails_union(&s17);
            wz3.join_map_into(s18);
            wz3.ascend(2);
            rz11.ascend_byte();
          }
          rz11.ascend_byte();
        }
      }
    }
    let s19 = zp::sub(&s2, b1);
    let mut s20 = b1.clone();
    zp::grow(&mut s20, s19.clone());
    let s21 = if zp::equal(&s20, b1) && zp::equal(&s19, b2) { zp::Space::new() } else { r0(rt, b0, &s20, &s19) };
    let mut s22 = b1.clone();
    zp::grow(&mut s22, s21.clone());
    let res23 = s22;
    rt.leave();
    res23
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "1df23400cd894a0c4efa", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
