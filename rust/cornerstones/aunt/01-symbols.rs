// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 7c538a6c3ed2c66c4850
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s5 = zp::unwrap(&i.m[1], b"\x0b");
    let s6 = zp::unwrap(&i.m[1], b"\x08");
    let mut z7 = i.m[1].read_zipper();
    z7.descend_to(b"\x09");
    let s16 = z7.make_map();
    z7.ascend(1);
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          wz2.descend_to_byte(h4);
          let hp8 = [h4];
          let p9 = [0x08, h4];
          z7.descend_to(&p9);
          let s10 = z7.make_map();
          z7.ascend(2);
          let s11 = zp::res(&s6, &s10);
          let s12 = zp::tails_union(&s11);
          let s13 = zp::res(&s5, &s12);
          let s14 = zp::tails_union(&s13);
          let s15 = zp::sub(&s14, &s10);
          let s17 = zp::inter(&s15, &s16);
          wz2.join_map_into(s17);
          wz2.ascend_byte();
        }
      }
    }
    let s18 = zp::wrap(&s1, b"\x01");
    s18
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "7c538a6c3ed2c66c4850", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
