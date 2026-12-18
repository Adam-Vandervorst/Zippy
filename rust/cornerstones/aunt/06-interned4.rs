// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key e7ede6c0d0255f240cda
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s13 = zp::unwrap(&i.m[1], b"\x00\x00\x00\x0b");
    let s14 = zp::unwrap(&i.m[1], b"\x00\x00\x00\x08");
    let mut z15 = i.m[1].read_zipper();
    z15.descend_to(b"\x00\x00\x00\x09");
    let s29 = z15.make_map();
    z15.ascend(4);
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let hp8 = [h4];
          for h5 in (rz3.child_mask()).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let hp9 = [h5];
            for h6 in (rz3.child_mask()).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let hp10 = [h6];
              for h7 in (rz3.child_mask()).iter() {
                rt.tick();
                let hp11 = [h7];
                let p12 = [h4, h5, h6, h7];
                wz2.descend_to(&p12);
                let p16 = [0x00, 0x00, 0x00, 0x08, h4, h5, h6, h7];
                z15.descend_to(&p16);
                let s17 = z15.make_map();
                z15.ascend(8);
                let s18 = zp::res(&s14, &s17);
                let s19 = zp::tails_union(&s18);
                let s20 = zp::tails_union(&s19);
                let s21 = zp::tails_union(&s20);
                let s22 = zp::tails_union(&s21);
                let s23 = zp::res(&s13, &s22);
                let s24 = zp::tails_union(&s23);
                let s25 = zp::tails_union(&s24);
                let s26 = zp::tails_union(&s25);
                let s27 = zp::tails_union(&s26);
                let s28 = zp::sub(&s27, &s17);
                let s30 = zp::inter(&s28, &s29);
                wz2.join_map_into(s30);
                wz2.ascend(4);
              }
              rz3.ascend_byte();
            }
            rz3.ascend_byte();
          }
          rz3.ascend_byte();
        }
      }
    }
    let s31 = zp::wrap(&s1, b"\x00\x00\x00\x01");
    s31
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "e7ede6c0d0255f240cda", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
