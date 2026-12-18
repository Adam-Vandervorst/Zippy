// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 2fe0055d66b810265915
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x03\x00\x01\x04\x00" as &[u8], b"\x02\x00\x01\x03\x00" as &[u8], b"\x03\x00\x02\x00" as &[u8], b"\x04\x00\x03\x00" as &[u8], b"\x05\x00\x04\x00" as &[u8], b"\x06\x00\x05\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x03\x00\x01\x03\x00" as &[u8], b"\x01\x04\x00\x01\x04\x00" as &[u8], b"\x02\x00\x02\x00" as &[u8], b"\x03\x00\x03\x00" as &[u8], b"\x04\x00\x04\x00" as &[u8], b"\x05\x00\x05\x00" as &[u8], b"\x06\x00\x06\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x03\x00\x02\x00" as &[u8], b"\x01\x04\x00\x01\x03\x00" as &[u8], b"\x02\x00\x03\x00" as &[u8], b"\x03\x00\x04\x00" as &[u8], b"\x04\x00\x05\x00" as &[u8], b"\x05\x00\x06\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d10 = b0.path().len();
    rt.enter();
    let mut z14 = L0.read_zipper();
    let mut z15 = L1.read_zipper();
    let mut z16 = L2.read_zipper();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      for h9 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h9);
        let p11 = zp::cat_path(&b0.path()[n0..d10], b"\x00");
        let mut s12 = zp::Space::new();
        {
          let mut wz13 = s12.write_zipper();
          z14.descend_to(&p11);
          wz13.join_into(&z14);
          z14.ascend((&p11).len());
          z15.descend_to(&p11);
          wz13.join_into(&z15);
          z15.ascend((&p11).len());
          z16.descend_to(&p11);
          wz13.join_into(&z16);
          z16.ascend((&p11).len());
        }
        let s17 = r3(rt, d10 + 1, &p11, &mut *b0, b1, &s12, b2);
        wz8.join_map_into(s17);
        b0.ascend_byte();
      }
      for h18 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h18);
        let s19 = r0(rt, n0, &mut *b0, b1, b2);
        wz8.join_map_into(s19);
        b0.ascend_byte();
      }
    }
    let res20 = s7;
    rt.leave();
    res20
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    let d24 = b0.path().len();
    rt.enter();
    let mut z28 = L0.read_zipper();
    let mut z29 = L1.read_zipper();
    let mut z30 = L2.read_zipper();
    let mut s21 = zp::Space::new();
    {
      let mut wz22 = s21.write_zipper();
      for h23 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h23);
        let p25 = zp::cat_path(&b0.path()[n0..d24], b"\x00");
        let mut s26 = zp::Space::new();
        {
          let mut wz27 = s26.write_zipper();
          z28.descend_to(&p25);
          wz27.join_into(&z28);
          z28.ascend((&p25).len());
          z29.descend_to(&p25);
          wz27.join_into(&z29);
          z29.ascend((&p25).len());
          z30.descend_to(&p25);
          wz27.join_into(&z30);
          z30.ascend((&p25).len());
        }
        let s31 = r4(rt, d24 + 1, &p25, &mut *b0, b1, &s26, b2);
        wz22.join_map_into(s31);
        b0.ascend_byte();
      }
      for h32 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h32);
        let s33 = r1(rt, n0, &mut *b0, b1, b2);
        wz22.join_map_into(s33);
        b0.ascend_byte();
      }
    }
    let res34 = s21;
    rt.leave();
    res34
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d38 = b0.path().len();
    rt.enter();
    let mut z42 = L0.read_zipper();
    let mut z43 = L1.read_zipper();
    let mut z44 = L2.read_zipper();
    let mut s35 = zp::Space::new();
    {
      let mut wz36 = s35.write_zipper();
      for h37 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h37);
        let p39 = zp::cat_path(&b0.path()[n0..d38], b"\x00");
        let mut s40 = zp::Space::new();
        {
          let mut wz41 = s40.write_zipper();
          z42.descend_to(&p39);
          wz41.join_into(&z42);
          z42.ascend((&p39).len());
          z43.descend_to(&p39);
          wz41.join_into(&z43);
          z43.ascend((&p39).len());
          z44.descend_to(&p39);
          wz41.join_into(&z44);
          z44.ascend((&p39).len());
        }
        let s45 = r5(rt, d38 + 1, &p39, &mut *b0, &s40);
        wz36.join_map_into(s45);
        b0.ascend_byte();
      }
      for h46 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h46);
        let s47 = r2(rt, n0, &mut *b0);
        wz36.join_map_into(s47);
        b0.ascend_byte();
      }
    }
    let res48 = s35;
    rt.leave();
    res48
}

fn r3(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d52 = b0.path().len();
    rt.enter();
    let mut s49 = zp::Space::new();
    {
      let mut wz50 = s49.write_zipper();
      for h51 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h51);
        let s53 = r3(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz50.join_map_into(s53);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p58 = zp::cat_path(&b0.path()[n0..d52], b"\x00");
        let mut s56 = zp::Space::new();
        {
          let mut wz57 = s56.write_zipper();
          {
            let mut rz59 = L0.read_zipper();
            rz59.descend_to(&p58);
            wz57.join_into(&rz59);
          }
          {
            let mut rz60 = L1.read_zipper();
            rz60.descend_to(&p58);
            wz57.join_into(&rz60);
          }
          {
            let mut rz61 = L2.read_zipper();
            rz61.descend_to(&p58);
            wz57.join_into(&rz61);
          }
        }
        let s62 = zp::cat(b2, &s56);
        let s63 = zp::single(&p58);
        let s64 = zp::wrap(&s63, a1);
        let s65 = zp::sub(&s62, &s64);
        let s66 = zp::inter(&s65, b3);
        let s67 = zp::take(&s66, 1, 2);
        let p69 = zp::cat_path(a1, &p58);
        let s70 = zp::single(&p69);
        let mut s54 = zp::Space::new();
        {
          let mut wz55 = s54.write_zipper();
          let g68 = { let mut z = s67.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g68 {
            wz55.join_map_into(s70.clone());
          }
        }
        let s73 = zp::take(&s66, 2, 3);
        let mut s71 = zp::Space::new();
        {
          let mut wz72 = s71.write_zipper();
          let g74 = { let mut z = s73.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g74 {
            wz72.join_map_into(s70.clone());
          }
        }
        let s75 = zp::sub(&s54, &s71);
        wz50.join_map_into(s75);
      }
    }
    let res76 = s49;
    rt.leave();
    res76
}

fn r4(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d80 = b0.path().len();
    rt.enter();
    let mut s77 = zp::Space::new();
    {
      let mut wz78 = s77.write_zipper();
      for h79 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h79);
        let s81 = r4(rt, n0, a1, &mut *b0, b1, b2, b3);
        wz78.join_map_into(s81);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p86 = zp::cat_path(&b0.path()[n0..d80], b"\x00");
        let mut s84 = zp::Space::new();
        {
          let mut wz85 = s84.write_zipper();
          {
            let mut rz87 = L0.read_zipper();
            rz87.descend_to(&p86);
            wz85.join_into(&rz87);
          }
          {
            let mut rz88 = L1.read_zipper();
            rz88.descend_to(&p86);
            wz85.join_into(&rz88);
          }
          {
            let mut rz89 = L2.read_zipper();
            rz89.descend_to(&p86);
            wz85.join_into(&rz89);
          }
        }
        let s90 = zp::cat(b2, &s84);
        let s91 = zp::single(&p86);
        let s92 = zp::wrap(&s91, a1);
        let s93 = zp::sub(&s90, &s92);
        let s94 = zp::inter(&s93, b3);
        let s95 = zp::take(&s94, 2, 3);
        let p97 = zp::cat_path(a1, &p86);
        let s98 = zp::single(&p97);
        let mut s82 = zp::Space::new();
        {
          let mut wz83 = s82.write_zipper();
          let g96 = { let mut z = s95.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g96 {
            wz83.join_map_into(s98.clone());
          }
        }
        let s101 = zp::take(&s94, 3, 4);
        let mut s99 = zp::Space::new();
        {
          let mut wz100 = s99.write_zipper();
          let g102 = { let mut z = s101.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g102 {
            wz100.join_map_into(s98.clone());
          }
        }
        let s103 = zp::sub(&s82, &s99);
        wz78.join_map_into(s103);
      }
    }
    let res104 = s77;
    rt.leave();
    res104
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d108 = b0.path().len();
    rt.enter();
    let mut s105 = zp::Space::new();
    {
      let mut wz106 = s105.write_zipper();
      for h107 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h107);
        let s109 = r5(rt, n0, a1, &mut *b0, b1);
        wz106.join_map_into(s109);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p112 = zp::cat_path(&b0.path()[n0..d108], b"\x00");
        let mut s110 = zp::Space::new();
        {
          let mut wz111 = s110.write_zipper();
          {
            let mut rz113 = L0.read_zipper();
            rz113.descend_to(&p112);
            wz111.join_into(&rz113);
          }
          {
            let mut rz114 = L1.read_zipper();
            rz114.descend_to(&p112);
            wz111.join_into(&rz114);
          }
          {
            let mut rz115 = L2.read_zipper();
            rz115.descend_to(&p112);
            wz111.join_into(&rz115);
          }
        }
        let s116 = zp::cat(b1, &s110);
        let s117 = zp::single(&p112);
        let s118 = zp::wrap(&s117, a1);
        let s119 = zp::sub(&s116, &s118);
        wz106.join_map_into(s119);
      }
    }
    let res120 = s105;
    rt.leave();
    res120
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x07\x08\x09\x09\x00");
    let s2 = r0(rt, 5, &mut { let mut z = i.m[0].read_zipper(); z.descend_to(b"\x07\x08\x09\x09\x00"); z }, &i.m[0], &s1);
    let s3 = r2(rt, 0, &mut s1.read_zipper());
    let s4 = r1(rt, 0, &mut s3.read_zipper(), &i.m[0], &s1);
    let mut s5 = s2.clone();
    zp::grow(&mut s5, s4.clone());
    let s6 = zp::wrap(&s5, b"\x07\x08\x09\x09\x00");
    s6
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "2fe0055d66b810265915", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
