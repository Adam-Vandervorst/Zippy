// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key df90d4e8f8670da819f0
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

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
        let s12 = r1(rt, n0, &mut *b0, b1);
        wz9.join_map_into(s12);
        b0.ascend_byte();
      }
      for h13 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h13);
        let s14 = r2(rt, n0, &mut *b0, b1);
        wz9.join_map_into(s14);
        b0.ascend_byte();
      }
    }
    let res15 = s8;
    rt.leave();
    res15
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d19 = b0.path().len();
    rt.enter();
    let mut s16 = zp::Space::new();
    {
      let mut wz17 = s16.write_zipper();
      for h18 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h18);
        let s20 = r1(rt, n0, &mut *b0, b1);
        wz17.join_map_into(s20);
        b0.ascend_byte();
      }
      for h21 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h21);
        let p22 = zp::cat_path(&b0.path()[n0..d19], b"\x01");
        wz17.descend_to(&p22);
        let s23 = b0.make_map();
        let s24 = zp::res(b1, &s23);
        let s25 = r3(rt, &mut s24.read_zipper());
        wz17.join_map_into(s25);
        wz17.ascend((&p22).len());
        b0.ascend_byte();
      }
    }
    let res26 = s16;
    rt.leave();
    res26
}

fn r3(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s27 = zp::Space::new();
    {
      let mut wz28 = s27.write_zipper();
      for h29 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h29);
        let s30 = r3(rt, &mut *b0);
        wz28.join_map_into(s30);
        b0.ascend_byte();
      }
      for h31 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h31);
        let s32 = r4(rt, &mut *b0);
        wz28.join_map_into(s32);
        b0.ascend_byte();
      }
    }
    let res33 = s27;
    rt.leave();
    res33
}

fn r4(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s34 = zp::Space::new();
    {
      let mut wz35 = s34.write_zipper();
      for h36 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h36);
        let s37 = r3(rt, &mut *b0);
        wz35.join_map_into(s37);
        b0.ascend_byte();
      }
      for h38 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h38);
        wz35.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let res39 = s34;
    rt.leave();
    res39
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "df90d4e8f8670da819f0", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
