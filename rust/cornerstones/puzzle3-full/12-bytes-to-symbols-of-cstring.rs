// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key c41ae79e487b5c6caac3
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x01\x00\x02\x00\x03\x00\x04\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x01\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x02\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x03\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x04\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x01\x00\x06\x02\x00\x06\x01\x00\x06\x02\x00" as &[u8], b"\x06\x01\x00\x06\x02\x00\x06\x02\x00\x06\x01\x00" as &[u8], b"\x06\x01\x00\x06\x03\x00\x06\x01\x00\x06\x03\x00" as &[u8], b"\x06\x01\x00\x06\x03\x00\x06\x03\x00\x06\x01\x00" as &[u8], b"\x06\x02\x00\x06\x01\x00\x06\x01\x00\x06\x02\x00" as &[u8], b"\x06\x02\x00\x06\x01\x00\x06\x02\x00\x06\x01\x00" as &[u8], b"\x06\x02\x00\x06\x04\x00\x06\x02\x00\x06\x04\x00" as &[u8], b"\x06\x02\x00\x06\x04\x00\x06\x04\x00\x06\x02\x00" as &[u8], b"\x06\x03\x00\x06\x01\x00\x06\x01\x00\x06\x03\x00" as &[u8], b"\x06\x03\x00\x06\x01\x00\x06\x03\x00\x06\x01\x00" as &[u8], b"\x06\x03\x00\x06\x04\x00\x06\x03\x00\x06\x04\x00" as &[u8], b"\x06\x03\x00\x06\x04\x00\x06\x04\x00\x06\x03\x00" as &[u8], b"\x06\x04\x00\x06\x02\x00\x06\x02\x00\x06\x04\x00" as &[u8], b"\x06\x04\x00\x06\x02\x00\x06\x04\x00\x06\x02\x00" as &[u8], b"\x06\x04\x00\x06\x03\x00\x06\x03\x00\x06\x04\x00" as &[u8], b"\x06\x04\x00\x06\x03\x00\x06\x04\x00\x06\x03\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x01\x00\x06\x01\x00" as &[u8], b"\x06\x02\x00\x06\x02\x00" as &[u8], b"\x06\x03\x00\x06\x03\x00" as &[u8], b"\x06\x04\x00\x06\x04\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x01\x00\x05\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x02\x00\x05\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x03\x00\x05\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x04\x00\x05\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d10 = b0.path().len();
    rt.enter();
    let mut z21 = L5.read_zipper();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      for h9 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h9);
        let p11 = zp::cat_path(&b0.path()[n0..d10], b"\x00");
        let s12 = zp::single(&p11);
        let s13 = zp::inter(&s12, &L1);
        let s14 = r2(rt, &mut s13.read_zipper());
        let s15 = zp::inter(&s12, &L2);
        let s16 = r2(rt, &mut s15.read_zipper());
        let s17 = zp::inter(&s12, &L3);
        let s18 = r2(rt, &mut s17.read_zipper());
        let s19 = zp::inter(&s12, &L4);
        let s20 = r2(rt, &mut s19.read_zipper());
        let s22 = r3(rt, 0, &mut z21);
        let s23 = r1(rt, d10 + 1, &p11, &mut *b0, &s14, &s16, &s18, &s20, &mut { let mut z = s22.read_zipper(); z.descend_to(&p11); z }, &mut s22.read_zipper());
        wz8.join_map_into(s23);
        b0.ascend_byte();
      }
      for h24 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h24);
        let s25 = r0(rt, n0, &mut *b0);
        wz8.join_map_into(s25);
        b0.ascend_byte();
      }
    }
    let res26 = s7;
    rt.leave();
    res26
}

fn r1(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d30 = b0.path().len();
    rt.enter();
    let mut s27 = zp::Space::new();
    {
      let mut wz28 = s27.write_zipper();
      for h29 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h29);
        let p31 = zp::cat_path(&b0.path()[n0..d30], b"\x00");
        let s32 = r4(rt, d30 + 1, &p31, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz28.join_map_into(s32);
        b0.ascend_byte();
      }
      for h33 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h33);
        let s34 = r1(rt, n0, a1, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz28.join_map_into(s34);
        b0.ascend_byte();
      }
    }
    let res35 = s27;
    rt.leave();
    res35
}

fn r2(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s36 = zp::Space::new();
    {
      let mut wz37 = s36.write_zipper();
      for h38 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h38);
        wz37.join_into(&*b0);
        b0.ascend_byte();
      }
      for h39 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h39);
        let s40 = r2(rt, &mut *b0);
        wz37.join_map_into(s40);
        b0.ascend_byte();
      }
    }
    let res41 = s36;
    rt.leave();
    res41
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d45 = b0.path().len();
    rt.enter();
    let mut s42 = zp::Space::new();
    {
      let mut wz43 = s42.write_zipper();
      for h44 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h44);
        let p46 = zp::cat_path(&b0.path()[n0..d45], b"\x00");
        let s47 = r5(rt, d45 + 1, &p46, &mut *b0);
        wz43.join_map_into(s47);
        b0.ascend_byte();
      }
      for h48 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h48);
        let s49 = r3(rt, n0, &mut *b0);
        wz43.join_map_into(s49);
        b0.ascend_byte();
      }
    }
    let res50 = s42;
    rt.leave();
    res50
}

fn r4(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d54 = b0.path().len();
    rt.enter();
    let mut s51 = zp::Space::new();
    {
      let mut wz52 = s51.write_zipper();
      for h53 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h53);
        let p55 = zp::cat_path(&b0.path()[n0..d54], b"\x00");
        let s56 = r6(rt, d54 + 1, a1, &p55, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz52.join_map_into(s56);
        b0.ascend_byte();
      }
      for h57 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h57);
        let s58 = r4(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz52.join_map_into(s58);
        b0.ascend_byte();
      }
    }
    let res59 = s51;
    rt.leave();
    res59
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d63 = b0.path().len();
    rt.enter();
    let mut s60 = zp::Space::new();
    {
      let mut wz61 = s60.write_zipper();
      for h62 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h62);
        let p64 = zp::cat_path(&b0.path()[n0..d63], b"\x00");
        let p65 = zp::cat_path(a1, &p64);
        wz61.descend_to(&p65);
        let s66 = r7(rt, d63 + 1, &mut *b0);
        let s67 = zp::raf(&L6, &s66);
        wz61.join_map_into(s67);
        wz61.join_into(&*b0);
        wz61.ascend((&p65).len());
        b0.ascend_byte();
      }
      for h68 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h68);
        let s69 = r5(rt, n0, a1, &mut *b0);
        wz61.join_map_into(s69);
        b0.ascend_byte();
      }
    }
    let res70 = s60;
    rt.leave();
    res70
}

fn r6(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>) -> zp::Space {
    let d74 = b0.path().len();
    rt.enter();
    let mut s71 = zp::Space::new();
    {
      let mut wz72 = s71.write_zipper();
      for h73 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h73);
        let s75 = r6(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, &mut *b5, &mut *b6);
        wz72.join_map_into(s75);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p76 = zp::cat_path(a1, a2);
        let p77 = zp::cat_path(&b0.path()[n0..d74], b"\x00");
        let p78 = zp::cat_path(&p76, &p77);
        let s79 = zp::single(&p78);
        let s80 = r10(rt, 0, &mut s79.read_zipper());
        let s81 = zp::cat(b1, &s80);
        let s82 = r11(rt, 0, &mut s79.read_zipper());
        let s83 = zp::cat(b2, &s82);
        let s84 = r12(rt, 0, &mut s79.read_zipper());
        let s85 = zp::cat(b3, &s84);
        let s86 = r13(rt, 0, &mut s79.read_zipper());
        let s87 = zp::cat(b4, &s86);
        let mut s88 = s81.clone();
        zp::grow(&mut s88, s83.clone());
        zp::grow(&mut s88, s85.clone());
        zp::grow(&mut s88, s87.clone());
        let s89 = r9(rt, 0, a3, &mut s88.read_zipper(), &mut *b5);
        let s90 = r8(rt, 0, a3, &mut s89.read_zipper(), &mut *b6);
        wz72.join_map_into(s90);
      }
    }
    let res91 = s71;
    rt.leave();
    res91
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d95 = b0.path().len();
    rt.enter();
    let mut s92 = zp::Space::new();
    {
      let mut wz93 = s92.write_zipper();
      for h94 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h94);
        let s96 = r7(rt, n0, &mut *b0);
        wz93.join_map_into(s96);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p97 = zp::cat_path(&b0.path()[n0..d95], b"\x00");
        wz93.descend_to(&p97);
        wz93.set_val(());
        wz93.ascend((&p97).len());
      }
    }
    let res98 = s92;
    rt.leave();
    res98
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d102 = b0.path().len();
    rt.enter();
    let mut s99 = zp::Space::new();
    {
      let mut wz100 = s99.write_zipper();
      for h101 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h101);
        let p103 = zp::cat_path(&b0.path()[n0..d102], b"\x00");
        let p104 = zp::cat_path(a1, &p103);
        let p105 = zp::cat_path(&p104, a1);
        let s106 = b0.make_map();
        b0.descend_to(b"\x06\x02\x00");
        let s107 = b0.make_map();
        b0.ascend(3);
        b0.descend_to(b"\x06\x03\x00");
        let s108 = b0.make_map();
        b0.ascend(3);
        let s109 = zp::cat(&s107, &s108);
        b0.descend_to(b"\x06\x04\x00");
        let s110 = b0.make_map();
        b0.ascend(3);
        let s111 = zp::cat(&s109, &s110);
        b0.descend_to(b"\x06\x01\x00");
        let s112 = b0.make_map();
        b0.ascend(3);
        let s113 = zp::cat(&s112, &s108);
        let s114 = zp::cat(&s113, &s110);
        let s115 = zp::cat(&s112, &s107);
        let s116 = zp::cat(&s115, &s110);
        let s117 = zp::cat(&s115, &s108);
        b1.descend_to(&p105);
        let s118 = r14(rt, b"", &mut *b1, &s106, &s111, &s114, &s116, &s117);
        b1.ascend((&p105).len());
        wz100.join_map_into(s118);
        b0.ascend_byte();
      }
      for h119 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h119);
        let s120 = r8(rt, n0, a1, &mut *b0, &mut *b1);
        wz100.join_map_into(s120);
        b0.ascend_byte();
      }
    }
    let res121 = s99;
    rt.leave();
    res121
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d125 = b0.path().len();
    let d128 = b1.path().len();
    rt.enter();
    let p127 = zp::cat_path(&b0.path()[n0..d125], b"\x00");
    let s129 = r15(rt, d128, &p127, &mut *b1);
    let mut s130 = zp::Space::new();
    {
      let mut wz131 = s130.write_zipper();
      for h132 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h132);
        wz131.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let mut s122 = zp::Space::new();
    {
      let mut wz123 = s122.write_zipper();
      for h124 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h124);
        let s126 = r9(rt, n0, a1, &mut *b0, &mut *b1);
        wz123.join_map_into(s126);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz123, &s129, &s130);
    }
    let res133 = s122;
    rt.leave();
    res133
}

fn r10(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d137 = b0.path().len();
    rt.enter();
    let mut s134 = zp::Space::new();
    {
      let mut wz135 = s134.write_zipper();
      for h136 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h136);
        let p138 = zp::cat_path(&b0.path()[n0..d137], b"\x00");
        let p141 = zp::cat_path(b"\x06\x02\x00", &p138);
        let mut s139 = zp::Space::new();
        {
          let mut wz140 = s139.write_zipper();
          wz140.descend_to(&p141);
          wz140.set_val(());
          wz140.ascend((&p141).len());
          wz140.join_map_into(L7.clone());
        }
        let s142 = r16(rt, d137 + 1, &p138, &mut *b0, &s139);
        wz135.join_map_into(s142);
        b0.ascend_byte();
      }
      for h143 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h143);
        let s144 = r10(rt, n0, &mut *b0);
        wz135.join_map_into(s144);
        b0.ascend_byte();
      }
    }
    let res145 = s134;
    rt.leave();
    res145
}

fn r11(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d149 = b0.path().len();
    rt.enter();
    let mut s146 = zp::Space::new();
    {
      let mut wz147 = s146.write_zipper();
      for h148 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h148);
        let p150 = zp::cat_path(&b0.path()[n0..d149], b"\x00");
        let p153 = zp::cat_path(b"\x06\x01\x00", &p150);
        let mut s151 = zp::Space::new();
        {
          let mut wz152 = s151.write_zipper();
          wz152.descend_to(&p153);
          wz152.set_val(());
          wz152.ascend((&p153).len());
          wz152.join_map_into(L8.clone());
        }
        let s154 = r17(rt, d149 + 1, &p150, &mut *b0, &s151);
        wz147.join_map_into(s154);
        b0.ascend_byte();
      }
      for h155 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h155);
        let s156 = r11(rt, n0, &mut *b0);
        wz147.join_map_into(s156);
        b0.ascend_byte();
      }
    }
    let res157 = s146;
    rt.leave();
    res157
}

fn r12(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d161 = b0.path().len();
    rt.enter();
    let mut s158 = zp::Space::new();
    {
      let mut wz159 = s158.write_zipper();
      for h160 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h160);
        let p162 = zp::cat_path(&b0.path()[n0..d161], b"\x00");
        let p165 = zp::cat_path(b"\x06\x01\x00", &p162);
        let mut s163 = zp::Space::new();
        {
          let mut wz164 = s163.write_zipper();
          wz164.descend_to(&p165);
          wz164.set_val(());
          wz164.ascend((&p165).len());
          wz164.join_map_into(L9.clone());
        }
        let s166 = r18(rt, d161 + 1, &p162, &mut *b0, &s163);
        wz159.join_map_into(s166);
        b0.ascend_byte();
      }
      for h167 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h167);
        let s168 = r12(rt, n0, &mut *b0);
        wz159.join_map_into(s168);
        b0.ascend_byte();
      }
    }
    let res169 = s158;
    rt.leave();
    res169
}

fn r13(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d173 = b0.path().len();
    rt.enter();
    let mut s170 = zp::Space::new();
    {
      let mut wz171 = s170.write_zipper();
      for h172 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h172);
        let p174 = zp::cat_path(&b0.path()[n0..d173], b"\x00");
        let p177 = zp::cat_path(b"\x06\x01\x00", &p174);
        let mut s175 = zp::Space::new();
        {
          let mut wz176 = s175.write_zipper();
          wz176.descend_to(&p177);
          wz176.set_val(());
          wz176.ascend((&p177).len());
          wz176.join_map_into(L10.clone());
        }
        let s178 = r19(rt, d173 + 1, &p174, &mut *b0, &s175);
        wz171.join_map_into(s178);
        b0.ascend_byte();
      }
      for h179 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h179);
        let s180 = r13(rt, n0, &mut *b0);
        wz171.join_map_into(s180);
        b0.ascend_byte();
      }
    }
    let res181 = s170;
    rt.leave();
    res181
}

fn r14(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s182 = zp::Space::new();
    {
      let mut wz183 = s182.write_zipper();
      for h184 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h184);
        let hp185 = [h184];
        let p186 = zp::cat_path(a0, &hp185);
        let s187 = r14(rt, &p186, &mut *b0, b1, b2, b3, b4, b5);
        wz183.join_map_into(s187);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p188 = zp::cat_path(a0, b"\x00");
        let s189 = zp::single(&p188);
        let s190 = zp::inter(&s189, &L1);
        zp::cat_into(&mut wz183, &s190, b2);
        let s191 = zp::inter(&s189, &L2);
        zp::cat_into(&mut wz183, &s191, b3);
        let s192 = zp::inter(&s189, &L3);
        zp::cat_into(&mut wz183, &s192, b4);
        let s193 = zp::inter(&s189, &L4);
        zp::cat_into(&mut wz183, &s193, b5);
      }
    }
    let res194 = s182;
    rt.leave();
    res194
}

fn r15(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d198 = b0.path().len();
    rt.enter();
    let mut s195 = zp::Space::new();
    {
      let mut wz196 = s195.write_zipper();
      for h197 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h197);
        let p199 = zp::cat_path(&b0.path()[n0..d198], b"\x00");
        wz196.descend_to(&p199);
        b0.descend_to(a1);
        wz196.join_into(&*b0);
        b0.ascend((a1).len());
        wz196.ascend((&p199).len());
        b0.ascend_byte();
      }
      for h200 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h200);
        let s201 = r15(rt, n0, a1, &mut *b0);
        wz196.join_map_into(s201);
        b0.ascend_byte();
      }
    }
    let res202 = s195;
    rt.leave();
    res202
}

fn r16(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d206 = b0.path().len();
    rt.enter();
    let mut s203 = zp::Space::new();
    {
      let mut wz204 = s203.write_zipper();
      for h205 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h205);
        let s207 = r20(rt, d206 + 1, &mut *b0);
        wz204.join_map_into(s207);
        if !(b0.child_mask()).is_empty_mask() {
          let p208 = zp::cat_path(&b0.path()[n0..d206], b"\x00");
          let p209 = zp::cat_path(b"\x06\x03\x00", &p208);
          wz204.descend_to(&p209);
          wz204.set_val(());
          wz204.ascend((&p209).len());
          wz204.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h210 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h210);
        let s211 = r16(rt, n0, a1, &mut *b0, b1);
        wz204.join_map_into(s211);
        b0.ascend_byte();
      }
    }
    let res212 = s203;
    rt.leave();
    res212
}

fn r17(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d216 = b0.path().len();
    rt.enter();
    let mut s213 = zp::Space::new();
    {
      let mut wz214 = s213.write_zipper();
      for h215 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h215);
        let s217 = r21(rt, d216 + 1, &mut *b0);
        wz214.join_map_into(s217);
        if !(b0.child_mask()).is_empty_mask() {
          let p218 = zp::cat_path(&b0.path()[n0..d216], b"\x00");
          let p219 = zp::cat_path(b"\x06\x03\x00", &p218);
          wz214.descend_to(&p219);
          wz214.set_val(());
          wz214.ascend((&p219).len());
          wz214.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h220 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h220);
        let s221 = r17(rt, n0, a1, &mut *b0, b1);
        wz214.join_map_into(s221);
        b0.ascend_byte();
      }
    }
    let res222 = s213;
    rt.leave();
    res222
}

fn r18(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d226 = b0.path().len();
    rt.enter();
    let mut s223 = zp::Space::new();
    {
      let mut wz224 = s223.write_zipper();
      for h225 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h225);
        let s227 = r22(rt, d226 + 1, &mut *b0);
        wz224.join_map_into(s227);
        if !(b0.child_mask()).is_empty_mask() {
          let p228 = zp::cat_path(&b0.path()[n0..d226], b"\x00");
          let p229 = zp::cat_path(b"\x06\x02\x00", &p228);
          wz224.descend_to(&p229);
          wz224.set_val(());
          wz224.ascend((&p229).len());
          wz224.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h230 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h230);
        let s231 = r18(rt, n0, a1, &mut *b0, b1);
        wz224.join_map_into(s231);
        b0.ascend_byte();
      }
    }
    let res232 = s223;
    rt.leave();
    res232
}

fn r19(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d236 = b0.path().len();
    rt.enter();
    let mut s233 = zp::Space::new();
    {
      let mut wz234 = s233.write_zipper();
      for h235 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h235);
        let s237 = r23(rt, d236 + 1, &mut *b0);
        wz234.join_map_into(s237);
        if !(b0.child_mask()).is_empty_mask() {
          let p238 = zp::cat_path(&b0.path()[n0..d236], b"\x00");
          let p239 = zp::cat_path(b"\x06\x02\x00", &p238);
          wz234.descend_to(&p239);
          wz234.set_val(());
          wz234.ascend((&p239).len());
          wz234.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h240 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h240);
        let s241 = r19(rt, n0, a1, &mut *b0, b1);
        wz234.join_map_into(s241);
        b0.ascend_byte();
      }
    }
    let res242 = s233;
    rt.leave();
    res242
}

fn r20(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d246 = b0.path().len();
    rt.enter();
    let mut s243 = zp::Space::new();
    {
      let mut wz244 = s243.write_zipper();
      for h245 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h245);
        let s247 = r20(rt, n0, &mut *b0);
        wz244.join_map_into(s247);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p248 = zp::cat_path(&b0.path()[n0..d246], b"\x00");
        let p249 = zp::cat_path(b"\x06\x04\x00", &p248);
        wz244.descend_to(&p249);
        wz244.set_val(());
        wz244.ascend((&p249).len());
      }
    }
    let res250 = s243;
    rt.leave();
    res250
}

fn r21(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d254 = b0.path().len();
    rt.enter();
    let mut s251 = zp::Space::new();
    {
      let mut wz252 = s251.write_zipper();
      for h253 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h253);
        let s255 = r21(rt, n0, &mut *b0);
        wz252.join_map_into(s255);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p256 = zp::cat_path(&b0.path()[n0..d254], b"\x00");
        let p257 = zp::cat_path(b"\x06\x04\x00", &p256);
        wz252.descend_to(&p257);
        wz252.set_val(());
        wz252.ascend((&p257).len());
      }
    }
    let res258 = s251;
    rt.leave();
    res258
}

fn r22(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d262 = b0.path().len();
    rt.enter();
    let mut s259 = zp::Space::new();
    {
      let mut wz260 = s259.write_zipper();
      for h261 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h261);
        let s263 = r22(rt, n0, &mut *b0);
        wz260.join_map_into(s263);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p264 = zp::cat_path(&b0.path()[n0..d262], b"\x00");
        let p265 = zp::cat_path(b"\x06\x04\x00", &p264);
        wz260.descend_to(&p265);
        wz260.set_val(());
        wz260.ascend((&p265).len());
      }
    }
    let res266 = s259;
    rt.leave();
    res266
}

fn r23(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d270 = b0.path().len();
    rt.enter();
    let mut s267 = zp::Space::new();
    {
      let mut wz268 = s267.write_zipper();
      for h269 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h269);
        let s271 = r23(rt, n0, &mut *b0);
        wz268.join_map_into(s271);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p272 = zp::cat_path(&b0.path()[n0..d270], b"\x00");
        let p273 = zp::cat_path(b"\x06\x03\x00", &p272);
        wz268.descend_to(&p273);
        wz268.set_val(());
        wz268.ascend((&p273).len());
      }
    }
    let res274 = s267;
    rt.leave();
    res274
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
  zp::Program { key: "c41ae79e487b5c6caac3", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
