// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key 96abe8584c915e18c23f
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-lenprefix.rs -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let s55 = zp::unwrap(b1, b"\x06\x70\x61\x72\x65\x6e\x74");
    let s58 = zp::unwrap(b1, b"\x05\x63\x68\x69\x6c\x64");
    let p59 = zp::cat_path(b"\x05\x63\x68\x69\x6c\x64", a0);
    let s60 = zp::unwrap(b1, &p59);
    let s61 = zp::res(&s58, &s60);
    let s78 = zp::unwrap(&s61, b"\x06");
    let s79 = zp::tails_union(&s78);
    let mut s75 = zp::Space::new();
    {
      let mut wz76 = s75.write_zipper();
      {
        let mut rz77 = s61.read_zipper();
        rz77.descend_to(b"\x05");
        wz76.join_into(&rz77);
      }
      wz76.join_map_into(s79);
    }
    let s80 = zp::tails_union(&s75);
    let mut s72 = zp::Space::new();
    {
      let mut wz73 = s72.write_zipper();
      {
        let mut rz74 = s61.read_zipper();
        rz74.descend_to(b"\x04");
        wz73.join_into(&rz74);
      }
      wz73.join_map_into(s80);
    }
    let s81 = zp::tails_union(&s72);
    let mut s69 = zp::Space::new();
    {
      let mut wz70 = s69.write_zipper();
      {
        let mut rz71 = s61.read_zipper();
        rz71.descend_to(b"\x03");
        wz70.join_into(&rz71);
      }
      wz70.join_map_into(s81);
    }
    let s82 = zp::tails_union(&s69);
    let mut s66 = zp::Space::new();
    {
      let mut wz67 = s66.write_zipper();
      {
        let mut rz68 = s61.read_zipper();
        rz68.descend_to(b"\x02");
        wz67.join_into(&rz68);
      }
      wz67.join_map_into(s82);
    }
    let s83 = zp::tails_union(&s66);
    let mut s63 = zp::Space::new();
    {
      let mut wz64 = s63.write_zipper();
      {
        let mut rz65 = s61.read_zipper();
        rz65.descend_to(b"\x01");
        wz64.join_into(&rz65);
      }
      wz64.join_map_into(s83);
    }
    let s84 = zp::tails_union(&s63);
    let mut s56 = zp::Space::new();
    {
      let mut wz57 = s56.write_zipper();
      {
        let mut rz62 = s61.read_zipper();
        rz62.descend_to(b"\x00");
        wz57.join_into(&rz62);
      }
      wz57.join_map_into(s84);
    }
    let s85 = zp::res(&s55, &s56);
    let s102 = zp::unwrap(&s85, b"\x06");
    let s103 = zp::tails_union(&s102);
    let mut s99 = zp::Space::new();
    {
      let mut wz100 = s99.write_zipper();
      {
        let mut rz101 = s85.read_zipper();
        rz101.descend_to(b"\x05");
        wz100.join_into(&rz101);
      }
      wz100.join_map_into(s103);
    }
    let s104 = zp::tails_union(&s99);
    let mut s96 = zp::Space::new();
    {
      let mut wz97 = s96.write_zipper();
      {
        let mut rz98 = s85.read_zipper();
        rz98.descend_to(b"\x04");
        wz97.join_into(&rz98);
      }
      wz97.join_map_into(s104);
    }
    let s105 = zp::tails_union(&s96);
    let mut s93 = zp::Space::new();
    {
      let mut wz94 = s93.write_zipper();
      {
        let mut rz95 = s85.read_zipper();
        rz95.descend_to(b"\x03");
        wz94.join_into(&rz95);
      }
      wz94.join_map_into(s105);
    }
    let s106 = zp::tails_union(&s93);
    let mut s90 = zp::Space::new();
    {
      let mut wz91 = s90.write_zipper();
      {
        let mut rz92 = s85.read_zipper();
        rz92.descend_to(b"\x02");
        wz91.join_into(&rz92);
      }
      wz91.join_map_into(s106);
    }
    let s107 = zp::tails_union(&s90);
    let mut s87 = zp::Space::new();
    {
      let mut wz88 = s87.write_zipper();
      {
        let mut rz89 = s85.read_zipper();
        rz89.descend_to(b"\x01");
        wz88.join_into(&rz89);
      }
      wz88.join_map_into(s107);
    }
    let s108 = zp::tails_union(&s87);
    let mut s53 = zp::Space::new();
    {
      let mut wz54 = s53.write_zipper();
      {
        let mut rz86 = s85.read_zipper();
        rz86.descend_to(b"\x00");
        wz54.join_into(&rz86);
      }
      wz54.join_map_into(s108);
    }
    let s109 = zp::sub(&s53, &s60);
    let s110 = zp::unwrap(b1, b"\x06\x66\x65\x6d\x61\x6c\x65");
    let s111 = zp::inter(&s109, &s110);
    let s112 = zp::wrap(&s111, a0);
    let res113 = s112;
    rt.leave();
    res113
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let s5 = rz3.make_map();
          let s6 = r0(rt, b"\x00", &s5, &i.m[1]);
          wz2.join_map_into(s6);
          rz3.ascend_byte();
        }
      }
      {
        let mut rz7 = i.m[0].read_zipper();
        for h8 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz7.descend_to_byte(h8);
          for h9 in (rz7.child_mask()).iter() {
            rt.tick();
            rz7.descend_to_byte(h9);
            let s10 = rz7.make_map();
            let s11 = r0(rt, &rz7.path()[0..2], &s10, &i.m[1]);
            wz2.join_map_into(s11);
            rz7.ascend_byte();
          }
          rz7.ascend_byte();
        }
      }
      {
        let mut rz12 = i.m[0].read_zipper();
        for h13 in (rz12.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz12.descend_to_byte(h13);
          for h14 in (rz12.child_mask()).iter() {
            rt.tick();
            rz12.descend_to_byte(h14);
            for h15 in (rz12.child_mask()).iter() {
              rt.tick();
              rz12.descend_to_byte(h15);
              let s16 = rz12.make_map();
              let s17 = r0(rt, &rz12.path()[0..3], &s16, &i.m[1]);
              wz2.join_map_into(s17);
              rz12.ascend_byte();
            }
            rz12.ascend_byte();
          }
          rz12.ascend_byte();
        }
      }
      {
        let mut rz18 = i.m[0].read_zipper();
        for h19 in (rz18.child_mask() & zp::ByteMask([0x8, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz18.descend_to_byte(h19);
          for h20 in (rz18.child_mask()).iter() {
            rt.tick();
            rz18.descend_to_byte(h20);
            for h21 in (rz18.child_mask()).iter() {
              rt.tick();
              rz18.descend_to_byte(h21);
              for h22 in (rz18.child_mask()).iter() {
                rt.tick();
                rz18.descend_to_byte(h22);
                let s23 = rz18.make_map();
                let s24 = r0(rt, &rz18.path()[0..4], &s23, &i.m[1]);
                wz2.join_map_into(s24);
                rz18.ascend_byte();
              }
              rz18.ascend_byte();
            }
            rz18.ascend_byte();
          }
          rz18.ascend_byte();
        }
      }
      {
        let mut rz25 = i.m[0].read_zipper();
        for h26 in (rz25.child_mask() & zp::ByteMask([0x10, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz25.descend_to_byte(h26);
          for h27 in (rz25.child_mask()).iter() {
            rt.tick();
            rz25.descend_to_byte(h27);
            for h28 in (rz25.child_mask()).iter() {
              rt.tick();
              rz25.descend_to_byte(h28);
              for h29 in (rz25.child_mask()).iter() {
                rt.tick();
                rz25.descend_to_byte(h29);
                for h30 in (rz25.child_mask()).iter() {
                  rt.tick();
                  rz25.descend_to_byte(h30);
                  let s31 = rz25.make_map();
                  let s32 = r0(rt, &rz25.path()[0..5], &s31, &i.m[1]);
                  wz2.join_map_into(s32);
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
      {
        let mut rz33 = i.m[0].read_zipper();
        for h34 in (rz33.child_mask() & zp::ByteMask([0x20, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz33.descend_to_byte(h34);
          for h35 in (rz33.child_mask()).iter() {
            rt.tick();
            rz33.descend_to_byte(h35);
            for h36 in (rz33.child_mask()).iter() {
              rt.tick();
              rz33.descend_to_byte(h36);
              for h37 in (rz33.child_mask()).iter() {
                rt.tick();
                rz33.descend_to_byte(h37);
                for h38 in (rz33.child_mask()).iter() {
                  rt.tick();
                  rz33.descend_to_byte(h38);
                  for h39 in (rz33.child_mask()).iter() {
                    rt.tick();
                    rz33.descend_to_byte(h39);
                    let s40 = rz33.make_map();
                    let s41 = r0(rt, &rz33.path()[0..6], &s40, &i.m[1]);
                    wz2.join_map_into(s41);
                    rz33.ascend_byte();
                  }
                  rz33.ascend_byte();
                }
                rz33.ascend_byte();
              }
              rz33.ascend_byte();
            }
            rz33.ascend_byte();
          }
          rz33.ascend_byte();
        }
      }
      {
        let mut rz42 = i.m[0].read_zipper();
        for h43 in (rz42.child_mask() & zp::ByteMask([0x40, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz42.descend_to_byte(h43);
          for h44 in (rz42.child_mask()).iter() {
            rt.tick();
            rz42.descend_to_byte(h44);
            for h45 in (rz42.child_mask()).iter() {
              rt.tick();
              rz42.descend_to_byte(h45);
              for h46 in (rz42.child_mask()).iter() {
                rt.tick();
                rz42.descend_to_byte(h46);
                for h47 in (rz42.child_mask()).iter() {
                  rt.tick();
                  rz42.descend_to_byte(h47);
                  for h48 in (rz42.child_mask()).iter() {
                    rt.tick();
                    rz42.descend_to_byte(h48);
                    for h49 in (rz42.child_mask()).iter() {
                      rt.tick();
                      rz42.descend_to_byte(h49);
                      let s50 = rz42.make_map();
                      let s51 = r0(rt, &rz42.path()[0..7], &s50, &i.m[1]);
                      wz2.join_map_into(s51);
                      rz42.ascend_byte();
                    }
                    rz42.ascend_byte();
                  }
                  rz42.ascend_byte();
                }
                rz42.ascend_byte();
              }
              rz42.ascend_byte();
            }
            rz42.ascend_byte();
          }
          rz42.ascend_byte();
        }
      }
    }
    let s52 = zp::wrap(&s1, b"\x04\x41\x75\x6e\x74");
    s52
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "96abe8584c915e18c23f", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
