// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key cb2bfd4f143b4d3b95f0
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01\x01\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01" as &[u8], b"\x01\x00\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s69 = zp::Space::new();
    {
      let mut wz70 = s69.write_zipper();
      for h71 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h71);
        for h72 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h72);
          for h73 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h73);
            for h74 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h74);
              let p75 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s76 = r1(rt, &p75, &mut *b0, b1);
              wz70.join_map_into(s76);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h77 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h77);
          for h78 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h78);
            let p79 = zp::cat_path(a0, b"\x00\x01\x01");
            let s80 = r1(rt, &p79, &mut *b0, b1);
            wz70.join_map_into(s80);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h81 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h81);
        for h82 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h82);
          for h83 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h83);
            for h84 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h84);
              let p85 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s86 = r1(rt, &p85, &mut *b0, b1);
              wz70.join_map_into(s86);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h87 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h87);
          let p88 = zp::cat_path(a0, b"\x01\x01");
          let s89 = r1(rt, &p88, &mut *b0, b1);
          wz70.join_map_into(s89);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res90 = s69;
    rt.leave();
    res90
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z103 = L0.read_zipper();
    let mut z104 = L1.read_zipper();
    let mut z105 = L2.read_zipper();
    let mut z109 = b1.read_zipper();
    let mut s91 = zp::Space::new();
    {
      let mut wz92 = s91.write_zipper();
      for h93 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h93);
        for h94 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h94);
          let s95 = r6(rt, b"\x00\x00", a0, &mut *b0, b1);
          wz92.join_map_into(s95);
          b0.ascend_byte();
        }
        for h96 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h96);
          for h97 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h97);
            let s98 = r7(rt, b"\x00\x01\x00", a0, &mut *b0, b1);
            wz92.join_map_into(s98);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let mut s101 = zp::Space::new();
            {
              let mut wz102 = s101.write_zipper();
              z103.descend_to(a0);
              wz102.join_into(&z103);
              z103.ascend((a0).len());
              z104.descend_to(a0);
              wz102.join_into(&z104);
              z104.ascend((a0).len());
              z105.descend_to(a0);
              wz102.join_into(&z105);
              z105.ascend((a0).len());
            }
            let s106 = zp::cat(&s101, &L3);
            let s107 = zp::wrap(&L4, a0);
            let s108 = zp::sub(&s106, &s107);
            z109.descend_to(b"\x01\x01");
            let s110 = z109.make_map();
            z109.ascend(2);
            let s111 = zp::inter(&s108, &s110);
            let s112 = zp::take(&s111, 1, 2);
            let p114 = zp::cat_path(a0, b"\x00\x01\x01");
            let s115 = zp::single(&p114);
            let mut s99 = zp::Space::new();
            {
              let mut wz100 = s99.write_zipper();
              let g113 = { let mut z = s112.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g113 {
                wz100.join_map_into(s115.clone());
              }
            }
            let s118 = zp::take(&s111, 2, 3);
            let mut s116 = zp::Space::new();
            {
              let mut wz117 = s116.write_zipper();
              let g119 = { let mut z = s118.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g119 {
                wz117.join_map_into(s115.clone());
              }
            }
            let s120 = zp::sub(&s99, &s116);
            wz92.join_map_into(s120);
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h121 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h121);
        for h122 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h122);
          let s123 = r6(rt, b"\x01\x00", a0, &mut *b0, b1);
          wz92.join_map_into(s123);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
        }
        b0.ascend_byte();
      }
    }
    let res124 = s91;
    rt.leave();
    res124
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s125 = zp::Space::new();
    {
      let mut wz126 = s125.write_zipper();
      for h127 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h127);
        for h128 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h128);
          for h129 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h129);
            for h130 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h130);
              let p131 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s132 = r3(rt, &p131, &mut *b0);
              wz126.join_map_into(s132);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h133 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h133);
          for h134 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h134);
            let p135 = zp::cat_path(a0, b"\x00\x01\x01");
            let s136 = r3(rt, &p135, &mut *b0);
            wz126.join_map_into(s136);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h137 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h137);
        for h138 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h138);
          for h139 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h139);
            for h140 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h140);
              let p141 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s142 = r3(rt, &p141, &mut *b0);
              wz126.join_map_into(s142);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h143 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h143);
          let p144 = zp::cat_path(a0, b"\x01\x01");
          let s145 = r3(rt, &p144, &mut *b0);
          wz126.join_map_into(s145);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res146 = s125;
    rt.leave();
    res146
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut z157 = L0.read_zipper();
    let mut z158 = L1.read_zipper();
    let mut z159 = L2.read_zipper();
    let mut s147 = zp::Space::new();
    {
      let mut wz148 = s147.write_zipper();
      for h149 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h149);
        for h150 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h150);
          let s151 = r8(rt, b"\x00\x00", a0, &mut *b0);
          wz148.join_map_into(s151);
          b0.ascend_byte();
        }
        for h152 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h152);
          for h153 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h153);
            let s154 = r9(rt, b"\x00\x01\x00", a0, &mut *b0);
            wz148.join_map_into(s154);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let mut s155 = zp::Space::new();
            {
              let mut wz156 = s155.write_zipper();
              z157.descend_to(a0);
              wz156.join_into(&z157);
              z157.ascend((a0).len());
              z158.descend_to(a0);
              wz156.join_into(&z158);
              z158.ascend((a0).len());
              z159.descend_to(a0);
              wz156.join_into(&z159);
              z159.ascend((a0).len());
            }
            let s160 = zp::cat(&s155, &L3);
            let s161 = zp::wrap(&L4, a0);
            let s162 = zp::sub(&s160, &s161);
            wz148.join_map_into(s162);
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h163 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h163);
        for h164 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h164);
          let s165 = r8(rt, b"\x01\x00", a0, &mut *b0);
          wz148.join_map_into(s165);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
        }
        b0.ascend_byte();
      }
    }
    let res166 = s147;
    rt.leave();
    res166
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s167 = zp::Space::new();
    {
      let mut wz168 = s167.write_zipper();
      for h169 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h169);
        for h170 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h170);
          for h171 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h171);
            for h172 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h172);
              let p173 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s174 = r5(rt, &p173, &mut *b0, b1);
              wz168.join_map_into(s174);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h175 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h175);
          for h176 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h176);
            let p177 = zp::cat_path(a0, b"\x00\x01\x01");
            let s178 = r5(rt, &p177, &mut *b0, b1);
            wz168.join_map_into(s178);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h179 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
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
              let p183 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s184 = r5(rt, &p183, &mut *b0, b1);
              wz168.join_map_into(s184);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h185 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h185);
          let p186 = zp::cat_path(a0, b"\x01\x01");
          let s187 = r5(rt, &p186, &mut *b0, b1);
          wz168.join_map_into(s187);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res188 = s167;
    rt.leave();
    res188
}

fn r5(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z201 = L0.read_zipper();
    let mut z202 = L1.read_zipper();
    let mut z203 = L2.read_zipper();
    let mut z207 = b1.read_zipper();
    let mut s189 = zp::Space::new();
    {
      let mut wz190 = s189.write_zipper();
      for h191 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h191);
        for h192 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h192);
          let s193 = r10(rt, b"\x00\x00", a0, &mut *b0, b1);
          wz190.join_map_into(s193);
          b0.ascend_byte();
        }
        for h194 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h194);
          for h195 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h195);
            let s196 = r11(rt, b"\x00\x01\x00", a0, &mut *b0, b1);
            wz190.join_map_into(s196);
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let mut s199 = zp::Space::new();
            {
              let mut wz200 = s199.write_zipper();
              z201.descend_to(a0);
              wz200.join_into(&z201);
              z201.ascend((a0).len());
              z202.descend_to(a0);
              wz200.join_into(&z202);
              z202.ascend((a0).len());
              z203.descend_to(a0);
              wz200.join_into(&z203);
              z203.ascend((a0).len());
            }
            let s204 = zp::cat(&s199, &L3);
            let s205 = zp::wrap(&L4, a0);
            let s206 = zp::sub(&s204, &s205);
            z207.descend_to(b"\x01\x01");
            let s208 = z207.make_map();
            z207.ascend(2);
            let s209 = zp::inter(&s206, &s208);
            let s210 = zp::take(&s209, 2, 3);
            let p212 = zp::cat_path(a0, b"\x00\x01\x01");
            let s213 = zp::single(&p212);
            let mut s197 = zp::Space::new();
            {
              let mut wz198 = s197.write_zipper();
              let g211 = { let mut z = s210.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g211 {
                wz198.join_map_into(s213.clone());
              }
            }
            let s216 = zp::take(&s209, 3, 4);
            let mut s214 = zp::Space::new();
            {
              let mut wz215 = s214.write_zipper();
              let g217 = { let mut z = s216.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g217 {
                wz215.join_map_into(s213.clone());
              }
            }
            let s218 = zp::sub(&s197, &s214);
            wz190.join_map_into(s218);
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
          let s221 = r10(rt, b"\x01\x00", a0, &mut *b0, b1);
          wz190.join_map_into(s221);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
        }
        b0.ascend_byte();
      }
    }
    let res222 = s189;
    rt.leave();
    res222
}

fn r6(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z236 = L0.read_zipper();
    let mut z237 = L1.read_zipper();
    let mut z238 = L2.read_zipper();
    let mut z246 = b1.read_zipper();
    let mut s223 = zp::Space::new();
    {
      let mut wz224 = s223.write_zipper();
      for h225 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h225);
        let p226 = zp::cat_path(a0, b"\x00");
        let s227 = r7(rt, &p226, a1, &mut *b0, b1);
        wz224.join_map_into(s227);
        b0.ascend_byte();
      }
      for h228 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h228);
        for h229 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h229);
          let p230 = zp::cat_path(a0, b"\x01\x00");
          let s231 = r12(rt, &p230, a1, &mut *b0, b1);
          wz224.join_map_into(s231);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let mut s234 = zp::Space::new();
          {
            let mut wz235 = s234.write_zipper();
            z236.descend_to(a1);
            wz235.join_into(&z236);
            z236.ascend((a1).len());
            z237.descend_to(a1);
            wz235.join_into(&z237);
            z237.ascend((a1).len());
            z238.descend_to(a1);
            wz235.join_into(&z238);
            z238.ascend((a1).len());
          }
          let p241 = zp::cat_path(a0, b"\x01\x01");
          let mut s239 = zp::Space::new();
          {
            let mut wz240 = s239.write_zipper();
            z236.descend_to(&p241);
            wz240.join_into(&z236);
            z236.ascend((&p241).len());
            z237.descend_to(&p241);
            wz240.join_into(&z237);
            z237.ascend((&p241).len());
            z238.descend_to(&p241);
            wz240.join_into(&z238);
            z238.ascend((&p241).len());
          }
          let s242 = zp::cat(&s234, &s239);
          let s243 = zp::single(&p241);
          let s244 = zp::wrap(&s243, a1);
          let s245 = zp::sub(&s242, &s244);
          z246.descend_to(b"\x01\x01");
          let s247 = z246.make_map();
          z246.ascend(2);
          let s248 = zp::inter(&s245, &s247);
          let s249 = zp::take(&s248, 1, 2);
          let p251 = zp::cat_path(a1, &p241);
          let s252 = zp::single(&p251);
          let mut s232 = zp::Space::new();
          {
            let mut wz233 = s232.write_zipper();
            let g250 = { let mut z = s249.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g250 {
              wz233.join_map_into(s252.clone());
            }
          }
          let s255 = zp::take(&s248, 2, 3);
          let mut s253 = zp::Space::new();
          {
            let mut wz254 = s253.write_zipper();
            let g256 = { let mut z = s255.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g256 {
              wz254.join_map_into(s252.clone());
            }
          }
          let s257 = zp::sub(&s232, &s253);
          wz224.join_map_into(s257);
        }
        b0.ascend_byte();
      }
    }
    let res258 = s223;
    rt.leave();
    res258
}

fn r7(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s264 = zp::Space::new();
    {
      let mut wz265 = s264.write_zipper();
      for h266 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h266);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz265.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let mut s269 = zp::Space::new();
    {
      let mut wz270 = s269.write_zipper();
      {
        let mut rz271 = L0.read_zipper();
        rz271.descend_to(a1);
        wz270.join_into(&rz271);
      }
      {
        let mut rz272 = L1.read_zipper();
        rz272.descend_to(a1);
        wz270.join_into(&rz272);
      }
      {
        let mut rz273 = L2.read_zipper();
        rz273.descend_to(a1);
        wz270.join_into(&rz273);
      }
    }
    let p276 = zp::cat_path(a0, b"\x01\x01");
    let mut s274 = zp::Space::new();
    {
      let mut wz275 = s274.write_zipper();
      {
        let mut rz277 = L0.read_zipper();
        rz277.descend_to(&p276);
        wz275.join_into(&rz277);
      }
      {
        let mut rz278 = L1.read_zipper();
        rz278.descend_to(&p276);
        wz275.join_into(&rz278);
      }
      {
        let mut rz279 = L2.read_zipper();
        rz279.descend_to(&p276);
        wz275.join_into(&rz279);
      }
    }
    let s280 = zp::cat(&s269, &s274);
    let s281 = zp::single(&p276);
    let s282 = zp::wrap(&s281, a1);
    let s283 = zp::sub(&s280, &s282);
    let s284 = zp::unwrap(b1, b"\x01\x01");
    let s285 = zp::inter(&s283, &s284);
    let s286 = zp::take(&s285, 1, 2);
    let p288 = zp::cat_path(a1, &p276);
    let s289 = zp::single(&p288);
    let mut s267 = zp::Space::new();
    {
      let mut wz268 = s267.write_zipper();
      let g287 = { let mut z = s286.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g287 {
        wz268.join_map_into(s289.clone());
      }
    }
    let s292 = zp::take(&s285, 2, 3);
    let mut s290 = zp::Space::new();
    {
      let mut wz291 = s290.write_zipper();
      let g293 = { let mut z = s292.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g293 {
        wz291.join_map_into(s289.clone());
      }
    }
    let s294 = zp::sub(&s267, &s290);
    let mut s259 = zp::Space::new();
    {
      let mut wz260 = s259.write_zipper();
      for h261 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h261);
        let p262 = zp::cat_path(a0, b"\x00");
        let s263 = r12(rt, &p262, a1, &mut *b0, b1);
        wz260.join_map_into(s263);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz260, &s264, &s294);
    }
    let res295 = s259;
    rt.leave();
    res295
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut z308 = L0.read_zipper();
    let mut z309 = L1.read_zipper();
    let mut z310 = L2.read_zipper();
    let mut s296 = zp::Space::new();
    {
      let mut wz297 = s296.write_zipper();
      for h298 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h298);
        let p299 = zp::cat_path(a0, b"\x00");
        let s300 = r9(rt, &p299, a1, &mut *b0);
        wz297.join_map_into(s300);
        b0.ascend_byte();
      }
      for h301 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h301);
        let mut s302 = zp::Space::new();
        {
          let mut wz303 = s302.write_zipper();
          for h304 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h304);
            for h305 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h305);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz303.join_map_into(L5.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let mut s306 = zp::Space::new();
        {
          let mut wz307 = s306.write_zipper();
          z308.descend_to(a1);
          wz307.join_into(&z308);
          z308.ascend((a1).len());
          z309.descend_to(a1);
          wz307.join_into(&z309);
          z309.ascend((a1).len());
          z310.descend_to(a1);
          wz307.join_into(&z310);
          z310.ascend((a1).len());
        }
        let p313 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let mut s311 = zp::Space::new();
        {
          let mut wz312 = s311.write_zipper();
          z308.descend_to(&p313);
          wz312.join_into(&z308);
          z308.ascend((&p313).len());
          z309.descend_to(&p313);
          wz312.join_into(&z309);
          z309.ascend((&p313).len());
          z310.descend_to(&p313);
          wz312.join_into(&z310);
          z310.ascend((&p313).len());
        }
        let s314 = zp::cat(&s306, &s311);
        let s315 = zp::single(&p313);
        let s316 = zp::wrap(&s315, a1);
        let s317 = zp::sub(&s314, &s316);
        zp::cat_into(&mut wz297, &s302, &s317);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p320 = zp::cat_path(a0, b"\x01\x01");
          let mut s318 = zp::Space::new();
          {
            let mut wz319 = s318.write_zipper();
            z308.descend_to(&p320);
            wz319.join_into(&z308);
            z308.ascend((&p320).len());
            z309.descend_to(&p320);
            wz319.join_into(&z309);
            z309.ascend((&p320).len());
            z310.descend_to(&p320);
            wz319.join_into(&z310);
            z310.ascend((&p320).len());
          }
          let s321 = zp::cat(&s306, &s318);
          let s322 = zp::single(&p320);
          let s323 = zp::wrap(&s322, a1);
          let s324 = zp::sub(&s321, &s323);
          wz297.join_map_into(s324);
        }
        b0.ascend_byte();
      }
    }
    let res325 = s296;
    rt.leave();
    res325
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s326 = zp::Space::new();
    {
      let mut wz327 = s326.write_zipper();
      for h328 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h328);
        for h329 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h329);
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            rt.tick();
            wz327.join_map_into(L5.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let mut s330 = zp::Space::new();
    {
      let mut wz331 = s330.write_zipper();
      {
        let mut rz332 = L0.read_zipper();
        rz332.descend_to(a1);
        wz331.join_into(&rz332);
      }
      {
        let mut rz333 = L1.read_zipper();
        rz333.descend_to(a1);
        wz331.join_into(&rz333);
      }
      {
        let mut rz334 = L2.read_zipper();
        rz334.descend_to(a1);
        wz331.join_into(&rz334);
      }
    }
    let p337 = zp::cat_path(a0, b"\x00\x01\x01");
    let mut s335 = zp::Space::new();
    {
      let mut wz336 = s335.write_zipper();
      {
        let mut rz338 = L0.read_zipper();
        rz338.descend_to(&p337);
        wz336.join_into(&rz338);
      }
      {
        let mut rz339 = L1.read_zipper();
        rz339.descend_to(&p337);
        wz336.join_into(&rz339);
      }
      {
        let mut rz340 = L2.read_zipper();
        rz340.descend_to(&p337);
        wz336.join_into(&rz340);
      }
    }
    let s341 = zp::cat(&s330, &s335);
    let s342 = zp::single(&p337);
    let s343 = zp::wrap(&s342, a1);
    let s344 = zp::sub(&s341, &s343);
    let s345 = zp::cat(&s326, &s344);
    let mut s346 = zp::Space::new();
    {
      let mut wz347 = s346.write_zipper();
      for h348 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h348);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz347.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let p351 = zp::cat_path(a0, b"\x01\x01");
    let mut s349 = zp::Space::new();
    {
      let mut wz350 = s349.write_zipper();
      {
        let mut rz352 = L0.read_zipper();
        rz352.descend_to(&p351);
        wz350.join_into(&rz352);
      }
      {
        let mut rz353 = L1.read_zipper();
        rz353.descend_to(&p351);
        wz350.join_into(&rz353);
      }
      {
        let mut rz354 = L2.read_zipper();
        rz354.descend_to(&p351);
        wz350.join_into(&rz354);
      }
    }
    let s355 = zp::cat(&s330, &s349);
    let s356 = zp::single(&p351);
    let s357 = zp::wrap(&s356, a1);
    let s358 = zp::sub(&s355, &s357);
    let s359 = zp::cat(&s346, &s358);
    let mut s360 = s345.clone();
    zp::grow(&mut s360, s359.clone());
    let res361 = s360;
    rt.leave();
    res361
}

fn r10(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z375 = L0.read_zipper();
    let mut z376 = L1.read_zipper();
    let mut z377 = L2.read_zipper();
    let mut z385 = b1.read_zipper();
    let mut s362 = zp::Space::new();
    {
      let mut wz363 = s362.write_zipper();
      for h364 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h364);
        let p365 = zp::cat_path(a0, b"\x00");
        let s366 = r11(rt, &p365, a1, &mut *b0, b1);
        wz363.join_map_into(s366);
        b0.ascend_byte();
      }
      for h367 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h367);
        for h368 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h368);
          let p369 = zp::cat_path(a0, b"\x01\x00");
          let s370 = r13(rt, &p369, a1, &mut *b0, b1);
          wz363.join_map_into(s370);
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let mut s373 = zp::Space::new();
          {
            let mut wz374 = s373.write_zipper();
            z375.descend_to(a1);
            wz374.join_into(&z375);
            z375.ascend((a1).len());
            z376.descend_to(a1);
            wz374.join_into(&z376);
            z376.ascend((a1).len());
            z377.descend_to(a1);
            wz374.join_into(&z377);
            z377.ascend((a1).len());
          }
          let p380 = zp::cat_path(a0, b"\x01\x01");
          let mut s378 = zp::Space::new();
          {
            let mut wz379 = s378.write_zipper();
            z375.descend_to(&p380);
            wz379.join_into(&z375);
            z375.ascend((&p380).len());
            z376.descend_to(&p380);
            wz379.join_into(&z376);
            z376.ascend((&p380).len());
            z377.descend_to(&p380);
            wz379.join_into(&z377);
            z377.ascend((&p380).len());
          }
          let s381 = zp::cat(&s373, &s378);
          let s382 = zp::single(&p380);
          let s383 = zp::wrap(&s382, a1);
          let s384 = zp::sub(&s381, &s383);
          z385.descend_to(b"\x01\x01");
          let s386 = z385.make_map();
          z385.ascend(2);
          let s387 = zp::inter(&s384, &s386);
          let s388 = zp::take(&s387, 2, 3);
          let p390 = zp::cat_path(a1, &p380);
          let s391 = zp::single(&p390);
          let mut s371 = zp::Space::new();
          {
            let mut wz372 = s371.write_zipper();
            let g389 = { let mut z = s388.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g389 {
              wz372.join_map_into(s391.clone());
            }
          }
          let s394 = zp::take(&s387, 3, 4);
          let mut s392 = zp::Space::new();
          {
            let mut wz393 = s392.write_zipper();
            let g395 = { let mut z = s394.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g395 {
              wz393.join_map_into(s391.clone());
            }
          }
          let s396 = zp::sub(&s371, &s392);
          wz363.join_map_into(s396);
        }
        b0.ascend_byte();
      }
    }
    let res397 = s362;
    rt.leave();
    res397
}

fn r11(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s403 = zp::Space::new();
    {
      let mut wz404 = s403.write_zipper();
      for h405 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h405);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz404.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let mut s408 = zp::Space::new();
    {
      let mut wz409 = s408.write_zipper();
      {
        let mut rz410 = L0.read_zipper();
        rz410.descend_to(a1);
        wz409.join_into(&rz410);
      }
      {
        let mut rz411 = L1.read_zipper();
        rz411.descend_to(a1);
        wz409.join_into(&rz411);
      }
      {
        let mut rz412 = L2.read_zipper();
        rz412.descend_to(a1);
        wz409.join_into(&rz412);
      }
    }
    let p415 = zp::cat_path(a0, b"\x01\x01");
    let mut s413 = zp::Space::new();
    {
      let mut wz414 = s413.write_zipper();
      {
        let mut rz416 = L0.read_zipper();
        rz416.descend_to(&p415);
        wz414.join_into(&rz416);
      }
      {
        let mut rz417 = L1.read_zipper();
        rz417.descend_to(&p415);
        wz414.join_into(&rz417);
      }
      {
        let mut rz418 = L2.read_zipper();
        rz418.descend_to(&p415);
        wz414.join_into(&rz418);
      }
    }
    let s419 = zp::cat(&s408, &s413);
    let s420 = zp::single(&p415);
    let s421 = zp::wrap(&s420, a1);
    let s422 = zp::sub(&s419, &s421);
    let s423 = zp::unwrap(b1, b"\x01\x01");
    let s424 = zp::inter(&s422, &s423);
    let s425 = zp::take(&s424, 2, 3);
    let p427 = zp::cat_path(a1, &p415);
    let s428 = zp::single(&p427);
    let mut s406 = zp::Space::new();
    {
      let mut wz407 = s406.write_zipper();
      let g426 = { let mut z = s425.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g426 {
        wz407.join_map_into(s428.clone());
      }
    }
    let s431 = zp::take(&s424, 3, 4);
    let mut s429 = zp::Space::new();
    {
      let mut wz430 = s429.write_zipper();
      let g432 = { let mut z = s431.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g432 {
        wz430.join_map_into(s428.clone());
      }
    }
    let s433 = zp::sub(&s406, &s429);
    let mut s398 = zp::Space::new();
    {
      let mut wz399 = s398.write_zipper();
      for h400 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h400);
        let p401 = zp::cat_path(a0, b"\x00");
        let s402 = r13(rt, &p401, a1, &mut *b0, b1);
        wz399.join_map_into(s402);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz399, &s403, &s433);
    }
    let res434 = s398;
    rt.leave();
    res434
}

fn r12(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s435 = zp::Space::new();
    {
      let mut wz436 = s435.write_zipper();
      for h437 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h437);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz436.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let mut s440 = zp::Space::new();
    {
      let mut wz441 = s440.write_zipper();
      {
        let mut rz442 = L0.read_zipper();
        rz442.descend_to(a1);
        wz441.join_into(&rz442);
      }
      {
        let mut rz443 = L1.read_zipper();
        rz443.descend_to(a1);
        wz441.join_into(&rz443);
      }
      {
        let mut rz444 = L2.read_zipper();
        rz444.descend_to(a1);
        wz441.join_into(&rz444);
      }
    }
    let p447 = zp::cat_path(a0, b"\x01\x01");
    let mut s445 = zp::Space::new();
    {
      let mut wz446 = s445.write_zipper();
      {
        let mut rz448 = L0.read_zipper();
        rz448.descend_to(&p447);
        wz446.join_into(&rz448);
      }
      {
        let mut rz449 = L1.read_zipper();
        rz449.descend_to(&p447);
        wz446.join_into(&rz449);
      }
      {
        let mut rz450 = L2.read_zipper();
        rz450.descend_to(&p447);
        wz446.join_into(&rz450);
      }
    }
    let s451 = zp::cat(&s440, &s445);
    let s452 = zp::single(&p447);
    let s453 = zp::wrap(&s452, a1);
    let s454 = zp::sub(&s451, &s453);
    let s455 = zp::unwrap(b1, b"\x01\x01");
    let s456 = zp::inter(&s454, &s455);
    let s457 = zp::take(&s456, 1, 2);
    let p459 = zp::cat_path(a1, &p447);
    let s460 = zp::single(&p459);
    let mut s438 = zp::Space::new();
    {
      let mut wz439 = s438.write_zipper();
      let g458 = { let mut z = s457.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g458 {
        wz439.join_map_into(s460.clone());
      }
    }
    let s463 = zp::take(&s456, 2, 3);
    let mut s461 = zp::Space::new();
    {
      let mut wz462 = s461.write_zipper();
      let g464 = { let mut z = s463.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g464 {
        wz462.join_map_into(s460.clone());
      }
    }
    let s465 = zp::sub(&s438, &s461);
    let s466 = zp::cat(&s435, &s465);
    let res467 = s466;
    rt.leave();
    res467
}

fn r13(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s468 = zp::Space::new();
    {
      let mut wz469 = s468.write_zipper();
      for h470 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h470);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz469.join_map_into(L5.clone());
        }
        b0.ascend_byte();
      }
    }
    let mut s473 = zp::Space::new();
    {
      let mut wz474 = s473.write_zipper();
      {
        let mut rz475 = L0.read_zipper();
        rz475.descend_to(a1);
        wz474.join_into(&rz475);
      }
      {
        let mut rz476 = L1.read_zipper();
        rz476.descend_to(a1);
        wz474.join_into(&rz476);
      }
      {
        let mut rz477 = L2.read_zipper();
        rz477.descend_to(a1);
        wz474.join_into(&rz477);
      }
    }
    let p480 = zp::cat_path(a0, b"\x01\x01");
    let mut s478 = zp::Space::new();
    {
      let mut wz479 = s478.write_zipper();
      {
        let mut rz481 = L0.read_zipper();
        rz481.descend_to(&p480);
        wz479.join_into(&rz481);
      }
      {
        let mut rz482 = L1.read_zipper();
        rz482.descend_to(&p480);
        wz479.join_into(&rz482);
      }
      {
        let mut rz483 = L2.read_zipper();
        rz483.descend_to(&p480);
        wz479.join_into(&rz483);
      }
    }
    let s484 = zp::cat(&s473, &s478);
    let s485 = zp::single(&p480);
    let s486 = zp::wrap(&s485, a1);
    let s487 = zp::sub(&s484, &s486);
    let s488 = zp::unwrap(b1, b"\x01\x01");
    let s489 = zp::inter(&s487, &s488);
    let s490 = zp::take(&s489, 2, 3);
    let p492 = zp::cat_path(a1, &p480);
    let s493 = zp::single(&p492);
    let mut s471 = zp::Space::new();
    {
      let mut wz472 = s471.write_zipper();
      let g491 = { let mut z = s490.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g491 {
        wz472.join_map_into(s493.clone());
      }
    }
    let s496 = zp::take(&s489, 3, 4);
    let mut s494 = zp::Space::new();
    {
      let mut wz495 = s494.write_zipper();
      let g497 = { let mut z = s496.read_zipper(); !(z.child_mask()).is_empty_mask() };
      if g497 {
        wz495.join_map_into(s493.clone());
      }
    }
    let s498 = zp::sub(&s471, &s494);
    let s499 = zp::cat(&s468, &s498);
    let res500 = s499;
    rt.leave();
    res500
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s24 = zp::Space::new();
    {
      let mut wz25 = s24.write_zipper();
      {
        let mut rz26 = i.m[0].read_zipper();
        rz26.descend_to(b"\x01\x01");
        for h27 in (rz26.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz26.descend_to_byte(h27);
          for h28 in (rz26.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz26.descend_to_byte(h28);
            let s29 = r2(rt, b"\x00\x00", &mut rz26);
            wz25.join_map_into(s29);
            rz26.ascend_byte();
          }
          for h30 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz26.descend_to_byte(h30);
            for h31 in (rz26.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz26.descend_to_byte(h31);
              for h32 in (rz26.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz26.descend_to_byte(h32);
                for h33 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz26.descend_to_byte(h33);
                  for h34 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz26.descend_to_byte(h34);
                    let s35 = r3(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz26);
                    wz25.join_map_into(s35);
                    rz26.ascend_byte();
                  }
                  rz26.ascend_byte();
                }
                rz26.ascend_byte();
              }
              for h36 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz26.descend_to_byte(h36);
                for h37 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz26.descend_to_byte(h37);
                  let s38 = r3(rt, b"\x00\x01\x00\x01\x01", &mut rz26);
                  wz25.join_map_into(s38);
                  rz26.ascend_byte();
                }
                rz26.ascend_byte();
              }
              rz26.ascend_byte();
            }
            for h39 in (rz26.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz26.descend_to_byte(h39);
              let s40 = r3(rt, b"\x00\x01\x01", &mut rz26);
              wz25.join_map_into(s40);
              rz26.ascend_byte();
            }
            rz26.ascend_byte();
          }
          rz26.ascend_byte();
        }
      }
      {
        let mut rz41 = i.m[0].read_zipper();
        rz41.descend_to(b"\x01\x01");
        for h42 in (rz41.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz41.descend_to_byte(h42);
          for h43 in (rz41.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz41.descend_to_byte(h43);
            let s44 = r2(rt, b"\x01\x00", &mut rz41);
            wz25.join_map_into(s44);
            rz41.ascend_byte();
          }
          for h45 in (rz41.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz41.descend_to_byte(h45);
            let s46 = r3(rt, b"\x01\x01", &mut rz41);
            wz25.join_map_into(s46);
            rz41.ascend_byte();
          }
          rz41.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        rz3.descend_to(b"\x01\x01");
        for h4 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          for h5 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            let s6 = r0(rt, b"\x00\x00", &mut rz3, &i.m[0]);
            wz2.join_map_into(s6);
            rz3.ascend_byte();
          }
          for h7 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz3.descend_to_byte(h7);
            for h8 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz3.descend_to_byte(h8);
              for h9 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz3.descend_to_byte(h9);
                for h10 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h10);
                  for h11 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz3.descend_to_byte(h11);
                    let s12 = r1(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz3, &i.m[0]);
                    wz2.join_map_into(s12);
                    rz3.ascend_byte();
                  }
                  rz3.ascend_byte();
                }
                rz3.ascend_byte();
              }
              for h13 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz3.descend_to_byte(h13);
                for h14 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz3.descend_to_byte(h14);
                  let s15 = r1(rt, b"\x00\x01\x00\x01\x01", &mut rz3, &i.m[0]);
                  wz2.join_map_into(s15);
                  rz3.ascend_byte();
                }
                rz3.ascend_byte();
              }
              rz3.ascend_byte();
            }
            for h16 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz3.descend_to_byte(h16);
              let s17 = r1(rt, b"\x00\x01\x01", &mut rz3, &i.m[0]);
              wz2.join_map_into(s17);
              rz3.ascend_byte();
            }
            rz3.ascend_byte();
          }
          rz3.ascend_byte();
        }
      }
      {
        let mut rz18 = i.m[0].read_zipper();
        rz18.descend_to(b"\x01\x01");
        for h19 in (rz18.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz18.descend_to_byte(h19);
          for h20 in (rz18.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz18.descend_to_byte(h20);
            let s21 = r0(rt, b"\x01\x00", &mut rz18, &i.m[0]);
            wz2.join_map_into(s21);
            rz18.ascend_byte();
          }
          for h22 in (rz18.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz18.descend_to_byte(h22);
            let s23 = r1(rt, b"\x01\x01", &mut rz18, &i.m[0]);
            wz2.join_map_into(s23);
            rz18.ascend_byte();
          }
          rz18.ascend_byte();
        }
      }
      {
        let mut rz47 = s24.read_zipper();
        for h48 in (rz47.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz47.descend_to_byte(h48);
          for h49 in (rz47.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz47.descend_to_byte(h49);
            let s50 = r4(rt, b"\x00\x00", &mut rz47, &i.m[0]);
            wz2.join_map_into(s50);
            rz47.ascend_byte();
          }
          for h51 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz47.descend_to_byte(h51);
            for h52 in (rz47.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz47.descend_to_byte(h52);
              for h53 in (rz47.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz47.descend_to_byte(h53);
                for h54 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz47.descend_to_byte(h54);
                  for h55 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz47.descend_to_byte(h55);
                    let s56 = r5(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz47, &i.m[0]);
                    wz2.join_map_into(s56);
                    rz47.ascend_byte();
                  }
                  rz47.ascend_byte();
                }
                rz47.ascend_byte();
              }
              for h57 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz47.descend_to_byte(h57);
                for h58 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz47.descend_to_byte(h58);
                  let s59 = r5(rt, b"\x00\x01\x00\x01\x01", &mut rz47, &i.m[0]);
                  wz2.join_map_into(s59);
                  rz47.ascend_byte();
                }
                rz47.ascend_byte();
              }
              rz47.ascend_byte();
            }
            for h60 in (rz47.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz47.descend_to_byte(h60);
              let s61 = r5(rt, b"\x00\x01\x01", &mut rz47, &i.m[0]);
              wz2.join_map_into(s61);
              rz47.ascend_byte();
            }
            rz47.ascend_byte();
          }
          rz47.ascend_byte();
        }
      }
      {
        let mut rz62 = s24.read_zipper();
        for h63 in (rz62.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz62.descend_to_byte(h63);
          for h64 in (rz62.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz62.descend_to_byte(h64);
            let s65 = r4(rt, b"\x01\x00", &mut rz62, &i.m[0]);
            wz2.join_map_into(s65);
            rz62.ascend_byte();
          }
          for h66 in (rz62.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz62.descend_to_byte(h66);
            let s67 = r5(rt, b"\x01\x01", &mut rz62, &i.m[0]);
            wz2.join_map_into(s67);
            rz62.ascend_byte();
          }
          rz62.ascend_byte();
        }
      }
    }
    let s68 = zp::wrap(&s1, b"\x01\x01");
    s68
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "cb2bfd4f143b4d3b95f0", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
