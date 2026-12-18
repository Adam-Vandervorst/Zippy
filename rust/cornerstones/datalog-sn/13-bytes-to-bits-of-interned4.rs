// cornerstone datalog-sn: semi-naive transitive closure: a self-recursive routine whose delta argument shrinks to empty
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 1c239331ee08705ffbe3
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"edges", 3 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn f53(rt: &mut zp::Rt, q26: &zp::Space, q31: &[u8], q48: &[u8], q49: &zp::Space, q50: &zp::Space, q51: &zp::Space, q52: &zp::Space) -> zp::Space {
    let mut s54 = zp::Space::new();
    {
      let mut wz55 = s54.write_zipper();
      {
        let mut rz56 = q26.read_zipper();
        for h57 in (rz56.child_mask()).iter() {
          rt.tick();
          rz56.descend_to_byte(h57);
          let hp69 = [h57];
          let p70 = zp::cat_path(q31, &hp69);
          for h58 in (rz56.child_mask()).iter() {
            rt.tick();
            rz56.descend_to_byte(h58);
            let hp71 = [h58];
            let p72 = zp::cat_path(&p70, &hp71);
            for h59 in (rz56.child_mask()).iter() {
              rt.tick();
              rz56.descend_to_byte(h59);
              let hp73 = [h59];
              let p74 = zp::cat_path(&p72, &hp73);
              for h60 in (rz56.child_mask()).iter() {
                rt.tick();
                rz56.descend_to_byte(h60);
                let hp75 = [h60];
                let p76 = zp::cat_path(&p74, &hp75);
                let p77 = zp::cat_path(q48, &p76);
                for h61 in (rz56.child_mask()).iter() {
                  rt.tick();
                  rz56.descend_to_byte(h61);
                  let hp78 = [h61];
                  for h62 in (rz56.child_mask()).iter() {
                    rt.tick();
                    rz56.descend_to_byte(h62);
                    let hp79 = [h62];
                    for h63 in (rz56.child_mask()).iter() {
                      rt.tick();
                      rz56.descend_to_byte(h63);
                      let hp80 = [h63];
                      for h64 in (rz56.child_mask()).iter() {
                        rt.tick();
                        rz56.descend_to_byte(h64);
                        let hp81 = [h64];
                        for h65 in (rz56.child_mask()).iter() {
                          rt.tick();
                          rz56.descend_to_byte(h65);
                          let hp82 = [h65];
                          for h66 in (rz56.child_mask()).iter() {
                            rt.tick();
                            rz56.descend_to_byte(h66);
                            let hp83 = [h66];
                            for h67 in (rz56.child_mask()).iter() {
                              rt.tick();
                              rz56.descend_to_byte(h67);
                              let hp84 = [h67];
                              for h68 in (rz56.child_mask()).iter() {
                                rt.tick();
                                rz56.descend_to_byte(h68);
                                let hp85 = [h68];
                                let p86 = zp::cat_path(&p77, &rz56.path()[4..12]);
                                wz55.descend_to(&p86);
                                let s87 = rz56.make_map();
                                let s88 = zp::res(q49, &s87);
                                let s89 = zp::tails_union(&s88);
                                let s90 = zp::tails_union(&s89);
                                let s91 = zp::tails_union(&s90);
                                let s92 = zp::tails_union(&s91);
                                let s93 = zp::tails_union(&s92);
                                let s94 = zp::tails_union(&s93);
                                let s95 = zp::tails_union(&s94);
                                let s96 = zp::tails_union(&s95);
                                let s97 = zp::tails_union(&s96);
                                let s98 = zp::tails_union(&s97);
                                let s99 = zp::tails_union(&s98);
                                let s100 = zp::tails_union(&s99);
                                let s101 = zp::tails_union(&s100);
                                let s102 = zp::tails_union(&s101);
                                let s103 = zp::tails_union(&s102);
                                let s104 = zp::tails_union(&s103);
                                let s105 = zp::tails_union(&s104);
                                let s106 = zp::tails_union(&s105);
                                let s107 = zp::tails_union(&s106);
                                let s108 = zp::tails_union(&s107);
                                let s109 = zp::tails_union(&s108);
                                let s110 = zp::tails_union(&s109);
                                let s111 = zp::tails_union(&s110);
                                let s112 = zp::tails_union(&s111);
                                let s113 = zp::tails_union(&s112);
                                let s114 = zp::tails_union(&s113);
                                let s115 = zp::tails_union(&s114);
                                let s116 = zp::tails_union(&s115);
                                let s117 = zp::tails_union(&s116);
                                let s118 = zp::tails_union(&s117);
                                let s119 = zp::tails_union(&s118);
                                let s120 = zp::tails_union(&s119);
                                wz55.join_map_into(s120);
                                wz55.ascend((&p86).len());
                                rz56.ascend_byte();
                              }
                              rz56.ascend_byte();
                            }
                            rz56.ascend_byte();
                          }
                          rz56.ascend_byte();
                        }
                        rz56.ascend_byte();
                      }
                      rz56.ascend_byte();
                    }
                    rz56.ascend_byte();
                  }
                  rz56.ascend_byte();
                }
                rz56.ascend_byte();
              }
              rz56.ascend_byte();
            }
            rz56.ascend_byte();
          }
          rz56.ascend_byte();
        }
      }
    }
    s54
}

fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = b2.read_zipper();
        for h5 in (rz4.child_mask()).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          let hp32 = [h5];
          for h6 in (rz4.child_mask()).iter() {
            rt.tick();
            rz4.descend_to_byte(h6);
            let hp33 = [h6];
            for h7 in (rz4.child_mask()).iter() {
              rt.tick();
              rz4.descend_to_byte(h7);
              let hp34 = [h7];
              for h8 in (rz4.child_mask()).iter() {
                rt.tick();
                rz4.descend_to_byte(h8);
                let hp35 = [h8];
                for h9 in (rz4.child_mask()).iter() {
                  rt.tick();
                  rz4.descend_to_byte(h9);
                  let hp36 = [h9];
                  for h10 in (rz4.child_mask()).iter() {
                    rt.tick();
                    rz4.descend_to_byte(h10);
                    let hp37 = [h10];
                    for h11 in (rz4.child_mask()).iter() {
                      rt.tick();
                      rz4.descend_to_byte(h11);
                      let hp38 = [h11];
                      for h12 in (rz4.child_mask()).iter() {
                        rt.tick();
                        rz4.descend_to_byte(h12);
                        let hp39 = [h12];
                        for h13 in (rz4.child_mask()).iter() {
                          rt.tick();
                          rz4.descend_to_byte(h13);
                          let hp40 = [h13];
                          for h14 in (rz4.child_mask()).iter() {
                            rt.tick();
                            rz4.descend_to_byte(h14);
                            let hp41 = [h14];
                            for h15 in (rz4.child_mask()).iter() {
                              rt.tick();
                              rz4.descend_to_byte(h15);
                              let hp42 = [h15];
                              for h16 in (rz4.child_mask()).iter() {
                                rt.tick();
                                rz4.descend_to_byte(h16);
                                let hp43 = [h16];
                                for h17 in (rz4.child_mask()).iter() {
                                  rt.tick();
                                  rz4.descend_to_byte(h17);
                                  let hp44 = [h17];
                                  for h18 in (rz4.child_mask()).iter() {
                                    rt.tick();
                                    rz4.descend_to_byte(h18);
                                    let hp45 = [h18];
                                    for h19 in (rz4.child_mask()).iter() {
                                      rt.tick();
                                      rz4.descend_to_byte(h19);
                                      let hp46 = [h19];
                                      for h20 in (rz4.child_mask()).iter() {
                                        rt.tick();
                                        rz4.descend_to_byte(h20);
                                        let hp47 = [h20];
                                        for h21 in (rz4.child_mask()).iter() {
                                          rt.tick();
                                          rz4.descend_to_byte(h21);
                                          let hp27 = [h21];
                                          for h22 in (rz4.child_mask()).iter() {
                                            rt.tick();
                                            rz4.descend_to_byte(h22);
                                            let hp28 = [h22];
                                            for h23 in (rz4.child_mask()).iter() {
                                              rt.tick();
                                              rz4.descend_to_byte(h23);
                                              let hp29 = [h23];
                                              for h24 in (rz4.child_mask()).iter() {
                                                rt.tick();
                                                rz4.descend_to_byte(h24);
                                                let s25 = rz4.make_map();
                                                let hp30 = [h24];
                                                let s121 = f53(rt, &s25, &rz4.path()[16..20], &rz4.path()[0..16], b0, b0, b1, b2);
                                                wz3.join_map_into(s121);
                                                rz4.ascend_byte();
                                              }
                                              rz4.ascend_byte();
                                            }
                                            rz4.ascend_byte();
                                          }
                                          rz4.ascend_byte();
                                        }
                                        rz4.ascend_byte();
                                      }
                                      rz4.ascend_byte();
                                    }
                                    rz4.ascend_byte();
                                  }
                                  rz4.ascend_byte();
                                }
                                rz4.ascend_byte();
                              }
                              rz4.ascend_byte();
                            }
                            rz4.ascend_byte();
                          }
                          rz4.ascend_byte();
                        }
                        rz4.ascend_byte();
                      }
                      rz4.ascend_byte();
                    }
                    rz4.ascend_byte();
                  }
                  rz4.ascend_byte();
                }
                rz4.ascend_byte();
              }
              rz4.ascend_byte();
            }
            rz4.ascend_byte();
          }
          rz4.ascend_byte();
        }
      }
    }
    let s122 = zp::sub(&s2, b1);
    let mut s123 = b1.clone();
    zp::grow(&mut s123, s122.clone());
    let s124 = if zp::equal(&s123, b1) && zp::equal(&s122, b2) { zp::Space::new() } else { r0(rt, b0, &s123, &s122) };
    let mut s125 = b1.clone();
    zp::grow(&mut s125, s124.clone());
    let res126 = s125;
    rt.leave();
    res126
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, &i.m[0], &i.m[0], &i.m[0]);
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "1c239331ee08705ffbe3", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
