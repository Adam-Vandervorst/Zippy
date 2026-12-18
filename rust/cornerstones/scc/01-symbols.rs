// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 509da44c3e0453ad1968
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s21 = zp::take(b2, 0, 1);
    let mut s19 = zp::Space::new();
    {
      let mut wz20 = s19.write_zipper();
      {
        let mut rz22 = s21.read_zipper();
        for h23 in (rz22.child_mask()).iter() {
          rt.tick();
          let hp24 = [h23];
          wz20.descend_to(&hp24);
          let s26 = zp::single(&hp24);
          let s25 = {
            let mut cur27 = s26.clone();
            let mut delta28 = cur27.clone();
            loop {
              rt.tick();
              let step29 = {
                let s30 = zp::inter(&delta28, b2);
                let s31 = zp::res(b0, &s30);
                let s32 = zp::tails_union(&s31);
                let s33 = zp::inter(&s32, b2);
                let mut s34 = s30.clone();
                zp::grow(&mut s34, s33.clone());
                s34
              };
              delta28 = zp::sub(&step29, &cur27);
              if delta28.is_empty() {
                break;
              }
              zp::grow(&mut cur27, delta28.clone());
            }
            cur27
          };
          let s35 = {
            let mut cur36 = s26.clone();
            let mut delta37 = cur36.clone();
            loop {
              rt.tick();
              let step38 = {
                let s39 = zp::inter(&delta37, b2);
                let s40 = zp::res(b1, &s39);
                let s41 = zp::tails_union(&s40);
                let s42 = zp::inter(&s41, b2);
                let mut s43 = s39.clone();
                zp::grow(&mut s43, s42.clone());
                s43
              };
              delta37 = zp::sub(&step38, &cur36);
              if delta37.is_empty() {
                break;
              }
              zp::grow(&mut cur36, delta37.clone());
            }
            cur36
          };
          let s44 = zp::inter(&s25, &s35);
          let s45 = zp::sub(&s44, &s26);
          wz20.join_map_into(s45);
          wz20.ascend(1);
          let s46 = zp::sub(&s25, &s35);
          let s47 = r0(rt, b0, b1, &s46);
          wz20.join_map_into(s47);
          let s48 = zp::sub(&s35, &s25);
          let s49 = r0(rt, b0, b1, &s48);
          wz20.join_map_into(s49);
          let s50 = zp::sub(b2, &s25);
          let s51 = zp::sub(&s50, &s35);
          let s52 = r0(rt, b0, b1, &s51);
          wz20.join_map_into(s52);
        }
      }
    }
    let res53 = s19;
    rt.leave();
    res53
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x04");
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = s1.read_zipper();
        for h5 in (rz4.child_mask()).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          let hp8 = [h5];
          for h6 in (rz4.child_mask()).iter() {
            rt.tick();
            let hp7 = [h6];
            let p9 = [h6, h5];
            wz3.descend_to(&p9);
            wz3.set_val(());
            wz3.ascend(2);
          }
          rz4.ascend_byte();
        }
      }
    }
    let mut s10 = zp::Space::new();
    {
      let mut wz11 = s10.write_zipper();
      {
        let mut rz12 = s1.read_zipper();
        for h13 in (rz12.child_mask()).iter() {
          rt.tick();
          let hp14 = [h13];
          wz11.descend_to(&hp14);
          wz11.set_val(());
          wz11.ascend(1);
        }
      }
      {
        let mut rz15 = s2.read_zipper();
        for h16 in (rz15.child_mask()).iter() {
          rt.tick();
          let hp17 = [h16];
          wz11.descend_to(&hp17);
          wz11.set_val(());
          wz11.ascend(1);
        }
      }
    }
    let s18 = r0(rt, &s1, &s2, &s10);
    s18
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "509da44c3e0453ad1968", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
