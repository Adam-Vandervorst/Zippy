// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(bits->bytes(fibonacci)) (symbols dialect), compiled from the optimized graph in 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.graph; program key a95b84ef93de2482354e
// constants and literals are in the code; inputs, bound by position from 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.rs -o 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci
// run:   ./10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci 10-bytes-to-symbols-of-bits-to-bytes-of-fibonacci.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s7 = zp::take(b2, 0, 1);
    let s8 = r4(rt, 0, &mut s7.read_zipper(), b1, b0, b2);
    let res9 = s8;
    rt.leave();
    res9
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d13 = b0.path().len();
    rt.enter();
    let mut s10 = zp::Space::new();
    {
      let mut wz11 = s10.write_zipper();
      for h12 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h12);
        let s14 = r1(rt, n0, &mut *b0);
        wz11.join_map_into(s14);
        b0.ascend_byte();
      }
      for h15 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h15);
        let s16 = r5(rt, n0, &mut *b0);
        wz11.join_map_into(s16);
        b0.ascend_byte();
      }
    }
    let res17 = s10;
    rt.leave();
    res17
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d21 = b0.path().len();
    rt.enter();
    let mut s18 = zp::Space::new();
    {
      let mut wz19 = s18.write_zipper();
      for h20 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h20);
        let s22 = r2(rt, n0, &mut *b0);
        wz19.join_map_into(s22);
        b0.ascend_byte();
      }
      for h23 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h23);
        let s24 = r6(rt, n0, &mut *b0);
        wz19.join_map_into(s24);
        b0.ascend_byte();
      }
    }
    let res25 = s18;
    rt.leave();
    res25
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d29 = b0.path().len();
    rt.enter();
    let mut s26 = zp::Space::new();
    {
      let mut wz27 = s26.write_zipper();
      for h28 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h28);
        let s30 = r3(rt, n0, &mut *b0);
        wz27.join_map_into(s30);
        b0.ascend_byte();
      }
      for h31 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h31);
        let s32 = r7(rt, n0, &mut *b0);
        wz27.join_map_into(s32);
        b0.ascend_byte();
      }
    }
    let res33 = s26;
    rt.leave();
    res33
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d37 = b0.path().len();
    rt.enter();
    let mut s34 = zp::Space::new();
    {
      let mut wz35 = s34.write_zipper();
      for h36 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h36);
        let s38 = r4(rt, n0, &mut *b0, b1, b2, b3);
        wz35.join_map_into(s38);
        b0.ascend_byte();
      }
      for h39 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h39);
        let s40 = r8(rt, n0, &mut *b0, b1, b2, b3);
        wz35.join_map_into(s40);
        b0.ascend_byte();
      }
    }
    let res41 = s34;
    rt.leave();
    res41
}

fn r5(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d45 = b0.path().len();
    rt.enter();
    let mut s42 = zp::Space::new();
    {
      let mut wz43 = s42.write_zipper();
      for h44 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h44);
        let s46 = r1(rt, n0, &mut *b0);
        wz43.join_map_into(s46);
        b0.ascend_byte();
      }
      for h47 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h47);
        let p48 = zp::cat_path(&b0.path()[n0..d45], b"\x01");
        let s49 = r9(rt, d45 + 1, &p48, &mut *b0);
        wz43.join_map_into(s49);
        b0.ascend_byte();
      }
    }
    let res50 = s42;
    rt.leave();
    res50
}

fn r6(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d54 = b0.path().len();
    rt.enter();
    let mut s51 = zp::Space::new();
    {
      let mut wz52 = s51.write_zipper();
      for h53 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h53);
        let s55 = r2(rt, n0, &mut *b0);
        wz52.join_map_into(s55);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p56 = zp::cat_path(&b0.path()[n0..d54], b"\x01");
        wz52.descend_to(&p56);
        wz52.set_val(());
        wz52.ascend((&p56).len());
      }
    }
    let res57 = s51;
    rt.leave();
    res57
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d61 = b0.path().len();
    rt.enter();
    let mut s58 = zp::Space::new();
    {
      let mut wz59 = s58.write_zipper();
      for h60 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h60);
        let s62 = r3(rt, n0, &mut *b0);
        wz59.join_map_into(s62);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p63 = zp::cat_path(&b0.path()[n0..d61], b"\x01");
        wz59.descend_to(&p63);
        wz59.set_val(());
        wz59.ascend((&p63).len());
      }
    }
    let res64 = s58;
    rt.leave();
    res64
}

fn r8(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d68 = b0.path().len();
    rt.enter();
    let mut s65 = zp::Space::new();
    {
      let mut wz66 = s65.write_zipper();
      for h67 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h67);
        let s69 = r4(rt, n0, &mut *b0, b1, b2, b3);
        wz66.join_map_into(s69);
        b0.ascend_byte();
      }
      for h70 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h70);
        let p71 = zp::cat_path(&b0.path()[n0..d68], b"\x01");
        let s72 = b0.make_map();
        let s73 = r10(rt, &p71, &s72, b1, b2, b3);
        wz66.join_map_into(s73);
        b0.ascend_byte();
      }
    }
    let res74 = s65;
    rt.leave();
    res74
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d78 = b0.path().len();
    rt.enter();
    let mut s75 = zp::Space::new();
    {
      let mut wz76 = s75.write_zipper();
      for h77 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h77);
        let s79 = r9(rt, n0, a1, &mut *b0);
        wz76.join_map_into(s79);
        b0.ascend_byte();
      }
      for h80 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h80);
        let s81 = r11(rt, n0, a1, &mut *b0);
        wz76.join_map_into(s81);
        b0.ascend_byte();
      }
    }
    let res82 = s75;
    rt.leave();
    res82
}

fn r10(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s86 = zp::single(a0);
    let s85 = {
      let mut cur87 = s86.clone();
      let mut delta88 = cur87.clone();
      loop {
        rt.tick();
        let step89 = {
          let s90 = zp::inter(&delta88, b3);
          let s91 = zp::res(b2, &s90);
          let s92 = r12(rt, &mut s91.read_zipper());
          let s93 = zp::inter(&s92, b3);
          let mut s94 = s90.clone();
          zp::grow(&mut s94, s93.clone());
          s94
        };
        delta88 = zp::sub(&step89, &cur87);
        if delta88.is_empty() {
          break;
        }
        zp::grow(&mut cur87, delta88.clone());
      }
      cur87
    };
    let s95 = {
      let mut cur96 = s86.clone();
      let mut delta97 = cur96.clone();
      loop {
        rt.tick();
        let step98 = {
          let s99 = zp::inter(&delta97, b3);
          let s100 = zp::res(b1, &s99);
          let s101 = r12(rt, &mut s100.read_zipper());
          let s102 = zp::inter(&s101, b3);
          let mut s103 = s99.clone();
          zp::grow(&mut s103, s102.clone());
          s103
        };
        delta97 = zp::sub(&step98, &cur96);
        if delta97.is_empty() {
          break;
        }
        zp::grow(&mut cur96, delta97.clone());
      }
      cur96
    };
    let s104 = zp::inter(&s85, &s95);
    let s105 = zp::sub(&s104, &s86);
    let s106 = zp::sub(&s85, &s95);
    let s107 = r0(rt, b2, b1, &s106);
    let s108 = zp::sub(&s95, &s85);
    let s109 = r0(rt, b2, b1, &s108);
    let s110 = zp::sub(b3, &s85);
    let s111 = zp::sub(&s110, &s95);
    let s112 = r0(rt, b2, b1, &s111);
    let mut s83 = zp::Space::new();
    {
      let mut wz84 = s83.write_zipper();
      wz84.descend_to(a0);
      wz84.join_map_into(s105);
      wz84.ascend((a0).len());
      wz84.join_map_into(s107);
      wz84.join_map_into(s109);
      wz84.join_map_into(s112);
    }
    let res113 = s83;
    rt.leave();
    res113
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d117 = b0.path().len();
    rt.enter();
    let mut s114 = zp::Space::new();
    {
      let mut wz115 = s114.write_zipper();
      for h116 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h116);
        let s118 = r9(rt, n0, a1, &mut *b0);
        wz115.join_map_into(s118);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p119 = zp::cat_path(&b0.path()[n0..d117], b"\x01");
        let p120 = zp::cat_path(&p119, a1);
        wz115.descend_to(&p120);
        wz115.set_val(());
        wz115.ascend((&p120).len());
      }
    }
    let res121 = s114;
    rt.leave();
    res121
}

fn r12(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s122 = zp::Space::new();
    {
      let mut wz123 = s122.write_zipper();
      for h124 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h124);
        let s125 = r12(rt, &mut *b0);
        wz123.join_map_into(s125);
        b0.ascend_byte();
      }
      for h126 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h126);
        let s127 = r13(rt, &mut *b0);
        wz123.join_map_into(s127);
        b0.ascend_byte();
      }
    }
    let res128 = s122;
    rt.leave();
    res128
}

fn r13(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s129 = zp::Space::new();
    {
      let mut wz130 = s129.write_zipper();
      for h131 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h131);
        let s132 = r12(rt, &mut *b0);
        wz130.join_map_into(s132);
        b0.ascend_byte();
      }
      for h133 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h133);
        wz130.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let res134 = s129;
    rt.leave();
    res134
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x00\x01\x01");
    let s2 = r1(rt, 0, &mut s1.read_zipper());
    let s3 = r2(rt, 0, &mut s1.read_zipper());
    let s4 = r3(rt, 0, &mut s2.read_zipper());
    let mut s5 = s3.clone();
    zp::grow(&mut s5, s4.clone());
    let s6 = r0(rt, &s1, &s2, &s5);
    s6
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "a95b84ef93de2482354e", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
