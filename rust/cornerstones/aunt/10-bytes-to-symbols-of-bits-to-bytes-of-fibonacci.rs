// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 8fe6fb628377f4d2d557
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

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
      for h8 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h8);
        let s10 = r0(rt, n0, &mut *b0, b1, b2, b3, b4);
        wz7.join_map_into(s10);
        b0.ascend_byte();
      }
      for h11 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h11);
        let s12 = r1(rt, n0, &mut *b0, b1, b2, b3, b4);
        wz7.join_map_into(s12);
        b0.ascend_byte();
      }
    }
    let res13 = s6;
    rt.leave();
    res13
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d17 = b0.path().len();
    rt.enter();
    let mut s14 = zp::Space::new();
    {
      let mut wz15 = s14.write_zipper();
      for h16 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h16);
        let s18 = r0(rt, n0, &mut *b0, b1, b2, b3, b4);
        wz15.join_map_into(s18);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p19 = zp::cat_path(&b0.path()[n0..d17], b"\x01");
        wz15.descend_to(&p19);
        let p20 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p19);
        let s21 = zp::unwrap(b1, &p20);
        let s22 = zp::res(b3, &s21);
        let s23 = r2(rt, &mut s22.read_zipper());
        let s24 = zp::res(b2, &s23);
        let s25 = r2(rt, &mut s24.read_zipper());
        let s26 = zp::sub(&s25, &s21);
        let s27 = zp::inter(&s26, b4);
        wz15.join_map_into(s27);
        wz15.ascend((&p19).len());
      }
    }
    let res28 = s14;
    rt.leave();
    res28
}

fn r2(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s29 = zp::Space::new();
    {
      let mut wz30 = s29.write_zipper();
      for h31 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h31);
        let s32 = r2(rt, &mut *b0);
        wz30.join_map_into(s32);
        b0.ascend_byte();
      }
      for h33 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h33);
        let s34 = r3(rt, &mut *b0);
        wz30.join_map_into(s34);
        b0.ascend_byte();
      }
    }
    let res35 = s29;
    rt.leave();
    res35
}

fn r3(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s36 = zp::Space::new();
    {
      let mut wz37 = s36.write_zipper();
      for h38 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h38);
        let s39 = r2(rt, &mut *b0);
        wz37.join_map_into(s39);
        b0.ascend_byte();
      }
      for h40 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h40);
        wz37.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let res41 = s36;
    rt.leave();
    res41
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[1], b"\x01\x00\x01\x01");
    let s2 = zp::unwrap(&i.m[1], b"\x01\x00\x00\x00\x01\x01");
    let s3 = zp::unwrap(&i.m[1], b"\x01\x00\x00\x01\x01");
    let s4 = r0(rt, 0, &mut i.m[0].read_zipper(), &i.m[1], &s1, &s2, &s3);
    let s5 = zp::wrap(&s4, b"\x00\x00\x00\x00\x01\x01");
    s5
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "8fe6fb628377f4d2d557", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
