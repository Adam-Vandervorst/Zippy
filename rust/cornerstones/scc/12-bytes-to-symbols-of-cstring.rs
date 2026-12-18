// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key c1d3592ad3d2a07cfdd2
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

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
        let p14 = zp::cat_path(&b0.path()[n0..d13], b"\x00");
        let s15 = r5(rt, d13 + 1, &p14, &mut *b0);
        wz11.join_map_into(s15);
        b0.ascend_byte();
      }
      for h16 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h16);
        let s17 = r1(rt, n0, &mut *b0);
        wz11.join_map_into(s17);
        b0.ascend_byte();
      }
    }
    let res18 = s10;
    rt.leave();
    res18
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d22 = b0.path().len();
    rt.enter();
    let mut s19 = zp::Space::new();
    {
      let mut wz20 = s19.write_zipper();
      for h21 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h21);
        let s23 = r2(rt, n0, &mut *b0);
        wz20.join_map_into(s23);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p24 = zp::cat_path(&b0.path()[n0..d22], b"\x00");
        wz20.descend_to(&p24);
        wz20.set_val(());
        wz20.ascend((&p24).len());
      }
    }
    let res25 = s19;
    rt.leave();
    res25
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d29 = b0.path().len();
    rt.enter();
    let mut s26 = zp::Space::new();
    {
      let mut wz27 = s26.write_zipper();
      for h28 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h28);
        let s30 = r3(rt, n0, &mut *b0);
        wz27.join_map_into(s30);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p31 = zp::cat_path(&b0.path()[n0..d29], b"\x00");
        wz27.descend_to(&p31);
        wz27.set_val(());
        wz27.ascend((&p31).len());
      }
    }
    let res32 = s26;
    rt.leave();
    res32
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d36 = b0.path().len();
    rt.enter();
    let mut s33 = zp::Space::new();
    {
      let mut wz34 = s33.write_zipper();
      for h35 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h35);
        let p37 = zp::cat_path(&b0.path()[n0..d36], b"\x00");
        let s38 = b0.make_map();
        let s39 = r6(rt, &p37, &s38, b1, b2, b3);
        wz34.join_map_into(s39);
        b0.ascend_byte();
      }
      for h40 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h40);
        let s41 = r4(rt, n0, &mut *b0, b1, b2, b3);
        wz34.join_map_into(s41);
        b0.ascend_byte();
      }
    }
    let res42 = s33;
    rt.leave();
    res42
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d46 = b0.path().len();
    rt.enter();
    let mut s43 = zp::Space::new();
    {
      let mut wz44 = s43.write_zipper();
      for h45 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h45);
        let s47 = r5(rt, n0, a1, &mut *b0);
        wz44.join_map_into(s47);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p48 = zp::cat_path(&b0.path()[n0..d46], b"\x00");
        let p49 = zp::cat_path(&p48, a1);
        wz44.descend_to(&p49);
        wz44.set_val(());
        wz44.ascend((&p49).len());
      }
    }
    let res50 = s43;
    rt.leave();
    res50
}

fn r6(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s54 = zp::single(a0);
    let s53 = {
      let mut cur55 = s54.clone();
      let mut delta56 = cur55.clone();
      loop {
        rt.tick();
        let step57 = {
          let s58 = zp::inter(&delta56, b3);
          let s59 = zp::res(b2, &s58);
          let s60 = r7(rt, &mut s59.read_zipper());
          let s61 = zp::inter(&s60, b3);
          let mut s62 = s58.clone();
          zp::grow(&mut s62, s61.clone());
          s62
        };
        delta56 = zp::sub(&step57, &cur55);
        if delta56.is_empty() {
          break;
        }
        zp::grow(&mut cur55, delta56.clone());
      }
      cur55
    };
    let s63 = {
      let mut cur64 = s54.clone();
      let mut delta65 = cur64.clone();
      loop {
        rt.tick();
        let step66 = {
          let s67 = zp::inter(&delta65, b3);
          let s68 = zp::res(b1, &s67);
          let s69 = r7(rt, &mut s68.read_zipper());
          let s70 = zp::inter(&s69, b3);
          let mut s71 = s67.clone();
          zp::grow(&mut s71, s70.clone());
          s71
        };
        delta65 = zp::sub(&step66, &cur64);
        if delta65.is_empty() {
          break;
        }
        zp::grow(&mut cur64, delta65.clone());
      }
      cur64
    };
    let s72 = zp::inter(&s53, &s63);
    let s73 = zp::sub(&s72, &s54);
    let s74 = zp::sub(&s53, &s63);
    let s75 = r0(rt, b2, b1, &s74);
    let s76 = zp::sub(&s63, &s53);
    let s77 = r0(rt, b2, b1, &s76);
    let s78 = zp::sub(b3, &s53);
    let s79 = zp::sub(&s78, &s63);
    let s80 = r0(rt, b2, b1, &s79);
    let mut s51 = zp::Space::new();
    {
      let mut wz52 = s51.write_zipper();
      wz52.descend_to(a0);
      wz52.join_map_into(s73);
      wz52.ascend((a0).len());
      wz52.join_map_into(s75);
      wz52.join_map_into(s77);
      wz52.join_map_into(s80);
    }
    let res81 = s51;
    rt.leave();
    res81
}

fn r7(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s82 = zp::Space::new();
    {
      let mut wz83 = s82.write_zipper();
      for h84 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h84);
        wz83.join_into(&*b0);
        b0.ascend_byte();
      }
      for h85 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h85);
        let s86 = r7(rt, &mut *b0);
        wz83.join_map_into(s86);
        b0.ascend_byte();
      }
    }
    let res87 = s82;
    rt.leave();
    res87
}

pub fn init() {}
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x05\x04\x06\x05\x00");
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
  zp::Program { key: "c1d3592ad3d2a07cfdd2", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
