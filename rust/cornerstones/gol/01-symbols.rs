// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key aa536ff1c32ee6cde896
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01" as &[u8], b"\x02\x00" as &[u8], b"\x03\x02" as &[u8], b"\x04\x03" as &[u8], b"\x05\x04" as &[u8], b"\x06\x05" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00" as &[u8], b"\x01\x01" as &[u8], b"\x02\x02" as &[u8], b"\x03\x03" as &[u8], b"\x04\x04" as &[u8], b"\x05\x05" as &[u8], b"\x06\x06" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x02" as &[u8], b"\x01\x00" as &[u8], b"\x02\x03" as &[u8], b"\x03\x04" as &[u8], b"\x04\x05" as &[u8], b"\x05\x06" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut z10 = L0.read_zipper();
    let mut z11 = L1.read_zipper();
    let mut z12 = L2.read_zipper();
    let s20 = zp::unwrap(&i.m[0], b"\x07");
    let mut s32 = zp::Space::new();
    {
      let mut wz33 = s32.write_zipper();
      {
        let mut rz34 = s20.read_zipper();
        for h35 in (rz34.child_mask()).iter() {
          rt.tick();
          rz34.descend_to_byte(h35);
          let mut s37 = zp::Space::new();
          {
            let mut wz38 = s37.write_zipper();
            z10.descend_to(&rz34.path()[0..1]);
            wz38.join_into(&z10);
            z10.ascend(1);
            z11.descend_to(&rz34.path()[0..1]);
            wz38.join_into(&z11);
            z11.ascend(1);
            z12.descend_to(&rz34.path()[0..1]);
            wz38.join_into(&z12);
            z12.ascend(1);
          }
          for h36 in (rz34.child_mask()).iter() {
            rt.tick();
            let hp41 = [h36];
            let mut s39 = zp::Space::new();
            {
              let mut wz40 = s39.write_zipper();
              z10.descend_to(&hp41);
              wz40.join_into(&z10);
              z10.ascend(1);
              z11.descend_to(&hp41);
              wz40.join_into(&z11);
              z11.ascend(1);
              z12.descend_to(&hp41);
              wz40.join_into(&z12);
              z12.ascend(1);
            }
            let s42 = zp::cat(&s37, &s39);
            let s43 = zp::single(&hp41);
            let s44 = zp::wrap(&s43, &rz34.path()[0..1]);
            let s45 = zp::sub(&s42, &s44);
            wz33.join_map_into(s45);
          }
          rz34.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        rz3.descend_to(b"\x07");
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let mut s8 = zp::Space::new();
          {
            let mut wz9 = s8.write_zipper();
            z10.descend_to(&rz3.path()[1..2]);
            wz9.join_into(&z10);
            z10.ascend(1);
            z11.descend_to(&rz3.path()[1..2]);
            wz9.join_into(&z11);
            z11.ascend(1);
            z12.descend_to(&rz3.path()[1..2]);
            wz9.join_into(&z12);
            z12.ascend(1);
          }
          let hp24 = [h4];
          for h5 in (rz3.child_mask()).iter() {
            rt.tick();
            let hp15 = [h5];
            let mut s13 = zp::Space::new();
            {
              let mut wz14 = s13.write_zipper();
              z10.descend_to(&hp15);
              wz14.join_into(&z10);
              z10.ascend(1);
              z11.descend_to(&hp15);
              wz14.join_into(&z11);
              z11.ascend(1);
              z12.descend_to(&hp15);
              wz14.join_into(&z12);
              z12.ascend(1);
            }
            let s16 = zp::cat(&s8, &s13);
            let s17 = zp::single(&hp15);
            let s18 = zp::wrap(&s17, &rz3.path()[1..2]);
            let s19 = zp::sub(&s16, &s18);
            let s21 = zp::inter(&s19, &s20);
            let s22 = zp::take(&s21, 1, 2);
            let p25 = [h4, h5];
            let s26 = zp::single(&p25);
            let mut s6 = zp::Space::new();
            {
              let mut wz7 = s6.write_zipper();
              let g23 = { let mut z = s22.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g23 {
                wz7.join_map_into(s26.clone());
              }
            }
            let s29 = zp::take(&s21, 2, 3);
            let mut s27 = zp::Space::new();
            {
              let mut wz28 = s27.write_zipper();
              let g30 = { let mut z = s29.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g30 {
                wz28.join_map_into(s26.clone());
              }
            }
            let s31 = zp::sub(&s6, &s27);
            wz2.join_map_into(s31);
          }
          rz3.ascend_byte();
        }
      }
      {
        let mut rz46 = s32.read_zipper();
        for h47 in (rz46.child_mask()).iter() {
          rt.tick();
          rz46.descend_to_byte(h47);
          let mut s51 = zp::Space::new();
          {
            let mut wz52 = s51.write_zipper();
            z10.descend_to(&rz46.path()[0..1]);
            wz52.join_into(&z10);
            z10.ascend(1);
            z11.descend_to(&rz46.path()[0..1]);
            wz52.join_into(&z11);
            z11.ascend(1);
            z12.descend_to(&rz46.path()[0..1]);
            wz52.join_into(&z12);
            z12.ascend(1);
          }
          let hp63 = [h47];
          for h48 in (rz46.child_mask()).iter() {
            rt.tick();
            let hp55 = [h48];
            let mut s53 = zp::Space::new();
            {
              let mut wz54 = s53.write_zipper();
              z10.descend_to(&hp55);
              wz54.join_into(&z10);
              z10.ascend(1);
              z11.descend_to(&hp55);
              wz54.join_into(&z11);
              z11.ascend(1);
              z12.descend_to(&hp55);
              wz54.join_into(&z12);
              z12.ascend(1);
            }
            let s56 = zp::cat(&s51, &s53);
            let s57 = zp::single(&hp55);
            let s58 = zp::wrap(&s57, &rz46.path()[0..1]);
            let s59 = zp::sub(&s56, &s58);
            let s60 = zp::inter(&s59, &s20);
            let s61 = zp::take(&s60, 2, 3);
            let p64 = [h47, h48];
            let s65 = zp::single(&p64);
            let mut s49 = zp::Space::new();
            {
              let mut wz50 = s49.write_zipper();
              let g62 = { let mut z = s61.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g62 {
                wz50.join_map_into(s65.clone());
              }
            }
            let s68 = zp::take(&s60, 3, 4);
            let mut s66 = zp::Space::new();
            {
              let mut wz67 = s66.write_zipper();
              let g69 = { let mut z = s68.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g69 {
                wz67.join_map_into(s65.clone());
              }
            }
            let s70 = zp::sub(&s49, &s66);
            wz2.join_map_into(s70);
          }
          rz46.ascend_byte();
        }
      }
    }
    let s71 = zp::wrap(&s1, b"\x07");
    s71
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "aa536ff1c32ee6cde896", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
