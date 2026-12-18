// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key b10cc469687ccff6040f
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d9 = b0.path().len();
    rt.enter();
    let mut s6 = zp::Space::new();
    {
      let mut wz7 = s6.write_zipper();
      for h8 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h8);
        let s10 = r0(rt, n0, &mut *b0, b1, b2, b3, b4);
        wz7.join_map_into(s10);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p11 = zp::cat_path(&b0.path()[n0..d9], b"\x00");
        wz7.descend_to(&p11);
        let p12 = zp::cat_path(b"\x09\x0d\x0e\x0f\x0a\x00", &p11);
        let s13 = zp::unwrap(b1, &p12);
        let s14 = zp::res(b3, &s13);
        let s15 = r1(rt, &mut s14.read_zipper());
        let s16 = zp::res(b2, &s15);
        let s17 = r1(rt, &mut s16.read_zipper());
        let s18 = zp::sub(&s17, &s13);
        let s19 = zp::inter(&s18, b4);
        wz7.join_map_into(s19);
        wz7.ascend((&p11).len());
      }
    }
    let res20 = s6;
    rt.leave();
    res20
}

fn r1(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s21 = zp::Space::new();
    {
      let mut wz22 = s21.write_zipper();
      for h23 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h23);
        wz22.join_into(&*b0);
        b0.ascend_byte();
      }
      for h24 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h24);
        let s25 = r1(rt, &mut *b0);
        wz22.join_map_into(s25);
        b0.ascend_byte();
      }
    }
    let res26 = s21;
    rt.leave();
    res26
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[1], b"\x13\x07\x14\x0b\x11\x16\x00");
    let s2 = zp::unwrap(&i.m[1], b"\x09\x0d\x0e\x0f\x0a\x00");
    let s3 = zp::unwrap(&i.m[1], b"\x0c\x0b\x10\x07\x0f\x0b\x00");
    let s4 = r0(rt, 0, &mut i.m[0].read_zipper(), &i.m[1], &s1, &s2, &s3);
    let s5 = zp::wrap(&s4, b"\x01\x17\x11\x16\x00");
    s5
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "b10cc469687ccff6040f", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
