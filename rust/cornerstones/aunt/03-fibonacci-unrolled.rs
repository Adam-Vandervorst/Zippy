// cornerstone aunt: the aunts of every person in a family (AuntQuery), one routine body over two input spaces
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key 61c639ed78a213b55820
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"people", 7 paths
//   M[1] = S"family", 26 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 2 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut z83 = b1.read_zipper();
    let mut s73 = zp::Space::new();
    {
      let mut wz74 = s73.write_zipper();
      for h75 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h75);
        let p76 = zp::cat_path(a0, b"\x00");
        let s77 = r1(rt, &p76, &mut *b0, b1);
        wz74.join_map_into(s77);
        b0.ascend_byte();
      }
      for h78 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h78);
        let mut s79 = zp::Space::new();
        {
          let mut wz80 = s79.write_zipper();
          for h81 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h81);
            for h82 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h82);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz80.join_map_into(L0.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        z83.descend_to(b"\x01\x00\x01\x01");
        let s84 = z83.make_map();
        z83.ascend(4);
        z83.descend_to(b"\x01\x00\x00\x00\x01\x01");
        let s85 = z83.make_map();
        z83.ascend(6);
        let p86 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let p87 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p86);
        z83.descend_to(&p87);
        let s88 = z83.make_map();
        z83.ascend((&p87).len());
        let s89 = zp::res(&s85, &s88);
        let s90 = r2(rt, &mut s89.read_zipper());
        let s91 = zp::res(&s84, &s90);
        let s92 = r2(rt, &mut s91.read_zipper());
        let s93 = zp::sub(&s92, &s88);
        z83.descend_to(b"\x01\x00\x00\x01\x01");
        let s94 = z83.make_map();
        z83.ascend(5);
        let s95 = zp::inter(&s93, &s94);
        let s96 = zp::wrap(&s95, &p86);
        zp::cat_into(&mut wz74, &s79, &s96);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p97 = zp::cat_path(a0, b"\x01\x01");
          wz74.descend_to(&p97);
          let p98 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p97);
          z83.descend_to(&p98);
          let s99 = z83.make_map();
          z83.ascend((&p98).len());
          let s100 = zp::res(&s85, &s99);
          let s101 = r2(rt, &mut s100.read_zipper());
          let s102 = zp::res(&s84, &s101);
          let s103 = r2(rt, &mut s102.read_zipper());
          let s104 = zp::sub(&s103, &s99);
          let s105 = zp::inter(&s104, &s94);
          wz74.join_map_into(s105);
          wz74.ascend((&p97).len());
        }
        b0.ascend_byte();
      }
    }
    let res106 = s73;
    rt.leave();
    res106
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s107 = zp::Space::new();
    {
      let mut wz108 = s107.write_zipper();
      for h109 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h109);
        for h110 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h110);
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            rt.tick();
            wz108.join_map_into(L0.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let s111 = zp::unwrap(b1, b"\x01\x00\x01\x01");
    let s112 = zp::unwrap(b1, b"\x01\x00\x00\x00\x01\x01");
    let p113 = zp::cat_path(a0, b"\x00\x01\x01");
    let p114 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p113);
    let s115 = zp::unwrap(b1, &p114);
    let s116 = zp::res(&s112, &s115);
    let s117 = r2(rt, &mut s116.read_zipper());
    let s118 = zp::res(&s111, &s117);
    let s119 = r2(rt, &mut s118.read_zipper());
    let s120 = zp::sub(&s119, &s115);
    let s121 = zp::unwrap(b1, b"\x01\x00\x00\x01\x01");
    let s122 = zp::inter(&s120, &s121);
    let s123 = zp::wrap(&s122, &p113);
    let s124 = zp::cat(&s107, &s123);
    let mut s125 = zp::Space::new();
    {
      let mut wz126 = s125.write_zipper();
      for h127 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h127);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz126.join_map_into(L0.clone());
        }
        b0.ascend_byte();
      }
    }
    let p128 = zp::cat_path(a0, b"\x01\x01");
    let p129 = zp::cat_path(b"\x01\x00\x00\x00\x01\x01", &p128);
    let s130 = zp::unwrap(b1, &p129);
    let s131 = zp::res(&s112, &s130);
    let s132 = r2(rt, &mut s131.read_zipper());
    let s133 = zp::res(&s111, &s132);
    let s134 = r2(rt, &mut s133.read_zipper());
    let s135 = zp::sub(&s134, &s130);
    let s136 = zp::inter(&s135, &s121);
    let s137 = zp::wrap(&s136, &p128);
    let s138 = zp::cat(&s125, &s137);
    let mut s139 = s124.clone();
    zp::grow(&mut s139, s138.clone());
    let res140 = s139;
    rt.leave();
    res140
}

fn r2(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s141 = zp::Space::new();
    {
      let mut wz142 = s141.write_zipper();
      for h143 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h143);
        for h144 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h144);
          for h145 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h145);
            let s146 = r3(rt, &mut *b0);
            wz142.join_map_into(s146);
            b0.ascend_byte();
          }
          for h147 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h147);
            for h148 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h148);
              for h149 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h149);
                for h150 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h150);
                  for h151 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h151);
                    wz142.join_into(&*b0);
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              for h152 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h152);
                for h153 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h153);
                  wz142.join_into(&*b0);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h154 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h154);
              wz142.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h155 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h155);
          for h156 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h156);
            let s157 = r3(rt, &mut *b0);
            wz142.join_map_into(s157);
            b0.ascend_byte();
          }
          for h158 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h158);
            wz142.join_into(&*b0);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h159 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h159);
        for h160 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h160);
          for h161 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h161);
            let s162 = r3(rt, &mut *b0);
            wz142.join_map_into(s162);
            b0.ascend_byte();
          }
          for h163 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h163);
            for h164 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h164);
              for h165 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h165);
                for h166 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h166);
                  for h167 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    b0.descend_to_byte(h167);
                    wz142.join_into(&*b0);
                    b0.ascend_byte();
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              for h168 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h168);
                for h169 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h169);
                  wz142.join_into(&*b0);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h170 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h170);
              wz142.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h171 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h171);
          wz142.join_into(&*b0);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res172 = s141;
    rt.leave();
    res172
}

fn r3(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s173 = zp::Space::new();
    {
      let mut wz174 = s173.write_zipper();
      for h175 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h175);
        for h176 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h176);
          for h177 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h177);
            for h178 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h178);
              wz174.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h179 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h179);
          for h180 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h180);
            wz174.join_into(&*b0);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h181 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h181);
        for h182 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h182);
          for h183 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h183);
            for h184 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h184);
              wz174.join_into(&*b0);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h185 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h185);
          wz174.join_into(&*b0);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res186 = s173;
    rt.leave();
    res186
}

pub fn init() { std::sync::LazyLock::force(&L0); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let lz11 = std::cell::OnceCell::<zp::Space>::new();
    let mk12 = |rt: &mut zp::Rt| -> zp::Space {
      let s13 = zp::unwrap(&i.m[1], b"\x01\x00\x01\x01");
      s13
    };
    let lz15 = std::cell::OnceCell::<zp::Space>::new();
    let mk16 = |rt: &mut zp::Rt| -> zp::Space {
      let s17 = zp::unwrap(&i.m[1], b"\x01\x00\x00\x00\x01\x01");
      s17
    };
    let mut z19 = i.m[1].read_zipper();
    let lz26 = std::cell::OnceCell::<zp::Space>::new();
    let mk27 = |rt: &mut zp::Rt| -> zp::Space {
      let s28 = zp::unwrap(&i.m[1], b"\x01\x00\x00\x01\x01");
      s28
    };
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        for h4 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          for h5 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz3.descend_to_byte(h5);
            for h6 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz3.descend_to_byte(h6);
              let s7 = r0(rt, b"\x00\x00\x00", &mut rz3, &i.m[1]);
              wz2.join_map_into(s7);
              rz3.ascend_byte();
            }
            for h8 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz3.descend_to_byte(h8);
              for h9 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz3.descend_to_byte(h9);
                let s10 = r1(rt, b"\x00\x00\x01\x00", &mut rz3, &i.m[1]);
                wz2.join_map_into(s10);
                rz3.ascend_byte();
              }
              if !(rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz2.descend_to(b"\x00\x00\x01\x01");
                if lz11.get().is_none() { let _ = lz11.set(mk12(rt)); }
                let s14 = lz11.get().unwrap();
                if lz15.get().is_none() { let _ = lz15.set(mk16(rt)); }
                let s18 = lz15.get().unwrap();
                z19.descend_to(b"\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01");
                let s20 = z19.make_map();
                z19.ascend(10);
                let s21 = zp::res(s18, &s20);
                let s22 = r2(rt, &mut s21.read_zipper());
                let s23 = zp::res(s14, &s22);
                let s24 = r2(rt, &mut s23.read_zipper());
                let s25 = zp::sub(&s24, &s20);
                if lz26.get().is_none() { let _ = lz26.set(mk27(rt)); }
                let s29 = lz26.get().unwrap();
                let s30 = zp::inter(&s25, s29);
                wz2.join_map_into(s30);
                wz2.ascend(4);
              }
              rz3.ascend_byte();
            }
            rz3.ascend_byte();
          }
          for h31 in (rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz3.descend_to_byte(h31);
            for h32 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz3.descend_to_byte(h32);
              let s33 = r0(rt, b"\x00\x01\x00", &mut rz3, &i.m[1]);
              wz2.join_map_into(s33);
              rz3.ascend_byte();
            }
            if !(rz3.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz2.descend_to(b"\x00\x01\x01");
              if lz11.get().is_none() { let _ = lz11.set(mk12(rt)); }
              let s34 = lz11.get().unwrap();
              if lz15.get().is_none() { let _ = lz15.set(mk16(rt)); }
              let s35 = lz15.get().unwrap();
              z19.descend_to(b"\x01\x00\x00\x00\x01\x01\x00\x01\x01");
              let s36 = z19.make_map();
              z19.ascend(9);
              let s37 = zp::res(s35, &s36);
              let s38 = r2(rt, &mut s37.read_zipper());
              let s39 = zp::res(s34, &s38);
              let s40 = r2(rt, &mut s39.read_zipper());
              let s41 = zp::sub(&s40, &s36);
              if lz26.get().is_none() { let _ = lz26.set(mk27(rt)); }
              let s42 = lz26.get().unwrap();
              let s43 = zp::inter(&s41, s42);
              wz2.join_map_into(s43);
              wz2.ascend(3);
            }
            rz3.ascend_byte();
          }
          rz3.ascend_byte();
        }
      }
      {
        let mut rz44 = i.m[0].read_zipper();
        for h45 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz44.descend_to_byte(h45);
          for h46 in (rz44.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz44.descend_to_byte(h46);
            for h47 in (rz44.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz44.descend_to_byte(h47);
              let s48 = r0(rt, b"\x01\x00\x00", &mut rz44, &i.m[1]);
              wz2.join_map_into(s48);
              rz44.ascend_byte();
            }
            for h49 in (rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz44.descend_to_byte(h49);
              for h50 in (rz44.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz44.descend_to_byte(h50);
                let s51 = r1(rt, b"\x01\x00\x01\x00", &mut rz44, &i.m[1]);
                wz2.join_map_into(s51);
                rz44.ascend_byte();
              }
              if !(rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz2.descend_to(b"\x01\x00\x01\x01");
                if lz11.get().is_none() { let _ = lz11.set(mk12(rt)); }
                let s52 = lz11.get().unwrap();
                if lz15.get().is_none() { let _ = lz15.set(mk16(rt)); }
                let s53 = lz15.get().unwrap();
                z19.descend_to(b"\x01\x00\x00\x00\x01\x01\x01\x00\x01\x01");
                let s54 = z19.make_map();
                z19.ascend(10);
                let s55 = zp::res(s53, &s54);
                let s56 = r2(rt, &mut s55.read_zipper());
                let s57 = zp::res(s52, &s56);
                let s58 = r2(rt, &mut s57.read_zipper());
                let s59 = zp::sub(&s58, &s54);
                if lz26.get().is_none() { let _ = lz26.set(mk27(rt)); }
                let s60 = lz26.get().unwrap();
                let s61 = zp::inter(&s59, s60);
                wz2.join_map_into(s61);
                wz2.ascend(4);
              }
              rz44.ascend_byte();
            }
            rz44.ascend_byte();
          }
          if !(rz44.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz2.descend_to(b"\x01\x01");
            if lz11.get().is_none() { let _ = lz11.set(mk12(rt)); }
            let s62 = lz11.get().unwrap();
            if lz15.get().is_none() { let _ = lz15.set(mk16(rt)); }
            let s63 = lz15.get().unwrap();
            z19.descend_to(b"\x01\x00\x00\x00\x01\x01\x01\x01");
            let s64 = z19.make_map();
            z19.ascend(8);
            let s65 = zp::res(s63, &s64);
            let s66 = r2(rt, &mut s65.read_zipper());
            let s67 = zp::res(s62, &s66);
            let s68 = r2(rt, &mut s67.read_zipper());
            let s69 = zp::sub(&s68, &s64);
            if lz26.get().is_none() { let _ = lz26.set(mk27(rt)); }
            let s70 = lz26.get().unwrap();
            let s71 = zp::inter(&s69, s70);
            wz2.join_map_into(s71);
            wz2.ascend(2);
          }
          rz44.ascend_byte();
        }
      }
    }
    let s72 = zp::wrap(&s1, b"\x00\x00\x00\x00\x01\x01");
    s72
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "61c639ed78a213b55820", init: p0::init, run: p0::run, refs: 0, mens: 2 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
