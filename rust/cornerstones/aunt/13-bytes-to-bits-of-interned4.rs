// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 9dec85d342a4750ced45
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
fn f55(rt: &mut zp::Rt, q25: &zp::Space, q30: &[u8], q47: &[u8], q48: &zp::Space, q50: &zp::Space, q52: &zp::Space, q54: &zp::Space) -> zp::Space {
    let mut s56 = zp::Space::new();
    {
      let mut wz57 = s56.write_zipper();
      {
        let mut rz58 = q25.read_zipper();
        for h59 in (rz58.child_mask()).iter() {
          rt.tick();
          rz58.descend_to_byte(h59);
          let hp71 = [h59];
          let p72 = zp::cat_path(q30, &hp71);
          for h60 in (rz58.child_mask()).iter() {
            rt.tick();
            rz58.descend_to_byte(h60);
            let hp73 = [h60];
            let p74 = zp::cat_path(&p72, &hp73);
            for h61 in (rz58.child_mask()).iter() {
              rt.tick();
              rz58.descend_to_byte(h61);
              let hp75 = [h61];
              let p76 = zp::cat_path(&p74, &hp75);
              for h62 in (rz58.child_mask()).iter() {
                rt.tick();
                rz58.descend_to_byte(h62);
                let hp77 = [h62];
                let p78 = zp::cat_path(&p76, &hp77);
                let p79 = zp::cat_path(q47, &p78);
                for h63 in (rz58.child_mask()).iter() {
                  rt.tick();
                  rz58.descend_to_byte(h63);
                  let hp80 = [h63];
                  for h64 in (rz58.child_mask()).iter() {
                    rt.tick();
                    rz58.descend_to_byte(h64);
                    let hp81 = [h64];
                    for h65 in (rz58.child_mask()).iter() {
                      rt.tick();
                      rz58.descend_to_byte(h65);
                      let hp82 = [h65];
                      for h66 in (rz58.child_mask()).iter() {
                        rt.tick();
                        rz58.descend_to_byte(h66);
                        let hp83 = [h66];
                        for h67 in (rz58.child_mask()).iter() {
                          rt.tick();
                          rz58.descend_to_byte(h67);
                          let hp84 = [h67];
                          for h68 in (rz58.child_mask()).iter() {
                            rt.tick();
                            rz58.descend_to_byte(h68);
                            let hp85 = [h68];
                            for h69 in (rz58.child_mask()).iter() {
                              rt.tick();
                              rz58.descend_to_byte(h69);
                              let hp86 = [h69];
                              for h70 in (rz58.child_mask()).iter() {
                                rt.tick();
                                let hp87 = [h70];
                                let p88 = [h63, h64, h65, h66, h67, h68, h69, h70];
                                let p89 = zp::cat_path(&p79, &p88);
                                wz57.descend_to(&p89);
                                let p90 = zp::cat_path(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00", &p89);
                                let s91 = zp::unwrap(q48, &p90);
                                let s92 = zp::res(q50, &s91);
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
                                let s121 = zp::tails_union(&s120);
                                let s122 = zp::tails_union(&s121);
                                let s123 = zp::tails_union(&s122);
                                let s124 = zp::tails_union(&s123);
                                let s125 = zp::res(q52, &s124);
                                let s126 = zp::tails_union(&s125);
                                let s127 = zp::tails_union(&s126);
                                let s128 = zp::tails_union(&s127);
                                let s129 = zp::tails_union(&s128);
                                let s130 = zp::tails_union(&s129);
                                let s131 = zp::tails_union(&s130);
                                let s132 = zp::tails_union(&s131);
                                let s133 = zp::tails_union(&s132);
                                let s134 = zp::tails_union(&s133);
                                let s135 = zp::tails_union(&s134);
                                let s136 = zp::tails_union(&s135);
                                let s137 = zp::tails_union(&s136);
                                let s138 = zp::tails_union(&s137);
                                let s139 = zp::tails_union(&s138);
                                let s140 = zp::tails_union(&s139);
                                let s141 = zp::tails_union(&s140);
                                let s142 = zp::tails_union(&s141);
                                let s143 = zp::tails_union(&s142);
                                let s144 = zp::tails_union(&s143);
                                let s145 = zp::tails_union(&s144);
                                let s146 = zp::tails_union(&s145);
                                let s147 = zp::tails_union(&s146);
                                let s148 = zp::tails_union(&s147);
                                let s149 = zp::tails_union(&s148);
                                let s150 = zp::tails_union(&s149);
                                let s151 = zp::tails_union(&s150);
                                let s152 = zp::tails_union(&s151);
                                let s153 = zp::tails_union(&s152);
                                let s154 = zp::tails_union(&s153);
                                let s155 = zp::tails_union(&s154);
                                let s156 = zp::tails_union(&s155);
                                let s157 = zp::tails_union(&s156);
                                let s158 = zp::sub(&s157, &s91);
                                let s159 = zp::inter(&s158, q54);
                                wz57.join_map_into(s159);
                                wz57.ascend((&p89).len());
                              }
                              rz58.ascend_byte();
                            }
                            rz58.ascend_byte();
                          }
                          rz58.ascend_byte();
                        }
                        rz58.ascend_byte();
                      }
                      rz58.ascend_byte();
                    }
                    rz58.ascend_byte();
                  }
                  rz58.ascend_byte();
                }
                rz58.ascend_byte();
              }
              rz58.ascend_byte();
            }
            rz58.ascend_byte();
          }
          rz58.ascend_byte();
        }
      }
    }
    s56
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s49 = zp::unwrap(&i.m[1], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00");
    let s51 = zp::unwrap(&i.m[1], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01");
    let s53 = zp::unwrap(&i.m[1], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x01");
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask()).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let hp31 = [h4];
          for h5 in (rz3.child_mask()).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let hp32 = [h5];
            for h6 in (rz3.child_mask()).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let hp33 = [h6];
              for h7 in (rz3.child_mask()).iter() {
                rt.tick();
                rz3.descend_to_byte(h7);
                let hp34 = [h7];
                for h8 in (rz3.child_mask()).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h8);
                  let hp35 = [h8];
                  for h9 in (rz3.child_mask()).iter() {
                    rt.tick();
                    rz3.descend_to_byte(h9);
                    let hp36 = [h9];
                    for h10 in (rz3.child_mask()).iter() {
                      rt.tick();
                      rz3.descend_to_byte(h10);
                      let hp37 = [h10];
                      for h11 in (rz3.child_mask()).iter() {
                        rt.tick();
                        rz3.descend_to_byte(h11);
                        let hp38 = [h11];
                        for h12 in (rz3.child_mask()).iter() {
                          rt.tick();
                          rz3.descend_to_byte(h12);
                          let hp39 = [h12];
                          for h13 in (rz3.child_mask()).iter() {
                            rt.tick();
                            rz3.descend_to_byte(h13);
                            let hp40 = [h13];
                            for h14 in (rz3.child_mask()).iter() {
                              rt.tick();
                              rz3.descend_to_byte(h14);
                              let hp41 = [h14];
                              for h15 in (rz3.child_mask()).iter() {
                                rt.tick();
                                rz3.descend_to_byte(h15);
                                let hp42 = [h15];
                                for h16 in (rz3.child_mask()).iter() {
                                  rt.tick();
                                  rz3.descend_to_byte(h16);
                                  let hp43 = [h16];
                                  for h17 in (rz3.child_mask()).iter() {
                                    rt.tick();
                                    rz3.descend_to_byte(h17);
                                    let hp44 = [h17];
                                    for h18 in (rz3.child_mask()).iter() {
                                      rt.tick();
                                      rz3.descend_to_byte(h18);
                                      let hp45 = [h18];
                                      for h19 in (rz3.child_mask()).iter() {
                                        rt.tick();
                                        rz3.descend_to_byte(h19);
                                        let hp46 = [h19];
                                        for h20 in (rz3.child_mask()).iter() {
                                          rt.tick();
                                          rz3.descend_to_byte(h20);
                                          let hp26 = [h20];
                                          for h21 in (rz3.child_mask()).iter() {
                                            rt.tick();
                                            rz3.descend_to_byte(h21);
                                            let hp27 = [h21];
                                            for h22 in (rz3.child_mask()).iter() {
                                              rt.tick();
                                              rz3.descend_to_byte(h22);
                                              let hp28 = [h22];
                                              for h23 in (rz3.child_mask()).iter() {
                                                rt.tick();
                                                rz3.descend_to_byte(h23);
                                                let s24 = rz3.make_map();
                                                let hp29 = [h23];
                                                let s160 = f55(rt, &s24, &rz3.path()[16..20], &rz3.path()[0..16], &i.m[1], &s49, &s51, &s53);
                                                wz2.join_map_into(s160);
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
    }
    let s161 = zp::wrap(&s1, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01");
    s161
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "9dec85d342a4750ced45", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
