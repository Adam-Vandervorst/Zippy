// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key b8ec3f24dd8accf1ae7b
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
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
    let s7 = zp::take(b2, 0, 1);
    let s8 = r4(rt, b"", &s7, b1, b0, b2);
    let res9 = s8;
    rt.leave();
    res9
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s12 = zp::res(b0, &L0);
    let s25 = zp::raf(b0, &L0);
    let mut s10 = zp::Space::new();
    {
      let mut wz11 = s10.write_zipper();
      {
        let mut rz13 = s12.read_zipper();
        for h14 in (rz13.child_mask()).iter() {
          rt.tick();
          rz13.descend_to_byte(h14);
          let p22 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h15 in (rz13.child_mask()).iter() {
            rt.tick();
            rz13.descend_to_byte(h15);
            for h16 in (rz13.child_mask()).iter() {
              rt.tick();
              rz13.descend_to_byte(h16);
              for h17 in (rz13.child_mask()).iter() {
                rt.tick();
                rz13.descend_to_byte(h17);
                for h18 in (rz13.child_mask()).iter() {
                  rt.tick();
                  rz13.descend_to_byte(h18);
                  for h19 in (rz13.child_mask()).iter() {
                    rt.tick();
                    rz13.descend_to_byte(h19);
                    for h20 in (rz13.child_mask()).iter() {
                      rt.tick();
                      rz13.descend_to_byte(h20);
                      for h21 in (rz13.child_mask()).iter() {
                        rt.tick();
                        rz13.descend_to_byte(h21);
                        let s23 = rz13.make_map();
                        let s24 = r5(rt, b"", &p22, &s23);
                        wz11.join_map_into(s24);
                        rz13.ascend_byte();
                      }
                      rz13.ascend_byte();
                    }
                    rz13.ascend_byte();
                  }
                  rz13.ascend_byte();
                }
                rz13.ascend_byte();
              }
              rz13.ascend_byte();
            }
            rz13.ascend_byte();
          }
          rz13.ascend_byte();
        }
      }
      {
        let mut rz26 = s25.read_zipper();
        for h27 in (rz26.child_mask()).iter() {
          rt.tick();
          rz26.descend_to_byte(h27);
          let hp35 = [h27];
          for h28 in (rz26.child_mask()).iter() {
            rt.tick();
            rz26.descend_to_byte(h28);
            let hp36 = [h28];
            for h29 in (rz26.child_mask()).iter() {
              rt.tick();
              rz26.descend_to_byte(h29);
              let hp37 = [h29];
              for h30 in (rz26.child_mask()).iter() {
                rt.tick();
                rz26.descend_to_byte(h30);
                let hp38 = [h30];
                for h31 in (rz26.child_mask()).iter() {
                  rt.tick();
                  rz26.descend_to_byte(h31);
                  let hp39 = [h31];
                  for h32 in (rz26.child_mask()).iter() {
                    rt.tick();
                    rz26.descend_to_byte(h32);
                    let hp40 = [h32];
                    for h33 in (rz26.child_mask()).iter() {
                      rt.tick();
                      rz26.descend_to_byte(h33);
                      let hp41 = [h33];
                      for h34 in (rz26.child_mask()).iter() {
                        rt.tick();
                        rz26.descend_to_byte(h34);
                        let hp42 = [h34];
                        let p43 = zp::cat_path(a0, &rz26.path()[0..8]);
                        let s44 = rz26.make_map();
                        let s45 = r1(rt, &p43, &s44);
                        wz11.join_map_into(s45);
                        rz26.ascend_byte();
                      }
                      rz26.ascend_byte();
                    }
                    rz26.ascend_byte();
                  }
                  rz26.ascend_byte();
                }
                rz26.ascend_byte();
              }
              rz26.ascend_byte();
            }
            rz26.ascend_byte();
          }
          rz26.ascend_byte();
        }
      }
    }
    let res46 = s10;
    rt.leave();
    res46
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s49 = zp::raf(b0, &L0);
    let s70 = zp::res(b0, &L0);
    let mut s47 = zp::Space::new();
    {
      let mut wz48 = s47.write_zipper();
      {
        let mut rz50 = s49.read_zipper();
        for h51 in (rz50.child_mask()).iter() {
          rt.tick();
          rz50.descend_to_byte(h51);
          let hp59 = [h51];
          for h52 in (rz50.child_mask()).iter() {
            rt.tick();
            rz50.descend_to_byte(h52);
            let hp60 = [h52];
            for h53 in (rz50.child_mask()).iter() {
              rt.tick();
              rz50.descend_to_byte(h53);
              let hp61 = [h53];
              for h54 in (rz50.child_mask()).iter() {
                rt.tick();
                rz50.descend_to_byte(h54);
                let hp62 = [h54];
                for h55 in (rz50.child_mask()).iter() {
                  rt.tick();
                  rz50.descend_to_byte(h55);
                  let hp63 = [h55];
                  for h56 in (rz50.child_mask()).iter() {
                    rt.tick();
                    rz50.descend_to_byte(h56);
                    let hp64 = [h56];
                    for h57 in (rz50.child_mask()).iter() {
                      rt.tick();
                      rz50.descend_to_byte(h57);
                      let hp65 = [h57];
                      for h58 in (rz50.child_mask()).iter() {
                        rt.tick();
                        rz50.descend_to_byte(h58);
                        let hp66 = [h58];
                        let p67 = zp::cat_path(a0, &rz50.path()[0..8]);
                        let s68 = rz50.make_map();
                        let s69 = r2(rt, &p67, &s68);
                        wz48.join_map_into(s69);
                        rz50.ascend_byte();
                      }
                      rz50.ascend_byte();
                    }
                    rz50.ascend_byte();
                  }
                  rz50.ascend_byte();
                }
                rz50.ascend_byte();
              }
              rz50.ascend_byte();
            }
            rz50.ascend_byte();
          }
          rz50.ascend_byte();
        }
      }
      let g71 = { let mut z = s70.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g71 {
        let p72 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz48.descend_to(&p72);
        wz48.set_val(());
        wz48.ascend((&p72).len());
      }
    }
    let res73 = s47;
    rt.leave();
    res73
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s76 = zp::raf(b0, &L0);
    let s97 = zp::res(b0, &L0);
    let mut s74 = zp::Space::new();
    {
      let mut wz75 = s74.write_zipper();
      {
        let mut rz77 = s76.read_zipper();
        for h78 in (rz77.child_mask()).iter() {
          rt.tick();
          rz77.descend_to_byte(h78);
          let hp86 = [h78];
          for h79 in (rz77.child_mask()).iter() {
            rt.tick();
            rz77.descend_to_byte(h79);
            let hp87 = [h79];
            for h80 in (rz77.child_mask()).iter() {
              rt.tick();
              rz77.descend_to_byte(h80);
              let hp88 = [h80];
              for h81 in (rz77.child_mask()).iter() {
                rt.tick();
                rz77.descend_to_byte(h81);
                let hp89 = [h81];
                for h82 in (rz77.child_mask()).iter() {
                  rt.tick();
                  rz77.descend_to_byte(h82);
                  let hp90 = [h82];
                  for h83 in (rz77.child_mask()).iter() {
                    rt.tick();
                    rz77.descend_to_byte(h83);
                    let hp91 = [h83];
                    for h84 in (rz77.child_mask()).iter() {
                      rt.tick();
                      rz77.descend_to_byte(h84);
                      let hp92 = [h84];
                      for h85 in (rz77.child_mask()).iter() {
                        rt.tick();
                        rz77.descend_to_byte(h85);
                        let hp93 = [h85];
                        let p94 = zp::cat_path(a0, &rz77.path()[0..8]);
                        let s95 = rz77.make_map();
                        let s96 = r3(rt, &p94, &s95);
                        wz75.join_map_into(s96);
                        rz77.ascend_byte();
                      }
                      rz77.ascend_byte();
                    }
                    rz77.ascend_byte();
                  }
                  rz77.ascend_byte();
                }
                rz77.ascend_byte();
              }
              rz77.ascend_byte();
            }
            rz77.ascend_byte();
          }
          rz77.ascend_byte();
        }
      }
      let g98 = { let mut z = s97.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g98 {
        let p99 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        wz75.descend_to(&p99);
        wz75.set_val(());
        wz75.ascend((&p99).len());
      }
    }
    let res100 = s74;
    rt.leave();
    res100
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s103 = zp::res(b0, &L0);
    let s116 = zp::raf(b0, &L0);
    let mut s101 = zp::Space::new();
    {
      let mut wz102 = s101.write_zipper();
      {
        let mut rz104 = s103.read_zipper();
        for h105 in (rz104.child_mask()).iter() {
          rt.tick();
          rz104.descend_to_byte(h105);
          let p113 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          for h106 in (rz104.child_mask()).iter() {
            rt.tick();
            rz104.descend_to_byte(h106);
            for h107 in (rz104.child_mask()).iter() {
              rt.tick();
              rz104.descend_to_byte(h107);
              for h108 in (rz104.child_mask()).iter() {
                rt.tick();
                rz104.descend_to_byte(h108);
                for h109 in (rz104.child_mask()).iter() {
                  rt.tick();
                  rz104.descend_to_byte(h109);
                  for h110 in (rz104.child_mask()).iter() {
                    rt.tick();
                    rz104.descend_to_byte(h110);
                    for h111 in (rz104.child_mask()).iter() {
                      rt.tick();
                      rz104.descend_to_byte(h111);
                      for h112 in (rz104.child_mask()).iter() {
                        rt.tick();
                        rz104.descend_to_byte(h112);
                        let s114 = rz104.make_map();
                        let s115 = r6(rt, &p113, &s114, b1, b2, b3);
                        wz102.join_map_into(s115);
                        rz104.ascend_byte();
                      }
                      rz104.ascend_byte();
                    }
                    rz104.ascend_byte();
                  }
                  rz104.ascend_byte();
                }
                rz104.ascend_byte();
              }
              rz104.ascend_byte();
            }
            rz104.ascend_byte();
          }
          rz104.ascend_byte();
        }
      }
      {
        let mut rz117 = s116.read_zipper();
        for h118 in (rz117.child_mask()).iter() {
          rt.tick();
          rz117.descend_to_byte(h118);
          let hp126 = [h118];
          for h119 in (rz117.child_mask()).iter() {
            rt.tick();
            rz117.descend_to_byte(h119);
            let hp127 = [h119];
            for h120 in (rz117.child_mask()).iter() {
              rt.tick();
              rz117.descend_to_byte(h120);
              let hp128 = [h120];
              for h121 in (rz117.child_mask()).iter() {
                rt.tick();
                rz117.descend_to_byte(h121);
                let hp129 = [h121];
                for h122 in (rz117.child_mask()).iter() {
                  rt.tick();
                  rz117.descend_to_byte(h122);
                  let hp130 = [h122];
                  for h123 in (rz117.child_mask()).iter() {
                    rt.tick();
                    rz117.descend_to_byte(h123);
                    let hp131 = [h123];
                    for h124 in (rz117.child_mask()).iter() {
                      rt.tick();
                      rz117.descend_to_byte(h124);
                      let hp132 = [h124];
                      for h125 in (rz117.child_mask()).iter() {
                        rt.tick();
                        rz117.descend_to_byte(h125);
                        let hp133 = [h125];
                        let p134 = zp::cat_path(a0, &rz117.path()[0..8]);
                        let s135 = rz117.make_map();
                        let s136 = r4(rt, &p134, &s135, b1, b2, b3);
                        wz102.join_map_into(s136);
                        rz117.ascend_byte();
                      }
                      rz117.ascend_byte();
                    }
                    rz117.ascend_byte();
                  }
                  rz117.ascend_byte();
                }
                rz117.ascend_byte();
              }
              rz117.ascend_byte();
            }
            rz117.ascend_byte();
          }
          rz117.ascend_byte();
        }
      }
    }
    let res137 = s101;
    rt.leave();
    res137
}

fn r5(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s140 = zp::raf(b0, &L0);
    let s161 = zp::res(b0, &L0);
    let mut s138 = zp::Space::new();
    {
      let mut wz139 = s138.write_zipper();
      {
        let mut rz141 = s140.read_zipper();
        for h142 in (rz141.child_mask()).iter() {
          rt.tick();
          rz141.descend_to_byte(h142);
          let hp150 = [h142];
          for h143 in (rz141.child_mask()).iter() {
            rt.tick();
            rz141.descend_to_byte(h143);
            let hp151 = [h143];
            for h144 in (rz141.child_mask()).iter() {
              rt.tick();
              rz141.descend_to_byte(h144);
              let hp152 = [h144];
              for h145 in (rz141.child_mask()).iter() {
                rt.tick();
                rz141.descend_to_byte(h145);
                let hp153 = [h145];
                for h146 in (rz141.child_mask()).iter() {
                  rt.tick();
                  rz141.descend_to_byte(h146);
                  let hp154 = [h146];
                  for h147 in (rz141.child_mask()).iter() {
                    rt.tick();
                    rz141.descend_to_byte(h147);
                    let hp155 = [h147];
                    for h148 in (rz141.child_mask()).iter() {
                      rt.tick();
                      rz141.descend_to_byte(h148);
                      let hp156 = [h148];
                      for h149 in (rz141.child_mask()).iter() {
                        rt.tick();
                        rz141.descend_to_byte(h149);
                        let hp157 = [h149];
                        let p158 = zp::cat_path(a0, &rz141.path()[0..8]);
                        let s159 = rz141.make_map();
                        let s160 = r5(rt, &p158, a1, &s159);
                        wz139.join_map_into(s160);
                        rz141.ascend_byte();
                      }
                      rz141.ascend_byte();
                    }
                    rz141.ascend_byte();
                  }
                  rz141.ascend_byte();
                }
                rz141.ascend_byte();
              }
              rz141.ascend_byte();
            }
            rz141.ascend_byte();
          }
          rz141.ascend_byte();
        }
      }
      let g162 = { let mut z = s161.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g162 {
        let p163 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let p164 = zp::cat_path(&p163, a1);
        wz139.descend_to(&p164);
        wz139.set_val(());
        wz139.ascend((&p164).len());
      }
    }
    let res165 = s138;
    rt.leave();
    res165
}

fn r6(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s169 = zp::single(a0);
    let s168 = {
      let mut cur170 = s169.clone();
      let mut delta171 = cur170.clone();
      loop {
        rt.tick();
        let step172 = {
          let s173 = zp::inter(&delta171, b3);
          let s174 = zp::res(b2, &s173);
          let s175 = r7(rt, &s174);
          let s176 = zp::inter(&s175, b3);
          let mut s177 = s173.clone();
          zp::grow(&mut s177, s176.clone());
          s177
        };
        delta171 = zp::sub(&step172, &cur170);
        if delta171.is_empty() {
          break;
        }
        zp::grow(&mut cur170, delta171.clone());
      }
      cur170
    };
    let s178 = {
      let mut cur179 = s169.clone();
      let mut delta180 = cur179.clone();
      loop {
        rt.tick();
        let step181 = {
          let s182 = zp::inter(&delta180, b3);
          let s183 = zp::res(b1, &s182);
          let s184 = r7(rt, &s183);
          let s185 = zp::inter(&s184, b3);
          let mut s186 = s182.clone();
          zp::grow(&mut s186, s185.clone());
          s186
        };
        delta180 = zp::sub(&step181, &cur179);
        if delta180.is_empty() {
          break;
        }
        zp::grow(&mut cur179, delta180.clone());
      }
      cur179
    };
    let s187 = zp::inter(&s168, &s178);
    let s188 = zp::sub(&s187, &s169);
    let s189 = zp::sub(&s168, &s178);
    let s190 = r0(rt, b2, b1, &s189);
    let s191 = zp::sub(&s178, &s168);
    let s192 = r0(rt, b2, b1, &s191);
    let s193 = zp::sub(b3, &s168);
    let s194 = zp::sub(&s193, &s178);
    let s195 = r0(rt, b2, b1, &s194);
    let mut s166 = zp::Space::new();
    {
      let mut wz167 = s166.write_zipper();
      wz167.descend_to(a0);
      wz167.join_map_into(s188);
      wz167.ascend((a0).len());
      wz167.join_map_into(s190);
      wz167.join_map_into(s192);
      wz167.join_map_into(s195);
    }
    let res196 = s166;
    rt.leave();
    res196
}

fn r7(rt: &mut zp::Rt, b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s199 = zp::res(b0, &L0);
    let s209 = zp::raf(b0, &L0);
    let mut s197 = zp::Space::new();
    {
      let mut wz198 = s197.write_zipper();
      {
        let mut rz200 = s199.read_zipper();
        for h201 in (rz200.child_mask()).iter() {
          rt.tick();
          rz200.descend_to_byte(h201);
          for h202 in (rz200.child_mask()).iter() {
            rt.tick();
            rz200.descend_to_byte(h202);
            for h203 in (rz200.child_mask()).iter() {
              rt.tick();
              rz200.descend_to_byte(h203);
              for h204 in (rz200.child_mask()).iter() {
                rt.tick();
                rz200.descend_to_byte(h204);
                for h205 in (rz200.child_mask()).iter() {
                  rt.tick();
                  rz200.descend_to_byte(h205);
                  for h206 in (rz200.child_mask()).iter() {
                    rt.tick();
                    rz200.descend_to_byte(h206);
                    for h207 in (rz200.child_mask()).iter() {
                      rt.tick();
                      rz200.descend_to_byte(h207);
                      for h208 in (rz200.child_mask()).iter() {
                        rt.tick();
                        rz200.descend_to_byte(h208);
                        wz198.join_into(&rz200);
                        rz200.ascend_byte();
                      }
                      rz200.ascend_byte();
                    }
                    rz200.ascend_byte();
                  }
                  rz200.ascend_byte();
                }
                rz200.ascend_byte();
              }
              rz200.ascend_byte();
            }
            rz200.ascend_byte();
          }
          rz200.ascend_byte();
        }
      }
      {
        let mut rz210 = s209.read_zipper();
        for h211 in (rz210.child_mask()).iter() {
          rt.tick();
          rz210.descend_to_byte(h211);
          for h212 in (rz210.child_mask()).iter() {
            rt.tick();
            rz210.descend_to_byte(h212);
            for h213 in (rz210.child_mask()).iter() {
              rt.tick();
              rz210.descend_to_byte(h213);
              for h214 in (rz210.child_mask()).iter() {
                rt.tick();
                rz210.descend_to_byte(h214);
                for h215 in (rz210.child_mask()).iter() {
                  rt.tick();
                  rz210.descend_to_byte(h215);
                  for h216 in (rz210.child_mask()).iter() {
                    rt.tick();
                    rz210.descend_to_byte(h216);
                    for h217 in (rz210.child_mask()).iter() {
                      rt.tick();
                      rz210.descend_to_byte(h217);
                      for h218 in (rz210.child_mask()).iter() {
                        rt.tick();
                        rz210.descend_to_byte(h218);
                        let s219 = rz210.make_map();
                        let s220 = r7(rt, &s219);
                        wz198.join_map_into(s220);
                        rz210.ascend_byte();
                      }
                      rz210.ascend_byte();
                    }
                    rz210.ascend_byte();
                  }
                  rz210.ascend_byte();
                }
                rz210.ascend_byte();
              }
              rz210.ascend_byte();
            }
            rz210.ascend_byte();
          }
          rz210.ascend_byte();
        }
      }
    }
    let res221 = s197;
    rt.leave();
    res221
}

pub fn init() { std::sync::LazyLock::force(&L0); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x01\x01\x00\x00\x01\x00\x01\x00\x01\x01\x00\x00\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01\x01\x00\x01\x01\x00\x00\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00");
    let s2 = r1(rt, b"", &s1);
    let s3 = r2(rt, b"", &s1);
    let s4 = r3(rt, b"", &s2);
    let mut s5 = s3.clone();
    zp::grow(&mut s5, s4.clone());
    let s6 = r0(rt, &s1, &s2, &s5);
    s6
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "b8ec3f24dd8accf1ae7b", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
