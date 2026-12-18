// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target fibonacci-unrolled (bits dialect), compiled from the optimized graph in 03-fibonacci-unrolled.graph; program key ebefb72cb4232c104145
// constants and literals are in the code; inputs, bound by position from 03-fibonacci-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 03-fibonacci-unrolled.rs -o 03-fibonacci-unrolled
// run:   ./03-fibonacci-unrolled 03-fibonacci-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x01\x01" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01\x01\x01" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x00\x01\x01\x00\x01\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x00\x01\x01\x00\x01\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x00\x01\x01\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x00\x01\x01\x00\x00\x00\x01\x01" as &[u8], b"\x00\x01\x01\x00\x01\x01\x00\x00\x00\x00\x01\x01" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8]]));

fn r0(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s202 = zp::Space::new();
    {
      let mut wz203 = s202.write_zipper();
      for h204 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h204);
        let mut s205 = zp::Space::new();
        {
          let mut wz206 = s205.write_zipper();
          for h207 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h207);
            for h208 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h208);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz206.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p209 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s210 = r1(rt, &p209, b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
        let s211 = zp::wrap(&s210, &p209);
        zp::cat_into(&mut wz203, &s205, &s211);
        let mut s212 = zp::Space::new();
        {
          let mut wz213 = s212.write_zipper();
          for h214 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h214);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz213.join_map_into(L1.clone());
            }
            b0.ascend_byte();
          }
        }
        let p215 = zp::cat_path(a0, b"\x00\x01\x01");
        let s216 = r1(rt, &p215, b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
        let s217 = zp::wrap(&s216, &p215);
        zp::cat_into(&mut wz203, &s212, &s217);
        b0.ascend_byte();
      }
      for h218 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h218);
        let mut s219 = zp::Space::new();
        {
          let mut wz220 = s219.write_zipper();
          for h221 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h221);
            for h222 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h222);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz220.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p223 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s224 = r1(rt, &p223, b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
        let s225 = zp::wrap(&s224, &p223);
        zp::cat_into(&mut wz203, &s219, &s225);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p226 = zp::cat_path(a0, b"\x01\x01");
          wz203.descend_to(&p226);
          let s227 = r1(rt, &p226, b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
          wz203.join_map_into(s227);
          wz203.ascend((&p226).len());
        }
        b0.ascend_byte();
      }
    }
    let res228 = s202;
    rt.leave();
    res228
}

fn r1(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8]) -> zp::Space {
    rt.enter();
    let s229 = zp::unwrap(&L2, a2);
    let s230 = zp::cat(&s229, &s229);
    let mut z243 = L4.read_zipper();
    let mut z245 = L5.read_zipper();
    let mut s231 = zp::Space::new();
    {
      let mut wz232 = s231.write_zipper();
      {
        let mut rz233 = s229.read_zipper();
        for h234 in (rz233.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz233.descend_to_byte(h234);
          for h235 in (rz233.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz233.descend_to_byte(h235);
            let s236 = r8(rt, b"\x00\x00", a1, a0, &mut rz233);
            wz232.join_map_into(s236);
            rz233.ascend_byte();
          }
          for h237 in (rz233.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz233.descend_to_byte(h237);
            for h238 in (rz233.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz233.descend_to_byte(h238);
              let s239 = r9(rt, b"\x00\x01\x00", a1, a0, &mut rz233);
              wz232.join_map_into(s239);
              rz233.ascend_byte();
            }
            if !(rz233.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz232.descend_to(a1);
              wz232.join_map_into(L3.clone());
              wz232.ascend((a1).len());
              let p240 = zp::cat_path(b"\x00\x01\x01", a0);
              wz232.descend_to(&p240);
              wz232.set_val(());
              wz232.ascend((&p240).len());
              let p244 = zp::cat_path(a1, b"\x00\x01\x01");
              let mut s241 = zp::Space::new();
              {
                let mut wz242 = s241.write_zipper();
                z243.descend_to(&p244);
                wz242.join_into(&z243);
                z243.ascend((&p244).len());
                z245.descend_to(&p244);
                wz242.join_into(&z245);
                z245.ascend((&p244).len());
              }
              let p248 = zp::cat_path(a0, b"\x00\x01\x01");
              let mut s246 = zp::Space::new();
              {
                let mut wz247 = s246.write_zipper();
                z243.descend_to(&p248);
                wz247.join_into(&z243);
                z243.ascend((&p248).len());
                z245.descend_to(&p248);
                wz247.join_into(&z245);
                z245.ascend((&p248).len());
              }
              zp::cat_into(&mut wz232, &s241, &s246);
            }
            rz233.ascend_byte();
          }
          rz233.ascend_byte();
        }
      }
    }
    let s249 = zp::inter(&s231, &s230);
    let mut s250 = zp::Space::new();
    {
      let mut wz251 = s250.write_zipper();
      {
        let mut rz252 = s229.read_zipper();
        for h253 in (rz252.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz252.descend_to_byte(h253);
          for h254 in (rz252.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz252.descend_to_byte(h254);
            let s255 = r8(rt, b"\x01\x00", a1, a0, &mut rz252);
            wz251.join_map_into(s255);
            rz252.ascend_byte();
          }
          if !(rz252.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            wz251.descend_to(a1);
            wz251.join_map_into(L6.clone());
            wz251.ascend((a1).len());
            let p256 = zp::cat_path(b"\x01\x01", a0);
            wz251.descend_to(&p256);
            wz251.set_val(());
            wz251.ascend((&p256).len());
            let p259 = zp::cat_path(a1, b"\x01\x01");
            let mut s257 = zp::Space::new();
            {
              let mut wz258 = s257.write_zipper();
              z243.descend_to(&p259);
              wz258.join_into(&z243);
              z243.ascend((&p259).len());
              z245.descend_to(&p259);
              wz258.join_into(&z245);
              z245.ascend((&p259).len());
            }
            let p262 = zp::cat_path(a0, b"\x01\x01");
            let mut s260 = zp::Space::new();
            {
              let mut wz261 = s260.write_zipper();
              z243.descend_to(&p262);
              wz261.join_into(&z243);
              z243.ascend((&p262).len());
              z245.descend_to(&p262);
              wz261.join_into(&z245);
              z245.ascend((&p262).len());
            }
            zp::cat_into(&mut wz251, &s257, &s260);
          }
          rz252.ascend_byte();
        }
      }
    }
    let s263 = zp::inter(&s250, &s230);
    let mut s264 = s249.clone();
    zp::grow(&mut s264, s263.clone());
    let res265 = s264;
    rt.leave();
    res265
}

fn r2(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s266 = zp::Space::new();
    {
      let mut wz267 = s266.write_zipper();
      for h268 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h268);
        for h269 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h269);
          for h270 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h270);
            for h271 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h271);
              let p272 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s273 = b0.make_map();
              let s274 = r3(rt, &p272, &s273, b1, b2, b3, b4);
              wz267.join_map_into(s274);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h275 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h275);
          for h276 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h276);
            let p277 = zp::cat_path(a0, b"\x00\x01\x01");
            let s278 = b0.make_map();
            let s279 = r3(rt, &p277, &s278, b1, b2, b3, b4);
            wz267.join_map_into(s279);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h280 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h280);
        for h281 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h281);
          for h282 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h282);
            for h283 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h283);
              let p284 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s285 = b0.make_map();
              let s286 = r3(rt, &p284, &s285, b1, b2, b3, b4);
              wz267.join_map_into(s286);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h287 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h287);
          let p288 = zp::cat_path(a0, b"\x01\x01");
          let s289 = b0.make_map();
          let s290 = r3(rt, &p288, &s289, b1, b2, b3, b4);
          wz267.join_map_into(s290);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res291 = s266;
    rt.leave();
    res291
}

fn r3(rt: &mut zp::Rt, a0: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s294 = zp::unwrap(b0, b"\x00\x00\x01\x01");
    let s295 = zp::sub(&L0, &s294);
    let mut s292 = zp::Space::new();
    {
      let mut wz293 = s292.write_zipper();
      {
        let mut rz296 = s295.read_zipper();
        for h297 in (rz296.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz296.descend_to_byte(h297);
          for h298 in (rz296.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz296.descend_to_byte(h298);
            let s299 = r10(rt, b"\x00\x00", a0, &mut rz296, b0);
            wz293.join_map_into(s299);
            rz296.ascend_byte();
          }
          for h300 in (rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz296.descend_to_byte(h300);
            for h301 in (rz296.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz296.descend_to_byte(h301);
              let mut s302 = zp::Space::new();
              {
                let mut wz303 = s302.write_zipper();
                for h304 in (rz296.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz296.descend_to_byte(h304);
                  for h305 in (rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz296.descend_to_byte(h305);
                    if !(rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz303.join_map_into(L1.clone());
                    }
                    rz296.ascend_byte();
                  }
                  rz296.ascend_byte();
                }
              }
              let mut s306 = b1.clone();
              zp::grow(&mut s306, b0.clone());
              let p307 = zp::cat_path(b"\x00\x01\x00\x00\x01\x01", a0);
              let s308 = zp::wrap(&s306, &p307);
              zp::cat_into(&mut wz293, &s302, &s308);
              let mut s309 = zp::Space::new();
              {
                let mut wz310 = s309.write_zipper();
                for h311 in (rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz296.descend_to_byte(h311);
                  if !(rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz310.join_map_into(L1.clone());
                  }
                  rz296.ascend_byte();
                }
              }
              let mut s312 = b2.clone();
              zp::grow(&mut s312, b0.clone());
              let p313 = zp::cat_path(b"\x00\x01\x00\x01\x01", a0);
              let s314 = zp::wrap(&s312, &p313);
              zp::cat_into(&mut wz293, &s309, &s314);
              rz296.ascend_byte();
            }
            if !(rz296.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p315 = zp::cat_path(b"\x00\x01\x01", a0);
              wz293.descend_to(&p315);
              wz293.join_map_into(b3.clone());
              wz293.join_map_into(b0.clone());
              wz293.ascend((&p315).len());
            }
            rz296.ascend_byte();
          }
          rz296.ascend_byte();
        }
      }
      {
        let mut rz316 = s295.read_zipper();
        for h317 in (rz316.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz316.descend_to_byte(h317);
          for h318 in (rz316.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz316.descend_to_byte(h318);
            let s319 = r10(rt, b"\x01\x00", a0, &mut rz316, b0);
            wz293.join_map_into(s319);
            rz316.ascend_byte();
          }
          if !(rz316.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p320 = zp::cat_path(b"\x01\x01", a0);
            wz293.descend_to(&p320);
            wz293.join_map_into(b4.clone());
            wz293.join_map_into(b0.clone());
            wz293.ascend((&p320).len());
          }
          rz316.ascend_byte();
        }
      }
    }
    let res321 = s292;
    rt.leave();
    res321
}

fn r4(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s322 = zp::Space::new();
    {
      let mut wz323 = s322.write_zipper();
      for h324 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h324);
        for h325 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h325);
          for h326 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h326);
            for h327 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h327);
              let p328 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s329 = r5(rt, &p328, &mut *b0, b1, b2, b3, b4);
              wz323.join_map_into(s329);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h330 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h330);
          for h331 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h331);
            let p332 = zp::cat_path(a0, b"\x00\x01\x01");
            let s333 = r5(rt, &p332, &mut *b0, b1, b2, b3, b4);
            wz323.join_map_into(s333);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h334 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h334);
        for h335 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h335);
          for h336 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h336);
            for h337 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h337);
              let p338 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s339 = r5(rt, &p338, &mut *b0, b1, b2, b3, b4);
              wz323.join_map_into(s339);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h340 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h340);
          let p341 = zp::cat_path(a0, b"\x01\x01");
          let s342 = r5(rt, &p341, &mut *b0, b1, b2, b3, b4);
          wz323.join_map_into(s342);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res343 = s322;
    rt.leave();
    res343
}

fn r5(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s344 = zp::Space::new();
    {
      let mut wz345 = s344.write_zipper();
      for h346 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h346);
        for h347 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h347);
          let s348 = r11(rt, b"\x00\x00", a0, &mut *b0, b1, b2, b3, b4);
          wz345.join_map_into(s348);
          b0.ascend_byte();
        }
        for h349 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h349);
          for h350 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h350);
            for h351 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h351);
              for h352 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h352);
                for h353 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h353);
                  let s354 = b0.make_map();
                  let s355 = r12(rt, b"\x00\x01\x00\x00\x01\x01", a0, &s354, b1, b2, b3, b4);
                  wz345.join_map_into(s355);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h356 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h356);
              for h357 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h357);
                let s358 = b0.make_map();
                let s359 = r12(rt, b"\x00\x01\x00\x01\x01", a0, &s358, b1, b2, b3, b4);
                wz345.join_map_into(s359);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h360 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h360);
            let s361 = b0.make_map();
            let s362 = r12(rt, b"\x00\x01\x01", a0, &s361, b1, b2, b3, b4);
            wz345.join_map_into(s362);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h363 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h363);
        for h364 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h364);
          let s365 = r11(rt, b"\x01\x00", a0, &mut *b0, b1, b2, b3, b4);
          wz345.join_map_into(s365);
          b0.ascend_byte();
        }
        for h366 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h366);
          let s367 = b0.make_map();
          let s368 = r12(rt, b"\x01\x01", a0, &s367, b1, b2, b3, b4);
          wz345.join_map_into(s368);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res369 = s344;
    rt.leave();
    res369
}

fn r6(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s370 = zp::Space::new();
    {
      let mut wz371 = s370.write_zipper();
      for h372 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h372);
        for h373 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h373);
          for h374 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h374);
            for h375 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h375);
              let p376 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s377 = r7(rt, &p376, &mut *b0, b1, b2, b3, b4);
              wz371.join_map_into(s377);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h378 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h378);
          for h379 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h379);
            let p380 = zp::cat_path(a0, b"\x00\x01\x01");
            let s381 = r7(rt, &p380, &mut *b0, b1, b2, b3, b4);
            wz371.join_map_into(s381);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h382 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h382);
        for h383 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h383);
          for h384 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h384);
            for h385 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h385);
              let p386 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s387 = r7(rt, &p386, &mut *b0, b1, b2, b3, b4);
              wz371.join_map_into(s387);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h388 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h388);
          let p389 = zp::cat_path(a0, b"\x01\x01");
          let s390 = r7(rt, &p389, &mut *b0, b1, b2, b3, b4);
          wz371.join_map_into(s390);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res391 = s370;
    rt.leave();
    res391
}

fn r7(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s392 = zp::Space::new();
    {
      let mut wz393 = s392.write_zipper();
      for h394 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h394);
        for h395 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h395);
          let s396 = r13(rt, b"\x00\x00", a0, &mut *b0, b1, b2, b3, b4);
          wz393.join_map_into(s396);
          b0.ascend_byte();
        }
        for h397 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h397);
          for h398 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h398);
            for h399 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h399);
              for h400 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h400);
                for h401 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h401);
                  let s402 = r14(rt, b"\x00\x01\x00\x00\x01\x01", a0, &mut *b0, b1, b2, b3, b4);
                  wz393.join_map_into(s402);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h403 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h403);
              for h404 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h404);
                let s405 = r14(rt, b"\x00\x01\x00\x01\x01", a0, &mut *b0, b1, b2, b3, b4);
                wz393.join_map_into(s405);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h406 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h406);
            let s407 = r14(rt, b"\x00\x01\x01", a0, &mut *b0, b1, b2, b3, b4);
            wz393.join_map_into(s407);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h408 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h408);
        for h409 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h409);
          let s410 = r13(rt, b"\x01\x00", a0, &mut *b0, b1, b2, b3, b4);
          wz393.join_map_into(s410);
          b0.ascend_byte();
        }
        for h411 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h411);
          let s412 = r14(rt, b"\x01\x01", a0, &mut *b0, b1, b2, b3, b4);
          wz393.join_map_into(s412);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res413 = s392;
    rt.leave();
    res413
}

fn r8(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut z429 = L4.read_zipper();
    let mut z430 = L5.read_zipper();
    let mut s414 = zp::Space::new();
    {
      let mut wz415 = s414.write_zipper();
      for h416 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h416);
        let p417 = zp::cat_path(a0, b"\x00");
        let s418 = r9(rt, &p417, a1, a2, &mut *b0);
        wz415.join_map_into(s418);
        b0.ascend_byte();
      }
      for h419 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h419);
        let mut s420 = zp::Space::new();
        {
          let mut wz421 = s420.write_zipper();
          for h422 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h422);
            for h423 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h423);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz421.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p426 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let mut s427 = zp::Space::new();
        {
          let mut wz428 = s427.write_zipper();
          z429.descend_to(a1);
          z429.descend_to(&p426);
          wz428.join_into(&z429);
          z429.ascend((a1).len() + (&p426).len());
          z430.descend_to(a1);
          z430.descend_to(&p426);
          wz428.join_into(&z430);
          z430.ascend((a1).len() + (&p426).len());
        }
        let mut s431 = zp::Space::new();
        {
          let mut wz432 = s431.write_zipper();
          z429.descend_to(a2);
          z429.descend_to(&p426);
          wz432.join_into(&z429);
          z429.ascend((a2).len() + (&p426).len());
          z430.descend_to(a2);
          z430.descend_to(&p426);
          wz432.join_into(&z430);
          z430.ascend((a2).len() + (&p426).len());
        }
        let mut s424 = zp::Space::new();
        {
          let mut wz425 = s424.write_zipper();
          wz425.descend_to(a1);
          wz425.descend_to(&p426);
          wz425.set_val(());
          wz425.ascend((&p426).len());
          wz425.ascend((a1).len());
          wz425.descend_to(&p426);
          wz425.descend_to(a2);
          wz425.set_val(());
          wz425.ascend((a2).len());
          wz425.ascend((&p426).len());
          zp::cat_into(&mut wz425, &s427, &s431);
        }
        zp::cat_into(&mut wz415, &s420, &s424);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          wz415.descend_to(a1);
          let p433 = zp::cat_path(a0, b"\x01\x01");
          wz415.descend_to(&p433);
          wz415.set_val(());
          wz415.ascend((&p433).len());
          wz415.ascend((a1).len());
          wz415.descend_to(&p433);
          wz415.descend_to(a2);
          wz415.set_val(());
          wz415.ascend((a2).len());
          wz415.ascend((&p433).len());
          let mut s434 = zp::Space::new();
          {
            let mut wz435 = s434.write_zipper();
            z429.descend_to(a1);
            z429.descend_to(&p433);
            wz435.join_into(&z429);
            z429.ascend((a1).len() + (&p433).len());
            z430.descend_to(a1);
            z430.descend_to(&p433);
            wz435.join_into(&z430);
            z430.ascend((a1).len() + (&p433).len());
          }
          let mut s436 = zp::Space::new();
          {
            let mut wz437 = s436.write_zipper();
            z429.descend_to(a2);
            z429.descend_to(&p433);
            wz437.join_into(&z429);
            z429.ascend((a2).len() + (&p433).len());
            z430.descend_to(a2);
            z430.descend_to(&p433);
            wz437.join_into(&z430);
            z430.ascend((a2).len() + (&p433).len());
          }
          zp::cat_into(&mut wz415, &s434, &s436);
        }
        b0.ascend_byte();
      }
    }
    let res438 = s414;
    rt.leave();
    res438
}

fn r9(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s439 = zp::Space::new();
    {
      let mut wz440 = s439.write_zipper();
      for h441 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h441);
        for h442 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h442);
          if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            rt.tick();
            wz440.join_map_into(L1.clone());
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let p445 = zp::cat_path(a0, b"\x00\x01\x01");
    let mut s446 = zp::Space::new();
    {
      let mut wz447 = s446.write_zipper();
      {
        let mut rz448 = L4.read_zipper();
        rz448.descend_to(a1);
        rz448.descend_to(&p445);
        wz447.join_into(&rz448);
      }
      {
        let mut rz449 = L5.read_zipper();
        rz449.descend_to(a1);
        rz449.descend_to(&p445);
        wz447.join_into(&rz449);
      }
    }
    let mut s450 = zp::Space::new();
    {
      let mut wz451 = s450.write_zipper();
      {
        let mut rz452 = L4.read_zipper();
        rz452.descend_to(a2);
        rz452.descend_to(&p445);
        wz451.join_into(&rz452);
      }
      {
        let mut rz453 = L5.read_zipper();
        rz453.descend_to(a2);
        rz453.descend_to(&p445);
        wz451.join_into(&rz453);
      }
    }
    let mut s443 = zp::Space::new();
    {
      let mut wz444 = s443.write_zipper();
      wz444.descend_to(a1);
      wz444.descend_to(&p445);
      wz444.set_val(());
      wz444.ascend((&p445).len());
      wz444.ascend((a1).len());
      wz444.descend_to(&p445);
      wz444.descend_to(a2);
      wz444.set_val(());
      wz444.ascend((a2).len());
      wz444.ascend((&p445).len());
      zp::cat_into(&mut wz444, &s446, &s450);
    }
    let s454 = zp::cat(&s439, &s443);
    let mut s455 = zp::Space::new();
    {
      let mut wz456 = s455.write_zipper();
      for h457 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h457);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          rt.tick();
          wz456.join_map_into(L1.clone());
        }
        b0.ascend_byte();
      }
    }
    let p460 = zp::cat_path(a0, b"\x01\x01");
    let mut s461 = zp::Space::new();
    {
      let mut wz462 = s461.write_zipper();
      {
        let mut rz463 = L4.read_zipper();
        rz463.descend_to(a1);
        rz463.descend_to(&p460);
        wz462.join_into(&rz463);
      }
      {
        let mut rz464 = L5.read_zipper();
        rz464.descend_to(a1);
        rz464.descend_to(&p460);
        wz462.join_into(&rz464);
      }
    }
    let mut s465 = zp::Space::new();
    {
      let mut wz466 = s465.write_zipper();
      {
        let mut rz467 = L4.read_zipper();
        rz467.descend_to(a2);
        rz467.descend_to(&p460);
        wz466.join_into(&rz467);
      }
      {
        let mut rz468 = L5.read_zipper();
        rz468.descend_to(a2);
        rz468.descend_to(&p460);
        wz466.join_into(&rz468);
      }
    }
    let mut s458 = zp::Space::new();
    {
      let mut wz459 = s458.write_zipper();
      wz459.descend_to(a1);
      wz459.descend_to(&p460);
      wz459.set_val(());
      wz459.ascend((&p460).len());
      wz459.ascend((a1).len());
      wz459.descend_to(&p460);
      wz459.descend_to(a2);
      wz459.set_val(());
      wz459.ascend((a2).len());
      wz459.ascend((&p460).len());
      zp::cat_into(&mut wz459, &s461, &s465);
    }
    let s469 = zp::cat(&s455, &s458);
    let mut s470 = s454.clone();
    zp::grow(&mut s470, s469.clone());
    let res471 = s470;
    rt.leave();
    res471
}

fn r10(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s472 = zp::Space::new();
    {
      let mut wz473 = s472.write_zipper();
      for h474 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h474);
        let mut s475 = zp::Space::new();
        {
          let mut wz476 = s475.write_zipper();
          for h477 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h477);
            for h478 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h478);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz476.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p479 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s480 = r1(rt, &p479, b"\x00\x00\x01\x01", b"\x00\x01\x01");
        let mut s481 = s480.clone();
        zp::grow(&mut s481, b1.clone());
        let p482 = zp::cat_path(&p479, a1);
        let s483 = zp::wrap(&s481, &p482);
        zp::cat_into(&mut wz473, &s475, &s483);
        let mut s484 = zp::Space::new();
        {
          let mut wz485 = s484.write_zipper();
          for h486 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h486);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz485.join_map_into(L1.clone());
            }
            b0.ascend_byte();
          }
        }
        let p487 = zp::cat_path(a0, b"\x00\x01\x01");
        let s488 = r1(rt, &p487, b"\x00\x00\x01\x01", b"\x00\x01\x01");
        let mut s489 = s488.clone();
        zp::grow(&mut s489, b1.clone());
        let p490 = zp::cat_path(&p487, a1);
        let s491 = zp::wrap(&s489, &p490);
        zp::cat_into(&mut wz473, &s484, &s491);
        b0.ascend_byte();
      }
      for h492 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h492);
        let mut s493 = zp::Space::new();
        {
          let mut wz494 = s493.write_zipper();
          for h495 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h495);
            for h496 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h496);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz494.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p497 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s498 = r1(rt, &p497, b"\x00\x00\x01\x01", b"\x00\x01\x01");
        let mut s499 = s498.clone();
        zp::grow(&mut s499, b1.clone());
        let p500 = zp::cat_path(&p497, a1);
        let s501 = zp::wrap(&s499, &p500);
        zp::cat_into(&mut wz473, &s493, &s501);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p502 = zp::cat_path(a0, b"\x01\x01");
          let p503 = zp::cat_path(&p502, a1);
          wz473.descend_to(&p503);
          let s504 = r1(rt, &p502, b"\x00\x00\x01\x01", b"\x00\x01\x01");
          wz473.join_map_into(s504);
          wz473.join_map_into(b1.clone());
          wz473.ascend((&p503).len());
        }
        b0.ascend_byte();
      }
    }
    let res505 = s472;
    rt.leave();
    res505
}

fn r11(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s506 = zp::Space::new();
    {
      let mut wz507 = s506.write_zipper();
      for h508 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h508);
        for h509 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h509);
          for h510 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h510);
            for h511 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h511);
              let p512 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s513 = b0.make_map();
              let s514 = r12(rt, &p512, a1, &s513, b1, b2, b3, b4);
              wz507.join_map_into(s514);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h515 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h515);
          for h516 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h516);
            let p517 = zp::cat_path(a0, b"\x00\x01\x01");
            let s518 = b0.make_map();
            let s519 = r12(rt, &p517, a1, &s518, b1, b2, b3, b4);
            wz507.join_map_into(s519);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h520 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h520);
        for h521 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h521);
          for h522 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h522);
            for h523 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h523);
              let p524 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s525 = b0.make_map();
              let s526 = r12(rt, &p524, a1, &s525, b1, b2, b3, b4);
              wz507.join_map_into(s526);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h527 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h527);
          let p528 = zp::cat_path(a0, b"\x01\x01");
          let s529 = b0.make_map();
          let s530 = r12(rt, &p528, a1, &s529, b1, b2, b3, b4);
          wz507.join_map_into(s530);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res531 = s506;
    rt.leave();
    res531
}

fn r12(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s534 = zp::unwrap(b0, b"\x00\x01\x00\x01\x01");
    let s535 = zp::sub(&L0, &s534);
    let p547 = zp::cat_path(a1, a0);
    let mut s532 = zp::Space::new();
    {
      let mut wz533 = s532.write_zipper();
      {
        let mut rz536 = s535.read_zipper();
        for h537 in (rz536.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz536.descend_to_byte(h537);
          for h538 in (rz536.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz536.descend_to_byte(h538);
            let s539 = r15(rt, b"\x00\x00", a1, a0, &mut rz536, b0);
            wz533.join_map_into(s539);
            rz536.ascend_byte();
          }
          for h540 in (rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz536.descend_to_byte(h540);
            for h541 in (rz536.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz536.descend_to_byte(h541);
              let mut s542 = zp::Space::new();
              {
                let mut wz543 = s542.write_zipper();
                for h544 in (rz536.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz536.descend_to_byte(h544);
                  for h545 in (rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz536.descend_to_byte(h545);
                    if !(rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz543.join_map_into(L1.clone());
                    }
                    rz536.ascend_byte();
                  }
                  rz536.ascend_byte();
                }
              }
              let mut s546 = b1.clone();
              zp::grow(&mut s546, b0.clone());
              let p548 = zp::cat_path(b"\x00\x01\x00\x00\x01\x01", &p547);
              let s549 = zp::wrap(&s546, &p548);
              zp::cat_into(&mut wz533, &s542, &s549);
              let mut s550 = zp::Space::new();
              {
                let mut wz551 = s550.write_zipper();
                for h552 in (rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz536.descend_to_byte(h552);
                  if !(rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz551.join_map_into(L1.clone());
                  }
                  rz536.ascend_byte();
                }
              }
              let mut s553 = b2.clone();
              zp::grow(&mut s553, b0.clone());
              let p554 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p547);
              let s555 = zp::wrap(&s553, &p554);
              zp::cat_into(&mut wz533, &s550, &s555);
              rz536.ascend_byte();
            }
            if !(rz536.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p556 = zp::cat_path(b"\x00\x01\x01", &p547);
              wz533.descend_to(&p556);
              wz533.join_map_into(b3.clone());
              wz533.join_map_into(b0.clone());
              wz533.ascend((&p556).len());
            }
            rz536.ascend_byte();
          }
          rz536.ascend_byte();
        }
      }
      {
        let mut rz557 = s535.read_zipper();
        for h558 in (rz557.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz557.descend_to_byte(h558);
          for h559 in (rz557.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz557.descend_to_byte(h559);
            let s560 = r15(rt, b"\x01\x00", a1, a0, &mut rz557, b0);
            wz533.join_map_into(s560);
            rz557.ascend_byte();
          }
          if !(rz557.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p561 = zp::cat_path(b"\x01\x01", &p547);
            wz533.descend_to(&p561);
            wz533.join_map_into(b4.clone());
            wz533.join_map_into(b0.clone());
            wz533.ascend((&p561).len());
          }
          rz557.ascend_byte();
        }
      }
    }
    let res562 = s532;
    rt.leave();
    res562
}

fn r13(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s563 = zp::Space::new();
    {
      let mut wz564 = s563.write_zipper();
      for h565 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h565);
        for h566 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h566);
          for h567 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h567);
            for h568 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h568);
              let p569 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s570 = r14(rt, &p569, a1, &mut *b0, b1, b2, b3, b4);
              wz564.join_map_into(s570);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h571 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h571);
          for h572 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h572);
            let p573 = zp::cat_path(a0, b"\x00\x01\x01");
            let s574 = r14(rt, &p573, a1, &mut *b0, b1, b2, b3, b4);
            wz564.join_map_into(s574);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h575 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h575);
        for h576 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h576);
          for h577 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h577);
            for h578 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h578);
              let p579 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s580 = r14(rt, &p579, a1, &mut *b0, b1, b2, b3, b4);
              wz564.join_map_into(s580);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h581 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h581);
          let p582 = zp::cat_path(a0, b"\x01\x01");
          let s583 = r14(rt, &p582, a1, &mut *b0, b1, b2, b3, b4);
          wz564.join_map_into(s583);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res584 = s563;
    rt.leave();
    res584
}

fn r14(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s585 = zp::Space::new();
    {
      let mut wz586 = s585.write_zipper();
      for h587 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h587);
        for h588 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h588);
          let s589 = r16(rt, b"\x00\x00", a1, a0, &mut *b0, b1, b2, b3, b4);
          wz586.join_map_into(s589);
          b0.ascend_byte();
        }
        for h590 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h590);
          for h591 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h591);
            for h592 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h592);
              for h593 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h593);
                for h594 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  b0.descend_to_byte(h594);
                  let s595 = b0.make_map();
                  let s596 = r17(rt, b"\x00\x01\x00\x00\x01\x01", a1, a0, &s595, b1, b2, b3, b4);
                  wz586.join_map_into(s596);
                  b0.ascend_byte();
                }
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            for h597 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h597);
              for h598 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                b0.descend_to_byte(h598);
                let s599 = b0.make_map();
                let s600 = r17(rt, b"\x00\x01\x00\x01\x01", a1, a0, &s599, b1, b2, b3, b4);
                wz586.join_map_into(s600);
                b0.ascend_byte();
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          for h601 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h601);
            let s602 = b0.make_map();
            let s603 = r17(rt, b"\x00\x01\x01", a1, a0, &s602, b1, b2, b3, b4);
            wz586.join_map_into(s603);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h604 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h604);
        for h605 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h605);
          let s606 = r16(rt, b"\x01\x00", a1, a0, &mut *b0, b1, b2, b3, b4);
          wz586.join_map_into(s606);
          b0.ascend_byte();
        }
        for h607 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h607);
          let s608 = b0.make_map();
          let s609 = r17(rt, b"\x01\x01", a1, a0, &s608, b1, b2, b3, b4);
          wz586.join_map_into(s609);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res610 = s585;
    rt.leave();
    res610
}

fn r15(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let p621 = zp::cat_path(a1, a2);
    let mut s611 = zp::Space::new();
    {
      let mut wz612 = s611.write_zipper();
      for h613 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h613);
        let mut s614 = zp::Space::new();
        {
          let mut wz615 = s614.write_zipper();
          for h616 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h616);
            for h617 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h617);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz615.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p618 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s619 = r1(rt, &p618, b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
        let mut s620 = s619.clone();
        zp::grow(&mut s620, b1.clone());
        let p622 = zp::cat_path(&p618, &p621);
        let s623 = zp::wrap(&s620, &p622);
        zp::cat_into(&mut wz612, &s614, &s623);
        let mut s624 = zp::Space::new();
        {
          let mut wz625 = s624.write_zipper();
          for h626 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h626);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz625.join_map_into(L1.clone());
            }
            b0.ascend_byte();
          }
        }
        let p627 = zp::cat_path(a0, b"\x00\x01\x01");
        let s628 = r1(rt, &p627, b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
        let mut s629 = s628.clone();
        zp::grow(&mut s629, b1.clone());
        let p630 = zp::cat_path(&p627, &p621);
        let s631 = zp::wrap(&s629, &p630);
        zp::cat_into(&mut wz612, &s624, &s631);
        b0.ascend_byte();
      }
      for h632 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h632);
        let mut s633 = zp::Space::new();
        {
          let mut wz634 = s633.write_zipper();
          for h635 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h635);
            for h636 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h636);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz634.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p637 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s638 = r1(rt, &p637, b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
        let mut s639 = s638.clone();
        zp::grow(&mut s639, b1.clone());
        let p640 = zp::cat_path(&p637, &p621);
        let s641 = zp::wrap(&s639, &p640);
        zp::cat_into(&mut wz612, &s633, &s641);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p642 = zp::cat_path(a0, b"\x01\x01");
          let p643 = zp::cat_path(&p642, &p621);
          wz612.descend_to(&p643);
          let s644 = r1(rt, &p642, b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
          wz612.join_map_into(s644);
          wz612.join_map_into(b1.clone());
          wz612.ascend((&p643).len());
        }
        b0.ascend_byte();
      }
    }
    let res645 = s611;
    rt.leave();
    res645
}

fn r16(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s646 = zp::Space::new();
    {
      let mut wz647 = s646.write_zipper();
      for h648 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h648);
        for h649 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h649);
          for h650 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h650);
            for h651 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h651);
              let p652 = zp::cat_path(a0, b"\x00\x00\x01\x01");
              let s653 = b0.make_map();
              let s654 = r17(rt, &p652, a1, a2, &s653, b1, b2, b3, b4);
              wz647.join_map_into(s654);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h655 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h655);
          for h656 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h656);
            let p657 = zp::cat_path(a0, b"\x00\x01\x01");
            let s658 = b0.make_map();
            let s659 = r17(rt, &p657, a1, a2, &s658, b1, b2, b3, b4);
            wz647.join_map_into(s659);
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
      for h660 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h660);
        for h661 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h661);
          for h662 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h662);
            for h663 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h663);
              let p664 = zp::cat_path(a0, b"\x01\x00\x01\x01");
              let s665 = b0.make_map();
              let s666 = r17(rt, &p664, a1, a2, &s665, b1, b2, b3, b4);
              wz647.join_map_into(s666);
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
          b0.ascend_byte();
        }
        for h667 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          b0.descend_to_byte(h667);
          let p668 = zp::cat_path(a0, b"\x01\x01");
          let s669 = b0.make_map();
          let s670 = r17(rt, &p668, a1, a2, &s669, b1, b2, b3, b4);
          wz647.join_map_into(s670);
          b0.ascend_byte();
        }
        b0.ascend_byte();
      }
    }
    let res671 = s646;
    rt.leave();
    res671
}

fn r17(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], b0: &zp::Space, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space) -> zp::Space {
    rt.enter();
    let s674 = zp::unwrap(b0, b"\x00\x01\x01");
    let s675 = zp::sub(&L0, &s674);
    let p687 = zp::cat_path(a1, a2);
    let p688 = zp::cat_path(&p687, a0);
    let mut s672 = zp::Space::new();
    {
      let mut wz673 = s672.write_zipper();
      {
        let mut rz676 = s675.read_zipper();
        for h677 in (rz676.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz676.descend_to_byte(h677);
          for h678 in (rz676.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz676.descend_to_byte(h678);
            let s679 = r18(rt, b"\x00\x00", a1, a2, a0, &mut rz676, b0);
            wz673.join_map_into(s679);
            rz676.ascend_byte();
          }
          for h680 in (rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz676.descend_to_byte(h680);
            for h681 in (rz676.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz676.descend_to_byte(h681);
              let mut s682 = zp::Space::new();
              {
                let mut wz683 = s682.write_zipper();
                for h684 in (rz676.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz676.descend_to_byte(h684);
                  for h685 in (rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz676.descend_to_byte(h685);
                    if !(rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz683.join_map_into(L1.clone());
                    }
                    rz676.ascend_byte();
                  }
                  rz676.ascend_byte();
                }
              }
              let mut s686 = b1.clone();
              zp::grow(&mut s686, b0.clone());
              let p689 = zp::cat_path(b"\x00\x01\x00\x00\x01\x01", &p688);
              let s690 = zp::wrap(&s686, &p689);
              zp::cat_into(&mut wz673, &s682, &s690);
              let mut s691 = zp::Space::new();
              {
                let mut wz692 = s691.write_zipper();
                for h693 in (rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz676.descend_to_byte(h693);
                  if !(rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz692.join_map_into(L1.clone());
                  }
                  rz676.ascend_byte();
                }
              }
              let mut s694 = b2.clone();
              zp::grow(&mut s694, b0.clone());
              let p695 = zp::cat_path(b"\x00\x01\x00\x01\x01", &p688);
              let s696 = zp::wrap(&s694, &p695);
              zp::cat_into(&mut wz673, &s691, &s696);
              rz676.ascend_byte();
            }
            if !(rz676.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              let p697 = zp::cat_path(b"\x00\x01\x01", &p688);
              wz673.descend_to(&p697);
              wz673.join_map_into(b3.clone());
              wz673.join_map_into(b0.clone());
              wz673.ascend((&p697).len());
            }
            rz676.ascend_byte();
          }
          rz676.ascend_byte();
        }
      }
      {
        let mut rz698 = s675.read_zipper();
        for h699 in (rz698.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz698.descend_to_byte(h699);
          for h700 in (rz698.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz698.descend_to_byte(h700);
            let s701 = r18(rt, b"\x01\x00", a1, a2, a0, &mut rz698, b0);
            wz673.join_map_into(s701);
            rz698.ascend_byte();
          }
          if !(rz698.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
            let p702 = zp::cat_path(b"\x01\x01", &p688);
            wz673.descend_to(&p702);
            wz673.join_map_into(b4.clone());
            wz673.join_map_into(b0.clone());
            wz673.ascend((&p702).len());
          }
          rz698.ascend_byte();
        }
      }
    }
    let res703 = s672;
    rt.leave();
    res703
}

fn r18(rt: &mut zp::Rt, a0: &[u8], a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    rt.enter();
    let p714 = zp::cat_path(a1, a2);
    let p715 = zp::cat_path(&p714, a3);
    let mut s704 = zp::Space::new();
    {
      let mut wz705 = s704.write_zipper();
      for h706 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h706);
        let mut s707 = zp::Space::new();
        {
          let mut wz708 = s707.write_zipper();
          for h709 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h709);
            for h710 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h710);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz708.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p711 = zp::cat_path(a0, b"\x00\x00\x01\x01");
        let s712 = r1(rt, &p711, b"\x00\x01\x01", b"\x00\x01\x01");
        let mut s713 = s712.clone();
        zp::grow(&mut s713, b1.clone());
        let p716 = zp::cat_path(&p711, &p715);
        let s717 = zp::wrap(&s713, &p716);
        zp::cat_into(&mut wz705, &s707, &s717);
        let mut s718 = zp::Space::new();
        {
          let mut wz719 = s718.write_zipper();
          for h720 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h720);
            if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              rt.tick();
              wz719.join_map_into(L1.clone());
            }
            b0.ascend_byte();
          }
        }
        let p721 = zp::cat_path(a0, b"\x00\x01\x01");
        let s722 = r1(rt, &p721, b"\x00\x01\x01", b"\x00\x01\x01");
        let mut s723 = s722.clone();
        zp::grow(&mut s723, b1.clone());
        let p724 = zp::cat_path(&p721, &p715);
        let s725 = zp::wrap(&s723, &p724);
        zp::cat_into(&mut wz705, &s718, &s725);
        b0.ascend_byte();
      }
      for h726 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h726);
        let mut s727 = zp::Space::new();
        {
          let mut wz728 = s727.write_zipper();
          for h729 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            b0.descend_to_byte(h729);
            for h730 in (b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              b0.descend_to_byte(h730);
              if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                rt.tick();
                wz728.join_map_into(L1.clone());
              }
              b0.ascend_byte();
            }
            b0.ascend_byte();
          }
        }
        let p731 = zp::cat_path(a0, b"\x01\x00\x01\x01");
        let s732 = r1(rt, &p731, b"\x00\x01\x01", b"\x00\x01\x01");
        let mut s733 = s732.clone();
        zp::grow(&mut s733, b1.clone());
        let p734 = zp::cat_path(&p731, &p715);
        let s735 = zp::wrap(&s733, &p734);
        zp::cat_into(&mut wz705, &s727, &s735);
        if !(b0.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
          let p736 = zp::cat_path(a0, b"\x01\x01");
          let p737 = zp::cat_path(&p736, &p715);
          wz705.descend_to(&p737);
          let s738 = r1(rt, &p736, b"\x00\x01\x01", b"\x00\x01\x01");
          wz705.join_map_into(s738);
          wz705.join_map_into(b1.clone());
          wz705.ascend((&p737).len());
        }
        b0.ascend_byte();
      }
    }
    let res739 = s704;
    rt.leave();
    res739
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          rz9.descend_to_byte(h10);
          for h11 in (rz9.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz9.descend_to_byte(h11);
            let s12 = r0(rt, b"\x00\x00", &mut rz9);
            wz8.join_map_into(s12);
            rz9.ascend_byte();
          }
          for h13 in (rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz9.descend_to_byte(h13);
            for h14 in (rz9.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz9.descend_to_byte(h14);
              let mut s15 = zp::Space::new();
              {
                let mut wz16 = s15.write_zipper();
                for h17 in (rz9.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz9.descend_to_byte(h17);
                  for h18 in (rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz9.descend_to_byte(h18);
                    if !(rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                      rt.tick();
                      wz16.join_map_into(L1.clone());
                    }
                    rz9.ascend_byte();
                  }
                  rz9.ascend_byte();
                }
              }
              let s19 = r1(rt, b"\x00\x01\x00\x00\x01\x01", b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
              let s20 = zp::wrap(&s19, b"\x00\x01\x00\x00\x01\x01");
              zp::cat_into(&mut wz8, &s15, &s20);
              let mut s21 = zp::Space::new();
              {
                let mut wz22 = s21.write_zipper();
                for h23 in (rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz9.descend_to_byte(h23);
                  if !(rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
                    rt.tick();
                    wz22.join_map_into(L1.clone());
                  }
                  rz9.ascend_byte();
                }
              }
              let s24 = r1(rt, b"\x00\x01\x00\x01\x01", b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
              let s25 = zp::wrap(&s24, b"\x00\x01\x00\x01\x01");
              zp::cat_into(&mut wz8, &s21, &s25);
              rz9.ascend_byte();
            }
            if !(rz9.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).is_empty_mask() {
              wz8.descend_to(b"\x00\x01\x01");
              let s26 = r1(rt, b"\x00\x01\x01", b"\x00\x00\x00\x01\x01", b"\x00\x01\x01");
              wz8.join_map_into(s26);
              wz8.ascend(3);
            }
            rz9.ascend_byte();
          }
          rz9.ascend_byte();
        }
      }
    }
    let lz30 = std::cell::OnceCell::<zp::Space>::new();
    let mk31 = |rt: &mut zp::Rt| -> zp::Space {
      let s32 = r1(rt, b"\x00\x01\x00\x00\x01\x01", b"\x00\x00\x01\x01", b"\x00\x01\x01");
      s32
    };
    let lz34 = std::cell::OnceCell::<zp::Space>::new();
    let mk35 = |rt: &mut zp::Rt| -> zp::Space {
      let s36 = r1(rt, b"\x00\x01\x00\x01\x01", b"\x00\x00\x01\x01", b"\x00\x01\x01");
      s36
    };
    let lz38 = std::cell::OnceCell::<zp::Space>::new();
    let mk39 = |rt: &mut zp::Rt| -> zp::Space {
      let s40 = r1(rt, b"\x00\x01\x01", b"\x00\x00\x01\x01", b"\x00\x01\x01");
      s40
    };
    let lz42 = std::cell::OnceCell::<zp::Space>::new();
    let mk43 = |rt: &mut zp::Rt| -> zp::Space {
      let s44 = r1(rt, b"\x01\x01", b"\x00\x00\x01\x01", b"\x00\x01\x01");
      s44
    };
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz27 = s7.read_zipper();
        for h28 in (rz27.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz27.descend_to_byte(h28);
          for h29 in (rz27.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz27.descend_to_byte(h29);
            if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
            let s33 = lz30.get().unwrap();
            if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
            let s37 = lz34.get().unwrap();
            if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
            let s41 = lz38.get().unwrap();
            if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
            let s45 = lz42.get().unwrap();
            let s46 = r2(rt, b"\x00\x00", &mut rz27, s33, s37, s41, s45);
            wz6.join_map_into(s46);
            rz27.ascend_byte();
          }
          for h47 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz27.descend_to_byte(h47);
            for h48 in (rz27.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz27.descend_to_byte(h48);
              for h49 in (rz27.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz27.descend_to_byte(h49);
                for h50 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz27.descend_to_byte(h50);
                  for h51 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz27.descend_to_byte(h51);
                    let s52 = rz27.make_map();
                    if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
                    let s53 = lz30.get().unwrap();
                    if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
                    let s54 = lz34.get().unwrap();
                    if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
                    let s55 = lz38.get().unwrap();
                    if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
                    let s56 = lz42.get().unwrap();
                    let s57 = r3(rt, b"\x00\x01\x00\x00\x01\x01", &s52, s53, s54, s55, s56);
                    wz6.join_map_into(s57);
                    rz27.ascend_byte();
                  }
                  rz27.ascend_byte();
                }
                rz27.ascend_byte();
              }
              for h58 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz27.descend_to_byte(h58);
                for h59 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz27.descend_to_byte(h59);
                  let s60 = rz27.make_map();
                  if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
                  let s61 = lz30.get().unwrap();
                  if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
                  let s62 = lz34.get().unwrap();
                  if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
                  let s63 = lz38.get().unwrap();
                  if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
                  let s64 = lz42.get().unwrap();
                  let s65 = r3(rt, b"\x00\x01\x00\x01\x01", &s60, s61, s62, s63, s64);
                  wz6.join_map_into(s65);
                  rz27.ascend_byte();
                }
                rz27.ascend_byte();
              }
              rz27.ascend_byte();
            }
            for h66 in (rz27.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz27.descend_to_byte(h66);
              let s67 = rz27.make_map();
              if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
              let s68 = lz30.get().unwrap();
              if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
              let s69 = lz34.get().unwrap();
              if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
              let s70 = lz38.get().unwrap();
              if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
              let s71 = lz42.get().unwrap();
              let s72 = r3(rt, b"\x00\x01\x01", &s67, s68, s69, s70, s71);
              wz6.join_map_into(s72);
              rz27.ascend_byte();
            }
            rz27.ascend_byte();
          }
          rz27.ascend_byte();
        }
      }
      {
        let mut rz73 = s7.read_zipper();
        for h74 in (rz73.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz73.descend_to_byte(h74);
          for h75 in (rz73.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz73.descend_to_byte(h75);
            if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
            let s76 = lz30.get().unwrap();
            if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
            let s77 = lz34.get().unwrap();
            if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
            let s78 = lz38.get().unwrap();
            if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
            let s79 = lz42.get().unwrap();
            let s80 = r2(rt, b"\x01\x00", &mut rz73, s76, s77, s78, s79);
            wz6.join_map_into(s80);
            rz73.ascend_byte();
          }
          for h81 in (rz73.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz73.descend_to_byte(h81);
            let s82 = rz73.make_map();
            if lz30.get().is_none() { let _ = lz30.set(mk31(rt)); }
            let s83 = lz30.get().unwrap();
            if lz34.get().is_none() { let _ = lz34.set(mk35(rt)); }
            let s84 = lz34.get().unwrap();
            if lz38.get().is_none() { let _ = lz38.set(mk39(rt)); }
            let s85 = lz38.get().unwrap();
            if lz42.get().is_none() { let _ = lz42.set(mk43(rt)); }
            let s86 = lz42.get().unwrap();
            let s87 = r3(rt, b"\x01\x01", &s82, s83, s84, s85, s86);
            wz6.join_map_into(s87);
            rz73.ascend_byte();
          }
          rz73.ascend_byte();
        }
      }
    }
    let lz91 = std::cell::OnceCell::<zp::Space>::new();
    let mk92 = |rt: &mut zp::Rt| -> zp::Space {
      let s93 = r1(rt, b"\x00\x01\x00\x00\x01\x01", b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
      s93
    };
    let lz95 = std::cell::OnceCell::<zp::Space>::new();
    let mk96 = |rt: &mut zp::Rt| -> zp::Space {
      let s97 = r1(rt, b"\x00\x01\x00\x01\x01", b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
      s97
    };
    let lz99 = std::cell::OnceCell::<zp::Space>::new();
    let mk100 = |rt: &mut zp::Rt| -> zp::Space {
      let s101 = r1(rt, b"\x00\x01\x01", b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
      s101
    };
    let lz103 = std::cell::OnceCell::<zp::Space>::new();
    let mk104 = |rt: &mut zp::Rt| -> zp::Space {
      let s105 = r1(rt, b"\x01\x01", b"\x00\x01\x00\x01\x01", b"\x00\x01\x01");
      s105
    };
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz88 = s5.read_zipper();
        for h89 in (rz88.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz88.descend_to_byte(h89);
          for h90 in (rz88.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz88.descend_to_byte(h90);
            if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
            let s94 = lz91.get().unwrap();
            if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
            let s98 = lz95.get().unwrap();
            if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
            let s102 = lz99.get().unwrap();
            if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
            let s106 = lz103.get().unwrap();
            let s107 = r4(rt, b"\x00\x00", &mut rz88, s94, s98, s102, s106);
            wz4.join_map_into(s107);
            rz88.ascend_byte();
          }
          for h108 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz88.descend_to_byte(h108);
            for h109 in (rz88.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz88.descend_to_byte(h109);
              for h110 in (rz88.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz88.descend_to_byte(h110);
                for h111 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz88.descend_to_byte(h111);
                  for h112 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz88.descend_to_byte(h112);
                    if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
                    let s113 = lz91.get().unwrap();
                    if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
                    let s114 = lz95.get().unwrap();
                    if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
                    let s115 = lz99.get().unwrap();
                    if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
                    let s116 = lz103.get().unwrap();
                    let s117 = r5(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz88, s113, s114, s115, s116);
                    wz4.join_map_into(s117);
                    rz88.ascend_byte();
                  }
                  rz88.ascend_byte();
                }
                rz88.ascend_byte();
              }
              for h118 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz88.descend_to_byte(h118);
                for h119 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz88.descend_to_byte(h119);
                  if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
                  let s120 = lz91.get().unwrap();
                  if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
                  let s121 = lz95.get().unwrap();
                  if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
                  let s122 = lz99.get().unwrap();
                  if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
                  let s123 = lz103.get().unwrap();
                  let s124 = r5(rt, b"\x00\x01\x00\x01\x01", &mut rz88, s120, s121, s122, s123);
                  wz4.join_map_into(s124);
                  rz88.ascend_byte();
                }
                rz88.ascend_byte();
              }
              rz88.ascend_byte();
            }
            for h125 in (rz88.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz88.descend_to_byte(h125);
              if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
              let s126 = lz91.get().unwrap();
              if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
              let s127 = lz95.get().unwrap();
              if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
              let s128 = lz99.get().unwrap();
              if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
              let s129 = lz103.get().unwrap();
              let s130 = r5(rt, b"\x00\x01\x01", &mut rz88, s126, s127, s128, s129);
              wz4.join_map_into(s130);
              rz88.ascend_byte();
            }
            rz88.ascend_byte();
          }
          rz88.ascend_byte();
        }
      }
      {
        let mut rz131 = s5.read_zipper();
        for h132 in (rz131.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz131.descend_to_byte(h132);
          for h133 in (rz131.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz131.descend_to_byte(h133);
            if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
            let s134 = lz91.get().unwrap();
            if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
            let s135 = lz95.get().unwrap();
            if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
            let s136 = lz99.get().unwrap();
            if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
            let s137 = lz103.get().unwrap();
            let s138 = r4(rt, b"\x01\x00", &mut rz131, s134, s135, s136, s137);
            wz4.join_map_into(s138);
            rz131.ascend_byte();
          }
          for h139 in (rz131.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz131.descend_to_byte(h139);
            if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
            let s140 = lz91.get().unwrap();
            if lz95.get().is_none() { let _ = lz95.set(mk96(rt)); }
            let s141 = lz95.get().unwrap();
            if lz99.get().is_none() { let _ = lz99.set(mk100(rt)); }
            let s142 = lz99.get().unwrap();
            if lz103.get().is_none() { let _ = lz103.set(mk104(rt)); }
            let s143 = lz103.get().unwrap();
            let s144 = r5(rt, b"\x01\x01", &mut rz131, s140, s141, s142, s143);
            wz4.join_map_into(s144);
            rz131.ascend_byte();
          }
          rz131.ascend_byte();
        }
      }
    }
    let lz148 = std::cell::OnceCell::<zp::Space>::new();
    let mk149 = |rt: &mut zp::Rt| -> zp::Space {
      let s150 = r1(rt, b"\x00\x01\x00\x00\x01\x01", b"\x00\x01\x01", b"\x00\x01\x01");
      s150
    };
    let lz152 = std::cell::OnceCell::<zp::Space>::new();
    let mk153 = |rt: &mut zp::Rt| -> zp::Space {
      let s154 = r1(rt, b"\x00\x01\x00\x01\x01", b"\x00\x01\x01", b"\x00\x01\x01");
      s154
    };
    let lz156 = std::cell::OnceCell::<zp::Space>::new();
    let mk157 = |rt: &mut zp::Rt| -> zp::Space {
      let s158 = r1(rt, b"\x00\x01\x01", b"\x00\x01\x01", b"\x00\x01\x01");
      s158
    };
    let lz160 = std::cell::OnceCell::<zp::Space>::new();
    let mk161 = |rt: &mut zp::Rt| -> zp::Space {
      let s162 = r1(rt, b"\x01\x01", b"\x00\x01\x01", b"\x00\x01\x01");
      s162
    };
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz145 = s3.read_zipper();
        for h146 in (rz145.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz145.descend_to_byte(h146);
          for h147 in (rz145.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz145.descend_to_byte(h147);
            if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
            let s151 = lz148.get().unwrap();
            if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
            let s155 = lz152.get().unwrap();
            if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
            let s159 = lz156.get().unwrap();
            if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
            let s163 = lz160.get().unwrap();
            let s164 = r6(rt, b"\x00\x00", &mut rz145, s151, s155, s159, s163);
            wz2.join_map_into(s164);
            rz145.ascend_byte();
          }
          for h165 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz145.descend_to_byte(h165);
            for h166 in (rz145.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz145.descend_to_byte(h166);
              for h167 in (rz145.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz145.descend_to_byte(h167);
                for h168 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz145.descend_to_byte(h168);
                  for h169 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                    rt.tick();
                    rz145.descend_to_byte(h169);
                    if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
                    let s170 = lz148.get().unwrap();
                    if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
                    let s171 = lz152.get().unwrap();
                    if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
                    let s172 = lz156.get().unwrap();
                    if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
                    let s173 = lz160.get().unwrap();
                    let s174 = r7(rt, b"\x00\x01\x00\x00\x01\x01", &mut rz145, s170, s171, s172, s173);
                    wz2.join_map_into(s174);
                    rz145.ascend_byte();
                  }
                  rz145.ascend_byte();
                }
                rz145.ascend_byte();
              }
              for h175 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz145.descend_to_byte(h175);
                for h176 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz145.descend_to_byte(h176);
                  if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
                  let s177 = lz148.get().unwrap();
                  if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
                  let s178 = lz152.get().unwrap();
                  if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
                  let s179 = lz156.get().unwrap();
                  if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
                  let s180 = lz160.get().unwrap();
                  let s181 = r7(rt, b"\x00\x01\x00\x01\x01", &mut rz145, s177, s178, s179, s180);
                  wz2.join_map_into(s181);
                  rz145.ascend_byte();
                }
                rz145.ascend_byte();
              }
              rz145.ascend_byte();
            }
            for h182 in (rz145.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz145.descend_to_byte(h182);
              if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
              let s183 = lz148.get().unwrap();
              if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
              let s184 = lz152.get().unwrap();
              if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
              let s185 = lz156.get().unwrap();
              if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
              let s186 = lz160.get().unwrap();
              let s187 = r7(rt, b"\x00\x01\x01", &mut rz145, s183, s184, s185, s186);
              wz2.join_map_into(s187);
              rz145.ascend_byte();
            }
            rz145.ascend_byte();
          }
          rz145.ascend_byte();
        }
      }
      {
        let mut rz188 = s3.read_zipper();
        for h189 in (rz188.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz188.descend_to_byte(h189);
          for h190 in (rz188.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz188.descend_to_byte(h190);
            if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
            let s191 = lz148.get().unwrap();
            if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
            let s192 = lz152.get().unwrap();
            if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
            let s193 = lz156.get().unwrap();
            if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
            let s194 = lz160.get().unwrap();
            let s195 = r6(rt, b"\x01\x00", &mut rz188, s191, s192, s193, s194);
            wz2.join_map_into(s195);
            rz188.ascend_byte();
          }
          for h196 in (rz188.child_mask() & zp::ByteMask([0x2, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz188.descend_to_byte(h196);
            if lz148.get().is_none() { let _ = lz148.set(mk149(rt)); }
            let s197 = lz148.get().unwrap();
            if lz152.get().is_none() { let _ = lz152.set(mk153(rt)); }
            let s198 = lz152.get().unwrap();
            if lz156.get().is_none() { let _ = lz156.set(mk157(rt)); }
            let s199 = lz156.get().unwrap();
            if lz160.get().is_none() { let _ = lz160.set(mk161(rt)); }
            let s200 = lz160.get().unwrap();
            let s201 = r7(rt, b"\x01\x01", &mut rz188, s197, s198, s199, s200);
            wz2.join_map_into(s201);
            rz188.ascend_byte();
          }
          rz188.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "ebefb72cb4232c104145", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
