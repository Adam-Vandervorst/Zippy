// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key d1221d1c4c8b830f49af
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s8 = zp::raf(b0, &L0);
    let s29 = zp::res(b0, &L0);
    let mut s6 = zp::Space::new();
    {
      let mut wz7 = s6.write_zipper();
      {
        let mut rz9 = s8.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          let hp18 = [h10];
          for h11 in (rz9.child_mask()).iter() {
            rt.tick();
            rz9.descend_to_byte(h11);
            let hp19 = [h11];
            for h12 in (rz9.child_mask()).iter() {
              rt.tick();
              rz9.descend_to_byte(h12);
              let hp20 = [h12];
              for h13 in (rz9.child_mask()).iter() {
                rt.tick();
                rz9.descend_to_byte(h13);
                let hp21 = [h13];
                for h14 in (rz9.child_mask()).iter() {
                  rt.tick();
                  rz9.descend_to_byte(h14);
                  let hp22 = [h14];
                  for h15 in (rz9.child_mask()).iter() {
                    rt.tick();
                    rz9.descend_to_byte(h15);
                    let hp23 = [h15];
                    for h16 in (rz9.child_mask()).iter() {
                      rt.tick();
                      rz9.descend_to_byte(h16);
                      let hp24 = [h16];
                      for h17 in (rz9.child_mask()).iter() {
                        rt.tick();
                        rz9.descend_to_byte(h17);
                        let hp25 = [h17];
                        let p26 = zp::cat_path(a0, &rz9.path()[0..8]);
                        let s27 = rz9.make_map();
                        let s28 = r0(rt, &p26, &s27, b1, b2, b3, b4);
                        wz7.join_map_into(s28);
                        rz9.ascend_byte();
                      }
                      rz9.ascend_byte();
                    }
                    rz9.ascend_byte();
                  }
                  rz9.ascend_byte();
                }
                rz9.ascend_byte();
              }
              rz9.ascend_byte();
            }
            rz9.ascend_byte();
          }
          rz9.ascend_byte();
        }
      }
      let g30 = { let mut z = s29.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g30 {
        let p31 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz7.descend_to(&p31);
        let p32 = zp::cat_path(b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01\x00\x01\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x00\x01\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", &p31);
        let s33 = zp::unwrap(b1, &p32);
        let s34 = zp::res(b3, &s33);
        let s35 = r1(rt, &s34);
        let s36 = zp::res(b2, &s35);
        let s37 = r1(rt, &s36);
        let s38 = zp::sub(&s37, &s33);
        let s39 = zp::inter(&s38, b4);
        wz7.join_map_into(s39);
        wz7.ascend((&p31).len());
      }
    }
    let res40 = s6;
    rt.leave();
    res40
}

fn r1(rt: &mut zp::Rt, b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s43 = zp::res(b0, &L0);
    let s53 = zp::raf(b0, &L0);
    let mut s41 = zp::Space::new();
    {
      let mut wz42 = s41.write_zipper();
      {
        let mut rz44 = s43.read_zipper();
        for h45 in (rz44.child_mask()).iter() {
          rt.tick();
          rz44.descend_to_byte(h45);
          for h46 in (rz44.child_mask()).iter() {
            rt.tick();
            rz44.descend_to_byte(h46);
            for h47 in (rz44.child_mask()).iter() {
              rt.tick();
              rz44.descend_to_byte(h47);
              for h48 in (rz44.child_mask()).iter() {
                rt.tick();
                rz44.descend_to_byte(h48);
                for h49 in (rz44.child_mask()).iter() {
                  rt.tick();
                  rz44.descend_to_byte(h49);
                  for h50 in (rz44.child_mask()).iter() {
                    rt.tick();
                    rz44.descend_to_byte(h50);
                    for h51 in (rz44.child_mask()).iter() {
                      rt.tick();
                      rz44.descend_to_byte(h51);
                      for h52 in (rz44.child_mask()).iter() {
                        rt.tick();
                        rz44.descend_to_byte(h52);
                        wz42.join_into(&rz44);
                        rz44.ascend_byte();
                      }
                      rz44.ascend_byte();
                    }
                    rz44.ascend_byte();
                  }
                  rz44.ascend_byte();
                }
                rz44.ascend_byte();
              }
              rz44.ascend_byte();
            }
            rz44.ascend_byte();
          }
          rz44.ascend_byte();
        }
      }
      {
        let mut rz54 = s53.read_zipper();
        for h55 in (rz54.child_mask()).iter() {
          rt.tick();
          rz54.descend_to_byte(h55);
          for h56 in (rz54.child_mask()).iter() {
            rt.tick();
            rz54.descend_to_byte(h56);
            for h57 in (rz54.child_mask()).iter() {
              rt.tick();
              rz54.descend_to_byte(h57);
              for h58 in (rz54.child_mask()).iter() {
                rt.tick();
                rz54.descend_to_byte(h58);
                for h59 in (rz54.child_mask()).iter() {
                  rt.tick();
                  rz54.descend_to_byte(h59);
                  for h60 in (rz54.child_mask()).iter() {
                    rt.tick();
                    rz54.descend_to_byte(h60);
                    for h61 in (rz54.child_mask()).iter() {
                      rt.tick();
                      rz54.descend_to_byte(h61);
                      for h62 in (rz54.child_mask()).iter() {
                        rt.tick();
                        rz54.descend_to_byte(h62);
                        let s63 = rz54.make_map();
                        let s64 = r1(rt, &s63);
                        wz42.join_map_into(s64);
                        rz54.ascend_byte();
                      }
                      rz54.ascend_byte();
                    }
                    rz54.ascend_byte();
                  }
                  rz54.ascend_byte();
                }
                rz54.ascend_byte();
              }
              rz54.ascend_byte();
            }
            rz54.ascend_byte();
          }
          rz54.ascend_byte();
        }
      }
    }
    let res65 = s41;
    rt.leave();
    res65
}

pub fn init() { std::sync::LazyLock::force(&L0); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[1], b"\x00\x01\x01\x01\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x00\x01\x01\x01\x00\x00\x01\x00\x00\x01\x01\x00\x00\x01\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    let s2 = zp::unwrap(&i.m[1], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01\x00\x01\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x01\x00\x01\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    let s3 = zp::unwrap(&i.m[1], b"\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x00\x01\x00\x01\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00");
    let s4 = r0(rt, b"", &i.m[0], &i.m[1], &s1, &s2, &s3);
    let s5 = zp::wrap(&s4, b"\x00\x01\x00\x00\x00\x00\x00\x01\x00\x01\x01\x01\x00\x01\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    s5
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "d1221d1c4c8b830f49af", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
