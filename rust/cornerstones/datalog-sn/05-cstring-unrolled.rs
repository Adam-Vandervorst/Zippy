// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 502c793e1e3343aa2e6c
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s2 = r1(rt, b"", &mut b2.read_zipper(), b0);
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

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s8 = zp::Space::new();
    {
      let mut wz9 = s8.write_zipper();
      for h10 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h10);
        let p11 = zp::cat_path(a0, b"\x00");
        wz9.descend_to(&p11);
        let s12 = b0.make_map();
        let s13 = zp::res(b1, &s12);
        {
          let mut rz14 = s13.read_zipper();
          for h15 in (rz14.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz14.descend_to_byte(h15);
            wz9.join_into(&rz14);
            rz14.ascend_byte();
          }
        }
        {
          let mut rz16 = s13.read_zipper();
          for h17 in (rz16.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz16.descend_to_byte(h17);
            for h18 in (rz16.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz16.descend_to_byte(h18);
              wz9.join_into(&rz16);
              rz16.ascend_byte();
            }
            rz16.ascend_byte();
          }
        }
        wz9.ascend((&p11).len());
        b0.ascend_byte();
      }
      for h19 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h19);
        let hp21 = [h19];
        for h20 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h20);
          let p22 = zp::cat_path(a0, &hp21);
          let p23 = zp::cat_path(&p22, b"\x00");
          wz9.descend_to(&p23);
          let s24 = b0.make_map();
          let s25 = zp::res(b1, &s24);
          {
            let mut rz26 = s25.read_zipper();
            for h27 in (rz26.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz26.descend_to_byte(h27);
              wz9.join_into(&rz26);
              rz26.ascend_byte();
            }
          }
          {
            let mut rz28 = s25.read_zipper();
            for h29 in (rz28.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz28.descend_to_byte(h29);
              for h30 in (rz28.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz28.descend_to_byte(h30);
                wz9.join_into(&rz28);
                rz28.ascend_byte();
              }
              rz28.ascend_byte();
            }
          }
          wz9.ascend((&p23).len());
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res31 = s8;
    rt.leave();
    res31
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "502c793e1e3343aa2e6c", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
