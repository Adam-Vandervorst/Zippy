// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target interned4 (bytes dialect), compiled from the optimized graph in 06-interned4.graph; program key 10bb9a8e9a5da44e2550
// constants and literals are in the code; inputs, bound by position from 06-interned4.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 06-interned4.rs -o 06-interned4
// run:   ./06-interned4 06-interned4.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s48 = zp::take(b2, 0, 1);
    let mut s46 = zp::Space::new();
    {
      let mut wz47 = s46.write_zipper();
      {
        let mut rz49 = s48.read_zipper();
        for h50 in (rz49.child_mask()).iter() {
          rt.tick();
          rz49.descend_to_byte(h50);
          let hp54 = [h50];
          for h51 in (rz49.child_mask()).iter() {
            rt.tick();
            rz49.descend_to_byte(h51);
            let hp55 = [h51];
            for h52 in (rz49.child_mask()).iter() {
              rt.tick();
              rz49.descend_to_byte(h52);
              let hp56 = [h52];
              for h53 in (rz49.child_mask()).iter() {
                rt.tick();
                let hp57 = [h53];
                let p58 = [h50, h51, h52, h53];
                wz47.descend_to(&p58);
                let s60 = zp::single(&p58);
                let s59 = {
                  let mut cur61 = s60.clone();
                  let mut delta62 = cur61.clone();
                  loop {
                    rt.tick();
                    let step63 = {
                      let s64 = zp::inter(&delta62, b2);
                      let s65 = zp::res(b0, &s64);
                      let s66 = zp::tails_union(&s65);
                      let s67 = zp::tails_union(&s66);
                      let s68 = zp::tails_union(&s67);
                      let s69 = zp::tails_union(&s68);
                      let s70 = zp::inter(&s69, b2);
                      let mut s71 = s64.clone();
                      zp::grow(&mut s71, s70.clone());
                      s71
                    };
                    delta62 = zp::sub(&step63, &cur61);
                    if delta62.is_empty() {
                      break;
                    }
                    zp::grow(&mut cur61, delta62.clone());
                  }
                  cur61
                };
                let s72 = {
                  let mut cur73 = s60.clone();
                  let mut delta74 = cur73.clone();
                  loop {
                    rt.tick();
                    let step75 = {
                      let s76 = zp::inter(&delta74, b2);
                      let s77 = zp::res(b1, &s76);
                      let s78 = zp::tails_union(&s77);
                      let s79 = zp::tails_union(&s78);
                      let s80 = zp::tails_union(&s79);
                      let s81 = zp::tails_union(&s80);
                      let s82 = zp::inter(&s81, b2);
                      let mut s83 = s76.clone();
                      zp::grow(&mut s83, s82.clone());
                      s83
                    };
                    delta74 = zp::sub(&step75, &cur73);
                    if delta74.is_empty() {
                      break;
                    }
                    zp::grow(&mut cur73, delta74.clone());
                  }
                  cur73
                };
                let s84 = zp::inter(&s59, &s72);
                let s85 = zp::sub(&s84, &s60);
                wz47.join_map_into(s85);
                wz47.ascend(4);
                let s86 = zp::sub(&s59, &s72);
                let s87 = r0(rt, b0, b1, &s86);
                wz47.join_map_into(s87);
                let s88 = zp::sub(&s72, &s59);
                let s89 = r0(rt, b0, b1, &s88);
                wz47.join_map_into(s89);
                let s90 = zp::sub(b2, &s59);
                let s91 = zp::sub(&s90, &s72);
                let s92 = r0(rt, b0, b1, &s91);
                wz47.join_map_into(s92);
              }
              rz49.ascend_byte();
            }
            rz49.ascend_byte();
          }
          rz49.ascend_byte();
        }
      }
    }
    let res93 = s46;
    rt.leave();
    res93
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x00\x00\x04");
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = s1.read_zipper();
        for h5 in (rz4.child_mask()).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          let hp18 = [h5];
          for h6 in (rz4.child_mask()).iter() {
            rt.tick();
            rz4.descend_to_byte(h6);
            let hp19 = [h6];
            for h7 in (rz4.child_mask()).iter() {
              rt.tick();
              rz4.descend_to_byte(h7);
              let hp20 = [h7];
              for h8 in (rz4.child_mask()).iter() {
                rt.tick();
                rz4.descend_to_byte(h8);
                let hp21 = [h8];
                for h9 in (rz4.child_mask()).iter() {
                  rt.tick();
                  rz4.descend_to_byte(h9);
                  let hp13 = [h9];
                  for h10 in (rz4.child_mask()).iter() {
                    rt.tick();
                    rz4.descend_to_byte(h10);
                    let hp14 = [h10];
                    for h11 in (rz4.child_mask()).iter() {
                      rt.tick();
                      rz4.descend_to_byte(h11);
                      let hp15 = [h11];
                      for h12 in (rz4.child_mask()).iter() {
                        rt.tick();
                        let hp16 = [h12];
                        let p17 = [h9, h10, h11, h12];
                        let p22 = [h9, h10, h11, h12, h5, h6, h7, h8];
                        wz3.descend_to(&p22);
                        wz3.set_val(());
                        wz3.ascend(8);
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
    let mut s23 = zp::Space::new();
    {
      let mut wz24 = s23.write_zipper();
      {
        let mut rz25 = s1.read_zipper();
        for h26 in (rz25.child_mask()).iter() {
          rt.tick();
          rz25.descend_to_byte(h26);
          let hp30 = [h26];
          for h27 in (rz25.child_mask()).iter() {
            rt.tick();
            rz25.descend_to_byte(h27);
            let hp31 = [h27];
            for h28 in (rz25.child_mask()).iter() {
              rt.tick();
              rz25.descend_to_byte(h28);
              let hp32 = [h28];
              for h29 in (rz25.child_mask()).iter() {
                rt.tick();
                let hp33 = [h29];
                let p34 = [h26, h27, h28, h29];
                wz24.descend_to(&p34);
                wz24.set_val(());
                wz24.ascend(4);
              }
              rz25.ascend_byte();
            }
            rz25.ascend_byte();
          }
          rz25.ascend_byte();
        }
      }
      {
        let mut rz35 = s2.read_zipper();
        for h36 in (rz35.child_mask()).iter() {
          rt.tick();
          rz35.descend_to_byte(h36);
          let hp40 = [h36];
          for h37 in (rz35.child_mask()).iter() {
            rt.tick();
            rz35.descend_to_byte(h37);
            let hp41 = [h37];
            for h38 in (rz35.child_mask()).iter() {
              rt.tick();
              rz35.descend_to_byte(h38);
              let hp42 = [h38];
              for h39 in (rz35.child_mask()).iter() {
                rt.tick();
                let hp43 = [h39];
                let p44 = [h36, h37, h38, h39];
                wz24.descend_to(&p44);
                wz24.set_val(());
                wz24.ascend(4);
              }
              rz35.ascend_byte();
            }
            rz35.ascend_byte();
          }
          rz35.ascend_byte();
        }
      }
    }
    let s45 = r0(rt, &s1, &s2, &s23);
    s45
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "10bb9a8e9a5da44e2550", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
