// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 272755340ef5cff7f607
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s2 = r1(rt, b"", b2, b0);
    let s3 = zp::sub(&s2, b1);
    let mut s4 = b1.clone();
    zp::grow(&mut s4, s3.clone());
    let s5 = if zp::equal(&s4, b1) && zp::equal(&s3, b2) { zp::Space::new() } else { r0(rt, b0, &s4, &s3) };
    let mut s6 = b1.clone();
    zp::grow(&mut s6, s5.clone());
    let res7 = s6;
    rt.leave();
    res7
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s10 = zp::res(b0, &L0);
    let s24 = zp::raf(b0, &L0);
    let mut s8 = zp::Space::new();
    {
      let mut wz9 = s8.write_zipper();
      {
        let mut rz11 = s10.read_zipper();
        for h12 in (rz11.child_mask()).iter() {
          rt.tick();
          rz11.descend_to_byte(h12);
          let p20 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h13 in (rz11.child_mask()).iter() {
            rt.tick();
            rz11.descend_to_byte(h13);
            for h14 in (rz11.child_mask()).iter() {
              rt.tick();
              rz11.descend_to_byte(h14);
              for h15 in (rz11.child_mask()).iter() {
                rt.tick();
                rz11.descend_to_byte(h15);
                for h16 in (rz11.child_mask()).iter() {
                  rt.tick();
                  rz11.descend_to_byte(h16);
                  for h17 in (rz11.child_mask()).iter() {
                    rt.tick();
                    rz11.descend_to_byte(h17);
                    for h18 in (rz11.child_mask()).iter() {
                      rt.tick();
                      rz11.descend_to_byte(h18);
                      for h19 in (rz11.child_mask()).iter() {
                        rt.tick();
                        rz11.descend_to_byte(h19);
                        wz9.descend_to(&p20);
                        let s21 = rz11.make_map();
                        let s22 = zp::res(b1, &s21);
                        let s23 = r2(rt, &s22);
                        wz9.join_map_into(s23);
                        wz9.ascend((&p20).len());
                        rz11.ascend_byte();
                      }
                      rz11.ascend_byte();
                    }
                    rz11.ascend_byte();
                  }
                  rz11.ascend_byte();
                }
                rz11.ascend_byte();
              }
              rz11.ascend_byte();
            }
            rz11.ascend_byte();
          }
          rz11.ascend_byte();
        }
      }
      {
        let mut rz25 = s24.read_zipper();
        for h26 in (rz25.child_mask()).iter() {
          rt.tick();
          rz25.descend_to_byte(h26);
          let hp34 = [h26];
          for h27 in (rz25.child_mask()).iter() {
            rt.tick();
            rz25.descend_to_byte(h27);
            let hp35 = [h27];
            for h28 in (rz25.child_mask()).iter() {
              rt.tick();
              rz25.descend_to_byte(h28);
              let hp36 = [h28];
              for h29 in (rz25.child_mask()).iter() {
                rt.tick();
                rz25.descend_to_byte(h29);
                let hp37 = [h29];
                for h30 in (rz25.child_mask()).iter() {
                  rt.tick();
                  rz25.descend_to_byte(h30);
                  let hp38 = [h30];
                  for h31 in (rz25.child_mask()).iter() {
                    rt.tick();
                    rz25.descend_to_byte(h31);
                    let hp39 = [h31];
                    for h32 in (rz25.child_mask()).iter() {
                      rt.tick();
                      rz25.descend_to_byte(h32);
                      let hp40 = [h32];
                      for h33 in (rz25.child_mask()).iter() {
                        rt.tick();
                        rz25.descend_to_byte(h33);
                        let hp41 = [h33];
                        let p42 = zp::cat_path(a0, &rz25.path()[0..8]);
                        let s43 = rz25.make_map();
                        let s44 = r1(rt, &p42, &s43, b1);
                        wz9.join_map_into(s44);
                        rz25.ascend_byte();
                      }
                      rz25.ascend_byte();
                    }
                    rz25.ascend_byte();
                  }
                  rz25.ascend_byte();
                }
                rz25.ascend_byte();
              }
              rz25.ascend_byte();
            }
            rz25.ascend_byte();
          }
          rz25.ascend_byte();
        }
      }
    }
    let res45 = s8;
    rt.leave();
    res45
}

fn r2(rt: &mut zp::Rt, b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s48 = zp::res(b0, &L0);
    let s58 = zp::raf(b0, &L0);
    let mut s46 = zp::Space::new();
    {
      let mut wz47 = s46.write_zipper();
      {
        let mut rz49 = s48.read_zipper();
        for h50 in (rz49.child_mask()).iter() {
          rt.tick();
          rz49.descend_to_byte(h50);
          for h51 in (rz49.child_mask()).iter() {
            rt.tick();
            rz49.descend_to_byte(h51);
            for h52 in (rz49.child_mask()).iter() {
              rt.tick();
              rz49.descend_to_byte(h52);
              for h53 in (rz49.child_mask()).iter() {
                rt.tick();
                rz49.descend_to_byte(h53);
                for h54 in (rz49.child_mask()).iter() {
                  rt.tick();
                  rz49.descend_to_byte(h54);
                  for h55 in (rz49.child_mask()).iter() {
                    rt.tick();
                    rz49.descend_to_byte(h55);
                    for h56 in (rz49.child_mask()).iter() {
                      rt.tick();
                      rz49.descend_to_byte(h56);
                      for h57 in (rz49.child_mask()).iter() {
                        rt.tick();
                        rz49.descend_to_byte(h57);
                        wz47.join_into(&rz49);
                        rz49.ascend_byte();
                      }
                      rz49.ascend_byte();
                    }
                    rz49.ascend_byte();
                  }
                  rz49.ascend_byte();
                }
                rz49.ascend_byte();
              }
              rz49.ascend_byte();
            }
            rz49.ascend_byte();
          }
          rz49.ascend_byte();
        }
      }
      {
        let mut rz59 = s58.read_zipper();
        for h60 in (rz59.child_mask()).iter() {
          rt.tick();
          rz59.descend_to_byte(h60);
          for h61 in (rz59.child_mask()).iter() {
            rt.tick();
            rz59.descend_to_byte(h61);
            for h62 in (rz59.child_mask()).iter() {
              rt.tick();
              rz59.descend_to_byte(h62);
              for h63 in (rz59.child_mask()).iter() {
                rt.tick();
                rz59.descend_to_byte(h63);
                for h64 in (rz59.child_mask()).iter() {
                  rt.tick();
                  rz59.descend_to_byte(h64);
                  for h65 in (rz59.child_mask()).iter() {
                    rt.tick();
                    rz59.descend_to_byte(h65);
                    for h66 in (rz59.child_mask()).iter() {
                      rt.tick();
                      rz59.descend_to_byte(h66);
                      for h67 in (rz59.child_mask()).iter() {
                        rt.tick();
                        rz59.descend_to_byte(h67);
                        let s68 = rz59.make_map();
                        let s69 = r2(rt, &s68);
                        wz47.join_map_into(s69);
                        rz59.ascend_byte();
                      }
                      rz59.ascend_byte();
                    }
                    rz59.ascend_byte();
                  }
                  rz59.ascend_byte();
                }
                rz59.ascend_byte();
              }
              rz59.ascend_byte();
            }
            rz59.ascend_byte();
          }
          rz59.ascend_byte();
        }
      }
    }
    let res70 = s46;
    rt.leave();
    res70
}

pub fn init() { std::sync::LazyLock::force(&L0); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "272755340ef5cff7f607", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
