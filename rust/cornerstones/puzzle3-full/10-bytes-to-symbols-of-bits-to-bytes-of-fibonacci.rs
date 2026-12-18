// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key e2b5c4b6e8ac6391e1a6
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x01\x01\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x01\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x00\x01\x01\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x00\x01\x01\x01\x01" as &[u8], b"\x01\x01\x01\x00\x01\x01\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x01\x01\x01\x01" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00\x01\x00\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d10 = b0.path().len();
    rt.enter();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      for h9 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h9);
        let s11 = r0(rt, n0, &mut *b0);
        wz8.join_map_into(s11);
        b0.ascend_byte();
      }
      for h12 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h12);
        let s13 = r1(rt, n0, &mut *b0);
        wz8.join_map_into(s13);
        b0.ascend_byte();
      }
    }
    let res14 = s7;
    rt.leave();
    res14
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d18 = b0.path().len();
    rt.enter();
    let mut z31 = L5.read_zipper();
    let mut s15 = zp::Space::new();
    {
      let mut wz16 = s15.write_zipper();
      for h17 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h17);
        let s19 = r0(rt, n0, &mut *b0);
        wz16.join_map_into(s19);
        b0.ascend_byte();
      }
      for h20 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h20);
        let p21 = zp::cat_path(&b0.path()[n0..d18], b"\x01");
        let s22 = zp::single(&p21);
        let s23 = zp::inter(&s22, &L1);
        let s24 = r3(rt, &mut s23.read_zipper());
        let s25 = zp::inter(&s22, &L2);
        let s26 = r3(rt, &mut s25.read_zipper());
        let s27 = zp::inter(&s22, &L3);
        let s28 = r3(rt, &mut s27.read_zipper());
        let s29 = zp::inter(&s22, &L4);
        let s30 = r3(rt, &mut s29.read_zipper());
        let s32 = r4(rt, 0, &mut z31);
        let s33 = r2(rt, d18 + 1, &p21, &mut *b0, &s24, &s26, &s28, &s30, &mut { let mut z = s32.read_zipper(); z.descend_to(&p21); z }, &mut s32.read_zipper());
        wz16.join_map_into(s33);
        b0.ascend_byte();
      }
    }
    let res34 = s15;
    rt.leave();
    res34
}

fn r2(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d38 = b0.path().len();
    rt.enter();
    let mut s35 = zp::Space::new();
    {
      let mut wz36 = s35.write_zipper();
      for h37 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h37);
        let s39 = r2(rt, n0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz36.join_map_into(s39);
        b0.ascend_byte();
      }
      for h40 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h40);
        let s41 = r5(rt, n0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz36.join_map_into(s41);
        b0.ascend_byte();
      }
    }
    let res42 = s35;
    rt.leave();
    res42
}

fn r3(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s43 = zp::Space::new();
    {
      let mut wz44 = s43.write_zipper();
      for h45 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h45);
        let s46 = r3(rt, &mut *b0);
        wz44.join_map_into(s46);
        b0.ascend_byte();
      }
      for h47 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h47);
        let s48 = r6(rt, &mut *b0);
        wz44.join_map_into(s48);
        b0.ascend_byte();
      }
    }
    let res49 = s43;
    rt.leave();
    res49
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d53 = b0.path().len();
    rt.enter();
    let mut s50 = zp::Space::new();
    {
      let mut wz51 = s50.write_zipper();
      for h52 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h52);
        let s54 = r4(rt, n0, &mut *b0);
        wz51.join_map_into(s54);
        b0.ascend_byte();
      }
      for h55 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h55);
        let s56 = r7(rt, n0, &mut *b0);
        wz51.join_map_into(s56);
        b0.ascend_byte();
      }
    }
    let res57 = s50;
    rt.leave();
    res57
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d61 = b0.path().len();
    rt.enter();
    let mut s58 = zp::Space::new();
    {
      let mut wz59 = s58.write_zipper();
      for h60 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h60);
        let s62 = r2(rt, n0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz59.join_map_into(s62);
        b0.ascend_byte();
      }
      for h63 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h63);
        let p64 = zp::cat_path(&b0.path()[n0..d61], b"\x01");
        let s65 = r8(rt, d61 + 1, &p64, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz59.join_map_into(s65);
        b0.ascend_byte();
      }
    }
    let res66 = s58;
    rt.leave();
    res66
}

fn r6(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s67 = zp::Space::new();
    {
      let mut wz68 = s67.write_zipper();
      for h69 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h69);
        let s70 = r3(rt, &mut *b0);
        wz68.join_map_into(s70);
        b0.ascend_byte();
      }
      for h71 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h71);
        wz68.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let res72 = s67;
    rt.leave();
    res72
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d76 = b0.path().len();
    rt.enter();
    let mut s73 = zp::Space::new();
    {
      let mut wz74 = s73.write_zipper();
      for h75 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h75);
        let s77 = r4(rt, n0, &mut *b0);
        wz74.join_map_into(s77);
        b0.ascend_byte();
      }
      for h78 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h78);
        let p79 = zp::cat_path(&b0.path()[n0..d76], b"\x01");
        let s80 = r9(rt, d76 + 1, &p79, &mut *b0);
        wz74.join_map_into(s80);
        b0.ascend_byte();
      }
    }
    let res81 = s73;
    rt.leave();
    res81
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d85 = b0.path().len();
    rt.enter();
    let mut s82 = zp::Space::new();
    {
      let mut wz83 = s82.write_zipper();
      for h84 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h84);
        let s86 = r8(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz83.join_map_into(s86);
        b0.ascend_byte();
      }
      for h87 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h87);
        let s88 = r10(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz83.join_map_into(s88);
        b0.ascend_byte();
      }
    }
    let res89 = s82;
    rt.leave();
    res89
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d93 = b0.path().len();
    rt.enter();
    let mut s90 = zp::Space::new();
    {
      let mut wz91 = s90.write_zipper();
      for h92 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h92);
        let s94 = r9(rt, n0, a1, &mut *b0);
        wz91.join_map_into(s94);
        b0.ascend_byte();
      }
      for h95 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h95);
        let s96 = r11(rt, n0, a1, &mut *b0);
        wz91.join_map_into(s96);
        b0.ascend_byte();
      }
    }
    let res97 = s90;
    rt.leave();
    res97
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d101 = b0.path().len();
    rt.enter();
    let mut s98 = zp::Space::new();
    {
      let mut wz99 = s98.write_zipper();
      for h100 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h100);
        let s102 = r8(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz99.join_map_into(s102);
        b0.ascend_byte();
      }
      for h103 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h103);
        let p104 = zp::cat_path(&b0.path()[n0..d101], b"\x01");
        let s105 = r12(rt, d101 + 1, a1, &p104, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz99.join_map_into(s105);
        b0.ascend_byte();
      }
    }
    let res106 = s98;
    rt.leave();
    res106
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d110 = b0.path().len();
    rt.enter();
    let mut s107 = zp::Space::new();
    {
      let mut wz108 = s107.write_zipper();
      for h109 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h109);
        let s111 = r9(rt, n0, a1, &mut *b0);
        wz108.join_map_into(s111);
        b0.ascend_byte();
      }
      for h112 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h112);
        let p113 = zp::cat_path(&b0.path()[n0..d110], b"\x01");
        let p114 = zp::cat_path(a1, &p113);
        wz108.descend_to(&p114);
        let s115 = r13(rt, d110 + 1, &mut *b0);
        let s116 = zp::raf(&L6, &s115);
        wz108.join_map_into(s116);
        wz108.join_into(&*b0);
        wz108.ascend((&p114).len());
        b0.ascend_byte();
      }
    }
    let res117 = s107;
    rt.leave();
    res117
}

fn r12(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d121 = b0.path().len();
    rt.enter();
    let mut s118 = zp::Space::new();
    {
      let mut wz119 = s118.write_zipper();
      for h120 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h120);
        let s122 = r12(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz119.join_map_into(s122);
        b0.ascend_byte();
      }
      for h123 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h123);
        let s124 = r14(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz119.join_map_into(s124);
        b0.ascend_byte();
      }
    }
    let res125 = s118;
    rt.leave();
    res125
}

fn r13(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d129 = b0.path().len();
    rt.enter();
    let mut s126 = zp::Space::new();
    {
      let mut wz127 = s126.write_zipper();
      for h128 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h128);
        let s130 = r13(rt, n0, &mut *b0);
        wz127.join_map_into(s130);
        b0.ascend_byte();
      }
      for h131 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h131);
        let s132 = r15(rt, n0, &mut *b0);
        wz127.join_map_into(s132);
        b0.ascend_byte();
      }
    }
    let res133 = s126;
    rt.leave();
    res133
}

fn r14(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d137 = b0.path().len();
    rt.enter();
    let mut s134 = zp::Space::new();
    {
      let mut wz135 = s134.write_zipper();
      for h136 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h136);
        let s138 = r12(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz135.join_map_into(s138);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p139 = zp::cat_path(a1, a2);
        let p140 = zp::cat_path(&b0.path()[n0..d137], b"\x01");
        let p141 = zp::cat_path(&p139, &p140);
        let s142 = zp::single(&p141);
        let s143 = r18(rt, 0, &mut s142.read_zipper());
        let s144 = zp::cat(b1, &s143);
        let s145 = r19(rt, 0, &mut s142.read_zipper());
        let s146 = zp::cat(b2, &s145);
        let s147 = r20(rt, 0, &mut s142.read_zipper());
        let s148 = zp::cat(b3, &s147);
        let s149 = r21(rt, 0, &mut s142.read_zipper());
        let s150 = zp::cat(b4, &s149);
        let mut s151 = s144.clone();
        zp::grow(&mut s151, s146.clone());
        zp::grow(&mut s151, s148.clone());
        zp::grow(&mut s151, s150.clone());
        let s152 = r17(rt, 0, a3, &mut s151.read_zipper(), &mut *b5);
        let s153 = r16(rt, 0, a3, &mut s152.read_zipper(), &mut *b6);
        wz135.join_map_into(s153);
      }
    }
    let res154 = s134;
    rt.leave();
    res154
}

fn r15(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d158 = b0.path().len();
    rt.enter();
    let mut s155 = zp::Space::new();
    {
      let mut wz156 = s155.write_zipper();
      for h157 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h157);
        let s159 = r13(rt, n0, &mut *b0);
        wz156.join_map_into(s159);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p160 = zp::cat_path(&b0.path()[n0..d158], b"\x01");
        wz156.descend_to(&p160);
        wz156.set_val(());
        wz156.ascend((&p160).len());
      }
    }
    let res161 = s155;
    rt.leave();
    res161
}

fn r16(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d165 = b0.path().len();
    rt.enter();
    let mut s162 = zp::Space::new();
    {
      let mut wz163 = s162.write_zipper();
      for h164 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h164);
        let s166 = r16(rt, n0, a1, &mut *b0, &mut *b1);
        wz163.join_map_into(s166);
        b0.ascend_byte();
      }
      for h167 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h167);
        let s168 = r22(rt, n0, a1, &mut *b0, &mut *b1);
        wz163.join_map_into(s168);
        b0.ascend_byte();
      }
    }
    let res169 = s162;
    rt.leave();
    res169
}

fn r17(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d173 = b0.path().len();
    rt.enter();
    let mut s170 = zp::Space::new();
    {
      let mut wz171 = s170.write_zipper();
      for h172 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h172);
        let s174 = r17(rt, n0, a1, &mut *b0, &mut *b1);
        wz171.join_map_into(s174);
        b0.ascend_byte();
      }
      for h175 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h175);
        let s176 = r23(rt, n0, a1, &mut *b0, &mut *b1);
        wz171.join_map_into(s176);
        b0.ascend_byte();
      }
    }
    let res177 = s170;
    rt.leave();
    res177
}

fn r18(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d181 = b0.path().len();
    rt.enter();
    let mut s178 = zp::Space::new();
    {
      let mut wz179 = s178.write_zipper();
      for h180 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h180);
        let s182 = r18(rt, n0, &mut *b0);
        wz179.join_map_into(s182);
        b0.ascend_byte();
      }
      for h183 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h183);
        let s184 = r24(rt, n0, &mut *b0);
        wz179.join_map_into(s184);
        b0.ascend_byte();
      }
    }
    let res185 = s178;
    rt.leave();
    res185
}

fn r19(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d189 = b0.path().len();
    rt.enter();
    let mut s186 = zp::Space::new();
    {
      let mut wz187 = s186.write_zipper();
      for h188 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h188);
        let s190 = r19(rt, n0, &mut *b0);
        wz187.join_map_into(s190);
        b0.ascend_byte();
      }
      for h191 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h191);
        let s192 = r25(rt, n0, &mut *b0);
        wz187.join_map_into(s192);
        b0.ascend_byte();
      }
    }
    let res193 = s186;
    rt.leave();
    res193
}

fn r20(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d197 = b0.path().len();
    rt.enter();
    let mut s194 = zp::Space::new();
    {
      let mut wz195 = s194.write_zipper();
      for h196 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h196);
        let s198 = r20(rt, n0, &mut *b0);
        wz195.join_map_into(s198);
        b0.ascend_byte();
      }
      for h199 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h199);
        let s200 = r26(rt, n0, &mut *b0);
        wz195.join_map_into(s200);
        b0.ascend_byte();
      }
    }
    let res201 = s194;
    rt.leave();
    res201
}

fn r21(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d205 = b0.path().len();
    rt.enter();
    let mut s202 = zp::Space::new();
    {
      let mut wz203 = s202.write_zipper();
      for h204 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h204);
        let s206 = r21(rt, n0, &mut *b0);
        wz203.join_map_into(s206);
        b0.ascend_byte();
      }
      for h207 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h207);
        let s208 = r27(rt, n0, &mut *b0);
        wz203.join_map_into(s208);
        b0.ascend_byte();
      }
    }
    let res209 = s202;
    rt.leave();
    res209
}

fn r22(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d213 = b0.path().len();
    rt.enter();
    let mut s210 = zp::Space::new();
    {
      let mut wz211 = s210.write_zipper();
      for h212 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h212);
        let s214 = r16(rt, n0, a1, &mut *b0, &mut *b1);
        wz211.join_map_into(s214);
        b0.ascend_byte();
      }
      for h215 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h215);
        let p216 = zp::cat_path(&b0.path()[n0..d213], b"\x01");
        let p217 = zp::cat_path(a1, &p216);
        let p218 = zp::cat_path(&p217, a1);
        let s219 = b0.make_map();
        b0.descend_to(b"\x01\x00\x00\x01\x01");
        let s220 = b0.make_map();
        b0.ascend(5);
        b0.descend_to(b"\x01\x00\x01\x01");
        let s221 = b0.make_map();
        b0.ascend(4);
        let s222 = zp::cat(&s220, &s221);
        b0.descend_to(b"\x01\x01");
        let s223 = b0.make_map();
        b0.ascend(2);
        let s224 = zp::cat(&s222, &s223);
        b0.descend_to(b"\x00\x01\x01");
        let s225 = b0.make_map();
        b0.ascend(3);
        let s226 = zp::cat(&s225, &s221);
        let s227 = zp::cat(&s226, &s223);
        let s228 = zp::cat(&s225, &s220);
        let s229 = zp::cat(&s228, &s223);
        let s230 = zp::cat(&s228, &s221);
        b1.descend_to(&p218);
        let s231 = r28(rt, b"", &mut *b1, &s219, &s224, &s227, &s229, &s230);
        b1.ascend((&p218).len());
        wz211.join_map_into(s231);
        b0.ascend_byte();
      }
    }
    let res232 = s210;
    rt.leave();
    res232
}

fn r23(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d236 = b0.path().len();
    let d239 = b1.path().len();
    rt.enter();
    let p238 = zp::cat_path(&b0.path()[n0..d236], b"\x01");
    let s240 = r29(rt, d239, &p238, &mut *b1);
    let mut s241 = zp::Space::new();
    {
      let mut wz242 = s241.write_zipper();
      for h243 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h243);
        wz242.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let mut s233 = zp::Space::new();
    {
      let mut wz234 = s233.write_zipper();
      for h235 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h235);
        let s237 = r17(rt, n0, a1, &mut *b0, &mut *b1);
        wz234.join_map_into(s237);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz234, &s240, &s241);
    }
    let res244 = s233;
    rt.leave();
    res244
}

fn r24(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d248 = b0.path().len();
    rt.enter();
    let mut s245 = zp::Space::new();
    {
      let mut wz246 = s245.write_zipper();
      for h247 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h247);
        let s249 = r18(rt, n0, &mut *b0);
        wz246.join_map_into(s249);
        b0.ascend_byte();
      }
      for h250 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h250);
        let p251 = zp::cat_path(&b0.path()[n0..d248], b"\x01");
        let p254 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p251);
        let mut s252 = zp::Space::new();
        {
          let mut wz253 = s252.write_zipper();
          wz253.descend_to(&p254);
          wz253.set_val(());
          wz253.ascend((&p254).len());
          wz253.join_map_into(L7.clone());
        }
        let s255 = r30(rt, d248 + 1, &p251, &mut *b0, &s252);
        wz246.join_map_into(s255);
        b0.ascend_byte();
      }
    }
    let res256 = s245;
    rt.leave();
    res256
}

fn r25(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d260 = b0.path().len();
    rt.enter();
    let mut s257 = zp::Space::new();
    {
      let mut wz258 = s257.write_zipper();
      for h259 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h259);
        let s261 = r19(rt, n0, &mut *b0);
        wz258.join_map_into(s261);
        b0.ascend_byte();
      }
      for h262 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h262);
        let p263 = zp::cat_path(&b0.path()[n0..d260], b"\x01");
        let p266 = zp::cat_path(b"\x00\x01\x01", &p263);
        let mut s264 = zp::Space::new();
        {
          let mut wz265 = s264.write_zipper();
          wz265.descend_to(&p266);
          wz265.set_val(());
          wz265.ascend((&p266).len());
          wz265.join_map_into(L8.clone());
        }
        let s267 = r31(rt, d260 + 1, &p263, &mut *b0, &s264);
        wz258.join_map_into(s267);
        b0.ascend_byte();
      }
    }
    let res268 = s257;
    rt.leave();
    res268
}

fn r26(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d272 = b0.path().len();
    rt.enter();
    let mut s269 = zp::Space::new();
    {
      let mut wz270 = s269.write_zipper();
      for h271 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h271);
        let s273 = r20(rt, n0, &mut *b0);
        wz270.join_map_into(s273);
        b0.ascend_byte();
      }
      for h274 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h274);
        let p275 = zp::cat_path(&b0.path()[n0..d272], b"\x01");
        let p278 = zp::cat_path(b"\x00\x01\x01", &p275);
        let mut s276 = zp::Space::new();
        {
          let mut wz277 = s276.write_zipper();
          wz277.descend_to(&p278);
          wz277.set_val(());
          wz277.ascend((&p278).len());
          wz277.join_map_into(L9.clone());
        }
        let s279 = r32(rt, d272 + 1, &p275, &mut *b0, &s276);
        wz270.join_map_into(s279);
        b0.ascend_byte();
      }
    }
    let res280 = s269;
    rt.leave();
    res280
}

fn r27(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d284 = b0.path().len();
    rt.enter();
    let mut s281 = zp::Space::new();
    {
      let mut wz282 = s281.write_zipper();
      for h283 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h283);
        let s285 = r21(rt, n0, &mut *b0);
        wz282.join_map_into(s285);
        b0.ascend_byte();
      }
      for h286 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h286);
        let p287 = zp::cat_path(&b0.path()[n0..d284], b"\x01");
        let p290 = zp::cat_path(b"\x00\x01\x01", &p287);
        let mut s288 = zp::Space::new();
        {
          let mut wz289 = s288.write_zipper();
          wz289.descend_to(&p290);
          wz289.set_val(());
          wz289.ascend((&p290).len());
          wz289.join_map_into(L10.clone());
        }
        let s291 = r33(rt, d284 + 1, &p287, &mut *b0, &s288);
        wz282.join_map_into(s291);
        b0.ascend_byte();
      }
    }
    let res292 = s281;
    rt.leave();
    res292
}

fn r28(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s293 = zp::Space::new();
    {
      let mut wz294 = s293.write_zipper();
      for h295 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h295);
        let p296 = zp::cat_path(a0, b"\x00");
        let s297 = r28(rt, &p296, &mut *b0, b1, b2, b3, b4, b5);
        wz294.join_map_into(s297);
        b0.ascend_byte();
      }
      for h298 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h298);
        let p299 = zp::cat_path(a0, b"\x01");
        let s300 = r34(rt, &p299, &mut *b0, b1, b2, b3, b4, b5);
        wz294.join_map_into(s300);
        b0.ascend_byte();
      }
    }
    let res301 = s293;
    rt.leave();
    res301
}

fn r29(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d305 = b0.path().len();
    rt.enter();
    let mut s302 = zp::Space::new();
    {
      let mut wz303 = s302.write_zipper();
      for h304 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h304);
        let s306 = r29(rt, n0, a1, &mut *b0);
        wz303.join_map_into(s306);
        b0.ascend_byte();
      }
      for h307 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h307);
        let s308 = r35(rt, n0, a1, &mut *b0);
        wz303.join_map_into(s308);
        b0.ascend_byte();
      }
    }
    let res309 = s302;
    rt.leave();
    res309
}

fn r30(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d313 = b0.path().len();
    rt.enter();
    let mut s310 = zp::Space::new();
    {
      let mut wz311 = s310.write_zipper();
      for h312 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h312);
        let s314 = r30(rt, n0, a1, &mut *b0, b1);
        wz311.join_map_into(s314);
        b0.ascend_byte();
      }
      for h315 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h315);
        let s316 = r36(rt, n0, a1, &mut *b0, b1);
        wz311.join_map_into(s316);
        b0.ascend_byte();
      }
    }
    let res317 = s310;
    rt.leave();
    res317
}

fn r31(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d321 = b0.path().len();
    rt.enter();
    let mut s318 = zp::Space::new();
    {
      let mut wz319 = s318.write_zipper();
      for h320 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h320);
        let s322 = r31(rt, n0, a1, &mut *b0, b1);
        wz319.join_map_into(s322);
        b0.ascend_byte();
      }
      for h323 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h323);
        let s324 = r37(rt, n0, a1, &mut *b0, b1);
        wz319.join_map_into(s324);
        b0.ascend_byte();
      }
    }
    let res325 = s318;
    rt.leave();
    res325
}

fn r32(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d329 = b0.path().len();
    rt.enter();
    let mut s326 = zp::Space::new();
    {
      let mut wz327 = s326.write_zipper();
      for h328 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h328);
        let s330 = r32(rt, n0, a1, &mut *b0, b1);
        wz327.join_map_into(s330);
        b0.ascend_byte();
      }
      for h331 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h331);
        let s332 = r38(rt, n0, a1, &mut *b0, b1);
        wz327.join_map_into(s332);
        b0.ascend_byte();
      }
    }
    let res333 = s326;
    rt.leave();
    res333
}

fn r33(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d337 = b0.path().len();
    rt.enter();
    let mut s334 = zp::Space::new();
    {
      let mut wz335 = s334.write_zipper();
      for h336 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h336);
        let s338 = r33(rt, n0, a1, &mut *b0, b1);
        wz335.join_map_into(s338);
        b0.ascend_byte();
      }
      for h339 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h339);
        let s340 = r39(rt, n0, a1, &mut *b0, b1);
        wz335.join_map_into(s340);
        b0.ascend_byte();
      }
    }
    let res341 = s334;
    rt.leave();
    res341
}

fn r34(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s342 = zp::Space::new();
    {
      let mut wz343 = s342.write_zipper();
      for h344 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h344);
        let p345 = zp::cat_path(a0, b"\x00");
        let s346 = r28(rt, &p345, &mut *b0, b1, b2, b3, b4, b5);
        wz343.join_map_into(s346);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p347 = zp::cat_path(a0, b"\x01");
        let s348 = zp::single(&p347);
        let s349 = zp::inter(&s348, &L1);
        zp::cat_into(&mut wz343, &s349, b2);
        let s350 = zp::inter(&s348, &L2);
        zp::cat_into(&mut wz343, &s350, b3);
        let s351 = zp::inter(&s348, &L3);
        zp::cat_into(&mut wz343, &s351, b4);
        let s352 = zp::inter(&s348, &L4);
        zp::cat_into(&mut wz343, &s352, b5);
      }
    }
    let res353 = s342;
    rt.leave();
    res353
}

fn r35(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d357 = b0.path().len();
    rt.enter();
    let mut s354 = zp::Space::new();
    {
      let mut wz355 = s354.write_zipper();
      for h356 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h356);
        let s358 = r29(rt, n0, a1, &mut *b0);
        wz355.join_map_into(s358);
        b0.ascend_byte();
      }
      for h359 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h359);
        let p360 = zp::cat_path(&b0.path()[n0..d357], b"\x01");
        wz355.descend_to(&p360);
        b0.descend_to(a1);
        wz355.join_into(&*b0);
        b0.ascend((a1).len());
        wz355.ascend((&p360).len());
        b0.ascend_byte();
      }
    }
    let res361 = s354;
    rt.leave();
    res361
}

fn r36(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d365 = b0.path().len();
    rt.enter();
    let mut s362 = zp::Space::new();
    {
      let mut wz363 = s362.write_zipper();
      for h364 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h364);
        let s366 = r30(rt, n0, a1, &mut *b0, b1);
        wz363.join_map_into(s366);
        b0.ascend_byte();
      }
      for h367 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h367);
        let s368 = r40(rt, d365 + 1, &mut *b0);
        wz363.join_map_into(s368);
        if !(b0.child_mask()).is_empty_mask() {
          let p369 = zp::cat_path(&b0.path()[n0..d365], b"\x01");
          let p370 = zp::cat_path(b"\x01\x00\x01\x01", &p369);
          wz363.descend_to(&p370);
          wz363.set_val(());
          wz363.ascend((&p370).len());
          wz363.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res371 = s362;
    rt.leave();
    res371
}

fn r37(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d375 = b0.path().len();
    rt.enter();
    let mut s372 = zp::Space::new();
    {
      let mut wz373 = s372.write_zipper();
      for h374 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h374);
        let s376 = r31(rt, n0, a1, &mut *b0, b1);
        wz373.join_map_into(s376);
        b0.ascend_byte();
      }
      for h377 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h377);
        let s378 = r41(rt, d375 + 1, &mut *b0);
        wz373.join_map_into(s378);
        if !(b0.child_mask()).is_empty_mask() {
          let p379 = zp::cat_path(&b0.path()[n0..d375], b"\x01");
          let p380 = zp::cat_path(b"\x01\x00\x01\x01", &p379);
          wz373.descend_to(&p380);
          wz373.set_val(());
          wz373.ascend((&p380).len());
          wz373.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res381 = s372;
    rt.leave();
    res381
}

fn r38(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d385 = b0.path().len();
    rt.enter();
    let mut s382 = zp::Space::new();
    {
      let mut wz383 = s382.write_zipper();
      for h384 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h384);
        let s386 = r32(rt, n0, a1, &mut *b0, b1);
        wz383.join_map_into(s386);
        b0.ascend_byte();
      }
      for h387 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h387);
        let s388 = r42(rt, d385 + 1, &mut *b0);
        wz383.join_map_into(s388);
        if !(b0.child_mask()).is_empty_mask() {
          let p389 = zp::cat_path(&b0.path()[n0..d385], b"\x01");
          let p390 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p389);
          wz383.descend_to(&p390);
          wz383.set_val(());
          wz383.ascend((&p390).len());
          wz383.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res391 = s382;
    rt.leave();
    res391
}

fn r39(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d395 = b0.path().len();
    rt.enter();
    let mut s392 = zp::Space::new();
    {
      let mut wz393 = s392.write_zipper();
      for h394 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h394);
        let s396 = r33(rt, n0, a1, &mut *b0, b1);
        wz393.join_map_into(s396);
        b0.ascend_byte();
      }
      for h397 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h397);
        let s398 = r43(rt, d395 + 1, &mut *b0);
        wz393.join_map_into(s398);
        if !(b0.child_mask()).is_empty_mask() {
          let p399 = zp::cat_path(&b0.path()[n0..d395], b"\x01");
          let p400 = zp::cat_path(b"\x01\x00\x00\x01\x01", &p399);
          wz393.descend_to(&p400);
          wz393.set_val(());
          wz393.ascend((&p400).len());
          wz393.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
    }
    let res401 = s392;
    rt.leave();
    res401
}

fn r40(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d405 = b0.path().len();
    rt.enter();
    let mut s402 = zp::Space::new();
    {
      let mut wz403 = s402.write_zipper();
      for h404 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h404);
        let s406 = r40(rt, n0, &mut *b0);
        wz403.join_map_into(s406);
        b0.ascend_byte();
      }
      for h407 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h407);
        let s408 = r44(rt, n0, &mut *b0);
        wz403.join_map_into(s408);
        b0.ascend_byte();
      }
    }
    let res409 = s402;
    rt.leave();
    res409
}

fn r41(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d413 = b0.path().len();
    rt.enter();
    let mut s410 = zp::Space::new();
    {
      let mut wz411 = s410.write_zipper();
      for h412 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h412);
        let s414 = r41(rt, n0, &mut *b0);
        wz411.join_map_into(s414);
        b0.ascend_byte();
      }
      for h415 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h415);
        let s416 = r45(rt, n0, &mut *b0);
        wz411.join_map_into(s416);
        b0.ascend_byte();
      }
    }
    let res417 = s410;
    rt.leave();
    res417
}

fn r42(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d421 = b0.path().len();
    rt.enter();
    let mut s418 = zp::Space::new();
    {
      let mut wz419 = s418.write_zipper();
      for h420 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h420);
        let s422 = r42(rt, n0, &mut *b0);
        wz419.join_map_into(s422);
        b0.ascend_byte();
      }
      for h423 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h423);
        let s424 = r46(rt, n0, &mut *b0);
        wz419.join_map_into(s424);
        b0.ascend_byte();
      }
    }
    let res425 = s418;
    rt.leave();
    res425
}

fn r43(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d429 = b0.path().len();
    rt.enter();
    let mut s426 = zp::Space::new();
    {
      let mut wz427 = s426.write_zipper();
      for h428 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h428);
        let s430 = r43(rt, n0, &mut *b0);
        wz427.join_map_into(s430);
        b0.ascend_byte();
      }
      for h431 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h431);
        let s432 = r47(rt, n0, &mut *b0);
        wz427.join_map_into(s432);
        b0.ascend_byte();
      }
    }
    let res433 = s426;
    rt.leave();
    res433
}

fn r44(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d437 = b0.path().len();
    rt.enter();
    let mut s434 = zp::Space::new();
    {
      let mut wz435 = s434.write_zipper();
      for h436 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h436);
        let s438 = r40(rt, n0, &mut *b0);
        wz435.join_map_into(s438);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p439 = zp::cat_path(&b0.path()[n0..d437], b"\x01");
        let p440 = zp::cat_path(b"\x01\x01", &p439);
        wz435.descend_to(&p440);
        wz435.set_val(());
        wz435.ascend((&p440).len());
      }
    }
    let res441 = s434;
    rt.leave();
    res441
}

fn r45(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d445 = b0.path().len();
    rt.enter();
    let mut s442 = zp::Space::new();
    {
      let mut wz443 = s442.write_zipper();
      for h444 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h444);
        let s446 = r41(rt, n0, &mut *b0);
        wz443.join_map_into(s446);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p447 = zp::cat_path(&b0.path()[n0..d445], b"\x01");
        let p448 = zp::cat_path(b"\x01\x01", &p447);
        wz443.descend_to(&p448);
        wz443.set_val(());
        wz443.ascend((&p448).len());
      }
    }
    let res449 = s442;
    rt.leave();
    res449
}

fn r46(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d453 = b0.path().len();
    rt.enter();
    let mut s450 = zp::Space::new();
    {
      let mut wz451 = s450.write_zipper();
      for h452 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h452);
        let s454 = r42(rt, n0, &mut *b0);
        wz451.join_map_into(s454);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p455 = zp::cat_path(&b0.path()[n0..d453], b"\x01");
        let p456 = zp::cat_path(b"\x01\x01", &p455);
        wz451.descend_to(&p456);
        wz451.set_val(());
        wz451.ascend((&p456).len());
      }
    }
    let res457 = s450;
    rt.leave();
    res457
}

fn r47(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d461 = b0.path().len();
    rt.enter();
    let mut s458 = zp::Space::new();
    {
      let mut wz459 = s458.write_zipper();
      for h460 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h460);
        let s462 = r43(rt, n0, &mut *b0);
        wz459.join_map_into(s462);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p463 = zp::cat_path(&b0.path()[n0..d461], b"\x01");
        let p464 = zp::cat_path(b"\x01\x00\x01\x01", &p463);
        wz459.descend_to(&p464);
        wz459.set_val(());
        wz459.ascend((&p464).len());
      }
    }
    let res465 = s458;
    rt.leave();
    res465
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = {
      let mut cur2 = L0.clone();
      let mut delta3 = cur2.clone();
      loop {
        rt.tick();
        let step4 = {
          let s5 = r0(rt, 0, &mut delta3.read_zipper());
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
  zp::Program { key: "e2b5c4b6e8ac6391e1a6", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
