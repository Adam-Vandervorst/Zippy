// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 8f2c79723ff8aa9da321
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x01\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s9 = zp::res(b0, &L1);
    let s33 = zp::raf(b0, &L1);
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz10 = s9.read_zipper();
        for h11 in (rz10.child_mask()).iter() {
          rt.tick();
          rz10.descend_to_byte(h11);
          let p19 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let s21 = zp::single(&p19);
          let s22 = zp::inter(&s21, &L2);
          let s23 = r2(rt, &s22);
          let s24 = zp::inter(&s21, &L3);
          let s25 = r2(rt, &s24);
          let s26 = zp::inter(&s21, &L4);
          let s27 = r2(rt, &s26);
          let s28 = zp::inter(&s21, &L5);
          let s29 = r2(rt, &s28);
          let s30 = r3(rt, b"", &L6);
          let s31 = zp::unwrap(&s30, &p19);
          for h12 in (rz10.child_mask()).iter() {
            rt.tick();
            rz10.descend_to_byte(h12);
            for h13 in (rz10.child_mask()).iter() {
              rt.tick();
              rz10.descend_to_byte(h13);
              for h14 in (rz10.child_mask()).iter() {
                rt.tick();
                rz10.descend_to_byte(h14);
                for h15 in (rz10.child_mask()).iter() {
                  rt.tick();
                  rz10.descend_to_byte(h15);
                  for h16 in (rz10.child_mask()).iter() {
                    rt.tick();
                    rz10.descend_to_byte(h16);
                    for h17 in (rz10.child_mask()).iter() {
                      rt.tick();
                      rz10.descend_to_byte(h17);
                      for h18 in (rz10.child_mask()).iter() {
                        rt.tick();
                        rz10.descend_to_byte(h18);
                        let s20 = rz10.make_map();
                        let s32 = r1(rt, b"", &p19, &s20, &s23, &s25, &s27, &s29, &s31, &s30);
                        wz8.join_map_into(s32);
                        rz10.ascend_byte();
                      }
                      rz10.ascend_byte();
                    }
                    rz10.ascend_byte();
                  }
                  rz10.ascend_byte();
                }
                rz10.ascend_byte();
              }
              rz10.ascend_byte();
            }
            rz10.ascend_byte();
          }
          rz10.ascend_byte();
        }
      }
      {
        let mut rz34 = s33.read_zipper();
        for h35 in (rz34.child_mask()).iter() {
          rt.tick();
          rz34.descend_to_byte(h35);
          let hp43 = [h35];
          for h36 in (rz34.child_mask()).iter() {
            rt.tick();
            rz34.descend_to_byte(h36);
            let hp44 = [h36];
            for h37 in (rz34.child_mask()).iter() {
              rt.tick();
              rz34.descend_to_byte(h37);
              let hp45 = [h37];
              for h38 in (rz34.child_mask()).iter() {
                rt.tick();
                rz34.descend_to_byte(h38);
                let hp46 = [h38];
                for h39 in (rz34.child_mask()).iter() {
                  rt.tick();
                  rz34.descend_to_byte(h39);
                  let hp47 = [h39];
                  for h40 in (rz34.child_mask()).iter() {
                    rt.tick();
                    rz34.descend_to_byte(h40);
                    let hp48 = [h40];
                    for h41 in (rz34.child_mask()).iter() {
                      rt.tick();
                      rz34.descend_to_byte(h41);
                      let hp49 = [h41];
                      for h42 in (rz34.child_mask()).iter() {
                        rt.tick();
                        rz34.descend_to_byte(h42);
                        let hp50 = [h42];
                        let p51 = zp::cat_path(a0, &rz34.path()[0..8]);
                        let s52 = rz34.make_map();
                        let s53 = r0(rt, &p51, &s52);
                        wz8.join_map_into(s53);
                        rz34.ascend_byte();
                      }
                      rz34.ascend_byte();
                    }
                    rz34.ascend_byte();
                  }
                  rz34.ascend_byte();
                }
                rz34.ascend_byte();
              }
              rz34.ascend_byte();
            }
            rz34.ascend_byte();
          }
          rz34.ascend_byte();
        }
      }
    }
    let res54 = s7;
    rt.leave();
    res54
}

fn r1(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space) -> zp::Space {
    rt.enter();
    let s57 = zp::res(b0, &L1);
    let s70 = zp::raf(b0, &L1);
    let mut s55 = zp::Space::new();
    {
      let mut wz56 = s55.write_zipper();
      {
        let mut rz58 = s57.read_zipper();
        for h59 in (rz58.child_mask()).iter() {
          rt.tick();
          rz58.descend_to_byte(h59);
          let p67 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h60 in (rz58.child_mask()).iter() {
            rt.tick();
            rz58.descend_to_byte(h60);
            for h61 in (rz58.child_mask()).iter() {
              rt.tick();
              rz58.descend_to_byte(h61);
              for h62 in (rz58.child_mask()).iter() {
                rt.tick();
                rz58.descend_to_byte(h62);
                for h63 in (rz58.child_mask()).iter() {
                  rt.tick();
                  rz58.descend_to_byte(h63);
                  for h64 in (rz58.child_mask()).iter() {
                    rt.tick();
                    rz58.descend_to_byte(h64);
                    for h65 in (rz58.child_mask()).iter() {
                      rt.tick();
                      rz58.descend_to_byte(h65);
                      for h66 in (rz58.child_mask()).iter() {
                        rt.tick();
                        rz58.descend_to_byte(h66);
                        let s68 = rz58.make_map();
                        let s69 = r4(rt, b"", &p67, a1, &s68, b1, b2, b3, b4, b5, b6);
                        wz56.join_map_into(s69);
                        rz58.ascend_byte();
                      }
                      rz58.ascend_byte();
                    }
                    rz58.ascend_byte();
                  }
                  rz58.ascend_byte();
                }
                rz58.ascend_byte();
              }
              rz58.ascend_byte();
            }
            rz58.ascend_byte();
          }
          rz58.ascend_byte();
        }
      }
      {
        let mut rz71 = s70.read_zipper();
        for h72 in (rz71.child_mask()).iter() {
          rt.tick();
          rz71.descend_to_byte(h72);
          let hp80 = [h72];
          for h73 in (rz71.child_mask()).iter() {
            rt.tick();
            rz71.descend_to_byte(h73);
            let hp81 = [h73];
            for h74 in (rz71.child_mask()).iter() {
              rt.tick();
              rz71.descend_to_byte(h74);
              let hp82 = [h74];
              for h75 in (rz71.child_mask()).iter() {
                rt.tick();
                rz71.descend_to_byte(h75);
                let hp83 = [h75];
                for h76 in (rz71.child_mask()).iter() {
                  rt.tick();
                  rz71.descend_to_byte(h76);
                  let hp84 = [h76];
                  for h77 in (rz71.child_mask()).iter() {
                    rt.tick();
                    rz71.descend_to_byte(h77);
                    let hp85 = [h77];
                    for h78 in (rz71.child_mask()).iter() {
                      rt.tick();
                      rz71.descend_to_byte(h78);
                      let hp86 = [h78];
                      for h79 in (rz71.child_mask()).iter() {
                        rt.tick();
                        rz71.descend_to_byte(h79);
                        let hp87 = [h79];
                        let p88 = zp::cat_path(a0, &rz71.path()[0..8]);
                        let s89 = rz71.make_map();
                        let s90 = r1(rt, &p88, a1, &s89, b1, b2, b3, b4, b5, b6);
                        wz56.join_map_into(s90);
                        rz71.ascend_byte();
                      }
                      rz71.ascend_byte();
                    }
                    rz71.ascend_byte();
                  }
                  rz71.ascend_byte();
                }
                rz71.ascend_byte();
              }
              rz71.ascend_byte();
            }
            rz71.ascend_byte();
          }
          rz71.ascend_byte();
        }
      }
    }
    let res91 = s55;
    rt.leave();
    res91
}

fn r2(rt: &mut zp::Rt, b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s94 = zp::res(b0, &L1);
    let s104 = zp::raf(b0, &L1);
    let mut s92 = zp::Space::new();
    {
      let mut wz93 = s92.write_zipper();
      {
        let mut rz95 = s94.read_zipper();
        for h96 in (rz95.child_mask()).iter() {
          rt.tick();
          rz95.descend_to_byte(h96);
          for h97 in (rz95.child_mask()).iter() {
            rt.tick();
            rz95.descend_to_byte(h97);
            for h98 in (rz95.child_mask()).iter() {
              rt.tick();
              rz95.descend_to_byte(h98);
              for h99 in (rz95.child_mask()).iter() {
                rt.tick();
                rz95.descend_to_byte(h99);
                for h100 in (rz95.child_mask()).iter() {
                  rt.tick();
                  rz95.descend_to_byte(h100);
                  for h101 in (rz95.child_mask()).iter() {
                    rt.tick();
                    rz95.descend_to_byte(h101);
                    for h102 in (rz95.child_mask()).iter() {
                      rt.tick();
                      rz95.descend_to_byte(h102);
                      for h103 in (rz95.child_mask()).iter() {
                        rt.tick();
                        rz95.descend_to_byte(h103);
                        wz93.join_into(&rz95);
                        rz95.ascend_byte();
                      }
                      rz95.ascend_byte();
                    }
                    rz95.ascend_byte();
                  }
                  rz95.ascend_byte();
                }
                rz95.ascend_byte();
              }
              rz95.ascend_byte();
            }
            rz95.ascend_byte();
          }
          rz95.ascend_byte();
        }
      }
      {
        let mut rz105 = s104.read_zipper();
        for h106 in (rz105.child_mask()).iter() {
          rt.tick();
          rz105.descend_to_byte(h106);
          for h107 in (rz105.child_mask()).iter() {
            rt.tick();
            rz105.descend_to_byte(h107);
            for h108 in (rz105.child_mask()).iter() {
              rt.tick();
              rz105.descend_to_byte(h108);
              for h109 in (rz105.child_mask()).iter() {
                rt.tick();
                rz105.descend_to_byte(h109);
                for h110 in (rz105.child_mask()).iter() {
                  rt.tick();
                  rz105.descend_to_byte(h110);
                  for h111 in (rz105.child_mask()).iter() {
                    rt.tick();
                    rz105.descend_to_byte(h111);
                    for h112 in (rz105.child_mask()).iter() {
                      rt.tick();
                      rz105.descend_to_byte(h112);
                      for h113 in (rz105.child_mask()).iter() {
                        rt.tick();
                        rz105.descend_to_byte(h113);
                        let s114 = rz105.make_map();
                        let s115 = r2(rt, &s114);
                        wz93.join_map_into(s115);
                        rz105.ascend_byte();
                      }
                      rz105.ascend_byte();
                    }
                    rz105.ascend_byte();
                  }
                  rz105.ascend_byte();
                }
                rz105.ascend_byte();
              }
              rz105.ascend_byte();
            }
            rz105.ascend_byte();
          }
          rz105.ascend_byte();
        }
      }
    }
    let res116 = s92;
    rt.leave();
    res116
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s119 = zp::res(b0, &L1);
    let s132 = zp::raf(b0, &L1);
    let mut s117 = zp::Space::new();
    {
      let mut wz118 = s117.write_zipper();
      {
        let mut rz120 = s119.read_zipper();
        for h121 in (rz120.child_mask()).iter() {
          rt.tick();
          rz120.descend_to_byte(h121);
          let p129 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h122 in (rz120.child_mask()).iter() {
            rt.tick();
            rz120.descend_to_byte(h122);
            for h123 in (rz120.child_mask()).iter() {
              rt.tick();
              rz120.descend_to_byte(h123);
              for h124 in (rz120.child_mask()).iter() {
                rt.tick();
                rz120.descend_to_byte(h124);
                for h125 in (rz120.child_mask()).iter() {
                  rt.tick();
                  rz120.descend_to_byte(h125);
                  for h126 in (rz120.child_mask()).iter() {
                    rt.tick();
                    rz120.descend_to_byte(h126);
                    for h127 in (rz120.child_mask()).iter() {
                      rt.tick();
                      rz120.descend_to_byte(h127);
                      for h128 in (rz120.child_mask()).iter() {
                        rt.tick();
                        rz120.descend_to_byte(h128);
                        let s130 = rz120.make_map();
                        let s131 = r5(rt, b"", &p129, &s130);
                        wz118.join_map_into(s131);
                        rz120.ascend_byte();
                      }
                      rz120.ascend_byte();
                    }
                    rz120.ascend_byte();
                  }
                  rz120.ascend_byte();
                }
                rz120.ascend_byte();
              }
              rz120.ascend_byte();
            }
            rz120.ascend_byte();
          }
          rz120.ascend_byte();
        }
      }
      {
        let mut rz133 = s132.read_zipper();
        for h134 in (rz133.child_mask()).iter() {
          rt.tick();
          rz133.descend_to_byte(h134);
          let hp142 = [h134];
          for h135 in (rz133.child_mask()).iter() {
            rt.tick();
            rz133.descend_to_byte(h135);
            let hp143 = [h135];
            for h136 in (rz133.child_mask()).iter() {
              rt.tick();
              rz133.descend_to_byte(h136);
              let hp144 = [h136];
              for h137 in (rz133.child_mask()).iter() {
                rt.tick();
                rz133.descend_to_byte(h137);
                let hp145 = [h137];
                for h138 in (rz133.child_mask()).iter() {
                  rt.tick();
                  rz133.descend_to_byte(h138);
                  let hp146 = [h138];
                  for h139 in (rz133.child_mask()).iter() {
                    rt.tick();
                    rz133.descend_to_byte(h139);
                    let hp147 = [h139];
                    for h140 in (rz133.child_mask()).iter() {
                      rt.tick();
                      rz133.descend_to_byte(h140);
                      let hp148 = [h140];
                      for h141 in (rz133.child_mask()).iter() {
                        rt.tick();
                        rz133.descend_to_byte(h141);
                        let hp149 = [h141];
                        let p150 = zp::cat_path(a0, &rz133.path()[0..8]);
                        let s151 = rz133.make_map();
                        let s152 = r3(rt, &p150, &s151);
                        wz118.join_map_into(s152);
                        rz133.ascend_byte();
                      }
                      rz133.ascend_byte();
                    }
                    rz133.ascend_byte();
                  }
                  rz133.ascend_byte();
                }
                rz133.ascend_byte();
              }
              rz133.ascend_byte();
            }
            rz133.ascend_byte();
          }
          rz133.ascend_byte();
        }
      }
    }
    let res153 = s117;
    rt.leave();
    res153
}

fn r4(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space) -> zp::Space {
    rt.enter();
    let s156 = zp::res(b0, &L1);
    let s169 = zp::raf(b0, &L1);
    let mut s154 = zp::Space::new();
    {
      let mut wz155 = s154.write_zipper();
      {
        let mut rz157 = s156.read_zipper();
        for h158 in (rz157.child_mask()).iter() {
          rt.tick();
          rz157.descend_to_byte(h158);
          let p166 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h159 in (rz157.child_mask()).iter() {
            rt.tick();
            rz157.descend_to_byte(h159);
            for h160 in (rz157.child_mask()).iter() {
              rt.tick();
              rz157.descend_to_byte(h160);
              for h161 in (rz157.child_mask()).iter() {
                rt.tick();
                rz157.descend_to_byte(h161);
                for h162 in (rz157.child_mask()).iter() {
                  rt.tick();
                  rz157.descend_to_byte(h162);
                  for h163 in (rz157.child_mask()).iter() {
                    rt.tick();
                    rz157.descend_to_byte(h163);
                    for h164 in (rz157.child_mask()).iter() {
                      rt.tick();
                      rz157.descend_to_byte(h164);
                      for h165 in (rz157.child_mask()).iter() {
                        rt.tick();
                        rz157.descend_to_byte(h165);
                        let s167 = rz157.make_map();
                        let s168 = r6(rt, b"", a1, &p166, a2, &s167, b1, b2, b3, b4, b5, b6);
                        wz155.join_map_into(s168);
                        rz157.ascend_byte();
                      }
                      rz157.ascend_byte();
                    }
                    rz157.ascend_byte();
                  }
                  rz157.ascend_byte();
                }
                rz157.ascend_byte();
              }
              rz157.ascend_byte();
            }
            rz157.ascend_byte();
          }
          rz157.ascend_byte();
        }
      }
      {
        let mut rz170 = s169.read_zipper();
        for h171 in (rz170.child_mask()).iter() {
          rt.tick();
          rz170.descend_to_byte(h171);
          let hp179 = [h171];
          for h172 in (rz170.child_mask()).iter() {
            rt.tick();
            rz170.descend_to_byte(h172);
            let hp180 = [h172];
            for h173 in (rz170.child_mask()).iter() {
              rt.tick();
              rz170.descend_to_byte(h173);
              let hp181 = [h173];
              for h174 in (rz170.child_mask()).iter() {
                rt.tick();
                rz170.descend_to_byte(h174);
                let hp182 = [h174];
                for h175 in (rz170.child_mask()).iter() {
                  rt.tick();
                  rz170.descend_to_byte(h175);
                  let hp183 = [h175];
                  for h176 in (rz170.child_mask()).iter() {
                    rt.tick();
                    rz170.descend_to_byte(h176);
                    let hp184 = [h176];
                    for h177 in (rz170.child_mask()).iter() {
                      rt.tick();
                      rz170.descend_to_byte(h177);
                      let hp185 = [h177];
                      for h178 in (rz170.child_mask()).iter() {
                        rt.tick();
                        rz170.descend_to_byte(h178);
                        let hp186 = [h178];
                        let p187 = zp::cat_path(a0, &rz170.path()[0..8]);
                        let s188 = rz170.make_map();
                        let s189 = r4(rt, &p187, a1, a2, &s188, b1, b2, b3, b4, b5, b6);
                        wz155.join_map_into(s189);
                        rz170.ascend_byte();
                      }
                      rz170.ascend_byte();
                    }
                    rz170.ascend_byte();
                  }
                  rz170.ascend_byte();
                }
                rz170.ascend_byte();
              }
              rz170.ascend_byte();
            }
            rz170.ascend_byte();
          }
          rz170.ascend_byte();
        }
      }
    }
    let res190 = s154;
    rt.leave();
    res190
}

fn r5(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s193 = zp::res(b0, &L1);
    let s208 = zp::raf(b0, &L1);
    let mut s191 = zp::Space::new();
    {
      let mut wz192 = s191.write_zipper();
      {
        let mut rz194 = s193.read_zipper();
        for h195 in (rz194.child_mask()).iter() {
          rt.tick();
          rz194.descend_to_byte(h195);
          let p203 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p204 = zp::cat_path(a1, &p203);
          for h196 in (rz194.child_mask()).iter() {
            rt.tick();
            rz194.descend_to_byte(h196);
            for h197 in (rz194.child_mask()).iter() {
              rt.tick();
              rz194.descend_to_byte(h197);
              for h198 in (rz194.child_mask()).iter() {
                rt.tick();
                rz194.descend_to_byte(h198);
                for h199 in (rz194.child_mask()).iter() {
                  rt.tick();
                  rz194.descend_to_byte(h199);
                  for h200 in (rz194.child_mask()).iter() {
                    rt.tick();
                    rz194.descend_to_byte(h200);
                    for h201 in (rz194.child_mask()).iter() {
                      rt.tick();
                      rz194.descend_to_byte(h201);
                      for h202 in (rz194.child_mask()).iter() {
                        rt.tick();
                        rz194.descend_to_byte(h202);
                        wz192.descend_to(&p204);
                        let s205 = rz194.make_map();
                        let s206 = r7(rt, b"", &s205);
                        let s207 = zp::raf(&L7, &s206);
                        wz192.join_map_into(s207);
                        wz192.join_into(&rz194);
                        wz192.ascend((&p204).len());
                        rz194.ascend_byte();
                      }
                      rz194.ascend_byte();
                    }
                    rz194.ascend_byte();
                  }
                  rz194.ascend_byte();
                }
                rz194.ascend_byte();
              }
              rz194.ascend_byte();
            }
            rz194.ascend_byte();
          }
          rz194.ascend_byte();
        }
      }
      {
        let mut rz209 = s208.read_zipper();
        for h210 in (rz209.child_mask()).iter() {
          rt.tick();
          rz209.descend_to_byte(h210);
          let hp218 = [h210];
          for h211 in (rz209.child_mask()).iter() {
            rt.tick();
            rz209.descend_to_byte(h211);
            let hp219 = [h211];
            for h212 in (rz209.child_mask()).iter() {
              rt.tick();
              rz209.descend_to_byte(h212);
              let hp220 = [h212];
              for h213 in (rz209.child_mask()).iter() {
                rt.tick();
                rz209.descend_to_byte(h213);
                let hp221 = [h213];
                for h214 in (rz209.child_mask()).iter() {
                  rt.tick();
                  rz209.descend_to_byte(h214);
                  let hp222 = [h214];
                  for h215 in (rz209.child_mask()).iter() {
                    rt.tick();
                    rz209.descend_to_byte(h215);
                    let hp223 = [h215];
                    for h216 in (rz209.child_mask()).iter() {
                      rt.tick();
                      rz209.descend_to_byte(h216);
                      let hp224 = [h216];
                      for h217 in (rz209.child_mask()).iter() {
                        rt.tick();
                        rz209.descend_to_byte(h217);
                        let hp225 = [h217];
                        let p226 = zp::cat_path(a0, &rz209.path()[0..8]);
                        let s227 = rz209.make_map();
                        let s228 = r5(rt, &p226, a1, &s227);
                        wz192.join_map_into(s228);
                        rz209.ascend_byte();
                      }
                      rz209.ascend_byte();
                    }
                    rz209.ascend_byte();
                  }
                  rz209.ascend_byte();
                }
                rz209.ascend_byte();
              }
              rz209.ascend_byte();
            }
            rz209.ascend_byte();
          }
          rz209.ascend_byte();
        }
      }
    }
    let res229 = s191;
    rt.leave();
    res229
}

fn r6(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space) -> zp::Space {
    rt.enter();
    let s232 = zp::raf(b0, &L1);
    let s253 = zp::res(b0, &L1);
    let mut s230 = zp::Space::new();
    {
      let mut wz231 = s230.write_zipper();
      {
        let mut rz233 = s232.read_zipper();
        for h234 in (rz233.child_mask()).iter() {
          rt.tick();
          rz233.descend_to_byte(h234);
          let hp242 = [h234];
          for h235 in (rz233.child_mask()).iter() {
            rt.tick();
            rz233.descend_to_byte(h235);
            let hp243 = [h235];
            for h236 in (rz233.child_mask()).iter() {
              rt.tick();
              rz233.descend_to_byte(h236);
              let hp244 = [h236];
              for h237 in (rz233.child_mask()).iter() {
                rt.tick();
                rz233.descend_to_byte(h237);
                let hp245 = [h237];
                for h238 in (rz233.child_mask()).iter() {
                  rt.tick();
                  rz233.descend_to_byte(h238);
                  let hp246 = [h238];
                  for h239 in (rz233.child_mask()).iter() {
                    rt.tick();
                    rz233.descend_to_byte(h239);
                    let hp247 = [h239];
                    for h240 in (rz233.child_mask()).iter() {
                      rt.tick();
                      rz233.descend_to_byte(h240);
                      let hp248 = [h240];
                      for h241 in (rz233.child_mask()).iter() {
                        rt.tick();
                        rz233.descend_to_byte(h241);
                        let hp249 = [h241];
                        let p250 = zp::cat_path(a0, &rz233.path()[0..8]);
                        let s251 = rz233.make_map();
                        let s252 = r6(rt, &p250, a1, a2, a3, &s251, b1, b2, b3, b4, b5, b6);
                        wz231.join_map_into(s252);
                        rz233.ascend_byte();
                      }
                      rz233.ascend_byte();
                    }
                    rz233.ascend_byte();
                  }
                  rz233.ascend_byte();
                }
                rz233.ascend_byte();
              }
              rz233.ascend_byte();
            }
            rz233.ascend_byte();
          }
          rz233.ascend_byte();
        }
      }
      let g254 = { let mut z = s253.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g254 {
        let p255 = zp::cat_path(a1, a2);
        let p256 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p257 = zp::cat_path(&p255, &p256);
        let s258 = zp::single(&p257);
        let s259 = r10(rt, b"", &s258);
        let s260 = zp::cat(b1, &s259);
        let s261 = r11(rt, b"", &s258);
        let s262 = zp::cat(b2, &s261);
        let s263 = r12(rt, b"", &s258);
        let s264 = zp::cat(b3, &s263);
        let s265 = r13(rt, b"", &s258);
        let s266 = zp::cat(b4, &s265);
        let mut s267 = s260.clone();
        zp::grow(&mut s267, s262.clone());
        zp::grow(&mut s267, s264.clone());
        zp::grow(&mut s267, s266.clone());
        let s268 = r9(rt, b"", a3, &s267, b5);
        let s269 = r8(rt, b"", a3, &s268, b6);
        wz231.join_map_into(s269);
      }
    }
    let res270 = s230;
    rt.leave();
    res270
}

fn r7(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s273 = zp::raf(b0, &L1);
    let s294 = zp::res(b0, &L1);
    let mut s271 = zp::Space::new();
    {
      let mut wz272 = s271.write_zipper();
      {
        let mut rz274 = s273.read_zipper();
        for h275 in (rz274.child_mask()).iter() {
          rt.tick();
          rz274.descend_to_byte(h275);
          let hp283 = [h275];
          for h276 in (rz274.child_mask()).iter() {
            rt.tick();
            rz274.descend_to_byte(h276);
            let hp284 = [h276];
            for h277 in (rz274.child_mask()).iter() {
              rt.tick();
              rz274.descend_to_byte(h277);
              let hp285 = [h277];
              for h278 in (rz274.child_mask()).iter() {
                rt.tick();
                rz274.descend_to_byte(h278);
                let hp286 = [h278];
                for h279 in (rz274.child_mask()).iter() {
                  rt.tick();
                  rz274.descend_to_byte(h279);
                  let hp287 = [h279];
                  for h280 in (rz274.child_mask()).iter() {
                    rt.tick();
                    rz274.descend_to_byte(h280);
                    let hp288 = [h280];
                    for h281 in (rz274.child_mask()).iter() {
                      rt.tick();
                      rz274.descend_to_byte(h281);
                      let hp289 = [h281];
                      for h282 in (rz274.child_mask()).iter() {
                        rt.tick();
                        rz274.descend_to_byte(h282);
                        let hp290 = [h282];
                        let p291 = zp::cat_path(a0, &rz274.path()[0..8]);
                        let s292 = rz274.make_map();
                        let s293 = r7(rt, &p291, &s292);
                        wz272.join_map_into(s293);
                        rz274.ascend_byte();
                      }
                      rz274.ascend_byte();
                    }
                    rz274.ascend_byte();
                  }
                  rz274.ascend_byte();
                }
                rz274.ascend_byte();
              }
              rz274.ascend_byte();
            }
            rz274.ascend_byte();
          }
          rz274.ascend_byte();
        }
      }
      let g295 = { let mut z = s294.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g295 {
        let p296 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz272.descend_to(&p296);
        wz272.set_val(());
        wz272.ascend((&p296).len());
      }
    }
    let res297 = s271;
    rt.leave();
    res297
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s300 = zp::res(b0, &L1);
    let mut z310 = b1.read_zipper();
    let s328 = zp::raf(b0, &L1);
    let mut s298 = zp::Space::new();
    {
      let mut wz299 = s298.write_zipper();
      {
        let mut rz301 = s300.read_zipper();
        for h302 in (rz301.child_mask()).iter() {
          rt.tick();
          rz301.descend_to_byte(h302);
          let p311 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p312 = zp::cat_path(a1, &p311);
          let p313 = zp::cat_path(&p312, a1);
          z310.descend_to(&p313);
          let s314 = z310.make_map();
          z310.ascend((&p313).len());
          for h303 in (rz301.child_mask()).iter() {
            rt.tick();
            rz301.descend_to_byte(h303);
            for h304 in (rz301.child_mask()).iter() {
              rt.tick();
              rz301.descend_to_byte(h304);
              for h305 in (rz301.child_mask()).iter() {
                rt.tick();
                rz301.descend_to_byte(h305);
                for h306 in (rz301.child_mask()).iter() {
                  rt.tick();
                  rz301.descend_to_byte(h306);
                  for h307 in (rz301.child_mask()).iter() {
                    rt.tick();
                    rz301.descend_to_byte(h307);
                    for h308 in (rz301.child_mask()).iter() {
                      rt.tick();
                      rz301.descend_to_byte(h308);
                      for h309 in (rz301.child_mask()).iter() {
                        rt.tick();
                        rz301.descend_to_byte(h309);
                        let s315 = rz301.make_map();
                        rz301.descend_to(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s316 = rz301.make_map();
                        rz301.ascend(24);
                        rz301.descend_to(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s317 = rz301.make_map();
                        rz301.ascend(24);
                        let s318 = zp::cat(&s316, &s317);
                        rz301.descend_to(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s319 = rz301.make_map();
                        rz301.ascend(24);
                        let s320 = zp::cat(&s318, &s319);
                        rz301.descend_to(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
                        let s321 = rz301.make_map();
                        rz301.ascend(24);
                        let s322 = zp::cat(&s321, &s317);
                        let s323 = zp::cat(&s322, &s319);
                        let s324 = zp::cat(&s321, &s316);
                        let s325 = zp::cat(&s324, &s319);
                        let s326 = zp::cat(&s324, &s317);
                        let s327 = r14(rt, b"", &s314, &s315, &s320, &s323, &s325, &s326);
                        wz299.join_map_into(s327);
                        rz301.ascend_byte();
                      }
                      rz301.ascend_byte();
                    }
                    rz301.ascend_byte();
                  }
                  rz301.ascend_byte();
                }
                rz301.ascend_byte();
              }
              rz301.ascend_byte();
            }
            rz301.ascend_byte();
          }
          rz301.ascend_byte();
        }
      }
      {
        let mut rz329 = s328.read_zipper();
        for h330 in (rz329.child_mask()).iter() {
          rt.tick();
          rz329.descend_to_byte(h330);
          let hp338 = [h330];
          for h331 in (rz329.child_mask()).iter() {
            rt.tick();
            rz329.descend_to_byte(h331);
            let hp339 = [h331];
            for h332 in (rz329.child_mask()).iter() {
              rt.tick();
              rz329.descend_to_byte(h332);
              let hp340 = [h332];
              for h333 in (rz329.child_mask()).iter() {
                rt.tick();
                rz329.descend_to_byte(h333);
                let hp341 = [h333];
                for h334 in (rz329.child_mask()).iter() {
                  rt.tick();
                  rz329.descend_to_byte(h334);
                  let hp342 = [h334];
                  for h335 in (rz329.child_mask()).iter() {
                    rt.tick();
                    rz329.descend_to_byte(h335);
                    let hp343 = [h335];
                    for h336 in (rz329.child_mask()).iter() {
                      rt.tick();
                      rz329.descend_to_byte(h336);
                      let hp344 = [h336];
                      for h337 in (rz329.child_mask()).iter() {
                        rt.tick();
                        rz329.descend_to_byte(h337);
                        let hp345 = [h337];
                        let p346 = zp::cat_path(a0, &rz329.path()[0..8]);
                        let s347 = rz329.make_map();
                        let s348 = r8(rt, &p346, a1, &s347, b1);
                        wz299.join_map_into(s348);
                        rz329.ascend_byte();
                      }
                      rz329.ascend_byte();
                    }
                    rz329.ascend_byte();
                  }
                  rz329.ascend_byte();
                }
                rz329.ascend_byte();
              }
              rz329.ascend_byte();
            }
            rz329.ascend_byte();
          }
          rz329.ascend_byte();
        }
      }
    }
    let res349 = s298;
    rt.leave();
    res349
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s352 = zp::raf(b0, &L1);
    let p373 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
    let s374 = r15(rt, b"", &p373, b1);
    let s377 = zp::res(b0, &L1);
    let mut s375 = zp::Space::new();
    {
      let mut wz376 = s375.write_zipper();
      {
        let mut rz378 = s377.read_zipper();
        for h379 in (rz378.child_mask()).iter() {
          rt.tick();
          rz378.descend_to_byte(h379);
          for h380 in (rz378.child_mask()).iter() {
            rt.tick();
            rz378.descend_to_byte(h380);
            for h381 in (rz378.child_mask()).iter() {
              rt.tick();
              rz378.descend_to_byte(h381);
              for h382 in (rz378.child_mask()).iter() {
                rt.tick();
                rz378.descend_to_byte(h382);
                for h383 in (rz378.child_mask()).iter() {
                  rt.tick();
                  rz378.descend_to_byte(h383);
                  for h384 in (rz378.child_mask()).iter() {
                    rt.tick();
                    rz378.descend_to_byte(h384);
                    for h385 in (rz378.child_mask()).iter() {
                      rt.tick();
                      rz378.descend_to_byte(h385);
                      for h386 in (rz378.child_mask()).iter() {
                        rt.tick();
                        rz378.descend_to_byte(h386);
                        wz376.join_into(&rz378);
                        rz378.ascend_byte();
                      }
                      rz378.ascend_byte();
                    }
                    rz378.ascend_byte();
                  }
                  rz378.ascend_byte();
                }
                rz378.ascend_byte();
              }
              rz378.ascend_byte();
            }
            rz378.ascend_byte();
          }
          rz378.ascend_byte();
        }
      }
    }
    let mut s350 = zp::Space::new();
    {
      let mut wz351 = s350.write_zipper();
      {
        let mut rz353 = s352.read_zipper();
        for h354 in (rz353.child_mask()).iter() {
          rt.tick();
          rz353.descend_to_byte(h354);
          let hp362 = [h354];
          for h355 in (rz353.child_mask()).iter() {
            rt.tick();
            rz353.descend_to_byte(h355);
            let hp363 = [h355];
            for h356 in (rz353.child_mask()).iter() {
              rt.tick();
              rz353.descend_to_byte(h356);
              let hp364 = [h356];
              for h357 in (rz353.child_mask()).iter() {
                rt.tick();
                rz353.descend_to_byte(h357);
                let hp365 = [h357];
                for h358 in (rz353.child_mask()).iter() {
                  rt.tick();
                  rz353.descend_to_byte(h358);
                  let hp366 = [h358];
                  for h359 in (rz353.child_mask()).iter() {
                    rt.tick();
                    rz353.descend_to_byte(h359);
                    let hp367 = [h359];
                    for h360 in (rz353.child_mask()).iter() {
                      rt.tick();
                      rz353.descend_to_byte(h360);
                      let hp368 = [h360];
                      for h361 in (rz353.child_mask()).iter() {
                        rt.tick();
                        rz353.descend_to_byte(h361);
                        let hp369 = [h361];
                        let p370 = zp::cat_path(a0, &rz353.path()[0..8]);
                        let s371 = rz353.make_map();
                        let s372 = r9(rt, &p370, a1, &s371, b1);
                        wz351.join_map_into(s372);
                        rz353.ascend_byte();
                      }
                      rz353.ascend_byte();
                    }
                    rz353.ascend_byte();
                  }
                  rz353.ascend_byte();
                }
                rz353.ascend_byte();
              }
              rz353.ascend_byte();
            }
            rz353.ascend_byte();
          }
          rz353.ascend_byte();
        }
      }
      zp::cat_into(&mut wz351, &s374, &s375);
    }
    let res387 = s350;
    rt.leave();
    res387
}

fn r10(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s390 = zp::res(b0, &L1);
    let s406 = zp::raf(b0, &L1);
    let mut s388 = zp::Space::new();
    {
      let mut wz389 = s388.write_zipper();
      {
        let mut rz391 = s390.read_zipper();
        for h392 in (rz391.child_mask()).iter() {
          rt.tick();
          rz391.descend_to_byte(h392);
          let p400 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p404 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p400);
          let mut s402 = zp::Space::new();
          {
            let mut wz403 = s402.write_zipper();
            wz403.descend_to(&p404);
            wz403.set_val(());
            wz403.ascend((&p404).len());
            wz403.join_map_into(L8.clone());
          }
          for h393 in (rz391.child_mask()).iter() {
            rt.tick();
            rz391.descend_to_byte(h393);
            for h394 in (rz391.child_mask()).iter() {
              rt.tick();
              rz391.descend_to_byte(h394);
              for h395 in (rz391.child_mask()).iter() {
                rt.tick();
                rz391.descend_to_byte(h395);
                for h396 in (rz391.child_mask()).iter() {
                  rt.tick();
                  rz391.descend_to_byte(h396);
                  for h397 in (rz391.child_mask()).iter() {
                    rt.tick();
                    rz391.descend_to_byte(h397);
                    for h398 in (rz391.child_mask()).iter() {
                      rt.tick();
                      rz391.descend_to_byte(h398);
                      for h399 in (rz391.child_mask()).iter() {
                        rt.tick();
                        rz391.descend_to_byte(h399);
                        let s401 = rz391.make_map();
                        let s405 = r16(rt, b"", &p400, &s401, &s402);
                        wz389.join_map_into(s405);
                        rz391.ascend_byte();
                      }
                      rz391.ascend_byte();
                    }
                    rz391.ascend_byte();
                  }
                  rz391.ascend_byte();
                }
                rz391.ascend_byte();
              }
              rz391.ascend_byte();
            }
            rz391.ascend_byte();
          }
          rz391.ascend_byte();
        }
      }
      {
        let mut rz407 = s406.read_zipper();
        for h408 in (rz407.child_mask()).iter() {
          rt.tick();
          rz407.descend_to_byte(h408);
          let hp416 = [h408];
          for h409 in (rz407.child_mask()).iter() {
            rt.tick();
            rz407.descend_to_byte(h409);
            let hp417 = [h409];
            for h410 in (rz407.child_mask()).iter() {
              rt.tick();
              rz407.descend_to_byte(h410);
              let hp418 = [h410];
              for h411 in (rz407.child_mask()).iter() {
                rt.tick();
                rz407.descend_to_byte(h411);
                let hp419 = [h411];
                for h412 in (rz407.child_mask()).iter() {
                  rt.tick();
                  rz407.descend_to_byte(h412);
                  let hp420 = [h412];
                  for h413 in (rz407.child_mask()).iter() {
                    rt.tick();
                    rz407.descend_to_byte(h413);
                    let hp421 = [h413];
                    for h414 in (rz407.child_mask()).iter() {
                      rt.tick();
                      rz407.descend_to_byte(h414);
                      let hp422 = [h414];
                      for h415 in (rz407.child_mask()).iter() {
                        rt.tick();
                        rz407.descend_to_byte(h415);
                        let hp423 = [h415];
                        let p424 = zp::cat_path(a0, &rz407.path()[0..8]);
                        let s425 = rz407.make_map();
                        let s426 = r10(rt, &p424, &s425);
                        wz389.join_map_into(s426);
                        rz407.ascend_byte();
                      }
                      rz407.ascend_byte();
                    }
                    rz407.ascend_byte();
                  }
                  rz407.ascend_byte();
                }
                rz407.ascend_byte();
              }
              rz407.ascend_byte();
            }
            rz407.ascend_byte();
          }
          rz407.ascend_byte();
        }
      }
    }
    let res427 = s388;
    rt.leave();
    res427
}

fn r11(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s430 = zp::res(b0, &L1);
    let s446 = zp::raf(b0, &L1);
    let mut s428 = zp::Space::new();
    {
      let mut wz429 = s428.write_zipper();
      {
        let mut rz431 = s430.read_zipper();
        for h432 in (rz431.child_mask()).iter() {
          rt.tick();
          rz431.descend_to_byte(h432);
          let p440 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p444 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p440);
          let mut s442 = zp::Space::new();
          {
            let mut wz443 = s442.write_zipper();
            wz443.descend_to(&p444);
            wz443.set_val(());
            wz443.ascend((&p444).len());
            wz443.join_map_into(L9.clone());
          }
          for h433 in (rz431.child_mask()).iter() {
            rt.tick();
            rz431.descend_to_byte(h433);
            for h434 in (rz431.child_mask()).iter() {
              rt.tick();
              rz431.descend_to_byte(h434);
              for h435 in (rz431.child_mask()).iter() {
                rt.tick();
                rz431.descend_to_byte(h435);
                for h436 in (rz431.child_mask()).iter() {
                  rt.tick();
                  rz431.descend_to_byte(h436);
                  for h437 in (rz431.child_mask()).iter() {
                    rt.tick();
                    rz431.descend_to_byte(h437);
                    for h438 in (rz431.child_mask()).iter() {
                      rt.tick();
                      rz431.descend_to_byte(h438);
                      for h439 in (rz431.child_mask()).iter() {
                        rt.tick();
                        rz431.descend_to_byte(h439);
                        let s441 = rz431.make_map();
                        let s445 = r17(rt, b"", &p440, &s441, &s442);
                        wz429.join_map_into(s445);
                        rz431.ascend_byte();
                      }
                      rz431.ascend_byte();
                    }
                    rz431.ascend_byte();
                  }
                  rz431.ascend_byte();
                }
                rz431.ascend_byte();
              }
              rz431.ascend_byte();
            }
            rz431.ascend_byte();
          }
          rz431.ascend_byte();
        }
      }
      {
        let mut rz447 = s446.read_zipper();
        for h448 in (rz447.child_mask()).iter() {
          rt.tick();
          rz447.descend_to_byte(h448);
          let hp456 = [h448];
          for h449 in (rz447.child_mask()).iter() {
            rt.tick();
            rz447.descend_to_byte(h449);
            let hp457 = [h449];
            for h450 in (rz447.child_mask()).iter() {
              rt.tick();
              rz447.descend_to_byte(h450);
              let hp458 = [h450];
              for h451 in (rz447.child_mask()).iter() {
                rt.tick();
                rz447.descend_to_byte(h451);
                let hp459 = [h451];
                for h452 in (rz447.child_mask()).iter() {
                  rt.tick();
                  rz447.descend_to_byte(h452);
                  let hp460 = [h452];
                  for h453 in (rz447.child_mask()).iter() {
                    rt.tick();
                    rz447.descend_to_byte(h453);
                    let hp461 = [h453];
                    for h454 in (rz447.child_mask()).iter() {
                      rt.tick();
                      rz447.descend_to_byte(h454);
                      let hp462 = [h454];
                      for h455 in (rz447.child_mask()).iter() {
                        rt.tick();
                        rz447.descend_to_byte(h455);
                        let hp463 = [h455];
                        let p464 = zp::cat_path(a0, &rz447.path()[0..8]);
                        let s465 = rz447.make_map();
                        let s466 = r11(rt, &p464, &s465);
                        wz429.join_map_into(s466);
                        rz447.ascend_byte();
                      }
                      rz447.ascend_byte();
                    }
                    rz447.ascend_byte();
                  }
                  rz447.ascend_byte();
                }
                rz447.ascend_byte();
              }
              rz447.ascend_byte();
            }
            rz447.ascend_byte();
          }
          rz447.ascend_byte();
        }
      }
    }
    let res467 = s428;
    rt.leave();
    res467
}

fn r12(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s470 = zp::res(b0, &L1);
    let s486 = zp::raf(b0, &L1);
    let mut s468 = zp::Space::new();
    {
      let mut wz469 = s468.write_zipper();
      {
        let mut rz471 = s470.read_zipper();
        for h472 in (rz471.child_mask()).iter() {
          rt.tick();
          rz471.descend_to_byte(h472);
          let p480 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p484 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p480);
          let mut s482 = zp::Space::new();
          {
            let mut wz483 = s482.write_zipper();
            wz483.descend_to(&p484);
            wz483.set_val(());
            wz483.ascend((&p484).len());
            wz483.join_map_into(L10.clone());
          }
          for h473 in (rz471.child_mask()).iter() {
            rt.tick();
            rz471.descend_to_byte(h473);
            for h474 in (rz471.child_mask()).iter() {
              rt.tick();
              rz471.descend_to_byte(h474);
              for h475 in (rz471.child_mask()).iter() {
                rt.tick();
                rz471.descend_to_byte(h475);
                for h476 in (rz471.child_mask()).iter() {
                  rt.tick();
                  rz471.descend_to_byte(h476);
                  for h477 in (rz471.child_mask()).iter() {
                    rt.tick();
                    rz471.descend_to_byte(h477);
                    for h478 in (rz471.child_mask()).iter() {
                      rt.tick();
                      rz471.descend_to_byte(h478);
                      for h479 in (rz471.child_mask()).iter() {
                        rt.tick();
                        rz471.descend_to_byte(h479);
                        let s481 = rz471.make_map();
                        let s485 = r18(rt, b"", &p480, &s481, &s482);
                        wz469.join_map_into(s485);
                        rz471.ascend_byte();
                      }
                      rz471.ascend_byte();
                    }
                    rz471.ascend_byte();
                  }
                  rz471.ascend_byte();
                }
                rz471.ascend_byte();
              }
              rz471.ascend_byte();
            }
            rz471.ascend_byte();
          }
          rz471.ascend_byte();
        }
      }
      {
        let mut rz487 = s486.read_zipper();
        for h488 in (rz487.child_mask()).iter() {
          rt.tick();
          rz487.descend_to_byte(h488);
          let hp496 = [h488];
          for h489 in (rz487.child_mask()).iter() {
            rt.tick();
            rz487.descend_to_byte(h489);
            let hp497 = [h489];
            for h490 in (rz487.child_mask()).iter() {
              rt.tick();
              rz487.descend_to_byte(h490);
              let hp498 = [h490];
              for h491 in (rz487.child_mask()).iter() {
                rt.tick();
                rz487.descend_to_byte(h491);
                let hp499 = [h491];
                for h492 in (rz487.child_mask()).iter() {
                  rt.tick();
                  rz487.descend_to_byte(h492);
                  let hp500 = [h492];
                  for h493 in (rz487.child_mask()).iter() {
                    rt.tick();
                    rz487.descend_to_byte(h493);
                    let hp501 = [h493];
                    for h494 in (rz487.child_mask()).iter() {
                      rt.tick();
                      rz487.descend_to_byte(h494);
                      let hp502 = [h494];
                      for h495 in (rz487.child_mask()).iter() {
                        rt.tick();
                        rz487.descend_to_byte(h495);
                        let hp503 = [h495];
                        let p504 = zp::cat_path(a0, &rz487.path()[0..8]);
                        let s505 = rz487.make_map();
                        let s506 = r12(rt, &p504, &s505);
                        wz469.join_map_into(s506);
                        rz487.ascend_byte();
                      }
                      rz487.ascend_byte();
                    }
                    rz487.ascend_byte();
                  }
                  rz487.ascend_byte();
                }
                rz487.ascend_byte();
              }
              rz487.ascend_byte();
            }
            rz487.ascend_byte();
          }
          rz487.ascend_byte();
        }
      }
    }
    let res507 = s468;
    rt.leave();
    res507
}

fn r13(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s510 = zp::res(b0, &L1);
    let s526 = zp::raf(b0, &L1);
    let mut s508 = zp::Space::new();
    {
      let mut wz509 = s508.write_zipper();
      {
        let mut rz511 = s510.read_zipper();
        for h512 in (rz511.child_mask()).iter() {
          rt.tick();
          rz511.descend_to_byte(h512);
          let p520 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p524 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p520);
          let mut s522 = zp::Space::new();
          {
            let mut wz523 = s522.write_zipper();
            wz523.descend_to(&p524);
            wz523.set_val(());
            wz523.ascend((&p524).len());
            wz523.join_map_into(L11.clone());
          }
          for h513 in (rz511.child_mask()).iter() {
            rt.tick();
            rz511.descend_to_byte(h513);
            for h514 in (rz511.child_mask()).iter() {
              rt.tick();
              rz511.descend_to_byte(h514);
              for h515 in (rz511.child_mask()).iter() {
                rt.tick();
                rz511.descend_to_byte(h515);
                for h516 in (rz511.child_mask()).iter() {
                  rt.tick();
                  rz511.descend_to_byte(h516);
                  for h517 in (rz511.child_mask()).iter() {
                    rt.tick();
                    rz511.descend_to_byte(h517);
                    for h518 in (rz511.child_mask()).iter() {
                      rt.tick();
                      rz511.descend_to_byte(h518);
                      for h519 in (rz511.child_mask()).iter() {
                        rt.tick();
                        rz511.descend_to_byte(h519);
                        let s521 = rz511.make_map();
                        let s525 = r19(rt, b"", &p520, &s521, &s522);
                        wz509.join_map_into(s525);
                        rz511.ascend_byte();
                      }
                      rz511.ascend_byte();
                    }
                    rz511.ascend_byte();
                  }
                  rz511.ascend_byte();
                }
                rz511.ascend_byte();
              }
              rz511.ascend_byte();
            }
            rz511.ascend_byte();
          }
          rz511.ascend_byte();
        }
      }
      {
        let mut rz527 = s526.read_zipper();
        for h528 in (rz527.child_mask()).iter() {
          rt.tick();
          rz527.descend_to_byte(h528);
          let hp536 = [h528];
          for h529 in (rz527.child_mask()).iter() {
            rt.tick();
            rz527.descend_to_byte(h529);
            let hp537 = [h529];
            for h530 in (rz527.child_mask()).iter() {
              rt.tick();
              rz527.descend_to_byte(h530);
              let hp538 = [h530];
              for h531 in (rz527.child_mask()).iter() {
                rt.tick();
                rz527.descend_to_byte(h531);
                let hp539 = [h531];
                for h532 in (rz527.child_mask()).iter() {
                  rt.tick();
                  rz527.descend_to_byte(h532);
                  let hp540 = [h532];
                  for h533 in (rz527.child_mask()).iter() {
                    rt.tick();
                    rz527.descend_to_byte(h533);
                    let hp541 = [h533];
                    for h534 in (rz527.child_mask()).iter() {
                      rt.tick();
                      rz527.descend_to_byte(h534);
                      let hp542 = [h534];
                      for h535 in (rz527.child_mask()).iter() {
                        rt.tick();
                        rz527.descend_to_byte(h535);
                        let hp543 = [h535];
                        let p544 = zp::cat_path(a0, &rz527.path()[0..8]);
                        let s545 = rz527.make_map();
                        let s546 = r13(rt, &p544, &s545);
                        wz509.join_map_into(s546);
                        rz527.ascend_byte();
                      }
                      rz527.ascend_byte();
                    }
                    rz527.ascend_byte();
                  }
                  rz527.ascend_byte();
                }
                rz527.ascend_byte();
              }
              rz527.ascend_byte();
            }
            rz527.ascend_byte();
          }
          rz527.ascend_byte();
        }
      }
    }
    let res547 = s508;
    rt.leave();
    res547
}

fn r14(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let s550 = zp::raf(b0, &L1);
    let s571 = zp::res(b0, &L1);
    let mut s548 = zp::Space::new();
    {
      let mut wz549 = s548.write_zipper();
      {
        let mut rz551 = s550.read_zipper();
        for h552 in (rz551.child_mask()).iter() {
          rt.tick();
          rz551.descend_to_byte(h552);
          let hp560 = [h552];
          for h553 in (rz551.child_mask()).iter() {
            rt.tick();
            rz551.descend_to_byte(h553);
            let hp561 = [h553];
            for h554 in (rz551.child_mask()).iter() {
              rt.tick();
              rz551.descend_to_byte(h554);
              let hp562 = [h554];
              for h555 in (rz551.child_mask()).iter() {
                rt.tick();
                rz551.descend_to_byte(h555);
                let hp563 = [h555];
                for h556 in (rz551.child_mask()).iter() {
                  rt.tick();
                  rz551.descend_to_byte(h556);
                  let hp564 = [h556];
                  for h557 in (rz551.child_mask()).iter() {
                    rt.tick();
                    rz551.descend_to_byte(h557);
                    let hp565 = [h557];
                    for h558 in (rz551.child_mask()).iter() {
                      rt.tick();
                      rz551.descend_to_byte(h558);
                      let hp566 = [h558];
                      for h559 in (rz551.child_mask()).iter() {
                        rt.tick();
                        rz551.descend_to_byte(h559);
                        let hp567 = [h559];
                        let p568 = zp::cat_path(a0, &rz551.path()[0..8]);
                        let s569 = rz551.make_map();
                        let s570 = r14(rt, &p568, &s569, b1, b2, b3, b4, b5);
                        wz549.join_map_into(s570);
                        rz551.ascend_byte();
                      }
                      rz551.ascend_byte();
                    }
                    rz551.ascend_byte();
                  }
                  rz551.ascend_byte();
                }
                rz551.ascend_byte();
              }
              rz551.ascend_byte();
            }
            rz551.ascend_byte();
          }
          rz551.ascend_byte();
        }
      }
      let g572 = { let mut z = s571.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g572 {
        let p573 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let s574 = zp::single(&p573);
        let s575 = zp::inter(&s574, &L2);
        zp::cat_into(&mut wz549, &s575, b2);
        let s576 = zp::inter(&s574, &L3);
        zp::cat_into(&mut wz549, &s576, b3);
        let s577 = zp::inter(&s574, &L4);
        zp::cat_into(&mut wz549, &s577, b4);
        let s578 = zp::inter(&s574, &L5);
        zp::cat_into(&mut wz549, &s578, b5);
      }
    }
    let res579 = s548;
    rt.leave();
    res579
}

fn r15(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s582 = zp::res(b0, &L1);
    let s593 = zp::raf(b0, &L1);
    let mut s580 = zp::Space::new();
    {
      let mut wz581 = s580.write_zipper();
      {
        let mut rz583 = s582.read_zipper();
        for h584 in (rz583.child_mask()).iter() {
          rt.tick();
          rz583.descend_to_byte(h584);
          let p592 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h585 in (rz583.child_mask()).iter() {
            rt.tick();
            rz583.descend_to_byte(h585);
            for h586 in (rz583.child_mask()).iter() {
              rt.tick();
              rz583.descend_to_byte(h586);
              for h587 in (rz583.child_mask()).iter() {
                rt.tick();
                rz583.descend_to_byte(h587);
                for h588 in (rz583.child_mask()).iter() {
                  rt.tick();
                  rz583.descend_to_byte(h588);
                  for h589 in (rz583.child_mask()).iter() {
                    rt.tick();
                    rz583.descend_to_byte(h589);
                    for h590 in (rz583.child_mask()).iter() {
                      rt.tick();
                      rz583.descend_to_byte(h590);
                      for h591 in (rz583.child_mask()).iter() {
                        rt.tick();
                        rz583.descend_to_byte(h591);
                        wz581.descend_to(&p592);
                        rz583.descend_to(a1);
                        wz581.join_into(&rz583);
                        rz583.ascend((a1).len());
                        wz581.ascend((&p592).len());
                        rz583.ascend_byte();
                      }
                      rz583.ascend_byte();
                    }
                    rz583.ascend_byte();
                  }
                  rz583.ascend_byte();
                }
                rz583.ascend_byte();
              }
              rz583.ascend_byte();
            }
            rz583.ascend_byte();
          }
          rz583.ascend_byte();
        }
      }
      {
        let mut rz594 = s593.read_zipper();
        for h595 in (rz594.child_mask()).iter() {
          rt.tick();
          rz594.descend_to_byte(h595);
          let hp603 = [h595];
          for h596 in (rz594.child_mask()).iter() {
            rt.tick();
            rz594.descend_to_byte(h596);
            let hp604 = [h596];
            for h597 in (rz594.child_mask()).iter() {
              rt.tick();
              rz594.descend_to_byte(h597);
              let hp605 = [h597];
              for h598 in (rz594.child_mask()).iter() {
                rt.tick();
                rz594.descend_to_byte(h598);
                let hp606 = [h598];
                for h599 in (rz594.child_mask()).iter() {
                  rt.tick();
                  rz594.descend_to_byte(h599);
                  let hp607 = [h599];
                  for h600 in (rz594.child_mask()).iter() {
                    rt.tick();
                    rz594.descend_to_byte(h600);
                    let hp608 = [h600];
                    for h601 in (rz594.child_mask()).iter() {
                      rt.tick();
                      rz594.descend_to_byte(h601);
                      let hp609 = [h601];
                      for h602 in (rz594.child_mask()).iter() {
                        rt.tick();
                        rz594.descend_to_byte(h602);
                        let hp610 = [h602];
                        let p611 = zp::cat_path(a0, &rz594.path()[0..8]);
                        let s612 = rz594.make_map();
                        let s613 = r15(rt, &p611, a1, &s612);
                        wz581.join_map_into(s613);
                        rz594.ascend_byte();
                      }
                      rz594.ascend_byte();
                    }
                    rz594.ascend_byte();
                  }
                  rz594.ascend_byte();
                }
                rz594.ascend_byte();
              }
              rz594.ascend_byte();
            }
            rz594.ascend_byte();
          }
          rz594.ascend_byte();
        }
      }
    }
    let res614 = s580;
    rt.leave();
    res614
}

fn r16(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s617 = zp::res(b0, &L1);
    let s633 = zp::raf(b0, &L1);
    let mut s615 = zp::Space::new();
    {
      let mut wz616 = s615.write_zipper();
      {
        let mut rz618 = s617.read_zipper();
        for h619 in (rz618.child_mask()).iter() {
          rt.tick();
          rz618.descend_to_byte(h619);
          let p631 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p632 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p631);
          let mut s629 = zp::Space::new();
          {
            let mut wz630 = s629.write_zipper();
            wz630.descend_to(&p632);
            wz630.set_val(());
            wz630.ascend((&p632).len());
            wz630.join_map_into(b1.clone());
          }
          for h620 in (rz618.child_mask()).iter() {
            rt.tick();
            rz618.descend_to_byte(h620);
            for h621 in (rz618.child_mask()).iter() {
              rt.tick();
              rz618.descend_to_byte(h621);
              for h622 in (rz618.child_mask()).iter() {
                rt.tick();
                rz618.descend_to_byte(h622);
                for h623 in (rz618.child_mask()).iter() {
                  rt.tick();
                  rz618.descend_to_byte(h623);
                  for h624 in (rz618.child_mask()).iter() {
                    rt.tick();
                    rz618.descend_to_byte(h624);
                    for h625 in (rz618.child_mask()).iter() {
                      rt.tick();
                      rz618.descend_to_byte(h625);
                      for h626 in (rz618.child_mask()).iter() {
                        rt.tick();
                        rz618.descend_to_byte(h626);
                        let s627 = rz618.make_map();
                        let s628 = r20(rt, b"", &s627);
                        wz616.join_map_into(s628);
                        if !(rz618.child_mask()).is_empty_mask() {
                          wz616.join_map_into(s629.clone());
                        }
                        rz618.ascend_byte();
                      }
                      rz618.ascend_byte();
                    }
                    rz618.ascend_byte();
                  }
                  rz618.ascend_byte();
                }
                rz618.ascend_byte();
              }
              rz618.ascend_byte();
            }
            rz618.ascend_byte();
          }
          rz618.ascend_byte();
        }
      }
      {
        let mut rz634 = s633.read_zipper();
        for h635 in (rz634.child_mask()).iter() {
          rt.tick();
          rz634.descend_to_byte(h635);
          let hp643 = [h635];
          for h636 in (rz634.child_mask()).iter() {
            rt.tick();
            rz634.descend_to_byte(h636);
            let hp644 = [h636];
            for h637 in (rz634.child_mask()).iter() {
              rt.tick();
              rz634.descend_to_byte(h637);
              let hp645 = [h637];
              for h638 in (rz634.child_mask()).iter() {
                rt.tick();
                rz634.descend_to_byte(h638);
                let hp646 = [h638];
                for h639 in (rz634.child_mask()).iter() {
                  rt.tick();
                  rz634.descend_to_byte(h639);
                  let hp647 = [h639];
                  for h640 in (rz634.child_mask()).iter() {
                    rt.tick();
                    rz634.descend_to_byte(h640);
                    let hp648 = [h640];
                    for h641 in (rz634.child_mask()).iter() {
                      rt.tick();
                      rz634.descend_to_byte(h641);
                      let hp649 = [h641];
                      for h642 in (rz634.child_mask()).iter() {
                        rt.tick();
                        rz634.descend_to_byte(h642);
                        let hp650 = [h642];
                        let p651 = zp::cat_path(a0, &rz634.path()[0..8]);
                        let s652 = rz634.make_map();
                        let s653 = r16(rt, &p651, a1, &s652, b1);
                        wz616.join_map_into(s653);
                        rz634.ascend_byte();
                      }
                      rz634.ascend_byte();
                    }
                    rz634.ascend_byte();
                  }
                  rz634.ascend_byte();
                }
                rz634.ascend_byte();
              }
              rz634.ascend_byte();
            }
            rz634.ascend_byte();
          }
          rz634.ascend_byte();
        }
      }
    }
    let res654 = s615;
    rt.leave();
    res654
}

fn r17(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s657 = zp::res(b0, &L1);
    let s673 = zp::raf(b0, &L1);
    let mut s655 = zp::Space::new();
    {
      let mut wz656 = s655.write_zipper();
      {
        let mut rz658 = s657.read_zipper();
        for h659 in (rz658.child_mask()).iter() {
          rt.tick();
          rz658.descend_to_byte(h659);
          let p671 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p672 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p671);
          let mut s669 = zp::Space::new();
          {
            let mut wz670 = s669.write_zipper();
            wz670.descend_to(&p672);
            wz670.set_val(());
            wz670.ascend((&p672).len());
            wz670.join_map_into(b1.clone());
          }
          for h660 in (rz658.child_mask()).iter() {
            rt.tick();
            rz658.descend_to_byte(h660);
            for h661 in (rz658.child_mask()).iter() {
              rt.tick();
              rz658.descend_to_byte(h661);
              for h662 in (rz658.child_mask()).iter() {
                rt.tick();
                rz658.descend_to_byte(h662);
                for h663 in (rz658.child_mask()).iter() {
                  rt.tick();
                  rz658.descend_to_byte(h663);
                  for h664 in (rz658.child_mask()).iter() {
                    rt.tick();
                    rz658.descend_to_byte(h664);
                    for h665 in (rz658.child_mask()).iter() {
                      rt.tick();
                      rz658.descend_to_byte(h665);
                      for h666 in (rz658.child_mask()).iter() {
                        rt.tick();
                        rz658.descend_to_byte(h666);
                        let s667 = rz658.make_map();
                        let s668 = r21(rt, b"", &s667);
                        wz656.join_map_into(s668);
                        if !(rz658.child_mask()).is_empty_mask() {
                          wz656.join_map_into(s669.clone());
                        }
                        rz658.ascend_byte();
                      }
                      rz658.ascend_byte();
                    }
                    rz658.ascend_byte();
                  }
                  rz658.ascend_byte();
                }
                rz658.ascend_byte();
              }
              rz658.ascend_byte();
            }
            rz658.ascend_byte();
          }
          rz658.ascend_byte();
        }
      }
      {
        let mut rz674 = s673.read_zipper();
        for h675 in (rz674.child_mask()).iter() {
          rt.tick();
          rz674.descend_to_byte(h675);
          let hp683 = [h675];
          for h676 in (rz674.child_mask()).iter() {
            rt.tick();
            rz674.descend_to_byte(h676);
            let hp684 = [h676];
            for h677 in (rz674.child_mask()).iter() {
              rt.tick();
              rz674.descend_to_byte(h677);
              let hp685 = [h677];
              for h678 in (rz674.child_mask()).iter() {
                rt.tick();
                rz674.descend_to_byte(h678);
                let hp686 = [h678];
                for h679 in (rz674.child_mask()).iter() {
                  rt.tick();
                  rz674.descend_to_byte(h679);
                  let hp687 = [h679];
                  for h680 in (rz674.child_mask()).iter() {
                    rt.tick();
                    rz674.descend_to_byte(h680);
                    let hp688 = [h680];
                    for h681 in (rz674.child_mask()).iter() {
                      rt.tick();
                      rz674.descend_to_byte(h681);
                      let hp689 = [h681];
                      for h682 in (rz674.child_mask()).iter() {
                        rt.tick();
                        rz674.descend_to_byte(h682);
                        let hp690 = [h682];
                        let p691 = zp::cat_path(a0, &rz674.path()[0..8]);
                        let s692 = rz674.make_map();
                        let s693 = r17(rt, &p691, a1, &s692, b1);
                        wz656.join_map_into(s693);
                        rz674.ascend_byte();
                      }
                      rz674.ascend_byte();
                    }
                    rz674.ascend_byte();
                  }
                  rz674.ascend_byte();
                }
                rz674.ascend_byte();
              }
              rz674.ascend_byte();
            }
            rz674.ascend_byte();
          }
          rz674.ascend_byte();
        }
      }
    }
    let res694 = s655;
    rt.leave();
    res694
}

fn r18(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s697 = zp::res(b0, &L1);
    let s713 = zp::raf(b0, &L1);
    let mut s695 = zp::Space::new();
    {
      let mut wz696 = s695.write_zipper();
      {
        let mut rz698 = s697.read_zipper();
        for h699 in (rz698.child_mask()).iter() {
          rt.tick();
          rz698.descend_to_byte(h699);
          let p711 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p712 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p711);
          let mut s709 = zp::Space::new();
          {
            let mut wz710 = s709.write_zipper();
            wz710.descend_to(&p712);
            wz710.set_val(());
            wz710.ascend((&p712).len());
            wz710.join_map_into(b1.clone());
          }
          for h700 in (rz698.child_mask()).iter() {
            rt.tick();
            rz698.descend_to_byte(h700);
            for h701 in (rz698.child_mask()).iter() {
              rt.tick();
              rz698.descend_to_byte(h701);
              for h702 in (rz698.child_mask()).iter() {
                rt.tick();
                rz698.descend_to_byte(h702);
                for h703 in (rz698.child_mask()).iter() {
                  rt.tick();
                  rz698.descend_to_byte(h703);
                  for h704 in (rz698.child_mask()).iter() {
                    rt.tick();
                    rz698.descend_to_byte(h704);
                    for h705 in (rz698.child_mask()).iter() {
                      rt.tick();
                      rz698.descend_to_byte(h705);
                      for h706 in (rz698.child_mask()).iter() {
                        rt.tick();
                        rz698.descend_to_byte(h706);
                        let s707 = rz698.make_map();
                        let s708 = r22(rt, b"", &s707);
                        wz696.join_map_into(s708);
                        if !(rz698.child_mask()).is_empty_mask() {
                          wz696.join_map_into(s709.clone());
                        }
                        rz698.ascend_byte();
                      }
                      rz698.ascend_byte();
                    }
                    rz698.ascend_byte();
                  }
                  rz698.ascend_byte();
                }
                rz698.ascend_byte();
              }
              rz698.ascend_byte();
            }
            rz698.ascend_byte();
          }
          rz698.ascend_byte();
        }
      }
      {
        let mut rz714 = s713.read_zipper();
        for h715 in (rz714.child_mask()).iter() {
          rt.tick();
          rz714.descend_to_byte(h715);
          let hp723 = [h715];
          for h716 in (rz714.child_mask()).iter() {
            rt.tick();
            rz714.descend_to_byte(h716);
            let hp724 = [h716];
            for h717 in (rz714.child_mask()).iter() {
              rt.tick();
              rz714.descend_to_byte(h717);
              let hp725 = [h717];
              for h718 in (rz714.child_mask()).iter() {
                rt.tick();
                rz714.descend_to_byte(h718);
                let hp726 = [h718];
                for h719 in (rz714.child_mask()).iter() {
                  rt.tick();
                  rz714.descend_to_byte(h719);
                  let hp727 = [h719];
                  for h720 in (rz714.child_mask()).iter() {
                    rt.tick();
                    rz714.descend_to_byte(h720);
                    let hp728 = [h720];
                    for h721 in (rz714.child_mask()).iter() {
                      rt.tick();
                      rz714.descend_to_byte(h721);
                      let hp729 = [h721];
                      for h722 in (rz714.child_mask()).iter() {
                        rt.tick();
                        rz714.descend_to_byte(h722);
                        let hp730 = [h722];
                        let p731 = zp::cat_path(a0, &rz714.path()[0..8]);
                        let s732 = rz714.make_map();
                        let s733 = r18(rt, &p731, a1, &s732, b1);
                        wz696.join_map_into(s733);
                        rz714.ascend_byte();
                      }
                      rz714.ascend_byte();
                    }
                    rz714.ascend_byte();
                  }
                  rz714.ascend_byte();
                }
                rz714.ascend_byte();
              }
              rz714.ascend_byte();
            }
            rz714.ascend_byte();
          }
          rz714.ascend_byte();
        }
      }
    }
    let res734 = s695;
    rt.leave();
    res734
}

fn r19(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s737 = zp::res(b0, &L1);
    let s753 = zp::raf(b0, &L1);
    let mut s735 = zp::Space::new();
    {
      let mut wz736 = s735.write_zipper();
      {
        let mut rz738 = s737.read_zipper();
        for h739 in (rz738.child_mask()).iter() {
          rt.tick();
          rz738.descend_to_byte(h739);
          let p751 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let p752 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p751);
          let mut s749 = zp::Space::new();
          {
            let mut wz750 = s749.write_zipper();
            wz750.descend_to(&p752);
            wz750.set_val(());
            wz750.ascend((&p752).len());
            wz750.join_map_into(b1.clone());
          }
          for h740 in (rz738.child_mask()).iter() {
            rt.tick();
            rz738.descend_to_byte(h740);
            for h741 in (rz738.child_mask()).iter() {
              rt.tick();
              rz738.descend_to_byte(h741);
              for h742 in (rz738.child_mask()).iter() {
                rt.tick();
                rz738.descend_to_byte(h742);
                for h743 in (rz738.child_mask()).iter() {
                  rt.tick();
                  rz738.descend_to_byte(h743);
                  for h744 in (rz738.child_mask()).iter() {
                    rt.tick();
                    rz738.descend_to_byte(h744);
                    for h745 in (rz738.child_mask()).iter() {
                      rt.tick();
                      rz738.descend_to_byte(h745);
                      for h746 in (rz738.child_mask()).iter() {
                        rt.tick();
                        rz738.descend_to_byte(h746);
                        let s747 = rz738.make_map();
                        let s748 = r23(rt, b"", &s747);
                        wz736.join_map_into(s748);
                        if !(rz738.child_mask()).is_empty_mask() {
                          wz736.join_map_into(s749.clone());
                        }
                        rz738.ascend_byte();
                      }
                      rz738.ascend_byte();
                    }
                    rz738.ascend_byte();
                  }
                  rz738.ascend_byte();
                }
                rz738.ascend_byte();
              }
              rz738.ascend_byte();
            }
            rz738.ascend_byte();
          }
          rz738.ascend_byte();
        }
      }
      {
        let mut rz754 = s753.read_zipper();
        for h755 in (rz754.child_mask()).iter() {
          rt.tick();
          rz754.descend_to_byte(h755);
          let hp763 = [h755];
          for h756 in (rz754.child_mask()).iter() {
            rt.tick();
            rz754.descend_to_byte(h756);
            let hp764 = [h756];
            for h757 in (rz754.child_mask()).iter() {
              rt.tick();
              rz754.descend_to_byte(h757);
              let hp765 = [h757];
              for h758 in (rz754.child_mask()).iter() {
                rt.tick();
                rz754.descend_to_byte(h758);
                let hp766 = [h758];
                for h759 in (rz754.child_mask()).iter() {
                  rt.tick();
                  rz754.descend_to_byte(h759);
                  let hp767 = [h759];
                  for h760 in (rz754.child_mask()).iter() {
                    rt.tick();
                    rz754.descend_to_byte(h760);
                    let hp768 = [h760];
                    for h761 in (rz754.child_mask()).iter() {
                      rt.tick();
                      rz754.descend_to_byte(h761);
                      let hp769 = [h761];
                      for h762 in (rz754.child_mask()).iter() {
                        rt.tick();
                        rz754.descend_to_byte(h762);
                        let hp770 = [h762];
                        let p771 = zp::cat_path(a0, &rz754.path()[0..8]);
                        let s772 = rz754.make_map();
                        let s773 = r19(rt, &p771, a1, &s772, b1);
                        wz736.join_map_into(s773);
                        rz754.ascend_byte();
                      }
                      rz754.ascend_byte();
                    }
                    rz754.ascend_byte();
                  }
                  rz754.ascend_byte();
                }
                rz754.ascend_byte();
              }
              rz754.ascend_byte();
            }
            rz754.ascend_byte();
          }
          rz754.ascend_byte();
        }
      }
    }
    let res774 = s735;
    rt.leave();
    res774
}

fn r20(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s777 = zp::raf(b0, &L1);
    let s798 = zp::res(b0, &L1);
    let mut s775 = zp::Space::new();
    {
      let mut wz776 = s775.write_zipper();
      {
        let mut rz778 = s777.read_zipper();
        for h779 in (rz778.child_mask()).iter() {
          rt.tick();
          rz778.descend_to_byte(h779);
          let hp787 = [h779];
          for h780 in (rz778.child_mask()).iter() {
            rt.tick();
            rz778.descend_to_byte(h780);
            let hp788 = [h780];
            for h781 in (rz778.child_mask()).iter() {
              rt.tick();
              rz778.descend_to_byte(h781);
              let hp789 = [h781];
              for h782 in (rz778.child_mask()).iter() {
                rt.tick();
                rz778.descend_to_byte(h782);
                let hp790 = [h782];
                for h783 in (rz778.child_mask()).iter() {
                  rt.tick();
                  rz778.descend_to_byte(h783);
                  let hp791 = [h783];
                  for h784 in (rz778.child_mask()).iter() {
                    rt.tick();
                    rz778.descend_to_byte(h784);
                    let hp792 = [h784];
                    for h785 in (rz778.child_mask()).iter() {
                      rt.tick();
                      rz778.descend_to_byte(h785);
                      let hp793 = [h785];
                      for h786 in (rz778.child_mask()).iter() {
                        rt.tick();
                        rz778.descend_to_byte(h786);
                        let hp794 = [h786];
                        let p795 = zp::cat_path(a0, &rz778.path()[0..8]);
                        let s796 = rz778.make_map();
                        let s797 = r20(rt, &p795, &s796);
                        wz776.join_map_into(s797);
                        rz778.ascend_byte();
                      }
                      rz778.ascend_byte();
                    }
                    rz778.ascend_byte();
                  }
                  rz778.ascend_byte();
                }
                rz778.ascend_byte();
              }
              rz778.ascend_byte();
            }
            rz778.ascend_byte();
          }
          rz778.ascend_byte();
        }
      }
      let g799 = { let mut z = s798.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g799 {
        let p800 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p801 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p800);
        wz776.descend_to(&p801);
        wz776.set_val(());
        wz776.ascend((&p801).len());
      }
    }
    let res802 = s775;
    rt.leave();
    res802
}

fn r21(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s805 = zp::raf(b0, &L1);
    let s826 = zp::res(b0, &L1);
    let mut s803 = zp::Space::new();
    {
      let mut wz804 = s803.write_zipper();
      {
        let mut rz806 = s805.read_zipper();
        for h807 in (rz806.child_mask()).iter() {
          rt.tick();
          rz806.descend_to_byte(h807);
          let hp815 = [h807];
          for h808 in (rz806.child_mask()).iter() {
            rt.tick();
            rz806.descend_to_byte(h808);
            let hp816 = [h808];
            for h809 in (rz806.child_mask()).iter() {
              rt.tick();
              rz806.descend_to_byte(h809);
              let hp817 = [h809];
              for h810 in (rz806.child_mask()).iter() {
                rt.tick();
                rz806.descend_to_byte(h810);
                let hp818 = [h810];
                for h811 in (rz806.child_mask()).iter() {
                  rt.tick();
                  rz806.descend_to_byte(h811);
                  let hp819 = [h811];
                  for h812 in (rz806.child_mask()).iter() {
                    rt.tick();
                    rz806.descend_to_byte(h812);
                    let hp820 = [h812];
                    for h813 in (rz806.child_mask()).iter() {
                      rt.tick();
                      rz806.descend_to_byte(h813);
                      let hp821 = [h813];
                      for h814 in (rz806.child_mask()).iter() {
                        rt.tick();
                        rz806.descend_to_byte(h814);
                        let hp822 = [h814];
                        let p823 = zp::cat_path(a0, &rz806.path()[0..8]);
                        let s824 = rz806.make_map();
                        let s825 = r21(rt, &p823, &s824);
                        wz804.join_map_into(s825);
                        rz806.ascend_byte();
                      }
                      rz806.ascend_byte();
                    }
                    rz806.ascend_byte();
                  }
                  rz806.ascend_byte();
                }
                rz806.ascend_byte();
              }
              rz806.ascend_byte();
            }
            rz806.ascend_byte();
          }
          rz806.ascend_byte();
        }
      }
      let g827 = { let mut z = s826.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g827 {
        let p828 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p829 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p828);
        wz804.descend_to(&p829);
        wz804.set_val(());
        wz804.ascend((&p829).len());
      }
    }
    let res830 = s803;
    rt.leave();
    res830
}

fn r22(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s833 = zp::raf(b0, &L1);
    let s854 = zp::res(b0, &L1);
    let mut s831 = zp::Space::new();
    {
      let mut wz832 = s831.write_zipper();
      {
        let mut rz834 = s833.read_zipper();
        for h835 in (rz834.child_mask()).iter() {
          rt.tick();
          rz834.descend_to_byte(h835);
          let hp843 = [h835];
          for h836 in (rz834.child_mask()).iter() {
            rt.tick();
            rz834.descend_to_byte(h836);
            let hp844 = [h836];
            for h837 in (rz834.child_mask()).iter() {
              rt.tick();
              rz834.descend_to_byte(h837);
              let hp845 = [h837];
              for h838 in (rz834.child_mask()).iter() {
                rt.tick();
                rz834.descend_to_byte(h838);
                let hp846 = [h838];
                for h839 in (rz834.child_mask()).iter() {
                  rt.tick();
                  rz834.descend_to_byte(h839);
                  let hp847 = [h839];
                  for h840 in (rz834.child_mask()).iter() {
                    rt.tick();
                    rz834.descend_to_byte(h840);
                    let hp848 = [h840];
                    for h841 in (rz834.child_mask()).iter() {
                      rt.tick();
                      rz834.descend_to_byte(h841);
                      let hp849 = [h841];
                      for h842 in (rz834.child_mask()).iter() {
                        rt.tick();
                        rz834.descend_to_byte(h842);
                        let hp850 = [h842];
                        let p851 = zp::cat_path(a0, &rz834.path()[0..8]);
                        let s852 = rz834.make_map();
                        let s853 = r22(rt, &p851, &s852);
                        wz832.join_map_into(s853);
                        rz834.ascend_byte();
                      }
                      rz834.ascend_byte();
                    }
                    rz834.ascend_byte();
                  }
                  rz834.ascend_byte();
                }
                rz834.ascend_byte();
              }
              rz834.ascend_byte();
            }
            rz834.ascend_byte();
          }
          rz834.ascend_byte();
        }
      }
      let g855 = { let mut z = s854.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g855 {
        let p856 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p857 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00", &p856);
        wz832.descend_to(&p857);
        wz832.set_val(());
        wz832.ascend((&p857).len());
      }
    }
    let res858 = s831;
    rt.leave();
    res858
}

fn r23(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s861 = zp::raf(b0, &L1);
    let s882 = zp::res(b0, &L1);
    let mut s859 = zp::Space::new();
    {
      let mut wz860 = s859.write_zipper();
      {
        let mut rz862 = s861.read_zipper();
        for h863 in (rz862.child_mask()).iter() {
          rt.tick();
          rz862.descend_to_byte(h863);
          let hp871 = [h863];
          for h864 in (rz862.child_mask()).iter() {
            rt.tick();
            rz862.descend_to_byte(h864);
            let hp872 = [h864];
            for h865 in (rz862.child_mask()).iter() {
              rt.tick();
              rz862.descend_to_byte(h865);
              let hp873 = [h865];
              for h866 in (rz862.child_mask()).iter() {
                rt.tick();
                rz862.descend_to_byte(h866);
                let hp874 = [h866];
                for h867 in (rz862.child_mask()).iter() {
                  rt.tick();
                  rz862.descend_to_byte(h867);
                  let hp875 = [h867];
                  for h868 in (rz862.child_mask()).iter() {
                    rt.tick();
                    rz862.descend_to_byte(h868);
                    let hp876 = [h868];
                    for h869 in (rz862.child_mask()).iter() {
                      rt.tick();
                      rz862.descend_to_byte(h869);
                      let hp877 = [h869];
                      for h870 in (rz862.child_mask()).iter() {
                        rt.tick();
                        rz862.descend_to_byte(h870);
                        let hp878 = [h870];
                        let p879 = zp::cat_path(a0, &rz862.path()[0..8]);
                        let s880 = rz862.make_map();
                        let s881 = r23(rt, &p879, &s880);
                        wz860.join_map_into(s881);
                        rz862.ascend_byte();
                      }
                      rz862.ascend_byte();
                    }
                    rz862.ascend_byte();
                  }
                  rz862.ascend_byte();
                }
                rz862.ascend_byte();
              }
              rz862.ascend_byte();
            }
            rz862.ascend_byte();
          }
          rz862.ascend_byte();
        }
      }
      let g883 = { let mut z = s882.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g883 {
        let p884 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p885 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p884);
        wz860.descend_to(&p885);
        wz860.set_val(());
        wz860.ascend((&p885).len());
      }
    }
    let res886 = s859;
    rt.leave();
    res886
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = {
      let mut cur2 = L0.clone();
      let mut delta3 = cur2.clone();
      loop {
        rt.tick();
        let step4 = {
          let s5 = r0(rt, b"", &delta3);
          let mut s6 = delta3.clone();
          zp::grow(&mut s6, s5.clone());
          s6
        };
        delta3 = zp::sub(&step4, &cur2);
        if delta3.is_empty() {
          break;
        }
        zp::grow(&mut cur2, delta3.clone());
      }
      cur2
    };
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "8f2c79723ff8aa9da321", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
