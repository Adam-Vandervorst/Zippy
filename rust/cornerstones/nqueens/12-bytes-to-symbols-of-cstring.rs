// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key c76b32b7a780f832aeeb
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00" as &[u8], b"\x03\x00" as &[u8], b"\x04\x00" as &[u8], b"\x05\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x06\x00" as &[u8], b"\x03\x00\x07\x00" as &[u8], b"\x04\x00\x08\x00" as &[u8], b"\x05\x00\x09\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x04\x00" as &[u8], b"\x03\x00\x03\x00" as &[u8], b"\x04\x00\x02\x00" as &[u8], b"\x05\x00\x01\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x02\x00" as &[u8], b"\x02\x00\x03\x00" as &[u8], b"\x02\x00\x04\x00" as &[u8], b"\x02\x00\x05\x00" as &[u8], b"\x03\x00\x02\x00" as &[u8], b"\x03\x00\x03\x00" as &[u8], b"\x03\x00\x04\x00" as &[u8], b"\x03\x00\x05\x00" as &[u8], b"\x04\x00\x02\x00" as &[u8], b"\x04\x00\x03\x00" as &[u8], b"\x04\x00\x04\x00" as &[u8], b"\x04\x00\x05\x00" as &[u8], b"\x05\x00\x02\x00" as &[u8], b"\x05\x00\x03\x00" as &[u8], b"\x05\x00\x04\x00" as &[u8], b"\x05\x00\x05\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x05\x00" as &[u8], b"\x03\x00\x06\x00" as &[u8], b"\x04\x00\x07\x00" as &[u8], b"\x05\x00\x08\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x03\x00" as &[u8], b"\x03\x00\x02\x00" as &[u8], b"\x04\x00\x01\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x04\x00" as &[u8], b"\x03\x00\x05\x00" as &[u8], b"\x04\x00\x06\x00" as &[u8], b"\x05\x00\x07\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x02\x00" as &[u8], b"\x03\x00\x01\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x03\x00" as &[u8], b"\x03\x00\x04\x00" as &[u8], b"\x04\x00\x05\x00" as &[u8], b"\x05\x00\x06\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x01\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x02\x00\x03\x00" as &[u8], b"\x02\x00\x03\x00\x04\x00" as &[u8], b"\x02\x00\x04\x00\x05\x00" as &[u8], b"\x02\x00\x05\x00\x06\x00" as &[u8], b"\x03\x00\x02\x00\x04\x00" as &[u8], b"\x03\x00\x03\x00\x05\x00" as &[u8], b"\x03\x00\x04\x00\x06\x00" as &[u8], b"\x03\x00\x05\x00\x07\x00" as &[u8], b"\x04\x00\x02\x00\x05\x00" as &[u8], b"\x04\x00\x03\x00\x06\x00" as &[u8], b"\x04\x00\x04\x00\x07\x00" as &[u8], b"\x04\x00\x05\x00\x08\x00" as &[u8], b"\x05\x00\x02\x00\x06\x00" as &[u8], b"\x05\x00\x03\x00\x07\x00" as &[u8], b"\x05\x00\x04\x00\x08\x00" as &[u8], b"\x05\x00\x05\x00\x09\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x00\x02\x00\x01\x00" as &[u8], b"\x03\x00\x02\x00\x02\x00" as &[u8], b"\x03\x00\x03\x00\x01\x00" as &[u8], b"\x04\x00\x02\x00\x03\x00" as &[u8], b"\x04\x00\x03\x00\x02\x00" as &[u8], b"\x04\x00\x04\x00\x01\x00" as &[u8], b"\x05\x00\x02\x00\x04\x00" as &[u8], b"\x05\x00\x03\x00\x03\x00" as &[u8], b"\x05\x00\x04\x00\x02\x00" as &[u8], b"\x05\x00\x05\x00\x01\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d8 = b0.path().len();
    rt.enter();
    let mut z10 = L0.read_zipper();
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      for h7 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h7);
        let p9 = zp::cat_path(&b0.path()[n0..d8], b"\x00");
        let s11 = r4(rt, d8 + 1, &p9, &mut *b0, &mut z10, &L1, &L2, &L3);
        wz6.join_map_into(s11);
        b0.ascend_byte();
      }
      for h12 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h12);
        let s13 = r0(rt, n0, &mut *b0);
        wz6.join_map_into(s13);
        b0.ascend_byte();
      }
    }
    let res14 = s5;
    rt.leave();
    res14
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d18 = b0.path().len();
    rt.enter();
    let mut z20 = L0.read_zipper();
    let mut s15 = zp::Space::new();
    {
      let mut wz16 = s15.write_zipper();
      for h17 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h17);
        let p19 = zp::cat_path(&b0.path()[n0..d18], b"\x00");
        let s21 = r5(rt, d18 + 1, &p19, &mut *b0, &mut z20, &L4, &L5, &L3);
        wz16.join_map_into(s21);
        b0.ascend_byte();
      }
      for h22 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h22);
        let s23 = r1(rt, n0, &mut *b0);
        wz16.join_map_into(s23);
        b0.ascend_byte();
      }
    }
    let res24 = s15;
    rt.leave();
    res24
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d28 = b0.path().len();
    rt.enter();
    let mut z33 = L0.read_zipper();
    let mut s25 = zp::Space::new();
    {
      let mut wz26 = s25.write_zipper();
      for h27 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h27);
        let p29 = zp::cat_path(&b0.path()[n0..d28], b"\x00");
        b0.descend_to(b"\x03\x00");
        let s30 = b0.make_map();
        b0.ascend(2);
        let s31 = zp::sub(&L0, &s30);
        let s32 = b0.make_map();
        let s34 = r6(rt, 0, &p29, &mut s31.read_zipper(), &s32, &mut z33, &L6, &L7, &L3);
        wz26.join_map_into(s34);
        b0.ascend_byte();
      }
      for h35 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h35);
        let s36 = r2(rt, n0, &mut *b0);
        wz26.join_map_into(s36);
        b0.ascend_byte();
      }
    }
    let res37 = s25;
    rt.leave();
    res37
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d41 = b0.path().len();
    rt.enter();
    let mut s38 = zp::Space::new();
    {
      let mut wz39 = s38.write_zipper();
      for h40 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h40);
        let s42 = r3(rt, n0, &mut *b0);
        wz39.join_map_into(s42);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p43 = zp::cat_path(&b0.path()[n0..d41], b"\x00");
        wz39.descend_to(&p43);
        let s44 = zp::unwrap(&L10, &p43);
        let s45 = zp::unwrap(&L11, &p43);
        let s46 = r7(rt, 0, b"\x02\x00", &p43, &mut L0.read_zipper(), &L8, &L9, &s44, &s45);
        let s47 = zp::inter(&s46, &L3);
        wz39.join_map_into(s47);
        wz39.ascend((&p43).len());
      }
    }
    let res48 = s38;
    rt.leave();
    res48
}

fn r4(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d52 = b0.path().len();
    rt.enter();
    let mut s49 = zp::Space::new();
    {
      let mut wz50 = s49.write_zipper();
      for h51 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h51);
        let p53 = zp::cat_path(&b0.path()[n0..d52], b"\x00");
        let s54 = r8(rt, d52 + 1, a1, &p53, &mut *b0, &mut *b1, b2, b3, b4);
        wz50.join_map_into(s54);
        b0.ascend_byte();
      }
      for h55 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h55);
        let s56 = r4(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz50.join_map_into(s56);
        b0.ascend_byte();
      }
    }
    let res57 = s49;
    rt.leave();
    res57
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d61 = b0.path().len();
    rt.enter();
    let mut s58 = zp::Space::new();
    {
      let mut wz59 = s58.write_zipper();
      for h60 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h60);
        let p62 = zp::cat_path(&b0.path()[n0..d61], b"\x00");
        b0.descend_to(b"\x04\x00");
        let s63 = b0.make_map();
        b0.ascend(2);
        let s64 = zp::sub(&L0, &s63);
        let s65 = b0.make_map();
        let s66 = r9(rt, 0, a1, &p62, &mut s64.read_zipper(), &s65, &mut *b1, b2, b3, b4);
        wz59.join_map_into(s66);
        b0.ascend_byte();
      }
      for h67 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h67);
        let s68 = r5(rt, n0, a1, &mut *b0, &mut *b1, b2, b3, b4);
        wz59.join_map_into(s68);
        b0.ascend_byte();
      }
    }
    let res69 = s58;
    rt.leave();
    res69
}

fn r6(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d73 = b0.path().len();
    let d79 = b2.path().len();
    rt.enter();
    let mut s70 = zp::Space::new();
    {
      let mut wz71 = s70.write_zipper();
      for h72 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h72);
        let s74 = r6(rt, n0, a1, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz71.join_map_into(s74);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p75 = zp::cat_path(&b0.path()[n0..d73], b"\x00");
        let p76 = zp::cat_path(&p75, a1);
        wz71.descend_to(&p76);
        let s77 = zp::unwrap(&L10, &p75);
        let s78 = zp::unwrap(&L11, &p75);
        let s80 = r7(rt, d79, b"\x03\x00", &p75, &mut *b2, b3, b4, &s77, &s78);
        let s81 = zp::inter(&s80, b5);
        wz71.join_map_into(s81);
        wz71.join_map_into(b1.clone());
        wz71.ascend((&p76).len());
      }
    }
    let res82 = s70;
    rt.leave();
    res82
}

fn r7(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d86 = b0.path().len();
    rt.enter();
    let mut s83 = zp::Space::new();
    {
      let mut wz84 = s83.write_zipper();
      for h85 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h85);
        let s87 = r7(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4);
        wz84.join_map_into(s87);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        wz84.descend_to(a1);
        let p88 = zp::cat_path(&b0.path()[n0..d86], b"\x00");
        wz84.descend_to(&p88);
        wz84.set_val(());
        wz84.ascend((&p88).len());
        wz84.ascend((a1).len());
        wz84.descend_to(&p88);
        wz84.descend_to(a2);
        wz84.set_val(());
        wz84.ascend((a2).len());
        wz84.ascend((&p88).len());
        let mut s89 = zp::Space::new();
        {
          let mut wz90 = s89.write_zipper();
          {
            let mut rz91 = b1.read_zipper();
            rz91.descend_to(&p88);
            wz90.join_into(&rz91);
          }
          {
            let mut rz92 = b2.read_zipper();
            rz92.descend_to(&p88);
            wz90.join_into(&rz92);
          }
        }
        let mut s93 = zp::Space::new();
        {
          let mut wz94 = s93.write_zipper();
          {
            let mut rz95 = b3.read_zipper();
            rz95.descend_to(&p88);
            wz94.join_into(&rz95);
          }
          {
            let mut rz96 = b4.read_zipper();
            rz96.descend_to(&p88);
            wz94.join_into(&rz96);
          }
        }
        zp::cat_into(&mut wz84, &s89, &s93);
      }
    }
    let res97 = s83;
    rt.leave();
    res97
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    let d101 = b0.path().len();
    rt.enter();
    let mut s98 = zp::Space::new();
    {
      let mut wz99 = s98.write_zipper();
      for h100 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h100);
        let p102 = zp::cat_path(&b0.path()[n0..d101], b"\x00");
        b0.descend_to(b"\x05\x00");
        let s103 = b0.make_map();
        b0.ascend(2);
        let s104 = zp::sub(&L0, &s103);
        let s105 = b0.make_map();
        let s106 = r10(rt, 0, a1, a2, &p102, &mut s104.read_zipper(), &s105, &mut *b1, b2, b3, b4);
        wz99.join_map_into(s106);
        b0.ascend_byte();
      }
      for h107 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h107);
        let s108 = r8(rt, n0, a1, a2, &mut *b0, &mut *b1, b2, b3, b4);
        wz99.join_map_into(s108);
        b0.ascend_byte();
      }
    }
    let res109 = s98;
    rt.leave();
    res109
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d113 = b0.path().len();
    let d120 = b2.path().len();
    rt.enter();
    let mut s110 = zp::Space::new();
    {
      let mut wz111 = s110.write_zipper();
      for h112 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h112);
        let s114 = r9(rt, n0, a1, a2, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz111.join_map_into(s114);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p115 = zp::cat_path(&b0.path()[n0..d113], b"\x00");
        let p116 = zp::cat_path(a1, a2);
        let p117 = zp::cat_path(&p115, &p116);
        wz111.descend_to(&p117);
        let s118 = zp::unwrap(&L10, &p115);
        let s119 = zp::unwrap(&L11, &p115);
        let s121 = r7(rt, d120, b"\x04\x00", &p115, &mut *b2, b3, b4, &s118, &s119);
        let s122 = zp::inter(&s121, b5);
        wz111.join_map_into(s122);
        wz111.join_map_into(b1.clone());
        wz111.ascend((&p117).len());
      }
    }
    let res123 = s110;
    rt.leave();
    res123
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &mut zp::Rz<'_>, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space) -> zp::Space {
    let d127 = b0.path().len();
    let d135 = b2.path().len();
    rt.enter();
    let mut s124 = zp::Space::new();
    {
      let mut wz125 = s124.write_zipper();
      for h126 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h126);
        let s128 = r10(rt, n0, a1, a2, a3, &mut *b0, b1, &mut *b2, b3, b4, b5);
        wz125.join_map_into(s128);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p129 = zp::cat_path(&b0.path()[n0..d127], b"\x00");
        let p130 = zp::cat_path(a1, a2);
        let p131 = zp::cat_path(&p130, a3);
        let p132 = zp::cat_path(&p129, &p131);
        wz125.descend_to(&p132);
        let s133 = zp::unwrap(&L10, &p129);
        let s134 = zp::unwrap(&L11, &p129);
        let s136 = r7(rt, d135, b"\x05\x00", &p129, &mut *b2, b3, b4, &s133, &s134);
        let s137 = zp::inter(&s136, b5);
        wz125.join_map_into(s137);
        wz125.join_map_into(b1.clone());
        wz125.ascend((&p132).len());
      }
    }
    let res138 = s124;
    rt.leave();
    res138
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
  zp::Program { key: "c76b32b7a780f832aeeb", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
