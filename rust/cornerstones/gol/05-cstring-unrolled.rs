// cornerstone gol: one Game of Life step: `nextStep` over a live field, counting neighbours through `neigh` with Range
// target cstring-unrolled (bytes dialect), compiled from the optimized graph in 05-cstring-unrolled.graph; program key 2506f4765c2f29d7a440
// constants and literals are in the code; inputs, bound by position from 05-cstring-unrolled.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"field", 3 paths
// value: 3 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 05-cstring-unrolled.rs -o 05-cstring-unrolled
// run:   ./05-cstring-unrolled 05-cstring-unrolled.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x2d\x31\x00\x2d\x32\x00" as &[u8], b"\x30\x00\x2d\x31\x00" as &[u8], b"\x31\x00\x30\x00" as &[u8], b"\x32\x00\x31\x00" as &[u8], b"\x33\x00\x32\x00" as &[u8], b"\x34\x00\x33\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x2d\x31\x00\x2d\x31\x00" as &[u8], b"\x2d\x32\x00\x2d\x32\x00" as &[u8], b"\x30\x00\x30\x00" as &[u8], b"\x31\x00\x31\x00" as &[u8], b"\x32\x00\x32\x00" as &[u8], b"\x33\x00\x33\x00" as &[u8], b"\x34\x00\x34\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x2d\x31\x00\x30\x00" as &[u8], b"\x2d\x32\x00\x2d\x31\x00" as &[u8], b"\x30\x00\x31\x00" as &[u8], b"\x31\x00\x32\x00" as &[u8], b"\x32\x00\x33\x00" as &[u8], b"\x33\x00\x34\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d66 = b0.path().len();
    rt.enter();
    let p67 = zp::path(&b0.path()[n0..d66]);
    let p68 = zp::path(&b0.path()[n0..d66]);
    let p70 = zp::path(&b0.path()[n0..d66]);
    let p71 = zp::path(&b0.path()[n0..d66]);
    let p73 = zp::path(&b0.path()[n0..d66]);
    let p74 = zp::path(&b0.path()[n0..d66]);
    let lz62 = std::cell::OnceCell::<zp::Space>::new();
    let mk63 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s64 = zp::Space::new();
      {
        let mut wz65 = s64.write_zipper();
        {
          let mut rz69 = L0.read_zipper();
          rz69.descend_to(&p68);
          wz65.join_into(&rz69);
        }
        {
          let mut rz72 = L1.read_zipper();
          rz72.descend_to(&p71);
          wz65.join_into(&rz72);
        }
        {
          let mut rz75 = L2.read_zipper();
          rz75.descend_to(&p74);
          wz65.join_into(&rz75);
        }
      }
      s64
    };
    let mut z79 = L0.read_zipper();
    let mut z85 = L1.read_zipper();
    let mut z86 = L2.read_zipper();
    let lz91 = std::cell::OnceCell::<zp::Space>::new();
    let mk92 = |rt: &mut zp::Rt| -> zp::Space {
      let s93 = zp::unwrap(b1, b"\x43\x65\x6c\x6c\x00");
      s93
    };
    let mut s54 = zp::Space::new();
    {
      let mut wz55 = s54.write_zipper();
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        rt.tick();
      }
      for h56 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h56);
        let hp80 = [h56];
        for h57 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h57);
          let hp81 = [h57];
          for h58 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h58);
            let hp82 = [h58];
            for h59 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h59);
              let hp83 = [h59];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                if lz62.get().is_none() { let _ = lz62.set(mk63(rt)); }
                let s76 = lz62.get().unwrap();
                let p84 = [h56, h57, h58, h59, 0x00];
                let mut s77 = zp::Space::new();
                {
                  let mut wz78 = s77.write_zipper();
                  z79.descend_to(&p84);
                  wz78.join_into(&z79);
                  z79.ascend(5);
                  z85.descend_to(&p84);
                  wz78.join_into(&z85);
                  z85.ascend(5);
                  z86.descend_to(&p84);
                  wz78.join_into(&z86);
                  z86.ascend(5);
                }
                let s87 = zp::cat(s76, &s77);
                let s88 = zp::single(&p84);
                let s89 = zp::wrap(&s88, &b0.path()[n0..d66]);
                let s90 = zp::sub(&s87, &s89);
                if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
                let s94 = lz91.get().unwrap();
                let s95 = zp::inter(&s90, s94);
                let s96 = zp::take(&s95, 1, 2);
                let p98 = zp::cat_path(&b0.path()[n0..d66], &p84);
                let s99 = zp::single(&p98);
                let mut s60 = zp::Space::new();
                {
                  let mut wz61 = s60.write_zipper();
                  let g97 = { let mut z = s96.read_zipper(); !(z.child_mask()).is_empty_mask() };
                  if g97 {
                    wz61.join_map_into(s99.clone());
                  }
                }
                let s102 = zp::take(&s95, 2, 3);
                let mut s100 = zp::Space::new();
                {
                  let mut wz101 = s100.write_zipper();
                  let g103 = { let mut z = s102.read_zipper(); !(z.child_mask()).is_empty_mask() };
                  if g103 {
                    wz101.join_map_into(s99.clone());
                  }
                }
                let s104 = zp::sub(&s60, &s100);
                wz55.join_map_into(s104);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              if lz62.get().is_none() { let _ = lz62.set(mk63(rt)); }
              let s107 = lz62.get().unwrap();
              let p110 = [h56, h57, h58, 0x00];
              let mut s108 = zp::Space::new();
              {
                let mut wz109 = s108.write_zipper();
                z79.descend_to(&p110);
                wz109.join_into(&z79);
                z79.ascend(4);
                z85.descend_to(&p110);
                wz109.join_into(&z85);
                z85.ascend(4);
                z86.descend_to(&p110);
                wz109.join_into(&z86);
                z86.ascend(4);
              }
              let s111 = zp::cat(s107, &s108);
              let s112 = zp::single(&p110);
              let s113 = zp::wrap(&s112, &b0.path()[n0..d66]);
              let s114 = zp::sub(&s111, &s113);
              if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
              let s115 = lz91.get().unwrap();
              let s116 = zp::inter(&s114, s115);
              let s117 = zp::take(&s116, 1, 2);
              let p119 = zp::cat_path(&b0.path()[n0..d66], &p110);
              let s120 = zp::single(&p119);
              let mut s105 = zp::Space::new();
              {
                let mut wz106 = s105.write_zipper();
                let g118 = { let mut z = s117.read_zipper(); !(z.child_mask()).is_empty_mask() };
                if g118 {
                  wz106.join_map_into(s120.clone());
                }
              }
              let s123 = zp::take(&s116, 2, 3);
              let mut s121 = zp::Space::new();
              {
                let mut wz122 = s121.write_zipper();
                let g124 = { let mut z = s123.read_zipper(); !(z.child_mask()).is_empty_mask() };
                if g124 {
                  wz122.join_map_into(s120.clone());
                }
              }
              let s125 = zp::sub(&s105, &s121);
              wz55.join_map_into(s125);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            if lz62.get().is_none() { let _ = lz62.set(mk63(rt)); }
            let s128 = lz62.get().unwrap();
            let p131 = [h56, h57, 0x00];
            let mut s129 = zp::Space::new();
            {
              let mut wz130 = s129.write_zipper();
              z79.descend_to(&p131);
              wz130.join_into(&z79);
              z79.ascend(3);
              z85.descend_to(&p131);
              wz130.join_into(&z85);
              z85.ascend(3);
              z86.descend_to(&p131);
              wz130.join_into(&z86);
              z86.ascend(3);
            }
            let s132 = zp::cat(s128, &s129);
            let s133 = zp::single(&p131);
            let s134 = zp::wrap(&s133, &b0.path()[n0..d66]);
            let s135 = zp::sub(&s132, &s134);
            if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
            let s136 = lz91.get().unwrap();
            let s137 = zp::inter(&s135, s136);
            let s138 = zp::take(&s137, 1, 2);
            let p140 = zp::cat_path(&b0.path()[n0..d66], &p131);
            let s141 = zp::single(&p140);
            let mut s126 = zp::Space::new();
            {
              let mut wz127 = s126.write_zipper();
              let g139 = { let mut z = s138.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g139 {
                wz127.join_map_into(s141.clone());
              }
            }
            let s144 = zp::take(&s137, 2, 3);
            let mut s142 = zp::Space::new();
            {
              let mut wz143 = s142.write_zipper();
              let g145 = { let mut z = s144.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g145 {
                wz143.join_map_into(s141.clone());
              }
            }
            let s146 = zp::sub(&s126, &s142);
            wz55.join_map_into(s146);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          if lz62.get().is_none() { let _ = lz62.set(mk63(rt)); }
          let s149 = lz62.get().unwrap();
          let p152 = [h56, 0x00];
          let mut s150 = zp::Space::new();
          {
            let mut wz151 = s150.write_zipper();
            z79.descend_to(&p152);
            wz151.join_into(&z79);
            z79.ascend(2);
            z85.descend_to(&p152);
            wz151.join_into(&z85);
            z85.ascend(2);
            z86.descend_to(&p152);
            wz151.join_into(&z86);
            z86.ascend(2);
          }
          let s153 = zp::cat(s149, &s150);
          let s154 = zp::single(&p152);
          let s155 = zp::wrap(&s154, &b0.path()[n0..d66]);
          let s156 = zp::sub(&s153, &s155);
          if lz91.get().is_none() { let _ = lz91.set(mk92(rt)); }
          let s157 = lz91.get().unwrap();
          let s158 = zp::inter(&s156, s157);
          let s159 = zp::take(&s158, 1, 2);
          let p161 = zp::cat_path(&b0.path()[n0..d66], &p152);
          let s162 = zp::single(&p161);
          let mut s147 = zp::Space::new();
          {
            let mut wz148 = s147.write_zipper();
            let g160 = { let mut z = s159.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g160 {
              wz148.join_map_into(s162.clone());
            }
          }
          let s165 = zp::take(&s158, 2, 3);
          let mut s163 = zp::Space::new();
          {
            let mut wz164 = s163.write_zipper();
            let g166 = { let mut z = s165.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g166 {
              wz164.join_map_into(s162.clone());
            }
          }
          let s167 = zp::sub(&s147, &s163);
          wz55.join_map_into(s167);
        }
        b0.ascend_byte();
      }
    }
    let res168 = s54;
    rt.leave();
    res168
}

fn r1(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d179 = b0.path().len();
    rt.enter();
    let p180 = zp::path(&b0.path()[n0..d179]);
    let p181 = zp::path(&b0.path()[n0..d179]);
    let p183 = zp::path(&b0.path()[n0..d179]);
    let p184 = zp::path(&b0.path()[n0..d179]);
    let p186 = zp::path(&b0.path()[n0..d179]);
    let p187 = zp::path(&b0.path()[n0..d179]);
    let lz175 = std::cell::OnceCell::<zp::Space>::new();
    let mk176 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s177 = zp::Space::new();
      {
        let mut wz178 = s177.write_zipper();
        {
          let mut rz182 = L0.read_zipper();
          rz182.descend_to(&p181);
          wz178.join_into(&rz182);
        }
        {
          let mut rz185 = L1.read_zipper();
          rz185.descend_to(&p184);
          wz178.join_into(&rz185);
        }
        {
          let mut rz188 = L2.read_zipper();
          rz188.descend_to(&p187);
          wz178.join_into(&rz188);
        }
      }
      s177
    };
    let mut z192 = L0.read_zipper();
    let mut z198 = L1.read_zipper();
    let mut z199 = L2.read_zipper();
    let mut s169 = zp::Space::new();
    {
      let mut wz170 = s169.write_zipper();
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        rt.tick();
      }
      for h171 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h171);
        let hp193 = [h171];
        for h172 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h172);
          let hp194 = [h172];
          for h173 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h173);
            let hp195 = [h173];
            for h174 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h174);
              let hp196 = [h174];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                if lz175.get().is_none() { let _ = lz175.set(mk176(rt)); }
                let s189 = lz175.get().unwrap();
                let p197 = [h171, h172, h173, h174, 0x00];
                let mut s190 = zp::Space::new();
                {
                  let mut wz191 = s190.write_zipper();
                  z192.descend_to(&p197);
                  wz191.join_into(&z192);
                  z192.ascend(5);
                  z198.descend_to(&p197);
                  wz191.join_into(&z198);
                  z198.ascend(5);
                  z199.descend_to(&p197);
                  wz191.join_into(&z199);
                  z199.ascend(5);
                }
                let s200 = zp::cat(s189, &s190);
                let s201 = zp::single(&p197);
                let s202 = zp::wrap(&s201, &b0.path()[n0..d179]);
                let s203 = zp::sub(&s200, &s202);
                wz170.join_map_into(s203);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              if lz175.get().is_none() { let _ = lz175.set(mk176(rt)); }
              let s204 = lz175.get().unwrap();
              let p207 = [h171, h172, h173, 0x00];
              let mut s205 = zp::Space::new();
              {
                let mut wz206 = s205.write_zipper();
                z192.descend_to(&p207);
                wz206.join_into(&z192);
                z192.ascend(4);
                z198.descend_to(&p207);
                wz206.join_into(&z198);
                z198.ascend(4);
                z199.descend_to(&p207);
                wz206.join_into(&z199);
                z199.ascend(4);
              }
              let s208 = zp::cat(s204, &s205);
              let s209 = zp::single(&p207);
              let s210 = zp::wrap(&s209, &b0.path()[n0..d179]);
              let s211 = zp::sub(&s208, &s210);
              wz170.join_map_into(s211);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            if lz175.get().is_none() { let _ = lz175.set(mk176(rt)); }
            let s212 = lz175.get().unwrap();
            let p215 = [h171, h172, 0x00];
            let mut s213 = zp::Space::new();
            {
              let mut wz214 = s213.write_zipper();
              z192.descend_to(&p215);
              wz214.join_into(&z192);
              z192.ascend(3);
              z198.descend_to(&p215);
              wz214.join_into(&z198);
              z198.ascend(3);
              z199.descend_to(&p215);
              wz214.join_into(&z199);
              z199.ascend(3);
            }
            let s216 = zp::cat(s212, &s213);
            let s217 = zp::single(&p215);
            let s218 = zp::wrap(&s217, &b0.path()[n0..d179]);
            let s219 = zp::sub(&s216, &s218);
            wz170.join_map_into(s219);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          if lz175.get().is_none() { let _ = lz175.set(mk176(rt)); }
          let s220 = lz175.get().unwrap();
          let p223 = [h171, 0x00];
          let mut s221 = zp::Space::new();
          {
            let mut wz222 = s221.write_zipper();
            z192.descend_to(&p223);
            wz222.join_into(&z192);
            z192.ascend(2);
            z198.descend_to(&p223);
            wz222.join_into(&z198);
            z198.ascend(2);
            z199.descend_to(&p223);
            wz222.join_into(&z199);
            z199.ascend(2);
          }
          let s224 = zp::cat(s220, &s221);
          let s225 = zp::single(&p223);
          let s226 = zp::wrap(&s225, &b0.path()[n0..d179]);
          let s227 = zp::sub(&s224, &s226);
          wz170.join_map_into(s227);
        }
        b0.ascend_byte();
      }
    }
    let res228 = s169;
    rt.leave();
    res228
}

fn r2(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d241 = b0.path().len();
    rt.enter();
    let p242 = zp::path(&b0.path()[n0..d241]);
    let p243 = zp::path(&b0.path()[n0..d241]);
    let p245 = zp::path(&b0.path()[n0..d241]);
    let p246 = zp::path(&b0.path()[n0..d241]);
    let p248 = zp::path(&b0.path()[n0..d241]);
    let p249 = zp::path(&b0.path()[n0..d241]);
    let lz237 = std::cell::OnceCell::<zp::Space>::new();
    let mk238 = |rt: &mut zp::Rt| -> zp::Space {
      let mut s239 = zp::Space::new();
      {
        let mut wz240 = s239.write_zipper();
        {
          let mut rz244 = L0.read_zipper();
          rz244.descend_to(&p243);
          wz240.join_into(&rz244);
        }
        {
          let mut rz247 = L1.read_zipper();
          rz247.descend_to(&p246);
          wz240.join_into(&rz247);
        }
        {
          let mut rz250 = L2.read_zipper();
          rz250.descend_to(&p249);
          wz240.join_into(&rz250);
        }
      }
      s239
    };
    let mut z254 = L0.read_zipper();
    let mut z260 = L1.read_zipper();
    let mut z261 = L2.read_zipper();
    let lz266 = std::cell::OnceCell::<zp::Space>::new();
    let mk267 = |rt: &mut zp::Rt| -> zp::Space {
      let s268 = zp::unwrap(b1, b"\x43\x65\x6c\x6c\x00");
      s268
    };
    let mut s229 = zp::Space::new();
    {
      let mut wz230 = s229.write_zipper();
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        rt.tick();
      }
      for h231 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h231);
        let hp255 = [h231];
        for h232 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          b0.descend_to_byte(h232);
          let hp256 = [h232];
          for h233 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            b0.descend_to_byte(h233);
            let hp257 = [h233];
            for h234 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              b0.descend_to_byte(h234);
              let hp258 = [h234];
              if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
                if lz237.get().is_none() { let _ = lz237.set(mk238(rt)); }
                let s251 = lz237.get().unwrap();
                let p259 = [h231, h232, h233, h234, 0x00];
                let mut s252 = zp::Space::new();
                {
                  let mut wz253 = s252.write_zipper();
                  z254.descend_to(&p259);
                  wz253.join_into(&z254);
                  z254.ascend(5);
                  z260.descend_to(&p259);
                  wz253.join_into(&z260);
                  z260.ascend(5);
                  z261.descend_to(&p259);
                  wz253.join_into(&z261);
                  z261.ascend(5);
                }
                let s262 = zp::cat(s251, &s252);
                let s263 = zp::single(&p259);
                let s264 = zp::wrap(&s263, &b0.path()[n0..d241]);
                let s265 = zp::sub(&s262, &s264);
                if lz266.get().is_none() { let _ = lz266.set(mk267(rt)); }
                let s269 = lz266.get().unwrap();
                let s270 = zp::inter(&s265, s269);
                let s271 = zp::take(&s270, 2, 3);
                let p273 = zp::cat_path(&b0.path()[n0..d241], &p259);
                let s274 = zp::single(&p273);
                let mut s235 = zp::Space::new();
                {
                  let mut wz236 = s235.write_zipper();
                  let g272 = { let mut z = s271.read_zipper(); !(z.child_mask()).is_empty_mask() };
                  if g272 {
                    wz236.join_map_into(s274.clone());
                  }
                }
                let s277 = zp::take(&s270, 3, 4);
                let mut s275 = zp::Space::new();
                {
                  let mut wz276 = s275.write_zipper();
                  let g278 = { let mut z = s277.read_zipper(); !(z.child_mask()).is_empty_mask() };
                  if g278 {
                    wz276.join_map_into(s274.clone());
                  }
                }
                let s279 = zp::sub(&s235, &s275);
                wz230.join_map_into(s279);
              }
              b0.ascend_byte();
            }
            if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
              if lz237.get().is_none() { let _ = lz237.set(mk238(rt)); }
              let s282 = lz237.get().unwrap();
              let p285 = [h231, h232, h233, 0x00];
              let mut s283 = zp::Space::new();
              {
                let mut wz284 = s283.write_zipper();
                z254.descend_to(&p285);
                wz284.join_into(&z254);
                z254.ascend(4);
                z260.descend_to(&p285);
                wz284.join_into(&z260);
                z260.ascend(4);
                z261.descend_to(&p285);
                wz284.join_into(&z261);
                z261.ascend(4);
              }
              let s286 = zp::cat(s282, &s283);
              let s287 = zp::single(&p285);
              let s288 = zp::wrap(&s287, &b0.path()[n0..d241]);
              let s289 = zp::sub(&s286, &s288);
              if lz266.get().is_none() { let _ = lz266.set(mk267(rt)); }
              let s290 = lz266.get().unwrap();
              let s291 = zp::inter(&s289, s290);
              let s292 = zp::take(&s291, 2, 3);
              let p294 = zp::cat_path(&b0.path()[n0..d241], &p285);
              let s295 = zp::single(&p294);
              let mut s280 = zp::Space::new();
              {
                let mut wz281 = s280.write_zipper();
                let g293 = { let mut z = s292.read_zipper(); !(z.child_mask()).is_empty_mask() };
                if g293 {
                  wz281.join_map_into(s295.clone());
                }
              }
              let s298 = zp::take(&s291, 3, 4);
              let mut s296 = zp::Space::new();
              {
                let mut wz297 = s296.write_zipper();
                let g299 = { let mut z = s298.read_zipper(); !(z.child_mask()).is_empty_mask() };
                if g299 {
                  wz297.join_map_into(s295.clone());
                }
              }
              let s300 = zp::sub(&s280, &s296);
              wz230.join_map_into(s300);
            }
            b0.ascend_byte();
          }
          if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
            if lz237.get().is_none() { let _ = lz237.set(mk238(rt)); }
            let s303 = lz237.get().unwrap();
            let p306 = [h231, h232, 0x00];
            let mut s304 = zp::Space::new();
            {
              let mut wz305 = s304.write_zipper();
              z254.descend_to(&p306);
              wz305.join_into(&z254);
              z254.ascend(3);
              z260.descend_to(&p306);
              wz305.join_into(&z260);
              z260.ascend(3);
              z261.descend_to(&p306);
              wz305.join_into(&z261);
              z261.ascend(3);
            }
            let s307 = zp::cat(s303, &s304);
            let s308 = zp::single(&p306);
            let s309 = zp::wrap(&s308, &b0.path()[n0..d241]);
            let s310 = zp::sub(&s307, &s309);
            if lz266.get().is_none() { let _ = lz266.set(mk267(rt)); }
            let s311 = lz266.get().unwrap();
            let s312 = zp::inter(&s310, s311);
            let s313 = zp::take(&s312, 2, 3);
            let p315 = zp::cat_path(&b0.path()[n0..d241], &p306);
            let s316 = zp::single(&p315);
            let mut s301 = zp::Space::new();
            {
              let mut wz302 = s301.write_zipper();
              let g314 = { let mut z = s313.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g314 {
                wz302.join_map_into(s316.clone());
              }
            }
            let s319 = zp::take(&s312, 3, 4);
            let mut s317 = zp::Space::new();
            {
              let mut wz318 = s317.write_zipper();
              let g320 = { let mut z = s319.read_zipper(); !(z.child_mask()).is_empty_mask() };
              if g320 {
                wz318.join_map_into(s316.clone());
              }
            }
            let s321 = zp::sub(&s301, &s317);
            wz230.join_map_into(s321);
          }
          b0.ascend_byte();
        }
        if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
          if lz237.get().is_none() { let _ = lz237.set(mk238(rt)); }
          let s324 = lz237.get().unwrap();
          let p327 = [h231, 0x00];
          let mut s325 = zp::Space::new();
          {
            let mut wz326 = s325.write_zipper();
            z254.descend_to(&p327);
            wz326.join_into(&z254);
            z254.ascend(2);
            z260.descend_to(&p327);
            wz326.join_into(&z260);
            z260.ascend(2);
            z261.descend_to(&p327);
            wz326.join_into(&z261);
            z261.ascend(2);
          }
          let s328 = zp::cat(s324, &s325);
          let s329 = zp::single(&p327);
          let s330 = zp::wrap(&s329, &b0.path()[n0..d241]);
          let s331 = zp::sub(&s328, &s330);
          if lz266.get().is_none() { let _ = lz266.set(mk267(rt)); }
          let s332 = lz266.get().unwrap();
          let s333 = zp::inter(&s331, s332);
          let s334 = zp::take(&s333, 2, 3);
          let p336 = zp::cat_path(&b0.path()[n0..d241], &p327);
          let s337 = zp::single(&p336);
          let mut s322 = zp::Space::new();
          {
            let mut wz323 = s322.write_zipper();
            let g335 = { let mut z = s334.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g335 {
              wz323.join_map_into(s337.clone());
            }
          }
          let s340 = zp::take(&s333, 3, 4);
          let mut s338 = zp::Space::new();
          {
            let mut wz339 = s338.write_zipper();
            let g341 = { let mut z = s340.read_zipper(); !(z.child_mask()).is_empty_mask() };
            if g341 {
              wz339.join_map_into(s337.clone());
            }
          }
          let s342 = zp::sub(&s322, &s338);
          wz230.join_map_into(s342);
        }
        b0.ascend_byte();
      }
    }
    let res343 = s229;
    rt.leave();
    res343
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut s19 = zp::Space::new();
    {
      let mut wz20 = s19.write_zipper();
      {
        let mut rz21 = i.m[0].read_zipper();
        rz21.descend_to(b"\x43\x65\x6c\x6c\x00");
        for h22 in (rz21.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz21.descend_to_byte(h22);
          let s23 = r1(rt, 5, &mut rz21);
          wz20.join_map_into(s23);
          rz21.ascend_byte();
        }
      }
      {
        let mut rz24 = i.m[0].read_zipper();
        rz24.descend_to(b"\x43\x65\x6c\x6c\x00");
        for h25 in (rz24.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz24.descend_to_byte(h25);
          for h26 in (rz24.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz24.descend_to_byte(h26);
            let s27 = r1(rt, 5, &mut rz24);
            wz20.join_map_into(s27);
            rz24.ascend_byte();
          }
          for h28 in (rz24.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz24.descend_to_byte(h28);
            for h29 in (rz24.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz24.descend_to_byte(h29);
              let s30 = r1(rt, 5, &mut rz24);
              wz20.join_map_into(s30);
              rz24.ascend_byte();
            }
            for h31 in (rz24.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz24.descend_to_byte(h31);
              for h32 in (rz24.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz24.descend_to_byte(h32);
                let s33 = r1(rt, 5, &mut rz24);
                wz20.join_map_into(s33);
                rz24.ascend_byte();
              }
              for h34 in (rz24.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz24.descend_to_byte(h34);
                for h35 in (rz24.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz24.descend_to_byte(h35);
                  let s36 = r1(rt, 5, &mut rz24);
                  wz20.join_map_into(s36);
                  rz24.ascend_byte();
                }
                rz24.ascend_byte();
              }
              rz24.ascend_byte();
            }
            rz24.ascend_byte();
          }
          rz24.ascend_byte();
        }
      }
    }
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz3 = i.m[0].read_zipper();
        rz3.descend_to(b"\x43\x65\x6c\x6c\x00");
        for h4 in (rz3.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz3.descend_to_byte(h4);
          let s5 = r0(rt, 5, &mut rz3, &i.m[0]);
          wz2.join_map_into(s5);
          rz3.ascend_byte();
        }
      }
      {
        let mut rz6 = i.m[0].read_zipper();
        rz6.descend_to(b"\x43\x65\x6c\x6c\x00");
        for h7 in (rz6.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz6.descend_to_byte(h7);
          for h8 in (rz6.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz6.descend_to_byte(h8);
            let s9 = r0(rt, 5, &mut rz6, &i.m[0]);
            wz2.join_map_into(s9);
            rz6.ascend_byte();
          }
          for h10 in (rz6.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz6.descend_to_byte(h10);
            for h11 in (rz6.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz6.descend_to_byte(h11);
              let s12 = r0(rt, 5, &mut rz6, &i.m[0]);
              wz2.join_map_into(s12);
              rz6.ascend_byte();
            }
            for h13 in (rz6.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz6.descend_to_byte(h13);
              for h14 in (rz6.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz6.descend_to_byte(h14);
                let s15 = r0(rt, 5, &mut rz6, &i.m[0]);
                wz2.join_map_into(s15);
                rz6.ascend_byte();
              }
              for h16 in (rz6.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz6.descend_to_byte(h16);
                for h17 in (rz6.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz6.descend_to_byte(h17);
                  let s18 = r0(rt, 5, &mut rz6, &i.m[0]);
                  wz2.join_map_into(s18);
                  rz6.ascend_byte();
                }
                rz6.ascend_byte();
              }
              rz6.ascend_byte();
            }
            rz6.ascend_byte();
          }
          rz6.ascend_byte();
        }
      }
      {
        let mut rz37 = s19.read_zipper();
        for h38 in (rz37.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
          rt.tick();
          rz37.descend_to_byte(h38);
          let s39 = r2(rt, 0, &mut rz37, &i.m[0]);
          wz2.join_map_into(s39);
          rz37.ascend_byte();
        }
      }
      {
        let mut rz40 = s19.read_zipper();
        for h41 in (rz40.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
          rt.tick();
          rz40.descend_to_byte(h41);
          for h42 in (rz40.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
            rt.tick();
            rz40.descend_to_byte(h42);
            let s43 = r2(rt, 0, &mut rz40, &i.m[0]);
            wz2.join_map_into(s43);
            rz40.ascend_byte();
          }
          for h44 in (rz40.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
            rt.tick();
            rz40.descend_to_byte(h44);
            for h45 in (rz40.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
              rt.tick();
              rz40.descend_to_byte(h45);
              let s46 = r2(rt, 0, &mut rz40, &i.m[0]);
              wz2.join_map_into(s46);
              rz40.ascend_byte();
            }
            for h47 in (rz40.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
              rt.tick();
              rz40.descend_to_byte(h47);
              for h48 in (rz40.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                rt.tick();
                rz40.descend_to_byte(h48);
                let s49 = r2(rt, 0, &mut rz40, &i.m[0]);
                wz2.join_map_into(s49);
                rz40.ascend_byte();
              }
              for h50 in (rz40.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
                rt.tick();
                rz40.descend_to_byte(h50);
                for h51 in (rz40.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
                  rt.tick();
                  rz40.descend_to_byte(h51);
                  let s52 = r2(rt, 0, &mut rz40, &i.m[0]);
                  wz2.join_map_into(s52);
                  rz40.ascend_byte();
                }
                rz40.ascend_byte();
              }
              rz40.ascend_byte();
            }
            rz40.ascend_byte();
          }
          rz40.ascend_byte();
        }
      }
    }
    let s53 = zp::wrap(&s1, b"\x43\x65\x6c\x6c\x00");
    s53
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "2506f4765c2f29d7a440", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
