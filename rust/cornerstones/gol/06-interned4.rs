// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 8ad8b334373363cbc36f
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x05" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x06" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x06" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut z16 = L0.read_zipper();
    let mut z17 = L1.read_zipper();
    let mut z18 = L2.read_zipper();
    let s30 = zp::unwrap(&i.m[0], b"\x00\x00\x00\x07");
    let mut s45 = zp::Space::new();
    {
      let mut wz46 = s45.write_zipper();
      {
        let mut rz47 = s30.read_zipper();
        for h48 in (rz47.child_mask()).iter() {
          rt.tick();
          rz47.descend_to_byte(h48);
          for h49 in (rz47.child_mask()).iter() {
            rt.tick();
            rz47.descend_to_byte(h49);
            for h50 in (rz47.child_mask()).iter() {
              rt.tick();
              rz47.descend_to_byte(h50);
              for h51 in (rz47.child_mask()).iter() {
                rt.tick();
                rz47.descend_to_byte(h51);
                let mut s56 = zp::Space::new();
                {
                  let mut wz57 = s56.write_zipper();
                  z16.descend_to(&rz47.path()[0..4]);
                  wz57.join_into(&z16);
                  z16.ascend(4);
                  z17.descend_to(&rz47.path()[0..4]);
                  wz57.join_into(&z17);
                  z17.ascend(4);
                  z18.descend_to(&rz47.path()[0..4]);
                  wz57.join_into(&z18);
                  z18.ascend(4);
                }
                for h52 in (rz47.child_mask()).iter() {
                  rt.tick();
                  rz47.descend_to_byte(h52);
                  let hp60 = [h52];
                  for h53 in (rz47.child_mask()).iter() {
                    rt.tick();
                    rz47.descend_to_byte(h53);
                    let hp61 = [h53];
                    for h54 in (rz47.child_mask()).iter() {
                      rt.tick();
                      rz47.descend_to_byte(h54);
                      let hp62 = [h54];
                      for h55 in (rz47.child_mask()).iter() {
                        rt.tick();
                        let hp63 = [h55];
                        let p64 = [h52, h53, h54, h55];
                        let mut s58 = zp::Space::new();
                        {
                          let mut wz59 = s58.write_zipper();
                          z16.descend_to(&p64);
                          wz59.join_into(&z16);
                          z16.ascend(4);
                          z17.descend_to(&p64);
                          wz59.join_into(&z17);
                          z17.ascend(4);
                          z18.descend_to(&p64);
                          wz59.join_into(&z18);
                          z18.ascend(4);
                        }
                        let s65 = zp::cat(&s56, &s58);
                        let s66 = zp::single(&p64);
                        let s67 = zp::wrap(&s66, &rz47.path()[0..4]);
                        let s68 = zp::sub(&s65, &s67);
                        wz46.join_map_into(s68);
                      }
                      rz47.ascend_byte();
                    }
                    rz47.ascend_byte();
                  }
                  rz47.ascend_byte();
                }
                rz47.ascend_byte();
              }
              rz47.ascend_byte();
            }
            rz47.ascend_byte();
          }
          rz47.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        rz3.descend_to(b"\x00\x00\x00\x07");
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let hp34 = [h4];
          for h5 in (rz3.child_mask()).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let hp35 = [h5];
            for h6 in (rz3.child_mask()).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let hp36 = [h6];
              for h7 in (rz3.child_mask()).iter() {
                rt.tick();
                rz3.descend_to_byte(h7);
                let mut s14 = zp::Space::new();
                {
                  let mut wz15 = s14.write_zipper();
                  z16.descend_to(&rz3.path()[4..8]);
                  wz15.join_into(&z16);
                  z16.ascend(4);
                  z17.descend_to(&rz3.path()[4..8]);
                  wz15.join_into(&z17);
                  z17.ascend(4);
                  z18.descend_to(&rz3.path()[4..8]);
                  wz15.join_into(&z18);
                  z18.ascend(4);
                }
                let hp37 = [h7];
                for h8 in (rz3.child_mask()).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h8);
                  let hp21 = [h8];
                  for h9 in (rz3.child_mask()).iter() {
                    rt.tick();
                    rz3.descend_to_byte(h9);
                    let hp22 = [h9];
                    for h10 in (rz3.child_mask()).iter() {
                      rt.tick();
                      rz3.descend_to_byte(h10);
                      let hp23 = [h10];
                      for h11 in (rz3.child_mask()).iter() {
                        rt.tick();
                        let hp24 = [h11];
                        let p25 = [h8, h9, h10, h11];
                        let mut s19 = zp::Space::new();
                        {
                          let mut wz20 = s19.write_zipper();
                          z16.descend_to(&p25);
                          wz20.join_into(&z16);
                          z16.ascend(4);
                          z17.descend_to(&p25);
                          wz20.join_into(&z17);
                          z17.ascend(4);
                          z18.descend_to(&p25);
                          wz20.join_into(&z18);
                          z18.ascend(4);
                        }
                        let s26 = zp::cat(&s14, &s19);
                        let s27 = zp::single(&p25);
                        let s28 = zp::wrap(&s27, &rz3.path()[4..8]);
                        let s29 = zp::sub(&s26, &s28);
                        let s31 = zp::inter(&s29, &s30);
                        let s32 = zp::take(&s31, 1, 2);
                        let p38 = [h4, h5, h6, h7, h8, h9, h10, h11];
                        let s39 = zp::single(&p38);
                        let mut s12 = zp::Space::new();
                        {
                          let mut wz13 = s12.write_zipper();
                          let g33 = { let mut z = s32.read_zipper(); !(z.child_mask()).is_empty_mask() };
                          if g33 {
                            wz13.join_map_into(s39.clone());
                          }
                        }
                        let s42 = zp::take(&s31, 2, 3);
                        let mut s40 = zp::Space::new();
                        {
                          let mut wz41 = s40.write_zipper();
                          let g43 = { let mut z = s42.read_zipper(); !(z.child_mask()).is_empty_mask() };
                          if g43 {
                            wz41.join_map_into(s39.clone());
                          }
                        }
                        let s44 = zp::sub(&s12, &s40);
                        wz2.join_map_into(s44);
                      }
                      rz3.ascend_byte();
                    }
                    rz3.ascend_byte();
                  }
                  rz3.ascend_byte();
                }
                rz3.ascend_byte();
              }
              rz3.ascend_byte();
            }
            rz3.ascend_byte();
          }
          rz3.ascend_byte();
        }
      }
      {
        let mut rz69 = s45.read_zipper();
        for h70 in (rz69.child_mask()).iter() {
          rt.tick();
          rz69.descend_to_byte(h70);
          let hp96 = [h70];
          for h71 in (rz69.child_mask()).iter() {
            rt.tick();
            rz69.descend_to_byte(h71);
            let hp97 = [h71];
            for h72 in (rz69.child_mask()).iter() {
              rt.tick();
              rz69.descend_to_byte(h72);
              let hp98 = [h72];
              for h73 in (rz69.child_mask()).iter() {
                rt.tick();
                rz69.descend_to_byte(h73);
                let mut s80 = zp::Space::new();
                {
                  let mut wz81 = s80.write_zipper();
                  z16.descend_to(&rz69.path()[0..4]);
                  wz81.join_into(&z16);
                  z16.ascend(4);
                  z17.descend_to(&rz69.path()[0..4]);
                  wz81.join_into(&z17);
                  z17.ascend(4);
                  z18.descend_to(&rz69.path()[0..4]);
                  wz81.join_into(&z18);
                  z18.ascend(4);
                }
                let hp99 = [h73];
                for h74 in (rz69.child_mask()).iter() {
                  rt.tick();
                  rz69.descend_to_byte(h74);
                  let hp84 = [h74];
                  for h75 in (rz69.child_mask()).iter() {
                    rt.tick();
                    rz69.descend_to_byte(h75);
                    let hp85 = [h75];
                    for h76 in (rz69.child_mask()).iter() {
                      rt.tick();
                      rz69.descend_to_byte(h76);
                      let hp86 = [h76];
                      for h77 in (rz69.child_mask()).iter() {
                        rt.tick();
                        let hp87 = [h77];
                        let p88 = [h74, h75, h76, h77];
                        let mut s82 = zp::Space::new();
                        {
                          let mut wz83 = s82.write_zipper();
                          z16.descend_to(&p88);
                          wz83.join_into(&z16);
                          z16.ascend(4);
                          z17.descend_to(&p88);
                          wz83.join_into(&z17);
                          z17.ascend(4);
                          z18.descend_to(&p88);
                          wz83.join_into(&z18);
                          z18.ascend(4);
                        }
                        let s89 = zp::cat(&s80, &s82);
                        let s90 = zp::single(&p88);
                        let s91 = zp::wrap(&s90, &rz69.path()[0..4]);
                        let s92 = zp::sub(&s89, &s91);
                        let s93 = zp::inter(&s92, &s30);
                        let s94 = zp::take(&s93, 2, 3);
                        let p100 = [h70, h71, h72, h73, h74, h75, h76, h77];
                        let s101 = zp::single(&p100);
                        let mut s78 = zp::Space::new();
                        {
                          let mut wz79 = s78.write_zipper();
                          let g95 = { let mut z = s94.read_zipper(); !(z.child_mask()).is_empty_mask() };
                          if g95 {
                            wz79.join_map_into(s101.clone());
                          }
                        }
                        let s104 = zp::take(&s93, 3, 4);
                        let mut s102 = zp::Space::new();
                        {
                          let mut wz103 = s102.write_zipper();
                          let g105 = { let mut z = s104.read_zipper(); !(z.child_mask()).is_empty_mask() };
                          if g105 {
                            wz103.join_map_into(s101.clone());
                          }
                        }
                        let s106 = zp::sub(&s78, &s102);
                        wz2.join_map_into(s106);
                      }
                      rz69.ascend_byte();
                    }
                    rz69.ascend_byte();
                  }
                  rz69.ascend_byte();
                }
                rz69.ascend_byte();
              }
              rz69.ascend_byte();
            }
            rz69.ascend_byte();
          }
          rz69.ascend_byte();
        }
      }
    }
    let s107 = zp::wrap(&s1, b"\x00\x00\x00\x07");
    s107
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "8ad8b334373363cbc36f", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
