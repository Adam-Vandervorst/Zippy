// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key d6ffc6a5cd1b8d232546
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01\x01\x01" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d8 = b0.path().len();
    rt.enter();
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      for h7 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h7);
        let s9 = r0(rt, n0, &mut *b0);
        wz6.join_map_into(s9);
        b0.ascend_byte();
      }
      for h10 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h10);
        let s11 = r4(rt, n0, &mut *b0);
        wz6.join_map_into(s11);
        b0.ascend_byte();
      }
    }
    let res12 = s5;
    rt.leave();
    res12
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d16 = b0.path().len();
    rt.enter();
    let mut s13 = zp::Space::new();
    {
      let mut wz14 = s13.write_zipper();
      for h15 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h15);
        let s17 = r1(rt, n0, &mut *b0);
        wz14.join_map_into(s17);
        b0.ascend_byte();
      }
      for h18 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h18);
        let s19 = r5(rt, n0, &mut *b0);
        wz14.join_map_into(s19);
        b0.ascend_byte();
      }
    }
    let res20 = s13;
    rt.leave();
    res20
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d24 = b0.path().len();
    rt.enter();
    let mut s21 = zp::Space::new();
    {
      let mut wz22 = s21.write_zipper();
      for h23 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h23);
        let s25 = r2(rt, n0, &mut *b0);
        wz22.join_map_into(s25);
        b0.ascend_byte();
      }
      for h26 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h26);
        let s27 = r6(rt, n0, &mut *b0);
        wz22.join_map_into(s27);
        b0.ascend_byte();
      }
    }
    let res28 = s21;
    rt.leave();
    res28
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d32 = b0.path().len();
    rt.enter();
    let mut s29 = zp::Space::new();
    {
      let mut wz30 = s29.write_zipper();
      for h31 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h31);
        let s33 = r3(rt, n0, &mut *b0);
        wz30.join_map_into(s33);
        b0.ascend_byte();
      }
      for h34 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h34);
        let s35 = r7(rt, n0, &mut *b0);
        wz30.join_map_into(s35);
        b0.ascend_byte();
      }
    }
    let res36 = s29;
    rt.leave();
    res36
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d40 = b0.path().len();
    rt.enter();
    let mut z44 = L0.read_zipper();
    let mut s37 = zp::Space::new();
    {
      let mut wz38 = s37.write_zipper();
      for h39 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h39);
        let s41 = r0(rt, n0, &mut *b0);
        wz38.join_map_into(s41);
        b0.ascend_byte();
      }
      for h42 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h42);
        let p43 = zp::cat_path(&b0.path()[n0..d40], b"\x01");
        let s45 = r8(rt, d40 + 1, &p43, &mut *b0, &mut z44, &L1, &L2, &L3);
        wz38.join_map_into(s45);
        b0.ascend_byte();
      }
    }
    let res46 = s37;
    rt.leave();
    res46
}

fn r5(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d50 = b0.path().len();
    rt.enter();
    let mut z54 = L0.read_zipper();
    let mut s47 = zp::Space::new();
    {
      let mut wz48 = s47.write_zipper();
      for h49 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h49);
        let s51 = r1(rt, n0, &mut *b0);
        wz48.join_map_into(s51);
        b0.ascend_byte();
      }
      for h52 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h52);
        let p53 = zp::cat_path(&b0.path()[n0..d50], b"\x01");
        let s55 = r9(rt, d50 + 1, &p53, &mut *b0, &mut z54, &L4, &L5, &L3);
        wz48.join_map_into(s55);
        b0.ascend_byte();
      }
    }
    let res56 = s47;
    rt.leave();
    res56
}

fn r6(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d60 = b0.path().len();
    rt.enter();
    let mut z67 = L0.read_zipper();
    let mut s57 = zp::Space::new();
    {
      let mut wz58 = s57.write_zipper();
      for h59 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h59);
        let s61 = r2(rt, n0, &mut *b0);
        wz58.join_map_into(s61);
        b0.ascend_byte();
      }
      for h62 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h62);
        let p63 = zp::cat_path(&b0.path()[n0..d60], b"\x01");
        b0.descend_to(b"\x00\x00\x01\x01");
        let s64 = b0.make_map();
        b0.ascend(4);
        let s65 = zp::sub(&L0, &s64);
        let s66 = b0.make_map();
        let s68 = r10(rt, 0, &p63, &mut s65.read_zipper(), &s66, &mut z67, &L6, &L7, &L3);
        wz58.join_map_into(s68);
        b0.ascend_byte();
      }
    }
    let res69 = s57;
    rt.leave();
    res69
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d73 = b0.path().len();
    rt.enter();
    let mut s70 = zp::Space::new();
    {
      let mut wz71 = s70.write_zipper();
      for h72 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h72);
        let s74 = r3(rt, n0, &mut *b0);
        wz71.join_map_into(s74);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p75 = zp::cat_path(&b0.path()[n0..d73], b"\x01");
        wz71.descend_to(&p75);
        let s76 = zp::unwrap(&L10, &p75);
        let s77 = zp::unwrap(&L11, &p75);
        let s78 = r11(rt, 0, b"\x00\x00\x00\x01\x01", &p75, &mut L0.read_zipper(), &L8, &L9, &s76, &s77);
        let s79 = zp::inter(&s78, &L3);
        wz71.join_map_into(s79);
        wz71.ascend((&p75).len());
      }
    }
    let res80 = s70;
    rt.leave();
    res80
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d84 = b0.path().len();
    rt.enter();
    let mut s81 = zp::Space::new();
    {
      let mut wz82 = s81.write_zipper();
      for h83 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h83);
        let s85 = r8(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz82.join_map_into(s85);
        b0.ascend_byte();
      }
      for h86 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h86);
        let s87 = r12(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz82.join_map_into(s87);
        b0.ascend_byte();
      }
    }
    let res88 = s81;
    rt.leave();
    res88
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d92 = b0.path().len();
    rt.enter();
    let mut s89 = zp::Space::new();
    {
      let mut wz90 = s89.write_zipper();
      for h91 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h91);
        let s93 = r9(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz90.join_map_into(s93);
        b0.ascend_byte();
      }
      for h94 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h94);
        let s95 = r13(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz90.join_map_into(s95);
        b0.ascend_byte();
      }
    }
    let res96 = s89;
    rt.leave();
    res96
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d100 = b0.path().len();
    rt.enter();
    let mut s97 = zp::Space::new();
    {
      let mut wz98 = s97.write_zipper();
      for h99 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h99);
        let s101 = r10(rt, n0, a1, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz98.join_map_into(s101);
        b0.ascend_byte();
      }
      for h102 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h102);
        let s103 = r14(rt, n0, a1, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz98.join_map_into(s103);
        b0.ascend_byte();
      }
    }
    let res104 = s97;
    rt.leave();
    res104
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d108 = b0.path().len();
    rt.enter();
    let mut s105 = zp::Space::new();
    {
      let mut wz106 = s105.write_zipper();
      for h107 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h107);
        let s109 = r11(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4);
        wz106.join_map_into(s109);
        b0.ascend_byte();
      }
      for h110 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h110);
        let s111 = r15(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4);
        wz106.join_map_into(s111);
        b0.ascend_byte();
      }
    }
    let res112 = s105;
    rt.leave();
    res112
}

fn r12(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d116 = b0.path().len();
    rt.enter();
    let mut s113 = zp::Space::new();
    {
      let mut wz114 = s113.write_zipper();
      for h115 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h115);
        let s117 = r8(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz114.join_map_into(s117);
        b0.ascend_byte();
      }
      for h118 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h118);
        let p119 = zp::cat_path(&b0.path()[n0..d116], b"\x01");
        let s120 = r16(rt, d116 + 1, a1, &p119, &mut *b0, &mut *b1, b2, b3, b4);
        wz114.join_map_into(s120);
        b0.ascend_byte();
      }
    }
    let res121 = s113;
    rt.leave();
    res121
}

fn r13(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d125 = b0.path().len();
    rt.enter();
    let mut s122 = zp::Space::new();
    {
      let mut wz123 = s122.write_zipper();
      for h124 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h124);
        let s126 = r9(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz123.join_map_into(s126);
        b0.ascend_byte();
      }
      for h127 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h127);
        let p128 = zp::cat_path(&b0.path()[n0..d125], b"\x01");
        b0.descend_to(b"\x00\x01\x00\x01\x01");
        let s129 = b0.make_map();
        b0.ascend(5);
        let s130 = zp::sub(&L0, &s129);
        let s131 = b0.make_map();
        let s132 = r17(rt, 0, a1, &p128, &mut s130.read_zipper(), &s131, &mut *b1, b2, b3, b4);
        wz123.join_map_into(s132);
        b0.ascend_byte();
      }
    }
    let res133 = s122;
    rt.leave();
    res133
}

fn r14(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d137 = b0.path().len();
    let d143 = b2.path().len();
    rt.enter();
    let mut s134 = zp::Space::new();
    {
      let mut wz135 = s134.write_zipper();
      for h136 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h136);
        let s138 = r10(rt, n0, a1, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz135.join_map_into(s138);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p139 = zp::cat_path(&b0.path()[n0..d137], b"\x01");
        let p140 = zp::cat_path(&p139, a1);
        wz135.descend_to(&p140);
        let s141 = zp::unwrap(&L10, &p139);
        let s142 = zp::unwrap(&L11, &p139);
        let s144 = r11(rt, d143, b"\x00\x00\x01\x01", &p139, &mut *b2, b3, b4, &s141, &s142);
        let s145 = zp::inter(&s144, b5);
        wz135.join_map_into(s145);
        wz135.join_map_into(b1.clone());
        wz135.ascend((&p140).len());
      }
    }
    let res146 = s134;
    rt.leave();
    res146
}

fn r15(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d150 = b0.path().len();
    rt.enter();
    let mut s147 = zp::Space::new();
    {
      let mut wz148 = s147.write_zipper();
      for h149 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h149);
        let s151 = r11(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4);
        wz148.join_map_into(s151);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        wz148.descend_to(a1);
        let p152 = zp::cat_path(&b0.path()[n0..d150], b"\x01");
        wz148.descend_to(&p152);
        wz148.set_val(());
        wz148.ascend((&p152).len());
        wz148.ascend((a1).len());
        wz148.descend_to(&p152);
        wz148.descend_to(a2);
        wz148.set_val(());
        wz148.ascend((a2).len());
        wz148.ascend((&p152).len());
        let mut s153 = zp::Space::new();
        {
          let mut wz154 = s153.write_zipper();
          {
            let mut rz155 = b1.read_zipper();
            rz155.descend_to(&p152);
            wz154.join_into(&rz155);
          }
          {
            let mut rz156 = b2.read_zipper();
            rz156.descend_to(&p152);
            wz154.join_into(&rz156);
          }
        }
        let mut s157 = zp::Space::new();
        {
          let mut wz158 = s157.write_zipper();
          {
            let mut rz159 = b3.read_zipper();
            rz159.descend_to(&p152);
            wz158.join_into(&rz159);
          }
          {
            let mut rz160 = b4.read_zipper();
            rz160.descend_to(&p152);
            wz158.join_into(&rz160);
          }
        }
        zp::cat_into(&mut wz148, &s153, &s157);
      }
    }
    let res161 = s147;
    rt.leave();
    res161
}

fn r16(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d165 = b0.path().len();
    rt.enter();
    let mut s162 = zp::Space::new();
    {
      let mut wz163 = s162.write_zipper();
      for h164 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h164);
        let s166 = r16(rt, n0, a1, a2, &mut *b0, &mut *b1, b2, b3, b4);
        wz163.join_map_into(s166);
        b0.ascend_byte();
      }
      for h167 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h167);
        let s168 = r18(rt, n0, a1, a2, &mut *b0, &mut *b1, b2, b3, b4);
        wz163.join_map_into(s168);
        b0.ascend_byte();
      }
    }
    let res169 = s162;
    rt.leave();
    res169
}

fn r17(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d173 = b0.path().len();
    rt.enter();
    let mut s170 = zp::Space::new();
    {
      let mut wz171 = s170.write_zipper();
      for h172 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h172);
        let s174 = r17(rt, n0, a1, a2, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz171.join_map_into(s174);
        b0.ascend_byte();
      }
      for h175 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h175);
        let s176 = r19(rt, n0, a1, a2, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz171.join_map_into(s176);
        b0.ascend_byte();
      }
    }
    let res177 = s170;
    rt.leave();
    res177
}

fn r18(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d181 = b0.path().len();
    rt.enter();
    let mut s178 = zp::Space::new();
    {
      let mut wz179 = s178.write_zipper();
      for h180 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h180);
        let s182 = r16(rt, n0, a1, a2, &mut *b0, &mut *b1, b2, b3, b4);
        wz179.join_map_into(s182);
        b0.ascend_byte();
      }
      for h183 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h183);
        let p184 = zp::cat_path(&b0.path()[n0..d181], b"\x01");
        b0.descend_to(b"\x00\x01\x01");
        let s185 = b0.make_map();
        b0.ascend(3);
        let s186 = zp::sub(&L0, &s185);
        let s187 = b0.make_map();
        let s188 = r20(rt, 0, a1, a2, &p184, &mut s186.read_zipper(), &s187, &mut *b1, b2, b3, b4);
        wz179.join_map_into(s188);
        b0.ascend_byte();
      }
    }
    let res189 = s178;
    rt.leave();
    res189
}

fn r19(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d193 = b0.path().len();
    let d200 = b2.path().len();
    rt.enter();
    let mut s190 = zp::Space::new();
    {
      let mut wz191 = s190.write_zipper();
      for h192 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h192);
        let s194 = r17(rt, n0, a1, a2, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz191.join_map_into(s194);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p195 = zp::cat_path(&b0.path()[n0..d193], b"\x01");
        let p196 = zp::cat_path(a1, a2);
        let p197 = zp::cat_path(&p195, &p196);
        wz191.descend_to(&p197);
        let s198 = zp::unwrap(&L10, &p195);
        let s199 = zp::unwrap(&L11, &p195);
        let s201 = r11(rt, d200, b"\x00\x01\x00\x01\x01", &p195, &mut *b2, b3, b4, &s198, &s199);
        let s202 = zp::inter(&s201, b5);
        wz191.join_map_into(s202);
        wz191.join_map_into(b1.clone());
        wz191.ascend((&p197).len());
      }
    }
    let res203 = s190;
    rt.leave();
    res203
}

fn r20(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d207 = b0.path().len();
    rt.enter();
    let mut s204 = zp::Space::new();
    {
      let mut wz205 = s204.write_zipper();
      for h206 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h206);
        let s208 = r20(rt, n0, a1, a2, a3, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz205.join_map_into(s208);
        b0.ascend_byte();
      }
      for h209 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h209);
        let s210 = r21(rt, n0, a1, a2, a3, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz205.join_map_into(s210);
        b0.ascend_byte();
      }
    }
    let res211 = s204;
    rt.leave();
    res211
}

fn r21(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d215 = b0.path().len();
    let d223 = b2.path().len();
    rt.enter();
    let mut s212 = zp::Space::new();
    {
      let mut wz213 = s212.write_zipper();
      for h214 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h214);
        let s216 = r20(rt, n0, a1, a2, a3, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz213.join_map_into(s216);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p217 = zp::cat_path(&b0.path()[n0..d215], b"\x01");
        let p218 = zp::cat_path(a1, a2);
        let p219 = zp::cat_path(&p218, a3);
        let p220 = zp::cat_path(&p217, &p219);
        wz213.descend_to(&p220);
        let s221 = zp::unwrap(&L10, &p217);
        let s222 = zp::unwrap(&L11, &p217);
        let s224 = r11(rt, d223, b"\x00\x01\x01", &p217, &mut *b2, b3, b4, &s221, &s222);
        let s225 = zp::inter(&s224, b5);
        wz213.join_map_into(s225);
        wz213.join_map_into(b1.clone());
        wz213.ascend((&p220).len());
      }
    }
    let res226 = s212;
    rt.leave();
    res226
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r3(rt, 0, &mut L0.read_zipper());
    let s2 = r2(rt, 0, &mut s1.read_zipper());
    let s3 = r1(rt, 0, &mut s2.read_zipper());
    let s4 = r0(rt, 0, &mut s3.read_zipper());
    s4
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "d6ffc6a5cd1b8d232546", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
