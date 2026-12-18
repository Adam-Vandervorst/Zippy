// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(interned4) (bits dialect), compiled from the optimized graph in 13-bytes-to-bits-of-interned4.graph; program key 9f16ac94d2f256e8b0a9
// constants and literals are in the code; inputs, bound by position from 13-bytes-to-bits-of-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 13-bytes-to-bits-of-interned4.rs -o 13-bytes-to-bits-of-interned4
// run:   ./13-bytes-to-bits-of-interned4 13-bytes-to-bits-of-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01" as &[u8], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00" as &[u8]]));

fn f164(rt: &mut zp::Rt, q135: &zp::Space, q138: &[u8], q159: &[u8], q160: &zp::Space, q161: &[u8], q162: &zp::Space, q163: &zp::Space) -> zp::Space {
    let mut s165 = zp::Space::new();
    {
      let mut wz166 = s165.write_zipper();
      {
        let mut rz167 = q135.read_zipper();
        for h168 in (rz167.child_mask()).iter() {
          rt.tick();
          rz167.descend_to_byte(h168);
          let hp178 = [h168];
          let p179 = zp::cat_path(q138, &hp178);
          for h169 in (rz167.child_mask()).iter() {
            rt.tick();
            rz167.descend_to_byte(h169);
            let hp180 = [h169];
            let p181 = zp::cat_path(&p179, &hp180);
            for h170 in (rz167.child_mask()).iter() {
              rt.tick();
              rz167.descend_to_byte(h170);
              let hp182 = [h170];
              let p183 = zp::cat_path(&p181, &hp182);
              for h171 in (rz167.child_mask()).iter() {
                rt.tick();
                rz167.descend_to_byte(h171);
                let hp184 = [h171];
                let p185 = zp::cat_path(&p183, &hp184);
                for h172 in (rz167.child_mask()).iter() {
                  rt.tick();
                  rz167.descend_to_byte(h172);
                  let hp186 = [h172];
                  let p187 = zp::cat_path(&p185, &hp186);
                  for h173 in (rz167.child_mask()).iter() {
                    rt.tick();
                    let hp188 = [h173];
                    let p189 = zp::cat_path(&p187, &hp188);
                    let p190 = zp::cat_path(q159, &p189);
                    let mut s176 = zp::Space::new();
                    {
                      let mut wz177 = s176.write_zipper();
                      {
                        let mut rz191 = L0.read_zipper();
                        rz191.descend_to(&p190);
                        wz177.join_into(&rz191);
                      }
                      {
                        let mut rz192 = L1.read_zipper();
                        rz192.descend_to(&p190);
                        wz177.join_into(&rz192);
                      }
                      {
                        let mut rz193 = L2.read_zipper();
                        rz193.descend_to(&p190);
                        wz177.join_into(&rz193);
                      }
                    }
                    let s194 = zp::cat(q160, &s176);
                    let s195 = zp::single(&p190);
                    let s196 = zp::wrap(&s195, q161);
                    let s197 = zp::sub(&s194, &s196);
                    let s198 = zp::inter(&s197, q162);
                    let s199 = zp::take(&s198, 1, 2);
                    let p201 = zp::cat_path(q161, &p190);
                    let s202 = zp::single(&p201);
                    let mut s174 = zp::Space::new();
                    {
                      let mut wz175 = s174.write_zipper();
                      let g200 = { let mut z = s199.read_zipper(); !(z.child_mask()).is_empty_mask() };
                      if g200 {
                        wz175.join_map_into(s202.clone());
                      }
                    }
                    let s205 = zp::take(&s198, 2, 3);
                    let mut s203 = zp::Space::new();
                    {
                      let mut wz204 = s203.write_zipper();
                      let g206 = { let mut z = s205.read_zipper(); !(z.child_mask()).is_empty_mask() };
                      if g206 {
                        wz204.join_map_into(s202.clone());
                      }
                    }
                    let s207 = zp::sub(&s174, &s203);
                    wz166.join_map_into(s207);
                  }
                  rz167.ascend_byte();
                }
                rz167.ascend_byte();
              }
              rz167.ascend_byte();
            }
            rz167.ascend_byte();
          }
          rz167.ascend_byte();
        }
      }
    }
    s165
}

fn f111(rt: &mut zp::Rt, q75: &zp::Space, q83: &[u8], q107: &zp::Space, q108: &[u8], q109: &zp::Space, q110: &zp::Space) -> zp::Space {
    let mut s112 = zp::Space::new();
    {
      let mut wz113 = s112.write_zipper();
      {
        let mut rz114 = q75.read_zipper();
        for h115 in (rz114.child_mask()).iter() {
          rt.tick();
          rz114.descend_to_byte(h115);
          let hp139 = [h115];
          let p140 = zp::cat_path(q83, &hp139);
          for h116 in (rz114.child_mask()).iter() {
            rt.tick();
            rz114.descend_to_byte(h116);
            let hp141 = [h116];
            for h117 in (rz114.child_mask()).iter() {
              rt.tick();
              rz114.descend_to_byte(h117);
              let hp142 = [h117];
              for h118 in (rz114.child_mask()).iter() {
                rt.tick();
                rz114.descend_to_byte(h118);
                let hp143 = [h118];
                for h119 in (rz114.child_mask()).iter() {
                  rt.tick();
                  rz114.descend_to_byte(h119);
                  let hp144 = [h119];
                  for h120 in (rz114.child_mask()).iter() {
                    rt.tick();
                    rz114.descend_to_byte(h120);
                    let hp145 = [h120];
                    for h121 in (rz114.child_mask()).iter() {
                      rt.tick();
                      rz114.descend_to_byte(h121);
                      let hp146 = [h121];
                      for h122 in (rz114.child_mask()).iter() {
                        rt.tick();
                        rz114.descend_to_byte(h122);
                        let hp147 = [h122];
                        for h123 in (rz114.child_mask()).iter() {
                          rt.tick();
                          rz114.descend_to_byte(h123);
                          let hp148 = [h123];
                          let p149 = zp::cat_path(&p140, &rz114.path()[1..9]);
                          for h124 in (rz114.child_mask()).iter() {
                            rt.tick();
                            rz114.descend_to_byte(h124);
                            let hp150 = [h124];
                            for h125 in (rz114.child_mask()).iter() {
                              rt.tick();
                              rz114.descend_to_byte(h125);
                              let hp151 = [h125];
                              for h126 in (rz114.child_mask()).iter() {
                                rt.tick();
                                rz114.descend_to_byte(h126);
                                let hp152 = [h126];
                                for h127 in (rz114.child_mask()).iter() {
                                  rt.tick();
                                  rz114.descend_to_byte(h127);
                                  let hp153 = [h127];
                                  for h128 in (rz114.child_mask()).iter() {
                                    rt.tick();
                                    rz114.descend_to_byte(h128);
                                    let hp154 = [h128];
                                    for h129 in (rz114.child_mask()).iter() {
                                      rt.tick();
                                      rz114.descend_to_byte(h129);
                                      let hp155 = [h129];
                                      for h130 in (rz114.child_mask()).iter() {
                                        rt.tick();
                                        rz114.descend_to_byte(h130);
                                        let hp156 = [h130];
                                        for h131 in (rz114.child_mask()).iter() {
                                          rt.tick();
                                          rz114.descend_to_byte(h131);
                                          let hp157 = [h131];
                                          let p158 = zp::cat_path(&p149, &rz114.path()[9..17]);
                                          for h132 in (rz114.child_mask()).iter() {
                                            rt.tick();
                                            rz114.descend_to_byte(h132);
                                            let hp136 = [h132];
                                            for h133 in (rz114.child_mask()).iter() {
                                              rt.tick();
                                              rz114.descend_to_byte(h133);
                                              let s134 = rz114.make_map();
                                              let hp137 = [h133];
                                              let s208 = f164(rt, &s134, &rz114.path()[17..19], &p158, q107, q108, q109, q110);
                                              wz113.join_map_into(s208);
                                              rz114.ascend_byte();
                                            }
                                            rz114.ascend_byte();
                                          }
                                          rz114.ascend_byte();
                                        }
                                        rz114.ascend_byte();
                                      }
                                      rz114.ascend_byte();
                                    }
                                    rz114.ascend_byte();
                                  }
                                  rz114.ascend_byte();
                                }
                                rz114.ascend_byte();
                              }
                              rz114.ascend_byte();
                            }
                            rz114.ascend_byte();
                          }
                          rz114.ascend_byte();
                        }
                        rz114.ascend_byte();
                      }
                      rz114.ascend_byte();
                    }
                    rz114.ascend_byte();
                  }
                  rz114.ascend_byte();
                }
                rz114.ascend_byte();
              }
              rz114.ascend_byte();
            }
            rz114.ascend_byte();
          }
          rz114.ascend_byte();
        }
      }
    }
    s112
}

fn f51(rt: &mut zp::Rt, q25: &zp::Space, q30: &[u8], q47: &[u8], q49: &zp::Space, q50: &zp::Space) -> zp::Space {
    let mut s52 = zp::Space::new();
    {
      let mut wz53 = s52.write_zipper();
      {
        let mut rz54 = q25.read_zipper();
        for h55 in (rz54.child_mask()).iter() {
          rt.tick();
          rz54.descend_to_byte(h55);
          let hp86 = [h55];
          let p87 = zp::cat_path(q30, &hp86);
          for h56 in (rz54.child_mask()).iter() {
            rt.tick();
            rz54.descend_to_byte(h56);
            let hp88 = [h56];
            let p89 = zp::cat_path(&p87, &hp88);
            for h57 in (rz54.child_mask()).iter() {
              rt.tick();
              rz54.descend_to_byte(h57);
              let hp90 = [h57];
              let p91 = zp::cat_path(&p89, &hp90);
              for h58 in (rz54.child_mask()).iter() {
                rt.tick();
                rz54.descend_to_byte(h58);
                let hp92 = [h58];
                let p93 = zp::cat_path(&p91, &hp92);
                let p94 = zp::cat_path(q47, &p93);
                for h59 in (rz54.child_mask()).iter() {
                  rt.tick();
                  rz54.descend_to_byte(h59);
                  let hp95 = [h59];
                  for h60 in (rz54.child_mask()).iter() {
                    rt.tick();
                    rz54.descend_to_byte(h60);
                    let hp96 = [h60];
                    for h61 in (rz54.child_mask()).iter() {
                      rt.tick();
                      rz54.descend_to_byte(h61);
                      let hp97 = [h61];
                      for h62 in (rz54.child_mask()).iter() {
                        rt.tick();
                        rz54.descend_to_byte(h62);
                        let hp98 = [h62];
                        for h63 in (rz54.child_mask()).iter() {
                          rt.tick();
                          rz54.descend_to_byte(h63);
                          let hp99 = [h63];
                          for h64 in (rz54.child_mask()).iter() {
                            rt.tick();
                            rz54.descend_to_byte(h64);
                            let hp100 = [h64];
                            for h65 in (rz54.child_mask()).iter() {
                              rt.tick();
                              rz54.descend_to_byte(h65);
                              let hp101 = [h65];
                              for h66 in (rz54.child_mask()).iter() {
                                rt.tick();
                                rz54.descend_to_byte(h66);
                                let hp102 = [h66];
                                let p103 = zp::cat_path(&p94, &rz54.path()[4..12]);
                                let mut s84 = zp::Space::new();
                                {
                                  let mut wz85 = s84.write_zipper();
                                  {
                                    let mut rz104 = L0.read_zipper();
                                    rz104.descend_to(&p103);
                                    wz85.join_into(&rz104);
                                  }
                                  {
                                    let mut rz105 = L1.read_zipper();
                                    rz105.descend_to(&p103);
                                    wz85.join_into(&rz105);
                                  }
                                  {
                                    let mut rz106 = L2.read_zipper();
                                    rz106.descend_to(&p103);
                                    wz85.join_into(&rz106);
                                  }
                                }
                                for h67 in (rz54.child_mask()).iter() {
                                  rt.tick();
                                  rz54.descend_to_byte(h67);
                                  let hp76 = [h67];
                                  for h68 in (rz54.child_mask()).iter() {
                                    rt.tick();
                                    rz54.descend_to_byte(h68);
                                    let hp77 = [h68];
                                    for h69 in (rz54.child_mask()).iter() {
                                      rt.tick();
                                      rz54.descend_to_byte(h69);
                                      let hp78 = [h69];
                                      for h70 in (rz54.child_mask()).iter() {
                                        rt.tick();
                                        rz54.descend_to_byte(h70);
                                        let hp79 = [h70];
                                        for h71 in (rz54.child_mask()).iter() {
                                          rt.tick();
                                          rz54.descend_to_byte(h71);
                                          let hp80 = [h71];
                                          for h72 in (rz54.child_mask()).iter() {
                                            rt.tick();
                                            rz54.descend_to_byte(h72);
                                            let hp81 = [h72];
                                            for h73 in (rz54.child_mask()).iter() {
                                              rt.tick();
                                              rz54.descend_to_byte(h73);
                                              let s74 = rz54.make_map();
                                              let hp82 = [h73];
                                              let s209 = f111(rt, &s74, &rz54.path()[12..19], &s84, &p103, q49, q50);
                                              wz53.join_map_into(s209);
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
              rz54.ascend_byte();
            }
            rz54.ascend_byte();
          }
          rz54.ascend_byte();
        }
      }
    }
    s52
}

fn f367(rt: &mut zp::Rt, q340: &zp::Space, q343: &[u8], q364: &[u8], q365: &zp::Space, q366: &[u8]) -> zp::Space {
    let mut s368 = zp::Space::new();
    {
      let mut wz369 = s368.write_zipper();
      {
        let mut rz370 = q340.read_zipper();
        for h371 in (rz370.child_mask()).iter() {
          rt.tick();
          rz370.descend_to_byte(h371);
          let hp379 = [h371];
          let p380 = zp::cat_path(q343, &hp379);
          for h372 in (rz370.child_mask()).iter() {
            rt.tick();
            rz370.descend_to_byte(h372);
            let hp381 = [h372];
            let p382 = zp::cat_path(&p380, &hp381);
            for h373 in (rz370.child_mask()).iter() {
              rt.tick();
              rz370.descend_to_byte(h373);
              let hp383 = [h373];
              let p384 = zp::cat_path(&p382, &hp383);
              for h374 in (rz370.child_mask()).iter() {
                rt.tick();
                rz370.descend_to_byte(h374);
                let hp385 = [h374];
                let p386 = zp::cat_path(&p384, &hp385);
                for h375 in (rz370.child_mask()).iter() {
                  rt.tick();
                  rz370.descend_to_byte(h375);
                  let hp387 = [h375];
                  let p388 = zp::cat_path(&p386, &hp387);
                  for h376 in (rz370.child_mask()).iter() {
                    rt.tick();
                    let hp389 = [h376];
                    let p390 = zp::cat_path(&p388, &hp389);
                    let p391 = zp::cat_path(q364, &p390);
                    let mut s377 = zp::Space::new();
                    {
                      let mut wz378 = s377.write_zipper();
                      {
                        let mut rz392 = L0.read_zipper();
                        rz392.descend_to(&p391);
                        wz378.join_into(&rz392);
                      }
                      {
                        let mut rz393 = L1.read_zipper();
                        rz393.descend_to(&p391);
                        wz378.join_into(&rz393);
                      }
                      {
                        let mut rz394 = L2.read_zipper();
                        rz394.descend_to(&p391);
                        wz378.join_into(&rz394);
                      }
                    }
                    let s395 = zp::cat(q365, &s377);
                    let s396 = zp::single(&p391);
                    let s397 = zp::wrap(&s396, q366);
                    let s398 = zp::sub(&s395, &s397);
                    wz369.join_map_into(s398);
                  }
                  rz370.ascend_byte();
                }
                rz370.ascend_byte();
              }
              rz370.ascend_byte();
            }
            rz370.ascend_byte();
          }
          rz370.ascend_byte();
        }
      }
    }
    s368
}

fn f316(rt: &mut zp::Rt, q282: &zp::Space, q290: &[u8], q314: &zp::Space, q315: &[u8]) -> zp::Space {
    let mut s317 = zp::Space::new();
    {
      let mut wz318 = s317.write_zipper();
      {
        let mut rz319 = q282.read_zipper();
        for h320 in (rz319.child_mask()).iter() {
          rt.tick();
          rz319.descend_to_byte(h320);
          let hp344 = [h320];
          let p345 = zp::cat_path(q290, &hp344);
          for h321 in (rz319.child_mask()).iter() {
            rt.tick();
            rz319.descend_to_byte(h321);
            let hp346 = [h321];
            for h322 in (rz319.child_mask()).iter() {
              rt.tick();
              rz319.descend_to_byte(h322);
              let hp347 = [h322];
              for h323 in (rz319.child_mask()).iter() {
                rt.tick();
                rz319.descend_to_byte(h323);
                let hp348 = [h323];
                for h324 in (rz319.child_mask()).iter() {
                  rt.tick();
                  rz319.descend_to_byte(h324);
                  let hp349 = [h324];
                  for h325 in (rz319.child_mask()).iter() {
                    rt.tick();
                    rz319.descend_to_byte(h325);
                    let hp350 = [h325];
                    for h326 in (rz319.child_mask()).iter() {
                      rt.tick();
                      rz319.descend_to_byte(h326);
                      let hp351 = [h326];
                      for h327 in (rz319.child_mask()).iter() {
                        rt.tick();
                        rz319.descend_to_byte(h327);
                        let hp352 = [h327];
                        for h328 in (rz319.child_mask()).iter() {
                          rt.tick();
                          rz319.descend_to_byte(h328);
                          let hp353 = [h328];
                          let p354 = zp::cat_path(&p345, &rz319.path()[1..9]);
                          for h329 in (rz319.child_mask()).iter() {
                            rt.tick();
                            rz319.descend_to_byte(h329);
                            let hp355 = [h329];
                            for h330 in (rz319.child_mask()).iter() {
                              rt.tick();
                              rz319.descend_to_byte(h330);
                              let hp356 = [h330];
                              for h331 in (rz319.child_mask()).iter() {
                                rt.tick();
                                rz319.descend_to_byte(h331);
                                let hp357 = [h331];
                                for h332 in (rz319.child_mask()).iter() {
                                  rt.tick();
                                  rz319.descend_to_byte(h332);
                                  let hp358 = [h332];
                                  for h333 in (rz319.child_mask()).iter() {
                                    rt.tick();
                                    rz319.descend_to_byte(h333);
                                    let hp359 = [h333];
                                    for h334 in (rz319.child_mask()).iter() {
                                      rt.tick();
                                      rz319.descend_to_byte(h334);
                                      let hp360 = [h334];
                                      for h335 in (rz319.child_mask()).iter() {
                                        rt.tick();
                                        rz319.descend_to_byte(h335);
                                        let hp361 = [h335];
                                        for h336 in (rz319.child_mask()).iter() {
                                          rt.tick();
                                          rz319.descend_to_byte(h336);
                                          let hp362 = [h336];
                                          let p363 = zp::cat_path(&p354, &rz319.path()[9..17]);
                                          for h337 in (rz319.child_mask()).iter() {
                                            rt.tick();
                                            rz319.descend_to_byte(h337);
                                            let hp341 = [h337];
                                            for h338 in (rz319.child_mask()).iter() {
                                              rt.tick();
                                              rz319.descend_to_byte(h338);
                                              let s339 = rz319.make_map();
                                              let hp342 = [h338];
                                              let s399 = f367(rt, &s339, &rz319.path()[17..19], &p363, q314, q315);
                                              wz318.join_map_into(s399);
                                              rz319.ascend_byte();
                                            }
                                            rz319.ascend_byte();
                                          }
                                          rz319.ascend_byte();
                                        }
                                        rz319.ascend_byte();
                                      }
                                      rz319.ascend_byte();
                                    }
                                    rz319.ascend_byte();
                                  }
                                  rz319.ascend_byte();
                                }
                                rz319.ascend_byte();
                              }
                              rz319.ascend_byte();
                            }
                            rz319.ascend_byte();
                          }
                          rz319.ascend_byte();
                        }
                        rz319.ascend_byte();
                      }
                      rz319.ascend_byte();
                    }
                    rz319.ascend_byte();
                  }
                  rz319.ascend_byte();
                }
                rz319.ascend_byte();
              }
              rz319.ascend_byte();
            }
            rz319.ascend_byte();
          }
          rz319.ascend_byte();
        }
      }
    }
    s317
}

fn f258(rt: &mut zp::Rt, q235: &zp::Space, q240: &[u8], q257: &[u8]) -> zp::Space {
    let mut s259 = zp::Space::new();
    {
      let mut wz260 = s259.write_zipper();
      {
        let mut rz261 = q235.read_zipper();
        for h262 in (rz261.child_mask()).iter() {
          rt.tick();
          rz261.descend_to_byte(h262);
          let hp293 = [h262];
          let p294 = zp::cat_path(q240, &hp293);
          for h263 in (rz261.child_mask()).iter() {
            rt.tick();
            rz261.descend_to_byte(h263);
            let hp295 = [h263];
            let p296 = zp::cat_path(&p294, &hp295);
            for h264 in (rz261.child_mask()).iter() {
              rt.tick();
              rz261.descend_to_byte(h264);
              let hp297 = [h264];
              let p298 = zp::cat_path(&p296, &hp297);
              for h265 in (rz261.child_mask()).iter() {
                rt.tick();
                rz261.descend_to_byte(h265);
                let hp299 = [h265];
                let p300 = zp::cat_path(&p298, &hp299);
                let p301 = zp::cat_path(q257, &p300);
                for h266 in (rz261.child_mask()).iter() {
                  rt.tick();
                  rz261.descend_to_byte(h266);
                  let hp302 = [h266];
                  for h267 in (rz261.child_mask()).iter() {
                    rt.tick();
                    rz261.descend_to_byte(h267);
                    let hp303 = [h267];
                    for h268 in (rz261.child_mask()).iter() {
                      rt.tick();
                      rz261.descend_to_byte(h268);
                      let hp304 = [h268];
                      for h269 in (rz261.child_mask()).iter() {
                        rt.tick();
                        rz261.descend_to_byte(h269);
                        let hp305 = [h269];
                        for h270 in (rz261.child_mask()).iter() {
                          rt.tick();
                          rz261.descend_to_byte(h270);
                          let hp306 = [h270];
                          for h271 in (rz261.child_mask()).iter() {
                            rt.tick();
                            rz261.descend_to_byte(h271);
                            let hp307 = [h271];
                            for h272 in (rz261.child_mask()).iter() {
                              rt.tick();
                              rz261.descend_to_byte(h272);
                              let hp308 = [h272];
                              for h273 in (rz261.child_mask()).iter() {
                                rt.tick();
                                rz261.descend_to_byte(h273);
                                let hp309 = [h273];
                                let p310 = zp::cat_path(&p301, &rz261.path()[4..12]);
                                let mut s291 = zp::Space::new();
                                {
                                  let mut wz292 = s291.write_zipper();
                                  {
                                    let mut rz311 = L0.read_zipper();
                                    rz311.descend_to(&p310);
                                    wz292.join_into(&rz311);
                                  }
                                  {
                                    let mut rz312 = L1.read_zipper();
                                    rz312.descend_to(&p310);
                                    wz292.join_into(&rz312);
                                  }
                                  {
                                    let mut rz313 = L2.read_zipper();
                                    rz313.descend_to(&p310);
                                    wz292.join_into(&rz313);
                                  }
                                }
                                for h274 in (rz261.child_mask()).iter() {
                                  rt.tick();
                                  rz261.descend_to_byte(h274);
                                  let hp283 = [h274];
                                  for h275 in (rz261.child_mask()).iter() {
                                    rt.tick();
                                    rz261.descend_to_byte(h275);
                                    let hp284 = [h275];
                                    for h276 in (rz261.child_mask()).iter() {
                                      rt.tick();
                                      rz261.descend_to_byte(h276);
                                      let hp285 = [h276];
                                      for h277 in (rz261.child_mask()).iter() {
                                        rt.tick();
                                        rz261.descend_to_byte(h277);
                                        let hp286 = [h277];
                                        for h278 in (rz261.child_mask()).iter() {
                                          rt.tick();
                                          rz261.descend_to_byte(h278);
                                          let hp287 = [h278];
                                          for h279 in (rz261.child_mask()).iter() {
                                            rt.tick();
                                            rz261.descend_to_byte(h279);
                                            let hp288 = [h279];
                                            for h280 in (rz261.child_mask()).iter() {
                                              rt.tick();
                                              rz261.descend_to_byte(h280);
                                              let s281 = rz261.make_map();
                                              let hp289 = [h280];
                                              let s400 = f316(rt, &s281, &rz261.path()[12..19], &s291, &p310);
                                              wz260.join_map_into(s400);
                                              rz261.ascend_byte();
                                            }
                                            rz261.ascend_byte();
                                          }
                                          rz261.ascend_byte();
                                        }
                                        rz261.ascend_byte();
                                      }
                                      rz261.ascend_byte();
                                    }
                                    rz261.ascend_byte();
                                  }
                                  rz261.ascend_byte();
                                }
                                rz261.ascend_byte();
                              }
                              rz261.ascend_byte();
                            }
                            rz261.ascend_byte();
                          }
                          rz261.ascend_byte();
                        }
                        rz261.ascend_byte();
                      }
                      rz261.ascend_byte();
                    }
                    rz261.ascend_byte();
                  }
                  rz261.ascend_byte();
                }
                rz261.ascend_byte();
              }
              rz261.ascend_byte();
            }
            rz261.ascend_byte();
          }
          rz261.ascend_byte();
        }
      }
    }
    s259
}

fn f562(rt: &mut zp::Rt, q533: &zp::Space, q536: &[u8], q557: &[u8], q558: &zp::Space, q559: &[u8], q560: &zp::Space, q561: &zp::Space) -> zp::Space {
    let mut s563 = zp::Space::new();
    {
      let mut wz564 = s563.write_zipper();
      {
        let mut rz565 = q533.read_zipper();
        for h566 in (rz565.child_mask()).iter() {
          rt.tick();
          rz565.descend_to_byte(h566);
          let hp576 = [h566];
          let p577 = zp::cat_path(q536, &hp576);
          for h567 in (rz565.child_mask()).iter() {
            rt.tick();
            rz565.descend_to_byte(h567);
            let hp578 = [h567];
            let p579 = zp::cat_path(&p577, &hp578);
            for h568 in (rz565.child_mask()).iter() {
              rt.tick();
              rz565.descend_to_byte(h568);
              let hp580 = [h568];
              let p581 = zp::cat_path(&p579, &hp580);
              for h569 in (rz565.child_mask()).iter() {
                rt.tick();
                rz565.descend_to_byte(h569);
                let hp582 = [h569];
                let p583 = zp::cat_path(&p581, &hp582);
                for h570 in (rz565.child_mask()).iter() {
                  rt.tick();
                  rz565.descend_to_byte(h570);
                  let hp584 = [h570];
                  let p585 = zp::cat_path(&p583, &hp584);
                  for h571 in (rz565.child_mask()).iter() {
                    rt.tick();
                    let hp586 = [h571];
                    let p587 = zp::cat_path(&p585, &hp586);
                    let p588 = zp::cat_path(q557, &p587);
                    let mut s574 = zp::Space::new();
                    {
                      let mut wz575 = s574.write_zipper();
                      {
                        let mut rz589 = L0.read_zipper();
                        rz589.descend_to(&p588);
                        wz575.join_into(&rz589);
                      }
                      {
                        let mut rz590 = L1.read_zipper();
                        rz590.descend_to(&p588);
                        wz575.join_into(&rz590);
                      }
                      {
                        let mut rz591 = L2.read_zipper();
                        rz591.descend_to(&p588);
                        wz575.join_into(&rz591);
                      }
                    }
                    let s592 = zp::cat(q558, &s574);
                    let s593 = zp::single(&p588);
                    let s594 = zp::wrap(&s593, q559);
                    let s595 = zp::sub(&s592, &s594);
                    let s596 = zp::inter(&s595, q560);
                    let s597 = zp::take(&s596, 2, 3);
                    let p599 = zp::cat_path(q559, &p588);
                    let s600 = zp::single(&p599);
                    let mut s572 = zp::Space::new();
                    {
                      let mut wz573 = s572.write_zipper();
                      let g598 = { let mut z = s597.read_zipper(); !(z.child_mask()).is_empty_mask() };
                      if g598 {
                        wz573.join_map_into(s600.clone());
                      }
                    }
                    let s603 = zp::take(&s596, 3, 4);
                    let mut s601 = zp::Space::new();
                    {
                      let mut wz602 = s601.write_zipper();
                      let g604 = { let mut z = s603.read_zipper(); !(z.child_mask()).is_empty_mask() };
                      if g604 {
                        wz602.join_map_into(s600.clone());
                      }
                    }
                    let s605 = zp::sub(&s572, &s601);
                    wz564.join_map_into(s605);
                  }
                  rz565.ascend_byte();
                }
                rz565.ascend_byte();
              }
              rz565.ascend_byte();
            }
            rz565.ascend_byte();
          }
          rz565.ascend_byte();
        }
      }
    }
    s563
}

fn f509(rt: &mut zp::Rt, q473: &zp::Space, q481: &[u8], q505: &zp::Space, q506: &[u8], q507: &zp::Space, q508: &zp::Space) -> zp::Space {
    let mut s510 = zp::Space::new();
    {
      let mut wz511 = s510.write_zipper();
      {
        let mut rz512 = q473.read_zipper();
        for h513 in (rz512.child_mask()).iter() {
          rt.tick();
          rz512.descend_to_byte(h513);
          let hp537 = [h513];
          let p538 = zp::cat_path(q481, &hp537);
          for h514 in (rz512.child_mask()).iter() {
            rt.tick();
            rz512.descend_to_byte(h514);
            let hp539 = [h514];
            for h515 in (rz512.child_mask()).iter() {
              rt.tick();
              rz512.descend_to_byte(h515);
              let hp540 = [h515];
              for h516 in (rz512.child_mask()).iter() {
                rt.tick();
                rz512.descend_to_byte(h516);
                let hp541 = [h516];
                for h517 in (rz512.child_mask()).iter() {
                  rt.tick();
                  rz512.descend_to_byte(h517);
                  let hp542 = [h517];
                  for h518 in (rz512.child_mask()).iter() {
                    rt.tick();
                    rz512.descend_to_byte(h518);
                    let hp543 = [h518];
                    for h519 in (rz512.child_mask()).iter() {
                      rt.tick();
                      rz512.descend_to_byte(h519);
                      let hp544 = [h519];
                      for h520 in (rz512.child_mask()).iter() {
                        rt.tick();
                        rz512.descend_to_byte(h520);
                        let hp545 = [h520];
                        for h521 in (rz512.child_mask()).iter() {
                          rt.tick();
                          rz512.descend_to_byte(h521);
                          let hp546 = [h521];
                          let p547 = zp::cat_path(&p538, &rz512.path()[1..9]);
                          for h522 in (rz512.child_mask()).iter() {
                            rt.tick();
                            rz512.descend_to_byte(h522);
                            let hp548 = [h522];
                            for h523 in (rz512.child_mask()).iter() {
                              rt.tick();
                              rz512.descend_to_byte(h523);
                              let hp549 = [h523];
                              for h524 in (rz512.child_mask()).iter() {
                                rt.tick();
                                rz512.descend_to_byte(h524);
                                let hp550 = [h524];
                                for h525 in (rz512.child_mask()).iter() {
                                  rt.tick();
                                  rz512.descend_to_byte(h525);
                                  let hp551 = [h525];
                                  for h526 in (rz512.child_mask()).iter() {
                                    rt.tick();
                                    rz512.descend_to_byte(h526);
                                    let hp552 = [h526];
                                    for h527 in (rz512.child_mask()).iter() {
                                      rt.tick();
                                      rz512.descend_to_byte(h527);
                                      let hp553 = [h527];
                                      for h528 in (rz512.child_mask()).iter() {
                                        rt.tick();
                                        rz512.descend_to_byte(h528);
                                        let hp554 = [h528];
                                        for h529 in (rz512.child_mask()).iter() {
                                          rt.tick();
                                          rz512.descend_to_byte(h529);
                                          let hp555 = [h529];
                                          let p556 = zp::cat_path(&p547, &rz512.path()[9..17]);
                                          for h530 in (rz512.child_mask()).iter() {
                                            rt.tick();
                                            rz512.descend_to_byte(h530);
                                            let hp534 = [h530];
                                            for h531 in (rz512.child_mask()).iter() {
                                              rt.tick();
                                              rz512.descend_to_byte(h531);
                                              let s532 = rz512.make_map();
                                              let hp535 = [h531];
                                              let s606 = f562(rt, &s532, &rz512.path()[17..19], &p556, q505, q506, q507, q508);
                                              wz511.join_map_into(s606);
                                              rz512.ascend_byte();
                                            }
                                            rz512.ascend_byte();
                                          }
                                          rz512.ascend_byte();
                                        }
                                        rz512.ascend_byte();
                                      }
                                      rz512.ascend_byte();
                                    }
                                    rz512.ascend_byte();
                                  }
                                  rz512.ascend_byte();
                                }
                                rz512.ascend_byte();
                              }
                              rz512.ascend_byte();
                            }
                            rz512.ascend_byte();
                          }
                          rz512.ascend_byte();
                        }
                        rz512.ascend_byte();
                      }
                      rz512.ascend_byte();
                    }
                    rz512.ascend_byte();
                  }
                  rz512.ascend_byte();
                }
                rz512.ascend_byte();
              }
              rz512.ascend_byte();
            }
            rz512.ascend_byte();
          }
          rz512.ascend_byte();
        }
      }
    }
    s510
}

fn f449(rt: &mut zp::Rt, q424: &zp::Space, q429: &[u8], q446: &[u8], q447: &zp::Space, q448: &zp::Space) -> zp::Space {
    let mut s450 = zp::Space::new();
    {
      let mut wz451 = s450.write_zipper();
      {
        let mut rz452 = q424.read_zipper();
        for h453 in (rz452.child_mask()).iter() {
          rt.tick();
          rz452.descend_to_byte(h453);
          let hp484 = [h453];
          let p485 = zp::cat_path(q429, &hp484);
          for h454 in (rz452.child_mask()).iter() {
            rt.tick();
            rz452.descend_to_byte(h454);
            let hp486 = [h454];
            let p487 = zp::cat_path(&p485, &hp486);
            for h455 in (rz452.child_mask()).iter() {
              rt.tick();
              rz452.descend_to_byte(h455);
              let hp488 = [h455];
              let p489 = zp::cat_path(&p487, &hp488);
              for h456 in (rz452.child_mask()).iter() {
                rt.tick();
                rz452.descend_to_byte(h456);
                let hp490 = [h456];
                let p491 = zp::cat_path(&p489, &hp490);
                let p492 = zp::cat_path(q446, &p491);
                for h457 in (rz452.child_mask()).iter() {
                  rt.tick();
                  rz452.descend_to_byte(h457);
                  let hp493 = [h457];
                  for h458 in (rz452.child_mask()).iter() {
                    rt.tick();
                    rz452.descend_to_byte(h458);
                    let hp494 = [h458];
                    for h459 in (rz452.child_mask()).iter() {
                      rt.tick();
                      rz452.descend_to_byte(h459);
                      let hp495 = [h459];
                      for h460 in (rz452.child_mask()).iter() {
                        rt.tick();
                        rz452.descend_to_byte(h460);
                        let hp496 = [h460];
                        for h461 in (rz452.child_mask()).iter() {
                          rt.tick();
                          rz452.descend_to_byte(h461);
                          let hp497 = [h461];
                          for h462 in (rz452.child_mask()).iter() {
                            rt.tick();
                            rz452.descend_to_byte(h462);
                            let hp498 = [h462];
                            for h463 in (rz452.child_mask()).iter() {
                              rt.tick();
                              rz452.descend_to_byte(h463);
                              let hp499 = [h463];
                              for h464 in (rz452.child_mask()).iter() {
                                rt.tick();
                                rz452.descend_to_byte(h464);
                                let hp500 = [h464];
                                let p501 = zp::cat_path(&p492, &rz452.path()[4..12]);
                                let mut s482 = zp::Space::new();
                                {
                                  let mut wz483 = s482.write_zipper();
                                  {
                                    let mut rz502 = L0.read_zipper();
                                    rz502.descend_to(&p501);
                                    wz483.join_into(&rz502);
                                  }
                                  {
                                    let mut rz503 = L1.read_zipper();
                                    rz503.descend_to(&p501);
                                    wz483.join_into(&rz503);
                                  }
                                  {
                                    let mut rz504 = L2.read_zipper();
                                    rz504.descend_to(&p501);
                                    wz483.join_into(&rz504);
                                  }
                                }
                                for h465 in (rz452.child_mask()).iter() {
                                  rt.tick();
                                  rz452.descend_to_byte(h465);
                                  let hp474 = [h465];
                                  for h466 in (rz452.child_mask()).iter() {
                                    rt.tick();
                                    rz452.descend_to_byte(h466);
                                    let hp475 = [h466];
                                    for h467 in (rz452.child_mask()).iter() {
                                      rt.tick();
                                      rz452.descend_to_byte(h467);
                                      let hp476 = [h467];
                                      for h468 in (rz452.child_mask()).iter() {
                                        rt.tick();
                                        rz452.descend_to_byte(h468);
                                        let hp477 = [h468];
                                        for h469 in (rz452.child_mask()).iter() {
                                          rt.tick();
                                          rz452.descend_to_byte(h469);
                                          let hp478 = [h469];
                                          for h470 in (rz452.child_mask()).iter() {
                                            rt.tick();
                                            rz452.descend_to_byte(h470);
                                            let hp479 = [h470];
                                            for h471 in (rz452.child_mask()).iter() {
                                              rt.tick();
                                              rz452.descend_to_byte(h471);
                                              let s472 = rz452.make_map();
                                              let hp480 = [h471];
                                              let s607 = f509(rt, &s472, &rz452.path()[12..19], &s482, &p501, q447, q448);
                                              wz451.join_map_into(s607);
                                              rz452.ascend_byte();
                                            }
                                            rz452.ascend_byte();
                                          }
                                          rz452.ascend_byte();
                                        }
                                        rz452.ascend_byte();
                                      }
                                      rz452.ascend_byte();
                                    }
                                    rz452.ascend_byte();
                                  }
                                  rz452.ascend_byte();
                                }
                                rz452.ascend_byte();
                              }
                              rz452.ascend_byte();
                            }
                            rz452.ascend_byte();
                          }
                          rz452.ascend_byte();
                        }
                        rz452.ascend_byte();
                      }
                      rz452.ascend_byte();
                    }
                    rz452.ascend_byte();
                  }
                  rz452.ascend_byte();
                }
                rz452.ascend_byte();
              }
              rz452.ascend_byte();
            }
            rz452.ascend_byte();
          }
          rz452.ascend_byte();
        }
      }
    }
    s450
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s48 = zp::unwrap(&i.m[0], b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01");
    let mut s211 = zp::Space::new();
    {
      let mut wz212 = s211.write_zipper();
      {
        let mut rz213 = s48.read_zipper();
        for h214 in (rz213.child_mask()).iter() {
          rt.tick();
          rz213.descend_to_byte(h214);
          let hp241 = [h214];
          for h215 in (rz213.child_mask()).iter() {
            rt.tick();
            rz213.descend_to_byte(h215);
            let hp242 = [h215];
            for h216 in (rz213.child_mask()).iter() {
              rt.tick();
              rz213.descend_to_byte(h216);
              let hp243 = [h216];
              for h217 in (rz213.child_mask()).iter() {
                rt.tick();
                rz213.descend_to_byte(h217);
                let hp244 = [h217];
                for h218 in (rz213.child_mask()).iter() {
                  rt.tick();
                  rz213.descend_to_byte(h218);
                  let hp245 = [h218];
                  for h219 in (rz213.child_mask()).iter() {
                    rt.tick();
                    rz213.descend_to_byte(h219);
                    let hp246 = [h219];
                    for h220 in (rz213.child_mask()).iter() {
                      rt.tick();
                      rz213.descend_to_byte(h220);
                      let hp247 = [h220];
                      for h221 in (rz213.child_mask()).iter() {
                        rt.tick();
                        rz213.descend_to_byte(h221);
                        let hp248 = [h221];
                        for h222 in (rz213.child_mask()).iter() {
                          rt.tick();
                          rz213.descend_to_byte(h222);
                          let hp249 = [h222];
                          for h223 in (rz213.child_mask()).iter() {
                            rt.tick();
                            rz213.descend_to_byte(h223);
                            let hp250 = [h223];
                            for h224 in (rz213.child_mask()).iter() {
                              rt.tick();
                              rz213.descend_to_byte(h224);
                              let hp251 = [h224];
                              for h225 in (rz213.child_mask()).iter() {
                                rt.tick();
                                rz213.descend_to_byte(h225);
                                let hp252 = [h225];
                                for h226 in (rz213.child_mask()).iter() {
                                  rt.tick();
                                  rz213.descend_to_byte(h226);
                                  let hp253 = [h226];
                                  for h227 in (rz213.child_mask()).iter() {
                                    rt.tick();
                                    rz213.descend_to_byte(h227);
                                    let hp254 = [h227];
                                    for h228 in (rz213.child_mask()).iter() {
                                      rt.tick();
                                      rz213.descend_to_byte(h228);
                                      let hp255 = [h228];
                                      for h229 in (rz213.child_mask()).iter() {
                                        rt.tick();
                                        rz213.descend_to_byte(h229);
                                        let hp256 = [h229];
                                        for h230 in (rz213.child_mask()).iter() {
                                          rt.tick();
                                          rz213.descend_to_byte(h230);
                                          let hp236 = [h230];
                                          for h231 in (rz213.child_mask()).iter() {
                                            rt.tick();
                                            rz213.descend_to_byte(h231);
                                            let hp237 = [h231];
                                            for h232 in (rz213.child_mask()).iter() {
                                              rt.tick();
                                              rz213.descend_to_byte(h232);
                                              let hp238 = [h232];
                                              for h233 in (rz213.child_mask()).iter() {
                                                rt.tick();
                                                rz213.descend_to_byte(h233);
                                                let s234 = rz213.make_map();
                                                let hp239 = [h233];
                                                let s401 = f258(rt, &s234, &rz213.path()[16..20], &rz213.path()[0..16]);
                                                wz212.join_map_into(s401);
                                                rz213.ascend_byte();
                                              }
                                              rz213.ascend_byte();
                                            }
                                            rz213.ascend_byte();
                                          }
                                          rz213.ascend_byte();
                                        }
                                        rz213.ascend_byte();
                                      }
                                      rz213.ascend_byte();
                                    }
                                    rz213.ascend_byte();
                                  }
                                  rz213.ascend_byte();
                                }
                                rz213.ascend_byte();
                              }
                              rz213.ascend_byte();
                            }
                            rz213.ascend_byte();
                          }
                          rz213.ascend_byte();
                        }
                        rz213.ascend_byte();
                      }
                      rz213.ascend_byte();
                    }
                    rz213.ascend_byte();
                  }
                  rz213.ascend_byte();
                }
                rz213.ascend_byte();
              }
              rz213.ascend_byte();
            }
            rz213.ascend_byte();
          }
          rz213.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        rz3.descend_to(b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01");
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
                                                let s210 = f51(rt, &s24, &rz3.path()[48..52], &rz3.path()[32..48], &s48, &i.m[0]);
                                                wz2.join_map_into(s210);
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
      {
        let mut rz402 = s211.read_zipper();
        for h403 in (rz402.child_mask()).iter() {
          rt.tick();
          rz402.descend_to_byte(h403);
          let hp430 = [h403];
          for h404 in (rz402.child_mask()).iter() {
            rt.tick();
            rz402.descend_to_byte(h404);
            let hp431 = [h404];
            for h405 in (rz402.child_mask()).iter() {
              rt.tick();
              rz402.descend_to_byte(h405);
              let hp432 = [h405];
              for h406 in (rz402.child_mask()).iter() {
                rt.tick();
                rz402.descend_to_byte(h406);
                let hp433 = [h406];
                for h407 in (rz402.child_mask()).iter() {
                  rt.tick();
                  rz402.descend_to_byte(h407);
                  let hp434 = [h407];
                  for h408 in (rz402.child_mask()).iter() {
                    rt.tick();
                    rz402.descend_to_byte(h408);
                    let hp435 = [h408];
                    for h409 in (rz402.child_mask()).iter() {
                      rt.tick();
                      rz402.descend_to_byte(h409);
                      let hp436 = [h409];
                      for h410 in (rz402.child_mask()).iter() {
                        rt.tick();
                        rz402.descend_to_byte(h410);
                        let hp437 = [h410];
                        for h411 in (rz402.child_mask()).iter() {
                          rt.tick();
                          rz402.descend_to_byte(h411);
                          let hp438 = [h411];
                          for h412 in (rz402.child_mask()).iter() {
                            rt.tick();
                            rz402.descend_to_byte(h412);
                            let hp439 = [h412];
                            for h413 in (rz402.child_mask()).iter() {
                              rt.tick();
                              rz402.descend_to_byte(h413);
                              let hp440 = [h413];
                              for h414 in (rz402.child_mask()).iter() {
                                rt.tick();
                                rz402.descend_to_byte(h414);
                                let hp441 = [h414];
                                for h415 in (rz402.child_mask()).iter() {
                                  rt.tick();
                                  rz402.descend_to_byte(h415);
                                  let hp442 = [h415];
                                  for h416 in (rz402.child_mask()).iter() {
                                    rt.tick();
                                    rz402.descend_to_byte(h416);
                                    let hp443 = [h416];
                                    for h417 in (rz402.child_mask()).iter() {
                                      rt.tick();
                                      rz402.descend_to_byte(h417);
                                      let hp444 = [h417];
                                      for h418 in (rz402.child_mask()).iter() {
                                        rt.tick();
                                        rz402.descend_to_byte(h418);
                                        let hp445 = [h418];
                                        for h419 in (rz402.child_mask()).iter() {
                                          rt.tick();
                                          rz402.descend_to_byte(h419);
                                          let hp425 = [h419];
                                          for h420 in (rz402.child_mask()).iter() {
                                            rt.tick();
                                            rz402.descend_to_byte(h420);
                                            let hp426 = [h420];
                                            for h421 in (rz402.child_mask()).iter() {
                                              rt.tick();
                                              rz402.descend_to_byte(h421);
                                              let hp427 = [h421];
                                              for h422 in (rz402.child_mask()).iter() {
                                                rt.tick();
                                                rz402.descend_to_byte(h422);
                                                let s423 = rz402.make_map();
                                                let hp428 = [h422];
                                                let s608 = f449(rt, &s423, &rz402.path()[16..20], &rz402.path()[0..16], &s48, &i.m[0]);
                                                wz2.join_map_into(s608);
                                                rz402.ascend_byte();
                                              }
                                              rz402.ascend_byte();
                                            }
                                            rz402.ascend_byte();
                                          }
                                          rz402.ascend_byte();
                                        }
                                        rz402.ascend_byte();
                                      }
                                      rz402.ascend_byte();
                                    }
                                    rz402.ascend_byte();
                                  }
                                  rz402.ascend_byte();
                                }
                                rz402.ascend_byte();
                              }
                              rz402.ascend_byte();
                            }
                            rz402.ascend_byte();
                          }
                          rz402.ascend_byte();
                        }
                        rz402.ascend_byte();
                      }
                      rz402.ascend_byte();
                    }
                    rz402.ascend_byte();
                  }
                  rz402.ascend_byte();
                }
                rz402.ascend_byte();
              }
              rz402.ascend_byte();
            }
            rz402.ascend_byte();
          }
          rz402.ascend_byte();
        }
      }
    }
    let s609 = zp::wrap(&s1, b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x01");
    s609
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "9f16ac94d2f256e8b0a9", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
