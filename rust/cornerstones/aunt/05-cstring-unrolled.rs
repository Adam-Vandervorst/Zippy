// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key cfc306f2bff375e16c8d
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
fn r0(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s83 = zp::Space::new();
    {
      let mut wz84 = s83.write_zipper();
      for h85 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h85);
        wz84.join_into(&*b0);
        b0.ascend_byte();
      }
      for h86 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h86);
        for h87 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h87);
          wz84.join_into(&*b0);
          b0.ascend_byte();
        }
        for h88 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h88);
          for h89 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h89);
            wz84.join_into(&*b0);
            b0.ascend_byte();
          }
          for h90 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h90);
            for h91 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h91);
              wz84.join_into(&*b0);
              b0.ascend_byte();
            }
            for h92 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h92);
              for h93 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h93);
                wz84.join_into(&*b0);
                b0.ascend_byte();
              }
              for h94 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                b0.descend_to_byte(h94);
                for h95 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h95);
                  wz84.join_into(&*b0);
                  b0.ascend_byte();
                }
                for h96 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h96);
                  for h97 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h97);
                    wz84.join_into(&*b0);
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res98 = s83;
    rt.leave();
    res98
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s17 = zp::unwrap(&i.m[1], b"\x70\x61\x72\x65\x6e\x74\x00");
    let s18 = zp::unwrap(&i.m[1], b"\x63\x68\x69\x6c\x64\x00");
    let mut z19 = i.m[1].read_zipper();
    z19.descend_to(b"\x66\x65\x6d\x61\x6c\x65\x00");
    let s27 = z19.make_map();
    z19.ascend(7);
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let hp10 = [h4];
          for h5 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let hp11 = [h5];
            for h6 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let hp12 = [h6];
              for h7 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz3.descend_to_byte(h7);
                let hp13 = [h7];
                for h8 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h8);
                  let hp14 = [h8];
                  for h9 in (rz3.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                    rt.tick();
                    rz3.descend_to_byte(h9);
                    let hp15 = [h9];
                    if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                      let p16 = [h4, h5, h6, h7, h8, h9, 0x00];
                      wz2.descend_to(&p16);
                      let p20 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, h5, h6, h7, h8, h9, 0x00];
                      z19.descend_to(&p20);
                      let s21 = z19.make_map();
                      z19.ascend(13);
                      let s22 = zp::res(&s18, &s21);
                      let s23 = r0(rt, &mut s22.read_zipper());
                      let s24 = zp::res(&s17, &s23);
                      let s25 = r0(rt, &mut s24.read_zipper());
                      let s26 = zp::sub(&s25, &s21);
                      let s28 = zp::inter(&s26, &s27);
                      wz2.join_map_into(s28);
                      wz2.ascend(7);
                    }
                    rz3.ascend_byte();
                  }
                  if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                    let p29 = [h4, h5, h6, h7, h8, 0x00];
                    wz2.descend_to(&p29);
                    let p30 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, h5, h6, h7, h8, 0x00];
                    z19.descend_to(&p30);
                    let s31 = z19.make_map();
                    z19.ascend(12);
                    let s32 = zp::res(&s18, &s31);
                    let s33 = r0(rt, &mut s32.read_zipper());
                    let s34 = zp::res(&s17, &s33);
                    let s35 = r0(rt, &mut s34.read_zipper());
                    let s36 = zp::sub(&s35, &s31);
                    let s37 = zp::inter(&s36, &s27);
                    wz2.join_map_into(s37);
                    wz2.ascend(6);
                  }
                  rz3.ascend_byte();
                }
                if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p38 = [h4, h5, h6, h7, 0x00];
                  wz2.descend_to(&p38);
                  let p39 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, h5, h6, h7, 0x00];
                  z19.descend_to(&p39);
                  let s40 = z19.make_map();
                  z19.ascend(11);
                  let s41 = zp::res(&s18, &s40);
                  let s42 = r0(rt, &mut s41.read_zipper());
                  let s43 = zp::res(&s17, &s42);
                  let s44 = r0(rt, &mut s43.read_zipper());
                  let s45 = zp::sub(&s44, &s40);
                  let s46 = zp::inter(&s45, &s27);
                  wz2.join_map_into(s46);
                  wz2.ascend(5);
                }
                rz3.ascend_byte();
              }
              if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p47 = [h4, h5, h6, 0x00];
                wz2.descend_to(&p47);
                let p48 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, h5, h6, 0x00];
                z19.descend_to(&p48);
                let s49 = z19.make_map();
                z19.ascend(10);
                let s50 = zp::res(&s18, &s49);
                let s51 = r0(rt, &mut s50.read_zipper());
                let s52 = zp::res(&s17, &s51);
                let s53 = r0(rt, &mut s52.read_zipper());
                let s54 = zp::sub(&s53, &s49);
                let s55 = zp::inter(&s54, &s27);
                wz2.join_map_into(s55);
                wz2.ascend(4);
              }
              rz3.ascend_byte();
            }
            if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p56 = [h4, h5, 0x00];
              wz2.descend_to(&p56);
              let p57 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, h5, 0x00];
              z19.descend_to(&p57);
              let s58 = z19.make_map();
              z19.ascend(9);
              let s59 = zp::res(&s18, &s58);
              let s60 = r0(rt, &mut s59.read_zipper());
              let s61 = zp::res(&s17, &s60);
              let s62 = r0(rt, &mut s61.read_zipper());
              let s63 = zp::sub(&s62, &s58);
              let s64 = zp::inter(&s63, &s27);
              wz2.join_map_into(s64);
              wz2.ascend(3);
            }
            rz3.ascend_byte();
          }
          if !(rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p65 = [h4, 0x00];
            wz2.descend_to(&p65);
            let p66 = [0x63, 0x68, 0x69, 0x6c, 0x64, 0x00, h4, 0x00];
            z19.descend_to(&p66);
            let s67 = z19.make_map();
            z19.ascend(8);
            let s68 = zp::res(&s18, &s67);
            let s69 = r0(rt, &mut s68.read_zipper());
            let s70 = zp::res(&s17, &s69);
            let s71 = r0(rt, &mut s70.read_zipper());
            let s72 = zp::sub(&s71, &s67);
            let s73 = zp::inter(&s72, &s27);
            wz2.join_map_into(s73);
            wz2.ascend(2);
          }
          rz3.ascend_byte();
        }
      }
      let g74 = { let mut z = i.m[0].read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
      if g74 {
        wz2.descend_to(b"\x00");
        z19.descend_to(b"\x63\x68\x69\x6c\x64\x00\x00");
        let s75 = z19.make_map();
        z19.ascend(7);
        let s76 = zp::res(&s18, &s75);
        let s77 = r0(rt, &mut s76.read_zipper());
        let s78 = zp::res(&s17, &s77);
        let s79 = r0(rt, &mut s78.read_zipper());
        let s80 = zp::sub(&s79, &s75);
        let s81 = zp::inter(&s80, &s27);
        wz2.join_map_into(s81);
        wz2.ascend(1);
      }
    }
    let s82 = zp::wrap(&s1, b"\x41\x75\x6e\x74\x00");
    s82
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "cfc306f2bff375e16c8d", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
