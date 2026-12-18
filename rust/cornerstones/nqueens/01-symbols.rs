// cornerstone nqueens: all n-queens placements: k nested iterations calling `aoe` (the attacked squares)
// target symbols (symbols dialect), compiled from the optimized graph in 01-symbols.graph; program key 29251496c4932bba0845
// constants and literals are in the code; inputs, bound by position from 01-symbols.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
// value: 32 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 01-symbols.rs -o 01-symbols
// run:   ./01-symbols 01-symbols.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 0 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01" as &[u8], b"\x02" as &[u8], b"\x03" as &[u8], b"\x04" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x02" as &[u8], b"\x02\x03" as &[u8], b"\x03\x04" as &[u8], b"\x04\x05" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x02" as &[u8], b"\x01\x02\x03" as &[u8], b"\x01\x03\x04" as &[u8], b"\x01\x04\x05" as &[u8], b"\x02\x01\x03" as &[u8], b"\x02\x02\x04" as &[u8], b"\x02\x03\x05" as &[u8], b"\x02\x04\x06" as &[u8], b"\x03\x01\x04" as &[u8], b"\x03\x02\x05" as &[u8], b"\x03\x03\x06" as &[u8], b"\x03\x04\x07" as &[u8], b"\x04\x01\x05" as &[u8], b"\x04\x02\x06" as &[u8], b"\x04\x03\x07" as &[u8], b"\x04\x04\x08" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01\x00" as &[u8], b"\x02\x01\x01" as &[u8], b"\x02\x02\x00" as &[u8], b"\x03\x01\x02" as &[u8], b"\x03\x02\x01" as &[u8], b"\x03\x03\x00" as &[u8], b"\x04\x01\x03" as &[u8], b"\x04\x02\x02" as &[u8], b"\x04\x03\x01" as &[u8], b"\x04\x04\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8], b"\x01\x02" as &[u8], b"\x01\x03" as &[u8], b"\x01\x04" as &[u8], b"\x02\x01" as &[u8], b"\x02\x02" as &[u8], b"\x02\x03" as &[u8], b"\x02\x04" as &[u8], b"\x03\x01" as &[u8], b"\x03\x02" as &[u8], b"\x03\x03" as &[u8], b"\x03\x04" as &[u8], b"\x04\x01" as &[u8], b"\x04\x02" as &[u8], b"\x04\x03" as &[u8], b"\x04\x04" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x03" as &[u8], b"\x02\x04" as &[u8], b"\x03\x05" as &[u8], b"\x04\x06" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x01" as &[u8], b"\x02\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x04" as &[u8], b"\x02\x05" as &[u8], b"\x03\x06" as &[u8], b"\x04\x07" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x02" as &[u8], b"\x02\x01" as &[u8], b"\x03\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x05" as &[u8], b"\x02\x06" as &[u8], b"\x03\x07" as &[u8], b"\x04\x08" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x01\x03" as &[u8], b"\x02\x02" as &[u8], b"\x03\x01" as &[u8], b"\x04\x00" as &[u8]]));

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let mut z13 = L0.read_zipper();
    let mut z20 = L1.read_zipper();
    let mut z21 = L2.read_zipper();
    let mut z24 = L3.read_zipper();
    let mut z25 = L4.read_zipper();
    let mut s7 = zp::Space::new();
    {
      let mut wz8 = s7.write_zipper();
      {
        let mut rz9 = L0.read_zipper();
        for h10 in (rz9.child_mask()).iter() {
          rt.tick();
          wz8.descend_to_byte(h10);
          let hp17 = [h10];
          let mut s11 = zp::Space::new();
          {
            let mut wz12 = s11.write_zipper();
            for h14 in (z13.child_mask()).iter() {
              rt.tick();
              let hp15 = [h14];
              let p16 = [0x01, h14];
              wz12.descend_to(&p16);
              wz12.set_val(());
              wz12.ascend(2);
              wz12.descend_to(&hp15);
              wz12.descend_to(&hp17);
              wz12.set_val(());
              wz12.ascend(1);
              wz12.ascend(1);
              let mut s18 = zp::Space::new();
              {
                let mut wz19 = s18.write_zipper();
                z20.descend_to(&hp15);
                wz19.join_into(&z20);
                z20.ascend(1);
                z21.descend_to(&hp15);
                wz19.join_into(&z21);
                z21.ascend(1);
              }
              let mut s22 = zp::Space::new();
              {
                let mut wz23 = s22.write_zipper();
                z24.descend_to(&hp17);
                z24.descend_to(&hp15);
                wz23.join_into(&z24);
                z24.ascend(1 + 1);
                z25.descend_to(&hp17);
                z25.descend_to(&hp15);
                wz23.join_into(&z25);
                z25.ascend(1 + 1);
              }
              zp::cat_into(&mut wz12, &s18, &s22);
            }
          }
          let s26 = zp::inter(&s11, &L5);
          wz8.join_map_into(s26);
          wz8.ascend_byte();
        }
      }
    }
    let mut z47 = L6.read_zipper();
    let mut z48 = L7.read_zipper();
    let mut s36 = zp::Space::new();
    {
      let mut wz37 = s36.write_zipper();
      for h38 in (z13.child_mask()).iter() {
        rt.tick();
        wz37.descend_to_byte(h38);
        let hp44 = [h38];
        let mut s39 = zp::Space::new();
        {
          let mut wz40 = s39.write_zipper();
          for h41 in (z13.child_mask()).iter() {
            rt.tick();
            let hp42 = [h41];
            let p43 = [0x02, h41];
            wz40.descend_to(&p43);
            wz40.set_val(());
            wz40.ascend(2);
            wz40.descend_to(&hp42);
            wz40.descend_to(&hp44);
            wz40.set_val(());
            wz40.ascend(1);
            wz40.ascend(1);
            let mut s45 = zp::Space::new();
            {
              let mut wz46 = s45.write_zipper();
              z47.descend_to(&hp42);
              wz46.join_into(&z47);
              z47.ascend(1);
              z48.descend_to(&hp42);
              wz46.join_into(&z48);
              z48.ascend(1);
            }
            let mut s49 = zp::Space::new();
            {
              let mut wz50 = s49.write_zipper();
              z24.descend_to(&hp44);
              z24.descend_to(&hp42);
              wz50.join_into(&z24);
              z24.ascend(1 + 1);
              z25.descend_to(&hp44);
              z25.descend_to(&hp42);
              wz50.join_into(&z25);
              z25.ascend(1 + 1);
            }
            zp::cat_into(&mut wz40, &s45, &s49);
          }
        }
        let s51 = zp::inter(&s39, &L5);
        wz37.join_map_into(s51);
        wz37.ascend_byte();
      }
    }
    let mut z52 = s36.read_zipper();
    let mut s5 = zp::Space::new();
    {
      let mut wz6 = s5.write_zipper();
      {
        let mut rz27 = s7.read_zipper();
        for h28 in (rz27.child_mask()).iter() {
          rt.tick();
          rz27.descend_to_byte(h28);
          rz27.descend_to(b"\x02");
          let s29 = rz27.make_map();
          rz27.ascend(1);
          let s30 = zp::sub(&L0, &s29);
          let hp34 = [h28];
          {
            let mut rz31 = s30.read_zipper();
            for h32 in (rz31.child_mask()).iter() {
              rt.tick();
              let hp33 = [h32];
              let p35 = [h32, h28];
              wz6.descend_to(&p35);
              z52.descend_to(&hp33);
              wz6.join_into(&z52);
              z52.ascend(1);
              wz6.join_into(&rz27);
              wz6.ascend(2);
            }
          }
          rz27.ascend_byte();
        }
      }
    }
    let mut z75 = L8.read_zipper();
    let mut z76 = L9.read_zipper();
    let mut s64 = zp::Space::new();
    {
      let mut wz65 = s64.write_zipper();
      for h66 in (z13.child_mask()).iter() {
        rt.tick();
        wz65.descend_to_byte(h66);
        let hp72 = [h66];
        let mut s67 = zp::Space::new();
        {
          let mut wz68 = s67.write_zipper();
          for h69 in (z13.child_mask()).iter() {
            rt.tick();
            let hp70 = [h69];
            let p71 = [0x03, h69];
            wz68.descend_to(&p71);
            wz68.set_val(());
            wz68.ascend(2);
            wz68.descend_to(&hp70);
            wz68.descend_to(&hp72);
            wz68.set_val(());
            wz68.ascend(1);
            wz68.ascend(1);
            let mut s73 = zp::Space::new();
            {
              let mut wz74 = s73.write_zipper();
              z75.descend_to(&hp70);
              wz74.join_into(&z75);
              z75.ascend(1);
              z76.descend_to(&hp70);
              wz74.join_into(&z76);
              z76.ascend(1);
            }
            let mut s77 = zp::Space::new();
            {
              let mut wz78 = s77.write_zipper();
              z24.descend_to(&hp72);
              z24.descend_to(&hp70);
              wz78.join_into(&z24);
              z24.ascend(1 + 1);
              z25.descend_to(&hp72);
              z25.descend_to(&hp70);
              wz78.join_into(&z25);
              z25.ascend(1 + 1);
            }
            zp::cat_into(&mut wz68, &s73, &s77);
          }
        }
        let s79 = zp::inter(&s67, &L5);
        wz65.join_map_into(s79);
        wz65.ascend_byte();
      }
    }
    let mut z80 = s64.read_zipper();
    let mut s3 = zp::Space::new();
    {
      let mut wz4 = s3.write_zipper();
      {
        let mut rz53 = s5.read_zipper();
        for h54 in (rz53.child_mask()).iter() {
          rt.tick();
          rz53.descend_to_byte(h54);
          let hp61 = [h54];
          for h55 in (rz53.child_mask()).iter() {
            rt.tick();
            rz53.descend_to_byte(h55);
            rz53.descend_to(b"\x03");
            let s56 = rz53.make_map();
            rz53.ascend(1);
            let s57 = zp::sub(&L0, &s56);
            let hp62 = [h55];
            {
              let mut rz58 = s57.read_zipper();
              for h59 in (rz58.child_mask()).iter() {
                rt.tick();
                let hp60 = [h59];
                let p63 = [h59, h54, h55];
                wz4.descend_to(&p63);
                z80.descend_to(&hp60);
                wz4.join_into(&z80);
                z80.ascend(1);
                wz4.join_into(&rz53);
                wz4.ascend(3);
              }
            }
            rz53.ascend_byte();
          }
          rz53.ascend_byte();
        }
      }
    }
    let mut z105 = L10.read_zipper();
    let mut z106 = L11.read_zipper();
    let mut s94 = zp::Space::new();
    {
      let mut wz95 = s94.write_zipper();
      for h96 in (z13.child_mask()).iter() {
        rt.tick();
        wz95.descend_to_byte(h96);
        let hp102 = [h96];
        let mut s97 = zp::Space::new();
        {
          let mut wz98 = s97.write_zipper();
          for h99 in (z13.child_mask()).iter() {
            rt.tick();
            let hp100 = [h99];
            let p101 = [0x04, h99];
            wz98.descend_to(&p101);
            wz98.set_val(());
            wz98.ascend(2);
            wz98.descend_to(&hp100);
            wz98.descend_to(&hp102);
            wz98.set_val(());
            wz98.ascend(1);
            wz98.ascend(1);
            let mut s103 = zp::Space::new();
            {
              let mut wz104 = s103.write_zipper();
              z105.descend_to(&hp100);
              wz104.join_into(&z105);
              z105.ascend(1);
              z106.descend_to(&hp100);
              wz104.join_into(&z106);
              z106.ascend(1);
            }
            let mut s107 = zp::Space::new();
            {
              let mut wz108 = s107.write_zipper();
              z24.descend_to(&hp102);
              z24.descend_to(&hp100);
              wz108.join_into(&z24);
              z24.ascend(1 + 1);
              z25.descend_to(&hp102);
              z25.descend_to(&hp100);
              wz108.join_into(&z25);
              z25.ascend(1 + 1);
            }
            zp::cat_into(&mut wz98, &s103, &s107);
          }
        }
        let s109 = zp::inter(&s97, &L5);
        wz95.join_map_into(s109);
        wz95.ascend_byte();
      }
    }
    let mut z110 = s94.read_zipper();
    let mut s1 = zp::Space::new();
    {
      let mut wz2 = s1.write_zipper();
      {
        let mut rz81 = s3.read_zipper();
        for h82 in (rz81.child_mask()).iter() {
          rt.tick();
          rz81.descend_to_byte(h82);
          let hp90 = [h82];
          for h83 in (rz81.child_mask()).iter() {
            rt.tick();
            rz81.descend_to_byte(h83);
            let hp91 = [h83];
            for h84 in (rz81.child_mask()).iter() {
              rt.tick();
              rz81.descend_to_byte(h84);
              rz81.descend_to(b"\x04");
              let s85 = rz81.make_map();
              rz81.ascend(1);
              let s86 = zp::sub(&L0, &s85);
              let hp92 = [h84];
              {
                let mut rz87 = s86.read_zipper();
                for h88 in (rz87.child_mask()).iter() {
                  rt.tick();
                  let hp89 = [h88];
                  let p93 = [h88, h82, h83, h84];
                  wz2.descend_to(&p93);
                  z110.descend_to(&hp89);
                  wz2.join_into(&z110);
                  z110.ascend(1);
                  wz2.join_into(&rz81);
                  wz2.ascend(4);
                }
              }
              rz81.ascend_byte();
            }
            rz81.ascend_byte();
          }
          rz81.ascend_byte();
        }
      }
    }
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "29251496c4932bba0845", init: p0::init, run: p0::run, refs: 0, mens: 0 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
