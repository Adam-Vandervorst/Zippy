// cornerstone scc: strongly connected components by forward-backward reachability: split the nodes around a pivot and recurse on the three rest sets
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key e28c4921c7bff3311655
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"g", 12 paths
// value: 6 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x00\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x00\x01\x01" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00\x01\x01" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s68 = zp::take(b2, 0, 1);
    let s69 = r4(rt, b"", &mut s68.read_zipper(), b1, b0, b2);
    let res70 = s69;
    rt.leave();
    res70
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s71 = zp::Space::new();
    {
      let mut wz72 = s71.write_zipper();
      for h73 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h73);
        for h74 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h74);
          for h75 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h75);
            let p76 = zp::cat_path(a0, b"\x00\x00\x00");
            let s77 = r5(rt, &p76, &mut *b0);
            wz72.join_map_into(s77);
            b0.ascend_byte();
          }
          for h78 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h78);
            for h79 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h79);
              for h80 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h80);
                for h81 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h81);
                  for h82 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h82);
                    let p83 = zp::cat_path(a0, b"\x00\x00\x01\x00\x00\x01\x01");
                    let s84 = r6(rt, &p83, &mut *b0);
                    wz72.join_map_into(s84);
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              for h85 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h85);
                for h86 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h86);
                  let p87 = zp::cat_path(a0, b"\x00\x00\x01\x00\x01\x01");
                  let s88 = r6(rt, &p87, &mut *b0);
                  wz72.join_map_into(s88);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h89 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h89);
              let p90 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s91 = r6(rt, &p90, &mut *b0);
              wz72.join_map_into(s91);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h92 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h92);
          for h93 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h93);
            let p94 = zp::cat_path(a0, b"\x00\x01\x00");
            let s95 = r5(rt, &p94, &mut *b0);
            wz72.join_map_into(s95);
            b0.ascend_byte();
          }
          for h96 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h96);
            let p97 = zp::cat_path(a0, b"\x00\x01\x01");
            let s98 = r6(rt, &p97, &mut *b0);
            wz72.join_map_into(s98);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h99 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h99);
        for h100 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h100);
          for h101 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h101);
            let p102 = zp::cat_path(a0, b"\x01\x00\x00");
            let s103 = r5(rt, &p102, &mut *b0);
            wz72.join_map_into(s103);
            b0.ascend_byte();
          }
          for h104 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h104);
            for h105 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h105);
              for h106 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h106);
                for h107 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h107);
                  for h108 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h108);
                    let p109 = zp::cat_path(a0, b"\x01\x00\x01\x00\x00\x01\x01");
                    let s110 = r6(rt, &p109, &mut *b0);
                    wz72.join_map_into(s110);
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              for h111 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h111);
                for h112 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h112);
                  let p113 = zp::cat_path(a0, b"\x01\x00\x01\x00\x01\x01");
                  let s114 = r6(rt, &p113, &mut *b0);
                  wz72.join_map_into(s114);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h115 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h115);
              let p116 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s117 = r6(rt, &p116, &mut *b0);
              wz72.join_map_into(s117);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h118 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h118);
          let p119 = zp::cat_path(a0, b"\x01\x01");
          let s120 = r6(rt, &p119, &mut *b0);
          wz72.join_map_into(s120);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res121 = s71;
    rt.leave();
    res121
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s122 = zp::Space::new();
    {
      let mut wz123 = s122.write_zipper();
      for h124 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h124);
        let mut s125 = zp::Space::new();
        {
          let mut wz126 = s125.write_zipper();
          for h127 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h127);
            for h128 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h128);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz126.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p129 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s130 = zp::single(&p129);
        zp::cat_into(&mut wz123, &s125, &s130);
        let mut s131 = zp::Space::new();
        {
          let mut wz132 = s131.write_zipper();
          for h133 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h133);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz132.join_map_into(L0.clone());
            }
            b0.ascend_byte();
          }
        }
        let p134 = zp::cat_path(a0, b"\x00\x01\x01");
        let s135 = zp::single(&p134);
        zp::cat_into(&mut wz123, &s131, &s135);
        b0.ascend_byte();
      }
      for h136 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h136);
        let mut s137 = zp::Space::new();
        {
          let mut wz138 = s137.write_zipper();
          for h139 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h139);
            for h140 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h140);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz138.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p141 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s142 = zp::single(&p141);
        zp::cat_into(&mut wz123, &s137, &s142);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p143 = zp::cat_path(a0, b"\x01\x01");
          wz123.descend_to(&p143);
          wz123.set_val(());
          wz123.ascend((&p143).len());
        }
        b0.ascend_byte();
      }
    }
    let res144 = s122;
    rt.leave();
    res144
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s145 = zp::Space::new();
    {
      let mut wz146 = s145.write_zipper();
      for h147 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h147);
        let mut s148 = zp::Space::new();
        {
          let mut wz149 = s148.write_zipper();
          for h150 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h150);
            for h151 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h151);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz149.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p152 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s153 = zp::single(&p152);
        zp::cat_into(&mut wz146, &s148, &s153);
        let mut s154 = zp::Space::new();
        {
          let mut wz155 = s154.write_zipper();
          for h156 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h156);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz155.join_map_into(L0.clone());
            }
            b0.ascend_byte();
          }
        }
        let p157 = zp::cat_path(a0, b"\x00\x01\x01");
        let s158 = zp::single(&p157);
        zp::cat_into(&mut wz146, &s154, &s158);
        b0.ascend_byte();
      }
      for h159 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h159);
        let mut s160 = zp::Space::new();
        {
          let mut wz161 = s160.write_zipper();
          for h162 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h162);
            for h163 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h163);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz161.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p164 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s165 = zp::single(&p164);
        zp::cat_into(&mut wz146, &s160, &s165);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p166 = zp::cat_path(a0, b"\x01\x01");
          wz146.descend_to(&p166);
          wz146.set_val(());
          wz146.ascend((&p166).len());
        }
        b0.ascend_byte();
      }
    }
    let res167 = s145;
    rt.leave();
    res167
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s168 = zp::Space::new();
    {
      let mut wz169 = s168.write_zipper();
      for h170 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h170);
        let p171 = zp::cat_path(a0, b"\x00");
        let s172 = r7(rt, &p171, &mut *b0, b1, b2, b3);
        wz169.join_map_into(s172);
        b0.ascend_byte();
      }
      for h173 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h173);
        let p174 = zp::cat_path(a0, b"\x01");
        let s175 = r8(rt, &p174, &mut *b0, b1, b2, b3);
        wz169.join_map_into(s175);
        b0.ascend_byte();
      }
    }
    let res176 = s168;
    rt.leave();
    res176
}

fn r5(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s177 = zp::Space::new();
    {
      let mut wz178 = s177.write_zipper();
      for h179 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h179);
        for h180 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h180);
          for h181 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h181);
            for h182 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h182);
              let p183 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s184 = r6(rt, &p183, &mut *b0);
              wz178.join_map_into(s184);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h185 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h185);
          for h186 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h186);
            let p187 = zp::cat_path(a0, b"\x00\x01\x01");
            let s188 = r6(rt, &p187, &mut *b0);
            wz178.join_map_into(s188);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h189 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h189);
        for h190 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h190);
          for h191 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h191);
            for h192 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h192);
              let p193 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s194 = r6(rt, &p193, &mut *b0);
              wz178.join_map_into(s194);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h195 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h195);
          let p196 = zp::cat_path(a0, b"\x01\x01");
          let s197 = r6(rt, &p196, &mut *b0);
          wz178.join_map_into(s197);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res198 = s177;
    rt.leave();
    res198
}

fn r6(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s199 = zp::Space::new();
    {
      let mut wz200 = s199.write_zipper();
      for h201 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h201);
        for h202 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h202);
          for h203 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h203);
            let s204 = r9(rt, b"\x00\x00\x00", a0, &mut *b0);
            wz200.join_map_into(s204);
            b0.ascend_byte();
          }
          for h205 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h205);
            for h206 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h206);
              let mut s207 = zp::Space::new();
              {
                let mut wz208 = s207.write_zipper();
                for h209 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h209);
                  for h210 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h210);
                    if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz208.join_map_into(L0.clone());
                    }
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
              }
              let p211 = zp::cat_path(b"\x00\x00\x01\x00\x00\x01\x01", a0);
              let s212 = zp::single(&p211);
              zp::cat_into(&mut wz200, &s207, &s212);
              let mut s213 = zp::Space::new();
              {
                let mut wz214 = s213.write_zipper();
                for h215 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h215);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz214.join_map_into(L0.clone());
                  }
                  b0.ascend_byte();
                }
              }
              let p216 = zp::cat_path(b"\x00\x00\x01\x00\x01\x01", a0);
              let s217 = zp::single(&p216);
              zp::cat_into(&mut wz200, &s213, &s217);
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p218 = zp::cat_path(b"\x00\x00\x01\x01", a0);
              wz200.descend_to(&p218);
              wz200.set_val(());
              wz200.ascend((&p218).len());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h219 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h219);
          for h220 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h220);
            let s221 = r9(rt, b"\x00\x01\x00", a0, &mut *b0);
            wz200.join_map_into(s221);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p222 = zp::cat_path(b"\x00\x01\x01", a0);
            wz200.descend_to(&p222);
            wz200.set_val(());
            wz200.ascend((&p222).len());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h223 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h223);
        for h224 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h224);
          for h225 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h225);
            let s226 = r9(rt, b"\x01\x00\x00", a0, &mut *b0);
            wz200.join_map_into(s226);
            b0.ascend_byte();
          }
          for h227 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h227);
            for h228 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h228);
              let mut s229 = zp::Space::new();
              {
                let mut wz230 = s229.write_zipper();
                for h231 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h231);
                  for h232 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h232);
                    if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz230.join_map_into(L0.clone());
                    }
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
              }
              let p233 = zp::cat_path(b"\x01\x00\x01\x00\x00\x01\x01", a0);
              let s234 = zp::single(&p233);
              zp::cat_into(&mut wz200, &s229, &s234);
              let mut s235 = zp::Space::new();
              {
                let mut wz236 = s235.write_zipper();
                for h237 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h237);
                  if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz236.join_map_into(L0.clone());
                  }
                  b0.ascend_byte();
                }
              }
              let p238 = zp::cat_path(b"\x01\x00\x01\x00\x01\x01", a0);
              let s239 = zp::single(&p238);
              zp::cat_into(&mut wz200, &s235, &s239);
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p240 = zp::cat_path(b"\x01\x00\x01\x01", a0);
              wz200.descend_to(&p240);
              wz200.set_val(());
              wz200.ascend((&p240).len());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p241 = zp::cat_path(b"\x01\x01", a0);
          wz200.descend_to(&p241);
          wz200.set_val(());
          wz200.ascend((&p241).len());
        }
        b0.ascend_byte();
      }
    }
    let res242 = s199;
    rt.leave();
    res242
}

fn r7(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s243 = zp::Space::new();
    {
      let mut wz244 = s243.write_zipper();
      for h245 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h245);
        let p246 = zp::cat_path(a0, b"\x00");
        let s247 = r10(rt, &p246, &mut *b0, b1, b2, b3);
        wz244.join_map_into(s247);
        b0.ascend_byte();
      }
      for h248 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h248);
        let p249 = zp::cat_path(a0, b"\x01");
        let s250 = r11(rt, &p249, &mut *b0, b1, b2, b3);
        wz244.join_map_into(s250);
        b0.ascend_byte();
      }
    }
    let res251 = s243;
    rt.leave();
    res251
}

fn r8(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s252 = zp::Space::new();
    {
      let mut wz253 = s252.write_zipper();
      for h254 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h254);
        let p255 = zp::cat_path(a0, b"\x00");
        let s256 = r10(rt, &p255, &mut *b0, b1, b2, b3);
        wz253.join_map_into(s256);
        b0.ascend_byte();
      }
      for h257 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h257);
        let p258 = zp::cat_path(a0, b"\x01");
        let s259 = b0.make_map();
        let s260 = r12(rt, &p258, &s259, b1, b2, b3);
        wz253.join_map_into(s260);
        b0.ascend_byte();
      }
    }
    let res261 = s252;
    rt.leave();
    res261
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s262 = zp::Space::new();
    {
      let mut wz263 = s262.write_zipper();
      for h264 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h264);
        let mut s265 = zp::Space::new();
        {
          let mut wz266 = s265.write_zipper();
          for h267 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h267);
            for h268 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h268);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz266.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p269 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let p270 = zp::cat_path(&p269, a1);
        let s271 = zp::single(&p270);
        zp::cat_into(&mut wz263, &s265, &s271);
        let mut s272 = zp::Space::new();
        {
          let mut wz273 = s272.write_zipper();
          for h274 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h274);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz273.join_map_into(L0.clone());
            }
            b0.ascend_byte();
          }
        }
        let p275 = zp::cat_path(a0, b"\x00\x01\x01");
        let p276 = zp::cat_path(&p275, a1);
        let s277 = zp::single(&p276);
        zp::cat_into(&mut wz263, &s272, &s277);
        b0.ascend_byte();
      }
      for h278 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h278);
        let mut s279 = zp::Space::new();
        {
          let mut wz280 = s279.write_zipper();
          for h281 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h281);
            for h282 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h282);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz280.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p283 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p284 = zp::cat_path(&p283, a1);
        let s285 = zp::single(&p284);
        zp::cat_into(&mut wz263, &s279, &s285);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p286 = zp::cat_path(a0, b"\x01\x01");
          let p287 = zp::cat_path(&p286, a1);
          wz263.descend_to(&p287);
          wz263.set_val(());
          wz263.ascend((&p287).len());
        }
        b0.ascend_byte();
      }
    }
    let res288 = s262;
    rt.leave();
    res288
}

fn r10(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s289 = zp::Space::new();
    {
      let mut wz290 = s289.write_zipper();
      for h291 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h291);
        let p292 = zp::cat_path(a0, b"\x00");
        let s293 = r13(rt, &p292, &mut *b0, b1, b2, b3);
        wz290.join_map_into(s293);
        b0.ascend_byte();
      }
      for h294 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h294);
        let p295 = zp::cat_path(a0, b"\x01");
        let s296 = r14(rt, &p295, &mut *b0, b1, b2, b3);
        wz290.join_map_into(s296);
        b0.ascend_byte();
      }
    }
    let res297 = s289;
    rt.leave();
    res297
}

fn r11(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s298 = zp::Space::new();
    {
      let mut wz299 = s298.write_zipper();
      for h300 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h300);
        let p301 = zp::cat_path(a0, b"\x00");
        let s302 = r13(rt, &p301, &mut *b0, b1, b2, b3);
        wz299.join_map_into(s302);
        b0.ascend_byte();
      }
      for h303 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h303);
        let p304 = zp::cat_path(a0, b"\x01");
        let s305 = b0.make_map();
        let s306 = r12(rt, &p304, &s305, b1, b2, b3);
        wz299.join_map_into(s306);
        b0.ascend_byte();
      }
    }
    let res307 = s298;
    rt.leave();
    res307
}

fn r12(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let s310 = zp::single(a0);
    let s311 = r15(rt, b2, b3, &s310);
    let s312 = r15(rt, b1, b3, &s310);
    let s313 = zp::inter(&s311, &s312);
    let s314 = zp::sub(&s313, &s310);
    let s315 = zp::sub(&s311, &s312);
    let s316 = r0(rt, b2, b1, &s315);
    let s317 = zp::sub(&s312, &s311);
    let s318 = r0(rt, b2, b1, &s317);
    let s319 = zp::sub(b3, &s311);
    let s320 = zp::sub(&s319, &s312);
    let s321 = r0(rt, b2, b1, &s320);
    let mut s308 = zp::Space::new();
    {
      let mut wz309 = s308.write_zipper();
      wz309.descend_to(a0);
      wz309.join_map_into(s314);
      wz309.ascend((a0).len());
      wz309.join_map_into(s316);
      wz309.join_map_into(s318);
      wz309.join_map_into(s321);
    }
    let res322 = s308;
    rt.leave();
    res322
}

fn r13(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s323 = zp::Space::new();
    {
      let mut wz324 = s323.write_zipper();
      for h325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h325);
        let p326 = zp::cat_path(a0, b"\x00");
        let s327 = r16(rt, &p326, &mut *b0, b1, b2, b3);
        wz324.join_map_into(s327);
        b0.ascend_byte();
      }
      for h328 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h328);
        let p329 = zp::cat_path(a0, b"\x01");
        let s330 = r17(rt, &p329, &mut *b0, b1, b2, b3);
        wz324.join_map_into(s330);
        b0.ascend_byte();
      }
    }
    let res331 = s323;
    rt.leave();
    res331
}

fn r14(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s332 = zp::Space::new();
    {
      let mut wz333 = s332.write_zipper();
      for h334 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h334);
        let p335 = zp::cat_path(a0, b"\x00");
        let s336 = r16(rt, &p335, &mut *b0, b1, b2, b3);
        wz333.join_map_into(s336);
        b0.ascend_byte();
      }
      for h337 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h337);
        let p338 = zp::cat_path(a0, b"\x01");
        let s339 = b0.make_map();
        let s340 = r12(rt, &p338, &s339, b1, b2, b3);
        wz333.join_map_into(s340);
        b0.ascend_byte();
      }
    }
    let res341 = s332;
    rt.leave();
    res341
}

fn r15(rt: &mut zp::Rt, b0: &zp::Space, b1: &zp::Space, b2: &zp::Space) -> zp::Space {
    rt.enter();
    let s342 = {
      let mut cur343 = b2.clone();
      let mut delta344 = cur343.clone();
      loop {
        rt.tick();
        let step345 = {
          let s346 = zp::inter(&delta344, b1);
          let s349 = zp::res(b0, &s346);
          let mut s347 = zp::Space::new();
          {
            let mut wz348 = s347.write_zipper();
            {
              let mut rz350 = s349.read_zipper();
              for h351 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz350.descend_to_byte(h351);
                for h352 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz350.descend_to_byte(h352);
                  for h353 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz350.descend_to_byte(h353);
                    let s354 = r18(rt, &mut rz350);
                    wz348.join_map_into(s354);
                    rz350.ascend_byte();
                  }
                  for h355 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz350.descend_to_byte(h355);
                    for h356 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz350.descend_to_byte(h356);
                      for h357 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz350.descend_to_byte(h357);
                        for h358 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz350.descend_to_byte(h358);
                          for h359 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                            rt.tick();
                            rz350.descend_to_byte(h359);
                            wz348.join_into(&rz350);
                            rz350.ascend_byte();
                          }
                          rz350.ascend_byte();
                        }
                        rz350.ascend_byte();
                      }
                      for h360 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz350.descend_to_byte(h360);
                        for h361 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz350.descend_to_byte(h361);
                          wz348.join_into(&rz350);
                          rz350.ascend_byte();
                        }
                        rz350.ascend_byte();
                      }
                      rz350.ascend_byte();
                    }
                    for h362 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz350.descend_to_byte(h362);
                      wz348.join_into(&rz350);
                      rz350.ascend_byte();
                    }
                    rz350.ascend_byte();
                  }
                  rz350.ascend_byte();
                }
                for h363 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz350.descend_to_byte(h363);
                  for h364 in (rz350.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz350.descend_to_byte(h364);
                    let s365 = r18(rt, &mut rz350);
                    wz348.join_map_into(s365);
                    rz350.ascend_byte();
                  }
                  for h366 in (rz350.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz350.descend_to_byte(h366);
                    wz348.join_into(&rz350);
                    rz350.ascend_byte();
                  }
                  rz350.ascend_byte();
                }
                rz350.ascend_byte();
              }
            }
          }
          let s367 = zp::inter(&s347, b1);
          let mut s368 = zp::Space::new();
          {
            let mut wz369 = s368.write_zipper();
            {
              let mut rz370 = s349.read_zipper();
              for h371 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz370.descend_to_byte(h371);
                for h372 in (rz370.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz370.descend_to_byte(h372);
                  for h373 in (rz370.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz370.descend_to_byte(h373);
                    let s374 = r18(rt, &mut rz370);
                    wz369.join_map_into(s374);
                    rz370.ascend_byte();
                  }
                  for h375 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz370.descend_to_byte(h375);
                    for h376 in (rz370.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz370.descend_to_byte(h376);
                      for h377 in (rz370.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz370.descend_to_byte(h377);
                        for h378 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz370.descend_to_byte(h378);
                          for h379 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                            rt.tick();
                            rz370.descend_to_byte(h379);
                            wz369.join_into(&rz370);
                            rz370.ascend_byte();
                          }
                          rz370.ascend_byte();
                        }
                        rz370.ascend_byte();
                      }
                      for h380 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                        rt.tick();
                        rz370.descend_to_byte(h380);
                        for h381 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                          rt.tick();
                          rz370.descend_to_byte(h381);
                          wz369.join_into(&rz370);
                          rz370.ascend_byte();
                        }
                        rz370.ascend_byte();
                      }
                      rz370.ascend_byte();
                    }
                    for h382 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz370.descend_to_byte(h382);
                      wz369.join_into(&rz370);
                      rz370.ascend_byte();
                    }
                    rz370.ascend_byte();
                  }
                  rz370.ascend_byte();
                }
                for h383 in (rz370.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz370.descend_to_byte(h383);
                  wz369.join_into(&rz370);
                  rz370.ascend_byte();
                }
                rz370.ascend_byte();
              }
            }
          }
          let s384 = zp::inter(&s368, b1);
          let mut s385 = s346.clone();
          zp::grow(&mut s385, s367.clone());
          zp::grow(&mut s385, s384.clone());
          s385
        };
        delta344 = zp::sub(&step345, &cur343);
        if delta344.is_empty() {
          break;
        }
        zp::grow(&mut cur343, delta344.clone());
      }
      cur343
    };
    let res386 = s342;
    rt.leave();
    res386
}

fn r16(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s387 = zp::Space::new();
    {
      let mut wz388 = s387.write_zipper();
      for h389 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h389);
        let p390 = zp::cat_path(a0, b"\x00");
        let s391 = r19(rt, &p390, &mut *b0, b1, b2, b3);
        wz388.join_map_into(s391);
        b0.ascend_byte();
      }
      for h392 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h392);
        let p393 = zp::cat_path(a0, b"\x01");
        let s394 = r20(rt, &p393, &mut *b0, b1, b2, b3);
        wz388.join_map_into(s394);
        b0.ascend_byte();
      }
    }
    let res395 = s387;
    rt.leave();
    res395
}

fn r17(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s396 = zp::Space::new();
    {
      let mut wz397 = s396.write_zipper();
      for h398 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h398);
        let p399 = zp::cat_path(a0, b"\x00");
        let s400 = r19(rt, &p399, &mut *b0, b1, b2, b3);
        wz397.join_map_into(s400);
        b0.ascend_byte();
      }
      for h401 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h401);
        let p402 = zp::cat_path(a0, b"\x01");
        let s403 = b0.make_map();
        let s404 = r12(rt, &p402, &s403, b1, b2, b3);
        wz397.join_map_into(s404);
        b0.ascend_byte();
      }
    }
    let res405 = s396;
    rt.leave();
    res405
}

fn r18(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s406 = zp::Space::new();
    {
      let mut wz407 = s406.write_zipper();
      for h408 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h408);
        for h409 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h409);
          for h410 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h410);
            for h411 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h411);
              wz407.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h412 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h412);
          for h413 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h413);
            wz407.join_into(&*b0);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h414 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h414);
        for h415 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h415);
          for h416 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h416);
            for h417 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h417);
              wz407.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h418 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h418);
          wz407.join_into(&*b0);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res419 = s406;
    rt.leave();
    res419
}

fn r19(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s420 = zp::Space::new();
    {
      let mut wz421 = s420.write_zipper();
      for h422 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h422);
        let p423 = zp::cat_path(a0, b"\x01");
        let s424 = r21(rt, &p423, &mut *b0, b1, b2, b3);
        wz421.join_map_into(s424);
        b0.ascend_byte();
      }
    }
    let res425 = s420;
    rt.leave();
    res425
}

fn r20(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s426 = zp::Space::new();
    {
      let mut wz427 = s426.write_zipper();
      for h428 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h428);
        let p429 = zp::cat_path(a0, b"\x01");
        let s430 = b0.make_map();
        let s431 = r12(rt, &p429, &s430, b1, b2, b3);
        wz427.join_map_into(s431);
        b0.ascend_byte();
      }
    }
    let res432 = s426;
    rt.leave();
    res432
}

fn r21(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s433 = zp::Space::new();
    {
      let mut wz434 = s433.write_zipper();
      for h435 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h435);
        let p436 = zp::cat_path(a0, b"\x01");
        let s437 = b0.make_map();
        let s438 = r12(rt, &p436, &s437, b1, b2, b3);
        wz434.join_map_into(s438);
        b0.ascend_byte();
      }
    }
    let res439 = s433;
    rt.leave();
    res439
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = zp::unwrap(&i.m[0], b"\x00\x00\x01\x01");
    let s2 = r1(rt, b"", &mut s1.read_zipper());
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz5 = s1.read_zipper();
        for h6 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz5.descend_to_byte(h6);
          for h7 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz5.descend_to_byte(h7);
            for h8 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz5.descend_to_byte(h8);
              let s9 = r2(rt, b"\x00\x00\x00", &mut rz5);
              wz4.join_map_into(s9);
              rz5.ascend_byte();
            }
            for h10 in (rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz5.descend_to_byte(h10);
              for h11 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz5.descend_to_byte(h11);
                let mut s12 = zp::Space::new();
                {
                  let mut wz13 = s12.write_zipper();
                  for h14 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz5.descend_to_byte(h14);
                    for h15 in (rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz5.descend_to_byte(h15);
                      if !(rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                        rt.tick();
                        wz13.join_map_into(L0.clone());
                      }
                      rz5.ascend_byte();
                    }
                    rz5.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s12, &L1);
                let mut s16 = zp::Space::new();
                {
                  let mut wz17 = s16.write_zipper();
                  for h18 in (rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz5.descend_to_byte(h18);
                    if !(rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz17.join_map_into(L0.clone());
                    }
                    rz5.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s16, &L2);
                rz5.ascend_byte();
              }
              if !(rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz4.join_map_into(L3.clone());
              }
              rz5.ascend_byte();
            }
            rz5.ascend_byte();
          }
          for h19 in (rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz5.descend_to_byte(h19);
            for h20 in (rz5.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz5.descend_to_byte(h20);
              let s21 = r2(rt, b"\x00\x01\x00", &mut rz5);
              wz4.join_map_into(s21);
              rz5.ascend_byte();
            }
            if !(rz5.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz4.join_map_into(L4.clone());
            }
            rz5.ascend_byte();
          }
          rz5.ascend_byte();
        }
      }
      {
        let mut rz22 = s1.read_zipper();
        for h23 in (rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz22.descend_to_byte(h23);
          for h24 in (rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz22.descend_to_byte(h24);
            for h25 in (rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz22.descend_to_byte(h25);
              let s26 = r2(rt, b"\x01\x00\x00", &mut rz22);
              wz4.join_map_into(s26);
              rz22.ascend_byte();
            }
            for h27 in (rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz22.descend_to_byte(h27);
              for h28 in (rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz22.descend_to_byte(h28);
                let mut s29 = zp::Space::new();
                {
                  let mut wz30 = s29.write_zipper();
                  for h31 in (rz22.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz22.descend_to_byte(h31);
                    for h32 in (rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz22.descend_to_byte(h32);
                      if !(rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                        rt.tick();
                        wz30.join_map_into(L0.clone());
                      }
                      rz22.ascend_byte();
                    }
                    rz22.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s29, &L5);
                let mut s33 = zp::Space::new();
                {
                  let mut wz34 = s33.write_zipper();
                  for h35 in (rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz22.descend_to_byte(h35);
                    if !(rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz34.join_map_into(L0.clone());
                    }
                    rz22.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s33, &L6);
                rz22.ascend_byte();
              }
              if !(rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz4.join_map_into(L7.clone());
              }
              rz22.ascend_byte();
            }
            rz22.ascend_byte();
          }
          if !(rz22.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz4.join_map_into(L8.clone());
          }
          rz22.ascend_byte();
        }
      }
      {
        let mut rz36 = s2.read_zipper();
        for h37 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz36.descend_to_byte(h37);
          for h38 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz36.descend_to_byte(h38);
            for h39 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz36.descend_to_byte(h39);
              let s40 = r3(rt, b"\x00\x00\x00", &mut rz36);
              wz4.join_map_into(s40);
              rz36.ascend_byte();
            }
            for h41 in (rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz36.descend_to_byte(h41);
              for h42 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz36.descend_to_byte(h42);
                let mut s43 = zp::Space::new();
                {
                  let mut wz44 = s43.write_zipper();
                  for h45 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz36.descend_to_byte(h45);
                    for h46 in (rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz36.descend_to_byte(h46);
                      if !(rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                        rt.tick();
                        wz44.join_map_into(L0.clone());
                      }
                      rz36.ascend_byte();
                    }
                    rz36.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s43, &L1);
                let mut s47 = zp::Space::new();
                {
                  let mut wz48 = s47.write_zipper();
                  for h49 in (rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz36.descend_to_byte(h49);
                    if !(rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz48.join_map_into(L0.clone());
                    }
                    rz36.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s47, &L2);
                rz36.ascend_byte();
              }
              if !(rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz4.join_map_into(L3.clone());
              }
              rz36.ascend_byte();
            }
            rz36.ascend_byte();
          }
          for h50 in (rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz36.descend_to_byte(h50);
            for h51 in (rz36.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz36.descend_to_byte(h51);
              let s52 = r3(rt, b"\x00\x01\x00", &mut rz36);
              wz4.join_map_into(s52);
              rz36.ascend_byte();
            }
            if !(rz36.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz4.join_map_into(L4.clone());
            }
            rz36.ascend_byte();
          }
          rz36.ascend_byte();
        }
      }
      {
        let mut rz53 = s2.read_zipper();
        for h54 in (rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz53.descend_to_byte(h54);
          for h55 in (rz53.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz53.descend_to_byte(h55);
            for h56 in (rz53.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz53.descend_to_byte(h56);
              let s57 = r3(rt, b"\x01\x00\x00", &mut rz53);
              wz4.join_map_into(s57);
              rz53.ascend_byte();
            }
            for h58 in (rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz53.descend_to_byte(h58);
              for h59 in (rz53.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz53.descend_to_byte(h59);
                let mut s60 = zp::Space::new();
                {
                  let mut wz61 = s60.write_zipper();
                  for h62 in (rz53.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz53.descend_to_byte(h62);
                    for h63 in (rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz53.descend_to_byte(h63);
                      if !(rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                        rt.tick();
                        wz61.join_map_into(L0.clone());
                      }
                      rz53.ascend_byte();
                    }
                    rz53.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s60, &L5);
                let mut s64 = zp::Space::new();
                {
                  let mut wz65 = s64.write_zipper();
                  for h66 in (rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz53.descend_to_byte(h66);
                    if !(rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz65.join_map_into(L0.clone());
                    }
                    rz53.ascend_byte();
                  }
                }
                zp::cat_into(&mut wz4, &s64, &L6);
                rz53.ascend_byte();
              }
              if !(rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz4.join_map_into(L7.clone());
              }
              rz53.ascend_byte();
            }
            rz53.ascend_byte();
          }
          if !(rz53.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz4.join_map_into(L8.clone());
          }
          rz53.ascend_byte();
        }
      }
    }
    let s67 = r0(rt, &s1, &s2, &s3);
    s67
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "e28c4921c7bff3311655", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
