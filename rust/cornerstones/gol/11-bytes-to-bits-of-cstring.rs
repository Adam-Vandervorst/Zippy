// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target bytes->bits(cstring) (bits dialect), compiled from the optimized graph in 11-bytes-to-bits-of-cstring.graph; program key 929d7e4540dbc4a28184
// constants and literals are in the code; inputs, bound by position from 11-bytes-to-bits-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 11-bytes-to-bits-of-cstring.rs -o 11-bytes-to-bits-of-cstring
// run:   ./11-bytes-to-bits-of-cstring 11-bytes-to-bits-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x00\x01\x01\x00\x01\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x01\x00\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s9 = zp::res(b0, &L0);
    let mut z23 = L1.read_zipper();
    let mut z24 = L2.read_zipper();
    let mut z25 = L3.read_zipper();
    let s27 = zp::raf(b0, &L0);
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz10 = s9.read_zipper();
        for h11 in (rz10.child_mask()).iter() {
          rt.tick();
          rz10.descend_to_byte(h11);
          let p19 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let mut s21 = zp::Space::new();
          {
            let mut wz22 = s21.write_zipper();
            z23.descend_to(&p19);
            wz22.join_into(&z23);
            z23.ascend((&p19).len());
            z24.descend_to(&p19);
            wz22.join_into(&z24);
            z24.ascend((&p19).len());
            z25.descend_to(&p19);
            wz22.join_into(&z25);
            z25.ascend((&p19).len());
          }
          for h12 in (rz10.child_mask()).iter() {
            rt.tick();
            rz10.descend_to_byte(h12);
            for h13 in (rz10.child_mask()).iter() {
              rt.tick();
              rz10.descend_to_byte(h13);
              for h14 in (rz10.child_mask()).iter() {
                rt.tick();
                rz10.descend_to_byte(h14);
                for h15 in (rz10.child_mask()).iter() {
                  rt.tick();
                  rz10.descend_to_byte(h15);
                  for h16 in (rz10.child_mask()).iter() {
                    rt.tick();
                    rz10.descend_to_byte(h16);
                    for h17 in (rz10.child_mask()).iter() {
                      rt.tick();
                      rz10.descend_to_byte(h17);
                      for h18 in (rz10.child_mask()).iter() {
                        rt.tick();
                        rz10.descend_to_byte(h18);
                        let s20 = rz10.make_map();
                        let s26 = r3(rt, b"", &p19, &s20, b1, &s21, b2);
                        wz8.join_map_into(s26);
                        rz10.ascend_byte();
                      }
                      rz10.ascend_byte();
                    }
                    rz10.ascend_byte();
                  }
                  rz10.ascend_byte();
                }
                rz10.ascend_byte();
              }
              rz10.ascend_byte();
            }
            rz10.ascend_byte();
          }
          rz10.ascend_byte();
        }
      }
      {
        let mut rz28 = s27.read_zipper();
        for h29 in (rz28.child_mask()).iter() {
          rt.tick();
          rz28.descend_to_byte(h29);
          let hp37 = [h29];
          for h30 in (rz28.child_mask()).iter() {
            rt.tick();
            rz28.descend_to_byte(h30);
            let hp38 = [h30];
            for h31 in (rz28.child_mask()).iter() {
              rt.tick();
              rz28.descend_to_byte(h31);
              let hp39 = [h31];
              for h32 in (rz28.child_mask()).iter() {
                rt.tick();
                rz28.descend_to_byte(h32);
                let hp40 = [h32];
                for h33 in (rz28.child_mask()).iter() {
                  rt.tick();
                  rz28.descend_to_byte(h33);
                  let hp41 = [h33];
                  for h34 in (rz28.child_mask()).iter() {
                    rt.tick();
                    rz28.descend_to_byte(h34);
                    let hp42 = [h34];
                    for h35 in (rz28.child_mask()).iter() {
                      rt.tick();
                      rz28.descend_to_byte(h35);
                      let hp43 = [h35];
                      for h36 in (rz28.child_mask()).iter() {
                        rt.tick();
                        rz28.descend_to_byte(h36);
                        let hp44 = [h36];
                        let p45 = zp::cat_path(a0, &rz28.path()[0..8]);
                        let s46 = rz28.make_map();
                        let s47 = r0(rt, &p45, &s46, b1, b2);
                        wz8.join_map_into(s47);
                        rz28.ascend_byte();
                      }
                      rz28.ascend_byte();
                    }
                    rz28.ascend_byte();
                  }
                  rz28.ascend_byte();
                }
                rz28.ascend_byte();
              }
              rz28.ascend_byte();
            }
            rz28.ascend_byte();
          }
          rz28.ascend_byte();
        }
      }
    }
    let res48 = s7;
    rt.leave();
    res48
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s51 = zp::res(b0, &L0);
    let mut z65 = L1.read_zipper();
    let mut z66 = L2.read_zipper();
    let mut z67 = L3.read_zipper();
    let s69 = zp::raf(b0, &L0);
    let mut s49 = zp::Space::new();
    {
      let mut wz50 = s49.write_zipper();
      {
        let mut rz52 = s51.read_zipper();
        for h53 in (rz52.child_mask()).iter() {
          rt.tick();
          rz52.descend_to_byte(h53);
          let p61 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let mut s63 = zp::Space::new();
          {
            let mut wz64 = s63.write_zipper();
            z65.descend_to(&p61);
            wz64.join_into(&z65);
            z65.ascend((&p61).len());
            z66.descend_to(&p61);
            wz64.join_into(&z66);
            z66.ascend((&p61).len());
            z67.descend_to(&p61);
            wz64.join_into(&z67);
            z67.ascend((&p61).len());
          }
          for h54 in (rz52.child_mask()).iter() {
            rt.tick();
            rz52.descend_to_byte(h54);
            for h55 in (rz52.child_mask()).iter() {
              rt.tick();
              rz52.descend_to_byte(h55);
              for h56 in (rz52.child_mask()).iter() {
                rt.tick();
                rz52.descend_to_byte(h56);
                for h57 in (rz52.child_mask()).iter() {
                  rt.tick();
                  rz52.descend_to_byte(h57);
                  for h58 in (rz52.child_mask()).iter() {
                    rt.tick();
                    rz52.descend_to_byte(h58);
                    for h59 in (rz52.child_mask()).iter() {
                      rt.tick();
                      rz52.descend_to_byte(h59);
                      for h60 in (rz52.child_mask()).iter() {
                        rt.tick();
                        rz52.descend_to_byte(h60);
                        let s62 = rz52.make_map();
                        let s68 = r4(rt, b"", &p61, &s62, b1, &s63, b2);
                        wz50.join_map_into(s68);
                        rz52.ascend_byte();
                      }
                      rz52.ascend_byte();
                    }
                    rz52.ascend_byte();
                  }
                  rz52.ascend_byte();
                }
                rz52.ascend_byte();
              }
              rz52.ascend_byte();
            }
            rz52.ascend_byte();
          }
          rz52.ascend_byte();
        }
      }
      {
        let mut rz70 = s69.read_zipper();
        for h71 in (rz70.child_mask()).iter() {
          rt.tick();
          rz70.descend_to_byte(h71);
          let hp79 = [h71];
          for h72 in (rz70.child_mask()).iter() {
            rt.tick();
            rz70.descend_to_byte(h72);
            let hp80 = [h72];
            for h73 in (rz70.child_mask()).iter() {
              rt.tick();
              rz70.descend_to_byte(h73);
              let hp81 = [h73];
              for h74 in (rz70.child_mask()).iter() {
                rt.tick();
                rz70.descend_to_byte(h74);
                let hp82 = [h74];
                for h75 in (rz70.child_mask()).iter() {
                  rt.tick();
                  rz70.descend_to_byte(h75);
                  let hp83 = [h75];
                  for h76 in (rz70.child_mask()).iter() {
                    rt.tick();
                    rz70.descend_to_byte(h76);
                    let hp84 = [h76];
                    for h77 in (rz70.child_mask()).iter() {
                      rt.tick();
                      rz70.descend_to_byte(h77);
                      let hp85 = [h77];
                      for h78 in (rz70.child_mask()).iter() {
                        rt.tick();
                        rz70.descend_to_byte(h78);
                        let hp86 = [h78];
                        let p87 = zp::cat_path(a0, &rz70.path()[0..8]);
                        let s88 = rz70.make_map();
                        let s89 = r1(rt, &p87, &s88, b1, b2);
                        wz50.join_map_into(s89);
                        rz70.ascend_byte();
                      }
                      rz70.ascend_byte();
                    }
                    rz70.ascend_byte();
                  }
                  rz70.ascend_byte();
                }
                rz70.ascend_byte();
              }
              rz70.ascend_byte();
            }
            rz70.ascend_byte();
          }
          rz70.ascend_byte();
        }
      }
    }
    let res90 = s49;
    rt.leave();
    res90
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space) -> zp::Space {
    rt.enter();
    let s93 = zp::res(b0, &L0);
    let mut z107 = L1.read_zipper();
    let mut z108 = L2.read_zipper();
    let mut z109 = L3.read_zipper();
    let s111 = zp::raf(b0, &L0);
    let mut s91 = zp::Space::new();
    {
      let mut wz92 = s91.write_zipper();
      {
        let mut rz94 = s93.read_zipper();
        for h95 in (rz94.child_mask()).iter() {
          rt.tick();
          rz94.descend_to_byte(h95);
          let p103 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
          let mut s105 = zp::Space::new();
          {
            let mut wz106 = s105.write_zipper();
            z107.descend_to(&p103);
            wz106.join_into(&z107);
            z107.ascend((&p103).len());
            z108.descend_to(&p103);
            wz106.join_into(&z108);
            z108.ascend((&p103).len());
            z109.descend_to(&p103);
            wz106.join_into(&z109);
            z109.ascend((&p103).len());
          }
          for h96 in (rz94.child_mask()).iter() {
            rt.tick();
            rz94.descend_to_byte(h96);
            for h97 in (rz94.child_mask()).iter() {
              rt.tick();
              rz94.descend_to_byte(h97);
              for h98 in (rz94.child_mask()).iter() {
                rt.tick();
                rz94.descend_to_byte(h98);
                for h99 in (rz94.child_mask()).iter() {
                  rt.tick();
                  rz94.descend_to_byte(h99);
                  for h100 in (rz94.child_mask()).iter() {
                    rt.tick();
                    rz94.descend_to_byte(h100);
                    for h101 in (rz94.child_mask()).iter() {
                      rt.tick();
                      rz94.descend_to_byte(h101);
                      for h102 in (rz94.child_mask()).iter() {
                        rt.tick();
                        rz94.descend_to_byte(h102);
                        let s104 = rz94.make_map();
                        let s110 = r5(rt, b"", &p103, &s104, &s105);
                        wz92.join_map_into(s110);
                        rz94.ascend_byte();
                      }
                      rz94.ascend_byte();
                    }
                    rz94.ascend_byte();
                  }
                  rz94.ascend_byte();
                }
                rz94.ascend_byte();
              }
              rz94.ascend_byte();
            }
            rz94.ascend_byte();
          }
          rz94.ascend_byte();
        }
      }
      {
        let mut rz112 = s111.read_zipper();
        for h113 in (rz112.child_mask()).iter() {
          rt.tick();
          rz112.descend_to_byte(h113);
          let hp121 = [h113];
          for h114 in (rz112.child_mask()).iter() {
            rt.tick();
            rz112.descend_to_byte(h114);
            let hp122 = [h114];
            for h115 in (rz112.child_mask()).iter() {
              rt.tick();
              rz112.descend_to_byte(h115);
              let hp123 = [h115];
              for h116 in (rz112.child_mask()).iter() {
                rt.tick();
                rz112.descend_to_byte(h116);
                let hp124 = [h116];
                for h117 in (rz112.child_mask()).iter() {
                  rt.tick();
                  rz112.descend_to_byte(h117);
                  let hp125 = [h117];
                  for h118 in (rz112.child_mask()).iter() {
                    rt.tick();
                    rz112.descend_to_byte(h118);
                    let hp126 = [h118];
                    for h119 in (rz112.child_mask()).iter() {
                      rt.tick();
                      rz112.descend_to_byte(h119);
                      let hp127 = [h119];
                      for h120 in (rz112.child_mask()).iter() {
                        rt.tick();
                        rz112.descend_to_byte(h120);
                        let hp128 = [h120];
                        let p129 = zp::cat_path(a0, &rz112.path()[0..8]);
                        let s130 = rz112.make_map();
                        let s131 = r2(rt, &p129, &s130);
                        wz92.join_map_into(s131);
                        rz112.ascend_byte();
                      }
                      rz112.ascend_byte();
                    }
                    rz112.ascend_byte();
                  }
                  rz112.ascend_byte();
                }
                rz112.ascend_byte();
              }
              rz112.ascend_byte();
            }
            rz112.ascend_byte();
          }
          rz112.ascend_byte();
        }
      }
    }
    let res132 = s91;
    rt.leave();
    res132
}

fn r3(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s135 = zp::raf(b0, &L0);
    let s156 = zp::res(b0, &L0);
    let mut s133 = zp::Space::new();
    {
      let mut wz134 = s133.write_zipper();
      {
        let mut rz136 = s135.read_zipper();
        for h137 in (rz136.child_mask()).iter() {
          rt.tick();
          rz136.descend_to_byte(h137);
          let hp145 = [h137];
          for h138 in (rz136.child_mask()).iter() {
            rt.tick();
            rz136.descend_to_byte(h138);
            let hp146 = [h138];
            for h139 in (rz136.child_mask()).iter() {
              rt.tick();
              rz136.descend_to_byte(h139);
              let hp147 = [h139];
              for h140 in (rz136.child_mask()).iter() {
                rt.tick();
                rz136.descend_to_byte(h140);
                let hp148 = [h140];
                for h141 in (rz136.child_mask()).iter() {
                  rt.tick();
                  rz136.descend_to_byte(h141);
                  let hp149 = [h141];
                  for h142 in (rz136.child_mask()).iter() {
                    rt.tick();
                    rz136.descend_to_byte(h142);
                    let hp150 = [h142];
                    for h143 in (rz136.child_mask()).iter() {
                      rt.tick();
                      rz136.descend_to_byte(h143);
                      let hp151 = [h143];
                      for h144 in (rz136.child_mask()).iter() {
                        rt.tick();
                        rz136.descend_to_byte(h144);
                        let hp152 = [h144];
                        let p153 = zp::cat_path(a0, &rz136.path()[0..8]);
                        let s154 = rz136.make_map();
                        let s155 = r3(rt, &p153, a1, &s154, b1, b2, b3);
                        wz134.join_map_into(s155);
                        rz136.ascend_byte();
                      }
                      rz136.ascend_byte();
                    }
                    rz136.ascend_byte();
                  }
                  rz136.ascend_byte();
                }
                rz136.ascend_byte();
              }
              rz136.ascend_byte();
            }
            rz136.ascend_byte();
          }
          rz136.ascend_byte();
        }
      }
      let g157 = { let mut z = s156.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g157 {
        let p162 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let mut s160 = zp::Space::new();
        {
          let mut wz161 = s160.write_zipper();
          {
            let mut rz163 = L1.read_zipper();
            rz163.descend_to(&p162);
            wz161.join_into(&rz163);
          }
          {
            let mut rz164 = L2.read_zipper();
            rz164.descend_to(&p162);
            wz161.join_into(&rz164);
          }
          {
            let mut rz165 = L3.read_zipper();
            rz165.descend_to(&p162);
            wz161.join_into(&rz165);
          }
        }
        let s166 = zp::cat(b2, &s160);
        let s167 = zp::single(&p162);
        let s168 = zp::wrap(&s167, a1);
        let s169 = zp::sub(&s166, &s168);
        let s170 = zp::inter(&s169, b3);
        let s171 = zp::take(&s170, 1, 2);
        let p173 = zp::cat_path(a1, &p162);
        let s174 = zp::single(&p173);
        let mut s158 = zp::Space::new();
        {
          let mut wz159 = s158.write_zipper();
          let g172 = { let mut z = s171.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g172 {
            wz159.join_map_into(s174.clone());
          }
        }
        let s177 = zp::take(&s170, 2, 3);
        let mut s175 = zp::Space::new();
        {
          let mut wz176 = s175.write_zipper();
          let g178 = { let mut z = s177.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g178 {
            wz176.join_map_into(s174.clone());
          }
        }
        let s179 = zp::sub(&s158, &s175);
        wz134.join_map_into(s179);
      }
    }
    let res180 = s133;
    rt.leave();
    res180
}

fn r4(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s183 = zp::raf(b0, &L0);
    let s204 = zp::res(b0, &L0);
    let mut s181 = zp::Space::new();
    {
      let mut wz182 = s181.write_zipper();
      {
        let mut rz184 = s183.read_zipper();
        for h185 in (rz184.child_mask()).iter() {
          rt.tick();
          rz184.descend_to_byte(h185);
          let hp193 = [h185];
          for h186 in (rz184.child_mask()).iter() {
            rt.tick();
            rz184.descend_to_byte(h186);
            let hp194 = [h186];
            for h187 in (rz184.child_mask()).iter() {
              rt.tick();
              rz184.descend_to_byte(h187);
              let hp195 = [h187];
              for h188 in (rz184.child_mask()).iter() {
                rt.tick();
                rz184.descend_to_byte(h188);
                let hp196 = [h188];
                for h189 in (rz184.child_mask()).iter() {
                  rt.tick();
                  rz184.descend_to_byte(h189);
                  let hp197 = [h189];
                  for h190 in (rz184.child_mask()).iter() {
                    rt.tick();
                    rz184.descend_to_byte(h190);
                    let hp198 = [h190];
                    for h191 in (rz184.child_mask()).iter() {
                      rt.tick();
                      rz184.descend_to_byte(h191);
                      let hp199 = [h191];
                      for h192 in (rz184.child_mask()).iter() {
                        rt.tick();
                        rz184.descend_to_byte(h192);
                        let hp200 = [h192];
                        let p201 = zp::cat_path(a0, &rz184.path()[0..8]);
                        let s202 = rz184.make_map();
                        let s203 = r4(rt, &p201, a1, &s202, b1, b2, b3);
                        wz182.join_map_into(s203);
                        rz184.ascend_byte();
                      }
                      rz184.ascend_byte();
                    }
                    rz184.ascend_byte();
                  }
                  rz184.ascend_byte();
                }
                rz184.ascend_byte();
              }
              rz184.ascend_byte();
            }
            rz184.ascend_byte();
          }
          rz184.ascend_byte();
        }
      }
      let g205 = { let mut z = s204.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g205 {
        let p210 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let mut s208 = zp::Space::new();
        {
          let mut wz209 = s208.write_zipper();
          {
            let mut rz211 = L1.read_zipper();
            rz211.descend_to(&p210);
            wz209.join_into(&rz211);
          }
          {
            let mut rz212 = L2.read_zipper();
            rz212.descend_to(&p210);
            wz209.join_into(&rz212);
          }
          {
            let mut rz213 = L3.read_zipper();
            rz213.descend_to(&p210);
            wz209.join_into(&rz213);
          }
        }
        let s214 = zp::cat(b2, &s208);
        let s215 = zp::single(&p210);
        let s216 = zp::wrap(&s215, a1);
        let s217 = zp::sub(&s214, &s216);
        let s218 = zp::inter(&s217, b3);
        let s219 = zp::take(&s218, 2, 3);
        let p221 = zp::cat_path(a1, &p210);
        let s222 = zp::single(&p221);
        let mut s206 = zp::Space::new();
        {
          let mut wz207 = s206.write_zipper();
          let g220 = { let mut z = s219.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g220 {
            wz207.join_map_into(s222.clone());
          }
        }
        let s225 = zp::take(&s218, 3, 4);
        let mut s223 = zp::Space::new();
        {
          let mut wz224 = s223.write_zipper();
          let g226 = { let mut z = s225.read_zipper(); !(z.child_mask()).is_empty_mask() };
          if g226 {
            wz224.join_map_into(s222.clone());
          }
        }
        let s227 = zp::sub(&s206, &s223);
        wz182.join_map_into(s227);
      }
    }
    let res228 = s181;
    rt.leave();
    res228
}

fn r5(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s231 = zp::raf(b0, &L0);
    let s252 = zp::res(b0, &L0);
    let mut s229 = zp::Space::new();
    {
      let mut wz230 = s229.write_zipper();
      {
        let mut rz232 = s231.read_zipper();
        for h233 in (rz232.child_mask()).iter() {
          rt.tick();
          rz232.descend_to_byte(h233);
          let hp241 = [h233];
          for h234 in (rz232.child_mask()).iter() {
            rt.tick();
            rz232.descend_to_byte(h234);
            let hp242 = [h234];
            for h235 in (rz232.child_mask()).iter() {
              rt.tick();
              rz232.descend_to_byte(h235);
              let hp243 = [h235];
              for h236 in (rz232.child_mask()).iter() {
                rt.tick();
                rz232.descend_to_byte(h236);
                let hp244 = [h236];
                for h237 in (rz232.child_mask()).iter() {
                  rt.tick();
                  rz232.descend_to_byte(h237);
                  let hp245 = [h237];
                  for h238 in (rz232.child_mask()).iter() {
                    rt.tick();
                    rz232.descend_to_byte(h238);
                    let hp246 = [h238];
                    for h239 in (rz232.child_mask()).iter() {
                      rt.tick();
                      rz232.descend_to_byte(h239);
                      let hp247 = [h239];
                      for h240 in (rz232.child_mask()).iter() {
                        rt.tick();
                        rz232.descend_to_byte(h240);
                        let hp248 = [h240];
                        let p249 = zp::cat_path(a0, &rz232.path()[0..8]);
                        let s250 = rz232.make_map();
                        let s251 = r5(rt, &p249, a1, &s250, b1);
                        wz230.join_map_into(s251);
                        rz232.ascend_byte();
                      }
                      rz232.ascend_byte();
                    }
                    rz232.ascend_byte();
                  }
                  rz232.ascend_byte();
                }
                rz232.ascend_byte();
              }
              rz232.ascend_byte();
            }
            rz232.ascend_byte();
          }
          rz232.ascend_byte();
        }
      }
      let g253 = { let mut z = s252.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g253 {
        let p256 = zp::cat_path(a0, b"\x00\x00\x00\x00\x00\x00\x00\x00");
        let mut s254 = zp::Space::new();
        {
          let mut wz255 = s254.write_zipper();
          {
            let mut rz257 = L1.read_zipper();
            rz257.descend_to(&p256);
            wz255.join_into(&rz257);
          }
          {
            let mut rz258 = L2.read_zipper();
            rz258.descend_to(&p256);
            wz255.join_into(&rz258);
          }
          {
            let mut rz259 = L3.read_zipper();
            rz259.descend_to(&p256);
            wz255.join_into(&rz259);
          }
        }
        let s260 = zp::cat(b1, &s254);
        let s261 = zp::single(&p256);
        let s262 = zp::wrap(&s261, a1);
        let s263 = zp::sub(&s260, &s262);
        wz230.join_map_into(s263);
      }
    }
    let res264 = s229;
    rt.leave();
    res264
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x01\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x01\x00\x01\x00\x01\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    let s2 = r0(rt, b"", &s1, &i.m[0], &s1);
    let s3 = r2(rt, b"", &s1);
    let s4 = r1(rt, b"", &s3, &i.m[0], &s1);
    let mut s5 = s2.clone();
    zp::grow(&mut s5, s4.clone());
    let s6 = zp::wrap(&s5, b"\x00\x01\x00\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x01\x00\x01\x00\x01\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00");
    s6
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "929d7e4540dbc4a28184", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
