// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 93d65dda674b06c2c4a3
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x04" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x05" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x02\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x03\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x04\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x01\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x02\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x03\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x04\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x01\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x02\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x03\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x04\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x01\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x02\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x03\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x08" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x01\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x01\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x02\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x02\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x03\x00\x00\x00\x00" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x01\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x02\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x03\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x04\x00\x00\x00\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x01\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x04" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x06" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x04" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x07" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x05" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x06" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x07" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x08" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x00\x00\x00\x03" as &[u8], b"\x00\x00\x00\x02\x00\x00\x00\x02" as &[u8], b"\x00\x00\x00\x03\x00\x00\x00\x01" as &[u8], b"\x00\x00\x00\x04\x00\x00\x00\x00" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut z21 = L0.read_zipper();
    let mut z34 = L1.read_zipper();
    let mut z35 = L2.read_zipper();
    let mut z38 = L3.read_zipper();
    let mut z39 = L4.read_zipper();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          let hp14 = [h10];
          for h11 in (rz9.child_mask()).iter() {
            rt.tick();
            rz9.descend_to_byte(h11);
            let hp15 = [h11];
            for h12 in (rz9.child_mask()).iter() {
              rt.tick();
              rz9.descend_to_byte(h12);
              let hp16 = [h12];
              for h13 in (rz9.child_mask()).iter() {
                rt.tick();
                let hp17 = [h13];
                let p18 = [h10, h11, h12, h13];
                wz8.descend_to(&p18);
                let mut s19 = zp::Space::new();
                {
                  let mut wz20 = s19.write_zipper();
                  for h22 in (z21.child_mask()).iter() {
                    rt.tick();
                    z21.descend_to_byte(h22);
                    let hp26 = [h22];
                    for h23 in (z21.child_mask()).iter() {
                      rt.tick();
                      z21.descend_to_byte(h23);
                      let hp27 = [h23];
                      for h24 in (z21.child_mask()).iter() {
                        rt.tick();
                        z21.descend_to_byte(h24);
                        let hp28 = [h24];
                        for h25 in (z21.child_mask()).iter() {
                          rt.tick();
                          let hp29 = [h25];
                          let p30 = [h22, h23, h24, h25];
                          let p31 = [0x00, 0x00, 0x00, 0x01, h22, h23, h24, h25];
                          wz20.descend_to(&p31);
                          wz20.set_val(());
                          wz20.ascend(8);
                          wz20.descend_to(&p30);
                          wz20.descend_to(&p18);
                          wz20.set_val(());
                          wz20.ascend(4);
                          wz20.ascend(4);
                          let mut s32 = zp::Space::new();
                          {
                            let mut wz33 = s32.write_zipper();
                            z34.descend_to(&p30);
                            wz33.join_into(&z34);
                            z34.ascend(4);
                            z35.descend_to(&p30);
                            wz33.join_into(&z35);
                            z35.ascend(4);
                          }
                          let mut s36 = zp::Space::new();
                          {
                            let mut wz37 = s36.write_zipper();
                            z38.descend_to(&p18);
                            z38.descend_to(&p30);
                            wz37.join_into(&z38);
                            z38.ascend(4 + 4);
                            z39.descend_to(&p18);
                            z39.descend_to(&p30);
                            wz37.join_into(&z39);
                            z39.ascend(4 + 4);
                          }
                          zp::cat_into(&mut wz20, &s32, &s36);
                        }
                        z21.ascend_byte();
                      }
                      z21.ascend_byte();
                    }
                    z21.ascend_byte();
                  }
                }
                let s40 = zp::inter(&s19, &L5);
                wz8.join_map_into(s40);
                wz8.ascend(4);
              }
              rz9.ascend_byte();
            }
            rz9.ascend_byte();
          }
          rz9.ascend_byte();
        }
      }
    }
    let mut z89 = L6.read_zipper();
    let mut z90 = L7.read_zipper();
    let mut s63 = zp::Space::new();
    {
      let mut wz64 = s63.write_zipper();
      for h65 in (z21.child_mask()).iter() {
        rt.tick();
        z21.descend_to_byte(h65);
        let hp69 = [h65];
        for h66 in (z21.child_mask()).iter() {
          rt.tick();
          z21.descend_to_byte(h66);
          let hp70 = [h66];
          for h67 in (z21.child_mask()).iter() {
            rt.tick();
            z21.descend_to_byte(h67);
            let hp71 = [h67];
            for h68 in (z21.child_mask()).iter() {
              rt.tick();
              let hp72 = [h68];
              let p73 = [h65, h66, h67, h68];
              wz64.descend_to(&p73);
              let mut s74 = zp::Space::new();
              {
                let mut wz75 = s74.write_zipper();
                {
                  let mut rz76 = L0.read_zipper();
                  for h77 in (rz76.child_mask()).iter() {
                    rt.tick();
                    rz76.descend_to_byte(h77);
                    let hp81 = [h77];
                    for h78 in (rz76.child_mask()).iter() {
                      rt.tick();
                      rz76.descend_to_byte(h78);
                      let hp82 = [h78];
                      for h79 in (rz76.child_mask()).iter() {
                        rt.tick();
                        rz76.descend_to_byte(h79);
                        let hp83 = [h79];
                        for h80 in (rz76.child_mask()).iter() {
                          rt.tick();
                          let hp84 = [h80];
                          let p85 = [h77, h78, h79, h80];
                          let p86 = [0x00, 0x00, 0x00, 0x02, h77, h78, h79, h80];
                          wz75.descend_to(&p86);
                          wz75.set_val(());
                          wz75.ascend(8);
                          wz75.descend_to(&p85);
                          wz75.descend_to(&p73);
                          wz75.set_val(());
                          wz75.ascend(4);
                          wz75.ascend(4);
                          let mut s87 = zp::Space::new();
                          {
                            let mut wz88 = s87.write_zipper();
                            z89.descend_to(&p85);
                            wz88.join_into(&z89);
                            z89.ascend(4);
                            z90.descend_to(&p85);
                            wz88.join_into(&z90);
                            z90.ascend(4);
                          }
                          let mut s91 = zp::Space::new();
                          {
                            let mut wz92 = s91.write_zipper();
                            z38.descend_to(&p73);
                            z38.descend_to(&p85);
                            wz92.join_into(&z38);
                            z38.ascend(4 + 4);
                            z39.descend_to(&p73);
                            z39.descend_to(&p85);
                            wz92.join_into(&z39);
                            z39.ascend(4 + 4);
                          }
                          zp::cat_into(&mut wz75, &s87, &s91);
                        }
                        rz76.ascend_byte();
                      }
                      rz76.ascend_byte();
                    }
                    rz76.ascend_byte();
                  }
                }
              }
              let s93 = zp::inter(&s74, &L5);
              wz64.join_map_into(s93);
              wz64.ascend(4);
            }
            z21.ascend_byte();
          }
          z21.ascend_byte();
        }
        z21.ascend_byte();
      }
    }
    let mut z94 = s63.read_zipper();
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz41 = s7.read_zipper();
        for h42 in (rz41.child_mask()).iter() {
          rt.tick();
          rz41.descend_to_byte(h42);
          let hp58 = [h42];
          for h43 in (rz41.child_mask()).iter() {
            rt.tick();
            rz41.descend_to_byte(h43);
            let hp59 = [h43];
            for h44 in (rz41.child_mask()).iter() {
              rt.tick();
              rz41.descend_to_byte(h44);
              let hp60 = [h44];
              for h45 in (rz41.child_mask()).iter() {
                rt.tick();
                rz41.descend_to_byte(h45);
                rz41.descend_to(b"\x00\x00\x00\x02");
                let s46 = rz41.make_map();
                rz41.ascend(4);
                let s47 = zp::sub(&L0, &s46);
                let hp61 = [h45];
                {
                  let mut rz48 = s47.read_zipper();
                  for h49 in (rz48.child_mask()).iter() {
                    rt.tick();
                    rz48.descend_to_byte(h49);
                    let hp53 = [h49];
                    for h50 in (rz48.child_mask()).iter() {
                      rt.tick();
                      rz48.descend_to_byte(h50);
                      let hp54 = [h50];
                      for h51 in (rz48.child_mask()).iter() {
                        rt.tick();
                        rz48.descend_to_byte(h51);
                        let hp55 = [h51];
                        for h52 in (rz48.child_mask()).iter() {
                          rt.tick();
                          let hp56 = [h52];
                          let p57 = [h49, h50, h51, h52];
                          let p62 = [h49, h50, h51, h52, h42, h43, h44, h45];
                          wz6.descend_to(&p62);
                          z94.descend_to(&p57);
                          wz6.join_into(&z94);
                          z94.ascend(4);
                          wz6.join_into(&rz41);
                          wz6.ascend(8);
                        }
                        rz48.ascend_byte();
                      }
                      rz48.ascend_byte();
                    }
                    rz48.ascend_byte();
                  }
                }
                rz41.ascend_byte();
              }
              rz41.ascend_byte();
            }
            rz41.ascend_byte();
          }
          rz41.ascend_byte();
        }
      }
    }
    let mut z151 = L8.read_zipper();
    let mut z152 = L9.read_zipper();
    let mut s125 = zp::Space::new();
    {
      let mut wz126 = s125.write_zipper();
      for h127 in (z21.child_mask()).iter() {
        rt.tick();
        z21.descend_to_byte(h127);
        let hp131 = [h127];
        for h128 in (z21.child_mask()).iter() {
          rt.tick();
          z21.descend_to_byte(h128);
          let hp132 = [h128];
          for h129 in (z21.child_mask()).iter() {
            rt.tick();
            z21.descend_to_byte(h129);
            let hp133 = [h129];
            for h130 in (z21.child_mask()).iter() {
              rt.tick();
              let hp134 = [h130];
              let p135 = [h127, h128, h129, h130];
              wz126.descend_to(&p135);
              let mut s136 = zp::Space::new();
              {
                let mut wz137 = s136.write_zipper();
                {
                  let mut rz138 = L0.read_zipper();
                  for h139 in (rz138.child_mask()).iter() {
                    rt.tick();
                    rz138.descend_to_byte(h139);
                    let hp143 = [h139];
                    for h140 in (rz138.child_mask()).iter() {
                      rt.tick();
                      rz138.descend_to_byte(h140);
                      let hp144 = [h140];
                      for h141 in (rz138.child_mask()).iter() {
                        rt.tick();
                        rz138.descend_to_byte(h141);
                        let hp145 = [h141];
                        for h142 in (rz138.child_mask()).iter() {
                          rt.tick();
                          let hp146 = [h142];
                          let p147 = [h139, h140, h141, h142];
                          let p148 = [0x00, 0x00, 0x00, 0x03, h139, h140, h141, h142];
                          wz137.descend_to(&p148);
                          wz137.set_val(());
                          wz137.ascend(8);
                          wz137.descend_to(&p147);
                          wz137.descend_to(&p135);
                          wz137.set_val(());
                          wz137.ascend(4);
                          wz137.ascend(4);
                          let mut s149 = zp::Space::new();
                          {
                            let mut wz150 = s149.write_zipper();
                            z151.descend_to(&p147);
                            wz150.join_into(&z151);
                            z151.ascend(4);
                            z152.descend_to(&p147);
                            wz150.join_into(&z152);
                            z152.ascend(4);
                          }
                          let mut s153 = zp::Space::new();
                          {
                            let mut wz154 = s153.write_zipper();
                            z38.descend_to(&p135);
                            z38.descend_to(&p147);
                            wz154.join_into(&z38);
                            z38.ascend(4 + 4);
                            z39.descend_to(&p135);
                            z39.descend_to(&p147);
                            wz154.join_into(&z39);
                            z39.ascend(4 + 4);
                          }
                          zp::cat_into(&mut wz137, &s149, &s153);
                        }
                        rz138.ascend_byte();
                      }
                      rz138.ascend_byte();
                    }
                    rz138.ascend_byte();
                  }
                }
              }
              let s155 = zp::inter(&s136, &L5);
              wz126.join_map_into(s155);
              wz126.ascend(4);
            }
            z21.ascend_byte();
          }
          z21.ascend_byte();
        }
        z21.ascend_byte();
      }
    }
    let mut z156 = s125.read_zipper();
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz95 = s5.read_zipper();
        for h96 in (rz95.child_mask()).iter() {
          rt.tick();
          rz95.descend_to_byte(h96);
          let hp116 = [h96];
          for h97 in (rz95.child_mask()).iter() {
            rt.tick();
            rz95.descend_to_byte(h97);
            let hp117 = [h97];
            for h98 in (rz95.child_mask()).iter() {
              rt.tick();
              rz95.descend_to_byte(h98);
              let hp118 = [h98];
              for h99 in (rz95.child_mask()).iter() {
                rt.tick();
                rz95.descend_to_byte(h99);
                let hp119 = [h99];
                for h100 in (rz95.child_mask()).iter() {
                  rt.tick();
                  rz95.descend_to_byte(h100);
                  let hp120 = [h100];
                  for h101 in (rz95.child_mask()).iter() {
                    rt.tick();
                    rz95.descend_to_byte(h101);
                    let hp121 = [h101];
                    for h102 in (rz95.child_mask()).iter() {
                      rt.tick();
                      rz95.descend_to_byte(h102);
                      let hp122 = [h102];
                      for h103 in (rz95.child_mask()).iter() {
                        rt.tick();
                        rz95.descend_to_byte(h103);
                        rz95.descend_to(b"\x00\x00\x00\x03");
                        let s104 = rz95.make_map();
                        rz95.ascend(4);
                        let s105 = zp::sub(&L0, &s104);
                        let hp123 = [h103];
                        {
                          let mut rz106 = s105.read_zipper();
                          for h107 in (rz106.child_mask()).iter() {
                            rt.tick();
                            rz106.descend_to_byte(h107);
                            let hp111 = [h107];
                            for h108 in (rz106.child_mask()).iter() {
                              rt.tick();
                              rz106.descend_to_byte(h108);
                              let hp112 = [h108];
                              for h109 in (rz106.child_mask()).iter() {
                                rt.tick();
                                rz106.descend_to_byte(h109);
                                let hp113 = [h109];
                                for h110 in (rz106.child_mask()).iter() {
                                  rt.tick();
                                  let hp114 = [h110];
                                  let p115 = [h107, h108, h109, h110];
                                  let p124 = [h107, h108, h109, h110, h96, h97, h98, h99, h100, h101, h102, h103];
                                  wz4.descend_to(&p124);
                                  z156.descend_to(&p115);
                                  wz4.join_into(&z156);
                                  z156.ascend(4);
                                  wz4.join_into(&rz95);
                                  wz4.ascend(12);
                                }
                                rz106.ascend_byte();
                              }
                              rz106.ascend_byte();
                            }
                            rz106.ascend_byte();
                          }
                        }
                        rz95.ascend_byte();
                      }
                      rz95.ascend_byte();
                    }
                    rz95.ascend_byte();
                  }
                  rz95.ascend_byte();
                }
                rz95.ascend_byte();
              }
              rz95.ascend_byte();
            }
            rz95.ascend_byte();
          }
          rz95.ascend_byte();
        }
      }
    }
    let mut z221 = L10.read_zipper();
    let mut z222 = L11.read_zipper();
    let mut s195 = zp::Space::new();
    {
      let mut wz196 = s195.write_zipper();
      for h197 in (z21.child_mask()).iter() {
        rt.tick();
        z21.descend_to_byte(h197);
        let hp201 = [h197];
        for h198 in (z21.child_mask()).iter() {
          rt.tick();
          z21.descend_to_byte(h198);
          let hp202 = [h198];
          for h199 in (z21.child_mask()).iter() {
            rt.tick();
            z21.descend_to_byte(h199);
            let hp203 = [h199];
            for h200 in (z21.child_mask()).iter() {
              rt.tick();
              let hp204 = [h200];
              let p205 = [h197, h198, h199, h200];
              wz196.descend_to(&p205);
              let mut s206 = zp::Space::new();
              {
                let mut wz207 = s206.write_zipper();
                {
                  let mut rz208 = L0.read_zipper();
                  for h209 in (rz208.child_mask()).iter() {
                    rt.tick();
                    rz208.descend_to_byte(h209);
                    let hp213 = [h209];
                    for h210 in (rz208.child_mask()).iter() {
                      rt.tick();
                      rz208.descend_to_byte(h210);
                      let hp214 = [h210];
                      for h211 in (rz208.child_mask()).iter() {
                        rt.tick();
                        rz208.descend_to_byte(h211);
                        let hp215 = [h211];
                        for h212 in (rz208.child_mask()).iter() {
                          rt.tick();
                          let hp216 = [h212];
                          let p217 = [h209, h210, h211, h212];
                          let p218 = [0x00, 0x00, 0x00, 0x04, h209, h210, h211, h212];
                          wz207.descend_to(&p218);
                          wz207.set_val(());
                          wz207.ascend(8);
                          wz207.descend_to(&p217);
                          wz207.descend_to(&p205);
                          wz207.set_val(());
                          wz207.ascend(4);
                          wz207.ascend(4);
                          let mut s219 = zp::Space::new();
                          {
                            let mut wz220 = s219.write_zipper();
                            z221.descend_to(&p217);
                            wz220.join_into(&z221);
                            z221.ascend(4);
                            z222.descend_to(&p217);
                            wz220.join_into(&z222);
                            z222.ascend(4);
                          }
                          let mut s223 = zp::Space::new();
                          {
                            let mut wz224 = s223.write_zipper();
                            z38.descend_to(&p205);
                            z38.descend_to(&p217);
                            wz224.join_into(&z38);
                            z38.ascend(4 + 4);
                            z39.descend_to(&p205);
                            z39.descend_to(&p217);
                            wz224.join_into(&z39);
                            z39.ascend(4 + 4);
                          }
                          zp::cat_into(&mut wz207, &s219, &s223);
                        }
                        rz208.ascend_byte();
                      }
                      rz208.ascend_byte();
                    }
                    rz208.ascend_byte();
                  }
                }
              }
              let s225 = zp::inter(&s206, &L5);
              wz196.join_map_into(s225);
              wz196.ascend(4);
            }
            z21.ascend_byte();
          }
          z21.ascend_byte();
        }
        z21.ascend_byte();
      }
    }
    let mut z226 = s195.read_zipper();
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz157 = s3.read_zipper();
        for h158 in (rz157.child_mask()).iter() {
          rt.tick();
          rz157.descend_to_byte(h158);
          let hp182 = [h158];
          for h159 in (rz157.child_mask()).iter() {
            rt.tick();
            rz157.descend_to_byte(h159);
            let hp183 = [h159];
            for h160 in (rz157.child_mask()).iter() {
              rt.tick();
              rz157.descend_to_byte(h160);
              let hp184 = [h160];
              for h161 in (rz157.child_mask()).iter() {
                rt.tick();
                rz157.descend_to_byte(h161);
                let hp185 = [h161];
                for h162 in (rz157.child_mask()).iter() {
                  rt.tick();
                  rz157.descend_to_byte(h162);
                  let hp186 = [h162];
                  for h163 in (rz157.child_mask()).iter() {
                    rt.tick();
                    rz157.descend_to_byte(h163);
                    let hp187 = [h163];
                    for h164 in (rz157.child_mask()).iter() {
                      rt.tick();
                      rz157.descend_to_byte(h164);
                      let hp188 = [h164];
                      for h165 in (rz157.child_mask()).iter() {
                        rt.tick();
                        rz157.descend_to_byte(h165);
                        let hp189 = [h165];
                        for h166 in (rz157.child_mask()).iter() {
                          rt.tick();
                          rz157.descend_to_byte(h166);
                          let hp190 = [h166];
                          for h167 in (rz157.child_mask()).iter() {
                            rt.tick();
                            rz157.descend_to_byte(h167);
                            let hp191 = [h167];
                            for h168 in (rz157.child_mask()).iter() {
                              rt.tick();
                              rz157.descend_to_byte(h168);
                              let hp192 = [h168];
                              for h169 in (rz157.child_mask()).iter() {
                                rt.tick();
                                rz157.descend_to_byte(h169);
                                rz157.descend_to(b"\x00\x00\x00\x04");
                                let s170 = rz157.make_map();
                                rz157.ascend(4);
                                let s171 = zp::sub(&L0, &s170);
                                let hp193 = [h169];
                                {
                                  let mut rz172 = s171.read_zipper();
                                  for h173 in (rz172.child_mask()).iter() {
                                    rt.tick();
                                    rz172.descend_to_byte(h173);
                                    let hp177 = [h173];
                                    for h174 in (rz172.child_mask()).iter() {
                                      rt.tick();
                                      rz172.descend_to_byte(h174);
                                      let hp178 = [h174];
                                      for h175 in (rz172.child_mask()).iter() {
                                        rt.tick();
                                        rz172.descend_to_byte(h175);
                                        let hp179 = [h175];
                                        for h176 in (rz172.child_mask()).iter() {
                                          rt.tick();
                                          let hp180 = [h176];
                                          let p181 = [h173, h174, h175, h176];
                                          let p194 = [h173, h174, h175, h176, h158, h159, h160, h161, h162, h163, h164, h165, h166, h167, h168, h169];
                                          wz2.descend_to(&p194);
                                          z226.descend_to(&p181);
                                          wz2.join_into(&z226);
                                          z226.ascend(4);
                                          wz2.join_into(&rz157);
                                          wz2.ascend(16);
                                        }
                                        rz172.ascend_byte();
                                      }
                                      rz172.ascend_byte();
                                    }
                                    rz172.ascend_byte();
                                  }
                                }
                                rz157.ascend_byte();
                              }
                              rz157.ascend_byte();
                            }
                            rz157.ascend_byte();
                          }
                          rz157.ascend_byte();
                        }
                        rz157.ascend_byte();
                      }
                      rz157.ascend_byte();
                    }
                    rz157.ascend_byte();
                  }
                  rz157.ascend_byte();
                }
                rz157.ascend_byte();
              }
              rz157.ascend_byte();
            }
            rz157.ascend_byte();
          }
          rz157.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "93d65dda674b06c2c4a3", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
