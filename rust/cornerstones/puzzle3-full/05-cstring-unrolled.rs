// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 42ad937e4712473d4ae8
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x30\x00\x31\x00\x32\x00\x33\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x30\x00\x63\x31\x00\x63\x30\x00\x63\x31\x00" as &[u8], b"\x63\x30\x00\x63\x31\x00\x63\x31\x00\x63\x30\x00" as &[u8], b"\x63\x30\x00\x63\x32\x00\x63\x30\x00\x63\x32\x00" as &[u8], b"\x63\x30\x00\x63\x32\x00\x63\x32\x00\x63\x30\x00" as &[u8], b"\x63\x31\x00\x63\x30\x00\x63\x30\x00\x63\x31\x00" as &[u8], b"\x63\x31\x00\x63\x30\x00\x63\x31\x00\x63\x30\x00" as &[u8], b"\x63\x31\x00\x63\x33\x00\x63\x31\x00\x63\x33\x00" as &[u8], b"\x63\x31\x00\x63\x33\x00\x63\x33\x00\x63\x31\x00" as &[u8], b"\x63\x32\x00\x63\x30\x00\x63\x30\x00\x63\x32\x00" as &[u8], b"\x63\x32\x00\x63\x30\x00\x63\x32\x00\x63\x30\x00" as &[u8], b"\x63\x32\x00\x63\x33\x00\x63\x32\x00\x63\x33\x00" as &[u8], b"\x63\x32\x00\x63\x33\x00\x63\x33\x00\x63\x32\x00" as &[u8], b"\x63\x33\x00\x63\x31\x00\x63\x31\x00\x63\x33\x00" as &[u8], b"\x63\x33\x00\x63\x31\x00\x63\x33\x00\x63\x31\x00" as &[u8], b"\x63\x33\x00\x63\x32\x00\x63\x32\x00\x63\x33\x00" as &[u8], b"\x63\x33\x00\x63\x32\x00\x63\x33\x00\x63\x32\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x30\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x31\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x32\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x33\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x30\x00\x63\x30\x00" as &[u8], b"\x63\x31\x00\x63\x31\x00" as &[u8], b"\x63\x32\x00\x63\x32\x00" as &[u8], b"\x63\x33\x00\x63\x33\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x33\x00\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x30\x00\x5f\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x32\x00\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x31\x00\x5f\x00" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x32\x00\x5f\x00" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x31\x00\x00" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x63\x33\x00\x5f\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d62 = b0.path().len();
    rt.enter();
    let lz64 = std::cell::OnceCell::<zp::Space>::new();
    let mk65 = |rt: &mut zp::Rt| -> zp::Space {
      let s68 = zp::single(a1);
      let s69 = zp::inter(&s68, &L2);
      let mut s66 = zp::Space::new();
      {
        let mut wz67 = s66.write_zipper();
        {
          let mut rz70 = s69.read_zipper();
          for h71 in (rz70.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz70.descend_to_byte(h71);
            wz67.join_into(&rz70);
            rz70.ascend_byte();
          }
        }
        {
          let mut rz72 = s69.read_zipper();
          for h73 in (rz72.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz72.descend_to_byte(h73);
            for h74 in (rz72.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz72.descend_to_byte(h74);
              wz67.join_into(&rz72);
              rz72.ascend_byte();
            }
            for h75 in (rz72.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz72.descend_to_byte(h75);
              for h76 in (rz72.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz72.descend_to_byte(h76);
                wz67.join_into(&rz72);
                rz72.ascend_byte();
              }
              rz72.ascend_byte();
            }
            rz72.ascend_byte();
          }
        }
      }
      s66
    };
    let lz78 = std::cell::OnceCell::<zp::Space>::new();
    let mk79 = |rt: &mut zp::Rt| -> zp::Space {
      let s82 = zp::single(a1);
      let s83 = zp::inter(&s82, &L3);
      let mut s80 = zp::Space::new();
      {
        let mut wz81 = s80.write_zipper();
        {
          let mut rz84 = s83.read_zipper();
          for h85 in (rz84.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz84.descend_to_byte(h85);
            wz81.join_into(&rz84);
            rz84.ascend_byte();
          }
        }
        {
          let mut rz86 = s83.read_zipper();
          for h87 in (rz86.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz86.descend_to_byte(h87);
            for h88 in (rz86.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz86.descend_to_byte(h88);
              wz81.join_into(&rz86);
              rz86.ascend_byte();
            }
            for h89 in (rz86.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz86.descend_to_byte(h89);
              for h90 in (rz86.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz86.descend_to_byte(h90);
                wz81.join_into(&rz86);
                rz86.ascend_byte();
              }
              rz86.ascend_byte();
            }
            rz86.ascend_byte();
          }
        }
      }
      s80
    };
    let lz92 = std::cell::OnceCell::<zp::Space>::new();
    let mk93 = |rt: &mut zp::Rt| -> zp::Space {
      let s96 = zp::single(a1);
      let s97 = zp::inter(&s96, &L4);
      let mut s94 = zp::Space::new();
      {
        let mut wz95 = s94.write_zipper();
        {
          let mut rz98 = s97.read_zipper();
          for h99 in (rz98.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz98.descend_to_byte(h99);
            wz95.join_into(&rz98);
            rz98.ascend_byte();
          }
        }
        {
          let mut rz100 = s97.read_zipper();
          for h101 in (rz100.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz100.descend_to_byte(h101);
            for h102 in (rz100.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz100.descend_to_byte(h102);
              wz95.join_into(&rz100);
              rz100.ascend_byte();
            }
            for h103 in (rz100.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz100.descend_to_byte(h103);
              for h104 in (rz100.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz100.descend_to_byte(h104);
                wz95.join_into(&rz100);
                rz100.ascend_byte();
              }
              rz100.ascend_byte();
            }
            rz100.ascend_byte();
          }
        }
      }
      s94
    };
    let lz106 = std::cell::OnceCell::<zp::Space>::new();
    let mk107 = |rt: &mut zp::Rt| -> zp::Space {
      let s110 = zp::single(a1);
      let s111 = zp::inter(&s110, &L5);
      let mut s108 = zp::Space::new();
      {
        let mut wz109 = s108.write_zipper();
        {
          let mut rz112 = s111.read_zipper();
          for h113 in (rz112.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz112.descend_to_byte(h113);
            wz109.join_into(&rz112);
            rz112.ascend_byte();
          }
        }
        {
          let mut rz114 = s111.read_zipper();
          for h115 in (rz114.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz114.descend_to_byte(h115);
            for h116 in (rz114.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz114.descend_to_byte(h116);
              wz109.join_into(&rz114);
              rz114.ascend_byte();
            }
            for h117 in (rz114.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz114.descend_to_byte(h117);
              for h118 in (rz114.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz114.descend_to_byte(h118);
                wz109.join_into(&rz114);
                rz114.ascend_byte();
              }
              rz114.ascend_byte();
            }
            rz114.ascend_byte();
          }
        }
      }
      s108
    };
    b1.descend_to(a1);
    let s120 = b1.make_map();
    b1.ascend((a1).len());
    let s121 = zp::res(&s120, &L6);
    let mut z122 = s121.read_zipper();
    let s123 = zp::raf(&s120, &L6);
    let mut z124 = s123.read_zipper();
    let mut s58 = zp::Space::new();
    {
      let mut wz59 = s58.write_zipper();
      for h60 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h60);
        for h61 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h61);
          let s63 = b0.make_map();
          if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
          let s77 = lz64.get().unwrap();
          if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
          let s91 = lz78.get().unwrap();
          if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
          let s105 = lz92.get().unwrap();
          if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
          let s119 = lz106.get().unwrap();
          let s125 = r2(rt, b"\x00", &b0.path()[n0..d62], b"\x00", a1, &s63, s77, s91, s105, s119, &mut z122, &mut z124, &mut *b1);
          wz59.join_map_into(s125);
          b0.ascend_byte();
        }
        for h126 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h126);
          for h127 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h127);
            let s128 = b0.make_map();
            if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
            let s129 = lz64.get().unwrap();
            if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
            let s130 = lz78.get().unwrap();
            if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
            let s131 = lz92.get().unwrap();
            if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
            let s132 = lz106.get().unwrap();
            let s133 = r2(rt, &b0.path()[d62 + 1..d62 + 3], &b0.path()[n0..d62], b"\x00", a1, &s128, s129, s130, s131, s132, &mut z122, &mut z124, &mut *b1);
            wz59.join_map_into(s133);
            b0.ascend_byte();
          }
          for h134 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h134);
            for h135 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h135);
              let s136 = b0.make_map();
              if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
              let s137 = lz64.get().unwrap();
              if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
              let s138 = lz78.get().unwrap();
              if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
              let s139 = lz92.get().unwrap();
              if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
              let s140 = lz106.get().unwrap();
              let s141 = r2(rt, &b0.path()[d62 + 1..d62 + 4], &b0.path()[n0..d62], b"\x00", a1, &s136, s137, s138, s139, s140, &mut z122, &mut z124, &mut *b1);
              wz59.join_map_into(s141);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h142 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h142);
        for h143 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h143);
          for h144 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h144);
            let s145 = b0.make_map();
            if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
            let s146 = lz64.get().unwrap();
            if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
            let s147 = lz78.get().unwrap();
            if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
            let s148 = lz92.get().unwrap();
            if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
            let s149 = lz106.get().unwrap();
            let s150 = r2(rt, b"\x00", &b0.path()[n0..d62], &b0.path()[d62..d62 + 2], a1, &s145, s146, s147, s148, s149, &mut z122, &mut z124, &mut *b1);
            wz59.join_map_into(s150);
            b0.ascend_byte();
          }
          for h151 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h151);
            for h152 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h152);
              let s153 = b0.make_map();
              if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
              let s154 = lz64.get().unwrap();
              if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
              let s155 = lz78.get().unwrap();
              if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
              let s156 = lz92.get().unwrap();
              if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
              let s157 = lz106.get().unwrap();
              let s158 = r2(rt, &b0.path()[d62 + 2..d62 + 4], &b0.path()[n0..d62], &b0.path()[d62..d62 + 2], a1, &s153, s154, s155, s156, s157, &mut z122, &mut z124, &mut *b1);
              wz59.join_map_into(s158);
              b0.ascend_byte();
            }
            for h159 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h159);
              for h160 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h160);
                let s161 = b0.make_map();
                if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
                let s162 = lz64.get().unwrap();
                if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
                let s163 = lz78.get().unwrap();
                if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
                let s164 = lz92.get().unwrap();
                if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
                let s165 = lz106.get().unwrap();
                let s166 = r2(rt, &b0.path()[d62 + 2..d62 + 5], &b0.path()[n0..d62], &b0.path()[d62..d62 + 2], a1, &s161, s162, s163, s164, s165, &mut z122, &mut z124, &mut *b1);
                wz59.join_map_into(s166);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h167 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h167);
          for h168 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h168);
            for h169 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h169);
              let s170 = b0.make_map();
              if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
              let s171 = lz64.get().unwrap();
              if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
              let s172 = lz78.get().unwrap();
              if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
              let s173 = lz92.get().unwrap();
              if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
              let s174 = lz106.get().unwrap();
              let s175 = r2(rt, b"\x00", &b0.path()[n0..d62], &b0.path()[d62..d62 + 3], a1, &s170, s171, s172, s173, s174, &mut z122, &mut z124, &mut *b1);
              wz59.join_map_into(s175);
              b0.ascend_byte();
            }
            for h176 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h176);
              for h177 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h177);
                let s178 = b0.make_map();
                if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
                let s179 = lz64.get().unwrap();
                if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
                let s180 = lz78.get().unwrap();
                if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
                let s181 = lz92.get().unwrap();
                if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
                let s182 = lz106.get().unwrap();
                let s183 = r2(rt, &b0.path()[d62 + 3..d62 + 5], &b0.path()[n0..d62], &b0.path()[d62..d62 + 3], a1, &s178, s179, s180, s181, s182, &mut z122, &mut z124, &mut *b1);
                wz59.join_map_into(s183);
                b0.ascend_byte();
              }
              for h184 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h184);
                for h185 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h185);
                  let s186 = b0.make_map();
                  if lz64.get().is_none() { let _ = lz64.set(mk65(rt)); }
                  let s187 = lz64.get().unwrap();
                  if lz78.get().is_none() { let _ = lz78.set(mk79(rt)); }
                  let s188 = lz78.get().unwrap();
                  if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
                  let s189 = lz92.get().unwrap();
                  if lz106.get().is_none() { let _ = lz106.set(mk107(rt)); }
                  let s190 = lz106.get().unwrap();
                  let s191 = r2(rt, &b0.path()[d62 + 3..d62 + 6], &b0.path()[n0..d62], &b0.path()[d62..d62 + 3], a1, &s186, s187, s188, s189, s190, &mut z122, &mut z124, &mut *b1);
                  wz59.join_map_into(s191);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res192 = s58;
    rt.leave();
    res192
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d196 = b0.path().len();
    rt.enter();
    let mut s193 = zp::Space::new();
    {
      let mut wz194 = s193.write_zipper();
      for h195 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h195);
        let p197 = zp::cat_path(&b0.path()[n0..d196], b"\x00");
        wz194.descend_to(&p197);
        let mut s198 = zp::Space::new();
        {
          let mut wz199 = s198.write_zipper();
          for h200 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h200);
            let hp202 = [h200];
            for h201 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h201);
              let hp203 = [h201];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p204 = [h200, h201, 0x00];
                wz199.descend_to(&p204);
                wz199.set_val(());
                wz199.ascend(3);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p205 = [h200, 0x00];
              wz199.descend_to(&p205);
              wz199.set_val(());
              wz199.ascend(2);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz199.join_map_into(L6.clone());
          }
        }
        let s206 = zp::raf(&L7, &s198);
        wz194.join_map_into(s206);
        wz194.join_into(&*b0);
        wz194.ascend((&p197).len());
        b0.ascend_byte();
      }
      for h207 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h207);
        for h208 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h208);
          wz194.descend_to(&b0.path()[n0..d196 + 2]);
          let mut s209 = zp::Space::new();
          {
            let mut wz210 = s209.write_zipper();
            for h211 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h211);
              let hp213 = [h211];
              for h212 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h212);
                let hp214 = [h212];
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p215 = [h211, h212, 0x00];
                  wz210.descend_to(&p215);
                  wz210.set_val(());
                  wz210.ascend(3);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p216 = [h211, 0x00];
                wz210.descend_to(&p216);
                wz210.set_val(());
                wz210.ascend(2);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz210.join_map_into(L6.clone());
            }
          }
          let s217 = zp::raf(&L7, &s209);
          wz194.join_map_into(s217);
          wz194.join_into(&*b0);
          wz194.ascend((&b0.path()[n0..d196 + 2]).len());
          b0.ascend_byte();
        }
        for h218 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h218);
          for h219 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h219);
            wz194.descend_to(&b0.path()[n0..d196 + 3]);
            let mut s220 = zp::Space::new();
            {
              let mut wz221 = s220.write_zipper();
              for h222 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h222);
                let hp224 = [h222];
                for h223 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h223);
                  let hp225 = [h223];
                  if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                    let p226 = [h222, h223, 0x00];
                    wz221.descend_to(&p226);
                    wz221.set_val(());
                    wz221.ascend(3);
                  }
                  b0.ascend_byte();
                }
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p227 = [h222, 0x00];
                  wz221.descend_to(&p227);
                  wz221.set_val(());
                  wz221.ascend(2);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz221.join_map_into(L6.clone());
              }
            }
            let s228 = zp::raf(&L7, &s220);
            wz194.join_map_into(s228);
            wz194.join_into(&*b0);
            wz194.ascend((&b0.path()[n0..d196 + 3]).len());
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res229 = s193;
    rt.leave();
    res229
}

fn r2(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &mut zp::Rz<'_>, b6: &mut zp::Rz<'_>, b7: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let p236 = zp::cat_path(a1, a2);
    let p237 = zp::cat_path(&p236, a0);
    let s238 = zp::single(&p237);
    let mut s234 = zp::Space::new();
    {
      let mut wz235 = s234.write_zipper();
      {
        let mut rz239 = s238.read_zipper();
        for h240 in (rz239.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz239.descend_to_byte(h240);
          let s241 = r3(rt, 0, &mut rz239);
          wz235.join_map_into(s241);
          rz239.ascend_byte();
        }
      }
      {
        let mut rz242 = s238.read_zipper();
        for h243 in (rz242.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz242.descend_to_byte(h243);
          for h244 in (rz242.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz242.descend_to_byte(h244);
            let s245 = r3(rt, 0, &mut rz242);
            wz235.join_map_into(s245);
            rz242.ascend_byte();
          }
          for h246 in (rz242.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz242.descend_to_byte(h246);
            for h247 in (rz242.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz242.descend_to_byte(h247);
              let s248 = r3(rt, 0, &mut rz242);
              wz235.join_map_into(s248);
              rz242.ascend_byte();
            }
            rz242.ascend_byte();
          }
          rz242.ascend_byte();
        }
      }
    }
    let s249 = zp::cat(b1, &s234);
    let mut s250 = zp::Space::new();
    {
      let mut wz251 = s250.write_zipper();
      {
        let mut rz252 = s238.read_zipper();
        for h253 in (rz252.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz252.descend_to_byte(h253);
          let s254 = r4(rt, 0, &mut rz252);
          wz251.join_map_into(s254);
          rz252.ascend_byte();
        }
      }
      {
        let mut rz255 = s238.read_zipper();
        for h256 in (rz255.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz255.descend_to_byte(h256);
          for h257 in (rz255.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz255.descend_to_byte(h257);
            let s258 = r4(rt, 0, &mut rz255);
            wz251.join_map_into(s258);
            rz255.ascend_byte();
          }
          for h259 in (rz255.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz255.descend_to_byte(h259);
            for h260 in (rz255.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz255.descend_to_byte(h260);
              let s261 = r4(rt, 0, &mut rz255);
              wz251.join_map_into(s261);
              rz255.ascend_byte();
            }
            rz255.ascend_byte();
          }
          rz255.ascend_byte();
        }
      }
    }
    let s262 = zp::cat(b2, &s250);
    let mut s263 = zp::Space::new();
    {
      let mut wz264 = s263.write_zipper();
      {
        let mut rz265 = s238.read_zipper();
        for h266 in (rz265.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz265.descend_to_byte(h266);
          let s267 = r5(rt, 0, &mut rz265);
          wz264.join_map_into(s267);
          rz265.ascend_byte();
        }
      }
      {
        let mut rz268 = s238.read_zipper();
        for h269 in (rz268.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz268.descend_to_byte(h269);
          for h270 in (rz268.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz268.descend_to_byte(h270);
            let s271 = r5(rt, 0, &mut rz268);
            wz264.join_map_into(s271);
            rz268.ascend_byte();
          }
          for h272 in (rz268.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz268.descend_to_byte(h272);
            for h273 in (rz268.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz268.descend_to_byte(h273);
              let s274 = r5(rt, 0, &mut rz268);
              wz264.join_map_into(s274);
              rz268.ascend_byte();
            }
            rz268.ascend_byte();
          }
          rz268.ascend_byte();
        }
      }
    }
    let s275 = zp::cat(b3, &s263);
    let mut s276 = zp::Space::new();
    {
      let mut wz277 = s276.write_zipper();
      {
        let mut rz278 = s238.read_zipper();
        for h279 in (rz278.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz278.descend_to_byte(h279);
          let s280 = r6(rt, 0, &mut rz278);
          wz277.join_map_into(s280);
          rz278.ascend_byte();
        }
      }
      {
        let mut rz281 = s238.read_zipper();
        for h282 in (rz281.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz281.descend_to_byte(h282);
          for h283 in (rz281.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz281.descend_to_byte(h283);
            let s284 = r6(rt, 0, &mut rz281);
            wz277.join_map_into(s284);
            rz281.ascend_byte();
          }
          for h285 in (rz281.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz281.descend_to_byte(h285);
            for h286 in (rz281.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz281.descend_to_byte(h286);
              let s287 = r6(rt, 0, &mut rz281);
              wz277.join_map_into(s287);
              rz281.ascend_byte();
            }
            rz281.ascend_byte();
          }
          rz281.ascend_byte();
        }
      }
    }
    let s288 = zp::cat(b4, &s276);
    let mut s289 = s249.clone();
    zp::grow(&mut s289, s262.clone());
    zp::grow(&mut s289, s275.clone());
    zp::grow(&mut s289, s288.clone());
    let mut s232 = zp::Space::new();
    {
      let mut wz233 = s232.write_zipper();
      {
        let mut rz290 = s289.read_zipper();
        for h291 in (rz290.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz290.descend_to_byte(h291);
          let s292 = rz290.make_map();
          let s293 = r7(rt, b"\x00", a3, &s292, &mut *b5, &mut *b6);
          wz233.join_map_into(s293);
          rz290.ascend_byte();
        }
      }
      {
        let mut rz294 = s289.read_zipper();
        for h295 in (rz294.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz294.descend_to_byte(h295);
          for h296 in (rz294.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz294.descend_to_byte(h296);
            let s297 = rz294.make_map();
            let s298 = r7(rt, &rz294.path()[0..2], a3, &s297, &mut *b5, &mut *b6);
            wz233.join_map_into(s298);
            rz294.ascend_byte();
          }
          for h299 in (rz294.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz294.descend_to_byte(h299);
            for h300 in (rz294.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz294.descend_to_byte(h300);
              let s301 = rz294.make_map();
              let s302 = r7(rt, &rz294.path()[0..3], a3, &s301, &mut *b5, &mut *b6);
              wz233.join_map_into(s302);
              rz294.ascend_byte();
            }
            rz294.ascend_byte();
          }
          rz294.ascend_byte();
        }
      }
    }
    let mut s230 = zp::Space::new();
    {
      let mut wz231 = s230.write_zipper();
      {
        let mut rz303 = s232.read_zipper();
        for h304 in (rz303.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz303.descend_to_byte(h304);
          let s305 = rz303.make_map();
          let s306 = r8(rt, b"\x00", a3, &s305, &mut *b7);
          wz231.join_map_into(s306);
          rz303.ascend_byte();
        }
      }
      {
        let mut rz307 = s232.read_zipper();
        for h308 in (rz307.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz307.descend_to_byte(h308);
          for h309 in (rz307.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz307.descend_to_byte(h309);
            let s310 = rz307.make_map();
            let s311 = r8(rt, &rz307.path()[0..2], a3, &s310, &mut *b7);
            wz231.join_map_into(s311);
            rz307.ascend_byte();
          }
          for h312 in (rz307.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz307.descend_to_byte(h312);
            for h313 in (rz307.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz307.descend_to_byte(h313);
              let s314 = rz307.make_map();
              let s315 = r8(rt, &rz307.path()[0..3], a3, &s314, &mut *b7);
              wz231.join_map_into(s315);
              rz307.ascend_byte();
            }
            rz307.ascend_byte();
          }
          rz307.ascend_byte();
        }
      }
    }
    let res316 = s230;
    rt.leave();
    res316
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d324 = b0.path().len();
    rt.enter();
    let p333 = zp::path(&b0.path()[n0..d324]);
    let p334 = zp::path(&b0.path()[n0..d324]);
    let lz329 = std::cell::OnceCell::<zp::Space>::new();
    let mk330 = |rt: &mut zp::Rt| -> zp::Space {
      let p335 = zp::cat_path(b"\x63\x31\x00", &p334);
      let mut s331 = zp::Space::new();
      {
        let mut wz332 = s331.write_zipper();
        wz332.descend_to(&p335);
        wz332.set_val(());
        wz332.ascend((&p335).len());
        wz332.join_map_into(L9.clone());
      }
      s331
    };
    let mut s317 = zp::Space::new();
    {
      let mut wz318 = s317.write_zipper();
      for h319 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h319);
        for h320 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h320);
          let hp322 = [h320];
          for h321 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h321);
            let hp323 = [h321];
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p325 = [h320, h321, 0x00];
              let p326 = [0x63, 0x33, 0x00, h320, h321, 0x00];
              wz318.descend_to(&p326);
              wz318.set_val(());
              wz318.ascend(6);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p327 = [h320, 0x00];
            let p328 = [0x63, 0x33, 0x00, h320, 0x00];
            wz318.descend_to(&p328);
            wz318.set_val(());
            wz318.ascend(5);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz318.join_map_into(L8.clone());
        }
        if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
        let s336 = lz329.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz318.join_map_into(s336.clone());
          wz318.join_map_into(L10.clone());
        }
        b0.ascend_byte();
      }
      for h337 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h337);
        let hp347 = [h337];
        for h338 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h338);
          for h339 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h339);
            let hp341 = [h339];
            for h340 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h340);
              let hp342 = [h340];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p343 = [h339, h340, 0x00];
                let p344 = [0x63, 0x33, 0x00, h339, h340, 0x00];
                wz318.descend_to(&p344);
                wz318.set_val(());
                wz318.ascend(6);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p345 = [h339, 0x00];
              let p346 = [0x63, 0x33, 0x00, h339, 0x00];
              wz318.descend_to(&p346);
              wz318.set_val(());
              wz318.ascend(5);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz318.join_map_into(L8.clone());
          }
          if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
          let s349 = lz329.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p348 = [0x63, 0x32, 0x00, h337, 0x00];
            wz318.descend_to(&p348);
            wz318.set_val(());
            wz318.ascend(5);
            wz318.join_map_into(s349.clone());
          }
          b0.ascend_byte();
        }
        for h350 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h350);
          let hp360 = [h350];
          for h351 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h351);
            for h352 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h352);
              let hp354 = [h352];
              for h353 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h353);
                let hp355 = [h353];
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p356 = [h352, h353, 0x00];
                  let p357 = [0x63, 0x33, 0x00, h352, h353, 0x00];
                  wz318.descend_to(&p357);
                  wz318.set_val(());
                  wz318.ascend(6);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p358 = [h352, 0x00];
                let p359 = [0x63, 0x33, 0x00, h352, 0x00];
                wz318.descend_to(&p359);
                wz318.set_val(());
                wz318.ascend(5);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz318.join_map_into(L8.clone());
            }
            if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
            let s362 = lz329.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p361 = [0x63, 0x32, 0x00, h337, h350, 0x00];
              wz318.descend_to(&p361);
              wz318.set_val(());
              wz318.ascend(6);
              wz318.join_map_into(s362.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res363 = s317;
    rt.leave();
    res363
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d371 = b0.path().len();
    rt.enter();
    let p380 = zp::path(&b0.path()[n0..d371]);
    let p381 = zp::path(&b0.path()[n0..d371]);
    let lz376 = std::cell::OnceCell::<zp::Space>::new();
    let mk377 = |rt: &mut zp::Rt| -> zp::Space {
      let p382 = zp::cat_path(b"\x63\x30\x00", &p381);
      let mut s378 = zp::Space::new();
      {
        let mut wz379 = s378.write_zipper();
        wz379.descend_to(&p382);
        wz379.set_val(());
        wz379.ascend((&p382).len());
        wz379.join_map_into(L11.clone());
      }
      s378
    };
    let mut s364 = zp::Space::new();
    {
      let mut wz365 = s364.write_zipper();
      for h366 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h366);
        for h367 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h367);
          let hp369 = [h367];
          for h368 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h368);
            let hp370 = [h368];
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p372 = [h367, h368, 0x00];
              let p373 = [0x63, 0x33, 0x00, h367, h368, 0x00];
              wz365.descend_to(&p373);
              wz365.set_val(());
              wz365.ascend(6);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p374 = [h367, 0x00];
            let p375 = [0x63, 0x33, 0x00, h367, 0x00];
            wz365.descend_to(&p375);
            wz365.set_val(());
            wz365.ascend(5);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz365.join_map_into(L8.clone());
        }
        if lz376.get().is_none() { let _ = lz376.set(mk377(rt)); }
        let s383 = lz376.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz365.join_map_into(s383.clone());
          wz365.join_map_into(L10.clone());
        }
        b0.ascend_byte();
      }
      for h384 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h384);
        let hp394 = [h384];
        for h385 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h385);
          for h386 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h386);
            let hp388 = [h386];
            for h387 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h387);
              let hp389 = [h387];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p390 = [h386, h387, 0x00];
                let p391 = [0x63, 0x33, 0x00, h386, h387, 0x00];
                wz365.descend_to(&p391);
                wz365.set_val(());
                wz365.ascend(6);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p392 = [h386, 0x00];
              let p393 = [0x63, 0x33, 0x00, h386, 0x00];
              wz365.descend_to(&p393);
              wz365.set_val(());
              wz365.ascend(5);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz365.join_map_into(L8.clone());
          }
          if lz376.get().is_none() { let _ = lz376.set(mk377(rt)); }
          let s396 = lz376.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p395 = [0x63, 0x32, 0x00, h384, 0x00];
            wz365.descend_to(&p395);
            wz365.set_val(());
            wz365.ascend(5);
            wz365.join_map_into(s396.clone());
          }
          b0.ascend_byte();
        }
        for h397 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h397);
          let hp407 = [h397];
          for h398 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h398);
            for h399 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h399);
              let hp401 = [h399];
              for h400 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h400);
                let hp402 = [h400];
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p403 = [h399, h400, 0x00];
                  let p404 = [0x63, 0x33, 0x00, h399, h400, 0x00];
                  wz365.descend_to(&p404);
                  wz365.set_val(());
                  wz365.ascend(6);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p405 = [h399, 0x00];
                let p406 = [0x63, 0x33, 0x00, h399, 0x00];
                wz365.descend_to(&p406);
                wz365.set_val(());
                wz365.ascend(5);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz365.join_map_into(L8.clone());
            }
            if lz376.get().is_none() { let _ = lz376.set(mk377(rt)); }
            let s409 = lz376.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p408 = [0x63, 0x32, 0x00, h384, h397, 0x00];
              wz365.descend_to(&p408);
              wz365.set_val(());
              wz365.ascend(6);
              wz365.join_map_into(s409.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res410 = s364;
    rt.leave();
    res410
}

fn r5(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d418 = b0.path().len();
    rt.enter();
    let p427 = zp::path(&b0.path()[n0..d418]);
    let p428 = zp::path(&b0.path()[n0..d418]);
    let lz423 = std::cell::OnceCell::<zp::Space>::new();
    let mk424 = |rt: &mut zp::Rt| -> zp::Space {
      let p429 = zp::cat_path(b"\x63\x30\x00", &p428);
      let mut s425 = zp::Space::new();
      {
        let mut wz426 = s425.write_zipper();
        wz426.descend_to(&p429);
        wz426.set_val(());
        wz426.ascend((&p429).len());
        wz426.join_map_into(L12.clone());
      }
      s425
    };
    let mut s411 = zp::Space::new();
    {
      let mut wz412 = s411.write_zipper();
      for h413 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h413);
        for h414 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h414);
          let hp416 = [h414];
          for h415 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h415);
            let hp417 = [h415];
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p419 = [h414, h415, 0x00];
              let p420 = [0x63, 0x33, 0x00, h414, h415, 0x00];
              wz412.descend_to(&p420);
              wz412.set_val(());
              wz412.ascend(6);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p421 = [h414, 0x00];
            let p422 = [0x63, 0x33, 0x00, h414, 0x00];
            wz412.descend_to(&p422);
            wz412.set_val(());
            wz412.ascend(5);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz412.join_map_into(L8.clone());
        }
        if lz423.get().is_none() { let _ = lz423.set(mk424(rt)); }
        let s430 = lz423.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz412.join_map_into(s430.clone());
          wz412.join_map_into(L13.clone());
        }
        b0.ascend_byte();
      }
      for h431 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h431);
        let hp441 = [h431];
        for h432 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h432);
          for h433 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h433);
            let hp435 = [h433];
            for h434 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h434);
              let hp436 = [h434];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p437 = [h433, h434, 0x00];
                let p438 = [0x63, 0x33, 0x00, h433, h434, 0x00];
                wz412.descend_to(&p438);
                wz412.set_val(());
                wz412.ascend(6);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p439 = [h433, 0x00];
              let p440 = [0x63, 0x33, 0x00, h433, 0x00];
              wz412.descend_to(&p440);
              wz412.set_val(());
              wz412.ascend(5);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz412.join_map_into(L8.clone());
          }
          if lz423.get().is_none() { let _ = lz423.set(mk424(rt)); }
          let s443 = lz423.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p442 = [0x63, 0x31, 0x00, h431, 0x00];
            wz412.descend_to(&p442);
            wz412.set_val(());
            wz412.ascend(5);
            wz412.join_map_into(s443.clone());
          }
          b0.ascend_byte();
        }
        for h444 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h444);
          let hp454 = [h444];
          for h445 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h445);
            for h446 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h446);
              let hp448 = [h446];
              for h447 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h447);
                let hp449 = [h447];
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p450 = [h446, h447, 0x00];
                  let p451 = [0x63, 0x33, 0x00, h446, h447, 0x00];
                  wz412.descend_to(&p451);
                  wz412.set_val(());
                  wz412.ascend(6);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p452 = [h446, 0x00];
                let p453 = [0x63, 0x33, 0x00, h446, 0x00];
                wz412.descend_to(&p453);
                wz412.set_val(());
                wz412.ascend(5);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz412.join_map_into(L8.clone());
            }
            if lz423.get().is_none() { let _ = lz423.set(mk424(rt)); }
            let s456 = lz423.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p455 = [0x63, 0x31, 0x00, h431, h444, 0x00];
              wz412.descend_to(&p455);
              wz412.set_val(());
              wz412.ascend(6);
              wz412.join_map_into(s456.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res457 = s411;
    rt.leave();
    res457
}

fn r6(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d465 = b0.path().len();
    rt.enter();
    let p474 = zp::path(&b0.path()[n0..d465]);
    let p475 = zp::path(&b0.path()[n0..d465]);
    let lz470 = std::cell::OnceCell::<zp::Space>::new();
    let mk471 = |rt: &mut zp::Rt| -> zp::Space {
      let p476 = zp::cat_path(b"\x63\x30\x00", &p475);
      let mut s472 = zp::Space::new();
      {
        let mut wz473 = s472.write_zipper();
        wz473.descend_to(&p476);
        wz473.set_val(());
        wz473.ascend((&p476).len());
        wz473.join_map_into(L14.clone());
      }
      s472
    };
    let mut s458 = zp::Space::new();
    {
      let mut wz459 = s458.write_zipper();
      for h460 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h460);
        for h461 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h461);
          let hp463 = [h461];
          for h462 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h462);
            let hp464 = [h462];
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p466 = [h461, h462, 0x00];
              let p467 = [0x63, 0x32, 0x00, h461, h462, 0x00];
              wz459.descend_to(&p467);
              wz459.set_val(());
              wz459.ascend(6);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p468 = [h461, 0x00];
            let p469 = [0x63, 0x32, 0x00, h461, 0x00];
            wz459.descend_to(&p469);
            wz459.set_val(());
            wz459.ascend(5);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz459.join_map_into(L10.clone());
        }
        if lz470.get().is_none() { let _ = lz470.set(mk471(rt)); }
        let s477 = lz470.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz459.join_map_into(s477.clone());
          wz459.join_map_into(L13.clone());
        }
        b0.ascend_byte();
      }
      for h478 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h478);
        let hp488 = [h478];
        for h479 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h479);
          for h480 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h480);
            let hp482 = [h480];
            for h481 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h481);
              let hp483 = [h481];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p484 = [h480, h481, 0x00];
                let p485 = [0x63, 0x32, 0x00, h480, h481, 0x00];
                wz459.descend_to(&p485);
                wz459.set_val(());
                wz459.ascend(6);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p486 = [h480, 0x00];
              let p487 = [0x63, 0x32, 0x00, h480, 0x00];
              wz459.descend_to(&p487);
              wz459.set_val(());
              wz459.ascend(5);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz459.join_map_into(L10.clone());
          }
          if lz470.get().is_none() { let _ = lz470.set(mk471(rt)); }
          let s490 = lz470.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p489 = [0x63, 0x31, 0x00, h478, 0x00];
            wz459.descend_to(&p489);
            wz459.set_val(());
            wz459.ascend(5);
            wz459.join_map_into(s490.clone());
          }
          b0.ascend_byte();
        }
        for h491 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h491);
          let hp501 = [h491];
          for h492 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h492);
            for h493 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h493);
              let hp495 = [h493];
              for h494 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h494);
                let hp496 = [h494];
                if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p497 = [h493, h494, 0x00];
                  let p498 = [0x63, 0x32, 0x00, h493, h494, 0x00];
                  wz459.descend_to(&p498);
                  wz459.set_val(());
                  wz459.ascend(6);
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p499 = [h493, 0x00];
                let p500 = [0x63, 0x32, 0x00, h493, 0x00];
                wz459.descend_to(&p500);
                wz459.set_val(());
                wz459.ascend(5);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz459.join_map_into(L10.clone());
            }
            if lz470.get().is_none() { let _ = lz470.set(mk471(rt)); }
            let s503 = lz470.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p502 = [0x63, 0x31, 0x00, h478, h491, 0x00];
              wz459.descend_to(&p502);
              wz459.set_val(());
              wz459.ascend(6);
              wz459.join_map_into(s503.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res504 = s458;
    rt.leave();
    res504
}

fn r7(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>, b2: &mut zp::Rz<'_>) -> zp::Space {
    let d510 = b2.path().len();
    rt.enter();
    let mut s505 = zp::Space::new();
    {
      let mut wz506 = s505.write_zipper();
      for h507 in (b1.child_mask()).iter() {
        rt.tick();
        b1.descend_to_byte(h507);
        wz506.descend_to(b"\x00");
        b1.descend_to(a0);
        wz506.join_into(&*b1);
        b1.ascend((a0).len());
        wz506.ascend(1);
        b1.ascend_byte();
      }
      for h508 in (b2.child_mask()).iter() {
        rt.tick();
        b2.descend_to_byte(h508);
        for h509 in (b2.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b2.descend_to_byte(h509);
          wz506.descend_to(&b2.path()[d510..d510 + 2]);
          b2.descend_to(a0);
          wz506.join_into(&*b2);
          b2.ascend((a0).len());
          wz506.ascend(2);
          b2.ascend_byte();
        }
        for h511 in (b2.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b2.descend_to_byte(h511);
          for h512 in (b2.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b2.descend_to_byte(h512);
            wz506.descend_to(&b2.path()[d510..d510 + 3]);
            b2.descend_to(a0);
            wz506.join_into(&*b2);
            b2.ascend((a0).len());
            wz506.ascend(3);
            b2.ascend_byte();
          }
          b2.ascend_byte();
        }
        b2.ascend_byte();
      }
    }
    let s513 = zp::cat(&s505, b0);
    let res514 = s513;
    rt.leave();
    res514
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let p517 = zp::cat_path(a1, a0);
    let p518 = zp::cat_path(&p517, a1);
    let lz528 = std::cell::OnceCell::<zp::Space>::new();
    let mk529 = |rt: &mut zp::Rt| -> zp::Space {
      let s530 = zp::unwrap(b0, b"\x63\x31\x00");
      let s531 = zp::unwrap(b0, b"\x63\x32\x00");
      let s532 = zp::cat(&s530, &s531);
      let s533 = zp::unwrap(b0, b"\x63\x33\x00");
      let s534 = zp::cat(&s532, &s533);
      s534
    };
    let lz537 = std::cell::OnceCell::<zp::Space>::new();
    let mk538 = |rt: &mut zp::Rt| -> zp::Space {
      let s539 = zp::unwrap(b0, b"\x63\x30\x00");
      let s540 = zp::unwrap(b0, b"\x63\x32\x00");
      let s541 = zp::cat(&s539, &s540);
      let s542 = zp::unwrap(b0, b"\x63\x33\x00");
      let s543 = zp::cat(&s541, &s542);
      s543
    };
    let lz546 = std::cell::OnceCell::<zp::Space>::new();
    let mk547 = |rt: &mut zp::Rt| -> zp::Space {
      let s548 = zp::unwrap(b0, b"\x63\x30\x00");
      let s549 = zp::unwrap(b0, b"\x63\x31\x00");
      let s550 = zp::cat(&s548, &s549);
      let s551 = zp::unwrap(b0, b"\x63\x33\x00");
      let s552 = zp::cat(&s550, &s551);
      s552
    };
    let lz555 = std::cell::OnceCell::<zp::Space>::new();
    let mk556 = |rt: &mut zp::Rt| -> zp::Space {
      let s557 = zp::unwrap(b0, b"\x63\x30\x00");
      let s558 = zp::unwrap(b0, b"\x63\x31\x00");
      let s559 = zp::cat(&s557, &s558);
      let s560 = zp::unwrap(b0, b"\x63\x32\x00");
      let s561 = zp::cat(&s559, &s560);
      s561
    };
    let mut s515 = zp::Space::new();
    {
      let mut wz516 = s515.write_zipper();
      let g519 = { b1.descend_to(&p518); let t = !(b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask(); b1.ascend((&p518).len()); t };
      if g519 {
        rt.tick();
      }
      b1.descend_to(&p518);
      for h520 in (b1.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b1.descend_to_byte(h520);
        let hp522 = [h520];
        for h521 in (b1.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b1.descend_to_byte(h521);
          let hp523 = [h521];
          if lz528.get().is_none() { let _ = lz528.set(mk529(rt)); }
          let s535 = lz528.get().unwrap();
          if lz537.get().is_none() { let _ = lz537.set(mk538(rt)); }
          let s544 = lz537.get().unwrap();
          if lz546.get().is_none() { let _ = lz546.set(mk547(rt)); }
          let s553 = lz546.get().unwrap();
          if lz555.get().is_none() { let _ = lz555.set(mk556(rt)); }
          let s562 = lz555.get().unwrap();
          if !(b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p524 = [h520, h521];
            let p525 = [h520, h521, 0x00];
            let s526 = zp::single(&p525);
            let s527 = zp::inter(&s526, &L2);
            zp::cat_into(&mut wz516, &s527, s535);
            let s536 = zp::inter(&s526, &L3);
            zp::cat_into(&mut wz516, &s536, s544);
            let s545 = zp::inter(&s526, &L4);
            zp::cat_into(&mut wz516, &s545, s553);
            let s554 = zp::inter(&s526, &L5);
            zp::cat_into(&mut wz516, &s554, s562);
          }
          b1.ascend_byte();
        }
        if lz528.get().is_none() { let _ = lz528.set(mk529(rt)); }
        let s566 = lz528.get().unwrap();
        if lz537.get().is_none() { let _ = lz537.set(mk538(rt)); }
        let s568 = lz537.get().unwrap();
        if lz546.get().is_none() { let _ = lz546.set(mk547(rt)); }
        let s570 = lz546.get().unwrap();
        if lz555.get().is_none() { let _ = lz555.set(mk556(rt)); }
        let s572 = lz555.get().unwrap();
        if !(b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p563 = [h520, 0x00];
          let s564 = zp::single(&p563);
          let s565 = zp::inter(&s564, &L2);
          zp::cat_into(&mut wz516, &s565, s566);
          let s567 = zp::inter(&s564, &L3);
          zp::cat_into(&mut wz516, &s567, s568);
          let s569 = zp::inter(&s564, &L4);
          zp::cat_into(&mut wz516, &s569, s570);
          let s571 = zp::inter(&s564, &L5);
          zp::cat_into(&mut wz516, &s571, s572);
        }
        b1.ascend_byte();
      }
      b1.ascend((&p518).len());
    }
    let res573 = s515;
    rt.leave();
    res573
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let lz10 = std::cell::OnceCell::<zp::Space>::new();
    let mk11 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s12 = zp::Space::new();
      {
        let mut wz13 = s12.write_zipper();
        {
          let mut rz14 = L1.read_zipper();
          for h15 in (rz14.child_mask()).iter() {
            rt.tick();
            rz14.descend_to_byte(h15);
            for h16 in (rz14.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz14.descend_to_byte(h16);
              let s17 = r1(rt, 0, &mut rz14);
              wz13.join_map_into(s17);
              rz14.ascend_byte();
            }
            for h18 in (rz14.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz14.descend_to_byte(h18);
              for h19 in (rz14.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz14.descend_to_byte(h19);
                let s20 = r1(rt, 0, &mut rz14);
                wz13.join_map_into(s20);
                rz14.ascend_byte();
              }
              rz14.ascend_byte();
            }
            rz14.ascend_byte();
          }
        }
      }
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
                  let s21 = lz10.get().unwrap();
                  let s22 = r0(rt, 1, b"\x00", &mut rz7, &mut s21.read_zipper());
                  wz6.join_map_into(s22);
                  rz7.ascend_byte();
                }
                for h23 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h23);
                  for h24 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h24);
                    if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                    let s25 = lz10.get().unwrap();
                    let s26 = r0(rt, 1, b"\x00", &mut rz7, &mut s25.read_zipper());
                    wz6.join_map_into(s26);
                    rz7.ascend_byte();
                  }
                  for h27 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h27);
                    for h28 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h28);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s29 = lz10.get().unwrap();
                      let s30 = r0(rt, 1, b"\x00", &mut rz7, &mut s29.read_zipper());
                      wz6.join_map_into(s30);
                      rz7.ascend_byte();
                    }
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                rz7.ascend_byte();
              }
            }
            {
              let mut rz31 = delta3.read_zipper();
              for h32 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz31.descend_to_byte(h32);
                for h33 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz31.descend_to_byte(h33);
                  for h34 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz31.descend_to_byte(h34);
                    if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                    let s35 = lz10.get().unwrap();
                    let s36 = r0(rt, 2, &zp::path(&rz31.path()[0..2]), &mut rz31, &mut s35.read_zipper());
                    wz6.join_map_into(s36);
                    rz31.ascend_byte();
                  }
                  for h37 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                    rt.tick();
                    rz31.descend_to_byte(h37);
                    for h38 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz31.descend_to_byte(h38);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s39 = lz10.get().unwrap();
                      let s40 = r0(rt, 2, &zp::path(&rz31.path()[0..2]), &mut rz31, &mut s39.read_zipper());
                      wz6.join_map_into(s40);
                      rz31.ascend_byte();
                    }
                    for h41 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                      rt.tick();
                      rz31.descend_to_byte(h41);
                      for h42 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz31.descend_to_byte(h42);
                        if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                        let s43 = lz10.get().unwrap();
                        let s44 = r0(rt, 2, &zp::path(&rz31.path()[0..2]), &mut rz31, &mut s43.read_zipper());
                        wz6.join_map_into(s44);
                        rz31.ascend_byte();
                      }
                      rz31.ascend_byte();
                    }
                    rz31.ascend_byte();
                  }
                  rz31.ascend_byte();
                }
                for h45 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  rz31.descend_to_byte(h45);
                  for h46 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz31.descend_to_byte(h46);
                    for h47 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz31.descend_to_byte(h47);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s48 = lz10.get().unwrap();
                      let s49 = r0(rt, 3, &zp::path(&rz31.path()[0..3]), &mut rz31, &mut s48.read_zipper());
                      wz6.join_map_into(s49);
                      rz31.ascend_byte();
                    }
                    for h50 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                      rt.tick();
                      rz31.descend_to_byte(h50);
                      for h51 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz31.descend_to_byte(h51);
                        if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                        let s52 = lz10.get().unwrap();
                        let s53 = r0(rt, 3, &zp::path(&rz31.path()[0..3]), &mut rz31, &mut s52.read_zipper());
                        wz6.join_map_into(s53);
                        rz31.ascend_byte();
                      }
                      for h54 in (rz31.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                        rt.tick();
                        rz31.descend_to_byte(h54);
                        for h55 in (rz31.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz31.descend_to_byte(h55);
                          if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                          let s56 = lz10.get().unwrap();
                          let s57 = r0(rt, 3, &zp::path(&rz31.path()[0..3]), &mut rz31, &mut s56.read_zipper());
                          wz6.join_map_into(s57);
                          rz31.ascend_byte();
                        }
                        rz31.ascend_byte();
                      }
                      rz31.ascend_byte();
                    }
                    rz31.ascend_byte();
                  }
                  rz31.ascend_byte();
                }
                rz31.ascend_byte();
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
  zp::Program { key: "42ad937e4712473d4ae8", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
