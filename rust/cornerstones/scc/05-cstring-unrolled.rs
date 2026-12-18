// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 738e70884d3d74646bd3
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s53 = zp::take(b2, 0, 1);
    let s54 = r2(rt, b"", &mut s53.read_zipper(), b1, b0, b2);
    let res55 = s54;
    rt.leave();
    res55
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d64 = b0.path().len();
    rt.enter();
    let mut s56 = zp::Space::new();
    {
      let mut wz57 = s56.write_zipper();
      for h58 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h58);
        let hp62 = [h58];
        for h59 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h59);
          let hp63 = [h59];
          for h60 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h60);
            let hp65 = [h60];
            for h61 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h61);
              let hp66 = [h61];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p67 = [h58, h59, h60, h61, 0x00];
                let p68 = zp::cat_path(&p67, a0);
                wz57.descend_to(&p68);
                wz57.set_val(());
                wz57.ascend((&p68).len());
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p69 = [h58, h59, h60, 0x00];
              let p70 = zp::cat_path(&p69, a0);
              wz57.descend_to(&p70);
              wz57.set_val(());
              wz57.ascend((&p70).len());
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p71 = [h58, h59, 0x00];
            let p72 = zp::cat_path(&p71, a0);
            wz57.descend_to(&p72);
            wz57.set_val(());
            wz57.ascend((&p72).len());
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p73 = [h58, 0x00];
          let p74 = zp::cat_path(&p73, a0);
          wz57.descend_to(&p74);
          wz57.set_val(());
          wz57.ascend((&p74).len());
        }
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p75 = zp::cat_path(b"\x00", a0);
        wz57.descend_to(&p75);
        wz57.set_val(());
        wz57.ascend((&p75).len());
      }
    }
    let res76 = s56;
    rt.leave();
    res76
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s77 = zp::Space::new();
    {
      let mut wz78 = s77.write_zipper();
      for h79 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h79);
        let p80 = zp::cat_path(a0, b"\x00");
        let s81 = b0.make_map();
        let s82 = r3(rt, &p80, &s81, b1, b2, b3);
        wz78.join_map_into(s82);
        b0.ascend_byte();
      }
      for h83 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h83);
        let hp84 = [h83];
        let p85 = zp::cat_path(a0, &hp84);
        let s86 = r4(rt, &p85, &mut *b0, b1, b2, b3);
        wz78.join_map_into(s86);
        b0.ascend_byte();
      }
    }
    let res87 = s77;
    rt.leave();
    res87
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s90 = zp::single(a0);
    let s91 = r5(rt, b2, b3, &s90);
    let s92 = r5(rt, b1, b3, &s90);
    let s93 = zp::inter(&s91, &s92);
    let s94 = zp::sub(&s93, &s90);
    let s95 = zp::sub(&s91, &s92);
    let s96 = r0(rt, b2, b1, &s95);
    let s97 = zp::sub(&s92, &s91);
    let s98 = r0(rt, b2, b1, &s97);
    let s99 = zp::sub(b3, &s91);
    let s100 = zp::sub(&s99, &s92);
    let s101 = r0(rt, b2, b1, &s100);
    let mut s88 = zp::Space::new();
    {
      let mut wz89 = s88.write_zipper();
      wz89.descend_to(a0);
      wz89.join_map_into(s94);
      wz89.ascend((a0).len());
      wz89.join_map_into(s96);
      wz89.join_map_into(s98);
      wz89.join_map_into(s101);
    }
    let res102 = s88;
    rt.leave();
    res102
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s103 = zp::Space::new();
    {
      let mut wz104 = s103.write_zipper();
      for h105 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h105);
        let p106 = zp::cat_path(a0, b"\x00");
        let s107 = b0.make_map();
        let s108 = r3(rt, &p106, &s107, b1, b2, b3);
        wz104.join_map_into(s108);
        b0.ascend_byte();
      }
      for h109 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h109);
        let hp110 = [h109];
        let p111 = zp::cat_path(a0, &hp110);
        let s112 = r6(rt, &p111, &mut *b0, b1, b2, b3);
        wz104.join_map_into(s112);
        b0.ascend_byte();
      }
    }
    let res113 = s103;
    rt.leave();
    res113
}

fn r5(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s114 = {
      let mut cur115 = b2.clone();
      let mut delta116 = cur115.clone();
      loop {
        rt.tick();
        let step117 = {
          let s118 = zp::inter(&delta116, b1);
          let s121 = zp::res(b0, &s118);
          let mut s119 = zp::Space::new();
          {
            let mut wz120 = s119.write_zipper();
            {
              let mut rz122 = s121.read_zipper();
              for h123 in (rz122.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz122.descend_to_byte(h123);
                wz120.join_into(&rz122);
                rz122.ascend_byte();
              }
            }
          }
          let s124 = zp::inter(&s119, b1);
          let mut s125 = zp::Space::new();
          {
            let mut wz126 = s125.write_zipper();
            {
              let mut rz127 = s121.read_zipper();
              for h128 in (rz127.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz127.descend_to_byte(h128);
                for h129 in (rz127.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz127.descend_to_byte(h129);
                  wz126.join_into(&rz127);
                  rz127.ascend_byte();
                }
                for h130 in (rz127.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                  rt.tick();
                  rz127.descend_to_byte(h130);
                  for h131 in (rz127.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz127.descend_to_byte(h131);
                    wz126.join_into(&rz127);
                    rz127.ascend_byte();
                  }
                  for h132 in (rz127.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                    rt.tick();
                    rz127.descend_to_byte(h132);
                    for h133 in (rz127.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz127.descend_to_byte(h133);
                      wz126.join_into(&rz127);
                      rz127.ascend_byte();
                    }
                    for h134 in (rz127.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                      rt.tick();
                      rz127.descend_to_byte(h134);
                      for h135 in (rz127.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz127.descend_to_byte(h135);
                        wz126.join_into(&rz127);
                        rz127.ascend_byte();
                      }
                      rz127.ascend_byte();
                    }
                    rz127.ascend_byte();
                  }
                  rz127.ascend_byte();
                }
                rz127.ascend_byte();
              }
            }
          }
          let s136 = zp::inter(&s125, b1);
          let mut s137 = s118.clone();
          zp::grow(&mut s137, s124.clone());
          zp::grow(&mut s137, s136.clone());
          s137
        };
        delta116 = zp::sub(&step117, &cur115);
        if delta116.is_empty() {
          break;
        }
        zp::grow(&mut cur115, delta116.clone());
      }
      cur115
    };
    let res138 = s114;
    rt.leave();
    res138
}

fn r6(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s139 = zp::Space::new();
    {
      let mut wz140 = s139.write_zipper();
      for h141 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h141);
        let p142 = zp::cat_path(a0, b"\x00");
        let s143 = b0.make_map();
        let s144 = r3(rt, &p142, &s143, b1, b2, b3);
        wz140.join_map_into(s144);
        b0.ascend_byte();
      }
      for h145 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h145);
        let hp146 = [h145];
        let p147 = zp::cat_path(a0, &hp146);
        let s148 = r7(rt, &p147, &mut *b0, b1, b2, b3);
        wz140.join_map_into(s148);
        b0.ascend_byte();
      }
    }
    let res149 = s139;
    rt.leave();
    res149
}

fn r7(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s150 = zp::Space::new();
    {
      let mut wz151 = s150.write_zipper();
      for h152 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h152);
        let p153 = zp::cat_path(a0, b"\x00");
        let s154 = b0.make_map();
        let s155 = r3(rt, &p153, &s154, b1, b2, b3);
        wz151.join_map_into(s155);
        b0.ascend_byte();
      }
      for h156 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h156);
        let hp157 = [h156];
        let p158 = zp::cat_path(a0, &hp157);
        let s159 = r8(rt, &p158, &mut *b0, b1, b2, b3);
        wz151.join_map_into(s159);
        b0.ascend_byte();
      }
    }
    let res160 = s150;
    rt.leave();
    res160
}

fn r8(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s161 = zp::Space::new();
    {
      let mut wz162 = s161.write_zipper();
      for h163 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h163);
        let p164 = zp::cat_path(a0, b"\x00");
        let s165 = b0.make_map();
        let s166 = r3(rt, &p164, &s165, b1, b2, b3);
        wz162.join_map_into(s166);
        b0.ascend_byte();
      }
    }
    let res167 = s161;
    rt.leave();
    res167
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x65\x64\x67\x65\x00");
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      {
        let mut rz4 = s1.read_zipper();
        for h5 in (rz4.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz4.descend_to_byte(h5);
          let s6 = r1(rt, b"\x00", &mut rz4);
          wz3.join_map_into(s6);
          rz4.ascend_byte();
        }
      }
      {
        let mut rz7 = s1.read_zipper();
        for h8 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz7.descend_to_byte(h8);
          for h9 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz7.descend_to_byte(h9);
            let s10 = r1(rt, &zp::path(&rz7.path()[0..2]), &mut rz7);
            wz3.join_map_into(s10);
            rz7.ascend_byte();
          }
          for h11 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz7.descend_to_byte(h11);
            for h12 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz7.descend_to_byte(h12);
              let s13 = r1(rt, &zp::path(&rz7.path()[0..3]), &mut rz7);
              wz3.join_map_into(s13);
              rz7.ascend_byte();
            }
            for h14 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz7.descend_to_byte(h14);
              for h15 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz7.descend_to_byte(h15);
                let s16 = r1(rt, &zp::path(&rz7.path()[0..4]), &mut rz7);
                wz3.join_map_into(s16);
                rz7.ascend_byte();
              }
              for h17 in (rz7.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz7.descend_to_byte(h17);
                for h18 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h18);
                  let s19 = r1(rt, &zp::path(&rz7.path()[0..5]), &mut rz7);
                  wz3.join_map_into(s19);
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
    }
    let mut s48 = zp::Space::new();
    {
      let mut wz49 = s48.write_zipper();
      let g50 = { let mut z = s1.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
      if g50 {
        rt.tick();
        wz49.join_map_into(L0.clone());
      }
      let g51 = { let mut z = s2.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
      if g51 {
        rt.tick();
        wz49.join_map_into(L0.clone());
      }
    }
    let mut s20 = zp::Space::new();
    {
      let mut wz21 = s20.write_zipper();
      {
        let mut rz22 = s1.read_zipper();
        for h23 in (rz22.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz22.descend_to_byte(h23);
          let hp27 = [h23];
          for h24 in (rz22.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz22.descend_to_byte(h24);
            let hp28 = [h24];
            for h25 in (rz22.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz22.descend_to_byte(h25);
              let hp29 = [h25];
              for h26 in (rz22.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz22.descend_to_byte(h26);
                let hp30 = [h26];
                if !(rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p31 = [h23, h24, h25, h26, 0x00];
                  wz21.descend_to(&p31);
                  wz21.set_val(());
                  wz21.ascend(5);
                }
                rz22.ascend_byte();
              }
              if !(rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p32 = [h23, h24, h25, 0x00];
                wz21.descend_to(&p32);
                wz21.set_val(());
                wz21.ascend(4);
              }
              rz22.ascend_byte();
            }
            if !(rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p33 = [h23, h24, 0x00];
              wz21.descend_to(&p33);
              wz21.set_val(());
              wz21.ascend(3);
            }
            rz22.ascend_byte();
          }
          if !(rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p34 = [h23, 0x00];
            wz21.descend_to(&p34);
            wz21.set_val(());
            wz21.ascend(2);
          }
          rz22.ascend_byte();
        }
      }
      {
        let mut rz35 = s2.read_zipper();
        for h36 in (rz35.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz35.descend_to_byte(h36);
          let hp40 = [h36];
          for h37 in (rz35.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz35.descend_to_byte(h37);
            let hp41 = [h37];
            for h38 in (rz35.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz35.descend_to_byte(h38);
              let hp42 = [h38];
              for h39 in (rz35.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz35.descend_to_byte(h39);
                let hp43 = [h39];
                if !(rz35.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                  let p44 = [h36, h37, h38, h39, 0x00];
                  wz21.descend_to(&p44);
                  wz21.set_val(());
                  wz21.ascend(5);
                }
                rz35.ascend_byte();
              }
              if !(rz35.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                let p45 = [h36, h37, h38, 0x00];
                wz21.descend_to(&p45);
                wz21.set_val(());
                wz21.ascend(4);
              }
              rz35.ascend_byte();
            }
            if !(rz35.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p46 = [h36, h37, 0x00];
              wz21.descend_to(&p46);
              wz21.set_val(());
              wz21.ascend(3);
            }
            rz35.ascend_byte();
          }
          if !(rz35.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p47 = [h36, 0x00];
            wz21.descend_to(&p47);
            wz21.set_val(());
            wz21.ascend(2);
          }
          rz35.ascend_byte();
        }
      }
      zp::cat_into(&mut wz21, &s48, &L1);
    }
    let s52 = r0(rt, &s1, &s2, &s20);
    s52
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "738e70884d3d74646bd3", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
