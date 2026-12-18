// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 2740b046c84c11e9c1fa
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x01\x01\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x01\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x01\x01\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x01" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x01" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00\x01\x01" as &[u8]]));
static L15: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x01\x01" as &[u8]]));
static L16: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L17: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L18: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L19: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L20: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x00\x01\x01" as &[u8]]));
static L21: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s37 = zp::Space::new();
    {
      let mut wz38 = s37.write_zipper();
      for h39 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h39);
        for h40 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h40);
          for h41 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h41);
            for h42 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h42);
              let p43 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s44 = r2(rt, &p43, &mut *b0, &mut *b1);
              wz38.join_map_into(s44);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h45 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h45);
          for h46 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h46);
            let p47 = zp::cat_path(a0, b"\x00\x01\x01");
            let s48 = r2(rt, &p47, &mut *b0, &mut *b1);
            wz38.join_map_into(s48);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h49 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h49);
        for h50 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h50);
          for h51 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h51);
            for h52 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h52);
              let p53 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s54 = r2(rt, &p53, &mut *b0, &mut *b1);
              wz38.join_map_into(s54);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h55 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h55);
          let p56 = zp::cat_path(a0, b"\x01\x01");
          let s57 = r2(rt, &p56, &mut *b0, &mut *b1);
          wz38.join_map_into(s57);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res58 = s37;
    rt.leave();
    res58
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s59 = zp::Space::new();
    {
      let mut wz60 = s59.write_zipper();
      for h61 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h61);
        for h62 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h62);
          let p63 = zp::cat_path(a0, b"\x00\x00");
          let s64 = r3(rt, &p63, &mut *b0);
          wz60.join_map_into(s64);
          b0.ascend_byte();
        }
        for h65 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h65);
          for h66 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h66);
            for h67 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h67);
              for h68 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h68);
                for h69 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h69);
                  let p70 = zp::cat_path(a0, b"\x00\x01\x00\x00\x01\x01");
                  let s71 = r4(rt, &p70, &mut *b0);
                  wz60.join_map_into(s71);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h72 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h72);
              for h73 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h73);
                let p74 = zp::cat_path(a0, b"\x00\x01\x00\x01\x01");
                let s75 = r4(rt, &p74, &mut *b0);
                wz60.join_map_into(s75);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h76 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h76);
            let p77 = zp::cat_path(a0, b"\x00\x01\x01");
            let s78 = r4(rt, &p77, &mut *b0);
            wz60.join_map_into(s78);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h79 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h79);
        for h80 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h80);
          let p81 = zp::cat_path(a0, b"\x01\x00");
          let s82 = r3(rt, &p81, &mut *b0);
          wz60.join_map_into(s82);
          b0.ascend_byte();
        }
        for h83 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h83);
          let p84 = zp::cat_path(a0, b"\x01\x01");
          let s85 = r4(rt, &p84, &mut *b0);
          wz60.join_map_into(s85);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res86 = s59;
    rt.leave();
    res86
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let lz91 = std::cell::OnceCell::<zp::Space>::new();
    let mk92 = |rt: &mut zp::Rt| -> zp::Space {
      let s93 = zp::single(a0);
      let s94 = zp::inter(&s93, &L2);
      let s95 = r6(rt, &mut s94.read_zipper());
      s95
    };
    let lz97 = std::cell::OnceCell::<zp::Space>::new();
    let mk98 = |rt: &mut zp::Rt| -> zp::Space {
      let s99 = zp::single(a0);
      let s100 = zp::inter(&s99, &L3);
      let s101 = r6(rt, &mut s100.read_zipper());
      s101
    };
    let lz103 = std::cell::OnceCell::<zp::Space>::new();
    let mk104 = |rt: &mut zp::Rt| -> zp::Space {
      let s105 = zp::single(a0);
      let s106 = zp::inter(&s105, &L4);
      let s107 = r6(rt, &mut s106.read_zipper());
      s107
    };
    let lz109 = std::cell::OnceCell::<zp::Space>::new();
    let mk110 = |rt: &mut zp::Rt| -> zp::Space {
      let s111 = zp::single(a0);
      let s112 = zp::inter(&s111, &L5);
      let s113 = r6(rt, &mut s112.read_zipper());
      s113
    };
    b1.descend_to(a0);
    let s115 = b1.make_map();
    b1.ascend((a0).len());
    let s116 = zp::res(&s115, &L6);
    let mut z117 = s116.read_zipper();
    let s118 = zp::res(&s115, &L7);
    let mut z119 = s118.read_zipper();
    let mut s87 = zp::Space::new();
    {
      let mut wz88 = s87.write_zipper();
      for h89 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h89);
        for h90 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h90);
          if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
          let s96 = lz91.get().unwrap();
          if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
          let s102 = lz97.get().unwrap();
          if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
          let s108 = lz103.get().unwrap();
          if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
          let s114 = lz109.get().unwrap();
          let s120 = r5(rt, b"\x00\x00", a0, &mut *b0, s96, s102, s108, s114, &mut z117, &mut z119, &mut *b1);
          wz88.join_map_into(s120);
          b0.ascend_byte();
        }
        for h121 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h121);
          for h122 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h122);
            for h123 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h123);
              for h124 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h124);
                for h125 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h125);
                  if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
                  let s126 = lz91.get().unwrap();
                  if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
                  let s127 = lz97.get().unwrap();
                  if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
                  let s128 = lz103.get().unwrap();
                  if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
                  let s129 = lz109.get().unwrap();
                  let s130 = r7(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0, s126, s127, s128, s129, &mut z117, &mut z119, &mut *b1);
                  wz88.join_map_into(s130);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h131 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h131);
              for h132 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h132);
                if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
                let s133 = lz91.get().unwrap();
                if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
                let s134 = lz97.get().unwrap();
                if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
                let s135 = lz103.get().unwrap();
                if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
                let s136 = lz109.get().unwrap();
                let s137 = r7(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0, s133, s134, s135, s136, &mut z117, &mut z119, &mut *b1);
                wz88.join_map_into(s137);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h138 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h138);
            if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
            let s139 = lz91.get().unwrap();
            if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
            let s140 = lz97.get().unwrap();
            if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
            let s141 = lz103.get().unwrap();
            if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
            let s142 = lz109.get().unwrap();
            let s143 = r7(rt, b"\x00\x01\x01", a0, &mut *b0, s139, s140, s141, s142, &mut z117, &mut z119, &mut *b1);
            wz88.join_map_into(s143);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h144 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h144);
        for h145 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h145);
          if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
          let s146 = lz91.get().unwrap();
          if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
          let s147 = lz97.get().unwrap();
          if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
          let s148 = lz103.get().unwrap();
          if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
          let s149 = lz109.get().unwrap();
          let s150 = r5(rt, b"\x01\x00", a0, &mut *b0, s146, s147, s148, s149, &mut z117, &mut z119, &mut *b1);
          wz88.join_map_into(s150);
          b0.ascend_byte();
        }
        for h151 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h151);
          if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
          let s152 = lz91.get().unwrap();
          if lz97.get().is_none() { let _ = lz97.set(mk98(rt)); }
          let s153 = lz97.get().unwrap();
          if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
          let s154 = lz103.get().unwrap();
          if lz109.get().is_none() { let _ = lz109.set(mk110(rt)); }
          let s155 = lz109.get().unwrap();
          let s156 = r7(rt, b"\x01\x01", a0, &mut *b0, s152, s153, s154, s155, &mut z117, &mut z119, &mut *b1);
          wz88.join_map_into(s156);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res157 = s87;
    rt.leave();
    res157
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s158 = zp::Space::new();
    {
      let mut wz159 = s158.write_zipper();
      for h160 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h160);
        for h161 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h161);
          for h162 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h162);
            for h163 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h163);
              let p164 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s165 = r4(rt, &p164, &mut *b0);
              wz159.join_map_into(s165);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h166 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h166);
          for h167 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h167);
            let p168 = zp::cat_path(a0, b"\x00\x01\x01");
            let s169 = r4(rt, &p168, &mut *b0);
            wz159.join_map_into(s169);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h170 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h170);
        for h171 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h171);
          for h172 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h172);
            for h173 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h173);
              let p174 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s175 = r4(rt, &p174, &mut *b0);
              wz159.join_map_into(s175);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h176 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h176);
          let p177 = zp::cat_path(a0, b"\x01\x01");
          let s178 = r4(rt, &p177, &mut *b0);
          wz159.join_map_into(s178);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res179 = s158;
    rt.leave();
    res179
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s180 = zp::Space::new();
    {
      let mut wz181 = s180.write_zipper();
      for h182 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h182);
        for h183 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h183);
          let s184 = r8(rt, b"\x00\x00", a0, &mut *b0);
          wz181.join_map_into(s184);
          b0.ascend_byte();
        }
        for h185 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h185);
          for h186 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h186);
            for h187 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h187);
              for h188 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h188);
                for h189 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h189);
                  let s190 = r9(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0);
                  wz181.join_map_into(s190);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h191 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h191);
              for h192 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h192);
                let s193 = r9(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0);
                wz181.join_map_into(s193);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h194 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h194);
            let s195 = r9(rt, b"\x00\x01\x01", a0, &mut *b0);
            wz181.join_map_into(s195);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h196 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h196);
        for h197 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h197);
          let s198 = r8(rt, b"\x01\x00", a0, &mut *b0);
          wz181.join_map_into(s198);
          b0.ascend_byte();
        }
        for h199 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h199);
          let s200 = r9(rt, b"\x01\x01", a0, &mut *b0);
          wz181.join_map_into(s200);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res201 = s180;
    rt.leave();
    res201
}

fn r5(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s202 = zp::Space::new();
    {
      let mut wz203 = s202.write_zipper();
      for h204 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h204);
        for h205 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h205);
          for h206 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h206);
            for h207 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h207);
              let p208 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s209 = r7(rt, &p208, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz203.join_map_into(s209);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h210 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h210);
          for h211 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h211);
            let p212 = zp::cat_path(a0, b"\x00\x01\x01");
            let s213 = r7(rt, &p212, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
            wz203.join_map_into(s213);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h214 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h214);
        for h215 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h215);
          for h216 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h216);
            for h217 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h217);
              let p218 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s219 = r7(rt, &p218, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz203.join_map_into(s219);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h220 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h220);
          let p221 = zp::cat_path(a0, b"\x01\x01");
          let s222 = r7(rt, &p221, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz203.join_map_into(s222);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res223 = s202;
    rt.leave();
    res223
}

fn r6(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s224 = zp::Space::new();
    {
      let mut wz225 = s224.write_zipper();
      for h226 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h226);
        for h227 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h227);
          let s228 = r10(rt, &mut *b0);
          wz225.join_map_into(s228);
          b0.ascend_byte();
        }
        for h229 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h229);
          for h230 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h230);
            for h231 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h231);
              for h232 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h232);
                for h233 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h233);
                  wz225.join_into(&*b0);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h234 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h234);
              for h235 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h235);
                wz225.join_into(&*b0);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h236 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h236);
            wz225.join_into(&*b0);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h237 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h237);
        for h238 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h238);
          let s239 = r10(rt, &mut *b0);
          wz225.join_map_into(s239);
          b0.ascend_byte();
        }
        for h240 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h240);
          wz225.join_into(&*b0);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res241 = s224;
    rt.leave();
    res241
}

fn r7(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s242 = zp::Space::new();
    {
      let mut wz243 = s242.write_zipper();
      for h244 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h244);
        for h245 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h245);
          let s246 = r11(rt, b"\x00\x00", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz243.join_map_into(s246);
          b0.ascend_byte();
        }
        for h247 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h247);
          for h248 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h248);
            for h249 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h249);
              for h250 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h250);
                for h251 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h251);
                  let s252 = r12(rt, b"\x00\x01\x00\x00\x01\x01", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
                  wz243.join_map_into(s252);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h253 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h253);
              for h254 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h254);
                let s255 = r12(rt, b"\x00\x01\x00\x01\x01", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
                wz243.join_map_into(s255);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h256 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h256);
            let s257 = r12(rt, b"\x00\x01\x01", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
            wz243.join_map_into(s257);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h258 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h258);
        for h259 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h259);
          let s260 = r11(rt, b"\x01\x00", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz243.join_map_into(s260);
          b0.ascend_byte();
        }
        for h261 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h261);
          let s262 = r12(rt, b"\x01\x01", a0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz243.join_map_into(s262);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res263 = s242;
    rt.leave();
    res263
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s264 = zp::Space::new();
    {
      let mut wz265 = s264.write_zipper();
      for h266 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h266);
        for h267 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h267);
          for h268 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h268);
            for h269 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h269);
              let p270 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s271 = r9(rt, &p270, a1, &mut *b0);
              wz265.join_map_into(s271);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h272 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h272);
          for h273 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h273);
            let p274 = zp::cat_path(a0, b"\x00\x01\x01");
            let s275 = r9(rt, &p274, a1, &mut *b0);
            wz265.join_map_into(s275);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h276 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h276);
        for h277 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h277);
          for h278 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h278);
            for h279 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h279);
              let p280 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s281 = r9(rt, &p280, a1, &mut *b0);
              wz265.join_map_into(s281);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h282 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h282);
          let p283 = zp::cat_path(a0, b"\x01\x01");
          let s284 = r9(rt, &p283, a1, &mut *b0);
          wz265.join_map_into(s284);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res285 = s264;
    rt.leave();
    res285
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s288 = zp::Space::new();
    {
      let mut wz289 = s288.write_zipper();
      for h290 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h290);
        for h291 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h291);
          let s292 = r13(rt, b"\x00\x00", &mut *b0);
          wz289.join_map_into(s292);
          b0.ascend_byte();
        }
        for h293 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h293);
          for h294 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h294);
            let mut s295 = zp::Space::new();
            {
              let mut wz296 = s295.write_zipper();
              for h297 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h297);
                for h298 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h298);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz296.join_map_into(L9.clone());
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz289, &s295, &L10);
            let mut s299 = zp::Space::new();
            {
              let mut wz300 = s299.write_zipper();
              for h301 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h301);
                if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                  rt.tick();
                  wz300.join_map_into(L9.clone());
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz289, &s299, &L11);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz289.join_map_into(L2.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h302 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h302);
        for h303 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h303);
          let s304 = r13(rt, b"\x01\x00", &mut *b0);
          wz289.join_map_into(s304);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz289.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let s305 = zp::raf(&L8, &s288);
    let mut s286 = zp::Space::new();
    {
      let mut wz287 = s286.write_zipper();
      wz287.join_map_into(s305);
      wz287.join_into(&*b0);
    }
    let p306 = zp::cat_path(a1, a0);
    let s307 = zp::wrap(&s286, &p306);
    let res308 = s307;
    rt.leave();
    res308
}

fn r10(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s309 = zp::Space::new();
    {
      let mut wz310 = s309.write_zipper();
      for h311 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h311);
        for h312 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h312);
          for h313 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h313);
            for h314 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h314);
              wz310.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h315 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h315);
          for h316 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h316);
            wz310.join_into(&*b0);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h317 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h317);
        for h318 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h318);
          for h319 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h319);
            for h320 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h320);
              wz310.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h321 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h321);
          wz310.join_into(&*b0);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res322 = s309;
    rt.leave();
    res322
}

fn r11(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s323 = zp::Space::new();
    {
      let mut wz324 = s323.write_zipper();
      for h325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h325);
        for h326 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h326);
          for h327 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h327);
            for h328 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h328);
              let p329 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s330 = r12(rt, &p329, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz324.join_map_into(s330);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h331 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h331);
          for h332 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h332);
            let p333 = zp::cat_path(a0, b"\x00\x01\x01");
            let s334 = r12(rt, &p333, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
            wz324.join_map_into(s334);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h335 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h335);
        for h336 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h336);
          for h337 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h337);
            for h338 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h338);
              let p339 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s340 = r12(rt, &p339, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz324.join_map_into(s340);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h341 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h341);
          let p342 = zp::cat_path(a0, b"\x01\x01");
          let s343 = r12(rt, &p342, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz324.join_map_into(s343);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res344 = s323;
    rt.leave();
    res344
}

fn r12(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s345 = zp::Space::new();
    {
      let mut wz346 = s345.write_zipper();
      for h347 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h347);
        for h348 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h348);
          let s349 = r14(rt, b"\x00\x00", a1, a0, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz346.join_map_into(s349);
          b0.ascend_byte();
        }
        for h350 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h350);
          for h351 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h351);
            for h352 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h352);
              for h353 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h353);
                for h354 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h354);
                  let s355 = b0.make_map();
                  let s356 = r15(rt, b"\x00\x01\x00\x00\x01\x01", a1, a0, a2, &s355, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
                  wz346.join_map_into(s356);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h357 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h357);
              for h358 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h358);
                let s359 = b0.make_map();
                let s360 = r15(rt, b"\x00\x01\x00\x01\x01", a1, a0, a2, &s359, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
                wz346.join_map_into(s360);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h361 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h361);
            let s362 = b0.make_map();
            let s363 = r15(rt, b"\x00\x01\x01", a1, a0, a2, &s362, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
            wz346.join_map_into(s363);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h364 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h364);
        for h365 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h365);
          let s366 = r14(rt, b"\x01\x00", a1, a0, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz346.join_map_into(s366);
          b0.ascend_byte();
        }
        for h367 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h367);
          let s368 = b0.make_map();
          let s369 = r15(rt, b"\x01\x01", a1, a0, a2, &s368, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz346.join_map_into(s369);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res370 = s345;
    rt.leave();
    res370
}

fn r13(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s371 = zp::Space::new();
    {
      let mut wz372 = s371.write_zipper();
      for h373 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h373);
        let mut s374 = zp::Space::new();
        {
          let mut wz375 = s374.write_zipper();
          for h376 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h376);
            for h377 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h377);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz375.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p378 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s379 = zp::single(&p378);
        zp::cat_into(&mut wz372, &s374, &s379);
        let mut s380 = zp::Space::new();
        {
          let mut wz381 = s380.write_zipper();
          for h382 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h382);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz381.join_map_into(L9.clone());
            }
            b0.ascend_byte();
          }
        }
        let p383 = zp::cat_path(a0, b"\x00\x01\x01");
        let s384 = zp::single(&p383);
        zp::cat_into(&mut wz372, &s380, &s384);
        b0.ascend_byte();
      }
      for h385 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h385);
        let mut s386 = zp::Space::new();
        {
          let mut wz387 = s386.write_zipper();
          for h388 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h388);
            for h389 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h389);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz387.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p390 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s391 = zp::single(&p390);
        zp::cat_into(&mut wz372, &s386, &s391);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p392 = zp::cat_path(a0, b"\x01\x01");
          wz372.descend_to(&p392);
          wz372.set_val(());
          wz372.ascend((&p392).len());
        }
        b0.ascend_byte();
      }
    }
    let res393 = s371;
    rt.leave();
    res393
}

fn r14(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s394 = zp::Space::new();
    {
      let mut wz395 = s394.write_zipper();
      for h396 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h396);
        for h397 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h397);
          for h398 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h398);
            for h399 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h399);
              let p400 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s401 = b0.make_map();
              let s402 = r15(rt, &p400, a1, a2, a3, &s401, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz395.join_map_into(s402);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h403 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h403);
          for h404 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h404);
            let p405 = zp::cat_path(a0, b"\x00\x01\x01");
            let s406 = b0.make_map();
            let s407 = r15(rt, &p405, a1, a2, a3, &s406, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
            wz395.join_map_into(s407);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h408 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h408);
        for h409 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h409);
          for h410 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h410);
            for h411 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h411);
              let p412 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s413 = b0.make_map();
              let s414 = r15(rt, &p412, a1, a2, a3, &s413, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
              wz395.join_map_into(s414);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h415 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h415);
          let p416 = zp::cat_path(a0, b"\x01\x01");
          let s417 = b0.make_map();
          let s418 = r15(rt, &p416, a1, a2, a3, &s417, b1, b2, b3, b4, &mut *b5, &mut *b6, &mut *b7);
          wz395.join_map_into(s418);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res419 = s394;
    rt.leave();
    res419
}

fn r15(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let p426 = zp::cat_path(a1, a2);
    let p427 = zp::cat_path(&p426, a0);
    let s428 = zp::single(&p427);
    let mut s424 = zp::Space::new();
    {
      let mut wz425 = s424.write_zipper();
      {
        let mut rz429 = s428.read_zipper();
        for h430 in (rz429.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz429.descend_to_byte(h430);
          for h431 in (rz429.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz429.descend_to_byte(h431);
            let s432 = r16(rt, b"\x00\x00", &mut rz429);
            wz425.join_map_into(s432);
            rz429.ascend_byte();
          }
          for h433 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz429.descend_to_byte(h433);
            for h434 in (rz429.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz429.descend_to_byte(h434);
              for h435 in (rz429.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz429.descend_to_byte(h435);
                for h436 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz429.descend_to_byte(h436);
                  for h437 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz429.descend_to_byte(h437);
                    let s438 = r17(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz429);
                    wz425.join_map_into(s438);
                    rz429.ascend_byte();
                  }
                  rz429.ascend_byte();
                }
                rz429.ascend_byte();
              }
              for h439 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz429.descend_to_byte(h439);
                for h440 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz429.descend_to_byte(h440);
                  let s441 = r17(rt, b"\x00\x01\x00\x01\x01", &mut rz429);
                  wz425.join_map_into(s441);
                  rz429.ascend_byte();
                }
                rz429.ascend_byte();
              }
              rz429.ascend_byte();
            }
            for h442 in (rz429.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz429.descend_to_byte(h442);
              let s443 = r17(rt, b"\x00\x01\x01", &mut rz429);
              wz425.join_map_into(s443);
              rz429.ascend_byte();
            }
            rz429.ascend_byte();
          }
          rz429.ascend_byte();
        }
      }
      {
        let mut rz444 = s428.read_zipper();
        for h445 in (rz444.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz444.descend_to_byte(h445);
          for h446 in (rz444.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz444.descend_to_byte(h446);
            let s447 = r16(rt, b"\x01\x00", &mut rz444);
            wz425.join_map_into(s447);
            rz444.ascend_byte();
          }
          for h448 in (rz444.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz444.descend_to_byte(h448);
            let s449 = r17(rt, b"\x01\x01", &mut rz444);
            wz425.join_map_into(s449);
            rz444.ascend_byte();
          }
          rz444.ascend_byte();
        }
      }
    }
    let s450 = zp::cat(b1, &s424);
    let mut s451 = zp::Space::new();
    {
      let mut wz452 = s451.write_zipper();
      {
        let mut rz453 = s428.read_zipper();
        for h454 in (rz453.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz453.descend_to_byte(h454);
          for h455 in (rz453.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz453.descend_to_byte(h455);
            let s456 = r18(rt, b"\x00\x00", &mut rz453);
            wz452.join_map_into(s456);
            rz453.ascend_byte();
          }
          for h457 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz453.descend_to_byte(h457);
            for h458 in (rz453.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz453.descend_to_byte(h458);
              for h459 in (rz453.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz453.descend_to_byte(h459);
                for h460 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz453.descend_to_byte(h460);
                  for h461 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz453.descend_to_byte(h461);
                    let s462 = r19(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz453);
                    wz452.join_map_into(s462);
                    rz453.ascend_byte();
                  }
                  rz453.ascend_byte();
                }
                rz453.ascend_byte();
              }
              for h463 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz453.descend_to_byte(h463);
                for h464 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz453.descend_to_byte(h464);
                  let s465 = r19(rt, b"\x00\x01\x00\x01\x01", &mut rz453);
                  wz452.join_map_into(s465);
                  rz453.ascend_byte();
                }
                rz453.ascend_byte();
              }
              rz453.ascend_byte();
            }
            for h466 in (rz453.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz453.descend_to_byte(h466);
              let s467 = r19(rt, b"\x00\x01\x01", &mut rz453);
              wz452.join_map_into(s467);
              rz453.ascend_byte();
            }
            rz453.ascend_byte();
          }
          rz453.ascend_byte();
        }
      }
      {
        let mut rz468 = s428.read_zipper();
        for h469 in (rz468.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz468.descend_to_byte(h469);
          for h470 in (rz468.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz468.descend_to_byte(h470);
            let s471 = r18(rt, b"\x01\x00", &mut rz468);
            wz452.join_map_into(s471);
            rz468.ascend_byte();
          }
          for h472 in (rz468.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz468.descend_to_byte(h472);
            let s473 = r19(rt, b"\x01\x01", &mut rz468);
            wz452.join_map_into(s473);
            rz468.ascend_byte();
          }
          rz468.ascend_byte();
        }
      }
    }
    let s474 = zp::cat(b2, &s451);
    let mut s475 = zp::Space::new();
    {
      let mut wz476 = s475.write_zipper();
      {
        let mut rz477 = s428.read_zipper();
        for h478 in (rz477.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz477.descend_to_byte(h478);
          for h479 in (rz477.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz477.descend_to_byte(h479);
            let s480 = r20(rt, b"\x00\x00", &mut rz477);
            wz476.join_map_into(s480);
            rz477.ascend_byte();
          }
          for h481 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz477.descend_to_byte(h481);
            for h482 in (rz477.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz477.descend_to_byte(h482);
              for h483 in (rz477.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz477.descend_to_byte(h483);
                for h484 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz477.descend_to_byte(h484);
                  for h485 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz477.descend_to_byte(h485);
                    let s486 = r21(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz477);
                    wz476.join_map_into(s486);
                    rz477.ascend_byte();
                  }
                  rz477.ascend_byte();
                }
                rz477.ascend_byte();
              }
              for h487 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz477.descend_to_byte(h487);
                for h488 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz477.descend_to_byte(h488);
                  let s489 = r21(rt, b"\x00\x01\x00\x01\x01", &mut rz477);
                  wz476.join_map_into(s489);
                  rz477.ascend_byte();
                }
                rz477.ascend_byte();
              }
              rz477.ascend_byte();
            }
            for h490 in (rz477.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz477.descend_to_byte(h490);
              let s491 = r21(rt, b"\x00\x01\x01", &mut rz477);
              wz476.join_map_into(s491);
              rz477.ascend_byte();
            }
            rz477.ascend_byte();
          }
          rz477.ascend_byte();
        }
      }
      {
        let mut rz492 = s428.read_zipper();
        for h493 in (rz492.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz492.descend_to_byte(h493);
          for h494 in (rz492.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz492.descend_to_byte(h494);
            let s495 = r20(rt, b"\x01\x00", &mut rz492);
            wz476.join_map_into(s495);
            rz492.ascend_byte();
          }
          for h496 in (rz492.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz492.descend_to_byte(h496);
            let s497 = r21(rt, b"\x01\x01", &mut rz492);
            wz476.join_map_into(s497);
            rz492.ascend_byte();
          }
          rz492.ascend_byte();
        }
      }
    }
    let s498 = zp::cat(b3, &s475);
    let mut s499 = zp::Space::new();
    {
      let mut wz500 = s499.write_zipper();
      {
        let mut rz501 = s428.read_zipper();
        for h502 in (rz501.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz501.descend_to_byte(h502);
          for h503 in (rz501.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz501.descend_to_byte(h503);
            let s504 = r22(rt, b"\x00\x00", &mut rz501);
            wz500.join_map_into(s504);
            rz501.ascend_byte();
          }
          for h505 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz501.descend_to_byte(h505);
            for h506 in (rz501.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz501.descend_to_byte(h506);
              for h507 in (rz501.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz501.descend_to_byte(h507);
                for h508 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz501.descend_to_byte(h508);
                  for h509 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz501.descend_to_byte(h509);
                    let s510 = r23(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz501);
                    wz500.join_map_into(s510);
                    rz501.ascend_byte();
                  }
                  rz501.ascend_byte();
                }
                rz501.ascend_byte();
              }
              for h511 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz501.descend_to_byte(h511);
                for h512 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz501.descend_to_byte(h512);
                  let s513 = r23(rt, b"\x00\x01\x00\x01\x01", &mut rz501);
                  wz500.join_map_into(s513);
                  rz501.ascend_byte();
                }
                rz501.ascend_byte();
              }
              rz501.ascend_byte();
            }
            for h514 in (rz501.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz501.descend_to_byte(h514);
              let s515 = r23(rt, b"\x00\x01\x01", &mut rz501);
              wz500.join_map_into(s515);
              rz501.ascend_byte();
            }
            rz501.ascend_byte();
          }
          rz501.ascend_byte();
        }
      }
      {
        let mut rz516 = s428.read_zipper();
        for h517 in (rz516.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz516.descend_to_byte(h517);
          for h518 in (rz516.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz516.descend_to_byte(h518);
            let s519 = r22(rt, b"\x01\x00", &mut rz516);
            wz500.join_map_into(s519);
            rz516.ascend_byte();
          }
          for h520 in (rz516.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz516.descend_to_byte(h520);
            let s521 = r23(rt, b"\x01\x01", &mut rz516);
            wz500.join_map_into(s521);
            rz516.ascend_byte();
          }
          rz516.ascend_byte();
        }
      }
    }
    let s522 = zp::cat(b4, &s499);
    let mut s523 = s450.clone();
    zp::grow(&mut s523, s474.clone());
    zp::grow(&mut s523, s498.clone());
    zp::grow(&mut s523, s522.clone());
    let mut s422 = zp::Space::new();
    {
      let mut wz423 = s422.write_zipper();
      {
        let mut rz524 = s523.read_zipper();
        for h525 in (rz524.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz524.descend_to_byte(h525);
          for h526 in (rz524.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz524.descend_to_byte(h526);
            let s527 = r24(rt, b"\x00\x00", a3, &mut rz524, &mut *b5, &mut *b6);
            wz423.join_map_into(s527);
            rz524.ascend_byte();
          }
          for h528 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz524.descend_to_byte(h528);
            for h529 in (rz524.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz524.descend_to_byte(h529);
              for h530 in (rz524.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz524.descend_to_byte(h530);
                for h531 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz524.descend_to_byte(h531);
                  for h532 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz524.descend_to_byte(h532);
                    let s533 = rz524.make_map();
                    let s534 = r25(rt, b"\x00\x01\x00\x00\x01\x01", a3, &s533, &mut *b5, &mut *b6);
                    wz423.join_map_into(s534);
                    rz524.ascend_byte();
                  }
                  rz524.ascend_byte();
                }
                rz524.ascend_byte();
              }
              for h535 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz524.descend_to_byte(h535);
                for h536 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz524.descend_to_byte(h536);
                  let s537 = rz524.make_map();
                  let s538 = r25(rt, b"\x00\x01\x00\x01\x01", a3, &s537, &mut *b5, &mut *b6);
                  wz423.join_map_into(s538);
                  rz524.ascend_byte();
                }
                rz524.ascend_byte();
              }
              rz524.ascend_byte();
            }
            for h539 in (rz524.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz524.descend_to_byte(h539);
              let s540 = rz524.make_map();
              let s541 = r25(rt, b"\x00\x01\x01", a3, &s540, &mut *b5, &mut *b6);
              wz423.join_map_into(s541);
              rz524.ascend_byte();
            }
            rz524.ascend_byte();
          }
          rz524.ascend_byte();
        }
      }
      {
        let mut rz542 = s523.read_zipper();
        for h543 in (rz542.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz542.descend_to_byte(h543);
          for h544 in (rz542.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz542.descend_to_byte(h544);
            let s545 = r24(rt, b"\x01\x00", a3, &mut rz542, &mut *b5, &mut *b6);
            wz423.join_map_into(s545);
            rz542.ascend_byte();
          }
          for h546 in (rz542.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz542.descend_to_byte(h546);
            let s547 = rz542.make_map();
            let s548 = r25(rt, b"\x01\x01", a3, &s547, &mut *b5, &mut *b6);
            wz423.join_map_into(s548);
            rz542.ascend_byte();
          }
          rz542.ascend_byte();
        }
      }
    }
    let mut s420 = zp::Space::new();
    {
      let mut wz421 = s420.write_zipper();
      {
        let mut rz549 = s422.read_zipper();
        for h550 in (rz549.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz549.descend_to_byte(h550);
          for h551 in (rz549.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz549.descend_to_byte(h551);
            let s552 = r26(rt, b"\x00\x00", a3, &mut rz549, &mut *b7);
            wz421.join_map_into(s552);
            rz549.ascend_byte();
          }
          for h553 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz549.descend_to_byte(h553);
            for h554 in (rz549.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz549.descend_to_byte(h554);
              for h555 in (rz549.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz549.descend_to_byte(h555);
                for h556 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz549.descend_to_byte(h556);
                  for h557 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz549.descend_to_byte(h557);
                    let s558 = rz549.make_map();
                    let s559 = r27(rt, b"\x00\x01\x00\x00\x01\x01", a3, &s558, &mut *b7);
                    wz421.join_map_into(s559);
                    rz549.ascend_byte();
                  }
                  rz549.ascend_byte();
                }
                rz549.ascend_byte();
              }
              for h560 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz549.descend_to_byte(h560);
                for h561 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz549.descend_to_byte(h561);
                  let s562 = rz549.make_map();
                  let s563 = r27(rt, b"\x00\x01\x00\x01\x01", a3, &s562, &mut *b7);
                  wz421.join_map_into(s563);
                  rz549.ascend_byte();
                }
                rz549.ascend_byte();
              }
              rz549.ascend_byte();
            }
            for h564 in (rz549.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz549.descend_to_byte(h564);
              let s565 = rz549.make_map();
              let s566 = r27(rt, b"\x00\x01\x01", a3, &s565, &mut *b7);
              wz421.join_map_into(s566);
              rz549.ascend_byte();
            }
            rz549.ascend_byte();
          }
          rz549.ascend_byte();
        }
      }
      {
        let mut rz567 = s422.read_zipper();
        for h568 in (rz567.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz567.descend_to_byte(h568);
          for h569 in (rz567.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz567.descend_to_byte(h569);
            let s570 = r26(rt, b"\x01\x00", a3, &mut rz567, &mut *b7);
            wz421.join_map_into(s570);
            rz567.ascend_byte();
          }
          for h571 in (rz567.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz567.descend_to_byte(h571);
            let s572 = rz567.make_map();
            let s573 = r27(rt, b"\x01\x01", a3, &s572, &mut *b7);
            wz421.join_map_into(s573);
            rz567.ascend_byte();
          }
          rz567.ascend_byte();
        }
      }
    }
    let res574 = s420;
    rt.leave();
    res574
}

fn r16(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s575 = zp::Space::new();
    {
      let mut wz576 = s575.write_zipper();
      for h577 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h577);
        for h578 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h578);
          for h579 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h579);
            for h580 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h580);
              let p581 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s582 = r17(rt, &p581, &mut *b0);
              wz576.join_map_into(s582);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h583 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h583);
          for h584 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h584);
            let p585 = zp::cat_path(a0, b"\x00\x01\x01");
            let s586 = r17(rt, &p585, &mut *b0);
            wz576.join_map_into(s586);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h587 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h587);
        for h588 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h588);
          for h589 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h589);
            for h590 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h590);
              let p591 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s592 = r17(rt, &p591, &mut *b0);
              wz576.join_map_into(s592);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h593 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h593);
          let p594 = zp::cat_path(a0, b"\x01\x01");
          let s595 = r17(rt, &p594, &mut *b0);
          wz576.join_map_into(s595);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res596 = s575;
    rt.leave();
    res596
}

fn r17(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s597 = zp::Space::new();
    {
      let mut wz598 = s597.write_zipper();
      for h599 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h599);
        for h600 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h600);
          let s601 = r28(rt, b"\x00\x00", a0, &mut *b0);
          wz598.join_map_into(s601);
          b0.ascend_byte();
        }
        for h602 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h602);
          for h603 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h603);
            for h604 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h604);
              for h605 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h605);
                for h606 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h606);
                  let s607 = r29(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0);
                  wz598.join_map_into(s607);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h608 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h608);
              for h609 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h609);
                let s610 = r29(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0);
                wz598.join_map_into(s610);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h611 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h611);
            let s612 = r29(rt, b"\x00\x01\x01", a0, &mut *b0);
            wz598.join_map_into(s612);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h613 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h613);
        for h614 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h614);
          let s615 = r28(rt, b"\x01\x00", a0, &mut *b0);
          wz598.join_map_into(s615);
          b0.ascend_byte();
        }
        for h616 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h616);
          let s617 = r29(rt, b"\x01\x01", a0, &mut *b0);
          wz598.join_map_into(s617);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res618 = s597;
    rt.leave();
    res618
}

fn r18(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s619 = zp::Space::new();
    {
      let mut wz620 = s619.write_zipper();
      for h621 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h621);
        for h622 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h622);
          for h623 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h623);
            for h624 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h624);
              let p625 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s626 = r19(rt, &p625, &mut *b0);
              wz620.join_map_into(s626);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h627 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h627);
          for h628 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h628);
            let p629 = zp::cat_path(a0, b"\x00\x01\x01");
            let s630 = r19(rt, &p629, &mut *b0);
            wz620.join_map_into(s630);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h631 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h631);
        for h632 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h632);
          for h633 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h633);
            for h634 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h634);
              let p635 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s636 = r19(rt, &p635, &mut *b0);
              wz620.join_map_into(s636);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h637 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h637);
          let p638 = zp::cat_path(a0, b"\x01\x01");
          let s639 = r19(rt, &p638, &mut *b0);
          wz620.join_map_into(s639);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res640 = s619;
    rt.leave();
    res640
}

fn r19(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s641 = zp::Space::new();
    {
      let mut wz642 = s641.write_zipper();
      for h643 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h643);
        for h644 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h644);
          let s645 = r30(rt, b"\x00\x00", a0, &mut *b0);
          wz642.join_map_into(s645);
          b0.ascend_byte();
        }
        for h646 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h646);
          for h647 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h647);
            for h648 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h648);
              for h649 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h649);
                for h650 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h650);
                  let s651 = r31(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0);
                  wz642.join_map_into(s651);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h652 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h652);
              for h653 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h653);
                let s654 = r31(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0);
                wz642.join_map_into(s654);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h655 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h655);
            let s656 = r31(rt, b"\x00\x01\x01", a0, &mut *b0);
            wz642.join_map_into(s656);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h657 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h657);
        for h658 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h658);
          let s659 = r30(rt, b"\x01\x00", a0, &mut *b0);
          wz642.join_map_into(s659);
          b0.ascend_byte();
        }
        for h660 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h660);
          let s661 = r31(rt, b"\x01\x01", a0, &mut *b0);
          wz642.join_map_into(s661);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res662 = s641;
    rt.leave();
    res662
}

fn r20(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s663 = zp::Space::new();
    {
      let mut wz664 = s663.write_zipper();
      for h665 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h665);
        for h666 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h666);
          for h667 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h667);
            for h668 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h668);
              let p669 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s670 = r21(rt, &p669, &mut *b0);
              wz664.join_map_into(s670);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h671 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h671);
          for h672 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h672);
            let p673 = zp::cat_path(a0, b"\x00\x01\x01");
            let s674 = r21(rt, &p673, &mut *b0);
            wz664.join_map_into(s674);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h675 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h675);
        for h676 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h676);
          for h677 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h677);
            for h678 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h678);
              let p679 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s680 = r21(rt, &p679, &mut *b0);
              wz664.join_map_into(s680);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h681 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h681);
          let p682 = zp::cat_path(a0, b"\x01\x01");
          let s683 = r21(rt, &p682, &mut *b0);
          wz664.join_map_into(s683);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res684 = s663;
    rt.leave();
    res684
}

fn r21(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s685 = zp::Space::new();
    {
      let mut wz686 = s685.write_zipper();
      for h687 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h687);
        for h688 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h688);
          let s689 = r32(rt, b"\x00\x00", a0, &mut *b0);
          wz686.join_map_into(s689);
          b0.ascend_byte();
        }
        for h690 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h690);
          for h691 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h691);
            for h692 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h692);
              for h693 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h693);
                for h694 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h694);
                  let s695 = r33(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0);
                  wz686.join_map_into(s695);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h696 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h696);
              for h697 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h697);
                let s698 = r33(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0);
                wz686.join_map_into(s698);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h699 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h699);
            let s700 = r33(rt, b"\x00\x01\x01", a0, &mut *b0);
            wz686.join_map_into(s700);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h701 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h701);
        for h702 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h702);
          let s703 = r32(rt, b"\x01\x00", a0, &mut *b0);
          wz686.join_map_into(s703);
          b0.ascend_byte();
        }
        for h704 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h704);
          let s705 = r33(rt, b"\x01\x01", a0, &mut *b0);
          wz686.join_map_into(s705);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res706 = s685;
    rt.leave();
    res706
}

fn r22(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s707 = zp::Space::new();
    {
      let mut wz708 = s707.write_zipper();
      for h709 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h709);
        for h710 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h710);
          for h711 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h711);
            for h712 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h712);
              let p713 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s714 = r23(rt, &p713, &mut *b0);
              wz708.join_map_into(s714);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h715 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h715);
          for h716 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h716);
            let p717 = zp::cat_path(a0, b"\x00\x01\x01");
            let s718 = r23(rt, &p717, &mut *b0);
            wz708.join_map_into(s718);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h719 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h719);
        for h720 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h720);
          for h721 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h721);
            for h722 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h722);
              let p723 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s724 = r23(rt, &p723, &mut *b0);
              wz708.join_map_into(s724);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h725 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h725);
          let p726 = zp::cat_path(a0, b"\x01\x01");
          let s727 = r23(rt, &p726, &mut *b0);
          wz708.join_map_into(s727);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res728 = s707;
    rt.leave();
    res728
}

fn r23(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s729 = zp::Space::new();
    {
      let mut wz730 = s729.write_zipper();
      for h731 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h731);
        for h732 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h732);
          let s733 = r34(rt, b"\x00\x00", a0, &mut *b0);
          wz730.join_map_into(s733);
          b0.ascend_byte();
        }
        for h734 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h734);
          for h735 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h735);
            for h736 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h736);
              for h737 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h737);
                for h738 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h738);
                  let s739 = r35(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0);
                  wz730.join_map_into(s739);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h740 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h740);
              for h741 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h741);
                let s742 = r35(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0);
                wz730.join_map_into(s742);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h743 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h743);
            let s744 = r35(rt, b"\x00\x01\x01", a0, &mut *b0);
            wz730.join_map_into(s744);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h745 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h745);
        for h746 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h746);
          let s747 = r34(rt, b"\x01\x00", a0, &mut *b0);
          wz730.join_map_into(s747);
          b0.ascend_byte();
        }
        for h748 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h748);
          let s749 = r35(rt, b"\x01\x01", a0, &mut *b0);
          wz730.join_map_into(s749);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res750 = s729;
    rt.leave();
    res750
}

fn r24(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s751 = zp::Space::new();
    {
      let mut wz752 = s751.write_zipper();
      for h753 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h753);
        for h754 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h754);
          for h755 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h755);
            for h756 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h756);
              let p757 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s758 = b0.make_map();
              let s759 = r25(rt, &p757, a1, &s758, &mut *b1, &mut *b2);
              wz752.join_map_into(s759);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h760 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h760);
          for h761 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h761);
            let p762 = zp::cat_path(a0, b"\x00\x01\x01");
            let s763 = b0.make_map();
            let s764 = r25(rt, &p762, a1, &s763, &mut *b1, &mut *b2);
            wz752.join_map_into(s764);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h765 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h765);
        for h766 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h766);
          for h767 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h767);
            for h768 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h768);
              let p769 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s770 = b0.make_map();
              let s771 = r25(rt, &p769, a1, &s770, &mut *b1, &mut *b2);
              wz752.join_map_into(s771);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h772 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h772);
          let p773 = zp::cat_path(a0, b"\x01\x01");
          let s774 = b0.make_map();
          let s775 = r25(rt, &p773, a1, &s774, &mut *b1, &mut *b2);
          wz752.join_map_into(s775);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res776 = s751;
    rt.leave();
    res776
}

fn r25(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>, b2: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s777 = zp::Space::new();
    {
      let mut wz778 = s777.write_zipper();
      for h779 in (b1.child_mask()).iter() {
        rt.tick();
        b1.descend_to_byte(h779);
        for h780 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b1.descend_to_byte(h780);
          let s781 = r36(rt, b"\x00\x00", a0, &mut *b1);
          wz778.join_map_into(s781);
          b1.ascend_byte();
        }
        for h782 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b1.descend_to_byte(h782);
          for h783 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b1.descend_to_byte(h783);
            for h784 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b1.descend_to_byte(h784);
              for h785 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b1.descend_to_byte(h785);
                for h786 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b1.descend_to_byte(h786);
                  wz778.descend_to(b"\x00\x01\x00\x00\x01\x01");
                  b1.descend_to(a0);
                  wz778.join_into(&*b1);
                  b1.ascend((a0).len());
                  wz778.ascend(6);
                  b1.ascend_byte();
                }
                b1.ascend_byte();
              }
              b1.ascend_byte();
            }
            for h787 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b1.descend_to_byte(h787);
              for h788 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b1.descend_to_byte(h788);
                wz778.descend_to(b"\x00\x01\x00\x01\x01");
                b1.descend_to(a0);
                wz778.join_into(&*b1);
                b1.ascend((a0).len());
                wz778.ascend(5);
                b1.ascend_byte();
              }
              b1.ascend_byte();
            }
            b1.ascend_byte();
          }
          for h789 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b1.descend_to_byte(h789);
            wz778.descend_to(b"\x00\x01\x01");
            b1.descend_to(a0);
            wz778.join_into(&*b1);
            b1.ascend((a0).len());
            wz778.ascend(3);
            b1.ascend_byte();
          }
          b1.ascend_byte();
        }
        b1.ascend_byte();
      }
      for h790 in (b2.child_mask()).iter() {
        rt.tick();
        b2.descend_to_byte(h790);
        for h791 in (b2.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b2.descend_to_byte(h791);
          let s792 = r36(rt, b"\x01\x00", a0, &mut *b2);
          wz778.join_map_into(s792);
          b2.ascend_byte();
        }
        for h793 in (b2.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b2.descend_to_byte(h793);
          wz778.descend_to(b"\x01\x01");
          b2.descend_to(a0);
          wz778.join_into(&*b2);
          b2.ascend((a0).len());
          wz778.ascend(2);
          b2.ascend_byte();
        }
        b2.ascend_byte();
      }
    }
    let s794 = zp::cat(&s777, b0);
    let res795 = s794;
    rt.leave();
    res795
}

fn r26(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s796 = zp::Space::new();
    {
      let mut wz797 = s796.write_zipper();
      for h798 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h798);
        for h799 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h799);
          for h800 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h800);
            for h801 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h801);
              let p802 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s803 = b0.make_map();
              let s804 = r27(rt, &p802, a1, &s803, &mut *b1);
              wz797.join_map_into(s804);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h805 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h805);
          for h806 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h806);
            let p807 = zp::cat_path(a0, b"\x00\x01\x01");
            let s808 = b0.make_map();
            let s809 = r27(rt, &p807, a1, &s808, &mut *b1);
            wz797.join_map_into(s809);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h810 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h810);
        for h811 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h811);
          for h812 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h812);
            for h813 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h813);
              let p814 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s815 = b0.make_map();
              let s816 = r27(rt, &p814, a1, &s815, &mut *b1);
              wz797.join_map_into(s816);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h817 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h817);
          let p818 = zp::cat_path(a0, b"\x01\x01");
          let s819 = b0.make_map();
          let s820 = r27(rt, &p818, a1, &s819, &mut *b1);
          wz797.join_map_into(s820);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res821 = s796;
    rt.leave();
    res821
}

fn r27(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let p824 = zp::cat_path(a1, a0);
    let p825 = zp::cat_path(&p824, a1);
    let lz832 = std::cell::OnceCell::<zp::Space>::new();
    let mk833 = |rt: &mut zp::Rt| -> zp::Space {
      let s834 = zp::unwrap(b0, b"\x01\x00\x00\x01\x01");
      s834
    };
    let lz836 = std::cell::OnceCell::<zp::Space>::new();
    let mk837 = |rt: &mut zp::Rt| -> zp::Space {
      let s838 = zp::unwrap(b0, b"\x01\x00\x01\x01");
      s838
    };
    let mut z841 = b0.read_zipper();
    let mut s822 = zp::Space::new();
    {
      let mut wz823 = s822.write_zipper();
      b1.descend_to(&p825);
      for h826 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b1.descend_to_byte(h826);
        for h827 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b1.descend_to_byte(h827);
          let s828 = r37(rt, b"\x00\x00", &mut *b1, b0);
          wz823.join_map_into(s828);
          b1.ascend_byte();
        }
        for h829 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b1.descend_to_byte(h829);
          for h830 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b1.descend_to_byte(h830);
            let s831 = r38(rt, b"\x00\x01\x00", &mut *b1, b0);
            wz823.join_map_into(s831);
            b1.ascend_byte();
          }
          if !(b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            if lz832.get().is_none() { let _ = lz832.set(mk833(rt)); }
            let s835 = lz832.get().unwrap();
            if lz836.get().is_none() { let _ = lz836.set(mk837(rt)); }
            let s839 = lz836.get().unwrap();
            let s840 = zp::cat(s835, s839);
            z841.descend_to(b"\x01\x01");
            let s842 = z841.make_map();
            z841.ascend(2);
            let s843 = zp::cat(&s840, &s842);
            zp::cat_into(&mut wz823, &L2, &s843);
          }
          b1.ascend_byte();
        }
        b1.ascend_byte();
      }
      b1.ascend((&p825).len());
      b1.descend_to(&p825);
      for h844 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b1.descend_to_byte(h844);
        for h845 in (b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b1.descend_to_byte(h845);
          let s846 = r37(rt, b"\x01\x00", &mut *b1, b0);
          wz823.join_map_into(s846);
          b1.ascend_byte();
        }
        if !(b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          z841.descend_to(b"\x00\x01\x01");
          let s847 = z841.make_map();
          z841.ascend(3);
          if lz832.get().is_none() { let _ = lz832.set(mk833(rt)); }
          let s848 = lz832.get().unwrap();
          let s849 = zp::cat(&s847, s848);
          if lz836.get().is_none() { let _ = lz836.set(mk837(rt)); }
          let s850 = lz836.get().unwrap();
          let s851 = zp::cat(&s849, s850);
          zp::cat_into(&mut wz823, &L5, &s851);
        }
        b1.ascend_byte();
      }
      b1.ascend((&p825).len());
    }
    let res852 = s822;
    rt.leave();
    res852
}

fn r28(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s853 = zp::Space::new();
    {
      let mut wz854 = s853.write_zipper();
      for h855 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h855);
        for h856 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h856);
          for h857 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h857);
            for h858 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h858);
              let p859 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s860 = r29(rt, &p859, a1, &mut *b0);
              wz854.join_map_into(s860);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h861 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h861);
          for h862 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h862);
            let p863 = zp::cat_path(a0, b"\x00\x01\x01");
            let s864 = r29(rt, &p863, a1, &mut *b0);
            wz854.join_map_into(s864);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h865 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h865);
        for h866 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h866);
          for h867 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h867);
            for h868 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h868);
              let p869 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s870 = r29(rt, &p869, a1, &mut *b0);
              wz854.join_map_into(s870);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h871 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h871);
          let p872 = zp::cat_path(a0, b"\x01\x01");
          let s873 = r29(rt, &p872, a1, &mut *b0);
          wz854.join_map_into(s873);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res874 = s853;
    rt.leave();
    res874
}

fn r29(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s875 = zp::Space::new();
    {
      let mut wz876 = s875.write_zipper();
      for h877 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h877);
        for h878 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h878);
          let s879 = r39(rt, b"\x00\x00", &mut *b0);
          wz876.join_map_into(s879);
          b0.ascend_byte();
        }
        for h880 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h880);
          for h881 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h881);
            let mut s882 = zp::Space::new();
            {
              let mut wz883 = s882.write_zipper();
              for h884 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h884);
                for h885 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h885);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz883.join_map_into(L9.clone());
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz876, &s882, &L12);
            let mut s886 = zp::Space::new();
            {
              let mut wz887 = s886.write_zipper();
              for h888 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h888);
                if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                  rt.tick();
                  wz887.join_map_into(L9.clone());
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz876, &s886, &L13);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz876.join_map_into(L14.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h889 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h889);
        for h890 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h890);
          let s891 = r39(rt, b"\x01\x00", &mut *b0);
          wz876.join_map_into(s891);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz876.join_map_into(L15.clone());
        }
        b0.ascend_byte();
      }
      if !(b0.child_mask()).is_empty_mask() {
        let p892 = zp::cat_path(b"\x01\x00\x00\x01\x01", a1);
        wz876.descend_to(&p892);
        wz876.set_val(());
        wz876.ascend((&p892).len());
        let p893 = zp::cat_path(b"\x01\x00\x01\x01", a0);
        wz876.descend_to(&p893);
        wz876.set_val(());
        wz876.ascend((&p893).len());
        wz876.join_map_into(L16.clone());
      }
    }
    let res894 = s875;
    rt.leave();
    res894
}

fn r30(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s895 = zp::Space::new();
    {
      let mut wz896 = s895.write_zipper();
      for h897 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h897);
        for h898 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h898);
          for h899 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h899);
            for h900 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h900);
              let p901 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s902 = r31(rt, &p901, a1, &mut *b0);
              wz896.join_map_into(s902);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h903 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h903);
          for h904 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h904);
            let p905 = zp::cat_path(a0, b"\x00\x01\x01");
            let s906 = r31(rt, &p905, a1, &mut *b0);
            wz896.join_map_into(s906);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h907 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h907);
        for h908 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h908);
          for h909 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h909);
            for h910 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h910);
              let p911 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s912 = r31(rt, &p911, a1, &mut *b0);
              wz896.join_map_into(s912);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h913 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h913);
          let p914 = zp::cat_path(a0, b"\x01\x01");
          let s915 = r31(rt, &p914, a1, &mut *b0);
          wz896.join_map_into(s915);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res916 = s895;
    rt.leave();
    res916
}

fn r31(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s917 = zp::Space::new();
    {
      let mut wz918 = s917.write_zipper();
      for h919 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h919);
        for h920 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h920);
          let s921 = r40(rt, b"\x00\x00", &mut *b0);
          wz918.join_map_into(s921);
          b0.ascend_byte();
        }
        for h922 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h922);
          for h923 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h923);
            let mut s924 = zp::Space::new();
            {
              let mut wz925 = s924.write_zipper();
              for h926 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h926);
                for h927 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h927);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz925.join_map_into(L9.clone());
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz918, &s924, &L12);
            let mut s928 = zp::Space::new();
            {
              let mut wz929 = s928.write_zipper();
              for h930 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h930);
                if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                  rt.tick();
                  wz929.join_map_into(L9.clone());
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz918, &s928, &L13);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz918.join_map_into(L14.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h931 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h931);
        for h932 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h932);
          let s933 = r40(rt, b"\x01\x00", &mut *b0);
          wz918.join_map_into(s933);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz918.join_map_into(L15.clone());
        }
        b0.ascend_byte();
      }
      if !(b0.child_mask()).is_empty_mask() {
        let p934 = zp::cat_path(b"\x00\x01\x01", a1);
        wz918.descend_to(&p934);
        wz918.set_val(());
        wz918.ascend((&p934).len());
        let p935 = zp::cat_path(b"\x01\x00\x01\x01", a0);
        wz918.descend_to(&p935);
        wz918.set_val(());
        wz918.ascend((&p935).len());
        wz918.join_map_into(L17.clone());
      }
    }
    let res936 = s917;
    rt.leave();
    res936
}

fn r32(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s937 = zp::Space::new();
    {
      let mut wz938 = s937.write_zipper();
      for h939 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h939);
        for h940 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h940);
          for h941 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h941);
            for h942 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h942);
              let p943 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s944 = r33(rt, &p943, a1, &mut *b0);
              wz938.join_map_into(s944);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h945 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h945);
          for h946 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h946);
            let p947 = zp::cat_path(a0, b"\x00\x01\x01");
            let s948 = r33(rt, &p947, a1, &mut *b0);
            wz938.join_map_into(s948);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h949 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h949);
        for h950 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h950);
          for h951 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h951);
            for h952 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h952);
              let p953 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s954 = r33(rt, &p953, a1, &mut *b0);
              wz938.join_map_into(s954);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h955 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h955);
          let p956 = zp::cat_path(a0, b"\x01\x01");
          let s957 = r33(rt, &p956, a1, &mut *b0);
          wz938.join_map_into(s957);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res958 = s937;
    rt.leave();
    res958
}

fn r33(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s959 = zp::Space::new();
    {
      let mut wz960 = s959.write_zipper();
      for h961 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h961);
        for h962 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h962);
          let s963 = r41(rt, b"\x00\x00", &mut *b0);
          wz960.join_map_into(s963);
          b0.ascend_byte();
        }
        for h964 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h964);
          for h965 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h965);
            let mut s966 = zp::Space::new();
            {
              let mut wz967 = s966.write_zipper();
              for h968 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h968);
                for h969 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h969);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz967.join_map_into(L9.clone());
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz960, &s966, &L12);
            let mut s970 = zp::Space::new();
            {
              let mut wz971 = s970.write_zipper();
              for h972 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h972);
                if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                  rt.tick();
                  wz971.join_map_into(L9.clone());
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz960, &s970, &L13);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz960.join_map_into(L14.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h973 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h973);
        for h974 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h974);
          let s975 = r41(rt, b"\x01\x00", &mut *b0);
          wz960.join_map_into(s975);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz960.join_map_into(L15.clone());
        }
        b0.ascend_byte();
      }
      if !(b0.child_mask()).is_empty_mask() {
        let p976 = zp::cat_path(b"\x00\x01\x01", a1);
        wz960.descend_to(&p976);
        wz960.set_val(());
        wz960.ascend((&p976).len());
        let p977 = zp::cat_path(b"\x01\x00\x00\x01\x01", a0);
        wz960.descend_to(&p977);
        wz960.set_val(());
        wz960.ascend((&p977).len());
        wz960.join_map_into(L18.clone());
      }
    }
    let res978 = s959;
    rt.leave();
    res978
}

fn r34(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s979 = zp::Space::new();
    {
      let mut wz980 = s979.write_zipper();
      for h981 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h981);
        for h982 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h982);
          for h983 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h983);
            for h984 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h984);
              let p985 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s986 = r35(rt, &p985, a1, &mut *b0);
              wz980.join_map_into(s986);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h987 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h987);
          for h988 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h988);
            let p989 = zp::cat_path(a0, b"\x00\x01\x01");
            let s990 = r35(rt, &p989, a1, &mut *b0);
            wz980.join_map_into(s990);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h991 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h991);
        for h992 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h992);
          for h993 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h993);
            for h994 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h994);
              let p995 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s996 = r35(rt, &p995, a1, &mut *b0);
              wz980.join_map_into(s996);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h997 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h997);
          let p998 = zp::cat_path(a0, b"\x01\x01");
          let s999 = r35(rt, &p998, a1, &mut *b0);
          wz980.join_map_into(s999);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res1000 = s979;
    rt.leave();
    res1000
}

fn r35(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1001 = zp::Space::new();
    {
      let mut wz1002 = s1001.write_zipper();
      for h1003 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1003);
        for h1004 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1004);
          let s1005 = r42(rt, b"\x00\x00", &mut *b0);
          wz1002.join_map_into(s1005);
          b0.ascend_byte();
        }
        for h1006 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1006);
          for h1007 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1007);
            let mut s1008 = zp::Space::new();
            {
              let mut wz1009 = s1008.write_zipper();
              for h1010 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h1010);
                for h1011 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h1011);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz1009.join_map_into(L9.clone());
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz1002, &s1008, &L19);
            let mut s1012 = zp::Space::new();
            {
              let mut wz1013 = s1012.write_zipper();
              for h1014 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h1014);
                if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                  rt.tick();
                  wz1013.join_map_into(L9.clone());
                }
                b0.ascend_byte();
              }
            }
            zp::cat_into(&mut wz1002, &s1012, &L18);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz1002.join_map_into(L20.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h1015 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1015);
        for h1016 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1016);
          let s1017 = r42(rt, b"\x01\x00", &mut *b0);
          wz1002.join_map_into(s1017);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz1002.join_map_into(L21.clone());
        }
        b0.ascend_byte();
      }
      if !(b0.child_mask()).is_empty_mask() {
        let p1018 = zp::cat_path(b"\x00\x01\x01", a1);
        wz1002.descend_to(&p1018);
        wz1002.set_val(());
        wz1002.ascend((&p1018).len());
        let p1019 = zp::cat_path(b"\x01\x00\x00\x01\x01", a0);
        wz1002.descend_to(&p1019);
        wz1002.set_val(());
        wz1002.ascend((&p1019).len());
        wz1002.join_map_into(L13.clone());
      }
    }
    let res1020 = s1001;
    rt.leave();
    res1020
}

fn r36(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1021 = zp::Space::new();
    {
      let mut wz1022 = s1021.write_zipper();
      for h1023 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1023);
        for h1024 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1024);
          for h1025 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1025);
            for h1026 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1026);
              let p1027 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              wz1022.descend_to(&p1027);
              b0.descend_to(a1);
              wz1022.join_into(&*b0);
              b0.ascend((a1).len());
              wz1022.ascend((&p1027).len());
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h1028 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1028);
          for h1029 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1029);
            let p1030 = zp::cat_path(a0, b"\x00\x01\x01");
            wz1022.descend_to(&p1030);
            b0.descend_to(a1);
            wz1022.join_into(&*b0);
            b0.ascend((a1).len());
            wz1022.ascend((&p1030).len());
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h1031 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1031);
        for h1032 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1032);
          for h1033 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1033);
            for h1034 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1034);
              let p1035 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              wz1022.descend_to(&p1035);
              b0.descend_to(a1);
              wz1022.join_into(&*b0);
              b0.ascend((a1).len());
              wz1022.ascend((&p1035).len());
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h1036 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1036);
          let p1037 = zp::cat_path(a0, b"\x01\x01");
          wz1022.descend_to(&p1037);
          b0.descend_to(a1);
          wz1022.join_into(&*b0);
          b0.ascend((a1).len());
          wz1022.ascend((&p1037).len());
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res1038 = s1021;
    rt.leave();
    res1038
}

fn r37(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z1051 = b1.read_zipper();
    let mut s1039 = zp::Space::new();
    {
      let mut wz1040 = s1039.write_zipper();
      for h1041 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1041);
        let p1042 = zp::cat_path(a0, b"\x00");
        let s1043 = r38(rt, &p1042, &mut *b0, b1);
        wz1040.join_map_into(s1043);
        b0.ascend_byte();
      }
      for h1044 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1044);
        for h1045 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h1045);
          let p1046 = zp::cat_path(a0, b"\x01\x00");
          let s1047 = r43(rt, &p1046, &mut *b0, b1);
          wz1040.join_map_into(s1047);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p1048 = zp::cat_path(a0, b"\x01\x01");
          let s1049 = zp::single(&p1048);
          let s1050 = zp::inter(&s1049, &L2);
          z1051.descend_to(b"\x01\x00\x00\x01\x01");
          let s1052 = z1051.make_map();
          z1051.ascend(5);
          z1051.descend_to(b"\x01\x00\x01\x01");
          let s1053 = z1051.make_map();
          z1051.ascend(4);
          let s1054 = zp::cat(&s1052, &s1053);
          z1051.descend_to(b"\x01\x01");
          let s1055 = z1051.make_map();
          z1051.ascend(2);
          let s1056 = zp::cat(&s1054, &s1055);
          zp::cat_into(&mut wz1040, &s1050, &s1056);
          let s1057 = zp::inter(&s1049, &L3);
          z1051.descend_to(b"\x00\x01\x01");
          let s1058 = z1051.make_map();
          z1051.ascend(3);
          let s1059 = zp::cat(&s1058, &s1053);
          let s1060 = zp::cat(&s1059, &s1055);
          zp::cat_into(&mut wz1040, &s1057, &s1060);
          let s1061 = zp::inter(&s1049, &L4);
          let s1062 = zp::cat(&s1058, &s1052);
          let s1063 = zp::cat(&s1062, &s1055);
          zp::cat_into(&mut wz1040, &s1061, &s1063);
          let s1064 = zp::inter(&s1049, &L5);
          let s1065 = zp::cat(&s1062, &s1053);
          zp::cat_into(&mut wz1040, &s1064, &s1065);
        }
        b0.ascend_byte();
      }
    }
    let res1066 = s1039;
    rt.leave();
    res1066
}

fn r38(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s1072 = zp::Space::new();
    {
      let mut wz1073 = s1072.write_zipper();
      for h1074 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1074);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz1073.join_map_into(L9.clone());
        }
        b0.ascend_byte();
      }
    }
    let p1075 = zp::cat_path(a0, b"\x01\x01");
    let s1076 = zp::single(&p1075);
    let s1077 = zp::inter(&s1076, &L2);
    let s1078 = zp::unwrap(b1, b"\x01\x00\x00\x01\x01");
    let s1079 = zp::unwrap(b1, b"\x01\x00\x01\x01");
    let s1080 = zp::cat(&s1078, &s1079);
    let s1081 = zp::unwrap(b1, b"\x01\x01");
    let s1082 = zp::cat(&s1080, &s1081);
    let s1083 = zp::cat(&s1077, &s1082);
    let s1084 = zp::inter(&s1076, &L3);
    let s1085 = zp::unwrap(b1, b"\x00\x01\x01");
    let s1086 = zp::cat(&s1085, &s1079);
    let s1087 = zp::cat(&s1086, &s1081);
    let s1088 = zp::cat(&s1084, &s1087);
    let s1089 = zp::inter(&s1076, &L4);
    let s1090 = zp::cat(&s1085, &s1078);
    let s1091 = zp::cat(&s1090, &s1081);
    let s1092 = zp::cat(&s1089, &s1091);
    let s1093 = zp::inter(&s1076, &L5);
    let s1094 = zp::cat(&s1090, &s1079);
    let s1095 = zp::cat(&s1093, &s1094);
    let mut s1096 = s1083.clone();
    zp::grow(&mut s1096, s1088.clone());
    zp::grow(&mut s1096, s1092.clone());
    zp::grow(&mut s1096, s1095.clone());
    let mut s1067 = zp::Space::new();
    {
      let mut wz1068 = s1067.write_zipper();
      for h1069 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1069);
        let p1070 = zp::cat_path(a0, b"\x00");
        let s1071 = r43(rt, &p1070, &mut *b0, b1);
        wz1068.join_map_into(s1071);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz1068, &s1072, &s1096);
    }
    let res1097 = s1067;
    rt.leave();
    res1097
}

fn r39(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1098 = zp::Space::new();
    {
      let mut wz1099 = s1098.write_zipper();
      for h1100 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1100);
        let mut s1101 = zp::Space::new();
        {
          let mut wz1102 = s1101.write_zipper();
          for h1103 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1103);
            for h1104 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1104);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1102.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1105 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let p1106 = zp::cat_path(b"\x01\x01", &p1105);
        let s1107 = zp::single(&p1106);
        zp::cat_into(&mut wz1099, &s1101, &s1107);
        let mut s1108 = zp::Space::new();
        {
          let mut wz1109 = s1108.write_zipper();
          for h1110 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1110);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz1109.join_map_into(L9.clone());
            }
            b0.ascend_byte();
          }
        }
        let p1111 = zp::cat_path(a0, b"\x00\x01\x01");
        let p1112 = zp::cat_path(b"\x01\x01", &p1111);
        let s1113 = zp::single(&p1112);
        zp::cat_into(&mut wz1099, &s1108, &s1113);
        b0.ascend_byte();
      }
      for h1114 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1114);
        let mut s1115 = zp::Space::new();
        {
          let mut wz1116 = s1115.write_zipper();
          for h1117 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1117);
            for h1118 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1118);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1116.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1119 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p1120 = zp::cat_path(b"\x01\x01", &p1119);
        let s1121 = zp::single(&p1120);
        zp::cat_into(&mut wz1099, &s1115, &s1121);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p1122 = zp::cat_path(a0, b"\x01\x01");
          let p1123 = zp::cat_path(b"\x01\x01", &p1122);
          wz1099.descend_to(&p1123);
          wz1099.set_val(());
          wz1099.ascend((&p1123).len());
        }
        b0.ascend_byte();
      }
    }
    let res1124 = s1098;
    rt.leave();
    res1124
}

fn r40(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1125 = zp::Space::new();
    {
      let mut wz1126 = s1125.write_zipper();
      for h1127 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1127);
        let mut s1128 = zp::Space::new();
        {
          let mut wz1129 = s1128.write_zipper();
          for h1130 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1130);
            for h1131 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1131);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1129.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1132 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let p1133 = zp::cat_path(b"\x01\x01", &p1132);
        let s1134 = zp::single(&p1133);
        zp::cat_into(&mut wz1126, &s1128, &s1134);
        let mut s1135 = zp::Space::new();
        {
          let mut wz1136 = s1135.write_zipper();
          for h1137 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1137);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz1136.join_map_into(L9.clone());
            }
            b0.ascend_byte();
          }
        }
        let p1138 = zp::cat_path(a0, b"\x00\x01\x01");
        let p1139 = zp::cat_path(b"\x01\x01", &p1138);
        let s1140 = zp::single(&p1139);
        zp::cat_into(&mut wz1126, &s1135, &s1140);
        b0.ascend_byte();
      }
      for h1141 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1141);
        let mut s1142 = zp::Space::new();
        {
          let mut wz1143 = s1142.write_zipper();
          for h1144 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1144);
            for h1145 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1145);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1143.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1146 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p1147 = zp::cat_path(b"\x01\x01", &p1146);
        let s1148 = zp::single(&p1147);
        zp::cat_into(&mut wz1126, &s1142, &s1148);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p1149 = zp::cat_path(a0, b"\x01\x01");
          let p1150 = zp::cat_path(b"\x01\x01", &p1149);
          wz1126.descend_to(&p1150);
          wz1126.set_val(());
          wz1126.ascend((&p1150).len());
        }
        b0.ascend_byte();
      }
    }
    let res1151 = s1125;
    rt.leave();
    res1151
}

fn r41(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1152 = zp::Space::new();
    {
      let mut wz1153 = s1152.write_zipper();
      for h1154 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1154);
        let mut s1155 = zp::Space::new();
        {
          let mut wz1156 = s1155.write_zipper();
          for h1157 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1157);
            for h1158 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1158);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1156.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1159 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let p1160 = zp::cat_path(b"\x01\x01", &p1159);
        let s1161 = zp::single(&p1160);
        zp::cat_into(&mut wz1153, &s1155, &s1161);
        let mut s1162 = zp::Space::new();
        {
          let mut wz1163 = s1162.write_zipper();
          for h1164 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1164);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz1163.join_map_into(L9.clone());
            }
            b0.ascend_byte();
          }
        }
        let p1165 = zp::cat_path(a0, b"\x00\x01\x01");
        let p1166 = zp::cat_path(b"\x01\x01", &p1165);
        let s1167 = zp::single(&p1166);
        zp::cat_into(&mut wz1153, &s1162, &s1167);
        b0.ascend_byte();
      }
      for h1168 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1168);
        let mut s1169 = zp::Space::new();
        {
          let mut wz1170 = s1169.write_zipper();
          for h1171 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1171);
            for h1172 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1172);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1170.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1173 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p1174 = zp::cat_path(b"\x01\x01", &p1173);
        let s1175 = zp::single(&p1174);
        zp::cat_into(&mut wz1153, &s1169, &s1175);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p1176 = zp::cat_path(a0, b"\x01\x01");
          let p1177 = zp::cat_path(b"\x01\x01", &p1176);
          wz1153.descend_to(&p1177);
          wz1153.set_val(());
          wz1153.ascend((&p1177).len());
        }
        b0.ascend_byte();
      }
    }
    let res1178 = s1152;
    rt.leave();
    res1178
}

fn r42(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s1179 = zp::Space::new();
    {
      let mut wz1180 = s1179.write_zipper();
      for h1181 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1181);
        let mut s1182 = zp::Space::new();
        {
          let mut wz1183 = s1182.write_zipper();
          for h1184 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1184);
            for h1185 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1185);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1183.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1186 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let p1187 = zp::cat_path(b"\x01\x00\x01\x01", &p1186);
        let s1188 = zp::single(&p1187);
        zp::cat_into(&mut wz1180, &s1182, &s1188);
        let mut s1189 = zp::Space::new();
        {
          let mut wz1190 = s1189.write_zipper();
          for h1191 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1191);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz1190.join_map_into(L9.clone());
            }
            b0.ascend_byte();
          }
        }
        let p1192 = zp::cat_path(a0, b"\x00\x01\x01");
        let p1193 = zp::cat_path(b"\x01\x00\x01\x01", &p1192);
        let s1194 = zp::single(&p1193);
        zp::cat_into(&mut wz1180, &s1189, &s1194);
        b0.ascend_byte();
      }
      for h1195 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1195);
        let mut s1196 = zp::Space::new();
        {
          let mut wz1197 = s1196.write_zipper();
          for h1198 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h1198);
            for h1199 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h1199);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz1197.join_map_into(L9.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p1200 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p1201 = zp::cat_path(b"\x01\x00\x01\x01", &p1200);
        let s1202 = zp::single(&p1201);
        zp::cat_into(&mut wz1180, &s1196, &s1202);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p1203 = zp::cat_path(a0, b"\x01\x01");
          let p1204 = zp::cat_path(b"\x01\x00\x01\x01", &p1203);
          wz1180.descend_to(&p1204);
          wz1180.set_val(());
          wz1180.ascend((&p1204).len());
        }
        b0.ascend_byte();
      }
    }
    let res1205 = s1179;
    rt.leave();
    res1205
}

fn r43(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s1206 = zp::Space::new();
    {
      let mut wz1207 = s1206.write_zipper();
      for h1208 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1208);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz1207.join_map_into(L9.clone());
        }
        b0.ascend_byte();
      }
    }
    let p1209 = zp::cat_path(a0, b"\x01\x01");
    let s1210 = zp::single(&p1209);
    let s1211 = zp::inter(&s1210, &L2);
    let s1212 = zp::unwrap(b1, b"\x01\x00\x00\x01\x01");
    let s1213 = zp::unwrap(b1, b"\x01\x00\x01\x01");
    let s1214 = zp::cat(&s1212, &s1213);
    let s1215 = zp::unwrap(b1, b"\x01\x01");
    let s1216 = zp::cat(&s1214, &s1215);
    let s1217 = zp::cat(&s1211, &s1216);
    let s1218 = zp::inter(&s1210, &L3);
    let s1219 = zp::unwrap(b1, b"\x00\x01\x01");
    let s1220 = zp::cat(&s1219, &s1213);
    let s1221 = zp::cat(&s1220, &s1215);
    let s1222 = zp::cat(&s1218, &s1221);
    let s1223 = zp::inter(&s1210, &L4);
    let s1224 = zp::cat(&s1219, &s1212);
    let s1225 = zp::cat(&s1224, &s1215);
    let s1226 = zp::cat(&s1223, &s1225);
    let s1227 = zp::inter(&s1210, &L5);
    let s1228 = zp::cat(&s1224, &s1213);
    let s1229 = zp::cat(&s1227, &s1228);
    let mut s1230 = s1217.clone();
    zp::grow(&mut s1230, s1222.clone());
    zp::grow(&mut s1230, s1226.clone());
    zp::grow(&mut s1230, s1229.clone());
    let s1231 = zp::cat(&s1206, &s1230);
    let res1232 = s1231;
    rt.leave();
    res1232
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); std::sync::LazyLock::force(&L15); std::sync::LazyLock::force(&L16); std::sync::LazyLock::force(&L17); std::sync::LazyLock::force(&L18); std::sync::LazyLock::force(&L19); std::sync::LazyLock::force(&L20); std::sync::LazyLock::force(&L21); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let lz10 = std::cell::OnceCell::<zp::Space>::new();
    let mk11 = |rt: &mut zp::Rt| -> zp::Space {
      let s12 = r1(rt, b"", &mut L1.read_zipper());
      s12
    };
    let s1 = {
      let mut cur2 = L0.clone();
      let mut delta3 = cur2.clone();
      loop {
        rt.tick();
        let step4 = {
          let mut s5 = zp::Space::new();
          {
            let mut wz6 = s5.write_zipper();
            {
              let mut rz7 = delta3.read_zipper();
              for h8 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz7.descend_to_byte(h8);
                for h9 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h9);
                  if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                  let s13 = lz10.get().unwrap();
                  let s14 = r0(rt, b"\x00\x00", &mut rz7, &mut s13.read_zipper());
                  wz6.join_map_into(s14);
                  rz7.ascend_byte();
                }
                for h15 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h15);
                  for h16 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h16);
                    for h17 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h17);
                      for h18 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz7.descend_to_byte(h18);
                        for h19 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz7.descend_to_byte(h19);
                          if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                          let s20 = lz10.get().unwrap();
                          let s21 = r2(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz7, &mut s20.read_zipper());
                          wz6.join_map_into(s21);
                          rz7.ascend_byte();
                        }
                        rz7.ascend_byte();
                      }
                      rz7.ascend_byte();
                    }
                    for h22 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h22);
                      for h23 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz7.descend_to_byte(h23);
                        if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                        let s24 = lz10.get().unwrap();
                        let s25 = r2(rt, b"\x00\x01\x00\x01\x01", &mut rz7, &mut s24.read_zipper());
                        wz6.join_map_into(s25);
                        rz7.ascend_byte();
                      }
                      rz7.ascend_byte();
                    }
                    rz7.ascend_byte();
                  }
                  for h26 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h26);
                    if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                    let s27 = lz10.get().unwrap();
                    let s28 = r2(rt, b"\x00\x01\x01", &mut rz7, &mut s27.read_zipper());
                    wz6.join_map_into(s28);
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                rz7.ascend_byte();
              }
            }
            {
              let mut rz29 = delta3.read_zipper();
              for h30 in (rz29.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz29.descend_to_byte(h30);
                for h31 in (rz29.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz29.descend_to_byte(h31);
                  if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                  let s32 = lz10.get().unwrap();
                  let s33 = r0(rt, b"\x01\x00", &mut rz29, &mut s32.read_zipper());
                  wz6.join_map_into(s33);
                  rz29.ascend_byte();
                }
                for h34 in (rz29.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz29.descend_to_byte(h34);
                  if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                  let s35 = lz10.get().unwrap();
                  let s36 = r2(rt, b"\x01\x01", &mut rz29, &mut s35.read_zipper());
                  wz6.join_map_into(s36);
                  rz29.ascend_byte();
                }
                rz29.ascend_byte();
              }
            }
            wz6.join_map_into(delta3.clone());
          }
          s5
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
  zp::Program { key: "2740b046c84c11e9c1fa", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
