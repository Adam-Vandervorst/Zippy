// cornerstone puzzle3-full: the 2x2 sliding puzzle's reachable space: an unbounded Fixpoint of union and one expansion
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key f2e2a642fae2074b0883
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 12 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-lenprefix.rs -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x30\x01\x31\x01\x32\x01\x33" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x30\x02\x63\x31\x02\x63\x30\x02\x63\x31" as &[u8], b"\x02\x63\x30\x02\x63\x31\x02\x63\x31\x02\x63\x30" as &[u8], b"\x02\x63\x30\x02\x63\x32\x02\x63\x30\x02\x63\x32" as &[u8], b"\x02\x63\x30\x02\x63\x32\x02\x63\x32\x02\x63\x30" as &[u8], b"\x02\x63\x31\x02\x63\x30\x02\x63\x30\x02\x63\x31" as &[u8], b"\x02\x63\x31\x02\x63\x30\x02\x63\x31\x02\x63\x30" as &[u8], b"\x02\x63\x31\x02\x63\x33\x02\x63\x31\x02\x63\x33" as &[u8], b"\x02\x63\x31\x02\x63\x33\x02\x63\x33\x02\x63\x31" as &[u8], b"\x02\x63\x32\x02\x63\x30\x02\x63\x30\x02\x63\x32" as &[u8], b"\x02\x63\x32\x02\x63\x30\x02\x63\x32\x02\x63\x30" as &[u8], b"\x02\x63\x32\x02\x63\x33\x02\x63\x32\x02\x63\x33" as &[u8], b"\x02\x63\x32\x02\x63\x33\x02\x63\x33\x02\x63\x32" as &[u8], b"\x02\x63\x33\x02\x63\x31\x02\x63\x31\x02\x63\x33" as &[u8], b"\x02\x63\x33\x02\x63\x31\x02\x63\x33\x02\x63\x31" as &[u8], b"\x02\x63\x33\x02\x63\x32\x02\x63\x32\x02\x63\x33" as &[u8], b"\x02\x63\x33\x02\x63\x32\x02\x63\x33\x02\x63\x32" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x30\x02\x63\x30" as &[u8], b"\x02\x63\x31\x02\x63\x31" as &[u8], b"\x02\x63\x32\x02\x63\x32" as &[u8], b"\x02\x63\x33\x02\x63\x33" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x30" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x31" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x32" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x33" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x33\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x30\x01\x5f" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x32\x00" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x31\x01\x5f" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x32\x01\x5f" as &[u8]]));
static L15: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x31\x00" as &[u8]]));
static L16: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x02\x63\x33\x01\x5f" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d69 = b0.path().len();
    rt.enter();
    b1.descend_to(a1);
    let s71 = b1.make_map();
    b1.ascend((a1).len());
    let s72 = zp::res(&s71, &L2);
    let mut z73 = s72.read_zipper();
    let s74 = zp::res(&s71, &L3);
    let mut z75 = s74.read_zipper();
    let s76 = zp::res(&s71, &L4);
    let mut z77 = s76.read_zipper();
    let mut s65 = zp::Space::new();
    {
      let mut wz66 = s65.write_zipper();
      for h67 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h67);
        for h68 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h68);
          let s70 = b0.make_map();
          let s78 = r2(rt, b"\x00", &b0.path()[n0..d69], b"\x00", a1, &s70, &mut z73, &mut z75, &mut z77, &mut *b1);
          wz66.join_map_into(s78);
          b0.ascend_byte();
        }
        for h79 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h79);
          for h80 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h80);
            let s81 = b0.make_map();
            let s82 = r2(rt, &b0.path()[d69 + 1..d69 + 3], &b0.path()[n0..d69], b"\x00", a1, &s81, &mut z73, &mut z75, &mut z77, &mut *b1);
            wz66.join_map_into(s82);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h83 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h83);
          for h84 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h84);
            for h85 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h85);
              let s86 = b0.make_map();
              let s87 = r2(rt, &b0.path()[d69 + 1..d69 + 4], &b0.path()[n0..d69], b"\x00", a1, &s86, &mut z73, &mut z75, &mut z77, &mut *b1);
              wz66.join_map_into(s87);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h88 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h88);
        for h89 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h89);
          for h90 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h90);
            let s91 = b0.make_map();
            let s92 = r2(rt, b"\x00", &b0.path()[n0..d69], &b0.path()[d69..d69 + 2], a1, &s91, &mut z73, &mut z75, &mut z77, &mut *b1);
            wz66.join_map_into(s92);
            b0.ascend_byte();
          }
          for h93 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h93);
            for h94 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h94);
              let s95 = b0.make_map();
              let s96 = r2(rt, &b0.path()[d69 + 2..d69 + 4], &b0.path()[n0..d69], &b0.path()[d69..d69 + 2], a1, &s95, &mut z73, &mut z75, &mut z77, &mut *b1);
              wz66.join_map_into(s96);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h97 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h97);
            for h98 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h98);
              for h99 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h99);
                let s100 = b0.make_map();
                let s101 = r2(rt, &b0.path()[d69 + 2..d69 + 5], &b0.path()[n0..d69], &b0.path()[d69..d69 + 2], a1, &s100, &mut z73, &mut z75, &mut z77, &mut *b1);
                wz66.join_map_into(s101);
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
      for h102 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h102);
        for h103 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h103);
          for h104 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h104);
            for h105 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h105);
              let s106 = b0.make_map();
              let s107 = r2(rt, b"\x00", &b0.path()[n0..d69], &b0.path()[d69..d69 + 3], a1, &s106, &mut z73, &mut z75, &mut z77, &mut *b1);
              wz66.join_map_into(s107);
              b0.ascend_byte();
            }
            for h108 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h108);
              for h109 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h109);
                let s110 = b0.make_map();
                let s111 = r2(rt, &b0.path()[d69 + 3..d69 + 5], &b0.path()[n0..d69], &b0.path()[d69..d69 + 3], a1, &s110, &mut z73, &mut z75, &mut z77, &mut *b1);
                wz66.join_map_into(s111);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h112 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h112);
              for h113 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h113);
                for h114 in (b0.child_mask()).iter() {
                  rt.tick();
                  b0.descend_to_byte(h114);
                  let s115 = b0.make_map();
                  let s116 = r2(rt, &b0.path()[d69 + 3..d69 + 6], &b0.path()[n0..d69], &b0.path()[d69..d69 + 3], a1, &s115, &mut z73, &mut z75, &mut z77, &mut *b1);
                  wz66.join_map_into(s116);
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
    let res117 = s65;
    rt.leave();
    res117
}

fn r1(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d132 = b0.path().len();
    rt.enter();
    let mut s118 = zp::Space::new();
    {
      let mut wz119 = s118.write_zipper();
      for h120 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h120);
        let p121 = zp::cat_path(a0, b"\x00");
        wz119.descend_to(&p121);
        let mut s122 = zp::Space::new();
        {
          let mut wz123 = s122.write_zipper();
          for h124 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h124);
            for h125 in (b0.child_mask()).iter() {
              rt.tick();
              let hp126 = [h125];
              let p127 = [0x01, h125];
              wz123.descend_to(&p127);
              wz123.set_val(());
              wz123.ascend(2);
            }
            b0.ascend_byte();
          }
          for h128 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h128);
            for h129 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h129);
              let hp131 = [h129];
              for h130 in (b0.child_mask()).iter() {
                rt.tick();
                let hp133 = [h130];
                let p134 = [0x02, h129, h130];
                wz123.descend_to(&p134);
                wz123.set_val(());
                wz123.ascend(3);
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz123.join_map_into(L2.clone());
          }
        }
        let s135 = zp::raf(&L5, &s122);
        wz119.join_map_into(s135);
        wz119.join_into(&*b0);
        wz119.ascend((&p121).len());
        b0.ascend_byte();
      }
      for h136 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h136);
        for h137 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h137);
          let hp138 = [h137];
          let p139 = zp::cat_path(a0, &b0.path()[d132..d132 + 2]);
          wz119.descend_to(&p139);
          let mut s140 = zp::Space::new();
          {
            let mut wz141 = s140.write_zipper();
            for h142 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h142);
              for h143 in (b0.child_mask()).iter() {
                rt.tick();
                let hp144 = [h143];
                let p145 = [0x01, h143];
                wz141.descend_to(&p145);
                wz141.set_val(());
                wz141.ascend(2);
              }
              b0.ascend_byte();
            }
            for h146 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h146);
              for h147 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h147);
                let hp149 = [h147];
                for h148 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp150 = [h148];
                  let p151 = [0x02, h147, h148];
                  wz141.descend_to(&p151);
                  wz141.set_val(());
                  wz141.ascend(3);
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz141.join_map_into(L2.clone());
            }
          }
          let s152 = zp::raf(&L5, &s140);
          wz119.join_map_into(s152);
          wz119.join_into(&*b0);
          wz119.ascend((&p139).len());
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h153 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h153);
        for h154 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h154);
          let hp156 = [h154];
          for h155 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h155);
            let hp157 = [h155];
            let p158 = zp::cat_path(a0, &b0.path()[d132..d132 + 3]);
            wz119.descend_to(&p158);
            let mut s159 = zp::Space::new();
            {
              let mut wz160 = s159.write_zipper();
              for h161 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h161);
                for h162 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp163 = [h162];
                  let p164 = [0x01, h162];
                  wz160.descend_to(&p164);
                  wz160.set_val(());
                  wz160.ascend(2);
                }
                b0.ascend_byte();
              }
              for h165 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h165);
                for h166 in (b0.child_mask()).iter() {
                  rt.tick();
                  b0.descend_to_byte(h166);
                  let hp168 = [h166];
                  for h167 in (b0.child_mask()).iter() {
                    rt.tick();
                    let hp169 = [h167];
                    let p170 = [0x02, h166, h167];
                    wz160.descend_to(&p170);
                    wz160.set_val(());
                    wz160.ascend(3);
                  }
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                wz160.join_map_into(L2.clone());
              }
            }
            let s171 = zp::raf(&L5, &s159);
            wz119.join_map_into(s171);
            wz119.join_into(&*b0);
            wz119.ascend((&p158).len());
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res172 = s118;
    rt.leave();
    res172
}

fn r2(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>, b2: &mut zp::Rz<'_>, b3: &mut zp::Rz<'_>, b4: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let s179 = zp::single(a3);
    let s180 = zp::inter(&s179, &L6);
    let s185 = zp::unwrap(&s180, b"\x02");
    let s186 = zp::tails_union(&s185);
    let mut s182 = zp::Space::new();
    {
      let mut wz183 = s182.write_zipper();
      {
        let mut rz184 = s180.read_zipper();
        rz184.descend_to(b"\x01");
        wz183.join_into(&rz184);
      }
      wz183.join_map_into(s186);
    }
    let s187 = zp::tails_union(&s182);
    let mut s177 = zp::Space::new();
    {
      let mut wz178 = s177.write_zipper();
      {
        let mut rz181 = s180.read_zipper();
        rz181.descend_to(b"\x00");
        wz178.join_into(&rz181);
      }
      wz178.join_map_into(s187);
    }
    let p190 = zp::cat_path(a1, a2);
    let p191 = zp::cat_path(&p190, a0);
    let s192 = zp::single(&p191);
    let mut s188 = zp::Space::new();
    {
      let mut wz189 = s188.write_zipper();
      {
        let mut rz193 = s192.read_zipper();
        for h194 in (rz193.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz193.descend_to_byte(h194);
          let s195 = r3(rt, 0, &mut rz193);
          wz189.join_map_into(s195);
          rz193.ascend_byte();
        }
      }
      {
        let mut rz196 = s192.read_zipper();
        for h197 in (rz196.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz196.descend_to_byte(h197);
          for h198 in (rz196.child_mask()).iter() {
            rt.tick();
            rz196.descend_to_byte(h198);
            let s199 = r3(rt, 0, &mut rz196);
            wz189.join_map_into(s199);
            rz196.ascend_byte();
          }
          rz196.ascend_byte();
        }
      }
      {
        let mut rz200 = s192.read_zipper();
        for h201 in (rz200.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz200.descend_to_byte(h201);
          for h202 in (rz200.child_mask()).iter() {
            rt.tick();
            rz200.descend_to_byte(h202);
            for h203 in (rz200.child_mask()).iter() {
              rt.tick();
              rz200.descend_to_byte(h203);
              let s204 = r3(rt, 0, &mut rz200);
              wz189.join_map_into(s204);
              rz200.ascend_byte();
            }
            rz200.ascend_byte();
          }
          rz200.ascend_byte();
        }
      }
    }
    let s205 = zp::cat(&s177, &s188);
    let s208 = zp::inter(&s179, &L7);
    let s213 = zp::unwrap(&s208, b"\x02");
    let s214 = zp::tails_union(&s213);
    let mut s210 = zp::Space::new();
    {
      let mut wz211 = s210.write_zipper();
      {
        let mut rz212 = s208.read_zipper();
        rz212.descend_to(b"\x01");
        wz211.join_into(&rz212);
      }
      wz211.join_map_into(s214);
    }
    let s215 = zp::tails_union(&s210);
    let mut s206 = zp::Space::new();
    {
      let mut wz207 = s206.write_zipper();
      {
        let mut rz209 = s208.read_zipper();
        rz209.descend_to(b"\x00");
        wz207.join_into(&rz209);
      }
      wz207.join_map_into(s215);
    }
    let mut s216 = zp::Space::new();
    {
      let mut wz217 = s216.write_zipper();
      {
        let mut rz218 = s192.read_zipper();
        for h219 in (rz218.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz218.descend_to_byte(h219);
          let s220 = r4(rt, 0, &mut rz218);
          wz217.join_map_into(s220);
          rz218.ascend_byte();
        }
      }
      {
        let mut rz221 = s192.read_zipper();
        for h222 in (rz221.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz221.descend_to_byte(h222);
          for h223 in (rz221.child_mask()).iter() {
            rt.tick();
            rz221.descend_to_byte(h223);
            let s224 = r4(rt, 0, &mut rz221);
            wz217.join_map_into(s224);
            rz221.ascend_byte();
          }
          rz221.ascend_byte();
        }
      }
      {
        let mut rz225 = s192.read_zipper();
        for h226 in (rz225.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz225.descend_to_byte(h226);
          for h227 in (rz225.child_mask()).iter() {
            rt.tick();
            rz225.descend_to_byte(h227);
            for h228 in (rz225.child_mask()).iter() {
              rt.tick();
              rz225.descend_to_byte(h228);
              let s229 = r4(rt, 0, &mut rz225);
              wz217.join_map_into(s229);
              rz225.ascend_byte();
            }
            rz225.ascend_byte();
          }
          rz225.ascend_byte();
        }
      }
    }
    let s230 = zp::cat(&s206, &s216);
    let s233 = zp::inter(&s179, &L8);
    let s238 = zp::unwrap(&s233, b"\x02");
    let s239 = zp::tails_union(&s238);
    let mut s235 = zp::Space::new();
    {
      let mut wz236 = s235.write_zipper();
      {
        let mut rz237 = s233.read_zipper();
        rz237.descend_to(b"\x01");
        wz236.join_into(&rz237);
      }
      wz236.join_map_into(s239);
    }
    let s240 = zp::tails_union(&s235);
    let mut s231 = zp::Space::new();
    {
      let mut wz232 = s231.write_zipper();
      {
        let mut rz234 = s233.read_zipper();
        rz234.descend_to(b"\x00");
        wz232.join_into(&rz234);
      }
      wz232.join_map_into(s240);
    }
    let mut s241 = zp::Space::new();
    {
      let mut wz242 = s241.write_zipper();
      {
        let mut rz243 = s192.read_zipper();
        for h244 in (rz243.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz243.descend_to_byte(h244);
          let s245 = r5(rt, 0, &mut rz243);
          wz242.join_map_into(s245);
          rz243.ascend_byte();
        }
      }
      {
        let mut rz246 = s192.read_zipper();
        for h247 in (rz246.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz246.descend_to_byte(h247);
          for h248 in (rz246.child_mask()).iter() {
            rt.tick();
            rz246.descend_to_byte(h248);
            let s249 = r5(rt, 0, &mut rz246);
            wz242.join_map_into(s249);
            rz246.ascend_byte();
          }
          rz246.ascend_byte();
        }
      }
      {
        let mut rz250 = s192.read_zipper();
        for h251 in (rz250.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz250.descend_to_byte(h251);
          for h252 in (rz250.child_mask()).iter() {
            rt.tick();
            rz250.descend_to_byte(h252);
            for h253 in (rz250.child_mask()).iter() {
              rt.tick();
              rz250.descend_to_byte(h253);
              let s254 = r5(rt, 0, &mut rz250);
              wz242.join_map_into(s254);
              rz250.ascend_byte();
            }
            rz250.ascend_byte();
          }
          rz250.ascend_byte();
        }
      }
    }
    let s255 = zp::cat(&s231, &s241);
    let s258 = zp::inter(&s179, &L9);
    let s263 = zp::unwrap(&s258, b"\x02");
    let s264 = zp::tails_union(&s263);
    let mut s260 = zp::Space::new();
    {
      let mut wz261 = s260.write_zipper();
      {
        let mut rz262 = s258.read_zipper();
        rz262.descend_to(b"\x01");
        wz261.join_into(&rz262);
      }
      wz261.join_map_into(s264);
    }
    let s265 = zp::tails_union(&s260);
    let mut s256 = zp::Space::new();
    {
      let mut wz257 = s256.write_zipper();
      {
        let mut rz259 = s258.read_zipper();
        rz259.descend_to(b"\x00");
        wz257.join_into(&rz259);
      }
      wz257.join_map_into(s265);
    }
    let mut s266 = zp::Space::new();
    {
      let mut wz267 = s266.write_zipper();
      {
        let mut rz268 = s192.read_zipper();
        for h269 in (rz268.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz268.descend_to_byte(h269);
          let s270 = r6(rt, 0, &mut rz268);
          wz267.join_map_into(s270);
          rz268.ascend_byte();
        }
      }
      {
        let mut rz271 = s192.read_zipper();
        for h272 in (rz271.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz271.descend_to_byte(h272);
          for h273 in (rz271.child_mask()).iter() {
            rt.tick();
            rz271.descend_to_byte(h273);
            let s274 = r6(rt, 0, &mut rz271);
            wz267.join_map_into(s274);
            rz271.ascend_byte();
          }
          rz271.ascend_byte();
        }
      }
      {
        let mut rz275 = s192.read_zipper();
        for h276 in (rz275.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz275.descend_to_byte(h276);
          for h277 in (rz275.child_mask()).iter() {
            rt.tick();
            rz275.descend_to_byte(h277);
            for h278 in (rz275.child_mask()).iter() {
              rt.tick();
              rz275.descend_to_byte(h278);
              let s279 = r6(rt, 0, &mut rz275);
              wz267.join_map_into(s279);
              rz275.ascend_byte();
            }
            rz275.ascend_byte();
          }
          rz275.ascend_byte();
        }
      }
    }
    let s280 = zp::cat(&s256, &s266);
    let mut s281 = s205.clone();
    zp::grow(&mut s281, s230.clone());
    zp::grow(&mut s281, s255.clone());
    zp::grow(&mut s281, s280.clone());
    let mut s175 = zp::Space::new();
    {
      let mut wz176 = s175.write_zipper();
      {
        let mut rz282 = s281.read_zipper();
        for h283 in (rz282.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz282.descend_to_byte(h283);
          let s284 = rz282.make_map();
          let s285 = r7(rt, b"\x00", a3, &s284, &mut *b1, &mut *b2, &mut *b3);
          wz176.join_map_into(s285);
          rz282.ascend_byte();
        }
      }
      {
        let mut rz286 = s281.read_zipper();
        for h287 in (rz286.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz286.descend_to_byte(h287);
          for h288 in (rz286.child_mask()).iter() {
            rt.tick();
            rz286.descend_to_byte(h288);
            let s289 = rz286.make_map();
            let s290 = r7(rt, &rz286.path()[0..2], a3, &s289, &mut *b1, &mut *b2, &mut *b3);
            wz176.join_map_into(s290);
            rz286.ascend_byte();
          }
          rz286.ascend_byte();
        }
      }
      {
        let mut rz291 = s281.read_zipper();
        for h292 in (rz291.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz291.descend_to_byte(h292);
          for h293 in (rz291.child_mask()).iter() {
            rt.tick();
            rz291.descend_to_byte(h293);
            for h294 in (rz291.child_mask()).iter() {
              rt.tick();
              rz291.descend_to_byte(h294);
              let s295 = rz291.make_map();
              let s296 = r7(rt, &rz291.path()[0..3], a3, &s295, &mut *b1, &mut *b2, &mut *b3);
              wz176.join_map_into(s296);
              rz291.ascend_byte();
            }
            rz291.ascend_byte();
          }
          rz291.ascend_byte();
        }
      }
    }
    let mut s173 = zp::Space::new();
    {
      let mut wz174 = s173.write_zipper();
      {
        let mut rz297 = s175.read_zipper();
        for h298 in (rz297.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz297.descend_to_byte(h298);
          let s299 = rz297.make_map();
          let s300 = r8(rt, b"\x00", a3, &s299, &mut *b4);
          wz174.join_map_into(s300);
          rz297.ascend_byte();
        }
      }
      {
        let mut rz301 = s175.read_zipper();
        for h302 in (rz301.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz301.descend_to_byte(h302);
          for h303 in (rz301.child_mask()).iter() {
            rt.tick();
            rz301.descend_to_byte(h303);
            let s304 = rz301.make_map();
            let s305 = r8(rt, &rz301.path()[0..2], a3, &s304, &mut *b4);
            wz174.join_map_into(s305);
            rz301.ascend_byte();
          }
          rz301.ascend_byte();
        }
      }
      {
        let mut rz306 = s175.read_zipper();
        for h307 in (rz306.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz306.descend_to_byte(h307);
          for h308 in (rz306.child_mask()).iter() {
            rt.tick();
            rz306.descend_to_byte(h308);
            for h309 in (rz306.child_mask()).iter() {
              rt.tick();
              rz306.descend_to_byte(h309);
              let s310 = rz306.make_map();
              let s311 = r8(rt, &rz306.path()[0..3], a3, &s310, &mut *b4);
              wz174.join_map_into(s311);
              rz306.ascend_byte();
            }
            rz306.ascend_byte();
          }
          rz306.ascend_byte();
        }
      }
    }
    let res312 = s173;
    rt.leave();
    res312
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d325 = b0.path().len();
    rt.enter();
    let p333 = zp::path(&b0.path()[n0..d325]);
    let p334 = zp::path(&b0.path()[n0..d325]);
    let lz329 = std::cell::OnceCell::<zp::Space>::new();
    let mk330 = |rt: &mut zp::Rt| -> zp::Space {
      let p335 = zp::cat_path(b"\x02\x63\x31", &p334);
      let mut s331 = zp::Space::new();
      {
        let mut wz332 = s331.write_zipper();
        wz332.descend_to(&p335);
        wz332.set_val(());
        wz332.ascend((&p335).len());
        wz332.join_map_into(L11.clone());
      }
      s331
    };
    let mut s313 = zp::Space::new();
    {
      let mut wz314 = s313.write_zipper();
      for h315 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h315);
        for h316 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h316);
          for h317 in (b0.child_mask()).iter() {
            rt.tick();
            let hp318 = [h317];
            let p319 = [0x01, h317];
            let p320 = [0x02, 0x63, 0x33, 0x01, h317];
            wz314.descend_to(&p320);
            wz314.set_val(());
            wz314.ascend(5);
          }
          b0.ascend_byte();
        }
        for h321 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h321);
          for h322 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h322);
            let hp324 = [h322];
            for h323 in (b0.child_mask()).iter() {
              rt.tick();
              let hp326 = [h323];
              let p327 = [0x02, h322, h323];
              let p328 = [0x02, 0x63, 0x33, 0x02, h322, h323];
              wz314.descend_to(&p328);
              wz314.set_val(());
              wz314.ascend(6);
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz314.join_map_into(L10.clone());
        }
        if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
        let s336 = lz329.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz314.join_map_into(s336.clone());
          wz314.join_map_into(L12.clone());
        }
        b0.ascend_byte();
      }
      for h337 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h337);
        for h338 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h338);
          for h339 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h339);
            for h340 in (b0.child_mask()).iter() {
              rt.tick();
              let hp341 = [h340];
              let p342 = [0x01, h340];
              let p343 = [0x02, 0x63, 0x33, 0x01, h340];
              wz314.descend_to(&p343);
              wz314.set_val(());
              wz314.ascend(5);
            }
            b0.ascend_byte();
          }
          for h344 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h344);
            for h345 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h345);
              let hp347 = [h345];
              for h346 in (b0.child_mask()).iter() {
                rt.tick();
                let hp348 = [h346];
                let p349 = [0x02, h345, h346];
                let p350 = [0x02, 0x63, 0x33, 0x02, h345, h346];
                wz314.descend_to(&p350);
                wz314.set_val(());
                wz314.ascend(6);
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz314.join_map_into(L10.clone());
          }
          let hp351 = [h338];
          if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
          let s353 = lz329.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p352 = [0x02, 0x63, 0x32, 0x01, h338];
            wz314.descend_to(&p352);
            wz314.set_val(());
            wz314.ascend(5);
            wz314.join_map_into(s353.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h354 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h354);
        for h355 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h355);
          let hp369 = [h355];
          for h356 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h356);
            for h357 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h357);
              for h358 in (b0.child_mask()).iter() {
                rt.tick();
                let hp359 = [h358];
                let p360 = [0x01, h358];
                let p361 = [0x02, 0x63, 0x33, 0x01, h358];
                wz314.descend_to(&p361);
                wz314.set_val(());
                wz314.ascend(5);
              }
              b0.ascend_byte();
            }
            for h362 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h362);
              for h363 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h363);
                let hp365 = [h363];
                for h364 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp366 = [h364];
                  let p367 = [0x02, h363, h364];
                  let p368 = [0x02, 0x63, 0x33, 0x02, h363, h364];
                  wz314.descend_to(&p368);
                  wz314.set_val(());
                  wz314.ascend(6);
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz314.join_map_into(L10.clone());
            }
            let hp370 = [h356];
            if lz329.get().is_none() { let _ = lz329.set(mk330(rt)); }
            let s372 = lz329.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p371 = [0x02, 0x63, 0x32, 0x02, h355, h356];
              wz314.descend_to(&p371);
              wz314.set_val(());
              wz314.ascend(6);
              wz314.join_map_into(s372.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res373 = s313;
    rt.leave();
    res373
}

fn r4(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d386 = b0.path().len();
    rt.enter();
    let p394 = zp::path(&b0.path()[n0..d386]);
    let p395 = zp::path(&b0.path()[n0..d386]);
    let lz390 = std::cell::OnceCell::<zp::Space>::new();
    let mk391 = |rt: &mut zp::Rt| -> zp::Space {
      let p396 = zp::cat_path(b"\x02\x63\x30", &p395);
      let mut s392 = zp::Space::new();
      {
        let mut wz393 = s392.write_zipper();
        wz393.descend_to(&p396);
        wz393.set_val(());
        wz393.ascend((&p396).len());
        wz393.join_map_into(L13.clone());
      }
      s392
    };
    let mut s374 = zp::Space::new();
    {
      let mut wz375 = s374.write_zipper();
      for h376 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h376);
        for h377 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h377);
          for h378 in (b0.child_mask()).iter() {
            rt.tick();
            let hp379 = [h378];
            let p380 = [0x01, h378];
            let p381 = [0x02, 0x63, 0x33, 0x01, h378];
            wz375.descend_to(&p381);
            wz375.set_val(());
            wz375.ascend(5);
          }
          b0.ascend_byte();
        }
        for h382 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h382);
          for h383 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h383);
            let hp385 = [h383];
            for h384 in (b0.child_mask()).iter() {
              rt.tick();
              let hp387 = [h384];
              let p388 = [0x02, h383, h384];
              let p389 = [0x02, 0x63, 0x33, 0x02, h383, h384];
              wz375.descend_to(&p389);
              wz375.set_val(());
              wz375.ascend(6);
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz375.join_map_into(L10.clone());
        }
        if lz390.get().is_none() { let _ = lz390.set(mk391(rt)); }
        let s397 = lz390.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz375.join_map_into(s397.clone());
          wz375.join_map_into(L12.clone());
        }
        b0.ascend_byte();
      }
      for h398 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h398);
        for h399 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h399);
          for h400 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h400);
            for h401 in (b0.child_mask()).iter() {
              rt.tick();
              let hp402 = [h401];
              let p403 = [0x01, h401];
              let p404 = [0x02, 0x63, 0x33, 0x01, h401];
              wz375.descend_to(&p404);
              wz375.set_val(());
              wz375.ascend(5);
            }
            b0.ascend_byte();
          }
          for h405 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h405);
            for h406 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h406);
              let hp408 = [h406];
              for h407 in (b0.child_mask()).iter() {
                rt.tick();
                let hp409 = [h407];
                let p410 = [0x02, h406, h407];
                let p411 = [0x02, 0x63, 0x33, 0x02, h406, h407];
                wz375.descend_to(&p411);
                wz375.set_val(());
                wz375.ascend(6);
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz375.join_map_into(L10.clone());
          }
          let hp412 = [h399];
          if lz390.get().is_none() { let _ = lz390.set(mk391(rt)); }
          let s414 = lz390.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p413 = [0x02, 0x63, 0x32, 0x01, h399];
            wz375.descend_to(&p413);
            wz375.set_val(());
            wz375.ascend(5);
            wz375.join_map_into(s414.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h415 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h415);
        for h416 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h416);
          let hp430 = [h416];
          for h417 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h417);
            for h418 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h418);
              for h419 in (b0.child_mask()).iter() {
                rt.tick();
                let hp420 = [h419];
                let p421 = [0x01, h419];
                let p422 = [0x02, 0x63, 0x33, 0x01, h419];
                wz375.descend_to(&p422);
                wz375.set_val(());
                wz375.ascend(5);
              }
              b0.ascend_byte();
            }
            for h423 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h423);
              for h424 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h424);
                let hp426 = [h424];
                for h425 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp427 = [h425];
                  let p428 = [0x02, h424, h425];
                  let p429 = [0x02, 0x63, 0x33, 0x02, h424, h425];
                  wz375.descend_to(&p429);
                  wz375.set_val(());
                  wz375.ascend(6);
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz375.join_map_into(L10.clone());
            }
            let hp431 = [h417];
            if lz390.get().is_none() { let _ = lz390.set(mk391(rt)); }
            let s433 = lz390.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p432 = [0x02, 0x63, 0x32, 0x02, h416, h417];
              wz375.descend_to(&p432);
              wz375.set_val(());
              wz375.ascend(6);
              wz375.join_map_into(s433.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res434 = s374;
    rt.leave();
    res434
}

fn r5(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d447 = b0.path().len();
    rt.enter();
    let p455 = zp::path(&b0.path()[n0..d447]);
    let p456 = zp::path(&b0.path()[n0..d447]);
    let lz451 = std::cell::OnceCell::<zp::Space>::new();
    let mk452 = |rt: &mut zp::Rt| -> zp::Space {
      let p457 = zp::cat_path(b"\x02\x63\x30", &p456);
      let mut s453 = zp::Space::new();
      {
        let mut wz454 = s453.write_zipper();
        wz454.descend_to(&p457);
        wz454.set_val(());
        wz454.ascend((&p457).len());
        wz454.join_map_into(L14.clone());
      }
      s453
    };
    let mut s435 = zp::Space::new();
    {
      let mut wz436 = s435.write_zipper();
      for h437 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h437);
        for h438 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h438);
          for h439 in (b0.child_mask()).iter() {
            rt.tick();
            let hp440 = [h439];
            let p441 = [0x01, h439];
            let p442 = [0x02, 0x63, 0x33, 0x01, h439];
            wz436.descend_to(&p442);
            wz436.set_val(());
            wz436.ascend(5);
          }
          b0.ascend_byte();
        }
        for h443 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h443);
          for h444 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h444);
            let hp446 = [h444];
            for h445 in (b0.child_mask()).iter() {
              rt.tick();
              let hp448 = [h445];
              let p449 = [0x02, h444, h445];
              let p450 = [0x02, 0x63, 0x33, 0x02, h444, h445];
              wz436.descend_to(&p450);
              wz436.set_val(());
              wz436.ascend(6);
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz436.join_map_into(L10.clone());
        }
        if lz451.get().is_none() { let _ = lz451.set(mk452(rt)); }
        let s458 = lz451.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz436.join_map_into(s458.clone());
          wz436.join_map_into(L15.clone());
        }
        b0.ascend_byte();
      }
      for h459 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h459);
        for h460 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h460);
          for h461 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h461);
            for h462 in (b0.child_mask()).iter() {
              rt.tick();
              let hp463 = [h462];
              let p464 = [0x01, h462];
              let p465 = [0x02, 0x63, 0x33, 0x01, h462];
              wz436.descend_to(&p465);
              wz436.set_val(());
              wz436.ascend(5);
            }
            b0.ascend_byte();
          }
          for h466 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h466);
            for h467 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h467);
              let hp469 = [h467];
              for h468 in (b0.child_mask()).iter() {
                rt.tick();
                let hp470 = [h468];
                let p471 = [0x02, h467, h468];
                let p472 = [0x02, 0x63, 0x33, 0x02, h467, h468];
                wz436.descend_to(&p472);
                wz436.set_val(());
                wz436.ascend(6);
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz436.join_map_into(L10.clone());
          }
          let hp473 = [h460];
          if lz451.get().is_none() { let _ = lz451.set(mk452(rt)); }
          let s475 = lz451.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p474 = [0x02, 0x63, 0x31, 0x01, h460];
            wz436.descend_to(&p474);
            wz436.set_val(());
            wz436.ascend(5);
            wz436.join_map_into(s475.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h476 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h476);
        for h477 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h477);
          let hp491 = [h477];
          for h478 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h478);
            for h479 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h479);
              for h480 in (b0.child_mask()).iter() {
                rt.tick();
                let hp481 = [h480];
                let p482 = [0x01, h480];
                let p483 = [0x02, 0x63, 0x33, 0x01, h480];
                wz436.descend_to(&p483);
                wz436.set_val(());
                wz436.ascend(5);
              }
              b0.ascend_byte();
            }
            for h484 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h484);
              for h485 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h485);
                let hp487 = [h485];
                for h486 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp488 = [h486];
                  let p489 = [0x02, h485, h486];
                  let p490 = [0x02, 0x63, 0x33, 0x02, h485, h486];
                  wz436.descend_to(&p490);
                  wz436.set_val(());
                  wz436.ascend(6);
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz436.join_map_into(L10.clone());
            }
            let hp492 = [h478];
            if lz451.get().is_none() { let _ = lz451.set(mk452(rt)); }
            let s494 = lz451.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p493 = [0x02, 0x63, 0x31, 0x02, h477, h478];
              wz436.descend_to(&p493);
              wz436.set_val(());
              wz436.ascend(6);
              wz436.join_map_into(s494.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res495 = s435;
    rt.leave();
    res495
}

fn r6(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d508 = b0.path().len();
    rt.enter();
    let p516 = zp::path(&b0.path()[n0..d508]);
    let p517 = zp::path(&b0.path()[n0..d508]);
    let lz512 = std::cell::OnceCell::<zp::Space>::new();
    let mk513 = |rt: &mut zp::Rt| -> zp::Space {
      let p518 = zp::cat_path(b"\x02\x63\x30", &p517);
      let mut s514 = zp::Space::new();
      {
        let mut wz515 = s514.write_zipper();
        wz515.descend_to(&p518);
        wz515.set_val(());
        wz515.ascend((&p518).len());
        wz515.join_map_into(L16.clone());
      }
      s514
    };
    let mut s496 = zp::Space::new();
    {
      let mut wz497 = s496.write_zipper();
      for h498 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h498);
        for h499 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h499);
          for h500 in (b0.child_mask()).iter() {
            rt.tick();
            let hp501 = [h500];
            let p502 = [0x01, h500];
            let p503 = [0x02, 0x63, 0x32, 0x01, h500];
            wz497.descend_to(&p503);
            wz497.set_val(());
            wz497.ascend(5);
          }
          b0.ascend_byte();
        }
        for h504 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h504);
          for h505 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h505);
            let hp507 = [h505];
            for h506 in (b0.child_mask()).iter() {
              rt.tick();
              let hp509 = [h506];
              let p510 = [0x02, h505, h506];
              let p511 = [0x02, 0x63, 0x32, 0x02, h505, h506];
              wz497.descend_to(&p511);
              wz497.set_val(());
              wz497.ascend(6);
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz497.join_map_into(L12.clone());
        }
        if lz512.get().is_none() { let _ = lz512.set(mk513(rt)); }
        let s519 = lz512.get().unwrap();
        if !(b0.child_mask()).is_empty_mask() {
          wz497.join_map_into(s519.clone());
          wz497.join_map_into(L15.clone());
        }
        b0.ascend_byte();
      }
      for h520 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h520);
        for h521 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h521);
          for h522 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h522);
            for h523 in (b0.child_mask()).iter() {
              rt.tick();
              let hp524 = [h523];
              let p525 = [0x01, h523];
              let p526 = [0x02, 0x63, 0x32, 0x01, h523];
              wz497.descend_to(&p526);
              wz497.set_val(());
              wz497.ascend(5);
            }
            b0.ascend_byte();
          }
          for h527 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h527);
            for h528 in (b0.child_mask()).iter() {
              rt.tick();
              b0.descend_to_byte(h528);
              let hp530 = [h528];
              for h529 in (b0.child_mask()).iter() {
                rt.tick();
                let hp531 = [h529];
                let p532 = [0x02, h528, h529];
                let p533 = [0x02, 0x63, 0x32, 0x02, h528, h529];
                wz497.descend_to(&p533);
                wz497.set_val(());
                wz497.ascend(6);
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz497.join_map_into(L12.clone());
          }
          let hp534 = [h521];
          if lz512.get().is_none() { let _ = lz512.set(mk513(rt)); }
          let s536 = lz512.get().unwrap();
          if !(b0.child_mask()).is_empty_mask() {
            let p535 = [0x02, 0x63, 0x31, 0x01, h521];
            wz497.descend_to(&p535);
            wz497.set_val(());
            wz497.ascend(5);
            wz497.join_map_into(s536.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h537 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h537);
        for h538 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h538);
          let hp552 = [h538];
          for h539 in (b0.child_mask()).iter() {
            rt.tick();
            b0.descend_to_byte(h539);
            for h540 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h540);
              for h541 in (b0.child_mask()).iter() {
                rt.tick();
                let hp542 = [h541];
                let p543 = [0x01, h541];
                let p544 = [0x02, 0x63, 0x32, 0x01, h541];
                wz497.descend_to(&p544);
                wz497.set_val(());
                wz497.ascend(5);
              }
              b0.ascend_byte();
            }
            for h545 in (b0.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h545);
              for h546 in (b0.child_mask()).iter() {
                rt.tick();
                b0.descend_to_byte(h546);
                let hp548 = [h546];
                for h547 in (b0.child_mask()).iter() {
                  rt.tick();
                  let hp549 = [h547];
                  let p550 = [0x02, h546, h547];
                  let p551 = [0x02, 0x63, 0x32, 0x02, h546, h547];
                  wz497.descend_to(&p551);
                  wz497.set_val(());
                  wz497.ascend(6);
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz497.join_map_into(L12.clone());
            }
            let hp553 = [h539];
            if lz512.get().is_none() { let _ = lz512.set(mk513(rt)); }
            let s555 = lz512.get().unwrap();
            if !(b0.child_mask()).is_empty_mask() {
              let p554 = [0x02, 0x63, 0x31, 0x02, h538, h539];
              wz497.descend_to(&p554);
              wz497.set_val(());
              wz497.ascend(6);
              wz497.join_map_into(s555.clone());
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res556 = s496;
    rt.leave();
    res556
}

fn r7(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>, b2: &mut zp::Rz<'_>, b3: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s557 = zp::Space::new();
    {
      let mut wz558 = s557.write_zipper();
      for h559 in (b1.child_mask()).iter() {
        rt.tick();
        b1.descend_to_byte(h559);
        wz558.descend_to(b"\x00");
        b1.descend_to(a0);
        wz558.join_into(&*b1);
        b1.ascend((a0).len());
        wz558.ascend(1);
        b1.ascend_byte();
      }
      for h560 in (b2.child_mask()).iter() {
        rt.tick();
        b2.descend_to_byte(h560);
        for h561 in (b2.child_mask()).iter() {
          rt.tick();
          b2.descend_to_byte(h561);
          let hp562 = [h561];
          let p563 = [0x01, h561];
          wz558.descend_to(&p563);
          b2.descend_to(a0);
          wz558.join_into(&*b2);
          b2.ascend((a0).len());
          wz558.ascend(2);
          b2.ascend_byte();
        }
        b2.ascend_byte();
      }
      for h564 in (b3.child_mask()).iter() {
        rt.tick();
        b3.descend_to_byte(h564);
        for h565 in (b3.child_mask()).iter() {
          rt.tick();
          b3.descend_to_byte(h565);
          let hp567 = [h565];
          let p568 = [0x02, h565];
          for h566 in (b3.child_mask()).iter() {
            rt.tick();
            b3.descend_to_byte(h566);
            let hp569 = [h566];
            let p570 = [0x02, h565, h566];
            wz558.descend_to(&p570);
            b3.descend_to(a0);
            wz558.join_into(&*b3);
            b3.ascend((a0).len());
            wz558.ascend(3);
            b3.ascend_byte();
          }
          b3.ascend_byte();
        }
        b3.ascend_byte();
      }
    }
    let s571 = zp::cat(&s557, b0);
    let res572 = s571;
    rt.leave();
    res572
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let p575 = zp::cat_path(a1, a0);
    let p576 = zp::cat_path(&p575, a1);
    let lz584 = std::cell::OnceCell::<zp::Space>::new();
    let mk585 = |rt: &mut zp::Rt| -> zp::Space {
      let s586 = zp::unwrap(b0, b"\x02\x63\x31");
      let s587 = zp::unwrap(b0, b"\x02\x63\x32");
      let s588 = zp::cat(&s586, &s587);
      let s589 = zp::unwrap(b0, b"\x02\x63\x33");
      let s590 = zp::cat(&s588, &s589);
      s590
    };
    let lz593 = std::cell::OnceCell::<zp::Space>::new();
    let mk594 = |rt: &mut zp::Rt| -> zp::Space {
      let s595 = zp::unwrap(b0, b"\x02\x63\x30");
      let s596 = zp::unwrap(b0, b"\x02\x63\x32");
      let s597 = zp::cat(&s595, &s596);
      let s598 = zp::unwrap(b0, b"\x02\x63\x33");
      let s599 = zp::cat(&s597, &s598);
      s599
    };
    let lz602 = std::cell::OnceCell::<zp::Space>::new();
    let mk603 = |rt: &mut zp::Rt| -> zp::Space {
      let s604 = zp::unwrap(b0, b"\x02\x63\x30");
      let s605 = zp::unwrap(b0, b"\x02\x63\x31");
      let s606 = zp::cat(&s604, &s605);
      let s607 = zp::unwrap(b0, b"\x02\x63\x33");
      let s608 = zp::cat(&s606, &s607);
      s608
    };
    let lz611 = std::cell::OnceCell::<zp::Space>::new();
    let mk612 = |rt: &mut zp::Rt| -> zp::Space {
      let s613 = zp::unwrap(b0, b"\x02\x63\x30");
      let s614 = zp::unwrap(b0, b"\x02\x63\x31");
      let s615 = zp::cat(&s613, &s614);
      let s616 = zp::unwrap(b0, b"\x02\x63\x32");
      let s617 = zp::cat(&s615, &s616);
      s617
    };
    let mut s573 = zp::Space::new();
    {
      let mut wz574 = s573.write_zipper();
      let g577 = { b1.descend_to(&p576); let t = !(b1.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask(); b1.ascend((&p576).len()); t };
      if g577 {
        rt.tick();
      }
      b1.descend_to(&p576);
      for h578 in (b1.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b1.descend_to_byte(h578);
        for h579 in (b1.child_mask()).iter() {
          rt.tick();
          let hp580 = [h579];
          let p581 = [0x01, h579];
          let s582 = zp::single(&p581);
          let s583 = zp::inter(&s582, &L6);
          if lz584.get().is_none() { let _ = lz584.set(mk585(rt)); }
          let s591 = lz584.get().unwrap();
          zp::cat_into(&mut wz574, &s583, s591);
          let s592 = zp::inter(&s582, &L7);
          if lz593.get().is_none() { let _ = lz593.set(mk594(rt)); }
          let s600 = lz593.get().unwrap();
          zp::cat_into(&mut wz574, &s592, s600);
          let s601 = zp::inter(&s582, &L8);
          if lz602.get().is_none() { let _ = lz602.set(mk603(rt)); }
          let s609 = lz602.get().unwrap();
          zp::cat_into(&mut wz574, &s601, s609);
          let s610 = zp::inter(&s582, &L9);
          if lz611.get().is_none() { let _ = lz611.set(mk612(rt)); }
          let s618 = lz611.get().unwrap();
          zp::cat_into(&mut wz574, &s610, s618);
        }
        b1.ascend_byte();
      }
      b1.ascend((&p576).len());
      b1.descend_to(&p576);
      for h619 in (b1.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b1.descend_to_byte(h619);
        for h620 in (b1.child_mask()).iter() {
          rt.tick();
          b1.descend_to_byte(h620);
          let hp622 = [h620];
          let p623 = [0x02, h620];
          for h621 in (b1.child_mask()).iter() {
            rt.tick();
            let hp624 = [h621];
            let p625 = [0x02, h620, h621];
            let s626 = zp::single(&p625);
            let s627 = zp::inter(&s626, &L6);
            if lz584.get().is_none() { let _ = lz584.set(mk585(rt)); }
            let s628 = lz584.get().unwrap();
            zp::cat_into(&mut wz574, &s627, s628);
            let s629 = zp::inter(&s626, &L7);
            if lz593.get().is_none() { let _ = lz593.set(mk594(rt)); }
            let s630 = lz593.get().unwrap();
            zp::cat_into(&mut wz574, &s629, s630);
            let s631 = zp::inter(&s626, &L8);
            if lz602.get().is_none() { let _ = lz602.set(mk603(rt)); }
            let s632 = lz602.get().unwrap();
            zp::cat_into(&mut wz574, &s631, s632);
            let s633 = zp::inter(&s626, &L9);
            if lz611.get().is_none() { let _ = lz611.set(mk612(rt)); }
            let s634 = lz611.get().unwrap();
            zp::cat_into(&mut wz574, &s633, s634);
          }
          b1.ascend_byte();
        }
        b1.ascend_byte();
      }
      b1.ascend((&p576).len());
    }
    let res635 = s573;
    rt.leave();
    res635
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); std::sync::LazyLock::force(&L15); std::sync::LazyLock::force(&L16); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let lz10 = std::cell::OnceCell::<zp::Space>::new();
    let mk11 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s12 = zp::Space::new();
      {
        let mut wz13 = s12.write_zipper();
        {
          let mut rz14 = L1.read_zipper();
          for h15 in (rz14.child_mask()).iter() {
            rt.tick();
            rz14.descend_to_byte(h15);
            for h16 in (rz14.child_mask()).iter() {
              rt.tick();
              rz14.descend_to_byte(h16);
              let hp18 = [h16];
              let p19 = [0x02, h16];
              for h17 in (rz14.child_mask()).iter() {
                rt.tick();
                rz14.descend_to_byte(h17);
                let hp20 = [h17];
                let p21 = [0x02, h16, h17];
                let s22 = r1(rt, &p21, &mut rz14);
                wz13.join_map_into(s22);
                rz14.ascend_byte();
              }
              rz14.ascend_byte();
            }
            rz14.ascend_byte();
          }
        }
      }
      s12
    };
    let s1 = {
      let mut cur2 = L0.clone();
      let mut delta3 = cur2.clone();
      loop {
        rt.tick();
        let step4 = {
          let mut s5 = zp::Space::new();
          {
            let mut wz6 = s5.write_zipper();
            {
              let mut rz7 = delta3.read_zipper();
              for h8 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz7.descend_to_byte(h8);
                for h9 in (rz7.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h9);
                  if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                  let s23 = lz10.get().unwrap();
                  let s24 = r0(rt, 1, b"\x00", &mut rz7, &mut s23.read_zipper());
                  wz6.join_map_into(s24);
                  rz7.ascend_byte();
                }
                for h25 in (rz7.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h25);
                  for h26 in (rz7.child_mask()).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h26);
                    if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                    let s27 = lz10.get().unwrap();
                    let s28 = r0(rt, 1, b"\x00", &mut rz7, &mut s27.read_zipper());
                    wz6.join_map_into(s28);
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                for h29 in (rz7.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz7.descend_to_byte(h29);
                  for h30 in (rz7.child_mask()).iter() {
                    rt.tick();
                    rz7.descend_to_byte(h30);
                    for h31 in (rz7.child_mask()).iter() {
                      rt.tick();
                      rz7.descend_to_byte(h31);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s32 = lz10.get().unwrap();
                      let s33 = r0(rt, 1, b"\x00", &mut rz7, &mut s32.read_zipper());
                      wz6.join_map_into(s33);
                      rz7.ascend_byte();
                    }
                    rz7.ascend_byte();
                  }
                  rz7.ascend_byte();
                }
                rz7.ascend_byte();
              }
            }
            {
              let mut rz34 = delta3.read_zipper();
              for h35 in (rz34.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz34.descend_to_byte(h35);
                for h36 in (rz34.child_mask()).iter() {
                  rt.tick();
                  rz34.descend_to_byte(h36);
                  for h37 in (rz34.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz34.descend_to_byte(h37);
                    if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                    let s38 = lz10.get().unwrap();
                    let s39 = r0(rt, 2, &zp::path(&rz34.path()[0..2]), &mut rz34, &mut s38.read_zipper());
                    wz6.join_map_into(s39);
                    rz34.ascend_byte();
                  }
                  for h40 in (rz34.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz34.descend_to_byte(h40);
                    for h41 in (rz34.child_mask()).iter() {
                      rt.tick();
                      rz34.descend_to_byte(h41);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s42 = lz10.get().unwrap();
                      let s43 = r0(rt, 2, &zp::path(&rz34.path()[0..2]), &mut rz34, &mut s42.read_zipper());
                      wz6.join_map_into(s43);
                      rz34.ascend_byte();
                    }
                    rz34.ascend_byte();
                  }
                  for h44 in (rz34.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz34.descend_to_byte(h44);
                    for h45 in (rz34.child_mask()).iter() {
                      rt.tick();
                      rz34.descend_to_byte(h45);
                      for h46 in (rz34.child_mask()).iter() {
                        rt.tick();
                        rz34.descend_to_byte(h46);
                        if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                        let s47 = lz10.get().unwrap();
                        let s48 = r0(rt, 2, &zp::path(&rz34.path()[0..2]), &mut rz34, &mut s47.read_zipper());
                        wz6.join_map_into(s48);
                        rz34.ascend_byte();
                      }
                      rz34.ascend_byte();
                    }
                    rz34.ascend_byte();
                  }
                  rz34.ascend_byte();
                }
                rz34.ascend_byte();
              }
            }
            {
              let mut rz49 = delta3.read_zipper();
              for h50 in (rz49.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz49.descend_to_byte(h50);
                for h51 in (rz49.child_mask()).iter() {
                  rt.tick();
                  rz49.descend_to_byte(h51);
                  for h52 in (rz49.child_mask()).iter() {
                    rt.tick();
                    rz49.descend_to_byte(h52);
                    for h53 in (rz49.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz49.descend_to_byte(h53);
                      if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                      let s54 = lz10.get().unwrap();
                      let s55 = r0(rt, 3, &zp::path(&rz49.path()[0..3]), &mut rz49, &mut s54.read_zipper());
                      wz6.join_map_into(s55);
                      rz49.ascend_byte();
                    }
                    for h56 in (rz49.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz49.descend_to_byte(h56);
                      for h57 in (rz49.child_mask()).iter() {
                        rt.tick();
                        rz49.descend_to_byte(h57);
                        if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                        let s58 = lz10.get().unwrap();
                        let s59 = r0(rt, 3, &zp::path(&rz49.path()[0..3]), &mut rz49, &mut s58.read_zipper());
                        wz6.join_map_into(s59);
                        rz49.ascend_byte();
                      }
                      rz49.ascend_byte();
                    }
                    for h60 in (rz49.child_mask() & zp::ByteMask([0x4, 0x0, 0x0, 0x0])).iter() {
                      rt.tick();
                      rz49.descend_to_byte(h60);
                      for h61 in (rz49.child_mask()).iter() {
                        rt.tick();
                        rz49.descend_to_byte(h61);
                        for h62 in (rz49.child_mask()).iter() {
                          rt.tick();
                          rz49.descend_to_byte(h62);
                          if lz10.get().is_none() { let _ = lz10.set(mk11(rt)); }
                          let s63 = lz10.get().unwrap();
                          let s64 = r0(rt, 3, &zp::path(&rz49.path()[0..3]), &mut rz49, &mut s63.read_zipper());
                          wz6.join_map_into(s64);
                          rz49.ascend_byte();
                        }
                        rz49.ascend_byte();
                      }
                      rz49.ascend_byte();
                    }
                    rz49.ascend_byte();
                  }
                  rz49.ascend_byte();
                }
                rz49.ascend_byte();
              }
            }
            wz6.join_map_into(delta3.clone());
          }
          s5
        };
        delta3 = zp::sub(&step4, &cur2);
        if delta3.is_empty() {
          break;
        }
        zp::grow(&mut cur2, delta3.clone());
      }
      cur2
    };
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "f2e2a642fae2074b0883", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
