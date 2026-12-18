// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key e19e739efc3230f7cdc4
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x04\x00\x00\x00\x00\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x04" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x04\x00\x00\x00\x03" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x05" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x05\x00\x00\x00\x03" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x06" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x06\x00\x00\x00\x03" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x07" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x07\x00\x00\x00\x03" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x04\x00\x00\x00\x05\x00\x00\x00\x04\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x05\x00\x00\x00\x05\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x06\x00\x00\x00\x04\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x06\x00\x00\x00\x06\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x04\x00\x00\x00\x05\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x07\x00\x00\x00\x05\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x07\x00\x00\x00\x07\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x04\x00\x00\x00\x06\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x07\x00\x00\x00\x06\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x07\x00\x00\x00\x07\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x07\x00\x00\x00\x05\x00\x00\x00\x05\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x07\x00\x00\x00\x05\x00\x00\x00\x07\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x07\x00\x00\x00\x06\x00\x00\x00\x06\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x07\x00\x00\x00\x06\x00\x00\x00\x07\x00\x00\x00\x06" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x04\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x05\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x06\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x07\x00\x00\x00\x07" as &[u8]]));

fn f63(rt: &mut zp::Rt, q58: &zp::Space, q62: &[u8]) -> zp::Space {
    let mut s64 = zp::Space::new();
    {
      let mut wz65 = s64.write_zipper();
      {
        let mut rz66 = q58.read_zipper();
        for h67 in (rz66.child_mask()).iter() {
          rt.tick();
          rz66.descend_to_byte(h67);
          let hp89 = [h67];
          let p90 = zp::cat_path(q62, &hp89);
          let p91 = zp::cat_path(b"\x00\x00\x00\x05", &p90);
          let mut s87 = zp::Space::new();
          {
            let mut wz88 = s87.write_zipper();
            wz88.descend_to(&p91);
            wz88.set_val(());
            wz88.ascend((&p91).len());
            wz88.join_map_into(L2.clone());
          }
          for h68 in (rz66.child_mask()).iter() {
            rt.tick();
            rz66.descend_to_byte(h68);
            let hp82 = [h68];
            for h69 in (rz66.child_mask()).iter() {
              rt.tick();
              rz66.descend_to_byte(h69);
              let hp83 = [h69];
              for h70 in (rz66.child_mask()).iter() {
                rt.tick();
                rz66.descend_to_byte(h70);
                let hp84 = [h70];
                for h71 in (rz66.child_mask()).iter() {
                  rt.tick();
                  rz66.descend_to_byte(h71);
                  for h72 in (rz66.child_mask()).iter() {
                    rt.tick();
                    rz66.descend_to_byte(h72);
                    let hp76 = [h72];
                    for h73 in (rz66.child_mask()).iter() {
                      rt.tick();
                      rz66.descend_to_byte(h73);
                      let hp77 = [h73];
                      for h74 in (rz66.child_mask()).iter() {
                        rt.tick();
                        rz66.descend_to_byte(h74);
                        let hp78 = [h74];
                        for h75 in (rz66.child_mask()).iter() {
                          rt.tick();
                          let hp79 = [h75];
                          let p80 = [h72, h73, h74, h75];
                          let p81 = [0x00, 0x00, 0x00, 0x07, h72, h73, h74, h75];
                          wz65.descend_to(&p81);
                          wz65.set_val(());
                          wz65.ascend(8);
                        }
                        rz66.ascend_byte();
                      }
                      rz66.ascend_byte();
                    }
                    rz66.ascend_byte();
                  }
                  let hp85 = [h71];
                  if !(rz66.child_mask()).is_empty_mask() {
                    let p86 = [0x00, 0x00, 0x00, 0x06, h68, h69, h70, h71];
                    wz65.descend_to(&p86);
                    wz65.set_val(());
                    wz65.ascend(8);
                    wz65.join_map_into(s87.clone());
                  }
                  rz66.ascend_byte();
                }
                rz66.ascend_byte();
              }
              rz66.ascend_byte();
            }
            rz66.ascend_byte();
          }
          rz66.ascend_byte();
        }
      }
    }
    s64
}

fn f111(rt: &mut zp::Rt, q106: &zp::Space, q110: &[u8]) -> zp::Space {
    let mut s112 = zp::Space::new();
    {
      let mut wz113 = s112.write_zipper();
      {
        let mut rz114 = q106.read_zipper();
        for h115 in (rz114.child_mask()).iter() {
          rt.tick();
          rz114.descend_to_byte(h115);
          let hp137 = [h115];
          let p138 = zp::cat_path(q110, &hp137);
          let p139 = zp::cat_path(b"\x00\x00\x00\x04", &p138);
          let mut s135 = zp::Space::new();
          {
            let mut wz136 = s135.write_zipper();
            wz136.descend_to(&p139);
            wz136.set_val(());
            wz136.ascend((&p139).len());
            wz136.join_map_into(L4.clone());
          }
          for h116 in (rz114.child_mask()).iter() {
            rt.tick();
            rz114.descend_to_byte(h116);
            let hp130 = [h116];
            for h117 in (rz114.child_mask()).iter() {
              rt.tick();
              rz114.descend_to_byte(h117);
              let hp131 = [h117];
              for h118 in (rz114.child_mask()).iter() {
                rt.tick();
                rz114.descend_to_byte(h118);
                let hp132 = [h118];
                for h119 in (rz114.child_mask()).iter() {
                  rt.tick();
                  rz114.descend_to_byte(h119);
                  for h120 in (rz114.child_mask()).iter() {
                    rt.tick();
                    rz114.descend_to_byte(h120);
                    let hp124 = [h120];
                    for h121 in (rz114.child_mask()).iter() {
                      rt.tick();
                      rz114.descend_to_byte(h121);
                      let hp125 = [h121];
                      for h122 in (rz114.child_mask()).iter() {
                        rt.tick();
                        rz114.descend_to_byte(h122);
                        let hp126 = [h122];
                        for h123 in (rz114.child_mask()).iter() {
                          rt.tick();
                          let hp127 = [h123];
                          let p128 = [h120, h121, h122, h123];
                          let p129 = [0x00, 0x00, 0x00, 0x07, h120, h121, h122, h123];
                          wz113.descend_to(&p129);
                          wz113.set_val(());
                          wz113.ascend(8);
                        }
                        rz114.ascend_byte();
                      }
                      rz114.ascend_byte();
                    }
                    rz114.ascend_byte();
                  }
                  let hp133 = [h119];
                  if !(rz114.child_mask()).is_empty_mask() {
                    let p134 = [0x00, 0x00, 0x00, 0x06, h116, h117, h118, h119];
                    wz113.descend_to(&p134);
                    wz113.set_val(());
                    wz113.ascend(8);
                    wz113.join_map_into(s135.clone());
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

fn f159(rt: &mut zp::Rt, q154: &zp::Space, q158: &[u8]) -> zp::Space {
    let mut s160 = zp::Space::new();
    {
      let mut wz161 = s160.write_zipper();
      {
        let mut rz162 = q154.read_zipper();
        for h163 in (rz162.child_mask()).iter() {
          rt.tick();
          rz162.descend_to_byte(h163);
          let hp185 = [h163];
          let p186 = zp::cat_path(q158, &hp185);
          let p187 = zp::cat_path(b"\x00\x00\x00\x04", &p186);
          let mut s183 = zp::Space::new();
          {
            let mut wz184 = s183.write_zipper();
            wz184.descend_to(&p187);
            wz184.set_val(());
            wz184.ascend((&p187).len());
            wz184.join_map_into(L6.clone());
          }
          for h164 in (rz162.child_mask()).iter() {
            rt.tick();
            rz162.descend_to_byte(h164);
            let hp178 = [h164];
            for h165 in (rz162.child_mask()).iter() {
              rt.tick();
              rz162.descend_to_byte(h165);
              let hp179 = [h165];
              for h166 in (rz162.child_mask()).iter() {
                rt.tick();
                rz162.descend_to_byte(h166);
                let hp180 = [h166];
                for h167 in (rz162.child_mask()).iter() {
                  rt.tick();
                  rz162.descend_to_byte(h167);
                  for h168 in (rz162.child_mask()).iter() {
                    rt.tick();
                    rz162.descend_to_byte(h168);
                    let hp172 = [h168];
                    for h169 in (rz162.child_mask()).iter() {
                      rt.tick();
                      rz162.descend_to_byte(h169);
                      let hp173 = [h169];
                      for h170 in (rz162.child_mask()).iter() {
                        rt.tick();
                        rz162.descend_to_byte(h170);
                        let hp174 = [h170];
                        for h171 in (rz162.child_mask()).iter() {
                          rt.tick();
                          let hp175 = [h171];
                          let p176 = [h168, h169, h170, h171];
                          let p177 = [0x00, 0x00, 0x00, 0x07, h168, h169, h170, h171];
                          wz161.descend_to(&p177);
                          wz161.set_val(());
                          wz161.ascend(8);
                        }
                        rz162.ascend_byte();
                      }
                      rz162.ascend_byte();
                    }
                    rz162.ascend_byte();
                  }
                  let hp181 = [h167];
                  if !(rz162.child_mask()).is_empty_mask() {
                    let p182 = [0x00, 0x00, 0x00, 0x05, h164, h165, h166, h167];
                    wz161.descend_to(&p182);
                    wz161.set_val(());
                    wz161.ascend(8);
                    wz161.join_map_into(s183.clone());
                  }
                  rz162.ascend_byte();
                }
                rz162.ascend_byte();
              }
              rz162.ascend_byte();
            }
            rz162.ascend_byte();
          }
          rz162.ascend_byte();
        }
      }
    }
    s160
}

fn f207(rt: &mut zp::Rt, q202: &zp::Space, q206: &[u8]) -> zp::Space {
    let mut s208 = zp::Space::new();
    {
      let mut wz209 = s208.write_zipper();
      {
        let mut rz210 = q202.read_zipper();
        for h211 in (rz210.child_mask()).iter() {
          rt.tick();
          rz210.descend_to_byte(h211);
          let hp233 = [h211];
          let p234 = zp::cat_path(q206, &hp233);
          let p235 = zp::cat_path(b"\x00\x00\x00\x04", &p234);
          let mut s231 = zp::Space::new();
          {
            let mut wz232 = s231.write_zipper();
            wz232.descend_to(&p235);
            wz232.set_val(());
            wz232.ascend((&p235).len());
            wz232.join_map_into(L8.clone());
          }
          for h212 in (rz210.child_mask()).iter() {
            rt.tick();
            rz210.descend_to_byte(h212);
            let hp226 = [h212];
            for h213 in (rz210.child_mask()).iter() {
              rt.tick();
              rz210.descend_to_byte(h213);
              let hp227 = [h213];
              for h214 in (rz210.child_mask()).iter() {
                rt.tick();
                rz210.descend_to_byte(h214);
                let hp228 = [h214];
                for h215 in (rz210.child_mask()).iter() {
                  rt.tick();
                  rz210.descend_to_byte(h215);
                  for h216 in (rz210.child_mask()).iter() {
                    rt.tick();
                    rz210.descend_to_byte(h216);
                    let hp220 = [h216];
                    for h217 in (rz210.child_mask()).iter() {
                      rt.tick();
                      rz210.descend_to_byte(h217);
                      let hp221 = [h217];
                      for h218 in (rz210.child_mask()).iter() {
                        rt.tick();
                        rz210.descend_to_byte(h218);
                        let hp222 = [h218];
                        for h219 in (rz210.child_mask()).iter() {
                          rt.tick();
                          let hp223 = [h219];
                          let p224 = [h216, h217, h218, h219];
                          let p225 = [0x00, 0x00, 0x00, 0x06, h216, h217, h218, h219];
                          wz209.descend_to(&p225);
                          wz209.set_val(());
                          wz209.ascend(8);
                        }
                        rz210.ascend_byte();
                      }
                      rz210.ascend_byte();
                    }
                    rz210.ascend_byte();
                  }
                  let hp229 = [h215];
                  if !(rz210.child_mask()).is_empty_mask() {
                    let p230 = [0x00, 0x00, 0x00, 0x05, h212, h213, h214, h215];
                    wz209.descend_to(&p230);
                    wz209.set_val(());
                    wz209.ascend(8);
                    wz209.join_map_into(s231.clone());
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
    s208
}

fn f277(rt: &mut zp::Rt, q244: &zp::Space, q248: &[u8], q274: &zp::Space, q275: &zp::Space, q276: &[u8]) -> zp::Space {
    let mut s278 = zp::Space::new();
    {
      let mut wz279 = s278.write_zipper();
      {
        let mut rz280 = q244.read_zipper();
        for h281 in (rz280.child_mask()).iter() {
          rt.tick();
          rz280.descend_to_byte(h281);
          let hp289 = [h281];
          let p290 = zp::cat_path(q248, &hp289);
          let mut s282 = zp::Space::new();
          {
            let mut wz283 = s282.write_zipper();
            {
              let mut rz284 = q274.read_zipper();
              for h285 in (rz284.child_mask()).iter() {
                rt.tick();
                rz284.descend_to_byte(h285);
                for h286 in (rz284.child_mask()).iter() {
                  rt.tick();
                  rz284.descend_to_byte(h286);
                  for h287 in (rz284.child_mask()).iter() {
                    rt.tick();
                    rz284.descend_to_byte(h287);
                    for h288 in (rz284.child_mask()).iter() {
                      rt.tick();
                      rz284.descend_to_byte(h288);
                      wz283.descend_to(&rz284.path()[0..4]);
                      rz284.descend_to(&p290);
                      wz283.join_into(&rz284);
                      rz284.ascend((&p290).len());
                      wz283.ascend(4);
                      rz284.ascend_byte();
                    }
                    rz284.ascend_byte();
                  }
                  rz284.ascend_byte();
                }
                rz284.ascend_byte();
              }
            }
          }
          let s291 = rz280.make_map();
          zp::cat_into(&mut wz279, &s282, &s291);
          rz280.ascend_byte();
        }
      }
    }
    s278
}

fn f305(rt: &mut zp::Rt, q298: &zp::Space, q302: &[u8], q303: &[u8], q304: &zp::Space) -> zp::Space {
    let mut s306 = zp::Space::new();
    {
      let mut wz307 = s306.write_zipper();
      {
        let mut rz308 = q298.read_zipper();
        for h309 in (rz308.child_mask()).iter() {
          rt.tick();
          rz308.descend_to_byte(h309);
          let hp310 = [h309];
          let p311 = zp::cat_path(q302, &hp310);
          let p312 = zp::cat_path(q303, &p311);
          let p313 = zp::cat_path(&p312, q303);
          rz308.descend_to(b"\x00\x00\x00\x05");
          let s328 = rz308.make_map();
          rz308.ascend(4);
          rz308.descend_to(b"\x00\x00\x00\x06");
          let s329 = rz308.make_map();
          rz308.ascend(4);
          let s330 = zp::cat(&s328, &s329);
          rz308.descend_to(b"\x00\x00\x00\x07");
          let s331 = rz308.make_map();
          rz308.ascend(4);
          let s332 = zp::cat(&s330, &s331);
          rz308.descend_to(b"\x00\x00\x00\x04");
          let s334 = rz308.make_map();
          rz308.ascend(4);
          let s335 = zp::cat(&s334, &s329);
          let s336 = zp::cat(&s335, &s331);
          let s338 = zp::cat(&s334, &s328);
          let s339 = zp::cat(&s338, &s331);
          let s341 = zp::cat(&s338, &s329);
          {
            let mut rz314 = q304.read_zipper();
            rz314.descend_to(&p313);
            for h315 in (rz314.child_mask()).iter() {
              rt.tick();
              rz314.descend_to_byte(h315);
              let hp319 = [h315];
              for h316 in (rz314.child_mask()).iter() {
                rt.tick();
                rz314.descend_to_byte(h316);
                let hp320 = [h316];
                let p321 = [h315, h316];
                for h317 in (rz314.child_mask()).iter() {
                  rt.tick();
                  rz314.descend_to_byte(h317);
                  let hp322 = [h317];
                  let p323 = [h315, h316, h317];
                  for h318 in (rz314.child_mask()).iter() {
                    rt.tick();
                    let hp324 = [h318];
                    let p325 = [h315, h316, h317, h318];
                    let s326 = zp::single(&p325);
                    let s327 = zp::inter(&s326, &L1);
                    zp::cat_into(&mut wz307, &s327, &s332);
                    let s333 = zp::inter(&s326, &L3);
                    zp::cat_into(&mut wz307, &s333, &s336);
                    let s337 = zp::inter(&s326, &L5);
                    zp::cat_into(&mut wz307, &s337, &s339);
                    let s340 = zp::inter(&s326, &L7);
                    zp::cat_into(&mut wz307, &s340, &s341);
                  }
                  rz314.ascend_byte();
                }
                rz314.ascend_byte();
              }
              rz314.ascend_byte();
            }
          }
          rz308.ascend_byte();
        }
      }
    }
    s306
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s249 = zp::Space::new();
    {
      let mut wz250 = s249.write_zipper();
      {
        let mut rz251 = L9.read_zipper();
        for h252 in (rz251.child_mask()).iter() {
          rt.tick();
          rz251.descend_to_byte(h252);
          for h253 in (rz251.child_mask()).iter() {
            rt.tick();
            rz251.descend_to_byte(h253);
            for h254 in (rz251.child_mask()).iter() {
              rt.tick();
              rz251.descend_to_byte(h254);
              for h255 in (rz251.child_mask()).iter() {
                rt.tick();
                rz251.descend_to_byte(h255);
                for h256 in (rz251.child_mask()).iter() {
                  rt.tick();
                  rz251.descend_to_byte(h256);
                  for h257 in (rz251.child_mask()).iter() {
                    rt.tick();
                    rz251.descend_to_byte(h257);
                    for h258 in (rz251.child_mask()).iter() {
                      rt.tick();
                      rz251.descend_to_byte(h258);
                      for h259 in (rz251.child_mask()).iter() {
                        rt.tick();
                        rz251.descend_to_byte(h259);
                        wz250.descend_to(&rz251.path()[0..8]);
                        let mut s260 = zp::Space::new();
                        {
                          let mut wz261 = s260.write_zipper();
                          for h262 in (rz251.child_mask()).iter() {
                            rt.tick();
                            rz251.descend_to_byte(h262);
                            let hp266 = [h262];
                            for h263 in (rz251.child_mask()).iter() {
                              rt.tick();
                              rz251.descend_to_byte(h263);
                              let hp267 = [h263];
                              for h264 in (rz251.child_mask()).iter() {
                                rt.tick();
                                rz251.descend_to_byte(h264);
                                let hp268 = [h264];
                                for h265 in (rz251.child_mask()).iter() {
                                  rt.tick();
                                  let hp269 = [h265];
                                  let p270 = [h262, h263, h264, h265];
                                  wz261.descend_to(&p270);
                                  wz261.set_val(());
                                  wz261.ascend(4);
                                }
                                rz251.ascend_byte();
                              }
                              rz251.ascend_byte();
                            }
                            rz251.ascend_byte();
                          }
                        }
                        let s271 = zp::raf(&L10, &s260);
                        wz250.join_map_into(s271);
                        wz250.join_into(&rz251);
                        wz250.ascend(8);
                        rz251.ascend_byte();
                      }
                      rz251.ascend_byte();
                    }
                    rz251.ascend_byte();
                  }
                  rz251.ascend_byte();
                }
                rz251.ascend_byte();
              }
              rz251.ascend_byte();
            }
            rz251.ascend_byte();
          }
          rz251.ascend_byte();
        }
      }
    }
    let mut z272 = s249.read_zipper();
    let s1 = {
      let mut cur2 = L0.clone();
      let mut delta3 = cur2.clone();
      loop {
        rt.tick();
        let step4 = {
          let mut s5 = zp::Space::new();
          {
            let mut wz6 = s5.write_zipper();
            {
              let mut rz7 = delta3.read_zipper();
              for h8 in (rz7.child_mask()).iter() {
                rt.tick();
                rz7.descend_to_byte(h8);
                let hp26 = [h8];
                for h9 in (rz7.child_mask()).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h9);
                  let hp27 = [h9];
                  for h10 in (rz7.child_mask()).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h10);
                    let hp28 = [h10];
                    for h11 in (rz7.child_mask()).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h11);
                      let hp29 = [h11];
                      let s30 = zp::single(&rz7.path()[0..4]);
                      let s31 = zp::inter(&s30, &L1);
                      let s32 = zp::tails_union(&s31);
                      let s33 = zp::tails_union(&s32);
                      let s34 = zp::tails_union(&s33);
                      let s35 = zp::tails_union(&s34);
                      let s94 = zp::inter(&s30, &L3);
                      let s95 = zp::tails_union(&s94);
                      let s96 = zp::tails_union(&s95);
                      let s97 = zp::tails_union(&s96);
                      let s98 = zp::tails_union(&s97);
                      let s142 = zp::inter(&s30, &L5);
                      let s143 = zp::tails_union(&s142);
                      let s144 = zp::tails_union(&s143);
                      let s145 = zp::tails_union(&s144);
                      let s146 = zp::tails_union(&s145);
                      let s190 = zp::inter(&s30, &L7);
                      let s191 = zp::tails_union(&s190);
                      let s192 = zp::tails_union(&s191);
                      let s193 = zp::tails_union(&s192);
                      let s194 = zp::tails_union(&s193);
                      z272.descend_to(&rz7.path()[0..4]);
                      let s273 = z272.make_map();
                      z272.ascend(4);
                      for h12 in (rz7.child_mask()).iter() {
                        rt.tick();
                        rz7.descend_to_byte(h12);
                        let hp38 = [h12];
                        for h13 in (rz7.child_mask()).iter() {
                          rt.tick();
                          rz7.descend_to_byte(h13);
                          let hp39 = [h13];
                          for h14 in (rz7.child_mask()).iter() {
                            rt.tick();
                            rz7.descend_to_byte(h14);
                            let hp40 = [h14];
                            for h15 in (rz7.child_mask()).iter() {
                              rt.tick();
                              rz7.descend_to_byte(h15);
                              let hp41 = [h15];
                              for h16 in (rz7.child_mask()).iter() {
                                rt.tick();
                                rz7.descend_to_byte(h16);
                                let hp42 = [h16];
                                for h17 in (rz7.child_mask()).iter() {
                                  rt.tick();
                                  rz7.descend_to_byte(h17);
                                  let hp43 = [h17];
                                  for h18 in (rz7.child_mask()).iter() {
                                    rt.tick();
                                    rz7.descend_to_byte(h18);
                                    let hp44 = [h18];
                                    for h19 in (rz7.child_mask()).iter() {
                                      rt.tick();
                                      rz7.descend_to_byte(h19);
                                      let hp45 = [h19];
                                      for h20 in (rz7.child_mask()).iter() {
                                        rt.tick();
                                        rz7.descend_to_byte(h20);
                                        let hp46 = [h20];
                                        for h21 in (rz7.child_mask()).iter() {
                                          rt.tick();
                                          rz7.descend_to_byte(h21);
                                          let hp47 = [h21];
                                          for h22 in (rz7.child_mask()).iter() {
                                            rt.tick();
                                            rz7.descend_to_byte(h22);
                                            let hp48 = [h22];
                                            for h23 in (rz7.child_mask()).iter() {
                                              rt.tick();
                                              let hp49 = [h23];
                                              let p50 = [h20, h21, h22, h23];
                                              let p51 = [h12, h13, h14, h15, h16, h17, h18, h19, h20, h21, h22, h23];
                                              let s52 = zp::single(&p51);
                                              let mut s36 = zp::Space::new();
                                              {
                                                let mut wz37 = s36.write_zipper();
                                                {
                                                let mut rz53 = s52.read_zipper();
                                                for h54 in (rz53.child_mask()).iter() {
                                                rt.tick();
                                                rz53.descend_to_byte(h54);
                                                let hp59 = [h54];
                                                for h55 in (rz53.child_mask()).iter() {
                                                rt.tick();
                                                rz53.descend_to_byte(h55);
                                                let hp60 = [h55];
                                                for h56 in (rz53.child_mask()).iter() {
                                                rt.tick();
                                                rz53.descend_to_byte(h56);
                                                let s57 = rz53.make_map();
                                                let hp61 = [h56];
                                                let s92 = f63(rt, &s57, &rz53.path()[0..3]);
                                                wz37.join_map_into(s92);
                                                rz53.ascend_byte();
                                                }
                                                rz53.ascend_byte();
                                                }
                                                rz53.ascend_byte();
                                                }
                                                }
                                              }
                                              let s93 = zp::cat(&s35, &s36);
                                              let mut s99 = zp::Space::new();
                                              {
                                                let mut wz100 = s99.write_zipper();
                                                {
                                                let mut rz101 = s52.read_zipper();
                                                for h102 in (rz101.child_mask()).iter() {
                                                rt.tick();
                                                rz101.descend_to_byte(h102);
                                                let hp107 = [h102];
                                                for h103 in (rz101.child_mask()).iter() {
                                                rt.tick();
                                                rz101.descend_to_byte(h103);
                                                let hp108 = [h103];
                                                for h104 in (rz101.child_mask()).iter() {
                                                rt.tick();
                                                rz101.descend_to_byte(h104);
                                                let s105 = rz101.make_map();
                                                let hp109 = [h104];
                                                let s140 = f111(rt, &s105, &rz101.path()[0..3]);
                                                wz100.join_map_into(s140);
                                                rz101.ascend_byte();
                                                }
                                                rz101.ascend_byte();
                                                }
                                                rz101.ascend_byte();
                                                }
                                                }
                                              }
                                              let s141 = zp::cat(&s98, &s99);
                                              let mut s147 = zp::Space::new();
                                              {
                                                let mut wz148 = s147.write_zipper();
                                                {
                                                let mut rz149 = s52.read_zipper();
                                                for h150 in (rz149.child_mask()).iter() {
                                                rt.tick();
                                                rz149.descend_to_byte(h150);
                                                let hp155 = [h150];
                                                for h151 in (rz149.child_mask()).iter() {
                                                rt.tick();
                                                rz149.descend_to_byte(h151);
                                                let hp156 = [h151];
                                                for h152 in (rz149.child_mask()).iter() {
                                                rt.tick();
                                                rz149.descend_to_byte(h152);
                                                let s153 = rz149.make_map();
                                                let hp157 = [h152];
                                                let s188 = f159(rt, &s153, &rz149.path()[0..3]);
                                                wz148.join_map_into(s188);
                                                rz149.ascend_byte();
                                                }
                                                rz149.ascend_byte();
                                                }
                                                rz149.ascend_byte();
                                                }
                                                }
                                              }
                                              let s189 = zp::cat(&s146, &s147);
                                              let mut s195 = zp::Space::new();
                                              {
                                                let mut wz196 = s195.write_zipper();
                                                {
                                                let mut rz197 = s52.read_zipper();
                                                for h198 in (rz197.child_mask()).iter() {
                                                rt.tick();
                                                rz197.descend_to_byte(h198);
                                                let hp203 = [h198];
                                                for h199 in (rz197.child_mask()).iter() {
                                                rt.tick();
                                                rz197.descend_to_byte(h199);
                                                let hp204 = [h199];
                                                for h200 in (rz197.child_mask()).iter() {
                                                rt.tick();
                                                rz197.descend_to_byte(h200);
                                                let s201 = rz197.make_map();
                                                let hp205 = [h200];
                                                let s236 = f207(rt, &s201, &rz197.path()[0..3]);
                                                wz196.join_map_into(s236);
                                                rz197.ascend_byte();
                                                }
                                                rz197.ascend_byte();
                                                }
                                                rz197.ascend_byte();
                                                }
                                                }
                                              }
                                              let s237 = zp::cat(&s194, &s195);
                                              let mut s238 = s93.clone();
                                              zp::grow(&mut s238, s141.clone());
                                              zp::grow(&mut s238, s189.clone());
                                              zp::grow(&mut s238, s237.clone());
                                              let mut s24 = zp::Space::new();
                                              {
                                                let mut wz25 = s24.write_zipper();
                                                {
                                                let mut rz239 = s238.read_zipper();
                                                for h240 in (rz239.child_mask()).iter() {
                                                rt.tick();
                                                rz239.descend_to_byte(h240);
                                                let hp245 = [h240];
                                                for h241 in (rz239.child_mask()).iter() {
                                                rt.tick();
                                                rz239.descend_to_byte(h241);
                                                let hp246 = [h241];
                                                for h242 in (rz239.child_mask()).iter() {
                                                rt.tick();
                                                rz239.descend_to_byte(h242);
                                                let s243 = rz239.make_map();
                                                let hp247 = [h242];
                                                let s292 = f277(rt, &s243, &rz239.path()[0..3], &s273, &s249, &rz7.path()[0..4]);
                                                wz25.join_map_into(s292);
                                                rz239.ascend_byte();
                                                }
                                                rz239.ascend_byte();
                                                }
                                                rz239.ascend_byte();
                                                }
                                                }
                                              }
                                              {
                                                let mut rz293 = s24.read_zipper();
                                                for h294 in (rz293.child_mask()).iter() {
                                                rt.tick();
                                                rz293.descend_to_byte(h294);
                                                let hp299 = [h294];
                                                for h295 in (rz293.child_mask()).iter() {
                                                rt.tick();
                                                rz293.descend_to_byte(h295);
                                                let hp300 = [h295];
                                                for h296 in (rz293.child_mask()).iter() {
                                                rt.tick();
                                                rz293.descend_to_byte(h296);
                                                let s297 = rz293.make_map();
                                                let hp301 = [h296];
                                                let s342 = f305(rt, &s297, &rz293.path()[0..3], &rz7.path()[0..4], &s249);
                                                wz6.join_map_into(s342);
                                                rz293.ascend_byte();
                                                }
                                                rz293.ascend_byte();
                                                }
                                                rz293.ascend_byte();
                                                }
                                              }
                                            }
                                            rz7.ascend_byte();
                                          }
                                          rz7.ascend_byte();
                                        }
                                        rz7.ascend_byte();
                                      }
                                      rz7.ascend_byte();
                                    }
                                    rz7.ascend_byte();
                                  }
                                  rz7.ascend_byte();
                                }
                                rz7.ascend_byte();
                              }
                              rz7.ascend_byte();
                            }
                            rz7.ascend_byte();
                          }
                          rz7.ascend_byte();
                        }
                        rz7.ascend_byte();
                      }
                      rz7.ascend_byte();
                    }
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                rz7.ascend_byte();
              }
            }
            wz6.join_map_into(delta3.clone());
          }
          s5
        };
        delta3 = zp::sub(&step4, &cur2);
        if delta3.is_empty() {
          break;
        }
        zp::grow(&mut cur2, delta3.clone());
      }
      cur2
    };
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "e19e739efc3230f7cdc4", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
