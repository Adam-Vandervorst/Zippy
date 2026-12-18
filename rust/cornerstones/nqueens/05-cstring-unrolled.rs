// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 3005e684904681122c27
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x31\x00" as &[u8], b"\x32\x00" as &[u8], b"\x33\x00" as &[u8], b"\x34\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x31\x00\x31\x00" as &[u8], b"\x32\x00\x31\x00" as &[u8], b"\x32\x00\x32\x00" as &[u8], b"\x33\x00\x31\x00" as &[u8], b"\x33\x00\x32\x00" as &[u8], b"\x33\x00\x33\x00" as &[u8], b"\x34\x00\x31\x00" as &[u8], b"\x34\x00\x32\x00" as &[u8], b"\x34\x00\x33\x00" as &[u8], b"\x34\x00\x34\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x31\x00\x31\x00\x32\x00" as &[u8], b"\x31\x00\x32\x00\x33\x00" as &[u8], b"\x31\x00\x33\x00\x34\x00" as &[u8], b"\x31\x00\x34\x00\x35\x00" as &[u8], b"\x32\x00\x31\x00\x33\x00" as &[u8], b"\x32\x00\x32\x00\x34\x00" as &[u8], b"\x32\x00\x33\x00\x35\x00" as &[u8], b"\x32\x00\x34\x00\x36\x00" as &[u8], b"\x33\x00\x31\x00\x34\x00" as &[u8], b"\x33\x00\x32\x00\x35\x00" as &[u8], b"\x33\x00\x33\x00\x36\x00" as &[u8], b"\x33\x00\x34\x00\x37\x00" as &[u8], b"\x34\x00\x31\x00\x35\x00" as &[u8], b"\x34\x00\x32\x00\x36\x00" as &[u8], b"\x34\x00\x33\x00\x37\x00" as &[u8], b"\x34\x00\x34\x00\x38\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x31\x00\x31\x00\x30\x00" as &[u8], b"\x32\x00\x31\x00\x31\x00" as &[u8], b"\x32\x00\x32\x00\x30\x00" as &[u8], b"\x33\x00\x31\x00\x32\x00" as &[u8], b"\x33\x00\x32\x00\x31\x00" as &[u8], b"\x33\x00\x33\x00\x30\x00" as &[u8], b"\x34\x00\x31\x00\x33\x00" as &[u8], b"\x34\x00\x32\x00\x32\x00" as &[u8], b"\x34\x00\x33\x00\x31\x00" as &[u8], b"\x34\x00\x34\x00\x30\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    rt.enter();
    let s112 = zp::unwrap(&L1, a2);
    let s113 = zp::cat(&s112, &s112);
    let mut s114 = zp::Space::new();
    {
      let mut wz115 = s114.write_zipper();
      let g116 = { let mut z = s112.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
      if g116 {
        wz115.descend_to(a1);
        wz115.join_map_into(L2.clone());
        wz115.ascend((a1).len());
        let p117 = zp::cat_path(b"\x00", a0);
        wz115.descend_to(&p117);
        wz115.set_val(());
        wz115.ascend((&p117).len());
        let p120 = zp::cat_path(a1, b"\x00");
        let mut s118 = zp::Space::new();
        {
          let mut wz119 = s118.write_zipper();
          {
            let mut rz121 = L3.read_zipper();
            rz121.descend_to(&p120);
            wz119.join_into(&rz121);
          }
          {
            let mut rz122 = L4.read_zipper();
            rz122.descend_to(&p120);
            wz119.join_into(&rz122);
          }
        }
        let p125 = zp::cat_path(a0, b"\x00");
        let mut s123 = zp::Space::new();
        {
          let mut wz124 = s123.write_zipper();
          {
            let mut rz126 = L3.read_zipper();
            rz126.descend_to(&p125);
            wz124.join_into(&rz126);
          }
          {
            let mut rz127 = L4.read_zipper();
            rz127.descend_to(&p125);
            wz124.join_into(&rz127);
          }
        }
        zp::cat_into(&mut wz115, &s118, &s123);
      }
    }
    let s128 = zp::inter(&s114, &s113);
    let mut z137 = L3.read_zipper();
    let mut z138 = L4.read_zipper();
    let mut s129 = zp::Space::new();
    {
      let mut wz130 = s129.write_zipper();
      {
        let mut rz131 = s112.read_zipper();
        for h132 in (rz131.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz131.descend_to_byte(h132);
          let hp133 = [h132];
          if !(rz131.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz130.descend_to(a1);
            let p134 = [h132, 0x00];
            wz130.descend_to(&p134);
            wz130.set_val(());
            wz130.ascend(2);
            wz130.ascend((a1).len());
            wz130.descend_to(&p134);
            wz130.descend_to(a0);
            wz130.set_val(());
            wz130.ascend((a0).len());
            wz130.ascend(2);
            let mut s135 = zp::Space::new();
            {
              let mut wz136 = s135.write_zipper();
              z137.descend_to(a1);
              z137.descend_to(&p134);
              wz136.join_into(&z137);
              z137.ascend((a1).len() + 2);
              z138.descend_to(a1);
              z138.descend_to(&p134);
              wz136.join_into(&z138);
              z138.ascend((a1).len() + 2);
            }
            let mut s139 = zp::Space::new();
            {
              let mut wz140 = s139.write_zipper();
              z137.descend_to(a0);
              z137.descend_to(&p134);
              wz140.join_into(&z137);
              z137.ascend((a0).len() + 2);
              z138.descend_to(a0);
              z138.descend_to(&p134);
              wz140.join_into(&z138);
              z138.ascend((a0).len() + 2);
            }
            zp::cat_into(&mut wz130, &s135, &s139);
          }
          rz131.ascend_byte();
        }
      }
    }
    let s141 = zp::inter(&s129, &s113);
    let mut s142 = s128.clone();
    zp::grow(&mut s142, s141.clone());
    let res143 = s142;
    rt.leave();
    res143
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d151 = b0.path().len();
    rt.enter();
    let mut z156 = b2.read_zipper();
    let mut z169 = b3.read_zipper();
    let mut s144 = zp::Space::new();
    {
      let mut wz145 = s144.write_zipper();
      for h146 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h146);
        b0.descend_to(b"\x33\x00");
        let s147 = b0.make_map();
        b0.ascend(2);
        let s148 = zp::sub(&L0, &s147);
        let p154 = zp::cat_path(&b0.path()[n0..d151], b"\x00");
        {
          let mut rz149 = s148.read_zipper();
          for h150 in (rz149.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz149.descend_to_byte(h150);
            let hp152 = [h150];
            if !(rz149.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p153 = [h150, 0x00];
              let p155 = zp::cat_path(&p153, &p154);
              wz145.descend_to(&p155);
              z156.descend_to(&rz149.path()[0..1]);
              wz145.join_into(&z156);
              z156.ascend(1);
              wz145.join_into(&*b0);
              wz145.ascend((&p155).len());
            }
            rz149.ascend_byte();
          }
        }
        let g157 = { let mut z = s148.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
        if g157 {
          let p158 = zp::cat_path(b"\x00", &p154);
          wz145.descend_to(&p158);
          wz145.join_map_into(b1.clone());
          wz145.join_into(&*b0);
          wz145.ascend((&p158).len());
        }
        b0.ascend_byte();
      }
      for h159 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h159);
        let hp167 = [h159];
        for h160 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h160);
          b0.descend_to(b"\x33\x00");
          let s161 = b0.make_map();
          b0.ascend(2);
          let s162 = zp::sub(&L0, &s161);
          {
            let mut rz163 = s162.read_zipper();
            for h164 in (rz163.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz163.descend_to_byte(h164);
              let hp165 = [h164];
              if !(rz163.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p166 = [h164, 0x00];
                let p168 = zp::cat_path(&p166, &b0.path()[n0..d151 + 2]);
                wz145.descend_to(&p168);
                z169.descend_to(&rz163.path()[0..1]);
                wz145.join_into(&z169);
                z169.ascend(1);
                wz145.join_into(&*b0);
                wz145.ascend((&p168).len());
              }
              rz163.ascend_byte();
            }
          }
          let g170 = { let mut z = s162.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if g170 {
            let p171 = zp::cat_path(b"\x00", &b0.path()[n0..d151 + 2]);
            wz145.descend_to(&p171);
            wz145.join_map_into(b1.clone());
            wz145.join_into(&*b0);
            wz145.ascend((&p171).len());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res172 = s144;
    rt.leave();
    res172
}

fn r2(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d182 = b0.path().len();
    rt.enter();
    let p183 = zp::cat_path(a1, &b0.path()[n0..d182]);
    let mut z186 = b2.read_zipper();
    let mut z200 = b3.read_zipper();
    let mut s173 = zp::Space::new();
    {
      let mut wz174 = s173.write_zipper();
      for h175 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h175);
        b0.descend_to(b"\x34\x00");
        let s176 = b0.make_map();
        b0.ascend(2);
        let s177 = zp::sub(&L0, &s176);
        let p184 = zp::cat_path(&p183, b"\x00");
        {
          let mut rz178 = s177.read_zipper();
          for h179 in (rz178.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz178.descend_to_byte(h179);
            let hp180 = [h179];
            if !(rz178.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p181 = [h179, 0x00];
              let p185 = zp::cat_path(&p181, &p184);
              wz174.descend_to(&p185);
              z186.descend_to(&rz178.path()[0..1]);
              wz174.join_into(&z186);
              z186.ascend(1);
              wz174.join_into(&*b0);
              wz174.ascend((&p185).len());
            }
            rz178.ascend_byte();
          }
        }
        let g187 = { let mut z = s177.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
        if g187 {
          let p188 = zp::cat_path(b"\x00", &p184);
          wz174.descend_to(&p188);
          wz174.join_map_into(b1.clone());
          wz174.join_into(&*b0);
          wz174.ascend((&p188).len());
        }
        b0.ascend_byte();
      }
      for h189 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h189);
        let hp197 = [h189];
        for h190 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h190);
          b0.descend_to(b"\x34\x00");
          let s191 = b0.make_map();
          b0.ascend(2);
          let s192 = zp::sub(&L0, &s191);
          let p198 = zp::cat_path(&p183, &b0.path()[d182..d182 + 2]);
          {
            let mut rz193 = s192.read_zipper();
            for h194 in (rz193.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz193.descend_to_byte(h194);
              let hp195 = [h194];
              if !(rz193.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p196 = [h194, 0x00];
                let p199 = zp::cat_path(&p196, &p198);
                wz174.descend_to(&p199);
                z200.descend_to(&rz193.path()[0..1]);
                wz174.join_into(&z200);
                z200.ascend(1);
                wz174.join_into(&*b0);
                wz174.ascend((&p199).len());
              }
              rz193.ascend_byte();
            }
          }
          let g201 = { let mut z = s192.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if g201 {
            let p202 = zp::cat_path(b"\x00", &p198);
            wz174.descend_to(&p202);
            wz174.join_map_into(b1.clone());
            wz174.join_into(&*b0);
            wz174.ascend((&p202).len());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res203 = s173;
    rt.leave();
    res203
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          let hp11 = [h10];
          if !(rz9.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p12 = [h10, 0x00];
            wz8.descend_to(&p12);
            let s13 = r0(rt, &p12, b"\x31\x00", b"\x34\x00");
            wz8.join_map_into(s13);
            wz8.ascend(2);
          }
          rz9.ascend_byte();
        }
      }
    }
    let lz22 = std::cell::OnceCell::<zp::Space>::new();
    let mk23 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s24 = zp::Space::new();
      {
        let mut wz25 = s24.write_zipper();
        {
          let mut rz26 = L0.read_zipper();
          for h27 in (rz26.child_mask()).iter() {
            rt.tick();
            wz25.descend_to_byte(h27);
            let hp28 = [h27];
            let p29 = [h27, 0x00];
            let s30 = r0(rt, &p29, b"\x32\x00", b"\x34\x00");
            wz25.join_map_into(s30);
            wz25.ascend_byte();
          }
        }
      }
      s24
    };
    let lz34 = std::cell::OnceCell::<zp::Space>::new();
    let mk35 = |rt: &mut zp::Rt| -> zp::Space {
      let s36 = r0(rt, b"\x00", b"\x32\x00", b"\x34\x00");
      s36
    };
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz14 = s7.read_zipper();
        for h15 in (rz14.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz14.descend_to_byte(h15);
          rz14.descend_to(b"\x32\x00");
          let s16 = rz14.make_map();
          rz14.ascend(2);
          let s17 = zp::sub(&L0, &s16);
          {
            let mut rz18 = s17.read_zipper();
            for h19 in (rz18.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz18.descend_to_byte(h19);
              let hp20 = [h19];
              if lz22.get().is_none() { let _ = lz22.set(mk23(rt)); }
              let s31 = lz22.get().unwrap();
              if !(rz18.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p21 = [h19, 0x00, 0x00];
                wz6.descend_to(&p21);
                {
                  let mut rz32 = s31.read_zipper();
                  rz32.descend_to(&rz18.path()[0..1]);
                  wz6.join_into(&rz32);
                }
                wz6.join_into(&rz14);
                wz6.ascend(3);
              }
              rz18.ascend_byte();
            }
          }
          let g33 = { let mut z = s17.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
          let s37 = lz34.get().unwrap();
          if g33 {
            wz6.descend_to(b"\x00\x00");
            wz6.join_map_into(s37.clone());
            wz6.join_into(&rz14);
            wz6.ascend(2);
          }
          rz14.ascend_byte();
        }
      }
      {
        let mut rz38 = s7.read_zipper();
        for h39 in (rz38.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz38.descend_to_byte(h39);
          let hp47 = [h39];
          for h40 in (rz38.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz38.descend_to_byte(h40);
            rz38.descend_to(b"\x32\x00");
            let s41 = rz38.make_map();
            rz38.ascend(2);
            let s42 = zp::sub(&L0, &s41);
            {
              let mut rz43 = s42.read_zipper();
              for h44 in (rz43.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz43.descend_to_byte(h44);
                let hp45 = [h44];
                if lz22.get().is_none() { let _ = lz22.set(mk23(rt)); }
                let s49 = lz22.get().unwrap();
                if !(rz43.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p46 = [h44, 0x00];
                  let p48 = [h44, 0x00, h39, 0x00];
                  wz6.descend_to(&p48);
                  {
                    let mut rz50 = s49.read_zipper();
                    rz50.descend_to(&rz43.path()[0..1]);
                    wz6.join_into(&rz50);
                  }
                  wz6.join_into(&rz38);
                  wz6.ascend(4);
                }
                rz43.ascend_byte();
              }
            }
            let g51 = { let mut z = s42.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
            if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
            let s53 = lz34.get().unwrap();
            if g51 {
              let p52 = [0x00, h39, 0x00];
              wz6.descend_to(&p52);
              wz6.join_map_into(s53.clone());
              wz6.join_into(&rz38);
              wz6.ascend(3);
            }
            rz38.ascend_byte();
          }
          rz38.ascend_byte();
        }
      }
    }
    let lz56 = std::cell::OnceCell::<zp::Space>::new();
    let mk57 = |rt: &mut zp::Rt| -> zp::Space {
      let s58 = r0(rt, b"\x00", b"\x33\x00", b"\x34\x00");
      s58
    };
    let lz60 = std::cell::OnceCell::<zp::Space>::new();
    let mk61 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s62 = zp::Space::new();
      {
        let mut wz63 = s62.write_zipper();
        {
          let mut rz64 = L0.read_zipper();
          for h65 in (rz64.child_mask()).iter() {
            rt.tick();
            wz63.descend_to_byte(h65);
            let hp66 = [h65];
            let p67 = [h65, 0x00];
            let s68 = r0(rt, &p67, b"\x33\x00", b"\x34\x00");
            wz63.join_map_into(s68);
            wz63.ascend_byte();
          }
        }
      }
      s62
    };
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz54 = s5.read_zipper();
        for h55 in (rz54.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz54.descend_to_byte(h55);
          if lz56.get().is_none() { let _ = lz56.set(mk57(rt)); }
          let s59 = lz56.get().unwrap();
          if lz60.get().is_none() { let _ = lz60.set(mk61(rt)); }
          let s69 = lz60.get().unwrap();
          let s70 = r1(rt, 0, &mut rz54, s59, s69, s69);
          wz4.join_map_into(s70);
          rz54.ascend_byte();
        }
      }
      {
        let mut rz71 = s5.read_zipper();
        for h72 in (rz71.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz71.descend_to_byte(h72);
          for h73 in (rz71.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz71.descend_to_byte(h73);
            if lz56.get().is_none() { let _ = lz56.set(mk57(rt)); }
            let s74 = lz56.get().unwrap();
            if lz60.get().is_none() { let _ = lz60.set(mk61(rt)); }
            let s75 = lz60.get().unwrap();
            let s76 = r1(rt, 0, &mut rz71, s74, s75, s75);
            wz4.join_map_into(s76);
            rz71.ascend_byte();
          }
          rz71.ascend_byte();
        }
      }
    }
    let lz80 = std::cell::OnceCell::<zp::Space>::new();
    let mk81 = |rt: &mut zp::Rt| -> zp::Space {
      let s82 = r0(rt, b"\x00", b"\x34\x00", b"\x34\x00");
      s82
    };
    let lz84 = std::cell::OnceCell::<zp::Space>::new();
    let mk85 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s86 = zp::Space::new();
      {
        let mut wz87 = s86.write_zipper();
        {
          let mut rz88 = L0.read_zipper();
          for h89 in (rz88.child_mask()).iter() {
            rt.tick();
            wz87.descend_to_byte(h89);
            let hp90 = [h89];
            let p91 = [h89, 0x00];
            let s92 = r0(rt, &p91, b"\x34\x00", b"\x34\x00");
            wz87.join_map_into(s92);
            wz87.ascend_byte();
          }
        }
      }
      s86
    };
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz77 = s3.read_zipper();
        for h78 in (rz77.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz77.descend_to_byte(h78);
          for h79 in (rz77.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz77.descend_to_byte(h79);
            if lz80.get().is_none() { let _ = lz80.set(mk81(rt)); }
            let s83 = lz80.get().unwrap();
            if lz84.get().is_none() { let _ = lz84.set(mk85(rt)); }
            let s93 = lz84.get().unwrap();
            let s94 = r2(rt, 1, b"\x00", &mut rz77, s83, s93, s93);
            wz2.join_map_into(s94);
            rz77.ascend_byte();
          }
          for h95 in (rz77.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz77.descend_to_byte(h95);
            for h96 in (rz77.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz77.descend_to_byte(h96);
              if lz80.get().is_none() { let _ = lz80.set(mk81(rt)); }
              let s97 = lz80.get().unwrap();
              if lz84.get().is_none() { let _ = lz84.set(mk85(rt)); }
              let s98 = lz84.get().unwrap();
              let s99 = r2(rt, 1, b"\x00", &mut rz77, s97, s98, s98);
              wz2.join_map_into(s99);
              rz77.ascend_byte();
            }
            rz77.ascend_byte();
          }
          rz77.ascend_byte();
        }
      }
      {
        let mut rz100 = s3.read_zipper();
        for h101 in (rz100.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz100.descend_to_byte(h101);
          for h102 in (rz100.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz100.descend_to_byte(h102);
            for h103 in (rz100.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz100.descend_to_byte(h103);
              if lz80.get().is_none() { let _ = lz80.set(mk81(rt)); }
              let s104 = lz80.get().unwrap();
              if lz84.get().is_none() { let _ = lz84.set(mk85(rt)); }
              let s105 = lz84.get().unwrap();
              let s106 = r2(rt, 2, &zp::path(&rz100.path()[0..2]), &mut rz100, s104, s105, s105);
              wz2.join_map_into(s106);
              rz100.ascend_byte();
            }
            for h107 in (rz100.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz100.descend_to_byte(h107);
              for h108 in (rz100.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz100.descend_to_byte(h108);
                if lz80.get().is_none() { let _ = lz80.set(mk81(rt)); }
                let s109 = lz80.get().unwrap();
                if lz84.get().is_none() { let _ = lz84.set(mk85(rt)); }
                let s110 = lz84.get().unwrap();
                let s111 = r2(rt, 2, &zp::path(&rz100.path()[0..2]), &mut rz100, s109, s110, s110);
                wz2.join_map_into(s111);
                rz100.ascend_byte();
              }
              rz100.ascend_byte();
            }
            rz100.ascend_byte();
          }
          rz100.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "3005e684904681122c27", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
