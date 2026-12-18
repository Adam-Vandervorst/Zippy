// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key d79373d152329a5a7f2a
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s2 = r1(rt, 0, &mut b2.read_zipper(), b0);
    let s3 = zp::sub(&s2, b1);
    let mut s4 = b1.clone();
    zp::grow(&mut s4, s3.clone());
    let s5 = if zp::equal(&s4, b1) && zp::equal(&s3, b2) { zp::Space::new() } else { r0(rt, b0, &s4, &s3) };
    let mut s6 = b1.clone();
    zp::grow(&mut s6, s5.clone());
    let res7 = s6;
    rt.leave();
    res7
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d11 = b0.path().len();
    rt.enter();
    let mut s8 = zp::Space::new();
    {
      let mut wz9 = s8.write_zipper();
      for h10 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h10);
        let p12 = zp::cat_path(&b0.path()[n0..d11], b"\x00");
        wz9.descend_to(&p12);
        let s13 = b0.make_map();
        let s14 = zp::res(b1, &s13);
        let s15 = r2(rt, &mut s14.read_zipper());
        wz9.join_map_into(s15);
        wz9.ascend((&p12).len());
        b0.ascend_byte();
      }
      for h16 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h16);
        let s17 = r1(rt, n0, &mut *b0, b1);
        wz9.join_map_into(s17);
        b0.ascend_byte();
      }
    }
    let res18 = s8;
    rt.leave();
    res18
}

fn r2(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s19 = zp::Space::new();
    {
      let mut wz20 = s19.write_zipper();
      for h21 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h21);
        wz20.join_into(&*b0);
        b0.ascend_byte();
      }
      for h22 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h22);
        let s23 = r2(rt, &mut *b0);
        wz20.join_map_into(s23);
        b0.ascend_byte();
      }
    }
    let res24 = s19;
    rt.leave();
    res24
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "d79373d152329a5a7f2a", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
