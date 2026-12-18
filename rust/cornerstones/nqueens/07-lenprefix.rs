// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target lenprefix (bytes dialect), compiled from the optimized graph in 07-lenprefix.graph; program key edc4c68a3499697db459
// constants and literals are in the code; inputs, bound by position from 07-lenprefix.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 07-lenprefix.rs -o 07-lenprefix
// run:   ./07-lenprefix 07-lenprefix.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x31" as &[u8], b"\x01\x32" as &[u8], b"\x01\x33" as &[u8], b"\x01\x34" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x31\x01\x31" as &[u8], b"\x01\x32\x01\x31" as &[u8], b"\x01\x32\x01\x32" as &[u8], b"\x01\x33\x01\x31" as &[u8], b"\x01\x33\x01\x32" as &[u8], b"\x01\x33\x01\x33" as &[u8], b"\x01\x34\x01\x31" as &[u8], b"\x01\x34\x01\x32" as &[u8], b"\x01\x34\x01\x33" as &[u8], b"\x01\x34\x01\x34" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x31\x01\x31\x01\x32" as &[u8], b"\x01\x31\x01\x32\x01\x33" as &[u8], b"\x01\x31\x01\x33\x01\x34" as &[u8], b"\x01\x31\x01\x34\x01\x35" as &[u8], b"\x01\x32\x01\x31\x01\x33" as &[u8], b"\x01\x32\x01\x32\x01\x34" as &[u8], b"\x01\x32\x01\x33\x01\x35" as &[u8], b"\x01\x32\x01\x34\x01\x36" as &[u8], b"\x01\x33\x01\x31\x01\x34" as &[u8], b"\x01\x33\x01\x32\x01\x35" as &[u8], b"\x01\x33\x01\x33\x01\x36" as &[u8], b"\x01\x33\x01\x34\x01\x37" as &[u8], b"\x01\x34\x01\x31\x01\x35" as &[u8], b"\x01\x34\x01\x32\x01\x36" as &[u8], b"\x01\x34\x01\x33\x01\x37" as &[u8], b"\x01\x34\x01\x34\x01\x38" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x31\x01\x31\x01\x30" as &[u8], b"\x01\x32\x01\x31\x01\x31" as &[u8], b"\x01\x32\x01\x32\x01\x30" as &[u8], b"\x01\x33\x01\x31\x01\x32" as &[u8], b"\x01\x33\x01\x32\x01\x31" as &[u8], b"\x01\x33\x01\x33\x01\x30" as &[u8], b"\x01\x34\x01\x31\x01\x33" as &[u8], b"\x01\x34\x01\x32\x01\x32" as &[u8], b"\x01\x34\x01\x33\x01\x31" as &[u8], b"\x01\x34\x01\x34\x01\x30" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    rt.enter();
    let s127 = zp::unwrap(&L1, a2);
    let s128 = zp::cat(&s127, &s127);
    let mut s129 = zp::Space::new();
    {
      let mut wz130 = s129.write_zipper();
      let g131 = { let mut z = s127.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
      if g131 {
        wz130.descend_to(a1);
        wz130.join_map_into(L2.clone());
        wz130.ascend((a1).len());
        let p132 = zp::cat_path(b"\x00", a0);
        wz130.descend_to(&p132);
        wz130.set_val(());
        wz130.ascend((&p132).len());
        let p135 = zp::cat_path(a1, b"\x00");
        let mut s133 = zp::Space::new();
        {
          let mut wz134 = s133.write_zipper();
          {
            let mut rz136 = L3.read_zipper();
            rz136.descend_to(&p135);
            wz134.join_into(&rz136);
          }
          {
            let mut rz137 = L4.read_zipper();
            rz137.descend_to(&p135);
            wz134.join_into(&rz137);
          }
        }
        let p140 = zp::cat_path(a0, b"\x00");
        let mut s138 = zp::Space::new();
        {
          let mut wz139 = s138.write_zipper();
          {
            let mut rz141 = L3.read_zipper();
            rz141.descend_to(&p140);
            wz139.join_into(&rz141);
          }
          {
            let mut rz142 = L4.read_zipper();
            rz142.descend_to(&p140);
            wz139.join_into(&rz142);
          }
        }
        zp::cat_into(&mut wz130, &s133, &s138);
      }
    }
    let s143 = zp::inter(&s129, &s128);
    let mut z153 = L3.read_zipper();
    let mut z154 = L4.read_zipper();
    let mut s144 = zp::Space::new();
    {
      let mut wz145 = s144.write_zipper();
      {
        let mut rz146 = s127.read_zipper();
        for h147 in (rz146.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz146.descend_to_byte(h147);
          for h148 in (rz146.child_mask()).iter() {
            rt.tick();
            wz145.descend_to(a1);
            let hp149 = [h148];
            let p150 = [0x01, h148];
            wz145.descend_to(&p150);
            wz145.set_val(());
            wz145.ascend(2);
            wz145.ascend((a1).len());
            wz145.descend_to(&p150);
            wz145.descend_to(a0);
            wz145.set_val(());
            wz145.ascend((a0).len());
            wz145.ascend(2);
            let mut s151 = zp::Space::new();
            {
              let mut wz152 = s151.write_zipper();
              z153.descend_to(a1);
              z153.descend_to(&p150);
              wz152.join_into(&z153);
              z153.ascend((a1).len() + 2);
              z154.descend_to(a1);
              z154.descend_to(&p150);
              wz152.join_into(&z154);
              z154.ascend((a1).len() + 2);
            }
            let mut s155 = zp::Space::new();
            {
              let mut wz156 = s155.write_zipper();
              z153.descend_to(a0);
              z153.descend_to(&p150);
              wz156.join_into(&z153);
              z153.ascend((a0).len() + 2);
              z154.descend_to(a0);
              z154.descend_to(&p150);
              wz156.join_into(&z154);
              z154.ascend((a0).len() + 2);
            }
            zp::cat_into(&mut wz145, &s151, &s155);
          }
          rz146.ascend_byte();
        }
      }
    }
    let s157 = zp::inter(&s144, &s128);
    let mut s158 = s143.clone();
    zp::grow(&mut s158, s157.clone());
    let res159 = s158;
    rt.leave();
    res159
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d168 = b0.path().len();
    rt.enter();
    let mut z173 = b2.read_zipper();
    let mut z188 = b3.read_zipper();
    let mut s160 = zp::Space::new();
    {
      let mut wz161 = s160.write_zipper();
      for h162 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h162);
        b0.descend_to(b"\x01\x33");
        let s163 = b0.make_map();
        b0.ascend(2);
        let s164 = zp::sub(&L0, &s163);
        let p171 = zp::cat_path(&b0.path()[n0..d168], b"\x00");
        {
          let mut rz165 = s164.read_zipper();
          for h166 in (rz165.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz165.descend_to_byte(h166);
            for h167 in (rz165.child_mask()).iter() {
              rt.tick();
              let hp169 = [h167];
              let p170 = [0x01, h167];
              let p172 = zp::cat_path(&p170, &p171);
              wz161.descend_to(&p172);
              let p174 = [0x01, h167];
              z173.descend_to(&p174);
              wz161.join_into(&z173);
              z173.ascend(2);
              wz161.join_into(&*b0);
              wz161.ascend((&p172).len());
            }
            rz165.ascend_byte();
          }
        }
        let g175 = { let mut z = s164.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
        if g175 {
          let p176 = zp::cat_path(b"\x00", &p171);
          wz161.descend_to(&p176);
          wz161.join_map_into(b1.clone());
          wz161.join_into(&*b0);
          wz161.ascend((&p176).len());
        }
        b0.ascend_byte();
      }
      for h177 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h177);
        for h178 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h178);
          b0.descend_to(b"\x01\x33");
          let s179 = b0.make_map();
          b0.ascend(2);
          let s180 = zp::sub(&L0, &s179);
          let hp186 = [h178];
          {
            let mut rz181 = s180.read_zipper();
            for h182 in (rz181.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz181.descend_to_byte(h182);
              for h183 in (rz181.child_mask()).iter() {
                rt.tick();
                let hp184 = [h183];
                let p185 = [0x01, h183];
                let p187 = zp::cat_path(&p185, &b0.path()[n0..d168 + 2]);
                wz161.descend_to(&p187);
                let p189 = [0x01, h183];
                z188.descend_to(&p189);
                wz161.join_into(&z188);
                z188.ascend(2);
                wz161.join_into(&*b0);
                wz161.ascend((&p187).len());
              }
              rz181.ascend_byte();
            }
          }
          let g190 = { let mut z = s180.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if g190 {
            let p191 = zp::cat_path(b"\x00", &b0.path()[n0..d168 + 2]);
            wz161.descend_to(&p191);
            wz161.join_map_into(b1.clone());
            wz161.join_into(&*b0);
            wz161.ascend((&p191).len());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res192 = s160;
    rt.leave();
    res192
}

fn r2(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space) -> zp::Space {
    let d203 = b0.path().len();
    rt.enter();
    let p204 = zp::cat_path(a1, &b0.path()[n0..d203]);
    let mut z207 = b2.read_zipper();
    let mut z223 = b3.read_zipper();
    let mut s193 = zp::Space::new();
    {
      let mut wz194 = s193.write_zipper();
      for h195 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h195);
        b0.descend_to(b"\x01\x34");
        let s196 = b0.make_map();
        b0.ascend(2);
        let s197 = zp::sub(&L0, &s196);
        let p205 = zp::cat_path(&p204, b"\x00");
        {
          let mut rz198 = s197.read_zipper();
          for h199 in (rz198.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz198.descend_to_byte(h199);
            for h200 in (rz198.child_mask()).iter() {
              rt.tick();
              let hp201 = [h200];
              let p202 = [0x01, h200];
              let p206 = zp::cat_path(&p202, &p205);
              wz194.descend_to(&p206);
              let p208 = [0x01, h200];
              z207.descend_to(&p208);
              wz194.join_into(&z207);
              z207.ascend(2);
              wz194.join_into(&*b0);
              wz194.ascend((&p206).len());
            }
            rz198.ascend_byte();
          }
        }
        let g209 = { let mut z = s197.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
        if g209 {
          let p210 = zp::cat_path(b"\x00", &p205);
          wz194.descend_to(&p210);
          wz194.join_map_into(b1.clone());
          wz194.join_into(&*b0);
          wz194.ascend((&p210).len());
        }
        b0.ascend_byte();
      }
      for h211 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h211);
        for h212 in (b0.child_mask()).iter() {
          rt.tick();
          b0.descend_to_byte(h212);
          b0.descend_to(b"\x01\x34");
          let s213 = b0.make_map();
          b0.ascend(2);
          let s214 = zp::sub(&L0, &s213);
          let hp220 = [h212];
          let p221 = zp::cat_path(&p204, &b0.path()[d203..d203 + 2]);
          {
            let mut rz215 = s214.read_zipper();
            for h216 in (rz215.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz215.descend_to_byte(h216);
              for h217 in (rz215.child_mask()).iter() {
                rt.tick();
                let hp218 = [h217];
                let p219 = [0x01, h217];
                let p222 = zp::cat_path(&p219, &p221);
                wz194.descend_to(&p222);
                let p224 = [0x01, h217];
                z223.descend_to(&p224);
                wz194.join_into(&z223);
                z223.ascend(2);
                wz194.join_into(&*b0);
                wz194.ascend((&p222).len());
              }
              rz215.ascend_byte();
            }
          }
          let g225 = { let mut z = s214.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if g225 {
            let p226 = zp::cat_path(b"\x00", &p221);
            wz194.descend_to(&p226);
            wz194.join_map_into(b1.clone());
            wz194.join_into(&*b0);
            wz194.ascend((&p226).len());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res227 = s193;
    rt.leave();
    res227
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          for h11 in (rz9.child_mask()).iter() {
            rt.tick();
            let hp12 = [h11];
            let p13 = [0x01, h11];
            wz8.descend_to(&p13);
            let s14 = r0(rt, &p13, b"\x01\x31", b"\x01\x34");
            wz8.join_map_into(s14);
            wz8.ascend(2);
          }
          rz9.ascend_byte();
        }
      }
    }
    let lz25 = std::cell::OnceCell::<zp::Space>::new();
    let mk26 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s27 = zp::Space::new();
      {
        let mut wz28 = s27.write_zipper();
        {
          let mut rz29 = L0.read_zipper();
          for h30 in (rz29.child_mask()).iter() {
            rt.tick();
            rz29.descend_to_byte(h30);
            let hp32 = [h30];
            for h31 in (rz29.child_mask()).iter() {
              rt.tick();
              let hp33 = [h31];
              let p34 = [h30, h31];
              wz28.descend_to(&p34);
              let p35 = [0x01, h31];
              let s36 = r0(rt, &p35, b"\x01\x32", b"\x01\x34");
              wz28.join_map_into(s36);
              wz28.ascend(2);
            }
            rz29.ascend_byte();
          }
        }
      }
      s27
    };
    let lz41 = std::cell::OnceCell::<zp::Space>::new();
    let mk42 = |rt: &mut zp::Rt| -> zp::Space {
      let s43 = r0(rt, b"\x00", b"\x01\x32", b"\x01\x34");
      s43
    };
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz15 = s7.read_zipper();
        for h16 in (rz15.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz15.descend_to_byte(h16);
          rz15.descend_to(b"\x01\x32");
          let s17 = rz15.make_map();
          rz15.ascend(2);
          let s18 = zp::sub(&L0, &s17);
          {
            let mut rz19 = s18.read_zipper();
            for h20 in (rz19.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz19.descend_to_byte(h20);
              for h21 in (rz19.child_mask()).iter() {
                rt.tick();
                let hp22 = [h21];
                let p23 = [0x01, h21];
                let p24 = [0x01, h21, 0x00];
                wz6.descend_to(&p24);
                if lz25.get().is_none() { let _ = lz25.set(mk26(rt)); }
                let s37 = lz25.get().unwrap();
                let p38 = [0x01, h21];
                {
                  let mut rz39 = s37.read_zipper();
                  rz39.descend_to(&p38);
                  wz6.join_into(&rz39);
                }
                wz6.join_into(&rz15);
                wz6.ascend(3);
              }
              rz19.ascend_byte();
            }
          }
          let g40 = { let mut z = s18.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
          if lz41.get().is_none() { let _ = lz41.set(mk42(rt)); }
          let s44 = lz41.get().unwrap();
          if g40 {
            wz6.descend_to(b"\x00\x00");
            wz6.join_map_into(s44.clone());
            wz6.join_into(&rz15);
            wz6.ascend(2);
          }
          rz15.ascend_byte();
        }
      }
      {
        let mut rz45 = s7.read_zipper();
        for h46 in (rz45.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz45.descend_to_byte(h46);
          for h47 in (rz45.child_mask()).iter() {
            rt.tick();
            rz45.descend_to_byte(h47);
            rz45.descend_to(b"\x01\x32");
            let s48 = rz45.make_map();
            rz45.ascend(2);
            let s49 = zp::sub(&L0, &s48);
            let hp55 = [h47];
            {
              let mut rz50 = s49.read_zipper();
              for h51 in (rz50.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz50.descend_to_byte(h51);
                for h52 in (rz50.child_mask()).iter() {
                  rt.tick();
                  let hp53 = [h52];
                  let p54 = [0x01, h52];
                  let p56 = [0x01, h52, 0x01, h47];
                  wz6.descend_to(&p56);
                  if lz25.get().is_none() { let _ = lz25.set(mk26(rt)); }
                  let s57 = lz25.get().unwrap();
                  let p58 = [0x01, h52];
                  {
                    let mut rz59 = s57.read_zipper();
                    rz59.descend_to(&p58);
                    wz6.join_into(&rz59);
                  }
                  wz6.join_into(&rz45);
                  wz6.ascend(4);
                }
                rz50.ascend_byte();
              }
            }
            let g60 = { let mut z = s49.read_zipper(); !(z.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() };
            if lz41.get().is_none() { let _ = lz41.set(mk42(rt)); }
            let s62 = lz41.get().unwrap();
            if g60 {
              let p61 = [0x00, 0x01, h47];
              wz6.descend_to(&p61);
              wz6.join_map_into(s62.clone());
              wz6.join_into(&rz45);
              wz6.ascend(3);
            }
            rz45.ascend_byte();
          }
          rz45.ascend_byte();
        }
      }
    }
    let lz65 = std::cell::OnceCell::<zp::Space>::new();
    let mk66 = |rt: &mut zp::Rt| -> zp::Space {
      let s67 = r0(rt, b"\x00", b"\x01\x33", b"\x01\x34");
      s67
    };
    let lz69 = std::cell::OnceCell::<zp::Space>::new();
    let mk70 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s71 = zp::Space::new();
      {
        let mut wz72 = s71.write_zipper();
        {
          let mut rz73 = L0.read_zipper();
          for h74 in (rz73.child_mask()).iter() {
            rt.tick();
            rz73.descend_to_byte(h74);
            let hp76 = [h74];
            for h75 in (rz73.child_mask()).iter() {
              rt.tick();
              let hp77 = [h75];
              let p78 = [h74, h75];
              wz72.descend_to(&p78);
              let p79 = [0x01, h75];
              let s80 = r0(rt, &p79, b"\x01\x33", b"\x01\x34");
              wz72.join_map_into(s80);
              wz72.ascend(2);
            }
            rz73.ascend_byte();
          }
        }
      }
      s71
    };
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz63 = s5.read_zipper();
        for h64 in (rz63.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz63.descend_to_byte(h64);
          if lz65.get().is_none() { let _ = lz65.set(mk66(rt)); }
          let s68 = lz65.get().unwrap();
          if lz69.get().is_none() { let _ = lz69.set(mk70(rt)); }
          let s81 = lz69.get().unwrap();
          let s82 = r1(rt, 0, &mut rz63, s68, s81, s81);
          wz4.join_map_into(s82);
          rz63.ascend_byte();
        }
      }
      {
        let mut rz83 = s5.read_zipper();
        for h84 in (rz83.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz83.descend_to_byte(h84);
          for h85 in (rz83.child_mask()).iter() {
            rt.tick();
            rz83.descend_to_byte(h85);
            if lz65.get().is_none() { let _ = lz65.set(mk66(rt)); }
            let s86 = lz65.get().unwrap();
            if lz69.get().is_none() { let _ = lz69.set(mk70(rt)); }
            let s87 = lz69.get().unwrap();
            let s88 = r1(rt, 0, &mut rz83, s86, s87, s87);
            wz4.join_map_into(s88);
            rz83.ascend_byte();
          }
          rz83.ascend_byte();
        }
      }
    }
    let lz92 = std::cell::OnceCell::<zp::Space>::new();
    let mk93 = |rt: &mut zp::Rt| -> zp::Space {
      let s94 = r0(rt, b"\x00", b"\x01\x34", b"\x01\x34");
      s94
    };
    let lz96 = std::cell::OnceCell::<zp::Space>::new();
    let mk97 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s98 = zp::Space::new();
      {
        let mut wz99 = s98.write_zipper();
        {
          let mut rz100 = L0.read_zipper();
          for h101 in (rz100.child_mask()).iter() {
            rt.tick();
            rz100.descend_to_byte(h101);
            let hp103 = [h101];
            for h102 in (rz100.child_mask()).iter() {
              rt.tick();
              let hp104 = [h102];
              let p105 = [h101, h102];
              wz99.descend_to(&p105);
              let p106 = [0x01, h102];
              let s107 = r0(rt, &p106, b"\x01\x34", b"\x01\x34");
              wz99.join_map_into(s107);
              wz99.ascend(2);
            }
            rz100.ascend_byte();
          }
        }
      }
      s98
    };
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz89 = s3.read_zipper();
        for h90 in (rz89.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz89.descend_to_byte(h90);
          for h91 in (rz89.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz89.descend_to_byte(h91);
            if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
            let s95 = lz92.get().unwrap();
            if lz96.get().is_none() { let _ = lz96.set(mk97(rt)); }
            let s108 = lz96.get().unwrap();
            let s109 = r2(rt, 1, b"\x00", &mut rz89, s95, s108, s108);
            wz2.join_map_into(s109);
            rz89.ascend_byte();
          }
          for h110 in (rz89.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz89.descend_to_byte(h110);
            for h111 in (rz89.child_mask()).iter() {
              rt.tick();
              rz89.descend_to_byte(h111);
              if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
              let s112 = lz92.get().unwrap();
              if lz96.get().is_none() { let _ = lz96.set(mk97(rt)); }
              let s113 = lz96.get().unwrap();
              let s114 = r2(rt, 1, b"\x00", &mut rz89, s112, s113, s113);
              wz2.join_map_into(s114);
              rz89.ascend_byte();
            }
            rz89.ascend_byte();
          }
          rz89.ascend_byte();
        }
      }
      {
        let mut rz115 = s3.read_zipper();
        for h116 in (rz115.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz115.descend_to_byte(h116);
          for h117 in (rz115.child_mask()).iter() {
            rt.tick();
            rz115.descend_to_byte(h117);
            for h118 in (rz115.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz115.descend_to_byte(h118);
              if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
              let s119 = lz92.get().unwrap();
              if lz96.get().is_none() { let _ = lz96.set(mk97(rt)); }
              let s120 = lz96.get().unwrap();
              let s121 = r2(rt, 2, &zp::path(&rz115.path()[0..2]), &mut rz115, s119, s120, s120);
              wz2.join_map_into(s121);
              rz115.ascend_byte();
            }
            for h122 in (rz115.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz115.descend_to_byte(h122);
              for h123 in (rz115.child_mask()).iter() {
                rt.tick();
                rz115.descend_to_byte(h123);
                if lz92.get().is_none() { let _ = lz92.set(mk93(rt)); }
                let s124 = lz92.get().unwrap();
                if lz96.get().is_none() { let _ = lz96.set(mk97(rt)); }
                let s125 = lz96.get().unwrap();
                let s126 = r2(rt, 2, &zp::path(&rz115.path()[0..2]), &mut rz115, s124, s125, s125);
                wz2.join_map_into(s126);
                rz115.ascend_byte();
              }
              rz115.ascend_byte();
            }
            rz115.ascend_byte();
          }
          rz115.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "edc4c68a3499697db459", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
