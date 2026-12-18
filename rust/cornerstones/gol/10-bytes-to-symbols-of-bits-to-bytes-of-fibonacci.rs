// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key 7e2beb9f31ecde4e6a26
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d10 = b0.path().len();
    rt.enter();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      for h9 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h9);
        let s11 = r0(rt, n0, &mut *b0, b1, b2);
        wz8.join_map_into(s11);
        b0.ascend_byte();
      }
      for h12 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h12);
        let s13 = r3(rt, n0, &mut *b0, b1, b2);
        wz8.join_map_into(s13);
        b0.ascend_byte();
      }
    }
    let res14 = s7;
    rt.leave();
    res14
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d18 = b0.path().len();
    rt.enter();
    let mut s15 = zp::Space::new();
    {
      let mut wz16 = s15.write_zipper();
      for h17 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h17);
        let s19 = r1(rt, n0, &mut *b0, b1, b2);
        wz16.join_map_into(s19);
        b0.ascend_byte();
      }
      for h20 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h20);
        let s21 = r4(rt, n0, &mut *b0, b1, b2);
        wz16.join_map_into(s21);
        b0.ascend_byte();
      }
    }
    let res22 = s15;
    rt.leave();
    res22
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d26 = b0.path().len();
    rt.enter();
    let mut s23 = zp::Space::new();
    {
      let mut wz24 = s23.write_zipper();
      for h25 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h25);
        let s27 = r2(rt, n0, &mut *b0);
        wz24.join_map_into(s27);
        b0.ascend_byte();
      }
      for h28 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h28);
        let s29 = r5(rt, n0, &mut *b0);
        wz24.join_map_into(s29);
        b0.ascend_byte();
      }
    }
    let res30 = s23;
    rt.leave();
    res30
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d34 = b0.path().len();
    rt.enter();
    let mut z40 = L0.read_zipper();
    let mut z41 = L1.read_zipper();
    let mut z42 = L2.read_zipper();
    let mut s31 = zp::Space::new();
    {
      let mut wz32 = s31.write_zipper();
      for h33 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h33);
        let s35 = r0(rt, n0, &mut *b0, b1, b2);
        wz32.join_map_into(s35);
        b0.ascend_byte();
      }
      for h36 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h36);
        let p37 = zp::cat_path(&b0.path()[n0..d34], b"\x01");
        let mut s38 = zp::Space::new();
        {
          let mut wz39 = s38.write_zipper();
          z40.descend_to(&p37);
          wz39.join_into(&z40);
          z40.ascend((&p37).len());
          z41.descend_to(&p37);
          wz39.join_into(&z41);
          z41.ascend((&p37).len());
          z42.descend_to(&p37);
          wz39.join_into(&z42);
          z42.ascend((&p37).len());
        }
        let s43 = r6(rt, d34 + 1, &p37, &mut *b0, b1, &s38, b2);
        wz32.join_map_into(s43);
        b0.ascend_byte();
      }
    }
    let res44 = s31;
    rt.leave();
    res44
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d48 = b0.path().len();
    rt.enter();
    let mut z54 = L0.read_zipper();
    let mut z55 = L1.read_zipper();
    let mut z56 = L2.read_zipper();
    let mut s45 = zp::Space::new();
    {
      let mut wz46 = s45.write_zipper();
      for h47 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h47);
        let s49 = r1(rt, n0, &mut *b0, b1, b2);
        wz46.join_map_into(s49);
        b0.ascend_byte();
      }
      for h50 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h50);
        let p51 = zp::cat_path(&b0.path()[n0..d48], b"\x01");
        let mut s52 = zp::Space::new();
        {
          let mut wz53 = s52.write_zipper();
          z54.descend_to(&p51);
          wz53.join_into(&z54);
          z54.ascend((&p51).len());
          z55.descend_to(&p51);
          wz53.join_into(&z55);
          z55.ascend((&p51).len());
          z56.descend_to(&p51);
          wz53.join_into(&z56);
          z56.ascend((&p51).len());
        }
        let s57 = r7(rt, d48 + 1, &p51, &mut *b0, b1, &s52, b2);
        wz46.join_map_into(s57);
        b0.ascend_byte();
      }
    }
    let res58 = s45;
    rt.leave();
    res58
}

fn r5(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d62 = b0.path().len();
    rt.enter();
    let mut z68 = L0.read_zipper();
    let mut z69 = L1.read_zipper();
    let mut z70 = L2.read_zipper();
    let mut s59 = zp::Space::new();
    {
      let mut wz60 = s59.write_zipper();
      for h61 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h61);
        let s63 = r2(rt, n0, &mut *b0);
        wz60.join_map_into(s63);
        b0.ascend_byte();
      }
      for h64 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h64);
        let p65 = zp::cat_path(&b0.path()[n0..d62], b"\x01");
        let mut s66 = zp::Space::new();
        {
          let mut wz67 = s66.write_zipper();
          z68.descend_to(&p65);
          wz67.join_into(&z68);
          z68.ascend((&p65).len());
          z69.descend_to(&p65);
          wz67.join_into(&z69);
          z69.ascend((&p65).len());
          z70.descend_to(&p65);
          wz67.join_into(&z70);
          z70.ascend((&p65).len());
        }
        let s71 = r8(rt, d62 + 1, &p65, &mut *b0, &s66);
        wz60.join_map_into(s71);
        b0.ascend_byte();
      }
    }
    let res72 = s59;
    rt.leave();
    res72
}

fn r6(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d76 = b0.path().len();
    rt.enter();
    let mut s73 = zp::Space::new();
    {
      let mut wz74 = s73.write_zipper();
      for h75 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h75);
        let s77 = r6(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz74.join_map_into(s77);
        b0.ascend_byte();
      }
      for h78 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h78);
        let s79 = r9(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz74.join_map_into(s79);
        b0.ascend_byte();
      }
    }
    let res80 = s73;
    rt.leave();
    res80
}

fn r7(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d84 = b0.path().len();
    rt.enter();
    let mut s81 = zp::Space::new();
    {
      let mut wz82 = s81.write_zipper();
      for h83 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h83);
        let s85 = r7(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz82.join_map_into(s85);
        b0.ascend_byte();
      }
      for h86 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h86);
        let s87 = r10(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz82.join_map_into(s87);
        b0.ascend_byte();
      }
    }
    let res88 = s81;
    rt.leave();
    res88
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d92 = b0.path().len();
    rt.enter();
    let mut s89 = zp::Space::new();
    {
      let mut wz90 = s89.write_zipper();
      for h91 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h91);
        let s93 = r8(rt, n0, a1, &mut *b0, b1);
        wz90.join_map_into(s93);
        b0.ascend_byte();
      }
      for h94 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h94);
        let s95 = r11(rt, n0, a1, &mut *b0, b1);
        wz90.join_map_into(s95);
        b0.ascend_byte();
      }
    }
    let res96 = s89;
    rt.leave();
    res96
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d100 = b0.path().len();
    rt.enter();
    let mut s97 = zp::Space::new();
    {
      let mut wz98 = s97.write_zipper();
      for h99 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h99);
        let s101 = r6(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz98.join_map_into(s101);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p106 = zp::cat_path(&b0.path()[n0..d100], b"\x01");
        let mut s104 = zp::Space::new();
        {
          let mut wz105 = s104.write_zipper();
          {
            let mut rz107 = L0.read_zipper();
            rz107.descend_to(&p106);
            wz105.join_into(&rz107);
          }
          {
            let mut rz108 = L1.read_zipper();
            rz108.descend_to(&p106);
            wz105.join_into(&rz108);
          }
          {
            let mut rz109 = L2.read_zipper();
            rz109.descend_to(&p106);
            wz105.join_into(&rz109);
          }
        }
        let s110 = zp::cat(b2, &s104);
        let s111 = zp::single(&p106);
        let s112 = zp::wrap(&s111, a1);
        let s113 = zp::sub(&s110, &s112);
        let s114 = zp::inter(&s113, b3);
        let s115 = zp::take(&s114, 1, 2);
        let p117 = zp::cat_path(a1, &p106);
        let s118 = zp::single(&p117);
        let mut s102 = zp::Space::new();
        {
          let mut wz103 = s102.write_zipper();
          let g116 = { let mut z = s115.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g116 {
            wz103.join_map_into(s118.clone());
          }
        }
        let s121 = zp::take(&s114, 2, 3);
        let mut s119 = zp::Space::new();
        {
          let mut wz120 = s119.write_zipper();
          let g122 = { let mut z = s121.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g122 {
            wz120.join_map_into(s118.clone());
          }
        }
        let s123 = zp::sub(&s102, &s119);
        wz98.join_map_into(s123);
      }
    }
    let res124 = s97;
    rt.leave();
    res124
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d128 = b0.path().len();
    rt.enter();
    let mut s125 = zp::Space::new();
    {
      let mut wz126 = s125.write_zipper();
      for h127 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h127);
        let s129 = r7(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz126.join_map_into(s129);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p134 = zp::cat_path(&b0.path()[n0..d128], b"\x01");
        let mut s132 = zp::Space::new();
        {
          let mut wz133 = s132.write_zipper();
          {
            let mut rz135 = L0.read_zipper();
            rz135.descend_to(&p134);
            wz133.join_into(&rz135);
          }
          {
            let mut rz136 = L1.read_zipper();
            rz136.descend_to(&p134);
            wz133.join_into(&rz136);
          }
          {
            let mut rz137 = L2.read_zipper();
            rz137.descend_to(&p134);
            wz133.join_into(&rz137);
          }
        }
        let s138 = zp::cat(b2, &s132);
        let s139 = zp::single(&p134);
        let s140 = zp::wrap(&s139, a1);
        let s141 = zp::sub(&s138, &s140);
        let s142 = zp::inter(&s141, b3);
        let s143 = zp::take(&s142, 2, 3);
        let p145 = zp::cat_path(a1, &p134);
        let s146 = zp::single(&p145);
        let mut s130 = zp::Space::new();
        {
          let mut wz131 = s130.write_zipper();
          let g144 = { let mut z = s143.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g144 {
            wz131.join_map_into(s146.clone());
          }
        }
        let s149 = zp::take(&s142, 3, 4);
        let mut s147 = zp::Space::new();
        {
          let mut wz148 = s147.write_zipper();
          let g150 = { let mut z = s149.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g150 {
            wz148.join_map_into(s146.clone());
          }
        }
        let s151 = zp::sub(&s130, &s147);
        wz126.join_map_into(s151);
      }
    }
    let res152 = s125;
    rt.leave();
    res152
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d156 = b0.path().len();
    rt.enter();
    let mut s153 = zp::Space::new();
    {
      let mut wz154 = s153.write_zipper();
      for h155 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h155);
        let s157 = r8(rt, n0, a1, &mut *b0, b1);
        wz154.join_map_into(s157);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p160 = zp::cat_path(&b0.path()[n0..d156], b"\x01");
        let mut s158 = zp::Space::new();
        {
          let mut wz159 = s158.write_zipper();
          {
            let mut rz161 = L0.read_zipper();
            rz161.descend_to(&p160);
            wz159.join_into(&rz161);
          }
          {
            let mut rz162 = L1.read_zipper();
            rz162.descend_to(&p160);
            wz159.join_into(&rz162);
          }
          {
            let mut rz163 = L2.read_zipper();
            rz163.descend_to(&p160);
            wz159.join_into(&rz163);
          }
        }
        let s164 = zp::cat(b1, &s158);
        let s165 = zp::single(&p160);
        let s166 = zp::wrap(&s165, a1);
        let s167 = zp::sub(&s164, &s166);
        wz154.join_map_into(s167);
      }
    }
    let res168 = s153;
    rt.leave();
    res168
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x01\x01");
    let s2 = r0(rt, 2, &mut { let mut z = i.m[0].read_zipper(); z.descend_to(b"\x01\x01"); z }, &i.m[0], &s1);
    let s3 = r2(rt, 0, &mut s1.read_zipper());
    let s4 = r1(rt, 0, &mut s3.read_zipper(), &i.m[0], &s1);
    let mut s5 = s2.clone();
    zp::grow(&mut s5, s4.clone());
    let s6 = zp::wrap(&s5, b"\x01\x01");
    s6
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "7e2beb9f31ecde4e6a26", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
