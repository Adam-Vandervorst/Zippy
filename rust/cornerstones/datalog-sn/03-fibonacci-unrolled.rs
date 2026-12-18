// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key f44d0f5ea374a968c3a7
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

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
        for h11 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h11);
          for h12 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h12);
            for h13 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h13);
              let p14 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s15 = b0.make_map();
              let s16 = r2(rt, &p14, &s15, b1);
              wz9.join_map_into(s16);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h17 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h17);
          for h18 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h18);
            let p19 = zp::cat_path(a0, b"\x00\x01\x01");
            let s20 = b0.make_map();
            let s21 = r2(rt, &p19, &s20, b1);
            wz9.join_map_into(s21);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h22 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h22);
        for h23 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h23);
          for h24 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h24);
            for h25 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h25);
              let p26 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s27 = b0.make_map();
              let s28 = r2(rt, &p26, &s27, b1);
              wz9.join_map_into(s28);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h29 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h29);
          let p30 = zp::cat_path(a0, b"\x01\x01");
          let s31 = b0.make_map();
          let s32 = r2(rt, &p30, &s31, b1);
          wz9.join_map_into(s32);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res33 = s8;
    rt.leave();
    res33
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s36 = zp::res(b1, b0);
    let mut s34 = zp::Space::new();
    {
      let mut wz35 = s34.write_zipper();
      {
        let mut rz37 = s36.read_zipper();
        for h38 in (rz37.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz37.descend_to_byte(h38);
          for h39 in (rz37.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz37.descend_to_byte(h39);
            for h40 in (rz37.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz37.descend_to_byte(h40);
              for h41 in (rz37.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz37.descend_to_byte(h41);
                wz35.join_into(&rz37);
                rz37.ascend_byte();
              }
              rz37.ascend_byte();
            }
            rz37.ascend_byte();
          }
          for h42 in (rz37.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz37.descend_to_byte(h42);
            for h43 in (rz37.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz37.descend_to_byte(h43);
              wz35.join_into(&rz37);
              rz37.ascend_byte();
            }
            rz37.ascend_byte();
          }
          rz37.ascend_byte();
        }
      }
      {
        let mut rz44 = s36.read_zipper();
        for h45 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz44.descend_to_byte(h45);
          for h46 in (rz44.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz44.descend_to_byte(h46);
            for h47 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz44.descend_to_byte(h47);
              for h48 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz44.descend_to_byte(h48);
                wz35.join_into(&rz44);
                rz44.ascend_byte();
              }
              rz44.ascend_byte();
            }
            rz44.ascend_byte();
          }
          for h49 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz44.descend_to_byte(h49);
            wz35.join_into(&rz44);
            rz44.ascend_byte();
          }
          rz44.ascend_byte();
        }
      }
    }
    let s50 = zp::wrap(&s34, a0);
    let res51 = s50;
    rt.leave();
    res51
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f44d0f5ea374a968c3a7", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
