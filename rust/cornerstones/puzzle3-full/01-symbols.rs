// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 68fd4eff726d9108f0fb
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x04\x00\x01\x02" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x04" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x04\x03" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x05" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x05\x03" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x06\x03" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x07" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x07\x03" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x04\x05\x04\x05" as &[u8], b"\x04\x05\x05\x04" as &[u8], b"\x04\x06\x04\x06" as &[u8], b"\x04\x06\x06\x04" as &[u8], b"\x05\x04\x04\x05" as &[u8], b"\x05\x04\x05\x04" as &[u8], b"\x05\x07\x05\x07" as &[u8], b"\x05\x07\x07\x05" as &[u8], b"\x06\x04\x04\x06" as &[u8], b"\x06\x04\x06\x04" as &[u8], b"\x06\x07\x06\x07" as &[u8], b"\x06\x07\x07\x06" as &[u8], b"\x07\x05\x05\x07" as &[u8], b"\x07\x05\x07\x05" as &[u8], b"\x07\x06\x06\x07" as &[u8], b"\x07\x06\x07\x06" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x04\x04" as &[u8], b"\x05\x05" as &[u8], b"\x06\x06" as &[u8], b"\x07\x07" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s94 = zp::Space::new();
    {
      let mut wz95 = s94.write_zipper();
      {
        let mut rz96 = L9.read_zipper();
        for h97 in (rz96.child_mask()).iter() {
          rt.tick();
          rz96.descend_to_byte(h97);
          for h98 in (rz96.child_mask()).iter() {
            rt.tick();
            rz96.descend_to_byte(h98);
            wz95.descend_to(&rz96.path()[0..2]);
            let mut s99 = zp::Space::new();
            {
              let mut wz100 = s99.write_zipper();
              for h101 in (rz96.child_mask()).iter() {
                rt.tick();
                let hp102 = [h101];
                wz100.descend_to(&hp102);
                wz100.set_val(());
                wz100.ascend(1);
              }
            }
            let s103 = zp::raf(&L10, &s99);
            wz95.join_map_into(s103);
            wz95.join_into(&rz96);
            wz95.ascend(2);
            rz96.ascend_byte();
          }
          rz96.ascend_byte();
        }
      }
    }
    let mut z104 = s94.read_zipper();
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
                let hp14 = [h8];
                let s15 = zp::single(&hp14);
                let s16 = zp::inter(&s15, &L1);
                let s17 = zp::tails_union(&s16);
                let s38 = zp::inter(&s15, &L3);
                let s39 = zp::tails_union(&s38);
                let s55 = zp::inter(&s15, &L5);
                let s56 = zp::tails_union(&s55);
                let s72 = zp::inter(&s15, &L7);
                let s73 = zp::tails_union(&s72);
                for h9 in (rz7.child_mask()).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h9);
                  let hp20 = [h9];
                  for h10 in (rz7.child_mask()).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h10);
                    let hp21 = [h10];
                    for h11 in (rz7.child_mask()).iter() {
                      rt.tick();
                      let hp22 = [h11];
                      let p23 = [h9, h10, h11];
                      let s24 = zp::single(&p23);
                      let mut s18 = zp::Space::new();
                      {
                        let mut wz19 = s18.write_zipper();
                        {
                          let mut rz25 = s24.read_zipper();
                          for h26 in (rz25.child_mask()).iter() {
                            rt.tick();
                            rz25.descend_to_byte(h26);
                            let hp35 = [h26];
                            let p36 = [0x05, h26];
                            let mut s33 = zp::Space::new();
                            {
                              let mut wz34 = s33.write_zipper();
                              wz34.descend_to(&p36);
                              wz34.set_val(());
                              wz34.ascend(2);
                              wz34.join_map_into(L2.clone());
                            }
                            for h27 in (rz25.child_mask()).iter() {
                              rt.tick();
                              rz25.descend_to_byte(h27);
                              for h28 in (rz25.child_mask()).iter() {
                                rt.tick();
                                let hp29 = [h28];
                                let p30 = [0x07, h28];
                                wz19.descend_to(&p30);
                                wz19.set_val(());
                                wz19.ascend(2);
                              }
                              let hp31 = [h27];
                              if !(rz25.child_mask()).is_empty_mask() {
                                let p32 = [0x06, h27];
                                wz19.descend_to(&p32);
                                wz19.set_val(());
                                wz19.ascend(2);
                                wz19.join_map_into(s33.clone());
                              }
                              rz25.ascend_byte();
                            }
                            rz25.ascend_byte();
                          }
                        }
                      }
                      let s37 = zp::cat(&s17, &s18);
                      let mut s40 = zp::Space::new();
                      {
                        let mut wz41 = s40.write_zipper();
                        {
                          let mut rz42 = s24.read_zipper();
                          for h43 in (rz42.child_mask()).iter() {
                            rt.tick();
                            rz42.descend_to_byte(h43);
                            let hp52 = [h43];
                            let p53 = [0x04, h43];
                            let mut s50 = zp::Space::new();
                            {
                              let mut wz51 = s50.write_zipper();
                              wz51.descend_to(&p53);
                              wz51.set_val(());
                              wz51.ascend(2);
                              wz51.join_map_into(L4.clone());
                            }
                            for h44 in (rz42.child_mask()).iter() {
                              rt.tick();
                              rz42.descend_to_byte(h44);
                              for h45 in (rz42.child_mask()).iter() {
                                rt.tick();
                                let hp46 = [h45];
                                let p47 = [0x07, h45];
                                wz41.descend_to(&p47);
                                wz41.set_val(());
                                wz41.ascend(2);
                              }
                              let hp48 = [h44];
                              if !(rz42.child_mask()).is_empty_mask() {
                                let p49 = [0x06, h44];
                                wz41.descend_to(&p49);
                                wz41.set_val(());
                                wz41.ascend(2);
                                wz41.join_map_into(s50.clone());
                              }
                              rz42.ascend_byte();
                            }
                            rz42.ascend_byte();
                          }
                        }
                      }
                      let s54 = zp::cat(&s39, &s40);
                      let mut s57 = zp::Space::new();
                      {
                        let mut wz58 = s57.write_zipper();
                        {
                          let mut rz59 = s24.read_zipper();
                          for h60 in (rz59.child_mask()).iter() {
                            rt.tick();
                            rz59.descend_to_byte(h60);
                            let hp69 = [h60];
                            let p70 = [0x04, h60];
                            let mut s67 = zp::Space::new();
                            {
                              let mut wz68 = s67.write_zipper();
                              wz68.descend_to(&p70);
                              wz68.set_val(());
                              wz68.ascend(2);
                              wz68.join_map_into(L6.clone());
                            }
                            for h61 in (rz59.child_mask()).iter() {
                              rt.tick();
                              rz59.descend_to_byte(h61);
                              for h62 in (rz59.child_mask()).iter() {
                                rt.tick();
                                let hp63 = [h62];
                                let p64 = [0x07, h62];
                                wz58.descend_to(&p64);
                                wz58.set_val(());
                                wz58.ascend(2);
                              }
                              let hp65 = [h61];
                              if !(rz59.child_mask()).is_empty_mask() {
                                let p66 = [0x05, h61];
                                wz58.descend_to(&p66);
                                wz58.set_val(());
                                wz58.ascend(2);
                                wz58.join_map_into(s67.clone());
                              }
                              rz59.ascend_byte();
                            }
                            rz59.ascend_byte();
                          }
                        }
                      }
                      let s71 = zp::cat(&s56, &s57);
                      let mut s74 = zp::Space::new();
                      {
                        let mut wz75 = s74.write_zipper();
                        {
                          let mut rz76 = s24.read_zipper();
                          for h77 in (rz76.child_mask()).iter() {
                            rt.tick();
                            rz76.descend_to_byte(h77);
                            let hp86 = [h77];
                            let p87 = [0x04, h77];
                            let mut s84 = zp::Space::new();
                            {
                              let mut wz85 = s84.write_zipper();
                              wz85.descend_to(&p87);
                              wz85.set_val(());
                              wz85.ascend(2);
                              wz85.join_map_into(L8.clone());
                            }
                            for h78 in (rz76.child_mask()).iter() {
                              rt.tick();
                              rz76.descend_to_byte(h78);
                              for h79 in (rz76.child_mask()).iter() {
                                rt.tick();
                                let hp80 = [h79];
                                let p81 = [0x06, h79];
                                wz75.descend_to(&p81);
                                wz75.set_val(());
                                wz75.ascend(2);
                              }
                              let hp82 = [h78];
                              if !(rz76.child_mask()).is_empty_mask() {
                                let p83 = [0x05, h78];
                                wz75.descend_to(&p83);
                                wz75.set_val(());
                                wz75.ascend(2);
                                wz75.join_map_into(s84.clone());
                              }
                              rz76.ascend_byte();
                            }
                            rz76.ascend_byte();
                          }
                        }
                      }
                      let s88 = zp::cat(&s73, &s74);
                      let mut s89 = s37.clone();
                      zp::grow(&mut s89, s54.clone());
                      zp::grow(&mut s89, s71.clone());
                      zp::grow(&mut s89, s88.clone());
                      let mut s12 = zp::Space::new();
                      {
                        let mut wz13 = s12.write_zipper();
                        {
                          let mut rz90 = s89.read_zipper();
                          for h91 in (rz90.child_mask()).iter() {
                            rt.tick();
                            rz90.descend_to_byte(h91);
                            let mut s92 = zp::Space::new();
                            {
                              let mut wz93 = s92.write_zipper();
                              z104.descend_to(&rz7.path()[0..1]);
                              for h105 in (z104.child_mask()).iter() {
                                rt.tick();
                                z104.descend_to_byte(h105);
                                wz93.descend_to_byte(h105);
                                z104.descend_to(&rz90.path()[0..1]);
                                wz93.join_into(&z104);
                                z104.ascend(1);
                                wz93.ascend_byte();
                                z104.ascend_byte();
                              }
                              z104.ascend(1);
                            }
                            let s106 = rz90.make_map();
                            zp::cat_into(&mut wz13, &s92, &s106);
                            rz90.ascend_byte();
                          }
                        }
                      }
                      {
                        let mut rz107 = s12.read_zipper();
                        for h108 in (rz107.child_mask()).iter() {
                          rt.tick();
                          rz107.descend_to_byte(h108);
                          let hp109 = [h108];
                          let p110 = [h8, h108];
                          let p111 = [h8, h108, h8];
                          rz107.descend_to(b"\x05");
                          let s116 = rz107.make_map();
                          rz107.ascend(1);
                          rz107.descend_to(b"\x06");
                          let s117 = rz107.make_map();
                          rz107.ascend(1);
                          let s118 = zp::cat(&s116, &s117);
                          rz107.descend_to(b"\x07");
                          let s119 = rz107.make_map();
                          rz107.ascend(1);
                          let s120 = zp::cat(&s118, &s119);
                          rz107.descend_to(b"\x04");
                          let s122 = rz107.make_map();
                          rz107.ascend(1);
                          let s123 = zp::cat(&s122, &s117);
                          let s124 = zp::cat(&s123, &s119);
                          let s126 = zp::cat(&s122, &s116);
                          let s127 = zp::cat(&s126, &s119);
                          let s129 = zp::cat(&s126, &s117);
                          z104.descend_to(&p111);
                          for h112 in (z104.child_mask()).iter() {
                            rt.tick();
                            let hp113 = [h112];
                            let s114 = zp::single(&hp113);
                            let s115 = zp::inter(&s114, &L1);
                            zp::cat_into(&mut wz6, &s115, &s120);
                            let s121 = zp::inter(&s114, &L3);
                            zp::cat_into(&mut wz6, &s121, &s124);
                            let s125 = zp::inter(&s114, &L5);
                            zp::cat_into(&mut wz6, &s125, &s127);
                            let s128 = zp::inter(&s114, &L7);
                            zp::cat_into(&mut wz6, &s128, &s129);
                          }
                          z104.ascend(3);
                          rz107.ascend_byte();
                        }
                      }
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
  zp::Program { key: "68fd4eff726d9108f0fb", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
