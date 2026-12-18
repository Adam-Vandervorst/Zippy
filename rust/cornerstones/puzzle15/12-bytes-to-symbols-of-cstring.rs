// cornerstone puzzle15: one BFS expansion of the 15-puzzle: n-ary iterations, `superpose`/`collapse` routines
// target bytes->symbols(cstring) (symbols dialect), compiled from the optimized graph in 12-bytes-to-symbols-of-cstring.graph; program key 360152f48d08893b6e5a
// constants and literals are in the code; inputs, bound by position from 12-bytes-to-symbols-of-cstring.dat (`C <id> <program> <repetitions>`, then R/M lines, `E`):
//   M[0] = S"frontier", 1 paths
// value: 2 paths
// build: rustc --edition 2024 -C opt-level=2 -C target-cpu=native --extern zippy_pm=$ZIPPY_PM/libzippy_pm.rlib -L dependency=$ZIPPY_PM/deps 12-bytes-to-symbols-of-cstring.rs -o 12-bytes-to-symbols-of-cstring
// run:   ./12-bytes-to-symbols-of-cstring 12-bytes-to-symbols-of-cstring.dat [--counts | --check]

use zippy_pm as zp;

mod p0 {
use zippy_pm as zp;
use zippy_pm::prelude::*;

// inputs: 0 paths, 1 spaces
static L0: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x01\x00" as &[u8]]));
static L1: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x00" as &[u8]]));
static L2: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x03\x00" as &[u8]]));
static L3: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x04\x00" as &[u8]]));
static L4: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x05\x00" as &[u8]]));
static L5: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x06\x00" as &[u8]]));
static L6: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x07\x00" as &[u8]]));
static L7: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x08\x00" as &[u8]]));
static L8: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x09\x00" as &[u8]]));
static L9: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x0a\x00" as &[u8]]));
static L10: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x01\x00" as &[u8]]));
static L11: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x02\x00" as &[u8]]));
static L12: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x03\x00" as &[u8]]));
static L13: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x04\x00" as &[u8]]));
static L14: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x05\x00" as &[u8]]));
static L15: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x06\x00" as &[u8]]));
static L16: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x01\x00\x0c\x02\x00\x0c\x01\x00\x0c\x02\x00" as &[u8], b"\x0c\x01\x00\x0c\x02\x00\x0c\x02\x00\x0c\x01\x00" as &[u8], b"\x0c\x01\x00\x0c\x05\x00\x0c\x01\x00\x0c\x05\x00" as &[u8], b"\x0c\x01\x00\x0c\x05\x00\x0c\x05\x00\x0c\x01\x00" as &[u8], b"\x0c\x02\x00\x0c\x01\x00\x0c\x01\x00\x0c\x02\x00" as &[u8], b"\x0c\x02\x00\x0c\x01\x00\x0c\x02\x00\x0c\x01\x00" as &[u8], b"\x0c\x02\x00\x0c\x03\x00\x0c\x02\x00\x0c\x03\x00" as &[u8], b"\x0c\x02\x00\x0c\x03\x00\x0c\x03\x00\x0c\x02\x00" as &[u8], b"\x0c\x02\x00\x0c\x06\x00\x0c\x02\x00\x0c\x06\x00" as &[u8], b"\x0c\x02\x00\x0c\x06\x00\x0c\x06\x00\x0c\x02\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x02\x02\x00\x0c\x02\x01\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x02\x02\x00\x0c\x02\x02\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x02\x05\x00\x0c\x02\x01\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x02\x05\x00\x0c\x02\x05\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x07\x00\x0c\x02\x01\x00\x0c\x07\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x07\x00\x0c\x07\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x0a\x00\x0c\x02\x01\x00\x0c\x0a\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x0a\x00\x0c\x0a\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x02\x01\x00\x0c\x02\x01\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x02\x01\x00\x0c\x02\x02\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x02\x06\x00\x0c\x02\x02\x00\x0c\x02\x06\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x02\x06\x00\x0c\x02\x06\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x08\x00\x0c\x02\x02\x00\x0c\x08\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x08\x00\x0c\x08\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x03\x00\x0c\x02\x04\x00\x0c\x02\x03\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x03\x00\x0c\x02\x04\x00\x0c\x02\x04\x00\x0c\x02\x03\x00" as &[u8], b"\x0c\x02\x03\x00\x0c\x09\x00\x0c\x02\x03\x00\x0c\x09\x00" as &[u8], b"\x0c\x02\x03\x00\x0c\x09\x00\x0c\x09\x00\x0c\x02\x03\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x02\x03\x00\x0c\x02\x03\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x02\x03\x00\x0c\x02\x04\x00\x0c\x02\x03\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x02\x05\x00\x0c\x02\x04\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x02\x05\x00\x0c\x02\x05\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x0a\x00\x0c\x02\x04\x00\x0c\x0a\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x0a\x00\x0c\x0a\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x01\x00\x0c\x02\x01\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x01\x00\x0c\x02\x05\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x04\x00\x0c\x02\x04\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x04\x00\x0c\x02\x05\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x06\x00\x0c\x02\x05\x00\x0c\x02\x06\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x06\x00\x0c\x02\x06\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x06\x00\x0c\x02\x02\x00\x0c\x02\x02\x00\x0c\x02\x06\x00" as &[u8], b"\x0c\x02\x06\x00\x0c\x02\x02\x00\x0c\x02\x06\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x06\x00\x0c\x02\x05\x00\x0c\x02\x05\x00\x0c\x02\x06\x00" as &[u8], b"\x0c\x02\x06\x00\x0c\x02\x05\x00\x0c\x02\x06\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x03\x00\x0c\x02\x00\x0c\x02\x00\x0c\x03\x00" as &[u8], b"\x0c\x03\x00\x0c\x02\x00\x0c\x03\x00\x0c\x02\x00" as &[u8], b"\x0c\x03\x00\x0c\x04\x00\x0c\x03\x00\x0c\x04\x00" as &[u8], b"\x0c\x03\x00\x0c\x04\x00\x0c\x04\x00\x0c\x03\x00" as &[u8], b"\x0c\x03\x00\x0c\x07\x00\x0c\x03\x00\x0c\x07\x00" as &[u8], b"\x0c\x03\x00\x0c\x07\x00\x0c\x07\x00\x0c\x03\x00" as &[u8], b"\x0c\x04\x00\x0c\x03\x00\x0c\x03\x00\x0c\x04\x00" as &[u8], b"\x0c\x04\x00\x0c\x03\x00\x0c\x04\x00\x0c\x03\x00" as &[u8], b"\x0c\x04\x00\x0c\x08\x00\x0c\x04\x00\x0c\x08\x00" as &[u8], b"\x0c\x04\x00\x0c\x08\x00\x0c\x08\x00\x0c\x04\x00" as &[u8], b"\x0c\x05\x00\x0c\x01\x00\x0c\x01\x00\x0c\x05\x00" as &[u8], b"\x0c\x05\x00\x0c\x01\x00\x0c\x05\x00\x0c\x01\x00" as &[u8], b"\x0c\x05\x00\x0c\x06\x00\x0c\x05\x00\x0c\x06\x00" as &[u8], b"\x0c\x05\x00\x0c\x06\x00\x0c\x06\x00\x0c\x05\x00" as &[u8], b"\x0c\x05\x00\x0c\x09\x00\x0c\x05\x00\x0c\x09\x00" as &[u8], b"\x0c\x05\x00\x0c\x09\x00\x0c\x09\x00\x0c\x05\x00" as &[u8], b"\x0c\x06\x00\x0c\x02\x00\x0c\x02\x00\x0c\x06\x00" as &[u8], b"\x0c\x06\x00\x0c\x02\x00\x0c\x06\x00\x0c\x02\x00" as &[u8], b"\x0c\x06\x00\x0c\x05\x00\x0c\x05\x00\x0c\x06\x00" as &[u8], b"\x0c\x06\x00\x0c\x05\x00\x0c\x06\x00\x0c\x05\x00" as &[u8], b"\x0c\x06\x00\x0c\x07\x00\x0c\x06\x00\x0c\x07\x00" as &[u8], b"\x0c\x06\x00\x0c\x07\x00\x0c\x07\x00\x0c\x06\x00" as &[u8], b"\x0c\x06\x00\x0c\x0a\x00\x0c\x06\x00\x0c\x0a\x00" as &[u8], b"\x0c\x06\x00\x0c\x0a\x00\x0c\x0a\x00\x0c\x06\x00" as &[u8], b"\x0c\x07\x00\x0c\x02\x01\x00\x0c\x02\x01\x00\x0c\x07\x00" as &[u8], b"\x0c\x07\x00\x0c\x02\x01\x00\x0c\x07\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x07\x00\x0c\x03\x00\x0c\x03\x00\x0c\x07\x00" as &[u8], b"\x0c\x07\x00\x0c\x03\x00\x0c\x07\x00\x0c\x03\x00" as &[u8], b"\x0c\x07\x00\x0c\x06\x00\x0c\x06\x00\x0c\x07\x00" as &[u8], b"\x0c\x07\x00\x0c\x06\x00\x0c\x07\x00\x0c\x06\x00" as &[u8], b"\x0c\x07\x00\x0c\x08\x00\x0c\x07\x00\x0c\x08\x00" as &[u8], b"\x0c\x07\x00\x0c\x08\x00\x0c\x08\x00\x0c\x07\x00" as &[u8], b"\x0c\x08\x00\x0c\x02\x02\x00\x0c\x02\x02\x00\x0c\x08\x00" as &[u8], b"\x0c\x08\x00\x0c\x02\x02\x00\x0c\x08\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x08\x00\x0c\x04\x00\x0c\x04\x00\x0c\x08\x00" as &[u8], b"\x0c\x08\x00\x0c\x04\x00\x0c\x08\x00\x0c\x04\x00" as &[u8], b"\x0c\x08\x00\x0c\x07\x00\x0c\x07\x00\x0c\x08\x00" as &[u8], b"\x0c\x08\x00\x0c\x07\x00\x0c\x08\x00\x0c\x07\x00" as &[u8], b"\x0c\x09\x00\x0c\x02\x03\x00\x0c\x02\x03\x00\x0c\x09\x00" as &[u8], b"\x0c\x09\x00\x0c\x02\x03\x00\x0c\x09\x00\x0c\x02\x03\x00" as &[u8], b"\x0c\x09\x00\x0c\x05\x00\x0c\x05\x00\x0c\x09\x00" as &[u8], b"\x0c\x09\x00\x0c\x05\x00\x0c\x09\x00\x0c\x05\x00" as &[u8], b"\x0c\x09\x00\x0c\x0a\x00\x0c\x09\x00\x0c\x0a\x00" as &[u8], b"\x0c\x09\x00\x0c\x0a\x00\x0c\x0a\x00\x0c\x09\x00" as &[u8], b"\x0c\x0a\x00\x0c\x02\x01\x00\x0c\x02\x01\x00\x0c\x0a\x00" as &[u8], b"\x0c\x0a\x00\x0c\x02\x01\x00\x0c\x0a\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x0a\x00\x0c\x02\x04\x00\x0c\x02\x04\x00\x0c\x0a\x00" as &[u8], b"\x0c\x0a\x00\x0c\x02\x04\x00\x0c\x0a\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x0a\x00\x0c\x06\x00\x0c\x06\x00\x0c\x0a\x00" as &[u8], b"\x0c\x0a\x00\x0c\x06\x00\x0c\x0a\x00\x0c\x06\x00" as &[u8], b"\x0c\x0a\x00\x0c\x09\x00\x0c\x09\x00\x0c\x0a\x00" as &[u8], b"\x0c\x0a\x00\x0c\x09\x00\x0c\x0a\x00\x0c\x09\x00" as &[u8]]));
static L17: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x01\x00\x0c\x01\x00" as &[u8], b"\x0c\x02\x00\x0c\x02\x00" as &[u8], b"\x0c\x02\x01\x00\x0c\x02\x01\x00" as &[u8], b"\x0c\x02\x02\x00\x0c\x02\x02\x00" as &[u8], b"\x0c\x02\x03\x00\x0c\x02\x03\x00" as &[u8], b"\x0c\x02\x04\x00\x0c\x02\x04\x00" as &[u8], b"\x0c\x02\x05\x00\x0c\x02\x05\x00" as &[u8], b"\x0c\x02\x06\x00\x0c\x02\x06\x00" as &[u8], b"\x0c\x03\x00\x0c\x03\x00" as &[u8], b"\x0c\x04\x00\x0c\x04\x00" as &[u8], b"\x0c\x05\x00\x0c\x05\x00" as &[u8], b"\x0c\x06\x00\x0c\x06\x00" as &[u8], b"\x0c\x07\x00\x0c\x07\x00" as &[u8], b"\x0c\x08\x00\x0c\x08\x00" as &[u8], b"\x0c\x09\x00\x0c\x09\x00" as &[u8], b"\x0c\x0a\x00\x0c\x0a\x00" as &[u8]]));
static L18: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x01\x00\x0b\x00" as &[u8]]));
static L19: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x00\x0b\x00" as &[u8]]));
static L20: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x03\x00\x0b\x00" as &[u8]]));
static L21: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x04\x00\x0b\x00" as &[u8]]));
static L22: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x05\x00\x0b\x00" as &[u8]]));
static L23: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x06\x00\x0b\x00" as &[u8]]));
static L24: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x07\x00\x0b\x00" as &[u8]]));
static L25: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x08\x00\x0b\x00" as &[u8]]));
static L26: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x09\x00\x0b\x00" as &[u8]]));
static L27: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x0a\x00\x0b\x00" as &[u8]]));
static L28: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x01\x00\x0b\x00" as &[u8]]));
static L29: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x02\x00\x0b\x00" as &[u8]]));
static L30: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x03\x00\x0b\x00" as &[u8]]));
static L31: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x04\x00\x0b\x00" as &[u8]]));
static L32: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x05\x00\x0b\x00" as &[u8]]));
static L33: std::sync::LazyLock<zp::Space> = std::sync::LazyLock::new(|| zp::lit(&[b"\x0c\x02\x06\x00\x0b\x00" as &[u8]]));

fn r0(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d5 = b0.path().len();
    rt.enter();
    let mut z40 = L16.read_zipper();
    let mut s2 = zp::Space::new();
    {
      let mut wz3 = s2.write_zipper();
      for h4 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h4);
        let p6 = zp::cat_path(&b0.path()[n0..d5], b"\x00");
        let s7 = zp::single(&p6);
        let s8 = zp::inter(&s7, &L0);
        let s9 = r2(rt, &mut s8.read_zipper());
        let s10 = zp::inter(&s7, &L1);
        let s11 = r2(rt, &mut s10.read_zipper());
        let s12 = zp::inter(&s7, &L2);
        let s13 = r2(rt, &mut s12.read_zipper());
        let s14 = zp::inter(&s7, &L3);
        let s15 = r2(rt, &mut s14.read_zipper());
        let s16 = zp::inter(&s7, &L4);
        let s17 = r2(rt, &mut s16.read_zipper());
        let s18 = zp::inter(&s7, &L5);
        let s19 = r2(rt, &mut s18.read_zipper());
        let s20 = zp::inter(&s7, &L6);
        let s21 = r2(rt, &mut s20.read_zipper());
        let s22 = zp::inter(&s7, &L7);
        let s23 = r2(rt, &mut s22.read_zipper());
        let s24 = zp::inter(&s7, &L8);
        let s25 = r2(rt, &mut s24.read_zipper());
        let s26 = zp::inter(&s7, &L9);
        let s27 = r2(rt, &mut s26.read_zipper());
        let s28 = zp::inter(&s7, &L10);
        let s29 = r2(rt, &mut s28.read_zipper());
        let s30 = zp::inter(&s7, &L11);
        let s31 = r2(rt, &mut s30.read_zipper());
        let s32 = zp::inter(&s7, &L12);
        let s33 = r2(rt, &mut s32.read_zipper());
        let s34 = zp::inter(&s7, &L13);
        let s35 = r2(rt, &mut s34.read_zipper());
        let s36 = zp::inter(&s7, &L14);
        let s37 = r2(rt, &mut s36.read_zipper());
        let s38 = zp::inter(&s7, &L15);
        let s39 = r2(rt, &mut s38.read_zipper());
        let s41 = r3(rt, 0, &mut z40);
        let s42 = r1(rt, d5 + 1, &p6, &mut *b0, &s9, &s11, &s13, &s15, &s17, &s19, &s21, &s23, &s25, &s27, &s29, &s31, &s33, &s35, &s37, &s39, &mut { let mut z = s41.read_zipper(); z.descend_to(&p6); z }, &mut s41.read_zipper());
        wz3.join_map_into(s42);
        b0.ascend_byte();
      }
      for h43 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h43);
        let s44 = r0(rt, n0, &mut *b0);
        wz3.join_map_into(s44);
        b0.ascend_byte();
      }
    }
    let res45 = s2;
    rt.leave();
    res45
}

fn r1(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d49 = b0.path().len();
    rt.enter();
    let mut s46 = zp::Space::new();
    {
      let mut wz47 = s46.write_zipper();
      for h48 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h48);
        let p50 = zp::cat_path(&b0.path()[n0..d49], b"\x00");
        let s51 = r4(rt, d49 + 1, &p50, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz47.join_map_into(s51);
        b0.ascend_byte();
      }
      for h52 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h52);
        let s53 = r1(rt, n0, a1, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz47.join_map_into(s53);
        b0.ascend_byte();
      }
    }
    let res54 = s46;
    rt.leave();
    res54
}

fn r2(rt: &mut zp::Rt, b0: &mut zp::Rz<'_>) -> zp::Space {
    rt.enter();
    let mut s55 = zp::Space::new();
    {
      let mut wz56 = s55.write_zipper();
      for h57 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h57);
        wz56.join_into(&*b0);
        b0.ascend_byte();
      }
      for h58 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h58);
        let s59 = r2(rt, &mut *b0);
        wz56.join_map_into(s59);
        b0.ascend_byte();
      }
    }
    let res60 = s55;
    rt.leave();
    res60
}

fn r3(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d64 = b0.path().len();
    rt.enter();
    let mut s61 = zp::Space::new();
    {
      let mut wz62 = s61.write_zipper();
      for h63 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h63);
        let p65 = zp::cat_path(&b0.path()[n0..d64], b"\x00");
        let s66 = r5(rt, d64 + 1, &p65, &mut *b0);
        wz62.join_map_into(s66);
        b0.ascend_byte();
      }
      for h67 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h67);
        let s68 = r3(rt, n0, &mut *b0);
        wz62.join_map_into(s68);
        b0.ascend_byte();
      }
    }
    let res69 = s61;
    rt.leave();
    res69
}

fn r4(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d73 = b0.path().len();
    rt.enter();
    let mut s70 = zp::Space::new();
    {
      let mut wz71 = s70.write_zipper();
      for h72 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h72);
        let p74 = zp::cat_path(&b0.path()[n0..d73], b"\x00");
        let s75 = r6(rt, d73 + 1, a1, &p74, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz71.join_map_into(s75);
        b0.ascend_byte();
      }
      for h76 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h76);
        let s77 = r4(rt, n0, a1, a2, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz71.join_map_into(s77);
        b0.ascend_byte();
      }
    }
    let res78 = s70;
    rt.leave();
    res78
}

fn r5(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d82 = b0.path().len();
    rt.enter();
    let mut s79 = zp::Space::new();
    {
      let mut wz80 = s79.write_zipper();
      for h81 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h81);
        let p83 = zp::cat_path(&b0.path()[n0..d82], b"\x00");
        let p84 = zp::cat_path(a1, &p83);
        wz80.descend_to(&p84);
        let s85 = r7(rt, d82 + 1, &mut *b0);
        let s86 = zp::raf(&L17, &s85);
        wz80.join_map_into(s86);
        wz80.join_into(&*b0);
        wz80.ascend((&p84).len());
        b0.ascend_byte();
      }
      for h87 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h87);
        let s88 = r5(rt, n0, a1, &mut *b0);
        wz80.join_map_into(s88);
        b0.ascend_byte();
      }
    }
    let res89 = s79;
    rt.leave();
    res89
}

fn r6(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d93 = b0.path().len();
    rt.enter();
    let mut s90 = zp::Space::new();
    {
      let mut wz91 = s90.write_zipper();
      for h92 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h92);
        let p94 = zp::cat_path(&b0.path()[n0..d93], b"\x00");
        let s95 = r8(rt, d93 + 1, a1, a2, &p94, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz91.join_map_into(s95);
        b0.ascend_byte();
      }
      for h96 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h96);
        let s97 = r6(rt, n0, a1, a2, a3, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz91.join_map_into(s97);
        b0.ascend_byte();
      }
    }
    let res98 = s90;
    rt.leave();
    res98
}

fn r7(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d102 = b0.path().len();
    rt.enter();
    let mut s99 = zp::Space::new();
    {
      let mut wz100 = s99.write_zipper();
      for h101 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h101);
        let s103 = r7(rt, n0, &mut *b0);
        wz100.join_map_into(s103);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p104 = zp::cat_path(&b0.path()[n0..d102], b"\x00");
        wz100.descend_to(&p104);
        wz100.set_val(());
        wz100.ascend((&p104).len());
      }
    }
    let res105 = s99;
    rt.leave();
    res105
}

fn r8(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d109 = b0.path().len();
    rt.enter();
    let mut s106 = zp::Space::new();
    {
      let mut wz107 = s106.write_zipper();
      for h108 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h108);
        let p110 = zp::cat_path(&b0.path()[n0..d109], b"\x00");
        let s111 = r9(rt, d109 + 1, a1, a2, a3, &p110, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz107.join_map_into(s111);
        b0.ascend_byte();
      }
      for h112 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h112);
        let s113 = r8(rt, n0, a1, a2, a3, a4, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz107.join_map_into(s113);
        b0.ascend_byte();
      }
    }
    let res114 = s106;
    rt.leave();
    res114
}

fn r9(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d118 = b0.path().len();
    rt.enter();
    let mut s115 = zp::Space::new();
    {
      let mut wz116 = s115.write_zipper();
      for h117 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h117);
        let p119 = zp::cat_path(&b0.path()[n0..d118], b"\x00");
        let s120 = r10(rt, d118 + 1, a1, a2, a3, a4, &p119, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz116.join_map_into(s120);
        b0.ascend_byte();
      }
      for h121 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h121);
        let s122 = r9(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz116.join_map_into(s122);
        b0.ascend_byte();
      }
    }
    let res123 = s115;
    rt.leave();
    res123
}

fn r10(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d127 = b0.path().len();
    rt.enter();
    let mut s124 = zp::Space::new();
    {
      let mut wz125 = s124.write_zipper();
      for h126 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h126);
        let p128 = zp::cat_path(&b0.path()[n0..d127], b"\x00");
        let s129 = r11(rt, d127 + 1, a1, a2, a3, a4, a5, &p128, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz125.join_map_into(s129);
        b0.ascend_byte();
      }
      for h130 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h130);
        let s131 = r10(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz125.join_map_into(s131);
        b0.ascend_byte();
      }
    }
    let res132 = s124;
    rt.leave();
    res132
}

fn r11(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d136 = b0.path().len();
    rt.enter();
    let mut s133 = zp::Space::new();
    {
      let mut wz134 = s133.write_zipper();
      for h135 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h135);
        let p137 = zp::cat_path(&b0.path()[n0..d136], b"\x00");
        let s138 = r12(rt, d136 + 1, a1, a2, a3, a4, a5, a6, &p137, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz134.join_map_into(s138);
        b0.ascend_byte();
      }
      for h139 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h139);
        let s140 = r11(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz134.join_map_into(s140);
        b0.ascend_byte();
      }
    }
    let res141 = s133;
    rt.leave();
    res141
}

fn r12(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d145 = b0.path().len();
    rt.enter();
    let mut s142 = zp::Space::new();
    {
      let mut wz143 = s142.write_zipper();
      for h144 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h144);
        let p146 = zp::cat_path(&b0.path()[n0..d145], b"\x00");
        let s147 = r13(rt, d145 + 1, a1, a2, a3, a4, a5, a6, a7, &p146, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz143.join_map_into(s147);
        b0.ascend_byte();
      }
      for h148 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h148);
        let s149 = r12(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz143.join_map_into(s149);
        b0.ascend_byte();
      }
    }
    let res150 = s142;
    rt.leave();
    res150
}

fn r13(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d154 = b0.path().len();
    rt.enter();
    let mut s151 = zp::Space::new();
    {
      let mut wz152 = s151.write_zipper();
      for h153 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h153);
        let p155 = zp::cat_path(&b0.path()[n0..d154], b"\x00");
        let s156 = r14(rt, d154 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p155, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz152.join_map_into(s156);
        b0.ascend_byte();
      }
      for h157 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h157);
        let s158 = r13(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz152.join_map_into(s158);
        b0.ascend_byte();
      }
    }
    let res159 = s151;
    rt.leave();
    res159
}

fn r14(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d163 = b0.path().len();
    rt.enter();
    let mut s160 = zp::Space::new();
    {
      let mut wz161 = s160.write_zipper();
      for h162 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h162);
        let p164 = zp::cat_path(&b0.path()[n0..d163], b"\x00");
        let s165 = r15(rt, d163 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p164, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz161.join_map_into(s165);
        b0.ascend_byte();
      }
      for h166 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h166);
        let s167 = r14(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz161.join_map_into(s167);
        b0.ascend_byte();
      }
    }
    let res168 = s160;
    rt.leave();
    res168
}

fn r15(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d172 = b0.path().len();
    rt.enter();
    let mut s169 = zp::Space::new();
    {
      let mut wz170 = s169.write_zipper();
      for h171 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h171);
        let p173 = zp::cat_path(&b0.path()[n0..d172], b"\x00");
        let s174 = r16(rt, d172 + 1, a1, a2, &p173, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz170.join_map_into(s174);
        b0.ascend_byte();
      }
      for h175 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h175);
        let s176 = r15(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz170.join_map_into(s176);
        b0.ascend_byte();
      }
    }
    let res177 = s169;
    rt.leave();
    res177
}

fn r16(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d181 = b0.path().len();
    rt.enter();
    let mut s178 = zp::Space::new();
    {
      let mut wz179 = s178.write_zipper();
      for h180 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h180);
        let p182 = zp::cat_path(&b0.path()[n0..d181], b"\x00");
        let s183 = r17(rt, d181 + 1, a1, a2, a3, &p182, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz179.join_map_into(s183);
        b0.ascend_byte();
      }
      for h184 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h184);
        let s185 = r16(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz179.join_map_into(s185);
        b0.ascend_byte();
      }
    }
    let res186 = s178;
    rt.leave();
    res186
}

fn r17(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d190 = b0.path().len();
    rt.enter();
    let mut s187 = zp::Space::new();
    {
      let mut wz188 = s187.write_zipper();
      for h189 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h189);
        let p191 = zp::cat_path(&b0.path()[n0..d190], b"\x00");
        let s192 = r18(rt, d190 + 1, a1, a2, a3, a4, &p191, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz188.join_map_into(s192);
        b0.ascend_byte();
      }
      for h193 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h193);
        let s194 = r17(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz188.join_map_into(s194);
        b0.ascend_byte();
      }
    }
    let res195 = s187;
    rt.leave();
    res195
}

fn r18(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d199 = b0.path().len();
    rt.enter();
    let mut s196 = zp::Space::new();
    {
      let mut wz197 = s196.write_zipper();
      for h198 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h198);
        let p200 = zp::cat_path(&b0.path()[n0..d199], b"\x00");
        let s201 = r19(rt, d199 + 1, a1, a2, a3, a4, a5, &p200, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz197.join_map_into(s201);
        b0.ascend_byte();
      }
      for h202 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h202);
        let s203 = r18(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz197.join_map_into(s203);
        b0.ascend_byte();
      }
    }
    let res204 = s196;
    rt.leave();
    res204
}

fn r19(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], a14: &[u8], a15: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &mut zp::Rz<'_>, b18: &mut zp::Rz<'_>) -> zp::Space {
    let d208 = b0.path().len();
    rt.enter();
    let mut s205 = zp::Space::new();
    {
      let mut wz206 = s205.write_zipper();
      for h207 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h207);
        let s209 = r19(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, &mut *b17, &mut *b18);
        wz206.join_map_into(s209);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p210 = zp::cat_path(a1, a2);
        let p211 = zp::cat_path(&p210, a7);
        let p212 = zp::cat_path(&p211, a8);
        let p213 = zp::cat_path(&p212, a9);
        let p214 = zp::cat_path(&p213, a10);
        let p215 = zp::cat_path(&p214, a11);
        let p216 = zp::cat_path(&p215, a12);
        let p217 = zp::cat_path(&p216, a13);
        let p218 = zp::cat_path(&p217, a14);
        let p219 = zp::cat_path(&p218, a3);
        let p220 = zp::cat_path(&p219, a4);
        let p221 = zp::cat_path(&p220, a5);
        let p222 = zp::cat_path(&p221, a6);
        let p223 = zp::cat_path(&b0.path()[n0..d208], b"\x00");
        let p224 = zp::cat_path(&p222, &p223);
        let s225 = zp::single(&p224);
        let s226 = r22(rt, 0, &mut s225.read_zipper());
        let s227 = zp::cat(b1, &s226);
        let s228 = r23(rt, 0, &mut s225.read_zipper());
        let s229 = zp::cat(b2, &s228);
        let s230 = r24(rt, 0, &mut s225.read_zipper());
        let s231 = zp::cat(b3, &s230);
        let s232 = r25(rt, 0, &mut s225.read_zipper());
        let s233 = zp::cat(b4, &s232);
        let s234 = r26(rt, 0, &mut s225.read_zipper());
        let s235 = zp::cat(b5, &s234);
        let s236 = r27(rt, 0, &mut s225.read_zipper());
        let s237 = zp::cat(b6, &s236);
        let s238 = r28(rt, 0, &mut s225.read_zipper());
        let s239 = zp::cat(b7, &s238);
        let s240 = r29(rt, 0, &mut s225.read_zipper());
        let s241 = zp::cat(b8, &s240);
        let s242 = r30(rt, 0, &mut s225.read_zipper());
        let s243 = zp::cat(b9, &s242);
        let s244 = r31(rt, 0, &mut s225.read_zipper());
        let s245 = zp::cat(b10, &s244);
        let s246 = r32(rt, 0, &mut s225.read_zipper());
        let s247 = zp::cat(b11, &s246);
        let s248 = r33(rt, 0, &mut s225.read_zipper());
        let s249 = zp::cat(b12, &s248);
        let s250 = r34(rt, 0, &mut s225.read_zipper());
        let s251 = zp::cat(b13, &s250);
        let s252 = r35(rt, 0, &mut s225.read_zipper());
        let s253 = zp::cat(b14, &s252);
        let s254 = r36(rt, 0, &mut s225.read_zipper());
        let s255 = zp::cat(b15, &s254);
        let s256 = r37(rt, 0, &mut s225.read_zipper());
        let s257 = zp::cat(b16, &s256);
        let mut s258 = s227.clone();
        zp::grow(&mut s258, s229.clone());
        zp::grow(&mut s258, s231.clone());
        zp::grow(&mut s258, s233.clone());
        zp::grow(&mut s258, s235.clone());
        zp::grow(&mut s258, s237.clone());
        zp::grow(&mut s258, s239.clone());
        zp::grow(&mut s258, s241.clone());
        zp::grow(&mut s258, s243.clone());
        zp::grow(&mut s258, s245.clone());
        zp::grow(&mut s258, s247.clone());
        zp::grow(&mut s258, s249.clone());
        zp::grow(&mut s258, s251.clone());
        zp::grow(&mut s258, s253.clone());
        zp::grow(&mut s258, s255.clone());
        zp::grow(&mut s258, s257.clone());
        let s259 = r21(rt, 0, a15, &mut s258.read_zipper(), &mut *b17);
        let s260 = r20(rt, 0, a15, &mut s259.read_zipper(), &mut *b18);
        wz206.join_map_into(s260);
      }
    }
    let res261 = s205;
    rt.leave();
    res261
}

fn r20(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d265 = b0.path().len();
    rt.enter();
    let mut s262 = zp::Space::new();
    {
      let mut wz263 = s262.write_zipper();
      for h264 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h264);
        let p266 = zp::cat_path(&b0.path()[n0..d265], b"\x00");
        let p267 = zp::cat_path(a1, &p266);
        let p268 = zp::cat_path(&p267, a1);
        let s269 = b0.make_map();
        b0.descend_to(b"\x0c\x02\x00");
        let s270 = b0.make_map();
        b0.ascend(3);
        b0.descend_to(b"\x0c\x03\x00");
        let s271 = b0.make_map();
        b0.ascend(3);
        let s272 = zp::cat(&s270, &s271);
        b0.descend_to(b"\x0c\x04\x00");
        let s273 = b0.make_map();
        b0.ascend(3);
        let s274 = zp::cat(&s272, &s273);
        b0.descend_to(b"\x0c\x05\x00");
        let s275 = b0.make_map();
        b0.ascend(3);
        let s276 = zp::cat(&s274, &s275);
        b0.descend_to(b"\x0c\x06\x00");
        let s277 = b0.make_map();
        b0.ascend(3);
        let s278 = zp::cat(&s276, &s277);
        b0.descend_to(b"\x0c\x07\x00");
        let s279 = b0.make_map();
        b0.ascend(3);
        let s280 = zp::cat(&s278, &s279);
        b0.descend_to(b"\x0c\x08\x00");
        let s281 = b0.make_map();
        b0.ascend(3);
        let s282 = zp::cat(&s280, &s281);
        b0.descend_to(b"\x0c\x09\x00");
        let s283 = b0.make_map();
        b0.ascend(3);
        let s284 = zp::cat(&s282, &s283);
        b0.descend_to(b"\x0c\x0a\x00");
        let s285 = b0.make_map();
        b0.ascend(3);
        let s286 = zp::cat(&s284, &s285);
        b0.descend_to(b"\x0c\x02\x01\x00");
        let s287 = b0.make_map();
        b0.ascend(4);
        let s288 = zp::cat(&s286, &s287);
        b0.descend_to(b"\x0c\x02\x02\x00");
        let s289 = b0.make_map();
        b0.ascend(4);
        let s290 = zp::cat(&s288, &s289);
        b0.descend_to(b"\x0c\x02\x03\x00");
        let s291 = b0.make_map();
        b0.ascend(4);
        let s292 = zp::cat(&s290, &s291);
        b0.descend_to(b"\x0c\x02\x04\x00");
        let s293 = b0.make_map();
        b0.ascend(4);
        let s294 = zp::cat(&s292, &s293);
        b0.descend_to(b"\x0c\x02\x05\x00");
        let s295 = b0.make_map();
        b0.ascend(4);
        let s296 = zp::cat(&s294, &s295);
        b0.descend_to(b"\x0c\x02\x06\x00");
        let s297 = b0.make_map();
        b0.ascend(4);
        let s298 = zp::cat(&s296, &s297);
        b0.descend_to(b"\x0c\x01\x00");
        let s299 = b0.make_map();
        b0.ascend(3);
        let s300 = zp::cat(&s299, &s271);
        let s301 = zp::cat(&s300, &s273);
        let s302 = zp::cat(&s301, &s275);
        let s303 = zp::cat(&s302, &s277);
        let s304 = zp::cat(&s303, &s279);
        let s305 = zp::cat(&s304, &s281);
        let s306 = zp::cat(&s305, &s283);
        let s307 = zp::cat(&s306, &s285);
        let s308 = zp::cat(&s307, &s287);
        let s309 = zp::cat(&s308, &s289);
        let s310 = zp::cat(&s309, &s291);
        let s311 = zp::cat(&s310, &s293);
        let s312 = zp::cat(&s311, &s295);
        let s313 = zp::cat(&s312, &s297);
        let s314 = zp::cat(&s299, &s270);
        let s315 = zp::cat(&s314, &s273);
        let s316 = zp::cat(&s315, &s275);
        let s317 = zp::cat(&s316, &s277);
        let s318 = zp::cat(&s317, &s279);
        let s319 = zp::cat(&s318, &s281);
        let s320 = zp::cat(&s319, &s283);
        let s321 = zp::cat(&s320, &s285);
        let s322 = zp::cat(&s321, &s287);
        let s323 = zp::cat(&s322, &s289);
        let s324 = zp::cat(&s323, &s291);
        let s325 = zp::cat(&s324, &s293);
        let s326 = zp::cat(&s325, &s295);
        let s327 = zp::cat(&s326, &s297);
        let s328 = zp::cat(&s314, &s271);
        let s329 = zp::cat(&s328, &s275);
        let s330 = zp::cat(&s329, &s277);
        let s331 = zp::cat(&s330, &s279);
        let s332 = zp::cat(&s331, &s281);
        let s333 = zp::cat(&s332, &s283);
        let s334 = zp::cat(&s333, &s285);
        let s335 = zp::cat(&s334, &s287);
        let s336 = zp::cat(&s335, &s289);
        let s337 = zp::cat(&s336, &s291);
        let s338 = zp::cat(&s337, &s293);
        let s339 = zp::cat(&s338, &s295);
        let s340 = zp::cat(&s339, &s297);
        let s341 = zp::cat(&s328, &s273);
        let s342 = zp::cat(&s341, &s277);
        let s343 = zp::cat(&s342, &s279);
        let s344 = zp::cat(&s343, &s281);
        let s345 = zp::cat(&s344, &s283);
        let s346 = zp::cat(&s345, &s285);
        let s347 = zp::cat(&s346, &s287);
        let s348 = zp::cat(&s347, &s289);
        let s349 = zp::cat(&s348, &s291);
        let s350 = zp::cat(&s349, &s293);
        let s351 = zp::cat(&s350, &s295);
        let s352 = zp::cat(&s351, &s297);
        let s353 = zp::cat(&s341, &s275);
        let s354 = zp::cat(&s353, &s279);
        let s355 = zp::cat(&s354, &s281);
        let s356 = zp::cat(&s355, &s283);
        let s357 = zp::cat(&s356, &s285);
        let s358 = zp::cat(&s357, &s287);
        let s359 = zp::cat(&s358, &s289);
        let s360 = zp::cat(&s359, &s291);
        let s361 = zp::cat(&s360, &s293);
        let s362 = zp::cat(&s361, &s295);
        let s363 = zp::cat(&s362, &s297);
        let s364 = zp::cat(&s353, &s277);
        let s365 = zp::cat(&s364, &s281);
        let s366 = zp::cat(&s365, &s283);
        let s367 = zp::cat(&s366, &s285);
        let s368 = zp::cat(&s367, &s287);
        let s369 = zp::cat(&s368, &s289);
        let s370 = zp::cat(&s369, &s291);
        let s371 = zp::cat(&s370, &s293);
        let s372 = zp::cat(&s371, &s295);
        let s373 = zp::cat(&s372, &s297);
        let s374 = zp::cat(&s364, &s279);
        let s375 = zp::cat(&s374, &s283);
        let s376 = zp::cat(&s375, &s285);
        let s377 = zp::cat(&s376, &s287);
        let s378 = zp::cat(&s377, &s289);
        let s379 = zp::cat(&s378, &s291);
        let s380 = zp::cat(&s379, &s293);
        let s381 = zp::cat(&s380, &s295);
        let s382 = zp::cat(&s381, &s297);
        let s383 = zp::cat(&s374, &s281);
        let s384 = zp::cat(&s383, &s285);
        let s385 = zp::cat(&s384, &s287);
        let s386 = zp::cat(&s385, &s289);
        let s387 = zp::cat(&s386, &s291);
        let s388 = zp::cat(&s387, &s293);
        let s389 = zp::cat(&s388, &s295);
        let s390 = zp::cat(&s389, &s297);
        let s391 = zp::cat(&s383, &s283);
        let s392 = zp::cat(&s391, &s287);
        let s393 = zp::cat(&s392, &s289);
        let s394 = zp::cat(&s393, &s291);
        let s395 = zp::cat(&s394, &s293);
        let s396 = zp::cat(&s395, &s295);
        let s397 = zp::cat(&s396, &s297);
        let s398 = zp::cat(&s391, &s285);
        let s399 = zp::cat(&s398, &s289);
        let s400 = zp::cat(&s399, &s291);
        let s401 = zp::cat(&s400, &s293);
        let s402 = zp::cat(&s401, &s295);
        let s403 = zp::cat(&s402, &s297);
        let s404 = zp::cat(&s398, &s287);
        let s405 = zp::cat(&s404, &s291);
        let s406 = zp::cat(&s405, &s293);
        let s407 = zp::cat(&s406, &s295);
        let s408 = zp::cat(&s407, &s297);
        let s409 = zp::cat(&s404, &s289);
        let s410 = zp::cat(&s409, &s293);
        let s411 = zp::cat(&s410, &s295);
        let s412 = zp::cat(&s411, &s297);
        let s413 = zp::cat(&s409, &s291);
        let s414 = zp::cat(&s413, &s295);
        let s415 = zp::cat(&s414, &s297);
        let s416 = zp::cat(&s413, &s293);
        let s417 = zp::cat(&s416, &s297);
        let s418 = zp::cat(&s416, &s295);
        b1.descend_to(&p268);
        let s419 = r38(rt, b"", &mut *b1, &s269, &s298, &s313, &s327, &s340, &s352, &s363, &s373, &s382, &s390, &s397, &s403, &s408, &s412, &s415, &s417, &s418);
        b1.ascend((&p268).len());
        wz263.join_map_into(s419);
        b0.ascend_byte();
      }
      for h420 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h420);
        let s421 = r20(rt, n0, a1, &mut *b0, &mut *b1);
        wz263.join_map_into(s421);
        b0.ascend_byte();
      }
    }
    let res422 = s262;
    rt.leave();
    res422
}

fn r21(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &mut zp::Rz<'_>) -> zp::Space {
    let d426 = b0.path().len();
    let d429 = b1.path().len();
    rt.enter();
    let p428 = zp::cat_path(&b0.path()[n0..d426], b"\x00");
    let s430 = r39(rt, d429, &p428, &mut *b1);
    let mut s431 = zp::Space::new();
    {
      let mut wz432 = s431.write_zipper();
      for h433 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h433);
        wz432.join_into(&*b0);
        b0.ascend_byte();
      }
    }
    let mut s423 = zp::Space::new();
    {
      let mut wz424 = s423.write_zipper();
      for h425 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h425);
        let s427 = r21(rt, n0, a1, &mut *b0, &mut *b1);
        wz424.join_map_into(s427);
        b0.ascend_byte();
      }
      zp::cat_into(&mut wz424, &s430, &s431);
    }
    let res434 = s423;
    rt.leave();
    res434
}

fn r22(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d438 = b0.path().len();
    rt.enter();
    let mut s435 = zp::Space::new();
    {
      let mut wz436 = s435.write_zipper();
      for h437 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h437);
        let p439 = zp::cat_path(&b0.path()[n0..d438], b"\x00");
        let p442 = zp::cat_path(b"\x0c\x02\x00", &p439);
        let mut s440 = zp::Space::new();
        {
          let mut wz441 = s440.write_zipper();
          wz441.descend_to(&p442);
          wz441.set_val(());
          wz441.ascend((&p442).len());
          wz441.join_map_into(L18.clone());
        }
        let s443 = r40(rt, d438 + 1, &p439, &mut *b0, &s440);
        wz436.join_map_into(s443);
        b0.ascend_byte();
      }
      for h444 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h444);
        let s445 = r22(rt, n0, &mut *b0);
        wz436.join_map_into(s445);
        b0.ascend_byte();
      }
    }
    let res446 = s435;
    rt.leave();
    res446
}

fn r23(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d450 = b0.path().len();
    rt.enter();
    let mut s447 = zp::Space::new();
    {
      let mut wz448 = s447.write_zipper();
      for h449 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h449);
        let p451 = zp::cat_path(&b0.path()[n0..d450], b"\x00");
        let p454 = zp::cat_path(b"\x0c\x01\x00", &p451);
        let mut s452 = zp::Space::new();
        {
          let mut wz453 = s452.write_zipper();
          wz453.descend_to(&p454);
          wz453.set_val(());
          wz453.ascend((&p454).len());
          wz453.join_map_into(L19.clone());
        }
        let s455 = r41(rt, d450 + 1, &p451, &mut *b0, &s452);
        wz448.join_map_into(s455);
        b0.ascend_byte();
      }
      for h456 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h456);
        let s457 = r23(rt, n0, &mut *b0);
        wz448.join_map_into(s457);
        b0.ascend_byte();
      }
    }
    let res458 = s447;
    rt.leave();
    res458
}

fn r24(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d462 = b0.path().len();
    rt.enter();
    let mut s459 = zp::Space::new();
    {
      let mut wz460 = s459.write_zipper();
      for h461 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h461);
        let p463 = zp::cat_path(&b0.path()[n0..d462], b"\x00");
        let p466 = zp::cat_path(b"\x0c\x01\x00", &p463);
        let mut s464 = zp::Space::new();
        {
          let mut wz465 = s464.write_zipper();
          wz465.descend_to(&p466);
          wz465.set_val(());
          wz465.ascend((&p466).len());
          wz465.join_map_into(L20.clone());
        }
        let s467 = r42(rt, d462 + 1, &p463, &mut *b0, &s464);
        wz460.join_map_into(s467);
        b0.ascend_byte();
      }
      for h468 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h468);
        let s469 = r24(rt, n0, &mut *b0);
        wz460.join_map_into(s469);
        b0.ascend_byte();
      }
    }
    let res470 = s459;
    rt.leave();
    res470
}

fn r25(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d474 = b0.path().len();
    rt.enter();
    let mut s471 = zp::Space::new();
    {
      let mut wz472 = s471.write_zipper();
      for h473 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h473);
        let p475 = zp::cat_path(&b0.path()[n0..d474], b"\x00");
        let p478 = zp::cat_path(b"\x0c\x01\x00", &p475);
        let mut s476 = zp::Space::new();
        {
          let mut wz477 = s476.write_zipper();
          wz477.descend_to(&p478);
          wz477.set_val(());
          wz477.ascend((&p478).len());
          wz477.join_map_into(L21.clone());
        }
        let s479 = r43(rt, d474 + 1, &p475, &mut *b0, &s476);
        wz472.join_map_into(s479);
        b0.ascend_byte();
      }
      for h480 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h480);
        let s481 = r25(rt, n0, &mut *b0);
        wz472.join_map_into(s481);
        b0.ascend_byte();
      }
    }
    let res482 = s471;
    rt.leave();
    res482
}

fn r26(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d486 = b0.path().len();
    rt.enter();
    let mut s483 = zp::Space::new();
    {
      let mut wz484 = s483.write_zipper();
      for h485 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h485);
        let p487 = zp::cat_path(&b0.path()[n0..d486], b"\x00");
        let p490 = zp::cat_path(b"\x0c\x01\x00", &p487);
        let mut s488 = zp::Space::new();
        {
          let mut wz489 = s488.write_zipper();
          wz489.descend_to(&p490);
          wz489.set_val(());
          wz489.ascend((&p490).len());
          wz489.join_map_into(L22.clone());
        }
        let s491 = r44(rt, d486 + 1, &p487, &mut *b0, &s488);
        wz484.join_map_into(s491);
        b0.ascend_byte();
      }
      for h492 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h492);
        let s493 = r26(rt, n0, &mut *b0);
        wz484.join_map_into(s493);
        b0.ascend_byte();
      }
    }
    let res494 = s483;
    rt.leave();
    res494
}

fn r27(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d498 = b0.path().len();
    rt.enter();
    let mut s495 = zp::Space::new();
    {
      let mut wz496 = s495.write_zipper();
      for h497 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h497);
        let p499 = zp::cat_path(&b0.path()[n0..d498], b"\x00");
        let p502 = zp::cat_path(b"\x0c\x01\x00", &p499);
        let mut s500 = zp::Space::new();
        {
          let mut wz501 = s500.write_zipper();
          wz501.descend_to(&p502);
          wz501.set_val(());
          wz501.ascend((&p502).len());
          wz501.join_map_into(L23.clone());
        }
        let s503 = r45(rt, d498 + 1, &p499, &mut *b0, &s500);
        wz496.join_map_into(s503);
        b0.ascend_byte();
      }
      for h504 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h504);
        let s505 = r27(rt, n0, &mut *b0);
        wz496.join_map_into(s505);
        b0.ascend_byte();
      }
    }
    let res506 = s495;
    rt.leave();
    res506
}

fn r28(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d510 = b0.path().len();
    rt.enter();
    let mut s507 = zp::Space::new();
    {
      let mut wz508 = s507.write_zipper();
      for h509 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h509);
        let p511 = zp::cat_path(&b0.path()[n0..d510], b"\x00");
        let p514 = zp::cat_path(b"\x0c\x01\x00", &p511);
        let mut s512 = zp::Space::new();
        {
          let mut wz513 = s512.write_zipper();
          wz513.descend_to(&p514);
          wz513.set_val(());
          wz513.ascend((&p514).len());
          wz513.join_map_into(L24.clone());
        }
        let s515 = r46(rt, d510 + 1, &p511, &mut *b0, &s512);
        wz508.join_map_into(s515);
        b0.ascend_byte();
      }
      for h516 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h516);
        let s517 = r28(rt, n0, &mut *b0);
        wz508.join_map_into(s517);
        b0.ascend_byte();
      }
    }
    let res518 = s507;
    rt.leave();
    res518
}

fn r29(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d522 = b0.path().len();
    rt.enter();
    let mut s519 = zp::Space::new();
    {
      let mut wz520 = s519.write_zipper();
      for h521 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h521);
        let p523 = zp::cat_path(&b0.path()[n0..d522], b"\x00");
        let p526 = zp::cat_path(b"\x0c\x01\x00", &p523);
        let mut s524 = zp::Space::new();
        {
          let mut wz525 = s524.write_zipper();
          wz525.descend_to(&p526);
          wz525.set_val(());
          wz525.ascend((&p526).len());
          wz525.join_map_into(L25.clone());
        }
        let s527 = r47(rt, d522 + 1, &p523, &mut *b0, &s524);
        wz520.join_map_into(s527);
        b0.ascend_byte();
      }
      for h528 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h528);
        let s529 = r29(rt, n0, &mut *b0);
        wz520.join_map_into(s529);
        b0.ascend_byte();
      }
    }
    let res530 = s519;
    rt.leave();
    res530
}

fn r30(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d534 = b0.path().len();
    rt.enter();
    let mut s531 = zp::Space::new();
    {
      let mut wz532 = s531.write_zipper();
      for h533 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h533);
        let p535 = zp::cat_path(&b0.path()[n0..d534], b"\x00");
        let p538 = zp::cat_path(b"\x0c\x01\x00", &p535);
        let mut s536 = zp::Space::new();
        {
          let mut wz537 = s536.write_zipper();
          wz537.descend_to(&p538);
          wz537.set_val(());
          wz537.ascend((&p538).len());
          wz537.join_map_into(L26.clone());
        }
        let s539 = r48(rt, d534 + 1, &p535, &mut *b0, &s536);
        wz532.join_map_into(s539);
        b0.ascend_byte();
      }
      for h540 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h540);
        let s541 = r30(rt, n0, &mut *b0);
        wz532.join_map_into(s541);
        b0.ascend_byte();
      }
    }
    let res542 = s531;
    rt.leave();
    res542
}

fn r31(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d546 = b0.path().len();
    rt.enter();
    let mut s543 = zp::Space::new();
    {
      let mut wz544 = s543.write_zipper();
      for h545 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h545);
        let p547 = zp::cat_path(&b0.path()[n0..d546], b"\x00");
        let p550 = zp::cat_path(b"\x0c\x01\x00", &p547);
        let mut s548 = zp::Space::new();
        {
          let mut wz549 = s548.write_zipper();
          wz549.descend_to(&p550);
          wz549.set_val(());
          wz549.ascend((&p550).len());
          wz549.join_map_into(L27.clone());
        }
        let s551 = r49(rt, d546 + 1, &p547, &mut *b0, &s548);
        wz544.join_map_into(s551);
        b0.ascend_byte();
      }
      for h552 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h552);
        let s553 = r31(rt, n0, &mut *b0);
        wz544.join_map_into(s553);
        b0.ascend_byte();
      }
    }
    let res554 = s543;
    rt.leave();
    res554
}

fn r32(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d558 = b0.path().len();
    rt.enter();
    let mut s555 = zp::Space::new();
    {
      let mut wz556 = s555.write_zipper();
      for h557 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h557);
        let p559 = zp::cat_path(&b0.path()[n0..d558], b"\x00");
        let p562 = zp::cat_path(b"\x0c\x01\x00", &p559);
        let mut s560 = zp::Space::new();
        {
          let mut wz561 = s560.write_zipper();
          wz561.descend_to(&p562);
          wz561.set_val(());
          wz561.ascend((&p562).len());
          wz561.join_map_into(L28.clone());
        }
        let s563 = r50(rt, d558 + 1, &p559, &mut *b0, &s560);
        wz556.join_map_into(s563);
        b0.ascend_byte();
      }
      for h564 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h564);
        let s565 = r32(rt, n0, &mut *b0);
        wz556.join_map_into(s565);
        b0.ascend_byte();
      }
    }
    let res566 = s555;
    rt.leave();
    res566
}

fn r33(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d570 = b0.path().len();
    rt.enter();
    let mut s567 = zp::Space::new();
    {
      let mut wz568 = s567.write_zipper();
      for h569 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h569);
        let p571 = zp::cat_path(&b0.path()[n0..d570], b"\x00");
        let p574 = zp::cat_path(b"\x0c\x01\x00", &p571);
        let mut s572 = zp::Space::new();
        {
          let mut wz573 = s572.write_zipper();
          wz573.descend_to(&p574);
          wz573.set_val(());
          wz573.ascend((&p574).len());
          wz573.join_map_into(L29.clone());
        }
        let s575 = r51(rt, d570 + 1, &p571, &mut *b0, &s572);
        wz568.join_map_into(s575);
        b0.ascend_byte();
      }
      for h576 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h576);
        let s577 = r33(rt, n0, &mut *b0);
        wz568.join_map_into(s577);
        b0.ascend_byte();
      }
    }
    let res578 = s567;
    rt.leave();
    res578
}

fn r34(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d582 = b0.path().len();
    rt.enter();
    let mut s579 = zp::Space::new();
    {
      let mut wz580 = s579.write_zipper();
      for h581 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h581);
        let p583 = zp::cat_path(&b0.path()[n0..d582], b"\x00");
        let p586 = zp::cat_path(b"\x0c\x01\x00", &p583);
        let mut s584 = zp::Space::new();
        {
          let mut wz585 = s584.write_zipper();
          wz585.descend_to(&p586);
          wz585.set_val(());
          wz585.ascend((&p586).len());
          wz585.join_map_into(L30.clone());
        }
        let s587 = r52(rt, d582 + 1, &p583, &mut *b0, &s584);
        wz580.join_map_into(s587);
        b0.ascend_byte();
      }
      for h588 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h588);
        let s589 = r34(rt, n0, &mut *b0);
        wz580.join_map_into(s589);
        b0.ascend_byte();
      }
    }
    let res590 = s579;
    rt.leave();
    res590
}

fn r35(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d594 = b0.path().len();
    rt.enter();
    let mut s591 = zp::Space::new();
    {
      let mut wz592 = s591.write_zipper();
      for h593 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h593);
        let p595 = zp::cat_path(&b0.path()[n0..d594], b"\x00");
        let p598 = zp::cat_path(b"\x0c\x01\x00", &p595);
        let mut s596 = zp::Space::new();
        {
          let mut wz597 = s596.write_zipper();
          wz597.descend_to(&p598);
          wz597.set_val(());
          wz597.ascend((&p598).len());
          wz597.join_map_into(L31.clone());
        }
        let s599 = r53(rt, d594 + 1, &p595, &mut *b0, &s596);
        wz592.join_map_into(s599);
        b0.ascend_byte();
      }
      for h600 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h600);
        let s601 = r35(rt, n0, &mut *b0);
        wz592.join_map_into(s601);
        b0.ascend_byte();
      }
    }
    let res602 = s591;
    rt.leave();
    res602
}

fn r36(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d606 = b0.path().len();
    rt.enter();
    let mut s603 = zp::Space::new();
    {
      let mut wz604 = s603.write_zipper();
      for h605 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h605);
        let p607 = zp::cat_path(&b0.path()[n0..d606], b"\x00");
        let p610 = zp::cat_path(b"\x0c\x01\x00", &p607);
        let mut s608 = zp::Space::new();
        {
          let mut wz609 = s608.write_zipper();
          wz609.descend_to(&p610);
          wz609.set_val(());
          wz609.ascend((&p610).len());
          wz609.join_map_into(L32.clone());
        }
        let s611 = r54(rt, d606 + 1, &p607, &mut *b0, &s608);
        wz604.join_map_into(s611);
        b0.ascend_byte();
      }
      for h612 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h612);
        let s613 = r36(rt, n0, &mut *b0);
        wz604.join_map_into(s613);
        b0.ascend_byte();
      }
    }
    let res614 = s603;
    rt.leave();
    res614
}

fn r37(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d618 = b0.path().len();
    rt.enter();
    let mut s615 = zp::Space::new();
    {
      let mut wz616 = s615.write_zipper();
      for h617 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h617);
        let p619 = zp::cat_path(&b0.path()[n0..d618], b"\x00");
        let p622 = zp::cat_path(b"\x0c\x01\x00", &p619);
        let mut s620 = zp::Space::new();
        {
          let mut wz621 = s620.write_zipper();
          wz621.descend_to(&p622);
          wz621.set_val(());
          wz621.ascend((&p622).len());
          wz621.join_map_into(L33.clone());
        }
        let s623 = r55(rt, d618 + 1, &p619, &mut *b0, &s620);
        wz616.join_map_into(s623);
        b0.ascend_byte();
      }
      for h624 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h624);
        let s625 = r37(rt, n0, &mut *b0);
        wz616.join_map_into(s625);
        b0.ascend_byte();
      }
    }
    let res626 = s615;
    rt.leave();
    res626
}

fn r38(rt: &mut zp::Rt, a0: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space, b2: &zp::Space, b3: &zp::Space, b4: &zp::Space, b5: &zp::Space, b6: &zp::Space, b7: &zp::Space, b8: &zp::Space, b9: &zp::Space, b10: &zp::Space, b11: &zp::Space, b12: &zp::Space, b13: &zp::Space, b14: &zp::Space, b15: &zp::Space, b16: &zp::Space, b17: &zp::Space) -> zp::Space {
    rt.enter();
    let mut s627 = zp::Space::new();
    {
      let mut wz628 = s627.write_zipper();
      for h629 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h629);
        let hp630 = [h629];
        let p631 = zp::cat_path(a0, &hp630);
        let s632 = r38(rt, &p631, &mut *b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17);
        wz628.join_map_into(s632);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p633 = zp::cat_path(a0, b"\x00");
        let s634 = zp::single(&p633);
        let s635 = zp::inter(&s634, &L0);
        zp::cat_into(&mut wz628, &s635, b2);
        let s636 = zp::inter(&s634, &L1);
        zp::cat_into(&mut wz628, &s636, b3);
        let s637 = zp::inter(&s634, &L2);
        zp::cat_into(&mut wz628, &s637, b4);
        let s638 = zp::inter(&s634, &L3);
        zp::cat_into(&mut wz628, &s638, b5);
        let s639 = zp::inter(&s634, &L4);
        zp::cat_into(&mut wz628, &s639, b6);
        let s640 = zp::inter(&s634, &L5);
        zp::cat_into(&mut wz628, &s640, b7);
        let s641 = zp::inter(&s634, &L6);
        zp::cat_into(&mut wz628, &s641, b8);
        let s642 = zp::inter(&s634, &L7);
        zp::cat_into(&mut wz628, &s642, b9);
        let s643 = zp::inter(&s634, &L8);
        zp::cat_into(&mut wz628, &s643, b10);
        let s644 = zp::inter(&s634, &L9);
        zp::cat_into(&mut wz628, &s644, b11);
        let s645 = zp::inter(&s634, &L10);
        zp::cat_into(&mut wz628, &s645, b12);
        let s646 = zp::inter(&s634, &L11);
        zp::cat_into(&mut wz628, &s646, b13);
        let s647 = zp::inter(&s634, &L12);
        zp::cat_into(&mut wz628, &s647, b14);
        let s648 = zp::inter(&s634, &L13);
        zp::cat_into(&mut wz628, &s648, b15);
        let s649 = zp::inter(&s634, &L14);
        zp::cat_into(&mut wz628, &s649, b16);
        let s650 = zp::inter(&s634, &L15);
        zp::cat_into(&mut wz628, &s650, b17);
      }
    }
    let res651 = s627;
    rt.leave();
    res651
}

fn r39(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>) -> zp::Space {
    let d655 = b0.path().len();
    rt.enter();
    let mut s652 = zp::Space::new();
    {
      let mut wz653 = s652.write_zipper();
      for h654 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h654);
        let p656 = zp::cat_path(&b0.path()[n0..d655], b"\x00");
        wz653.descend_to(&p656);
        b0.descend_to(a1);
        wz653.join_into(&*b0);
        b0.ascend((a1).len());
        wz653.ascend((&p656).len());
        b0.ascend_byte();
      }
      for h657 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h657);
        let s658 = r39(rt, n0, a1, &mut *b0);
        wz653.join_map_into(s658);
        b0.ascend_byte();
      }
    }
    let res659 = s652;
    rt.leave();
    res659
}

fn r40(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d663 = b0.path().len();
    rt.enter();
    let mut s660 = zp::Space::new();
    {
      let mut wz661 = s660.write_zipper();
      for h662 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h662);
        let p664 = zp::cat_path(&b0.path()[n0..d663], b"\x00");
        let p667 = zp::cat_path(b"\x0c\x03\x00", &p664);
        let mut s665 = zp::Space::new();
        {
          let mut wz666 = s665.write_zipper();
          wz666.descend_to(&p667);
          wz666.set_val(());
          wz666.ascend((&p667).len());
          wz666.join_map_into(b1.clone());
        }
        let s668 = r56(rt, d663 + 1, a1, &p664, &mut *b0, &s665);
        wz661.join_map_into(s668);
        b0.ascend_byte();
      }
      for h669 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h669);
        let s670 = r40(rt, n0, a1, &mut *b0, b1);
        wz661.join_map_into(s670);
        b0.ascend_byte();
      }
    }
    let res671 = s660;
    rt.leave();
    res671
}

fn r41(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d675 = b0.path().len();
    rt.enter();
    let mut s672 = zp::Space::new();
    {
      let mut wz673 = s672.write_zipper();
      for h674 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h674);
        let p676 = zp::cat_path(&b0.path()[n0..d675], b"\x00");
        let p679 = zp::cat_path(b"\x0c\x03\x00", &p676);
        let mut s677 = zp::Space::new();
        {
          let mut wz678 = s677.write_zipper();
          wz678.descend_to(&p679);
          wz678.set_val(());
          wz678.ascend((&p679).len());
          wz678.join_map_into(b1.clone());
        }
        let s680 = r57(rt, d675 + 1, a1, &p676, &mut *b0, &s677);
        wz673.join_map_into(s680);
        b0.ascend_byte();
      }
      for h681 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h681);
        let s682 = r41(rt, n0, a1, &mut *b0, b1);
        wz673.join_map_into(s682);
        b0.ascend_byte();
      }
    }
    let res683 = s672;
    rt.leave();
    res683
}

fn r42(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d687 = b0.path().len();
    rt.enter();
    let mut s684 = zp::Space::new();
    {
      let mut wz685 = s684.write_zipper();
      for h686 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h686);
        let p688 = zp::cat_path(&b0.path()[n0..d687], b"\x00");
        let p691 = zp::cat_path(b"\x0c\x02\x00", &p688);
        let mut s689 = zp::Space::new();
        {
          let mut wz690 = s689.write_zipper();
          wz690.descend_to(&p691);
          wz690.set_val(());
          wz690.ascend((&p691).len());
          wz690.join_map_into(b1.clone());
        }
        let s692 = r58(rt, d687 + 1, a1, &p688, &mut *b0, &s689);
        wz685.join_map_into(s692);
        b0.ascend_byte();
      }
      for h693 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h693);
        let s694 = r42(rt, n0, a1, &mut *b0, b1);
        wz685.join_map_into(s694);
        b0.ascend_byte();
      }
    }
    let res695 = s684;
    rt.leave();
    res695
}

fn r43(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d699 = b0.path().len();
    rt.enter();
    let mut s696 = zp::Space::new();
    {
      let mut wz697 = s696.write_zipper();
      for h698 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h698);
        let p700 = zp::cat_path(&b0.path()[n0..d699], b"\x00");
        let p703 = zp::cat_path(b"\x0c\x02\x00", &p700);
        let mut s701 = zp::Space::new();
        {
          let mut wz702 = s701.write_zipper();
          wz702.descend_to(&p703);
          wz702.set_val(());
          wz702.ascend((&p703).len());
          wz702.join_map_into(b1.clone());
        }
        let s704 = r59(rt, d699 + 1, a1, &p700, &mut *b0, &s701);
        wz697.join_map_into(s704);
        b0.ascend_byte();
      }
      for h705 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h705);
        let s706 = r43(rt, n0, a1, &mut *b0, b1);
        wz697.join_map_into(s706);
        b0.ascend_byte();
      }
    }
    let res707 = s696;
    rt.leave();
    res707
}

fn r44(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d711 = b0.path().len();
    rt.enter();
    let mut s708 = zp::Space::new();
    {
      let mut wz709 = s708.write_zipper();
      for h710 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h710);
        let p712 = zp::cat_path(&b0.path()[n0..d711], b"\x00");
        let p715 = zp::cat_path(b"\x0c\x02\x00", &p712);
        let mut s713 = zp::Space::new();
        {
          let mut wz714 = s713.write_zipper();
          wz714.descend_to(&p715);
          wz714.set_val(());
          wz714.ascend((&p715).len());
          wz714.join_map_into(b1.clone());
        }
        let s716 = r60(rt, d711 + 1, a1, &p712, &mut *b0, &s713);
        wz709.join_map_into(s716);
        b0.ascend_byte();
      }
      for h717 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h717);
        let s718 = r44(rt, n0, a1, &mut *b0, b1);
        wz709.join_map_into(s718);
        b0.ascend_byte();
      }
    }
    let res719 = s708;
    rt.leave();
    res719
}

fn r45(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d723 = b0.path().len();
    rt.enter();
    let mut s720 = zp::Space::new();
    {
      let mut wz721 = s720.write_zipper();
      for h722 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h722);
        let p724 = zp::cat_path(&b0.path()[n0..d723], b"\x00");
        let p727 = zp::cat_path(b"\x0c\x02\x00", &p724);
        let mut s725 = zp::Space::new();
        {
          let mut wz726 = s725.write_zipper();
          wz726.descend_to(&p727);
          wz726.set_val(());
          wz726.ascend((&p727).len());
          wz726.join_map_into(b1.clone());
        }
        let s728 = r61(rt, d723 + 1, a1, &p724, &mut *b0, &s725);
        wz721.join_map_into(s728);
        b0.ascend_byte();
      }
      for h729 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h729);
        let s730 = r45(rt, n0, a1, &mut *b0, b1);
        wz721.join_map_into(s730);
        b0.ascend_byte();
      }
    }
    let res731 = s720;
    rt.leave();
    res731
}

fn r46(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d735 = b0.path().len();
    rt.enter();
    let mut s732 = zp::Space::new();
    {
      let mut wz733 = s732.write_zipper();
      for h734 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h734);
        let p736 = zp::cat_path(&b0.path()[n0..d735], b"\x00");
        let p739 = zp::cat_path(b"\x0c\x02\x00", &p736);
        let mut s737 = zp::Space::new();
        {
          let mut wz738 = s737.write_zipper();
          wz738.descend_to(&p739);
          wz738.set_val(());
          wz738.ascend((&p739).len());
          wz738.join_map_into(b1.clone());
        }
        let s740 = r62(rt, d735 + 1, a1, &p736, &mut *b0, &s737);
        wz733.join_map_into(s740);
        b0.ascend_byte();
      }
      for h741 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h741);
        let s742 = r46(rt, n0, a1, &mut *b0, b1);
        wz733.join_map_into(s742);
        b0.ascend_byte();
      }
    }
    let res743 = s732;
    rt.leave();
    res743
}

fn r47(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d747 = b0.path().len();
    rt.enter();
    let mut s744 = zp::Space::new();
    {
      let mut wz745 = s744.write_zipper();
      for h746 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h746);
        let p748 = zp::cat_path(&b0.path()[n0..d747], b"\x00");
        let p751 = zp::cat_path(b"\x0c\x02\x00", &p748);
        let mut s749 = zp::Space::new();
        {
          let mut wz750 = s749.write_zipper();
          wz750.descend_to(&p751);
          wz750.set_val(());
          wz750.ascend((&p751).len());
          wz750.join_map_into(b1.clone());
        }
        let s752 = r63(rt, d747 + 1, a1, &p748, &mut *b0, &s749);
        wz745.join_map_into(s752);
        b0.ascend_byte();
      }
      for h753 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h753);
        let s754 = r47(rt, n0, a1, &mut *b0, b1);
        wz745.join_map_into(s754);
        b0.ascend_byte();
      }
    }
    let res755 = s744;
    rt.leave();
    res755
}

fn r48(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d759 = b0.path().len();
    rt.enter();
    let mut s756 = zp::Space::new();
    {
      let mut wz757 = s756.write_zipper();
      for h758 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h758);
        let p760 = zp::cat_path(&b0.path()[n0..d759], b"\x00");
        let p763 = zp::cat_path(b"\x0c\x02\x00", &p760);
        let mut s761 = zp::Space::new();
        {
          let mut wz762 = s761.write_zipper();
          wz762.descend_to(&p763);
          wz762.set_val(());
          wz762.ascend((&p763).len());
          wz762.join_map_into(b1.clone());
        }
        let s764 = r64(rt, d759 + 1, a1, &p760, &mut *b0, &s761);
        wz757.join_map_into(s764);
        b0.ascend_byte();
      }
      for h765 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h765);
        let s766 = r48(rt, n0, a1, &mut *b0, b1);
        wz757.join_map_into(s766);
        b0.ascend_byte();
      }
    }
    let res767 = s756;
    rt.leave();
    res767
}

fn r49(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d771 = b0.path().len();
    rt.enter();
    let mut s768 = zp::Space::new();
    {
      let mut wz769 = s768.write_zipper();
      for h770 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h770);
        let p772 = zp::cat_path(&b0.path()[n0..d771], b"\x00");
        let p775 = zp::cat_path(b"\x0c\x02\x00", &p772);
        let mut s773 = zp::Space::new();
        {
          let mut wz774 = s773.write_zipper();
          wz774.descend_to(&p775);
          wz774.set_val(());
          wz774.ascend((&p775).len());
          wz774.join_map_into(b1.clone());
        }
        let s776 = r65(rt, d771 + 1, a1, &p772, &mut *b0, &s773);
        wz769.join_map_into(s776);
        b0.ascend_byte();
      }
      for h777 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h777);
        let s778 = r49(rt, n0, a1, &mut *b0, b1);
        wz769.join_map_into(s778);
        b0.ascend_byte();
      }
    }
    let res779 = s768;
    rt.leave();
    res779
}

fn r50(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d783 = b0.path().len();
    rt.enter();
    let mut s780 = zp::Space::new();
    {
      let mut wz781 = s780.write_zipper();
      for h782 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h782);
        let p784 = zp::cat_path(&b0.path()[n0..d783], b"\x00");
        let p787 = zp::cat_path(b"\x0c\x02\x00", &p784);
        let mut s785 = zp::Space::new();
        {
          let mut wz786 = s785.write_zipper();
          wz786.descend_to(&p787);
          wz786.set_val(());
          wz786.ascend((&p787).len());
          wz786.join_map_into(b1.clone());
        }
        let s788 = r66(rt, d783 + 1, a1, &p784, &mut *b0, &s785);
        wz781.join_map_into(s788);
        b0.ascend_byte();
      }
      for h789 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h789);
        let s790 = r50(rt, n0, a1, &mut *b0, b1);
        wz781.join_map_into(s790);
        b0.ascend_byte();
      }
    }
    let res791 = s780;
    rt.leave();
    res791
}

fn r51(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d795 = b0.path().len();
    rt.enter();
    let mut s792 = zp::Space::new();
    {
      let mut wz793 = s792.write_zipper();
      for h794 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h794);
        let p796 = zp::cat_path(&b0.path()[n0..d795], b"\x00");
        let p799 = zp::cat_path(b"\x0c\x02\x00", &p796);
        let mut s797 = zp::Space::new();
        {
          let mut wz798 = s797.write_zipper();
          wz798.descend_to(&p799);
          wz798.set_val(());
          wz798.ascend((&p799).len());
          wz798.join_map_into(b1.clone());
        }
        let s800 = r67(rt, d795 + 1, a1, &p796, &mut *b0, &s797);
        wz793.join_map_into(s800);
        b0.ascend_byte();
      }
      for h801 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h801);
        let s802 = r51(rt, n0, a1, &mut *b0, b1);
        wz793.join_map_into(s802);
        b0.ascend_byte();
      }
    }
    let res803 = s792;
    rt.leave();
    res803
}

fn r52(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d807 = b0.path().len();
    rt.enter();
    let mut s804 = zp::Space::new();
    {
      let mut wz805 = s804.write_zipper();
      for h806 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h806);
        let p808 = zp::cat_path(&b0.path()[n0..d807], b"\x00");
        let p811 = zp::cat_path(b"\x0c\x02\x00", &p808);
        let mut s809 = zp::Space::new();
        {
          let mut wz810 = s809.write_zipper();
          wz810.descend_to(&p811);
          wz810.set_val(());
          wz810.ascend((&p811).len());
          wz810.join_map_into(b1.clone());
        }
        let s812 = r68(rt, d807 + 1, a1, &p808, &mut *b0, &s809);
        wz805.join_map_into(s812);
        b0.ascend_byte();
      }
      for h813 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h813);
        let s814 = r52(rt, n0, a1, &mut *b0, b1);
        wz805.join_map_into(s814);
        b0.ascend_byte();
      }
    }
    let res815 = s804;
    rt.leave();
    res815
}

fn r53(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d819 = b0.path().len();
    rt.enter();
    let mut s816 = zp::Space::new();
    {
      let mut wz817 = s816.write_zipper();
      for h818 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h818);
        let p820 = zp::cat_path(&b0.path()[n0..d819], b"\x00");
        let p823 = zp::cat_path(b"\x0c\x02\x00", &p820);
        let mut s821 = zp::Space::new();
        {
          let mut wz822 = s821.write_zipper();
          wz822.descend_to(&p823);
          wz822.set_val(());
          wz822.ascend((&p823).len());
          wz822.join_map_into(b1.clone());
        }
        let s824 = r69(rt, d819 + 1, a1, &p820, &mut *b0, &s821);
        wz817.join_map_into(s824);
        b0.ascend_byte();
      }
      for h825 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h825);
        let s826 = r53(rt, n0, a1, &mut *b0, b1);
        wz817.join_map_into(s826);
        b0.ascend_byte();
      }
    }
    let res827 = s816;
    rt.leave();
    res827
}

fn r54(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d831 = b0.path().len();
    rt.enter();
    let mut s828 = zp::Space::new();
    {
      let mut wz829 = s828.write_zipper();
      for h830 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h830);
        let p832 = zp::cat_path(&b0.path()[n0..d831], b"\x00");
        let p835 = zp::cat_path(b"\x0c\x02\x00", &p832);
        let mut s833 = zp::Space::new();
        {
          let mut wz834 = s833.write_zipper();
          wz834.descend_to(&p835);
          wz834.set_val(());
          wz834.ascend((&p835).len());
          wz834.join_map_into(b1.clone());
        }
        let s836 = r70(rt, d831 + 1, a1, &p832, &mut *b0, &s833);
        wz829.join_map_into(s836);
        b0.ascend_byte();
      }
      for h837 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h837);
        let s838 = r54(rt, n0, a1, &mut *b0, b1);
        wz829.join_map_into(s838);
        b0.ascend_byte();
      }
    }
    let res839 = s828;
    rt.leave();
    res839
}

fn r55(rt: &mut zp::Rt, n0: usize, a1: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d843 = b0.path().len();
    rt.enter();
    let mut s840 = zp::Space::new();
    {
      let mut wz841 = s840.write_zipper();
      for h842 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h842);
        let p844 = zp::cat_path(&b0.path()[n0..d843], b"\x00");
        let p847 = zp::cat_path(b"\x0c\x02\x00", &p844);
        let mut s845 = zp::Space::new();
        {
          let mut wz846 = s845.write_zipper();
          wz846.descend_to(&p847);
          wz846.set_val(());
          wz846.ascend((&p847).len());
          wz846.join_map_into(b1.clone());
        }
        let s848 = r71(rt, d843 + 1, a1, &p844, &mut *b0, &s845);
        wz841.join_map_into(s848);
        b0.ascend_byte();
      }
      for h849 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h849);
        let s850 = r55(rt, n0, a1, &mut *b0, b1);
        wz841.join_map_into(s850);
        b0.ascend_byte();
      }
    }
    let res851 = s840;
    rt.leave();
    res851
}

fn r56(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d855 = b0.path().len();
    rt.enter();
    let mut s852 = zp::Space::new();
    {
      let mut wz853 = s852.write_zipper();
      for h854 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h854);
        let p856 = zp::cat_path(&b0.path()[n0..d855], b"\x00");
        let p859 = zp::cat_path(b"\x0c\x04\x00", &p856);
        let mut s857 = zp::Space::new();
        {
          let mut wz858 = s857.write_zipper();
          wz858.descend_to(&p859);
          wz858.set_val(());
          wz858.ascend((&p859).len());
          wz858.join_map_into(b1.clone());
        }
        let s860 = r72(rt, d855 + 1, a1, a2, &p856, &mut *b0, &s857);
        wz853.join_map_into(s860);
        b0.ascend_byte();
      }
      for h861 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h861);
        let s862 = r56(rt, n0, a1, a2, &mut *b0, b1);
        wz853.join_map_into(s862);
        b0.ascend_byte();
      }
    }
    let res863 = s852;
    rt.leave();
    res863
}

fn r57(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d867 = b0.path().len();
    rt.enter();
    let mut s864 = zp::Space::new();
    {
      let mut wz865 = s864.write_zipper();
      for h866 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h866);
        let p868 = zp::cat_path(&b0.path()[n0..d867], b"\x00");
        let p871 = zp::cat_path(b"\x0c\x04\x00", &p868);
        let mut s869 = zp::Space::new();
        {
          let mut wz870 = s869.write_zipper();
          wz870.descend_to(&p871);
          wz870.set_val(());
          wz870.ascend((&p871).len());
          wz870.join_map_into(b1.clone());
        }
        let s872 = r73(rt, d867 + 1, a1, a2, &p868, &mut *b0, &s869);
        wz865.join_map_into(s872);
        b0.ascend_byte();
      }
      for h873 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h873);
        let s874 = r57(rt, n0, a1, a2, &mut *b0, b1);
        wz865.join_map_into(s874);
        b0.ascend_byte();
      }
    }
    let res875 = s864;
    rt.leave();
    res875
}

fn r58(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d879 = b0.path().len();
    rt.enter();
    let mut s876 = zp::Space::new();
    {
      let mut wz877 = s876.write_zipper();
      for h878 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h878);
        let p880 = zp::cat_path(&b0.path()[n0..d879], b"\x00");
        let p883 = zp::cat_path(b"\x0c\x04\x00", &p880);
        let mut s881 = zp::Space::new();
        {
          let mut wz882 = s881.write_zipper();
          wz882.descend_to(&p883);
          wz882.set_val(());
          wz882.ascend((&p883).len());
          wz882.join_map_into(b1.clone());
        }
        let s884 = r74(rt, d879 + 1, a1, a2, &p880, &mut *b0, &s881);
        wz877.join_map_into(s884);
        b0.ascend_byte();
      }
      for h885 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h885);
        let s886 = r58(rt, n0, a1, a2, &mut *b0, b1);
        wz877.join_map_into(s886);
        b0.ascend_byte();
      }
    }
    let res887 = s876;
    rt.leave();
    res887
}

fn r59(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d891 = b0.path().len();
    rt.enter();
    let mut s888 = zp::Space::new();
    {
      let mut wz889 = s888.write_zipper();
      for h890 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h890);
        let p892 = zp::cat_path(&b0.path()[n0..d891], b"\x00");
        let p895 = zp::cat_path(b"\x0c\x03\x00", &p892);
        let mut s893 = zp::Space::new();
        {
          let mut wz894 = s893.write_zipper();
          wz894.descend_to(&p895);
          wz894.set_val(());
          wz894.ascend((&p895).len());
          wz894.join_map_into(b1.clone());
        }
        let s896 = r75(rt, d891 + 1, a1, a2, &p892, &mut *b0, &s893);
        wz889.join_map_into(s896);
        b0.ascend_byte();
      }
      for h897 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h897);
        let s898 = r59(rt, n0, a1, a2, &mut *b0, b1);
        wz889.join_map_into(s898);
        b0.ascend_byte();
      }
    }
    let res899 = s888;
    rt.leave();
    res899
}

fn r60(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d903 = b0.path().len();
    rt.enter();
    let mut s900 = zp::Space::new();
    {
      let mut wz901 = s900.write_zipper();
      for h902 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h902);
        let p904 = zp::cat_path(&b0.path()[n0..d903], b"\x00");
        let p907 = zp::cat_path(b"\x0c\x03\x00", &p904);
        let mut s905 = zp::Space::new();
        {
          let mut wz906 = s905.write_zipper();
          wz906.descend_to(&p907);
          wz906.set_val(());
          wz906.ascend((&p907).len());
          wz906.join_map_into(b1.clone());
        }
        let s908 = r76(rt, d903 + 1, a1, a2, &p904, &mut *b0, &s905);
        wz901.join_map_into(s908);
        b0.ascend_byte();
      }
      for h909 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h909);
        let s910 = r60(rt, n0, a1, a2, &mut *b0, b1);
        wz901.join_map_into(s910);
        b0.ascend_byte();
      }
    }
    let res911 = s900;
    rt.leave();
    res911
}

fn r61(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d915 = b0.path().len();
    rt.enter();
    let mut s912 = zp::Space::new();
    {
      let mut wz913 = s912.write_zipper();
      for h914 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h914);
        let p916 = zp::cat_path(&b0.path()[n0..d915], b"\x00");
        let p919 = zp::cat_path(b"\x0c\x03\x00", &p916);
        let mut s917 = zp::Space::new();
        {
          let mut wz918 = s917.write_zipper();
          wz918.descend_to(&p919);
          wz918.set_val(());
          wz918.ascend((&p919).len());
          wz918.join_map_into(b1.clone());
        }
        let s920 = r77(rt, d915 + 1, a1, a2, &p916, &mut *b0, &s917);
        wz913.join_map_into(s920);
        b0.ascend_byte();
      }
      for h921 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h921);
        let s922 = r61(rt, n0, a1, a2, &mut *b0, b1);
        wz913.join_map_into(s922);
        b0.ascend_byte();
      }
    }
    let res923 = s912;
    rt.leave();
    res923
}

fn r62(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d927 = b0.path().len();
    rt.enter();
    let mut s924 = zp::Space::new();
    {
      let mut wz925 = s924.write_zipper();
      for h926 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h926);
        let p928 = zp::cat_path(&b0.path()[n0..d927], b"\x00");
        let p931 = zp::cat_path(b"\x0c\x03\x00", &p928);
        let mut s929 = zp::Space::new();
        {
          let mut wz930 = s929.write_zipper();
          wz930.descend_to(&p931);
          wz930.set_val(());
          wz930.ascend((&p931).len());
          wz930.join_map_into(b1.clone());
        }
        let s932 = r78(rt, d927 + 1, a1, a2, &p928, &mut *b0, &s929);
        wz925.join_map_into(s932);
        b0.ascend_byte();
      }
      for h933 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h933);
        let s934 = r62(rt, n0, a1, a2, &mut *b0, b1);
        wz925.join_map_into(s934);
        b0.ascend_byte();
      }
    }
    let res935 = s924;
    rt.leave();
    res935
}

fn r63(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d939 = b0.path().len();
    rt.enter();
    let mut s936 = zp::Space::new();
    {
      let mut wz937 = s936.write_zipper();
      for h938 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h938);
        let p940 = zp::cat_path(&b0.path()[n0..d939], b"\x00");
        let p943 = zp::cat_path(b"\x0c\x03\x00", &p940);
        let mut s941 = zp::Space::new();
        {
          let mut wz942 = s941.write_zipper();
          wz942.descend_to(&p943);
          wz942.set_val(());
          wz942.ascend((&p943).len());
          wz942.join_map_into(b1.clone());
        }
        let s944 = r79(rt, d939 + 1, a1, a2, &p940, &mut *b0, &s941);
        wz937.join_map_into(s944);
        b0.ascend_byte();
      }
      for h945 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h945);
        let s946 = r63(rt, n0, a1, a2, &mut *b0, b1);
        wz937.join_map_into(s946);
        b0.ascend_byte();
      }
    }
    let res947 = s936;
    rt.leave();
    res947
}

fn r64(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d951 = b0.path().len();
    rt.enter();
    let mut s948 = zp::Space::new();
    {
      let mut wz949 = s948.write_zipper();
      for h950 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h950);
        let p952 = zp::cat_path(&b0.path()[n0..d951], b"\x00");
        let p955 = zp::cat_path(b"\x0c\x03\x00", &p952);
        let mut s953 = zp::Space::new();
        {
          let mut wz954 = s953.write_zipper();
          wz954.descend_to(&p955);
          wz954.set_val(());
          wz954.ascend((&p955).len());
          wz954.join_map_into(b1.clone());
        }
        let s956 = r80(rt, d951 + 1, a1, a2, &p952, &mut *b0, &s953);
        wz949.join_map_into(s956);
        b0.ascend_byte();
      }
      for h957 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h957);
        let s958 = r64(rt, n0, a1, a2, &mut *b0, b1);
        wz949.join_map_into(s958);
        b0.ascend_byte();
      }
    }
    let res959 = s948;
    rt.leave();
    res959
}

fn r65(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d963 = b0.path().len();
    rt.enter();
    let mut s960 = zp::Space::new();
    {
      let mut wz961 = s960.write_zipper();
      for h962 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h962);
        let p964 = zp::cat_path(&b0.path()[n0..d963], b"\x00");
        let p967 = zp::cat_path(b"\x0c\x03\x00", &p964);
        let mut s965 = zp::Space::new();
        {
          let mut wz966 = s965.write_zipper();
          wz966.descend_to(&p967);
          wz966.set_val(());
          wz966.ascend((&p967).len());
          wz966.join_map_into(b1.clone());
        }
        let s968 = r81(rt, d963 + 1, a1, a2, &p964, &mut *b0, &s965);
        wz961.join_map_into(s968);
        b0.ascend_byte();
      }
      for h969 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h969);
        let s970 = r65(rt, n0, a1, a2, &mut *b0, b1);
        wz961.join_map_into(s970);
        b0.ascend_byte();
      }
    }
    let res971 = s960;
    rt.leave();
    res971
}

fn r66(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d975 = b0.path().len();
    rt.enter();
    let mut s972 = zp::Space::new();
    {
      let mut wz973 = s972.write_zipper();
      for h974 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h974);
        let p976 = zp::cat_path(&b0.path()[n0..d975], b"\x00");
        let p979 = zp::cat_path(b"\x0c\x03\x00", &p976);
        let mut s977 = zp::Space::new();
        {
          let mut wz978 = s977.write_zipper();
          wz978.descend_to(&p979);
          wz978.set_val(());
          wz978.ascend((&p979).len());
          wz978.join_map_into(b1.clone());
        }
        let s980 = r82(rt, d975 + 1, a1, a2, &p976, &mut *b0, &s977);
        wz973.join_map_into(s980);
        b0.ascend_byte();
      }
      for h981 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h981);
        let s982 = r66(rt, n0, a1, a2, &mut *b0, b1);
        wz973.join_map_into(s982);
        b0.ascend_byte();
      }
    }
    let res983 = s972;
    rt.leave();
    res983
}

fn r67(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d987 = b0.path().len();
    rt.enter();
    let mut s984 = zp::Space::new();
    {
      let mut wz985 = s984.write_zipper();
      for h986 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h986);
        let p988 = zp::cat_path(&b0.path()[n0..d987], b"\x00");
        let p991 = zp::cat_path(b"\x0c\x03\x00", &p988);
        let mut s989 = zp::Space::new();
        {
          let mut wz990 = s989.write_zipper();
          wz990.descend_to(&p991);
          wz990.set_val(());
          wz990.ascend((&p991).len());
          wz990.join_map_into(b1.clone());
        }
        let s992 = r83(rt, d987 + 1, a1, a2, &p988, &mut *b0, &s989);
        wz985.join_map_into(s992);
        b0.ascend_byte();
      }
      for h993 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h993);
        let s994 = r67(rt, n0, a1, a2, &mut *b0, b1);
        wz985.join_map_into(s994);
        b0.ascend_byte();
      }
    }
    let res995 = s984;
    rt.leave();
    res995
}

fn r68(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d999 = b0.path().len();
    rt.enter();
    let mut s996 = zp::Space::new();
    {
      let mut wz997 = s996.write_zipper();
      for h998 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h998);
        let p1000 = zp::cat_path(&b0.path()[n0..d999], b"\x00");
        let p1003 = zp::cat_path(b"\x0c\x03\x00", &p1000);
        let mut s1001 = zp::Space::new();
        {
          let mut wz1002 = s1001.write_zipper();
          wz1002.descend_to(&p1003);
          wz1002.set_val(());
          wz1002.ascend((&p1003).len());
          wz1002.join_map_into(b1.clone());
        }
        let s1004 = r84(rt, d999 + 1, a1, a2, &p1000, &mut *b0, &s1001);
        wz997.join_map_into(s1004);
        b0.ascend_byte();
      }
      for h1005 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1005);
        let s1006 = r68(rt, n0, a1, a2, &mut *b0, b1);
        wz997.join_map_into(s1006);
        b0.ascend_byte();
      }
    }
    let res1007 = s996;
    rt.leave();
    res1007
}

fn r69(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1011 = b0.path().len();
    rt.enter();
    let mut s1008 = zp::Space::new();
    {
      let mut wz1009 = s1008.write_zipper();
      for h1010 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1010);
        let p1012 = zp::cat_path(&b0.path()[n0..d1011], b"\x00");
        let p1015 = zp::cat_path(b"\x0c\x03\x00", &p1012);
        let mut s1013 = zp::Space::new();
        {
          let mut wz1014 = s1013.write_zipper();
          wz1014.descend_to(&p1015);
          wz1014.set_val(());
          wz1014.ascend((&p1015).len());
          wz1014.join_map_into(b1.clone());
        }
        let s1016 = r85(rt, d1011 + 1, a1, a2, &p1012, &mut *b0, &s1013);
        wz1009.join_map_into(s1016);
        b0.ascend_byte();
      }
      for h1017 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1017);
        let s1018 = r69(rt, n0, a1, a2, &mut *b0, b1);
        wz1009.join_map_into(s1018);
        b0.ascend_byte();
      }
    }
    let res1019 = s1008;
    rt.leave();
    res1019
}

fn r70(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1023 = b0.path().len();
    rt.enter();
    let mut s1020 = zp::Space::new();
    {
      let mut wz1021 = s1020.write_zipper();
      for h1022 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1022);
        let p1024 = zp::cat_path(&b0.path()[n0..d1023], b"\x00");
        let p1027 = zp::cat_path(b"\x0c\x03\x00", &p1024);
        let mut s1025 = zp::Space::new();
        {
          let mut wz1026 = s1025.write_zipper();
          wz1026.descend_to(&p1027);
          wz1026.set_val(());
          wz1026.ascend((&p1027).len());
          wz1026.join_map_into(b1.clone());
        }
        let s1028 = r86(rt, d1023 + 1, a1, a2, &p1024, &mut *b0, &s1025);
        wz1021.join_map_into(s1028);
        b0.ascend_byte();
      }
      for h1029 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1029);
        let s1030 = r70(rt, n0, a1, a2, &mut *b0, b1);
        wz1021.join_map_into(s1030);
        b0.ascend_byte();
      }
    }
    let res1031 = s1020;
    rt.leave();
    res1031
}

fn r71(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1035 = b0.path().len();
    rt.enter();
    let mut s1032 = zp::Space::new();
    {
      let mut wz1033 = s1032.write_zipper();
      for h1034 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1034);
        let p1036 = zp::cat_path(&b0.path()[n0..d1035], b"\x00");
        let p1039 = zp::cat_path(b"\x0c\x03\x00", &p1036);
        let mut s1037 = zp::Space::new();
        {
          let mut wz1038 = s1037.write_zipper();
          wz1038.descend_to(&p1039);
          wz1038.set_val(());
          wz1038.ascend((&p1039).len());
          wz1038.join_map_into(b1.clone());
        }
        let s1040 = r87(rt, d1035 + 1, a1, a2, &p1036, &mut *b0, &s1037);
        wz1033.join_map_into(s1040);
        b0.ascend_byte();
      }
      for h1041 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1041);
        let s1042 = r71(rt, n0, a1, a2, &mut *b0, b1);
        wz1033.join_map_into(s1042);
        b0.ascend_byte();
      }
    }
    let res1043 = s1032;
    rt.leave();
    res1043
}

fn r72(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1047 = b0.path().len();
    rt.enter();
    let mut s1044 = zp::Space::new();
    {
      let mut wz1045 = s1044.write_zipper();
      for h1046 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1046);
        let p1048 = zp::cat_path(&b0.path()[n0..d1047], b"\x00");
        let p1051 = zp::cat_path(b"\x0c\x05\x00", &p1048);
        let mut s1049 = zp::Space::new();
        {
          let mut wz1050 = s1049.write_zipper();
          wz1050.descend_to(&p1051);
          wz1050.set_val(());
          wz1050.ascend((&p1051).len());
          wz1050.join_map_into(b1.clone());
        }
        let s1052 = r88(rt, d1047 + 1, a1, a2, a3, &p1048, &mut *b0, &s1049);
        wz1045.join_map_into(s1052);
        b0.ascend_byte();
      }
      for h1053 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1053);
        let s1054 = r72(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1045.join_map_into(s1054);
        b0.ascend_byte();
      }
    }
    let res1055 = s1044;
    rt.leave();
    res1055
}

fn r73(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1059 = b0.path().len();
    rt.enter();
    let mut s1056 = zp::Space::new();
    {
      let mut wz1057 = s1056.write_zipper();
      for h1058 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1058);
        let p1060 = zp::cat_path(&b0.path()[n0..d1059], b"\x00");
        let p1063 = zp::cat_path(b"\x0c\x05\x00", &p1060);
        let mut s1061 = zp::Space::new();
        {
          let mut wz1062 = s1061.write_zipper();
          wz1062.descend_to(&p1063);
          wz1062.set_val(());
          wz1062.ascend((&p1063).len());
          wz1062.join_map_into(b1.clone());
        }
        let s1064 = r89(rt, d1059 + 1, a1, a2, a3, &p1060, &mut *b0, &s1061);
        wz1057.join_map_into(s1064);
        b0.ascend_byte();
      }
      for h1065 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1065);
        let s1066 = r73(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1057.join_map_into(s1066);
        b0.ascend_byte();
      }
    }
    let res1067 = s1056;
    rt.leave();
    res1067
}

fn r74(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1071 = b0.path().len();
    rt.enter();
    let mut s1068 = zp::Space::new();
    {
      let mut wz1069 = s1068.write_zipper();
      for h1070 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1070);
        let p1072 = zp::cat_path(&b0.path()[n0..d1071], b"\x00");
        let p1075 = zp::cat_path(b"\x0c\x05\x00", &p1072);
        let mut s1073 = zp::Space::new();
        {
          let mut wz1074 = s1073.write_zipper();
          wz1074.descend_to(&p1075);
          wz1074.set_val(());
          wz1074.ascend((&p1075).len());
          wz1074.join_map_into(b1.clone());
        }
        let s1076 = r90(rt, d1071 + 1, a1, a2, a3, &p1072, &mut *b0, &s1073);
        wz1069.join_map_into(s1076);
        b0.ascend_byte();
      }
      for h1077 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1077);
        let s1078 = r74(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1069.join_map_into(s1078);
        b0.ascend_byte();
      }
    }
    let res1079 = s1068;
    rt.leave();
    res1079
}

fn r75(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1083 = b0.path().len();
    rt.enter();
    let mut s1080 = zp::Space::new();
    {
      let mut wz1081 = s1080.write_zipper();
      for h1082 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1082);
        let p1084 = zp::cat_path(&b0.path()[n0..d1083], b"\x00");
        let p1087 = zp::cat_path(b"\x0c\x05\x00", &p1084);
        let mut s1085 = zp::Space::new();
        {
          let mut wz1086 = s1085.write_zipper();
          wz1086.descend_to(&p1087);
          wz1086.set_val(());
          wz1086.ascend((&p1087).len());
          wz1086.join_map_into(b1.clone());
        }
        let s1088 = r91(rt, d1083 + 1, a1, a2, a3, &p1084, &mut *b0, &s1085);
        wz1081.join_map_into(s1088);
        b0.ascend_byte();
      }
      for h1089 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1089);
        let s1090 = r75(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1081.join_map_into(s1090);
        b0.ascend_byte();
      }
    }
    let res1091 = s1080;
    rt.leave();
    res1091
}

fn r76(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1095 = b0.path().len();
    rt.enter();
    let mut s1092 = zp::Space::new();
    {
      let mut wz1093 = s1092.write_zipper();
      for h1094 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1094);
        let p1096 = zp::cat_path(&b0.path()[n0..d1095], b"\x00");
        let p1099 = zp::cat_path(b"\x0c\x04\x00", &p1096);
        let mut s1097 = zp::Space::new();
        {
          let mut wz1098 = s1097.write_zipper();
          wz1098.descend_to(&p1099);
          wz1098.set_val(());
          wz1098.ascend((&p1099).len());
          wz1098.join_map_into(b1.clone());
        }
        let s1100 = r92(rt, d1095 + 1, a1, a2, a3, &p1096, &mut *b0, &s1097);
        wz1093.join_map_into(s1100);
        b0.ascend_byte();
      }
      for h1101 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1101);
        let s1102 = r76(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1093.join_map_into(s1102);
        b0.ascend_byte();
      }
    }
    let res1103 = s1092;
    rt.leave();
    res1103
}

fn r77(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1107 = b0.path().len();
    rt.enter();
    let mut s1104 = zp::Space::new();
    {
      let mut wz1105 = s1104.write_zipper();
      for h1106 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1106);
        let p1108 = zp::cat_path(&b0.path()[n0..d1107], b"\x00");
        let p1111 = zp::cat_path(b"\x0c\x04\x00", &p1108);
        let mut s1109 = zp::Space::new();
        {
          let mut wz1110 = s1109.write_zipper();
          wz1110.descend_to(&p1111);
          wz1110.set_val(());
          wz1110.ascend((&p1111).len());
          wz1110.join_map_into(b1.clone());
        }
        let s1112 = r93(rt, d1107 + 1, a1, a2, a3, &p1108, &mut *b0, &s1109);
        wz1105.join_map_into(s1112);
        b0.ascend_byte();
      }
      for h1113 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1113);
        let s1114 = r77(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1105.join_map_into(s1114);
        b0.ascend_byte();
      }
    }
    let res1115 = s1104;
    rt.leave();
    res1115
}

fn r78(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1119 = b0.path().len();
    rt.enter();
    let mut s1116 = zp::Space::new();
    {
      let mut wz1117 = s1116.write_zipper();
      for h1118 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1118);
        let p1120 = zp::cat_path(&b0.path()[n0..d1119], b"\x00");
        let p1123 = zp::cat_path(b"\x0c\x04\x00", &p1120);
        let mut s1121 = zp::Space::new();
        {
          let mut wz1122 = s1121.write_zipper();
          wz1122.descend_to(&p1123);
          wz1122.set_val(());
          wz1122.ascend((&p1123).len());
          wz1122.join_map_into(b1.clone());
        }
        let s1124 = r94(rt, d1119 + 1, a1, a2, a3, &p1120, &mut *b0, &s1121);
        wz1117.join_map_into(s1124);
        b0.ascend_byte();
      }
      for h1125 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1125);
        let s1126 = r78(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1117.join_map_into(s1126);
        b0.ascend_byte();
      }
    }
    let res1127 = s1116;
    rt.leave();
    res1127
}

fn r79(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1131 = b0.path().len();
    rt.enter();
    let mut s1128 = zp::Space::new();
    {
      let mut wz1129 = s1128.write_zipper();
      for h1130 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1130);
        let p1132 = zp::cat_path(&b0.path()[n0..d1131], b"\x00");
        let p1135 = zp::cat_path(b"\x0c\x04\x00", &p1132);
        let mut s1133 = zp::Space::new();
        {
          let mut wz1134 = s1133.write_zipper();
          wz1134.descend_to(&p1135);
          wz1134.set_val(());
          wz1134.ascend((&p1135).len());
          wz1134.join_map_into(b1.clone());
        }
        let s1136 = r95(rt, d1131 + 1, a1, a2, a3, &p1132, &mut *b0, &s1133);
        wz1129.join_map_into(s1136);
        b0.ascend_byte();
      }
      for h1137 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1137);
        let s1138 = r79(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1129.join_map_into(s1138);
        b0.ascend_byte();
      }
    }
    let res1139 = s1128;
    rt.leave();
    res1139
}

fn r80(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1143 = b0.path().len();
    rt.enter();
    let mut s1140 = zp::Space::new();
    {
      let mut wz1141 = s1140.write_zipper();
      for h1142 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1142);
        let p1144 = zp::cat_path(&b0.path()[n0..d1143], b"\x00");
        let p1147 = zp::cat_path(b"\x0c\x04\x00", &p1144);
        let mut s1145 = zp::Space::new();
        {
          let mut wz1146 = s1145.write_zipper();
          wz1146.descend_to(&p1147);
          wz1146.set_val(());
          wz1146.ascend((&p1147).len());
          wz1146.join_map_into(b1.clone());
        }
        let s1148 = r96(rt, d1143 + 1, a1, a2, a3, &p1144, &mut *b0, &s1145);
        wz1141.join_map_into(s1148);
        b0.ascend_byte();
      }
      for h1149 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1149);
        let s1150 = r80(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1141.join_map_into(s1150);
        b0.ascend_byte();
      }
    }
    let res1151 = s1140;
    rt.leave();
    res1151
}

fn r81(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1155 = b0.path().len();
    rt.enter();
    let mut s1152 = zp::Space::new();
    {
      let mut wz1153 = s1152.write_zipper();
      for h1154 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1154);
        let p1156 = zp::cat_path(&b0.path()[n0..d1155], b"\x00");
        let p1159 = zp::cat_path(b"\x0c\x04\x00", &p1156);
        let mut s1157 = zp::Space::new();
        {
          let mut wz1158 = s1157.write_zipper();
          wz1158.descend_to(&p1159);
          wz1158.set_val(());
          wz1158.ascend((&p1159).len());
          wz1158.join_map_into(b1.clone());
        }
        let s1160 = r97(rt, d1155 + 1, a1, a2, a3, &p1156, &mut *b0, &s1157);
        wz1153.join_map_into(s1160);
        b0.ascend_byte();
      }
      for h1161 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1161);
        let s1162 = r81(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1153.join_map_into(s1162);
        b0.ascend_byte();
      }
    }
    let res1163 = s1152;
    rt.leave();
    res1163
}

fn r82(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1167 = b0.path().len();
    rt.enter();
    let mut s1164 = zp::Space::new();
    {
      let mut wz1165 = s1164.write_zipper();
      for h1166 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1166);
        let p1168 = zp::cat_path(&b0.path()[n0..d1167], b"\x00");
        let p1171 = zp::cat_path(b"\x0c\x04\x00", &p1168);
        let mut s1169 = zp::Space::new();
        {
          let mut wz1170 = s1169.write_zipper();
          wz1170.descend_to(&p1171);
          wz1170.set_val(());
          wz1170.ascend((&p1171).len());
          wz1170.join_map_into(b1.clone());
        }
        let s1172 = r98(rt, d1167 + 1, a1, a2, a3, &p1168, &mut *b0, &s1169);
        wz1165.join_map_into(s1172);
        b0.ascend_byte();
      }
      for h1173 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1173);
        let s1174 = r82(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1165.join_map_into(s1174);
        b0.ascend_byte();
      }
    }
    let res1175 = s1164;
    rt.leave();
    res1175
}

fn r83(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1179 = b0.path().len();
    rt.enter();
    let mut s1176 = zp::Space::new();
    {
      let mut wz1177 = s1176.write_zipper();
      for h1178 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1178);
        let p1180 = zp::cat_path(&b0.path()[n0..d1179], b"\x00");
        let p1183 = zp::cat_path(b"\x0c\x04\x00", &p1180);
        let mut s1181 = zp::Space::new();
        {
          let mut wz1182 = s1181.write_zipper();
          wz1182.descend_to(&p1183);
          wz1182.set_val(());
          wz1182.ascend((&p1183).len());
          wz1182.join_map_into(b1.clone());
        }
        let s1184 = r99(rt, d1179 + 1, a1, a2, a3, &p1180, &mut *b0, &s1181);
        wz1177.join_map_into(s1184);
        b0.ascend_byte();
      }
      for h1185 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1185);
        let s1186 = r83(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1177.join_map_into(s1186);
        b0.ascend_byte();
      }
    }
    let res1187 = s1176;
    rt.leave();
    res1187
}

fn r84(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1191 = b0.path().len();
    rt.enter();
    let mut s1188 = zp::Space::new();
    {
      let mut wz1189 = s1188.write_zipper();
      for h1190 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1190);
        let p1192 = zp::cat_path(&b0.path()[n0..d1191], b"\x00");
        let p1195 = zp::cat_path(b"\x0c\x04\x00", &p1192);
        let mut s1193 = zp::Space::new();
        {
          let mut wz1194 = s1193.write_zipper();
          wz1194.descend_to(&p1195);
          wz1194.set_val(());
          wz1194.ascend((&p1195).len());
          wz1194.join_map_into(b1.clone());
        }
        let s1196 = r100(rt, d1191 + 1, a1, a2, a3, &p1192, &mut *b0, &s1193);
        wz1189.join_map_into(s1196);
        b0.ascend_byte();
      }
      for h1197 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1197);
        let s1198 = r84(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1189.join_map_into(s1198);
        b0.ascend_byte();
      }
    }
    let res1199 = s1188;
    rt.leave();
    res1199
}

fn r85(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1203 = b0.path().len();
    rt.enter();
    let mut s1200 = zp::Space::new();
    {
      let mut wz1201 = s1200.write_zipper();
      for h1202 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1202);
        let p1204 = zp::cat_path(&b0.path()[n0..d1203], b"\x00");
        let p1207 = zp::cat_path(b"\x0c\x04\x00", &p1204);
        let mut s1205 = zp::Space::new();
        {
          let mut wz1206 = s1205.write_zipper();
          wz1206.descend_to(&p1207);
          wz1206.set_val(());
          wz1206.ascend((&p1207).len());
          wz1206.join_map_into(b1.clone());
        }
        let s1208 = r101(rt, d1203 + 1, a1, a2, a3, &p1204, &mut *b0, &s1205);
        wz1201.join_map_into(s1208);
        b0.ascend_byte();
      }
      for h1209 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1209);
        let s1210 = r85(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1201.join_map_into(s1210);
        b0.ascend_byte();
      }
    }
    let res1211 = s1200;
    rt.leave();
    res1211
}

fn r86(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1215 = b0.path().len();
    rt.enter();
    let mut s1212 = zp::Space::new();
    {
      let mut wz1213 = s1212.write_zipper();
      for h1214 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1214);
        let p1216 = zp::cat_path(&b0.path()[n0..d1215], b"\x00");
        let p1219 = zp::cat_path(b"\x0c\x04\x00", &p1216);
        let mut s1217 = zp::Space::new();
        {
          let mut wz1218 = s1217.write_zipper();
          wz1218.descend_to(&p1219);
          wz1218.set_val(());
          wz1218.ascend((&p1219).len());
          wz1218.join_map_into(b1.clone());
        }
        let s1220 = r102(rt, d1215 + 1, a1, a2, a3, &p1216, &mut *b0, &s1217);
        wz1213.join_map_into(s1220);
        b0.ascend_byte();
      }
      for h1221 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1221);
        let s1222 = r86(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1213.join_map_into(s1222);
        b0.ascend_byte();
      }
    }
    let res1223 = s1212;
    rt.leave();
    res1223
}

fn r87(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1227 = b0.path().len();
    rt.enter();
    let mut s1224 = zp::Space::new();
    {
      let mut wz1225 = s1224.write_zipper();
      for h1226 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1226);
        let p1228 = zp::cat_path(&b0.path()[n0..d1227], b"\x00");
        let p1231 = zp::cat_path(b"\x0c\x04\x00", &p1228);
        let mut s1229 = zp::Space::new();
        {
          let mut wz1230 = s1229.write_zipper();
          wz1230.descend_to(&p1231);
          wz1230.set_val(());
          wz1230.ascend((&p1231).len());
          wz1230.join_map_into(b1.clone());
        }
        let s1232 = r103(rt, d1227 + 1, a1, a2, a3, &p1228, &mut *b0, &s1229);
        wz1225.join_map_into(s1232);
        b0.ascend_byte();
      }
      for h1233 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1233);
        let s1234 = r87(rt, n0, a1, a2, a3, &mut *b0, b1);
        wz1225.join_map_into(s1234);
        b0.ascend_byte();
      }
    }
    let res1235 = s1224;
    rt.leave();
    res1235
}

fn r88(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1239 = b0.path().len();
    rt.enter();
    let mut s1236 = zp::Space::new();
    {
      let mut wz1237 = s1236.write_zipper();
      for h1238 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1238);
        let p1240 = zp::cat_path(&b0.path()[n0..d1239], b"\x00");
        let p1243 = zp::cat_path(b"\x0c\x06\x00", &p1240);
        let mut s1241 = zp::Space::new();
        {
          let mut wz1242 = s1241.write_zipper();
          wz1242.descend_to(&p1243);
          wz1242.set_val(());
          wz1242.ascend((&p1243).len());
          wz1242.join_map_into(b1.clone());
        }
        let s1244 = r104(rt, d1239 + 1, a1, a2, a3, a4, &p1240, &mut *b0, &s1241);
        wz1237.join_map_into(s1244);
        b0.ascend_byte();
      }
      for h1245 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1245);
        let s1246 = r88(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1237.join_map_into(s1246);
        b0.ascend_byte();
      }
    }
    let res1247 = s1236;
    rt.leave();
    res1247
}

fn r89(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1251 = b0.path().len();
    rt.enter();
    let mut s1248 = zp::Space::new();
    {
      let mut wz1249 = s1248.write_zipper();
      for h1250 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1250);
        let p1252 = zp::cat_path(&b0.path()[n0..d1251], b"\x00");
        let p1255 = zp::cat_path(b"\x0c\x06\x00", &p1252);
        let mut s1253 = zp::Space::new();
        {
          let mut wz1254 = s1253.write_zipper();
          wz1254.descend_to(&p1255);
          wz1254.set_val(());
          wz1254.ascend((&p1255).len());
          wz1254.join_map_into(b1.clone());
        }
        let s1256 = r105(rt, d1251 + 1, a1, a2, a3, a4, &p1252, &mut *b0, &s1253);
        wz1249.join_map_into(s1256);
        b0.ascend_byte();
      }
      for h1257 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1257);
        let s1258 = r89(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1249.join_map_into(s1258);
        b0.ascend_byte();
      }
    }
    let res1259 = s1248;
    rt.leave();
    res1259
}

fn r90(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1263 = b0.path().len();
    rt.enter();
    let mut s1260 = zp::Space::new();
    {
      let mut wz1261 = s1260.write_zipper();
      for h1262 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1262);
        let p1264 = zp::cat_path(&b0.path()[n0..d1263], b"\x00");
        let p1267 = zp::cat_path(b"\x0c\x06\x00", &p1264);
        let mut s1265 = zp::Space::new();
        {
          let mut wz1266 = s1265.write_zipper();
          wz1266.descend_to(&p1267);
          wz1266.set_val(());
          wz1266.ascend((&p1267).len());
          wz1266.join_map_into(b1.clone());
        }
        let s1268 = r106(rt, d1263 + 1, a1, a2, a3, a4, &p1264, &mut *b0, &s1265);
        wz1261.join_map_into(s1268);
        b0.ascend_byte();
      }
      for h1269 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1269);
        let s1270 = r90(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1261.join_map_into(s1270);
        b0.ascend_byte();
      }
    }
    let res1271 = s1260;
    rt.leave();
    res1271
}

fn r91(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1275 = b0.path().len();
    rt.enter();
    let mut s1272 = zp::Space::new();
    {
      let mut wz1273 = s1272.write_zipper();
      for h1274 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1274);
        let p1276 = zp::cat_path(&b0.path()[n0..d1275], b"\x00");
        let p1279 = zp::cat_path(b"\x0c\x06\x00", &p1276);
        let mut s1277 = zp::Space::new();
        {
          let mut wz1278 = s1277.write_zipper();
          wz1278.descend_to(&p1279);
          wz1278.set_val(());
          wz1278.ascend((&p1279).len());
          wz1278.join_map_into(b1.clone());
        }
        let s1280 = r107(rt, d1275 + 1, a1, a2, a3, a4, &p1276, &mut *b0, &s1277);
        wz1273.join_map_into(s1280);
        b0.ascend_byte();
      }
      for h1281 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1281);
        let s1282 = r91(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1273.join_map_into(s1282);
        b0.ascend_byte();
      }
    }
    let res1283 = s1272;
    rt.leave();
    res1283
}

fn r92(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1287 = b0.path().len();
    rt.enter();
    let mut s1284 = zp::Space::new();
    {
      let mut wz1285 = s1284.write_zipper();
      for h1286 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1286);
        let p1288 = zp::cat_path(&b0.path()[n0..d1287], b"\x00");
        let p1291 = zp::cat_path(b"\x0c\x06\x00", &p1288);
        let mut s1289 = zp::Space::new();
        {
          let mut wz1290 = s1289.write_zipper();
          wz1290.descend_to(&p1291);
          wz1290.set_val(());
          wz1290.ascend((&p1291).len());
          wz1290.join_map_into(b1.clone());
        }
        let s1292 = r108(rt, d1287 + 1, a1, a2, a3, a4, &p1288, &mut *b0, &s1289);
        wz1285.join_map_into(s1292);
        b0.ascend_byte();
      }
      for h1293 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1293);
        let s1294 = r92(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1285.join_map_into(s1294);
        b0.ascend_byte();
      }
    }
    let res1295 = s1284;
    rt.leave();
    res1295
}

fn r93(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1299 = b0.path().len();
    rt.enter();
    let mut s1296 = zp::Space::new();
    {
      let mut wz1297 = s1296.write_zipper();
      for h1298 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1298);
        let p1300 = zp::cat_path(&b0.path()[n0..d1299], b"\x00");
        let p1303 = zp::cat_path(b"\x0c\x05\x00", &p1300);
        let mut s1301 = zp::Space::new();
        {
          let mut wz1302 = s1301.write_zipper();
          wz1302.descend_to(&p1303);
          wz1302.set_val(());
          wz1302.ascend((&p1303).len());
          wz1302.join_map_into(b1.clone());
        }
        let s1304 = r109(rt, d1299 + 1, a1, a2, a3, a4, &p1300, &mut *b0, &s1301);
        wz1297.join_map_into(s1304);
        b0.ascend_byte();
      }
      for h1305 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1305);
        let s1306 = r93(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1297.join_map_into(s1306);
        b0.ascend_byte();
      }
    }
    let res1307 = s1296;
    rt.leave();
    res1307
}

fn r94(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1311 = b0.path().len();
    rt.enter();
    let mut s1308 = zp::Space::new();
    {
      let mut wz1309 = s1308.write_zipper();
      for h1310 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1310);
        let p1312 = zp::cat_path(&b0.path()[n0..d1311], b"\x00");
        let p1315 = zp::cat_path(b"\x0c\x05\x00", &p1312);
        let mut s1313 = zp::Space::new();
        {
          let mut wz1314 = s1313.write_zipper();
          wz1314.descend_to(&p1315);
          wz1314.set_val(());
          wz1314.ascend((&p1315).len());
          wz1314.join_map_into(b1.clone());
        }
        let s1316 = r110(rt, d1311 + 1, a1, a2, a3, a4, &p1312, &mut *b0, &s1313);
        wz1309.join_map_into(s1316);
        b0.ascend_byte();
      }
      for h1317 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1317);
        let s1318 = r94(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1309.join_map_into(s1318);
        b0.ascend_byte();
      }
    }
    let res1319 = s1308;
    rt.leave();
    res1319
}

fn r95(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1323 = b0.path().len();
    rt.enter();
    let mut s1320 = zp::Space::new();
    {
      let mut wz1321 = s1320.write_zipper();
      for h1322 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1322);
        let p1324 = zp::cat_path(&b0.path()[n0..d1323], b"\x00");
        let p1327 = zp::cat_path(b"\x0c\x05\x00", &p1324);
        let mut s1325 = zp::Space::new();
        {
          let mut wz1326 = s1325.write_zipper();
          wz1326.descend_to(&p1327);
          wz1326.set_val(());
          wz1326.ascend((&p1327).len());
          wz1326.join_map_into(b1.clone());
        }
        let s1328 = r111(rt, d1323 + 1, a1, a2, a3, a4, &p1324, &mut *b0, &s1325);
        wz1321.join_map_into(s1328);
        b0.ascend_byte();
      }
      for h1329 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1329);
        let s1330 = r95(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1321.join_map_into(s1330);
        b0.ascend_byte();
      }
    }
    let res1331 = s1320;
    rt.leave();
    res1331
}

fn r96(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1335 = b0.path().len();
    rt.enter();
    let mut s1332 = zp::Space::new();
    {
      let mut wz1333 = s1332.write_zipper();
      for h1334 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1334);
        let p1336 = zp::cat_path(&b0.path()[n0..d1335], b"\x00");
        let p1339 = zp::cat_path(b"\x0c\x05\x00", &p1336);
        let mut s1337 = zp::Space::new();
        {
          let mut wz1338 = s1337.write_zipper();
          wz1338.descend_to(&p1339);
          wz1338.set_val(());
          wz1338.ascend((&p1339).len());
          wz1338.join_map_into(b1.clone());
        }
        let s1340 = r112(rt, d1335 + 1, a1, a2, a3, a4, &p1336, &mut *b0, &s1337);
        wz1333.join_map_into(s1340);
        b0.ascend_byte();
      }
      for h1341 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1341);
        let s1342 = r96(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1333.join_map_into(s1342);
        b0.ascend_byte();
      }
    }
    let res1343 = s1332;
    rt.leave();
    res1343
}

fn r97(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1347 = b0.path().len();
    rt.enter();
    let mut s1344 = zp::Space::new();
    {
      let mut wz1345 = s1344.write_zipper();
      for h1346 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1346);
        let p1348 = zp::cat_path(&b0.path()[n0..d1347], b"\x00");
        let p1351 = zp::cat_path(b"\x0c\x05\x00", &p1348);
        let mut s1349 = zp::Space::new();
        {
          let mut wz1350 = s1349.write_zipper();
          wz1350.descend_to(&p1351);
          wz1350.set_val(());
          wz1350.ascend((&p1351).len());
          wz1350.join_map_into(b1.clone());
        }
        let s1352 = r113(rt, d1347 + 1, a1, a2, a3, a4, &p1348, &mut *b0, &s1349);
        wz1345.join_map_into(s1352);
        b0.ascend_byte();
      }
      for h1353 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1353);
        let s1354 = r97(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1345.join_map_into(s1354);
        b0.ascend_byte();
      }
    }
    let res1355 = s1344;
    rt.leave();
    res1355
}

fn r98(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1359 = b0.path().len();
    rt.enter();
    let mut s1356 = zp::Space::new();
    {
      let mut wz1357 = s1356.write_zipper();
      for h1358 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1358);
        let p1360 = zp::cat_path(&b0.path()[n0..d1359], b"\x00");
        let p1363 = zp::cat_path(b"\x0c\x05\x00", &p1360);
        let mut s1361 = zp::Space::new();
        {
          let mut wz1362 = s1361.write_zipper();
          wz1362.descend_to(&p1363);
          wz1362.set_val(());
          wz1362.ascend((&p1363).len());
          wz1362.join_map_into(b1.clone());
        }
        let s1364 = r114(rt, d1359 + 1, a1, a2, a3, a4, &p1360, &mut *b0, &s1361);
        wz1357.join_map_into(s1364);
        b0.ascend_byte();
      }
      for h1365 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1365);
        let s1366 = r98(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1357.join_map_into(s1366);
        b0.ascend_byte();
      }
    }
    let res1367 = s1356;
    rt.leave();
    res1367
}

fn r99(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1371 = b0.path().len();
    rt.enter();
    let mut s1368 = zp::Space::new();
    {
      let mut wz1369 = s1368.write_zipper();
      for h1370 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1370);
        let p1372 = zp::cat_path(&b0.path()[n0..d1371], b"\x00");
        let p1375 = zp::cat_path(b"\x0c\x05\x00", &p1372);
        let mut s1373 = zp::Space::new();
        {
          let mut wz1374 = s1373.write_zipper();
          wz1374.descend_to(&p1375);
          wz1374.set_val(());
          wz1374.ascend((&p1375).len());
          wz1374.join_map_into(b1.clone());
        }
        let s1376 = r115(rt, d1371 + 1, a1, a2, a3, a4, &p1372, &mut *b0, &s1373);
        wz1369.join_map_into(s1376);
        b0.ascend_byte();
      }
      for h1377 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1377);
        let s1378 = r99(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1369.join_map_into(s1378);
        b0.ascend_byte();
      }
    }
    let res1379 = s1368;
    rt.leave();
    res1379
}

fn r100(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1383 = b0.path().len();
    rt.enter();
    let mut s1380 = zp::Space::new();
    {
      let mut wz1381 = s1380.write_zipper();
      for h1382 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1382);
        let p1384 = zp::cat_path(&b0.path()[n0..d1383], b"\x00");
        let p1387 = zp::cat_path(b"\x0c\x05\x00", &p1384);
        let mut s1385 = zp::Space::new();
        {
          let mut wz1386 = s1385.write_zipper();
          wz1386.descend_to(&p1387);
          wz1386.set_val(());
          wz1386.ascend((&p1387).len());
          wz1386.join_map_into(b1.clone());
        }
        let s1388 = r116(rt, d1383 + 1, a1, a2, a3, a4, &p1384, &mut *b0, &s1385);
        wz1381.join_map_into(s1388);
        b0.ascend_byte();
      }
      for h1389 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1389);
        let s1390 = r100(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1381.join_map_into(s1390);
        b0.ascend_byte();
      }
    }
    let res1391 = s1380;
    rt.leave();
    res1391
}

fn r101(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1395 = b0.path().len();
    rt.enter();
    let mut s1392 = zp::Space::new();
    {
      let mut wz1393 = s1392.write_zipper();
      for h1394 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1394);
        let p1396 = zp::cat_path(&b0.path()[n0..d1395], b"\x00");
        let p1399 = zp::cat_path(b"\x0c\x05\x00", &p1396);
        let mut s1397 = zp::Space::new();
        {
          let mut wz1398 = s1397.write_zipper();
          wz1398.descend_to(&p1399);
          wz1398.set_val(());
          wz1398.ascend((&p1399).len());
          wz1398.join_map_into(b1.clone());
        }
        let s1400 = r117(rt, d1395 + 1, a1, a2, a3, a4, &p1396, &mut *b0, &s1397);
        wz1393.join_map_into(s1400);
        b0.ascend_byte();
      }
      for h1401 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1401);
        let s1402 = r101(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1393.join_map_into(s1402);
        b0.ascend_byte();
      }
    }
    let res1403 = s1392;
    rt.leave();
    res1403
}

fn r102(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1407 = b0.path().len();
    rt.enter();
    let mut s1404 = zp::Space::new();
    {
      let mut wz1405 = s1404.write_zipper();
      for h1406 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1406);
        let p1408 = zp::cat_path(&b0.path()[n0..d1407], b"\x00");
        let p1411 = zp::cat_path(b"\x0c\x05\x00", &p1408);
        let mut s1409 = zp::Space::new();
        {
          let mut wz1410 = s1409.write_zipper();
          wz1410.descend_to(&p1411);
          wz1410.set_val(());
          wz1410.ascend((&p1411).len());
          wz1410.join_map_into(b1.clone());
        }
        let s1412 = r118(rt, d1407 + 1, a1, a2, a3, a4, &p1408, &mut *b0, &s1409);
        wz1405.join_map_into(s1412);
        b0.ascend_byte();
      }
      for h1413 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1413);
        let s1414 = r102(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1405.join_map_into(s1414);
        b0.ascend_byte();
      }
    }
    let res1415 = s1404;
    rt.leave();
    res1415
}

fn r103(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1419 = b0.path().len();
    rt.enter();
    let mut s1416 = zp::Space::new();
    {
      let mut wz1417 = s1416.write_zipper();
      for h1418 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1418);
        let p1420 = zp::cat_path(&b0.path()[n0..d1419], b"\x00");
        let p1423 = zp::cat_path(b"\x0c\x05\x00", &p1420);
        let mut s1421 = zp::Space::new();
        {
          let mut wz1422 = s1421.write_zipper();
          wz1422.descend_to(&p1423);
          wz1422.set_val(());
          wz1422.ascend((&p1423).len());
          wz1422.join_map_into(b1.clone());
        }
        let s1424 = r119(rt, d1419 + 1, a1, a2, a3, a4, &p1420, &mut *b0, &s1421);
        wz1417.join_map_into(s1424);
        b0.ascend_byte();
      }
      for h1425 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1425);
        let s1426 = r103(rt, n0, a1, a2, a3, a4, &mut *b0, b1);
        wz1417.join_map_into(s1426);
        b0.ascend_byte();
      }
    }
    let res1427 = s1416;
    rt.leave();
    res1427
}

fn r104(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1431 = b0.path().len();
    rt.enter();
    let mut s1428 = zp::Space::new();
    {
      let mut wz1429 = s1428.write_zipper();
      for h1430 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1430);
        let p1432 = zp::cat_path(&b0.path()[n0..d1431], b"\x00");
        let p1435 = zp::cat_path(b"\x0c\x07\x00", &p1432);
        let mut s1433 = zp::Space::new();
        {
          let mut wz1434 = s1433.write_zipper();
          wz1434.descend_to(&p1435);
          wz1434.set_val(());
          wz1434.ascend((&p1435).len());
          wz1434.join_map_into(b1.clone());
        }
        let s1436 = r120(rt, d1431 + 1, a1, a2, a3, a4, a5, &p1432, &mut *b0, &s1433);
        wz1429.join_map_into(s1436);
        b0.ascend_byte();
      }
      for h1437 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1437);
        let s1438 = r104(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1429.join_map_into(s1438);
        b0.ascend_byte();
      }
    }
    let res1439 = s1428;
    rt.leave();
    res1439
}

fn r105(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1443 = b0.path().len();
    rt.enter();
    let mut s1440 = zp::Space::new();
    {
      let mut wz1441 = s1440.write_zipper();
      for h1442 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1442);
        let p1444 = zp::cat_path(&b0.path()[n0..d1443], b"\x00");
        let p1447 = zp::cat_path(b"\x0c\x07\x00", &p1444);
        let mut s1445 = zp::Space::new();
        {
          let mut wz1446 = s1445.write_zipper();
          wz1446.descend_to(&p1447);
          wz1446.set_val(());
          wz1446.ascend((&p1447).len());
          wz1446.join_map_into(b1.clone());
        }
        let s1448 = r121(rt, d1443 + 1, a1, a2, a3, a4, a5, &p1444, &mut *b0, &s1445);
        wz1441.join_map_into(s1448);
        b0.ascend_byte();
      }
      for h1449 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1449);
        let s1450 = r105(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1441.join_map_into(s1450);
        b0.ascend_byte();
      }
    }
    let res1451 = s1440;
    rt.leave();
    res1451
}

fn r106(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1455 = b0.path().len();
    rt.enter();
    let mut s1452 = zp::Space::new();
    {
      let mut wz1453 = s1452.write_zipper();
      for h1454 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1454);
        let p1456 = zp::cat_path(&b0.path()[n0..d1455], b"\x00");
        let p1459 = zp::cat_path(b"\x0c\x07\x00", &p1456);
        let mut s1457 = zp::Space::new();
        {
          let mut wz1458 = s1457.write_zipper();
          wz1458.descend_to(&p1459);
          wz1458.set_val(());
          wz1458.ascend((&p1459).len());
          wz1458.join_map_into(b1.clone());
        }
        let s1460 = r122(rt, d1455 + 1, a1, a2, a3, a4, a5, &p1456, &mut *b0, &s1457);
        wz1453.join_map_into(s1460);
        b0.ascend_byte();
      }
      for h1461 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1461);
        let s1462 = r106(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1453.join_map_into(s1462);
        b0.ascend_byte();
      }
    }
    let res1463 = s1452;
    rt.leave();
    res1463
}

fn r107(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1467 = b0.path().len();
    rt.enter();
    let mut s1464 = zp::Space::new();
    {
      let mut wz1465 = s1464.write_zipper();
      for h1466 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1466);
        let p1468 = zp::cat_path(&b0.path()[n0..d1467], b"\x00");
        let p1471 = zp::cat_path(b"\x0c\x07\x00", &p1468);
        let mut s1469 = zp::Space::new();
        {
          let mut wz1470 = s1469.write_zipper();
          wz1470.descend_to(&p1471);
          wz1470.set_val(());
          wz1470.ascend((&p1471).len());
          wz1470.join_map_into(b1.clone());
        }
        let s1472 = r123(rt, d1467 + 1, a1, a2, a3, a4, a5, &p1468, &mut *b0, &s1469);
        wz1465.join_map_into(s1472);
        b0.ascend_byte();
      }
      for h1473 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1473);
        let s1474 = r107(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1465.join_map_into(s1474);
        b0.ascend_byte();
      }
    }
    let res1475 = s1464;
    rt.leave();
    res1475
}

fn r108(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1479 = b0.path().len();
    rt.enter();
    let mut s1476 = zp::Space::new();
    {
      let mut wz1477 = s1476.write_zipper();
      for h1478 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1478);
        let p1480 = zp::cat_path(&b0.path()[n0..d1479], b"\x00");
        let p1483 = zp::cat_path(b"\x0c\x07\x00", &p1480);
        let mut s1481 = zp::Space::new();
        {
          let mut wz1482 = s1481.write_zipper();
          wz1482.descend_to(&p1483);
          wz1482.set_val(());
          wz1482.ascend((&p1483).len());
          wz1482.join_map_into(b1.clone());
        }
        let s1484 = r124(rt, d1479 + 1, a1, a2, a3, a4, a5, &p1480, &mut *b0, &s1481);
        wz1477.join_map_into(s1484);
        b0.ascend_byte();
      }
      for h1485 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1485);
        let s1486 = r108(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1477.join_map_into(s1486);
        b0.ascend_byte();
      }
    }
    let res1487 = s1476;
    rt.leave();
    res1487
}

fn r109(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1491 = b0.path().len();
    rt.enter();
    let mut s1488 = zp::Space::new();
    {
      let mut wz1489 = s1488.write_zipper();
      for h1490 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1490);
        let p1492 = zp::cat_path(&b0.path()[n0..d1491], b"\x00");
        let p1495 = zp::cat_path(b"\x0c\x07\x00", &p1492);
        let mut s1493 = zp::Space::new();
        {
          let mut wz1494 = s1493.write_zipper();
          wz1494.descend_to(&p1495);
          wz1494.set_val(());
          wz1494.ascend((&p1495).len());
          wz1494.join_map_into(b1.clone());
        }
        let s1496 = r125(rt, d1491 + 1, a1, a2, a3, a4, a5, &p1492, &mut *b0, &s1493);
        wz1489.join_map_into(s1496);
        b0.ascend_byte();
      }
      for h1497 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1497);
        let s1498 = r109(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1489.join_map_into(s1498);
        b0.ascend_byte();
      }
    }
    let res1499 = s1488;
    rt.leave();
    res1499
}

fn r110(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1503 = b0.path().len();
    rt.enter();
    let mut s1500 = zp::Space::new();
    {
      let mut wz1501 = s1500.write_zipper();
      for h1502 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1502);
        let p1504 = zp::cat_path(&b0.path()[n0..d1503], b"\x00");
        let p1507 = zp::cat_path(b"\x0c\x06\x00", &p1504);
        let mut s1505 = zp::Space::new();
        {
          let mut wz1506 = s1505.write_zipper();
          wz1506.descend_to(&p1507);
          wz1506.set_val(());
          wz1506.ascend((&p1507).len());
          wz1506.join_map_into(b1.clone());
        }
        let s1508 = r126(rt, d1503 + 1, a1, a2, a3, a4, a5, &p1504, &mut *b0, &s1505);
        wz1501.join_map_into(s1508);
        b0.ascend_byte();
      }
      for h1509 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1509);
        let s1510 = r110(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1501.join_map_into(s1510);
        b0.ascend_byte();
      }
    }
    let res1511 = s1500;
    rt.leave();
    res1511
}

fn r111(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1515 = b0.path().len();
    rt.enter();
    let mut s1512 = zp::Space::new();
    {
      let mut wz1513 = s1512.write_zipper();
      for h1514 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1514);
        let p1516 = zp::cat_path(&b0.path()[n0..d1515], b"\x00");
        let p1519 = zp::cat_path(b"\x0c\x06\x00", &p1516);
        let mut s1517 = zp::Space::new();
        {
          let mut wz1518 = s1517.write_zipper();
          wz1518.descend_to(&p1519);
          wz1518.set_val(());
          wz1518.ascend((&p1519).len());
          wz1518.join_map_into(b1.clone());
        }
        let s1520 = r127(rt, d1515 + 1, a1, a2, a3, a4, a5, &p1516, &mut *b0, &s1517);
        wz1513.join_map_into(s1520);
        b0.ascend_byte();
      }
      for h1521 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1521);
        let s1522 = r111(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1513.join_map_into(s1522);
        b0.ascend_byte();
      }
    }
    let res1523 = s1512;
    rt.leave();
    res1523
}

fn r112(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1527 = b0.path().len();
    rt.enter();
    let mut s1524 = zp::Space::new();
    {
      let mut wz1525 = s1524.write_zipper();
      for h1526 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1526);
        let p1528 = zp::cat_path(&b0.path()[n0..d1527], b"\x00");
        let p1531 = zp::cat_path(b"\x0c\x06\x00", &p1528);
        let mut s1529 = zp::Space::new();
        {
          let mut wz1530 = s1529.write_zipper();
          wz1530.descend_to(&p1531);
          wz1530.set_val(());
          wz1530.ascend((&p1531).len());
          wz1530.join_map_into(b1.clone());
        }
        let s1532 = r128(rt, d1527 + 1, a1, a2, a3, a4, a5, &p1528, &mut *b0, &s1529);
        wz1525.join_map_into(s1532);
        b0.ascend_byte();
      }
      for h1533 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1533);
        let s1534 = r112(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1525.join_map_into(s1534);
        b0.ascend_byte();
      }
    }
    let res1535 = s1524;
    rt.leave();
    res1535
}

fn r113(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1539 = b0.path().len();
    rt.enter();
    let mut s1536 = zp::Space::new();
    {
      let mut wz1537 = s1536.write_zipper();
      for h1538 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1538);
        let p1540 = zp::cat_path(&b0.path()[n0..d1539], b"\x00");
        let p1543 = zp::cat_path(b"\x0c\x06\x00", &p1540);
        let mut s1541 = zp::Space::new();
        {
          let mut wz1542 = s1541.write_zipper();
          wz1542.descend_to(&p1543);
          wz1542.set_val(());
          wz1542.ascend((&p1543).len());
          wz1542.join_map_into(b1.clone());
        }
        let s1544 = r129(rt, d1539 + 1, a1, a2, a3, a4, a5, &p1540, &mut *b0, &s1541);
        wz1537.join_map_into(s1544);
        b0.ascend_byte();
      }
      for h1545 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1545);
        let s1546 = r113(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1537.join_map_into(s1546);
        b0.ascend_byte();
      }
    }
    let res1547 = s1536;
    rt.leave();
    res1547
}

fn r114(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1551 = b0.path().len();
    rt.enter();
    let mut s1548 = zp::Space::new();
    {
      let mut wz1549 = s1548.write_zipper();
      for h1550 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1550);
        let p1552 = zp::cat_path(&b0.path()[n0..d1551], b"\x00");
        let p1555 = zp::cat_path(b"\x0c\x06\x00", &p1552);
        let mut s1553 = zp::Space::new();
        {
          let mut wz1554 = s1553.write_zipper();
          wz1554.descend_to(&p1555);
          wz1554.set_val(());
          wz1554.ascend((&p1555).len());
          wz1554.join_map_into(b1.clone());
        }
        let s1556 = r130(rt, d1551 + 1, a1, a2, a3, a4, a5, &p1552, &mut *b0, &s1553);
        wz1549.join_map_into(s1556);
        b0.ascend_byte();
      }
      for h1557 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1557);
        let s1558 = r114(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1549.join_map_into(s1558);
        b0.ascend_byte();
      }
    }
    let res1559 = s1548;
    rt.leave();
    res1559
}

fn r115(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1563 = b0.path().len();
    rt.enter();
    let mut s1560 = zp::Space::new();
    {
      let mut wz1561 = s1560.write_zipper();
      for h1562 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1562);
        let p1564 = zp::cat_path(&b0.path()[n0..d1563], b"\x00");
        let p1567 = zp::cat_path(b"\x0c\x06\x00", &p1564);
        let mut s1565 = zp::Space::new();
        {
          let mut wz1566 = s1565.write_zipper();
          wz1566.descend_to(&p1567);
          wz1566.set_val(());
          wz1566.ascend((&p1567).len());
          wz1566.join_map_into(b1.clone());
        }
        let s1568 = r131(rt, d1563 + 1, a1, a2, a3, a4, a5, &p1564, &mut *b0, &s1565);
        wz1561.join_map_into(s1568);
        b0.ascend_byte();
      }
      for h1569 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1569);
        let s1570 = r115(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1561.join_map_into(s1570);
        b0.ascend_byte();
      }
    }
    let res1571 = s1560;
    rt.leave();
    res1571
}

fn r116(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1575 = b0.path().len();
    rt.enter();
    let mut s1572 = zp::Space::new();
    {
      let mut wz1573 = s1572.write_zipper();
      for h1574 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1574);
        let p1576 = zp::cat_path(&b0.path()[n0..d1575], b"\x00");
        let p1579 = zp::cat_path(b"\x0c\x06\x00", &p1576);
        let mut s1577 = zp::Space::new();
        {
          let mut wz1578 = s1577.write_zipper();
          wz1578.descend_to(&p1579);
          wz1578.set_val(());
          wz1578.ascend((&p1579).len());
          wz1578.join_map_into(b1.clone());
        }
        let s1580 = r132(rt, d1575 + 1, a1, a2, a3, a4, a5, &p1576, &mut *b0, &s1577);
        wz1573.join_map_into(s1580);
        b0.ascend_byte();
      }
      for h1581 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1581);
        let s1582 = r116(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1573.join_map_into(s1582);
        b0.ascend_byte();
      }
    }
    let res1583 = s1572;
    rt.leave();
    res1583
}

fn r117(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1587 = b0.path().len();
    rt.enter();
    let mut s1584 = zp::Space::new();
    {
      let mut wz1585 = s1584.write_zipper();
      for h1586 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1586);
        let p1588 = zp::cat_path(&b0.path()[n0..d1587], b"\x00");
        let p1591 = zp::cat_path(b"\x0c\x06\x00", &p1588);
        let mut s1589 = zp::Space::new();
        {
          let mut wz1590 = s1589.write_zipper();
          wz1590.descend_to(&p1591);
          wz1590.set_val(());
          wz1590.ascend((&p1591).len());
          wz1590.join_map_into(b1.clone());
        }
        let s1592 = r133(rt, d1587 + 1, a1, a2, a3, a4, a5, &p1588, &mut *b0, &s1589);
        wz1585.join_map_into(s1592);
        b0.ascend_byte();
      }
      for h1593 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1593);
        let s1594 = r117(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1585.join_map_into(s1594);
        b0.ascend_byte();
      }
    }
    let res1595 = s1584;
    rt.leave();
    res1595
}

fn r118(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1599 = b0.path().len();
    rt.enter();
    let mut s1596 = zp::Space::new();
    {
      let mut wz1597 = s1596.write_zipper();
      for h1598 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1598);
        let p1600 = zp::cat_path(&b0.path()[n0..d1599], b"\x00");
        let p1603 = zp::cat_path(b"\x0c\x06\x00", &p1600);
        let mut s1601 = zp::Space::new();
        {
          let mut wz1602 = s1601.write_zipper();
          wz1602.descend_to(&p1603);
          wz1602.set_val(());
          wz1602.ascend((&p1603).len());
          wz1602.join_map_into(b1.clone());
        }
        let s1604 = r134(rt, d1599 + 1, a1, a2, a3, a4, a5, &p1600, &mut *b0, &s1601);
        wz1597.join_map_into(s1604);
        b0.ascend_byte();
      }
      for h1605 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1605);
        let s1606 = r118(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1597.join_map_into(s1606);
        b0.ascend_byte();
      }
    }
    let res1607 = s1596;
    rt.leave();
    res1607
}

fn r119(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1611 = b0.path().len();
    rt.enter();
    let mut s1608 = zp::Space::new();
    {
      let mut wz1609 = s1608.write_zipper();
      for h1610 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1610);
        let p1612 = zp::cat_path(&b0.path()[n0..d1611], b"\x00");
        let p1615 = zp::cat_path(b"\x0c\x06\x00", &p1612);
        let mut s1613 = zp::Space::new();
        {
          let mut wz1614 = s1613.write_zipper();
          wz1614.descend_to(&p1615);
          wz1614.set_val(());
          wz1614.ascend((&p1615).len());
          wz1614.join_map_into(b1.clone());
        }
        let s1616 = r135(rt, d1611 + 1, a1, a2, a3, a4, a5, &p1612, &mut *b0, &s1613);
        wz1609.join_map_into(s1616);
        b0.ascend_byte();
      }
      for h1617 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1617);
        let s1618 = r119(rt, n0, a1, a2, a3, a4, a5, &mut *b0, b1);
        wz1609.join_map_into(s1618);
        b0.ascend_byte();
      }
    }
    let res1619 = s1608;
    rt.leave();
    res1619
}

fn r120(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1623 = b0.path().len();
    rt.enter();
    let mut s1620 = zp::Space::new();
    {
      let mut wz1621 = s1620.write_zipper();
      for h1622 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1622);
        let p1624 = zp::cat_path(&b0.path()[n0..d1623], b"\x00");
        let p1627 = zp::cat_path(b"\x0c\x08\x00", &p1624);
        let mut s1625 = zp::Space::new();
        {
          let mut wz1626 = s1625.write_zipper();
          wz1626.descend_to(&p1627);
          wz1626.set_val(());
          wz1626.ascend((&p1627).len());
          wz1626.join_map_into(b1.clone());
        }
        let s1628 = r136(rt, d1623 + 1, a1, a2, a3, a4, a5, a6, &p1624, &mut *b0, &s1625);
        wz1621.join_map_into(s1628);
        b0.ascend_byte();
      }
      for h1629 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1629);
        let s1630 = r120(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1621.join_map_into(s1630);
        b0.ascend_byte();
      }
    }
    let res1631 = s1620;
    rt.leave();
    res1631
}

fn r121(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1635 = b0.path().len();
    rt.enter();
    let mut s1632 = zp::Space::new();
    {
      let mut wz1633 = s1632.write_zipper();
      for h1634 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1634);
        let p1636 = zp::cat_path(&b0.path()[n0..d1635], b"\x00");
        let p1639 = zp::cat_path(b"\x0c\x08\x00", &p1636);
        let mut s1637 = zp::Space::new();
        {
          let mut wz1638 = s1637.write_zipper();
          wz1638.descend_to(&p1639);
          wz1638.set_val(());
          wz1638.ascend((&p1639).len());
          wz1638.join_map_into(b1.clone());
        }
        let s1640 = r137(rt, d1635 + 1, a1, a2, a3, a4, a5, a6, &p1636, &mut *b0, &s1637);
        wz1633.join_map_into(s1640);
        b0.ascend_byte();
      }
      for h1641 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1641);
        let s1642 = r121(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1633.join_map_into(s1642);
        b0.ascend_byte();
      }
    }
    let res1643 = s1632;
    rt.leave();
    res1643
}

fn r122(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1647 = b0.path().len();
    rt.enter();
    let mut s1644 = zp::Space::new();
    {
      let mut wz1645 = s1644.write_zipper();
      for h1646 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1646);
        let p1648 = zp::cat_path(&b0.path()[n0..d1647], b"\x00");
        let p1651 = zp::cat_path(b"\x0c\x08\x00", &p1648);
        let mut s1649 = zp::Space::new();
        {
          let mut wz1650 = s1649.write_zipper();
          wz1650.descend_to(&p1651);
          wz1650.set_val(());
          wz1650.ascend((&p1651).len());
          wz1650.join_map_into(b1.clone());
        }
        let s1652 = r138(rt, d1647 + 1, a1, a2, a3, a4, a5, a6, &p1648, &mut *b0, &s1649);
        wz1645.join_map_into(s1652);
        b0.ascend_byte();
      }
      for h1653 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1653);
        let s1654 = r122(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1645.join_map_into(s1654);
        b0.ascend_byte();
      }
    }
    let res1655 = s1644;
    rt.leave();
    res1655
}

fn r123(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1659 = b0.path().len();
    rt.enter();
    let mut s1656 = zp::Space::new();
    {
      let mut wz1657 = s1656.write_zipper();
      for h1658 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1658);
        let p1660 = zp::cat_path(&b0.path()[n0..d1659], b"\x00");
        let p1663 = zp::cat_path(b"\x0c\x08\x00", &p1660);
        let mut s1661 = zp::Space::new();
        {
          let mut wz1662 = s1661.write_zipper();
          wz1662.descend_to(&p1663);
          wz1662.set_val(());
          wz1662.ascend((&p1663).len());
          wz1662.join_map_into(b1.clone());
        }
        let s1664 = r139(rt, d1659 + 1, a1, a2, a3, a4, a5, a6, &p1660, &mut *b0, &s1661);
        wz1657.join_map_into(s1664);
        b0.ascend_byte();
      }
      for h1665 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1665);
        let s1666 = r123(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1657.join_map_into(s1666);
        b0.ascend_byte();
      }
    }
    let res1667 = s1656;
    rt.leave();
    res1667
}

fn r124(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1671 = b0.path().len();
    rt.enter();
    let mut s1668 = zp::Space::new();
    {
      let mut wz1669 = s1668.write_zipper();
      for h1670 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1670);
        let p1672 = zp::cat_path(&b0.path()[n0..d1671], b"\x00");
        let p1675 = zp::cat_path(b"\x0c\x08\x00", &p1672);
        let mut s1673 = zp::Space::new();
        {
          let mut wz1674 = s1673.write_zipper();
          wz1674.descend_to(&p1675);
          wz1674.set_val(());
          wz1674.ascend((&p1675).len());
          wz1674.join_map_into(b1.clone());
        }
        let s1676 = r140(rt, d1671 + 1, a1, a2, a3, a4, a5, a6, &p1672, &mut *b0, &s1673);
        wz1669.join_map_into(s1676);
        b0.ascend_byte();
      }
      for h1677 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1677);
        let s1678 = r124(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1669.join_map_into(s1678);
        b0.ascend_byte();
      }
    }
    let res1679 = s1668;
    rt.leave();
    res1679
}

fn r125(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1683 = b0.path().len();
    rt.enter();
    let mut s1680 = zp::Space::new();
    {
      let mut wz1681 = s1680.write_zipper();
      for h1682 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1682);
        let p1684 = zp::cat_path(&b0.path()[n0..d1683], b"\x00");
        let p1687 = zp::cat_path(b"\x0c\x08\x00", &p1684);
        let mut s1685 = zp::Space::new();
        {
          let mut wz1686 = s1685.write_zipper();
          wz1686.descend_to(&p1687);
          wz1686.set_val(());
          wz1686.ascend((&p1687).len());
          wz1686.join_map_into(b1.clone());
        }
        let s1688 = r141(rt, d1683 + 1, a1, a2, a3, a4, a5, a6, &p1684, &mut *b0, &s1685);
        wz1681.join_map_into(s1688);
        b0.ascend_byte();
      }
      for h1689 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1689);
        let s1690 = r125(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1681.join_map_into(s1690);
        b0.ascend_byte();
      }
    }
    let res1691 = s1680;
    rt.leave();
    res1691
}

fn r126(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1695 = b0.path().len();
    rt.enter();
    let mut s1692 = zp::Space::new();
    {
      let mut wz1693 = s1692.write_zipper();
      for h1694 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1694);
        let p1696 = zp::cat_path(&b0.path()[n0..d1695], b"\x00");
        let p1699 = zp::cat_path(b"\x0c\x08\x00", &p1696);
        let mut s1697 = zp::Space::new();
        {
          let mut wz1698 = s1697.write_zipper();
          wz1698.descend_to(&p1699);
          wz1698.set_val(());
          wz1698.ascend((&p1699).len());
          wz1698.join_map_into(b1.clone());
        }
        let s1700 = r142(rt, d1695 + 1, a1, a2, a3, a4, a5, a6, &p1696, &mut *b0, &s1697);
        wz1693.join_map_into(s1700);
        b0.ascend_byte();
      }
      for h1701 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1701);
        let s1702 = r126(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1693.join_map_into(s1702);
        b0.ascend_byte();
      }
    }
    let res1703 = s1692;
    rt.leave();
    res1703
}

fn r127(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1707 = b0.path().len();
    rt.enter();
    let mut s1704 = zp::Space::new();
    {
      let mut wz1705 = s1704.write_zipper();
      for h1706 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1706);
        let p1708 = zp::cat_path(&b0.path()[n0..d1707], b"\x00");
        let p1711 = zp::cat_path(b"\x0c\x07\x00", &p1708);
        let mut s1709 = zp::Space::new();
        {
          let mut wz1710 = s1709.write_zipper();
          wz1710.descend_to(&p1711);
          wz1710.set_val(());
          wz1710.ascend((&p1711).len());
          wz1710.join_map_into(b1.clone());
        }
        let s1712 = r143(rt, d1707 + 1, a1, a2, a3, a4, a5, a6, &p1708, &mut *b0, &s1709);
        wz1705.join_map_into(s1712);
        b0.ascend_byte();
      }
      for h1713 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1713);
        let s1714 = r127(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1705.join_map_into(s1714);
        b0.ascend_byte();
      }
    }
    let res1715 = s1704;
    rt.leave();
    res1715
}

fn r128(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1719 = b0.path().len();
    rt.enter();
    let mut s1716 = zp::Space::new();
    {
      let mut wz1717 = s1716.write_zipper();
      for h1718 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1718);
        let p1720 = zp::cat_path(&b0.path()[n0..d1719], b"\x00");
        let p1723 = zp::cat_path(b"\x0c\x07\x00", &p1720);
        let mut s1721 = zp::Space::new();
        {
          let mut wz1722 = s1721.write_zipper();
          wz1722.descend_to(&p1723);
          wz1722.set_val(());
          wz1722.ascend((&p1723).len());
          wz1722.join_map_into(b1.clone());
        }
        let s1724 = r144(rt, d1719 + 1, a1, a2, a3, a4, a5, a6, &p1720, &mut *b0, &s1721);
        wz1717.join_map_into(s1724);
        b0.ascend_byte();
      }
      for h1725 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1725);
        let s1726 = r128(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1717.join_map_into(s1726);
        b0.ascend_byte();
      }
    }
    let res1727 = s1716;
    rt.leave();
    res1727
}

fn r129(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1731 = b0.path().len();
    rt.enter();
    let mut s1728 = zp::Space::new();
    {
      let mut wz1729 = s1728.write_zipper();
      for h1730 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1730);
        let p1732 = zp::cat_path(&b0.path()[n0..d1731], b"\x00");
        let p1735 = zp::cat_path(b"\x0c\x07\x00", &p1732);
        let mut s1733 = zp::Space::new();
        {
          let mut wz1734 = s1733.write_zipper();
          wz1734.descend_to(&p1735);
          wz1734.set_val(());
          wz1734.ascend((&p1735).len());
          wz1734.join_map_into(b1.clone());
        }
        let s1736 = r145(rt, d1731 + 1, a1, a2, a3, a4, a5, a6, &p1732, &mut *b0, &s1733);
        wz1729.join_map_into(s1736);
        b0.ascend_byte();
      }
      for h1737 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1737);
        let s1738 = r129(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1729.join_map_into(s1738);
        b0.ascend_byte();
      }
    }
    let res1739 = s1728;
    rt.leave();
    res1739
}

fn r130(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1743 = b0.path().len();
    rt.enter();
    let mut s1740 = zp::Space::new();
    {
      let mut wz1741 = s1740.write_zipper();
      for h1742 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1742);
        let p1744 = zp::cat_path(&b0.path()[n0..d1743], b"\x00");
        let p1747 = zp::cat_path(b"\x0c\x07\x00", &p1744);
        let mut s1745 = zp::Space::new();
        {
          let mut wz1746 = s1745.write_zipper();
          wz1746.descend_to(&p1747);
          wz1746.set_val(());
          wz1746.ascend((&p1747).len());
          wz1746.join_map_into(b1.clone());
        }
        let s1748 = r146(rt, d1743 + 1, a1, a2, a3, a4, a5, a6, &p1744, &mut *b0, &s1745);
        wz1741.join_map_into(s1748);
        b0.ascend_byte();
      }
      for h1749 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1749);
        let s1750 = r130(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1741.join_map_into(s1750);
        b0.ascend_byte();
      }
    }
    let res1751 = s1740;
    rt.leave();
    res1751
}

fn r131(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1755 = b0.path().len();
    rt.enter();
    let mut s1752 = zp::Space::new();
    {
      let mut wz1753 = s1752.write_zipper();
      for h1754 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1754);
        let p1756 = zp::cat_path(&b0.path()[n0..d1755], b"\x00");
        let p1759 = zp::cat_path(b"\x0c\x07\x00", &p1756);
        let mut s1757 = zp::Space::new();
        {
          let mut wz1758 = s1757.write_zipper();
          wz1758.descend_to(&p1759);
          wz1758.set_val(());
          wz1758.ascend((&p1759).len());
          wz1758.join_map_into(b1.clone());
        }
        let s1760 = r147(rt, d1755 + 1, a1, a2, a3, a4, a5, a6, &p1756, &mut *b0, &s1757);
        wz1753.join_map_into(s1760);
        b0.ascend_byte();
      }
      for h1761 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1761);
        let s1762 = r131(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1753.join_map_into(s1762);
        b0.ascend_byte();
      }
    }
    let res1763 = s1752;
    rt.leave();
    res1763
}

fn r132(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1767 = b0.path().len();
    rt.enter();
    let mut s1764 = zp::Space::new();
    {
      let mut wz1765 = s1764.write_zipper();
      for h1766 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1766);
        let p1768 = zp::cat_path(&b0.path()[n0..d1767], b"\x00");
        let p1771 = zp::cat_path(b"\x0c\x07\x00", &p1768);
        let mut s1769 = zp::Space::new();
        {
          let mut wz1770 = s1769.write_zipper();
          wz1770.descend_to(&p1771);
          wz1770.set_val(());
          wz1770.ascend((&p1771).len());
          wz1770.join_map_into(b1.clone());
        }
        let s1772 = r148(rt, d1767 + 1, a1, a2, a3, a4, a5, a6, &p1768, &mut *b0, &s1769);
        wz1765.join_map_into(s1772);
        b0.ascend_byte();
      }
      for h1773 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1773);
        let s1774 = r132(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1765.join_map_into(s1774);
        b0.ascend_byte();
      }
    }
    let res1775 = s1764;
    rt.leave();
    res1775
}

fn r133(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1779 = b0.path().len();
    rt.enter();
    let mut s1776 = zp::Space::new();
    {
      let mut wz1777 = s1776.write_zipper();
      for h1778 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1778);
        let p1780 = zp::cat_path(&b0.path()[n0..d1779], b"\x00");
        let p1783 = zp::cat_path(b"\x0c\x07\x00", &p1780);
        let mut s1781 = zp::Space::new();
        {
          let mut wz1782 = s1781.write_zipper();
          wz1782.descend_to(&p1783);
          wz1782.set_val(());
          wz1782.ascend((&p1783).len());
          wz1782.join_map_into(b1.clone());
        }
        let s1784 = r149(rt, d1779 + 1, a1, a2, a3, a4, a5, a6, &p1780, &mut *b0, &s1781);
        wz1777.join_map_into(s1784);
        b0.ascend_byte();
      }
      for h1785 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1785);
        let s1786 = r133(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1777.join_map_into(s1786);
        b0.ascend_byte();
      }
    }
    let res1787 = s1776;
    rt.leave();
    res1787
}

fn r134(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1791 = b0.path().len();
    rt.enter();
    let mut s1788 = zp::Space::new();
    {
      let mut wz1789 = s1788.write_zipper();
      for h1790 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1790);
        let p1792 = zp::cat_path(&b0.path()[n0..d1791], b"\x00");
        let p1795 = zp::cat_path(b"\x0c\x07\x00", &p1792);
        let mut s1793 = zp::Space::new();
        {
          let mut wz1794 = s1793.write_zipper();
          wz1794.descend_to(&p1795);
          wz1794.set_val(());
          wz1794.ascend((&p1795).len());
          wz1794.join_map_into(b1.clone());
        }
        let s1796 = r150(rt, d1791 + 1, a1, a2, a3, a4, a5, a6, &p1792, &mut *b0, &s1793);
        wz1789.join_map_into(s1796);
        b0.ascend_byte();
      }
      for h1797 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1797);
        let s1798 = r134(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1789.join_map_into(s1798);
        b0.ascend_byte();
      }
    }
    let res1799 = s1788;
    rt.leave();
    res1799
}

fn r135(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1803 = b0.path().len();
    rt.enter();
    let mut s1800 = zp::Space::new();
    {
      let mut wz1801 = s1800.write_zipper();
      for h1802 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1802);
        let p1804 = zp::cat_path(&b0.path()[n0..d1803], b"\x00");
        let p1807 = zp::cat_path(b"\x0c\x07\x00", &p1804);
        let mut s1805 = zp::Space::new();
        {
          let mut wz1806 = s1805.write_zipper();
          wz1806.descend_to(&p1807);
          wz1806.set_val(());
          wz1806.ascend((&p1807).len());
          wz1806.join_map_into(b1.clone());
        }
        let s1808 = r151(rt, d1803 + 1, a1, a2, a3, a4, a5, a6, &p1804, &mut *b0, &s1805);
        wz1801.join_map_into(s1808);
        b0.ascend_byte();
      }
      for h1809 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1809);
        let s1810 = r135(rt, n0, a1, a2, a3, a4, a5, a6, &mut *b0, b1);
        wz1801.join_map_into(s1810);
        b0.ascend_byte();
      }
    }
    let res1811 = s1800;
    rt.leave();
    res1811
}

fn r136(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1815 = b0.path().len();
    rt.enter();
    let mut s1812 = zp::Space::new();
    {
      let mut wz1813 = s1812.write_zipper();
      for h1814 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1814);
        let p1816 = zp::cat_path(&b0.path()[n0..d1815], b"\x00");
        let p1819 = zp::cat_path(b"\x0c\x09\x00", &p1816);
        let mut s1817 = zp::Space::new();
        {
          let mut wz1818 = s1817.write_zipper();
          wz1818.descend_to(&p1819);
          wz1818.set_val(());
          wz1818.ascend((&p1819).len());
          wz1818.join_map_into(b1.clone());
        }
        let s1820 = r152(rt, d1815 + 1, a1, a2, a3, a4, a5, a6, a7, &p1816, &mut *b0, &s1817);
        wz1813.join_map_into(s1820);
        b0.ascend_byte();
      }
      for h1821 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1821);
        let s1822 = r136(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1813.join_map_into(s1822);
        b0.ascend_byte();
      }
    }
    let res1823 = s1812;
    rt.leave();
    res1823
}

fn r137(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1827 = b0.path().len();
    rt.enter();
    let mut s1824 = zp::Space::new();
    {
      let mut wz1825 = s1824.write_zipper();
      for h1826 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1826);
        let p1828 = zp::cat_path(&b0.path()[n0..d1827], b"\x00");
        let p1831 = zp::cat_path(b"\x0c\x09\x00", &p1828);
        let mut s1829 = zp::Space::new();
        {
          let mut wz1830 = s1829.write_zipper();
          wz1830.descend_to(&p1831);
          wz1830.set_val(());
          wz1830.ascend((&p1831).len());
          wz1830.join_map_into(b1.clone());
        }
        let s1832 = r153(rt, d1827 + 1, a1, a2, a3, a4, a5, a6, a7, &p1828, &mut *b0, &s1829);
        wz1825.join_map_into(s1832);
        b0.ascend_byte();
      }
      for h1833 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1833);
        let s1834 = r137(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1825.join_map_into(s1834);
        b0.ascend_byte();
      }
    }
    let res1835 = s1824;
    rt.leave();
    res1835
}

fn r138(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1839 = b0.path().len();
    rt.enter();
    let mut s1836 = zp::Space::new();
    {
      let mut wz1837 = s1836.write_zipper();
      for h1838 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1838);
        let p1840 = zp::cat_path(&b0.path()[n0..d1839], b"\x00");
        let p1843 = zp::cat_path(b"\x0c\x09\x00", &p1840);
        let mut s1841 = zp::Space::new();
        {
          let mut wz1842 = s1841.write_zipper();
          wz1842.descend_to(&p1843);
          wz1842.set_val(());
          wz1842.ascend((&p1843).len());
          wz1842.join_map_into(b1.clone());
        }
        let s1844 = r154(rt, d1839 + 1, a1, a2, a3, a4, a5, a6, a7, &p1840, &mut *b0, &s1841);
        wz1837.join_map_into(s1844);
        b0.ascend_byte();
      }
      for h1845 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1845);
        let s1846 = r138(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1837.join_map_into(s1846);
        b0.ascend_byte();
      }
    }
    let res1847 = s1836;
    rt.leave();
    res1847
}

fn r139(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1851 = b0.path().len();
    rt.enter();
    let mut s1848 = zp::Space::new();
    {
      let mut wz1849 = s1848.write_zipper();
      for h1850 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1850);
        let p1852 = zp::cat_path(&b0.path()[n0..d1851], b"\x00");
        let p1855 = zp::cat_path(b"\x0c\x09\x00", &p1852);
        let mut s1853 = zp::Space::new();
        {
          let mut wz1854 = s1853.write_zipper();
          wz1854.descend_to(&p1855);
          wz1854.set_val(());
          wz1854.ascend((&p1855).len());
          wz1854.join_map_into(b1.clone());
        }
        let s1856 = r155(rt, d1851 + 1, a1, a2, a3, a4, a5, a6, a7, &p1852, &mut *b0, &s1853);
        wz1849.join_map_into(s1856);
        b0.ascend_byte();
      }
      for h1857 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1857);
        let s1858 = r139(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1849.join_map_into(s1858);
        b0.ascend_byte();
      }
    }
    let res1859 = s1848;
    rt.leave();
    res1859
}

fn r140(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1863 = b0.path().len();
    rt.enter();
    let mut s1860 = zp::Space::new();
    {
      let mut wz1861 = s1860.write_zipper();
      for h1862 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1862);
        let p1864 = zp::cat_path(&b0.path()[n0..d1863], b"\x00");
        let p1867 = zp::cat_path(b"\x0c\x09\x00", &p1864);
        let mut s1865 = zp::Space::new();
        {
          let mut wz1866 = s1865.write_zipper();
          wz1866.descend_to(&p1867);
          wz1866.set_val(());
          wz1866.ascend((&p1867).len());
          wz1866.join_map_into(b1.clone());
        }
        let s1868 = r156(rt, d1863 + 1, a1, a2, a3, a4, a5, a6, a7, &p1864, &mut *b0, &s1865);
        wz1861.join_map_into(s1868);
        b0.ascend_byte();
      }
      for h1869 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1869);
        let s1870 = r140(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1861.join_map_into(s1870);
        b0.ascend_byte();
      }
    }
    let res1871 = s1860;
    rt.leave();
    res1871
}

fn r141(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1875 = b0.path().len();
    rt.enter();
    let mut s1872 = zp::Space::new();
    {
      let mut wz1873 = s1872.write_zipper();
      for h1874 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1874);
        let p1876 = zp::cat_path(&b0.path()[n0..d1875], b"\x00");
        let p1879 = zp::cat_path(b"\x0c\x09\x00", &p1876);
        let mut s1877 = zp::Space::new();
        {
          let mut wz1878 = s1877.write_zipper();
          wz1878.descend_to(&p1879);
          wz1878.set_val(());
          wz1878.ascend((&p1879).len());
          wz1878.join_map_into(b1.clone());
        }
        let s1880 = r157(rt, d1875 + 1, a1, a2, a3, a4, a5, a6, a7, &p1876, &mut *b0, &s1877);
        wz1873.join_map_into(s1880);
        b0.ascend_byte();
      }
      for h1881 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1881);
        let s1882 = r141(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1873.join_map_into(s1882);
        b0.ascend_byte();
      }
    }
    let res1883 = s1872;
    rt.leave();
    res1883
}

fn r142(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1887 = b0.path().len();
    rt.enter();
    let mut s1884 = zp::Space::new();
    {
      let mut wz1885 = s1884.write_zipper();
      for h1886 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1886);
        let p1888 = zp::cat_path(&b0.path()[n0..d1887], b"\x00");
        let p1891 = zp::cat_path(b"\x0c\x09\x00", &p1888);
        let mut s1889 = zp::Space::new();
        {
          let mut wz1890 = s1889.write_zipper();
          wz1890.descend_to(&p1891);
          wz1890.set_val(());
          wz1890.ascend((&p1891).len());
          wz1890.join_map_into(b1.clone());
        }
        let s1892 = r158(rt, d1887 + 1, a1, a2, a3, a4, a5, a6, a7, &p1888, &mut *b0, &s1889);
        wz1885.join_map_into(s1892);
        b0.ascend_byte();
      }
      for h1893 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1893);
        let s1894 = r142(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1885.join_map_into(s1894);
        b0.ascend_byte();
      }
    }
    let res1895 = s1884;
    rt.leave();
    res1895
}

fn r143(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1899 = b0.path().len();
    rt.enter();
    let mut s1896 = zp::Space::new();
    {
      let mut wz1897 = s1896.write_zipper();
      for h1898 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1898);
        let p1900 = zp::cat_path(&b0.path()[n0..d1899], b"\x00");
        let p1903 = zp::cat_path(b"\x0c\x09\x00", &p1900);
        let mut s1901 = zp::Space::new();
        {
          let mut wz1902 = s1901.write_zipper();
          wz1902.descend_to(&p1903);
          wz1902.set_val(());
          wz1902.ascend((&p1903).len());
          wz1902.join_map_into(b1.clone());
        }
        let s1904 = r159(rt, d1899 + 1, a1, a2, a3, a4, a5, a6, a7, &p1900, &mut *b0, &s1901);
        wz1897.join_map_into(s1904);
        b0.ascend_byte();
      }
      for h1905 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1905);
        let s1906 = r143(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1897.join_map_into(s1906);
        b0.ascend_byte();
      }
    }
    let res1907 = s1896;
    rt.leave();
    res1907
}

fn r144(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1911 = b0.path().len();
    rt.enter();
    let mut s1908 = zp::Space::new();
    {
      let mut wz1909 = s1908.write_zipper();
      for h1910 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1910);
        let p1912 = zp::cat_path(&b0.path()[n0..d1911], b"\x00");
        let p1915 = zp::cat_path(b"\x0c\x08\x00", &p1912);
        let mut s1913 = zp::Space::new();
        {
          let mut wz1914 = s1913.write_zipper();
          wz1914.descend_to(&p1915);
          wz1914.set_val(());
          wz1914.ascend((&p1915).len());
          wz1914.join_map_into(b1.clone());
        }
        let s1916 = r160(rt, d1911 + 1, a1, a2, a3, a4, a5, a6, a7, &p1912, &mut *b0, &s1913);
        wz1909.join_map_into(s1916);
        b0.ascend_byte();
      }
      for h1917 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1917);
        let s1918 = r144(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1909.join_map_into(s1918);
        b0.ascend_byte();
      }
    }
    let res1919 = s1908;
    rt.leave();
    res1919
}

fn r145(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1923 = b0.path().len();
    rt.enter();
    let mut s1920 = zp::Space::new();
    {
      let mut wz1921 = s1920.write_zipper();
      for h1922 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1922);
        let p1924 = zp::cat_path(&b0.path()[n0..d1923], b"\x00");
        let p1927 = zp::cat_path(b"\x0c\x08\x00", &p1924);
        let mut s1925 = zp::Space::new();
        {
          let mut wz1926 = s1925.write_zipper();
          wz1926.descend_to(&p1927);
          wz1926.set_val(());
          wz1926.ascend((&p1927).len());
          wz1926.join_map_into(b1.clone());
        }
        let s1928 = r161(rt, d1923 + 1, a1, a2, a3, a4, a5, a6, a7, &p1924, &mut *b0, &s1925);
        wz1921.join_map_into(s1928);
        b0.ascend_byte();
      }
      for h1929 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1929);
        let s1930 = r145(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1921.join_map_into(s1930);
        b0.ascend_byte();
      }
    }
    let res1931 = s1920;
    rt.leave();
    res1931
}

fn r146(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1935 = b0.path().len();
    rt.enter();
    let mut s1932 = zp::Space::new();
    {
      let mut wz1933 = s1932.write_zipper();
      for h1934 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1934);
        let p1936 = zp::cat_path(&b0.path()[n0..d1935], b"\x00");
        let p1939 = zp::cat_path(b"\x0c\x08\x00", &p1936);
        let mut s1937 = zp::Space::new();
        {
          let mut wz1938 = s1937.write_zipper();
          wz1938.descend_to(&p1939);
          wz1938.set_val(());
          wz1938.ascend((&p1939).len());
          wz1938.join_map_into(b1.clone());
        }
        let s1940 = r162(rt, d1935 + 1, a1, a2, a3, a4, a5, a6, a7, &p1936, &mut *b0, &s1937);
        wz1933.join_map_into(s1940);
        b0.ascend_byte();
      }
      for h1941 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1941);
        let s1942 = r146(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1933.join_map_into(s1942);
        b0.ascend_byte();
      }
    }
    let res1943 = s1932;
    rt.leave();
    res1943
}

fn r147(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1947 = b0.path().len();
    rt.enter();
    let mut s1944 = zp::Space::new();
    {
      let mut wz1945 = s1944.write_zipper();
      for h1946 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1946);
        let p1948 = zp::cat_path(&b0.path()[n0..d1947], b"\x00");
        let p1951 = zp::cat_path(b"\x0c\x08\x00", &p1948);
        let mut s1949 = zp::Space::new();
        {
          let mut wz1950 = s1949.write_zipper();
          wz1950.descend_to(&p1951);
          wz1950.set_val(());
          wz1950.ascend((&p1951).len());
          wz1950.join_map_into(b1.clone());
        }
        let s1952 = r163(rt, d1947 + 1, a1, a2, a3, a4, a5, a6, a7, &p1948, &mut *b0, &s1949);
        wz1945.join_map_into(s1952);
        b0.ascend_byte();
      }
      for h1953 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1953);
        let s1954 = r147(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1945.join_map_into(s1954);
        b0.ascend_byte();
      }
    }
    let res1955 = s1944;
    rt.leave();
    res1955
}

fn r148(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1959 = b0.path().len();
    rt.enter();
    let mut s1956 = zp::Space::new();
    {
      let mut wz1957 = s1956.write_zipper();
      for h1958 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1958);
        let p1960 = zp::cat_path(&b0.path()[n0..d1959], b"\x00");
        let p1963 = zp::cat_path(b"\x0c\x08\x00", &p1960);
        let mut s1961 = zp::Space::new();
        {
          let mut wz1962 = s1961.write_zipper();
          wz1962.descend_to(&p1963);
          wz1962.set_val(());
          wz1962.ascend((&p1963).len());
          wz1962.join_map_into(b1.clone());
        }
        let s1964 = r164(rt, d1959 + 1, a1, a2, a3, a4, a5, a6, a7, &p1960, &mut *b0, &s1961);
        wz1957.join_map_into(s1964);
        b0.ascend_byte();
      }
      for h1965 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1965);
        let s1966 = r148(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1957.join_map_into(s1966);
        b0.ascend_byte();
      }
    }
    let res1967 = s1956;
    rt.leave();
    res1967
}

fn r149(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1971 = b0.path().len();
    rt.enter();
    let mut s1968 = zp::Space::new();
    {
      let mut wz1969 = s1968.write_zipper();
      for h1970 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1970);
        let p1972 = zp::cat_path(&b0.path()[n0..d1971], b"\x00");
        let p1975 = zp::cat_path(b"\x0c\x08\x00", &p1972);
        let mut s1973 = zp::Space::new();
        {
          let mut wz1974 = s1973.write_zipper();
          wz1974.descend_to(&p1975);
          wz1974.set_val(());
          wz1974.ascend((&p1975).len());
          wz1974.join_map_into(b1.clone());
        }
        let s1976 = r165(rt, d1971 + 1, a1, a2, a3, a4, a5, a6, a7, &p1972, &mut *b0, &s1973);
        wz1969.join_map_into(s1976);
        b0.ascend_byte();
      }
      for h1977 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1977);
        let s1978 = r149(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1969.join_map_into(s1978);
        b0.ascend_byte();
      }
    }
    let res1979 = s1968;
    rt.leave();
    res1979
}

fn r150(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1983 = b0.path().len();
    rt.enter();
    let mut s1980 = zp::Space::new();
    {
      let mut wz1981 = s1980.write_zipper();
      for h1982 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1982);
        let p1984 = zp::cat_path(&b0.path()[n0..d1983], b"\x00");
        let p1987 = zp::cat_path(b"\x0c\x08\x00", &p1984);
        let mut s1985 = zp::Space::new();
        {
          let mut wz1986 = s1985.write_zipper();
          wz1986.descend_to(&p1987);
          wz1986.set_val(());
          wz1986.ascend((&p1987).len());
          wz1986.join_map_into(b1.clone());
        }
        let s1988 = r166(rt, d1983 + 1, a1, a2, a3, a4, a5, a6, a7, &p1984, &mut *b0, &s1985);
        wz1981.join_map_into(s1988);
        b0.ascend_byte();
      }
      for h1989 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h1989);
        let s1990 = r150(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1981.join_map_into(s1990);
        b0.ascend_byte();
      }
    }
    let res1991 = s1980;
    rt.leave();
    res1991
}

fn r151(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d1995 = b0.path().len();
    rt.enter();
    let mut s1992 = zp::Space::new();
    {
      let mut wz1993 = s1992.write_zipper();
      for h1994 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h1994);
        let p1996 = zp::cat_path(&b0.path()[n0..d1995], b"\x00");
        let p1999 = zp::cat_path(b"\x0c\x08\x00", &p1996);
        let mut s1997 = zp::Space::new();
        {
          let mut wz1998 = s1997.write_zipper();
          wz1998.descend_to(&p1999);
          wz1998.set_val(());
          wz1998.ascend((&p1999).len());
          wz1998.join_map_into(b1.clone());
        }
        let s2000 = r167(rt, d1995 + 1, a1, a2, a3, a4, a5, a6, a7, &p1996, &mut *b0, &s1997);
        wz1993.join_map_into(s2000);
        b0.ascend_byte();
      }
      for h2001 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2001);
        let s2002 = r151(rt, n0, a1, a2, a3, a4, a5, a6, a7, &mut *b0, b1);
        wz1993.join_map_into(s2002);
        b0.ascend_byte();
      }
    }
    let res2003 = s1992;
    rt.leave();
    res2003
}

fn r152(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2007 = b0.path().len();
    rt.enter();
    let mut s2004 = zp::Space::new();
    {
      let mut wz2005 = s2004.write_zipper();
      for h2006 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2006);
        let p2008 = zp::cat_path(&b0.path()[n0..d2007], b"\x00");
        let p2011 = zp::cat_path(b"\x0c\x0a\x00", &p2008);
        let mut s2009 = zp::Space::new();
        {
          let mut wz2010 = s2009.write_zipper();
          wz2010.descend_to(&p2011);
          wz2010.set_val(());
          wz2010.ascend((&p2011).len());
          wz2010.join_map_into(b1.clone());
        }
        let s2012 = r168(rt, d2007 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2008, &mut *b0, &s2009);
        wz2005.join_map_into(s2012);
        b0.ascend_byte();
      }
      for h2013 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2013);
        let s2014 = r152(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2005.join_map_into(s2014);
        b0.ascend_byte();
      }
    }
    let res2015 = s2004;
    rt.leave();
    res2015
}

fn r153(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2019 = b0.path().len();
    rt.enter();
    let mut s2016 = zp::Space::new();
    {
      let mut wz2017 = s2016.write_zipper();
      for h2018 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2018);
        let p2020 = zp::cat_path(&b0.path()[n0..d2019], b"\x00");
        let p2023 = zp::cat_path(b"\x0c\x0a\x00", &p2020);
        let mut s2021 = zp::Space::new();
        {
          let mut wz2022 = s2021.write_zipper();
          wz2022.descend_to(&p2023);
          wz2022.set_val(());
          wz2022.ascend((&p2023).len());
          wz2022.join_map_into(b1.clone());
        }
        let s2024 = r169(rt, d2019 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2020, &mut *b0, &s2021);
        wz2017.join_map_into(s2024);
        b0.ascend_byte();
      }
      for h2025 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2025);
        let s2026 = r153(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2017.join_map_into(s2026);
        b0.ascend_byte();
      }
    }
    let res2027 = s2016;
    rt.leave();
    res2027
}

fn r154(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2031 = b0.path().len();
    rt.enter();
    let mut s2028 = zp::Space::new();
    {
      let mut wz2029 = s2028.write_zipper();
      for h2030 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2030);
        let p2032 = zp::cat_path(&b0.path()[n0..d2031], b"\x00");
        let p2035 = zp::cat_path(b"\x0c\x0a\x00", &p2032);
        let mut s2033 = zp::Space::new();
        {
          let mut wz2034 = s2033.write_zipper();
          wz2034.descend_to(&p2035);
          wz2034.set_val(());
          wz2034.ascend((&p2035).len());
          wz2034.join_map_into(b1.clone());
        }
        let s2036 = r170(rt, d2031 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2032, &mut *b0, &s2033);
        wz2029.join_map_into(s2036);
        b0.ascend_byte();
      }
      for h2037 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2037);
        let s2038 = r154(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2029.join_map_into(s2038);
        b0.ascend_byte();
      }
    }
    let res2039 = s2028;
    rt.leave();
    res2039
}

fn r155(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2043 = b0.path().len();
    rt.enter();
    let mut s2040 = zp::Space::new();
    {
      let mut wz2041 = s2040.write_zipper();
      for h2042 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2042);
        let p2044 = zp::cat_path(&b0.path()[n0..d2043], b"\x00");
        let p2047 = zp::cat_path(b"\x0c\x0a\x00", &p2044);
        let mut s2045 = zp::Space::new();
        {
          let mut wz2046 = s2045.write_zipper();
          wz2046.descend_to(&p2047);
          wz2046.set_val(());
          wz2046.ascend((&p2047).len());
          wz2046.join_map_into(b1.clone());
        }
        let s2048 = r171(rt, d2043 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2044, &mut *b0, &s2045);
        wz2041.join_map_into(s2048);
        b0.ascend_byte();
      }
      for h2049 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2049);
        let s2050 = r155(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2041.join_map_into(s2050);
        b0.ascend_byte();
      }
    }
    let res2051 = s2040;
    rt.leave();
    res2051
}

fn r156(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2055 = b0.path().len();
    rt.enter();
    let mut s2052 = zp::Space::new();
    {
      let mut wz2053 = s2052.write_zipper();
      for h2054 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2054);
        let p2056 = zp::cat_path(&b0.path()[n0..d2055], b"\x00");
        let p2059 = zp::cat_path(b"\x0c\x0a\x00", &p2056);
        let mut s2057 = zp::Space::new();
        {
          let mut wz2058 = s2057.write_zipper();
          wz2058.descend_to(&p2059);
          wz2058.set_val(());
          wz2058.ascend((&p2059).len());
          wz2058.join_map_into(b1.clone());
        }
        let s2060 = r172(rt, d2055 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2056, &mut *b0, &s2057);
        wz2053.join_map_into(s2060);
        b0.ascend_byte();
      }
      for h2061 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2061);
        let s2062 = r156(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2053.join_map_into(s2062);
        b0.ascend_byte();
      }
    }
    let res2063 = s2052;
    rt.leave();
    res2063
}

fn r157(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2067 = b0.path().len();
    rt.enter();
    let mut s2064 = zp::Space::new();
    {
      let mut wz2065 = s2064.write_zipper();
      for h2066 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2066);
        let p2068 = zp::cat_path(&b0.path()[n0..d2067], b"\x00");
        let p2071 = zp::cat_path(b"\x0c\x0a\x00", &p2068);
        let mut s2069 = zp::Space::new();
        {
          let mut wz2070 = s2069.write_zipper();
          wz2070.descend_to(&p2071);
          wz2070.set_val(());
          wz2070.ascend((&p2071).len());
          wz2070.join_map_into(b1.clone());
        }
        let s2072 = r173(rt, d2067 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2068, &mut *b0, &s2069);
        wz2065.join_map_into(s2072);
        b0.ascend_byte();
      }
      for h2073 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2073);
        let s2074 = r157(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2065.join_map_into(s2074);
        b0.ascend_byte();
      }
    }
    let res2075 = s2064;
    rt.leave();
    res2075
}

fn r158(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2079 = b0.path().len();
    rt.enter();
    let mut s2076 = zp::Space::new();
    {
      let mut wz2077 = s2076.write_zipper();
      for h2078 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2078);
        let p2080 = zp::cat_path(&b0.path()[n0..d2079], b"\x00");
        let p2083 = zp::cat_path(b"\x0c\x0a\x00", &p2080);
        let mut s2081 = zp::Space::new();
        {
          let mut wz2082 = s2081.write_zipper();
          wz2082.descend_to(&p2083);
          wz2082.set_val(());
          wz2082.ascend((&p2083).len());
          wz2082.join_map_into(b1.clone());
        }
        let s2084 = r174(rt, d2079 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2080, &mut *b0, &s2081);
        wz2077.join_map_into(s2084);
        b0.ascend_byte();
      }
      for h2085 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2085);
        let s2086 = r158(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2077.join_map_into(s2086);
        b0.ascend_byte();
      }
    }
    let res2087 = s2076;
    rt.leave();
    res2087
}

fn r159(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2091 = b0.path().len();
    rt.enter();
    let mut s2088 = zp::Space::new();
    {
      let mut wz2089 = s2088.write_zipper();
      for h2090 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2090);
        let p2092 = zp::cat_path(&b0.path()[n0..d2091], b"\x00");
        let p2095 = zp::cat_path(b"\x0c\x0a\x00", &p2092);
        let mut s2093 = zp::Space::new();
        {
          let mut wz2094 = s2093.write_zipper();
          wz2094.descend_to(&p2095);
          wz2094.set_val(());
          wz2094.ascend((&p2095).len());
          wz2094.join_map_into(b1.clone());
        }
        let s2096 = r175(rt, d2091 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2092, &mut *b0, &s2093);
        wz2089.join_map_into(s2096);
        b0.ascend_byte();
      }
      for h2097 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2097);
        let s2098 = r159(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2089.join_map_into(s2098);
        b0.ascend_byte();
      }
    }
    let res2099 = s2088;
    rt.leave();
    res2099
}

fn r160(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2103 = b0.path().len();
    rt.enter();
    let mut s2100 = zp::Space::new();
    {
      let mut wz2101 = s2100.write_zipper();
      for h2102 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2102);
        let p2104 = zp::cat_path(&b0.path()[n0..d2103], b"\x00");
        let p2107 = zp::cat_path(b"\x0c\x0a\x00", &p2104);
        let mut s2105 = zp::Space::new();
        {
          let mut wz2106 = s2105.write_zipper();
          wz2106.descend_to(&p2107);
          wz2106.set_val(());
          wz2106.ascend((&p2107).len());
          wz2106.join_map_into(b1.clone());
        }
        let s2108 = r176(rt, d2103 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2104, &mut *b0, &s2105);
        wz2101.join_map_into(s2108);
        b0.ascend_byte();
      }
      for h2109 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2109);
        let s2110 = r160(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2101.join_map_into(s2110);
        b0.ascend_byte();
      }
    }
    let res2111 = s2100;
    rt.leave();
    res2111
}

fn r161(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2115 = b0.path().len();
    rt.enter();
    let mut s2112 = zp::Space::new();
    {
      let mut wz2113 = s2112.write_zipper();
      for h2114 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2114);
        let p2116 = zp::cat_path(&b0.path()[n0..d2115], b"\x00");
        let p2119 = zp::cat_path(b"\x0c\x09\x00", &p2116);
        let mut s2117 = zp::Space::new();
        {
          let mut wz2118 = s2117.write_zipper();
          wz2118.descend_to(&p2119);
          wz2118.set_val(());
          wz2118.ascend((&p2119).len());
          wz2118.join_map_into(b1.clone());
        }
        let s2120 = r177(rt, d2115 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2116, &mut *b0, &s2117);
        wz2113.join_map_into(s2120);
        b0.ascend_byte();
      }
      for h2121 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2121);
        let s2122 = r161(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2113.join_map_into(s2122);
        b0.ascend_byte();
      }
    }
    let res2123 = s2112;
    rt.leave();
    res2123
}

fn r162(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2127 = b0.path().len();
    rt.enter();
    let mut s2124 = zp::Space::new();
    {
      let mut wz2125 = s2124.write_zipper();
      for h2126 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2126);
        let p2128 = zp::cat_path(&b0.path()[n0..d2127], b"\x00");
        let p2131 = zp::cat_path(b"\x0c\x09\x00", &p2128);
        let mut s2129 = zp::Space::new();
        {
          let mut wz2130 = s2129.write_zipper();
          wz2130.descend_to(&p2131);
          wz2130.set_val(());
          wz2130.ascend((&p2131).len());
          wz2130.join_map_into(b1.clone());
        }
        let s2132 = r178(rt, d2127 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2128, &mut *b0, &s2129);
        wz2125.join_map_into(s2132);
        b0.ascend_byte();
      }
      for h2133 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2133);
        let s2134 = r162(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2125.join_map_into(s2134);
        b0.ascend_byte();
      }
    }
    let res2135 = s2124;
    rt.leave();
    res2135
}

fn r163(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2139 = b0.path().len();
    rt.enter();
    let mut s2136 = zp::Space::new();
    {
      let mut wz2137 = s2136.write_zipper();
      for h2138 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2138);
        let p2140 = zp::cat_path(&b0.path()[n0..d2139], b"\x00");
        let p2143 = zp::cat_path(b"\x0c\x09\x00", &p2140);
        let mut s2141 = zp::Space::new();
        {
          let mut wz2142 = s2141.write_zipper();
          wz2142.descend_to(&p2143);
          wz2142.set_val(());
          wz2142.ascend((&p2143).len());
          wz2142.join_map_into(b1.clone());
        }
        let s2144 = r179(rt, d2139 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2140, &mut *b0, &s2141);
        wz2137.join_map_into(s2144);
        b0.ascend_byte();
      }
      for h2145 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2145);
        let s2146 = r163(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2137.join_map_into(s2146);
        b0.ascend_byte();
      }
    }
    let res2147 = s2136;
    rt.leave();
    res2147
}

fn r164(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2151 = b0.path().len();
    rt.enter();
    let mut s2148 = zp::Space::new();
    {
      let mut wz2149 = s2148.write_zipper();
      for h2150 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2150);
        let p2152 = zp::cat_path(&b0.path()[n0..d2151], b"\x00");
        let p2155 = zp::cat_path(b"\x0c\x09\x00", &p2152);
        let mut s2153 = zp::Space::new();
        {
          let mut wz2154 = s2153.write_zipper();
          wz2154.descend_to(&p2155);
          wz2154.set_val(());
          wz2154.ascend((&p2155).len());
          wz2154.join_map_into(b1.clone());
        }
        let s2156 = r180(rt, d2151 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2152, &mut *b0, &s2153);
        wz2149.join_map_into(s2156);
        b0.ascend_byte();
      }
      for h2157 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2157);
        let s2158 = r164(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2149.join_map_into(s2158);
        b0.ascend_byte();
      }
    }
    let res2159 = s2148;
    rt.leave();
    res2159
}

fn r165(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2163 = b0.path().len();
    rt.enter();
    let mut s2160 = zp::Space::new();
    {
      let mut wz2161 = s2160.write_zipper();
      for h2162 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2162);
        let p2164 = zp::cat_path(&b0.path()[n0..d2163], b"\x00");
        let p2167 = zp::cat_path(b"\x0c\x09\x00", &p2164);
        let mut s2165 = zp::Space::new();
        {
          let mut wz2166 = s2165.write_zipper();
          wz2166.descend_to(&p2167);
          wz2166.set_val(());
          wz2166.ascend((&p2167).len());
          wz2166.join_map_into(b1.clone());
        }
        let s2168 = r181(rt, d2163 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2164, &mut *b0, &s2165);
        wz2161.join_map_into(s2168);
        b0.ascend_byte();
      }
      for h2169 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2169);
        let s2170 = r165(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2161.join_map_into(s2170);
        b0.ascend_byte();
      }
    }
    let res2171 = s2160;
    rt.leave();
    res2171
}

fn r166(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2175 = b0.path().len();
    rt.enter();
    let mut s2172 = zp::Space::new();
    {
      let mut wz2173 = s2172.write_zipper();
      for h2174 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2174);
        let p2176 = zp::cat_path(&b0.path()[n0..d2175], b"\x00");
        let p2179 = zp::cat_path(b"\x0c\x09\x00", &p2176);
        let mut s2177 = zp::Space::new();
        {
          let mut wz2178 = s2177.write_zipper();
          wz2178.descend_to(&p2179);
          wz2178.set_val(());
          wz2178.ascend((&p2179).len());
          wz2178.join_map_into(b1.clone());
        }
        let s2180 = r182(rt, d2175 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2176, &mut *b0, &s2177);
        wz2173.join_map_into(s2180);
        b0.ascend_byte();
      }
      for h2181 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2181);
        let s2182 = r166(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2173.join_map_into(s2182);
        b0.ascend_byte();
      }
    }
    let res2183 = s2172;
    rt.leave();
    res2183
}

fn r167(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2187 = b0.path().len();
    rt.enter();
    let mut s2184 = zp::Space::new();
    {
      let mut wz2185 = s2184.write_zipper();
      for h2186 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2186);
        let p2188 = zp::cat_path(&b0.path()[n0..d2187], b"\x00");
        let p2191 = zp::cat_path(b"\x0c\x09\x00", &p2188);
        let mut s2189 = zp::Space::new();
        {
          let mut wz2190 = s2189.write_zipper();
          wz2190.descend_to(&p2191);
          wz2190.set_val(());
          wz2190.ascend((&p2191).len());
          wz2190.join_map_into(b1.clone());
        }
        let s2192 = r183(rt, d2187 + 1, a1, a2, a3, a4, a5, a6, a7, a8, &p2188, &mut *b0, &s2189);
        wz2185.join_map_into(s2192);
        b0.ascend_byte();
      }
      for h2193 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2193);
        let s2194 = r167(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, &mut *b0, b1);
        wz2185.join_map_into(s2194);
        b0.ascend_byte();
      }
    }
    let res2195 = s2184;
    rt.leave();
    res2195
}

fn r168(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2199 = b0.path().len();
    rt.enter();
    let mut s2196 = zp::Space::new();
    {
      let mut wz2197 = s2196.write_zipper();
      for h2198 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2198);
        let p2200 = zp::cat_path(&b0.path()[n0..d2199], b"\x00");
        let p2203 = zp::cat_path(b"\x0c\x02\x01\x00", &p2200);
        let mut s2201 = zp::Space::new();
        {
          let mut wz2202 = s2201.write_zipper();
          wz2202.descend_to(&p2203);
          wz2202.set_val(());
          wz2202.ascend((&p2203).len());
          wz2202.join_map_into(b1.clone());
        }
        let s2204 = r184(rt, d2199 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2200, &mut *b0, &s2201);
        wz2197.join_map_into(s2204);
        b0.ascend_byte();
      }
      for h2205 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2205);
        let s2206 = r168(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2197.join_map_into(s2206);
        b0.ascend_byte();
      }
    }
    let res2207 = s2196;
    rt.leave();
    res2207
}

fn r169(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2211 = b0.path().len();
    rt.enter();
    let mut s2208 = zp::Space::new();
    {
      let mut wz2209 = s2208.write_zipper();
      for h2210 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2210);
        let p2212 = zp::cat_path(&b0.path()[n0..d2211], b"\x00");
        let p2215 = zp::cat_path(b"\x0c\x02\x01\x00", &p2212);
        let mut s2213 = zp::Space::new();
        {
          let mut wz2214 = s2213.write_zipper();
          wz2214.descend_to(&p2215);
          wz2214.set_val(());
          wz2214.ascend((&p2215).len());
          wz2214.join_map_into(b1.clone());
        }
        let s2216 = r185(rt, d2211 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2212, &mut *b0, &s2213);
        wz2209.join_map_into(s2216);
        b0.ascend_byte();
      }
      for h2217 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2217);
        let s2218 = r169(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2209.join_map_into(s2218);
        b0.ascend_byte();
      }
    }
    let res2219 = s2208;
    rt.leave();
    res2219
}

fn r170(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2223 = b0.path().len();
    rt.enter();
    let mut s2220 = zp::Space::new();
    {
      let mut wz2221 = s2220.write_zipper();
      for h2222 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2222);
        let p2224 = zp::cat_path(&b0.path()[n0..d2223], b"\x00");
        let p2227 = zp::cat_path(b"\x0c\x02\x01\x00", &p2224);
        let mut s2225 = zp::Space::new();
        {
          let mut wz2226 = s2225.write_zipper();
          wz2226.descend_to(&p2227);
          wz2226.set_val(());
          wz2226.ascend((&p2227).len());
          wz2226.join_map_into(b1.clone());
        }
        let s2228 = r186(rt, d2223 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2224, &mut *b0, &s2225);
        wz2221.join_map_into(s2228);
        b0.ascend_byte();
      }
      for h2229 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2229);
        let s2230 = r170(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2221.join_map_into(s2230);
        b0.ascend_byte();
      }
    }
    let res2231 = s2220;
    rt.leave();
    res2231
}

fn r171(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2235 = b0.path().len();
    rt.enter();
    let mut s2232 = zp::Space::new();
    {
      let mut wz2233 = s2232.write_zipper();
      for h2234 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2234);
        let p2236 = zp::cat_path(&b0.path()[n0..d2235], b"\x00");
        let p2239 = zp::cat_path(b"\x0c\x02\x01\x00", &p2236);
        let mut s2237 = zp::Space::new();
        {
          let mut wz2238 = s2237.write_zipper();
          wz2238.descend_to(&p2239);
          wz2238.set_val(());
          wz2238.ascend((&p2239).len());
          wz2238.join_map_into(b1.clone());
        }
        let s2240 = r187(rt, d2235 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2236, &mut *b0, &s2237);
        wz2233.join_map_into(s2240);
        b0.ascend_byte();
      }
      for h2241 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2241);
        let s2242 = r171(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2233.join_map_into(s2242);
        b0.ascend_byte();
      }
    }
    let res2243 = s2232;
    rt.leave();
    res2243
}

fn r172(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2247 = b0.path().len();
    rt.enter();
    let mut s2244 = zp::Space::new();
    {
      let mut wz2245 = s2244.write_zipper();
      for h2246 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2246);
        let p2248 = zp::cat_path(&b0.path()[n0..d2247], b"\x00");
        let p2251 = zp::cat_path(b"\x0c\x02\x01\x00", &p2248);
        let mut s2249 = zp::Space::new();
        {
          let mut wz2250 = s2249.write_zipper();
          wz2250.descend_to(&p2251);
          wz2250.set_val(());
          wz2250.ascend((&p2251).len());
          wz2250.join_map_into(b1.clone());
        }
        let s2252 = r188(rt, d2247 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2248, &mut *b0, &s2249);
        wz2245.join_map_into(s2252);
        b0.ascend_byte();
      }
      for h2253 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2253);
        let s2254 = r172(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2245.join_map_into(s2254);
        b0.ascend_byte();
      }
    }
    let res2255 = s2244;
    rt.leave();
    res2255
}

fn r173(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2259 = b0.path().len();
    rt.enter();
    let mut s2256 = zp::Space::new();
    {
      let mut wz2257 = s2256.write_zipper();
      for h2258 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2258);
        let p2260 = zp::cat_path(&b0.path()[n0..d2259], b"\x00");
        let p2263 = zp::cat_path(b"\x0c\x02\x01\x00", &p2260);
        let mut s2261 = zp::Space::new();
        {
          let mut wz2262 = s2261.write_zipper();
          wz2262.descend_to(&p2263);
          wz2262.set_val(());
          wz2262.ascend((&p2263).len());
          wz2262.join_map_into(b1.clone());
        }
        let s2264 = r189(rt, d2259 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2260, &mut *b0, &s2261);
        wz2257.join_map_into(s2264);
        b0.ascend_byte();
      }
      for h2265 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2265);
        let s2266 = r173(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2257.join_map_into(s2266);
        b0.ascend_byte();
      }
    }
    let res2267 = s2256;
    rt.leave();
    res2267
}

fn r174(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2271 = b0.path().len();
    rt.enter();
    let mut s2268 = zp::Space::new();
    {
      let mut wz2269 = s2268.write_zipper();
      for h2270 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2270);
        let p2272 = zp::cat_path(&b0.path()[n0..d2271], b"\x00");
        let p2275 = zp::cat_path(b"\x0c\x02\x01\x00", &p2272);
        let mut s2273 = zp::Space::new();
        {
          let mut wz2274 = s2273.write_zipper();
          wz2274.descend_to(&p2275);
          wz2274.set_val(());
          wz2274.ascend((&p2275).len());
          wz2274.join_map_into(b1.clone());
        }
        let s2276 = r190(rt, d2271 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2272, &mut *b0, &s2273);
        wz2269.join_map_into(s2276);
        b0.ascend_byte();
      }
      for h2277 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2277);
        let s2278 = r174(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2269.join_map_into(s2278);
        b0.ascend_byte();
      }
    }
    let res2279 = s2268;
    rt.leave();
    res2279
}

fn r175(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2283 = b0.path().len();
    rt.enter();
    let mut s2280 = zp::Space::new();
    {
      let mut wz2281 = s2280.write_zipper();
      for h2282 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2282);
        let p2284 = zp::cat_path(&b0.path()[n0..d2283], b"\x00");
        let p2287 = zp::cat_path(b"\x0c\x02\x01\x00", &p2284);
        let mut s2285 = zp::Space::new();
        {
          let mut wz2286 = s2285.write_zipper();
          wz2286.descend_to(&p2287);
          wz2286.set_val(());
          wz2286.ascend((&p2287).len());
          wz2286.join_map_into(b1.clone());
        }
        let s2288 = r191(rt, d2283 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2284, &mut *b0, &s2285);
        wz2281.join_map_into(s2288);
        b0.ascend_byte();
      }
      for h2289 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2289);
        let s2290 = r175(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2281.join_map_into(s2290);
        b0.ascend_byte();
      }
    }
    let res2291 = s2280;
    rt.leave();
    res2291
}

fn r176(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2295 = b0.path().len();
    rt.enter();
    let mut s2292 = zp::Space::new();
    {
      let mut wz2293 = s2292.write_zipper();
      for h2294 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2294);
        let p2296 = zp::cat_path(&b0.path()[n0..d2295], b"\x00");
        let p2299 = zp::cat_path(b"\x0c\x02\x01\x00", &p2296);
        let mut s2297 = zp::Space::new();
        {
          let mut wz2298 = s2297.write_zipper();
          wz2298.descend_to(&p2299);
          wz2298.set_val(());
          wz2298.ascend((&p2299).len());
          wz2298.join_map_into(b1.clone());
        }
        let s2300 = r192(rt, d2295 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2296, &mut *b0, &s2297);
        wz2293.join_map_into(s2300);
        b0.ascend_byte();
      }
      for h2301 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2301);
        let s2302 = r176(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2293.join_map_into(s2302);
        b0.ascend_byte();
      }
    }
    let res2303 = s2292;
    rt.leave();
    res2303
}

fn r177(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2307 = b0.path().len();
    rt.enter();
    let mut s2304 = zp::Space::new();
    {
      let mut wz2305 = s2304.write_zipper();
      for h2306 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2306);
        let p2308 = zp::cat_path(&b0.path()[n0..d2307], b"\x00");
        let p2311 = zp::cat_path(b"\x0c\x02\x01\x00", &p2308);
        let mut s2309 = zp::Space::new();
        {
          let mut wz2310 = s2309.write_zipper();
          wz2310.descend_to(&p2311);
          wz2310.set_val(());
          wz2310.ascend((&p2311).len());
          wz2310.join_map_into(b1.clone());
        }
        let s2312 = r193(rt, d2307 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2308, &mut *b0, &s2309);
        wz2305.join_map_into(s2312);
        b0.ascend_byte();
      }
      for h2313 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2313);
        let s2314 = r177(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2305.join_map_into(s2314);
        b0.ascend_byte();
      }
    }
    let res2315 = s2304;
    rt.leave();
    res2315
}

fn r178(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2319 = b0.path().len();
    rt.enter();
    let mut s2316 = zp::Space::new();
    {
      let mut wz2317 = s2316.write_zipper();
      for h2318 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2318);
        let p2320 = zp::cat_path(&b0.path()[n0..d2319], b"\x00");
        let p2323 = zp::cat_path(b"\x0c\x0a\x00", &p2320);
        let mut s2321 = zp::Space::new();
        {
          let mut wz2322 = s2321.write_zipper();
          wz2322.descend_to(&p2323);
          wz2322.set_val(());
          wz2322.ascend((&p2323).len());
          wz2322.join_map_into(b1.clone());
        }
        let s2324 = r194(rt, d2319 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2320, &mut *b0, &s2321);
        wz2317.join_map_into(s2324);
        b0.ascend_byte();
      }
      for h2325 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2325);
        let s2326 = r178(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2317.join_map_into(s2326);
        b0.ascend_byte();
      }
    }
    let res2327 = s2316;
    rt.leave();
    res2327
}

fn r179(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2331 = b0.path().len();
    rt.enter();
    let mut s2328 = zp::Space::new();
    {
      let mut wz2329 = s2328.write_zipper();
      for h2330 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2330);
        let p2332 = zp::cat_path(&b0.path()[n0..d2331], b"\x00");
        let p2335 = zp::cat_path(b"\x0c\x0a\x00", &p2332);
        let mut s2333 = zp::Space::new();
        {
          let mut wz2334 = s2333.write_zipper();
          wz2334.descend_to(&p2335);
          wz2334.set_val(());
          wz2334.ascend((&p2335).len());
          wz2334.join_map_into(b1.clone());
        }
        let s2336 = r195(rt, d2331 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2332, &mut *b0, &s2333);
        wz2329.join_map_into(s2336);
        b0.ascend_byte();
      }
      for h2337 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2337);
        let s2338 = r179(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2329.join_map_into(s2338);
        b0.ascend_byte();
      }
    }
    let res2339 = s2328;
    rt.leave();
    res2339
}

fn r180(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2343 = b0.path().len();
    rt.enter();
    let mut s2340 = zp::Space::new();
    {
      let mut wz2341 = s2340.write_zipper();
      for h2342 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2342);
        let p2344 = zp::cat_path(&b0.path()[n0..d2343], b"\x00");
        let p2347 = zp::cat_path(b"\x0c\x0a\x00", &p2344);
        let mut s2345 = zp::Space::new();
        {
          let mut wz2346 = s2345.write_zipper();
          wz2346.descend_to(&p2347);
          wz2346.set_val(());
          wz2346.ascend((&p2347).len());
          wz2346.join_map_into(b1.clone());
        }
        let s2348 = r196(rt, d2343 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2344, &mut *b0, &s2345);
        wz2341.join_map_into(s2348);
        b0.ascend_byte();
      }
      for h2349 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2349);
        let s2350 = r180(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2341.join_map_into(s2350);
        b0.ascend_byte();
      }
    }
    let res2351 = s2340;
    rt.leave();
    res2351
}

fn r181(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2355 = b0.path().len();
    rt.enter();
    let mut s2352 = zp::Space::new();
    {
      let mut wz2353 = s2352.write_zipper();
      for h2354 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2354);
        let p2356 = zp::cat_path(&b0.path()[n0..d2355], b"\x00");
        let p2359 = zp::cat_path(b"\x0c\x0a\x00", &p2356);
        let mut s2357 = zp::Space::new();
        {
          let mut wz2358 = s2357.write_zipper();
          wz2358.descend_to(&p2359);
          wz2358.set_val(());
          wz2358.ascend((&p2359).len());
          wz2358.join_map_into(b1.clone());
        }
        let s2360 = r197(rt, d2355 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2356, &mut *b0, &s2357);
        wz2353.join_map_into(s2360);
        b0.ascend_byte();
      }
      for h2361 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2361);
        let s2362 = r181(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2353.join_map_into(s2362);
        b0.ascend_byte();
      }
    }
    let res2363 = s2352;
    rt.leave();
    res2363
}

fn r182(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2367 = b0.path().len();
    rt.enter();
    let mut s2364 = zp::Space::new();
    {
      let mut wz2365 = s2364.write_zipper();
      for h2366 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2366);
        let p2368 = zp::cat_path(&b0.path()[n0..d2367], b"\x00");
        let p2371 = zp::cat_path(b"\x0c\x0a\x00", &p2368);
        let mut s2369 = zp::Space::new();
        {
          let mut wz2370 = s2369.write_zipper();
          wz2370.descend_to(&p2371);
          wz2370.set_val(());
          wz2370.ascend((&p2371).len());
          wz2370.join_map_into(b1.clone());
        }
        let s2372 = r198(rt, d2367 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2368, &mut *b0, &s2369);
        wz2365.join_map_into(s2372);
        b0.ascend_byte();
      }
      for h2373 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2373);
        let s2374 = r182(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2365.join_map_into(s2374);
        b0.ascend_byte();
      }
    }
    let res2375 = s2364;
    rt.leave();
    res2375
}

fn r183(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2379 = b0.path().len();
    rt.enter();
    let mut s2376 = zp::Space::new();
    {
      let mut wz2377 = s2376.write_zipper();
      for h2378 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2378);
        let p2380 = zp::cat_path(&b0.path()[n0..d2379], b"\x00");
        let p2383 = zp::cat_path(b"\x0c\x0a\x00", &p2380);
        let mut s2381 = zp::Space::new();
        {
          let mut wz2382 = s2381.write_zipper();
          wz2382.descend_to(&p2383);
          wz2382.set_val(());
          wz2382.ascend((&p2383).len());
          wz2382.join_map_into(b1.clone());
        }
        let s2384 = r199(rt, d2379 + 1, a1, a2, a3, a4, a5, a6, a7, a8, a9, &p2380, &mut *b0, &s2381);
        wz2377.join_map_into(s2384);
        b0.ascend_byte();
      }
      for h2385 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2385);
        let s2386 = r183(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, &mut *b0, b1);
        wz2377.join_map_into(s2386);
        b0.ascend_byte();
      }
    }
    let res2387 = s2376;
    rt.leave();
    res2387
}

fn r184(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2391 = b0.path().len();
    rt.enter();
    let mut s2388 = zp::Space::new();
    {
      let mut wz2389 = s2388.write_zipper();
      for h2390 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2390);
        let p2392 = zp::cat_path(&b0.path()[n0..d2391], b"\x00");
        let p2395 = zp::cat_path(b"\x0c\x02\x02\x00", &p2392);
        let mut s2393 = zp::Space::new();
        {
          let mut wz2394 = s2393.write_zipper();
          wz2394.descend_to(&p2395);
          wz2394.set_val(());
          wz2394.ascend((&p2395).len());
          wz2394.join_map_into(b1.clone());
        }
        let s2396 = r200(rt, d2391 + 1, a1, a2, &p2392, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2393);
        wz2389.join_map_into(s2396);
        b0.ascend_byte();
      }
      for h2397 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2397);
        let s2398 = r184(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2389.join_map_into(s2398);
        b0.ascend_byte();
      }
    }
    let res2399 = s2388;
    rt.leave();
    res2399
}

fn r185(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2403 = b0.path().len();
    rt.enter();
    let mut s2400 = zp::Space::new();
    {
      let mut wz2401 = s2400.write_zipper();
      for h2402 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2402);
        let p2404 = zp::cat_path(&b0.path()[n0..d2403], b"\x00");
        let p2407 = zp::cat_path(b"\x0c\x02\x02\x00", &p2404);
        let mut s2405 = zp::Space::new();
        {
          let mut wz2406 = s2405.write_zipper();
          wz2406.descend_to(&p2407);
          wz2406.set_val(());
          wz2406.ascend((&p2407).len());
          wz2406.join_map_into(b1.clone());
        }
        let s2408 = r201(rt, d2403 + 1, a1, a2, &p2404, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2405);
        wz2401.join_map_into(s2408);
        b0.ascend_byte();
      }
      for h2409 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2409);
        let s2410 = r185(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2401.join_map_into(s2410);
        b0.ascend_byte();
      }
    }
    let res2411 = s2400;
    rt.leave();
    res2411
}

fn r186(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2415 = b0.path().len();
    rt.enter();
    let mut s2412 = zp::Space::new();
    {
      let mut wz2413 = s2412.write_zipper();
      for h2414 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2414);
        let p2416 = zp::cat_path(&b0.path()[n0..d2415], b"\x00");
        let p2419 = zp::cat_path(b"\x0c\x02\x02\x00", &p2416);
        let mut s2417 = zp::Space::new();
        {
          let mut wz2418 = s2417.write_zipper();
          wz2418.descend_to(&p2419);
          wz2418.set_val(());
          wz2418.ascend((&p2419).len());
          wz2418.join_map_into(b1.clone());
        }
        let s2420 = r202(rt, d2415 + 1, a1, a2, &p2416, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2417);
        wz2413.join_map_into(s2420);
        b0.ascend_byte();
      }
      for h2421 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2421);
        let s2422 = r186(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2413.join_map_into(s2422);
        b0.ascend_byte();
      }
    }
    let res2423 = s2412;
    rt.leave();
    res2423
}

fn r187(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2427 = b0.path().len();
    rt.enter();
    let mut s2424 = zp::Space::new();
    {
      let mut wz2425 = s2424.write_zipper();
      for h2426 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2426);
        let p2428 = zp::cat_path(&b0.path()[n0..d2427], b"\x00");
        let p2431 = zp::cat_path(b"\x0c\x02\x02\x00", &p2428);
        let mut s2429 = zp::Space::new();
        {
          let mut wz2430 = s2429.write_zipper();
          wz2430.descend_to(&p2431);
          wz2430.set_val(());
          wz2430.ascend((&p2431).len());
          wz2430.join_map_into(b1.clone());
        }
        let s2432 = r203(rt, d2427 + 1, a1, a2, &p2428, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2429);
        wz2425.join_map_into(s2432);
        b0.ascend_byte();
      }
      for h2433 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2433);
        let s2434 = r187(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2425.join_map_into(s2434);
        b0.ascend_byte();
      }
    }
    let res2435 = s2424;
    rt.leave();
    res2435
}

fn r188(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2439 = b0.path().len();
    rt.enter();
    let mut s2436 = zp::Space::new();
    {
      let mut wz2437 = s2436.write_zipper();
      for h2438 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2438);
        let p2440 = zp::cat_path(&b0.path()[n0..d2439], b"\x00");
        let p2443 = zp::cat_path(b"\x0c\x02\x02\x00", &p2440);
        let mut s2441 = zp::Space::new();
        {
          let mut wz2442 = s2441.write_zipper();
          wz2442.descend_to(&p2443);
          wz2442.set_val(());
          wz2442.ascend((&p2443).len());
          wz2442.join_map_into(b1.clone());
        }
        let s2444 = r204(rt, d2439 + 1, a1, a2, &p2440, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2441);
        wz2437.join_map_into(s2444);
        b0.ascend_byte();
      }
      for h2445 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2445);
        let s2446 = r188(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2437.join_map_into(s2446);
        b0.ascend_byte();
      }
    }
    let res2447 = s2436;
    rt.leave();
    res2447
}

fn r189(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2451 = b0.path().len();
    rt.enter();
    let mut s2448 = zp::Space::new();
    {
      let mut wz2449 = s2448.write_zipper();
      for h2450 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2450);
        let p2452 = zp::cat_path(&b0.path()[n0..d2451], b"\x00");
        let p2455 = zp::cat_path(b"\x0c\x02\x02\x00", &p2452);
        let mut s2453 = zp::Space::new();
        {
          let mut wz2454 = s2453.write_zipper();
          wz2454.descend_to(&p2455);
          wz2454.set_val(());
          wz2454.ascend((&p2455).len());
          wz2454.join_map_into(b1.clone());
        }
        let s2456 = r205(rt, d2451 + 1, a1, a2, &p2452, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2453);
        wz2449.join_map_into(s2456);
        b0.ascend_byte();
      }
      for h2457 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2457);
        let s2458 = r189(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2449.join_map_into(s2458);
        b0.ascend_byte();
      }
    }
    let res2459 = s2448;
    rt.leave();
    res2459
}

fn r190(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2463 = b0.path().len();
    rt.enter();
    let mut s2460 = zp::Space::new();
    {
      let mut wz2461 = s2460.write_zipper();
      for h2462 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2462);
        let p2464 = zp::cat_path(&b0.path()[n0..d2463], b"\x00");
        let p2467 = zp::cat_path(b"\x0c\x02\x02\x00", &p2464);
        let mut s2465 = zp::Space::new();
        {
          let mut wz2466 = s2465.write_zipper();
          wz2466.descend_to(&p2467);
          wz2466.set_val(());
          wz2466.ascend((&p2467).len());
          wz2466.join_map_into(b1.clone());
        }
        let s2468 = r206(rt, d2463 + 1, a1, a2, &p2464, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2465);
        wz2461.join_map_into(s2468);
        b0.ascend_byte();
      }
      for h2469 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2469);
        let s2470 = r190(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2461.join_map_into(s2470);
        b0.ascend_byte();
      }
    }
    let res2471 = s2460;
    rt.leave();
    res2471
}

fn r191(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2475 = b0.path().len();
    rt.enter();
    let mut s2472 = zp::Space::new();
    {
      let mut wz2473 = s2472.write_zipper();
      for h2474 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2474);
        let p2476 = zp::cat_path(&b0.path()[n0..d2475], b"\x00");
        let p2479 = zp::cat_path(b"\x0c\x02\x02\x00", &p2476);
        let mut s2477 = zp::Space::new();
        {
          let mut wz2478 = s2477.write_zipper();
          wz2478.descend_to(&p2479);
          wz2478.set_val(());
          wz2478.ascend((&p2479).len());
          wz2478.join_map_into(b1.clone());
        }
        let s2480 = r207(rt, d2475 + 1, a1, a2, &p2476, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2477);
        wz2473.join_map_into(s2480);
        b0.ascend_byte();
      }
      for h2481 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2481);
        let s2482 = r191(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2473.join_map_into(s2482);
        b0.ascend_byte();
      }
    }
    let res2483 = s2472;
    rt.leave();
    res2483
}

fn r192(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2487 = b0.path().len();
    rt.enter();
    let mut s2484 = zp::Space::new();
    {
      let mut wz2485 = s2484.write_zipper();
      for h2486 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2486);
        let p2488 = zp::cat_path(&b0.path()[n0..d2487], b"\x00");
        let p2491 = zp::cat_path(b"\x0c\x02\x02\x00", &p2488);
        let mut s2489 = zp::Space::new();
        {
          let mut wz2490 = s2489.write_zipper();
          wz2490.descend_to(&p2491);
          wz2490.set_val(());
          wz2490.ascend((&p2491).len());
          wz2490.join_map_into(b1.clone());
        }
        let s2492 = r208(rt, d2487 + 1, a1, a2, &p2488, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2489);
        wz2485.join_map_into(s2492);
        b0.ascend_byte();
      }
      for h2493 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2493);
        let s2494 = r192(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2485.join_map_into(s2494);
        b0.ascend_byte();
      }
    }
    let res2495 = s2484;
    rt.leave();
    res2495
}

fn r193(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2499 = b0.path().len();
    rt.enter();
    let mut s2496 = zp::Space::new();
    {
      let mut wz2497 = s2496.write_zipper();
      for h2498 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2498);
        let p2500 = zp::cat_path(&b0.path()[n0..d2499], b"\x00");
        let p2503 = zp::cat_path(b"\x0c\x02\x02\x00", &p2500);
        let mut s2501 = zp::Space::new();
        {
          let mut wz2502 = s2501.write_zipper();
          wz2502.descend_to(&p2503);
          wz2502.set_val(());
          wz2502.ascend((&p2503).len());
          wz2502.join_map_into(b1.clone());
        }
        let s2504 = r209(rt, d2499 + 1, a1, a2, &p2500, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2501);
        wz2497.join_map_into(s2504);
        b0.ascend_byte();
      }
      for h2505 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2505);
        let s2506 = r193(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2497.join_map_into(s2506);
        b0.ascend_byte();
      }
    }
    let res2507 = s2496;
    rt.leave();
    res2507
}

fn r194(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2511 = b0.path().len();
    rt.enter();
    let mut s2508 = zp::Space::new();
    {
      let mut wz2509 = s2508.write_zipper();
      for h2510 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2510);
        let p2512 = zp::cat_path(&b0.path()[n0..d2511], b"\x00");
        let p2515 = zp::cat_path(b"\x0c\x02\x02\x00", &p2512);
        let mut s2513 = zp::Space::new();
        {
          let mut wz2514 = s2513.write_zipper();
          wz2514.descend_to(&p2515);
          wz2514.set_val(());
          wz2514.ascend((&p2515).len());
          wz2514.join_map_into(b1.clone());
        }
        let s2516 = r210(rt, d2511 + 1, a1, a2, &p2512, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2513);
        wz2509.join_map_into(s2516);
        b0.ascend_byte();
      }
      for h2517 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2517);
        let s2518 = r194(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2509.join_map_into(s2518);
        b0.ascend_byte();
      }
    }
    let res2519 = s2508;
    rt.leave();
    res2519
}

fn r195(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2523 = b0.path().len();
    rt.enter();
    let mut s2520 = zp::Space::new();
    {
      let mut wz2521 = s2520.write_zipper();
      for h2522 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2522);
        let p2524 = zp::cat_path(&b0.path()[n0..d2523], b"\x00");
        let p2527 = zp::cat_path(b"\x0c\x02\x01\x00", &p2524);
        let mut s2525 = zp::Space::new();
        {
          let mut wz2526 = s2525.write_zipper();
          wz2526.descend_to(&p2527);
          wz2526.set_val(());
          wz2526.ascend((&p2527).len());
          wz2526.join_map_into(b1.clone());
        }
        let s2528 = r211(rt, d2523 + 1, a1, a2, &p2524, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2525);
        wz2521.join_map_into(s2528);
        b0.ascend_byte();
      }
      for h2529 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2529);
        let s2530 = r195(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2521.join_map_into(s2530);
        b0.ascend_byte();
      }
    }
    let res2531 = s2520;
    rt.leave();
    res2531
}

fn r196(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2535 = b0.path().len();
    rt.enter();
    let mut s2532 = zp::Space::new();
    {
      let mut wz2533 = s2532.write_zipper();
      for h2534 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2534);
        let p2536 = zp::cat_path(&b0.path()[n0..d2535], b"\x00");
        let p2539 = zp::cat_path(b"\x0c\x02\x01\x00", &p2536);
        let mut s2537 = zp::Space::new();
        {
          let mut wz2538 = s2537.write_zipper();
          wz2538.descend_to(&p2539);
          wz2538.set_val(());
          wz2538.ascend((&p2539).len());
          wz2538.join_map_into(b1.clone());
        }
        let s2540 = r212(rt, d2535 + 1, a1, a2, &p2536, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2537);
        wz2533.join_map_into(s2540);
        b0.ascend_byte();
      }
      for h2541 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2541);
        let s2542 = r196(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2533.join_map_into(s2542);
        b0.ascend_byte();
      }
    }
    let res2543 = s2532;
    rt.leave();
    res2543
}

fn r197(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2547 = b0.path().len();
    rt.enter();
    let mut s2544 = zp::Space::new();
    {
      let mut wz2545 = s2544.write_zipper();
      for h2546 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2546);
        let p2548 = zp::cat_path(&b0.path()[n0..d2547], b"\x00");
        let p2551 = zp::cat_path(b"\x0c\x02\x01\x00", &p2548);
        let mut s2549 = zp::Space::new();
        {
          let mut wz2550 = s2549.write_zipper();
          wz2550.descend_to(&p2551);
          wz2550.set_val(());
          wz2550.ascend((&p2551).len());
          wz2550.join_map_into(b1.clone());
        }
        let s2552 = r213(rt, d2547 + 1, a1, a2, &p2548, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2549);
        wz2545.join_map_into(s2552);
        b0.ascend_byte();
      }
      for h2553 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2553);
        let s2554 = r197(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2545.join_map_into(s2554);
        b0.ascend_byte();
      }
    }
    let res2555 = s2544;
    rt.leave();
    res2555
}

fn r198(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2559 = b0.path().len();
    rt.enter();
    let mut s2556 = zp::Space::new();
    {
      let mut wz2557 = s2556.write_zipper();
      for h2558 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2558);
        let p2560 = zp::cat_path(&b0.path()[n0..d2559], b"\x00");
        let p2563 = zp::cat_path(b"\x0c\x02\x01\x00", &p2560);
        let mut s2561 = zp::Space::new();
        {
          let mut wz2562 = s2561.write_zipper();
          wz2562.descend_to(&p2563);
          wz2562.set_val(());
          wz2562.ascend((&p2563).len());
          wz2562.join_map_into(b1.clone());
        }
        let s2564 = r214(rt, d2559 + 1, a1, a2, &p2560, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2561);
        wz2557.join_map_into(s2564);
        b0.ascend_byte();
      }
      for h2565 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2565);
        let s2566 = r198(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2557.join_map_into(s2566);
        b0.ascend_byte();
      }
    }
    let res2567 = s2556;
    rt.leave();
    res2567
}

fn r199(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2571 = b0.path().len();
    rt.enter();
    let mut s2568 = zp::Space::new();
    {
      let mut wz2569 = s2568.write_zipper();
      for h2570 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2570);
        let p2572 = zp::cat_path(&b0.path()[n0..d2571], b"\x00");
        let p2575 = zp::cat_path(b"\x0c\x02\x01\x00", &p2572);
        let mut s2573 = zp::Space::new();
        {
          let mut wz2574 = s2573.write_zipper();
          wz2574.descend_to(&p2575);
          wz2574.set_val(());
          wz2574.ascend((&p2575).len());
          wz2574.join_map_into(b1.clone());
        }
        let s2576 = r215(rt, d2571 + 1, a1, a2, &p2572, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, &s2573);
        wz2569.join_map_into(s2576);
        b0.ascend_byte();
      }
      for h2577 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2577);
        let s2578 = r199(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, &mut *b0, b1);
        wz2569.join_map_into(s2578);
        b0.ascend_byte();
      }
    }
    let res2579 = s2568;
    rt.leave();
    res2579
}

fn r200(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2583 = b0.path().len();
    rt.enter();
    let mut s2580 = zp::Space::new();
    {
      let mut wz2581 = s2580.write_zipper();
      for h2582 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2582);
        let p2584 = zp::cat_path(&b0.path()[n0..d2583], b"\x00");
        let p2587 = zp::cat_path(b"\x0c\x02\x03\x00", &p2584);
        let mut s2585 = zp::Space::new();
        {
          let mut wz2586 = s2585.write_zipper();
          wz2586.descend_to(&p2587);
          wz2586.set_val(());
          wz2586.ascend((&p2587).len());
          wz2586.join_map_into(b1.clone());
        }
        let s2588 = r216(rt, d2583 + 1, a1, a2, a3, &p2584, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2585);
        wz2581.join_map_into(s2588);
        b0.ascend_byte();
      }
      for h2589 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2589);
        let s2590 = r200(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2581.join_map_into(s2590);
        b0.ascend_byte();
      }
    }
    let res2591 = s2580;
    rt.leave();
    res2591
}

fn r201(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2595 = b0.path().len();
    rt.enter();
    let mut s2592 = zp::Space::new();
    {
      let mut wz2593 = s2592.write_zipper();
      for h2594 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2594);
        let p2596 = zp::cat_path(&b0.path()[n0..d2595], b"\x00");
        let p2599 = zp::cat_path(b"\x0c\x02\x03\x00", &p2596);
        let mut s2597 = zp::Space::new();
        {
          let mut wz2598 = s2597.write_zipper();
          wz2598.descend_to(&p2599);
          wz2598.set_val(());
          wz2598.ascend((&p2599).len());
          wz2598.join_map_into(b1.clone());
        }
        let s2600 = r217(rt, d2595 + 1, a1, a2, a3, &p2596, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2597);
        wz2593.join_map_into(s2600);
        b0.ascend_byte();
      }
      for h2601 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2601);
        let s2602 = r201(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2593.join_map_into(s2602);
        b0.ascend_byte();
      }
    }
    let res2603 = s2592;
    rt.leave();
    res2603
}

fn r202(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2607 = b0.path().len();
    rt.enter();
    let mut s2604 = zp::Space::new();
    {
      let mut wz2605 = s2604.write_zipper();
      for h2606 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2606);
        let p2608 = zp::cat_path(&b0.path()[n0..d2607], b"\x00");
        let p2611 = zp::cat_path(b"\x0c\x02\x03\x00", &p2608);
        let mut s2609 = zp::Space::new();
        {
          let mut wz2610 = s2609.write_zipper();
          wz2610.descend_to(&p2611);
          wz2610.set_val(());
          wz2610.ascend((&p2611).len());
          wz2610.join_map_into(b1.clone());
        }
        let s2612 = r218(rt, d2607 + 1, a1, a2, a3, &p2608, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2609);
        wz2605.join_map_into(s2612);
        b0.ascend_byte();
      }
      for h2613 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2613);
        let s2614 = r202(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2605.join_map_into(s2614);
        b0.ascend_byte();
      }
    }
    let res2615 = s2604;
    rt.leave();
    res2615
}

fn r203(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2619 = b0.path().len();
    rt.enter();
    let mut s2616 = zp::Space::new();
    {
      let mut wz2617 = s2616.write_zipper();
      for h2618 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2618);
        let p2620 = zp::cat_path(&b0.path()[n0..d2619], b"\x00");
        let p2623 = zp::cat_path(b"\x0c\x02\x03\x00", &p2620);
        let mut s2621 = zp::Space::new();
        {
          let mut wz2622 = s2621.write_zipper();
          wz2622.descend_to(&p2623);
          wz2622.set_val(());
          wz2622.ascend((&p2623).len());
          wz2622.join_map_into(b1.clone());
        }
        let s2624 = r219(rt, d2619 + 1, a1, a2, a3, &p2620, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2621);
        wz2617.join_map_into(s2624);
        b0.ascend_byte();
      }
      for h2625 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2625);
        let s2626 = r203(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2617.join_map_into(s2626);
        b0.ascend_byte();
      }
    }
    let res2627 = s2616;
    rt.leave();
    res2627
}

fn r204(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2631 = b0.path().len();
    rt.enter();
    let mut s2628 = zp::Space::new();
    {
      let mut wz2629 = s2628.write_zipper();
      for h2630 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2630);
        let p2632 = zp::cat_path(&b0.path()[n0..d2631], b"\x00");
        let p2635 = zp::cat_path(b"\x0c\x02\x03\x00", &p2632);
        let mut s2633 = zp::Space::new();
        {
          let mut wz2634 = s2633.write_zipper();
          wz2634.descend_to(&p2635);
          wz2634.set_val(());
          wz2634.ascend((&p2635).len());
          wz2634.join_map_into(b1.clone());
        }
        let s2636 = r220(rt, d2631 + 1, a1, a2, a3, &p2632, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2633);
        wz2629.join_map_into(s2636);
        b0.ascend_byte();
      }
      for h2637 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2637);
        let s2638 = r204(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2629.join_map_into(s2638);
        b0.ascend_byte();
      }
    }
    let res2639 = s2628;
    rt.leave();
    res2639
}

fn r205(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2643 = b0.path().len();
    rt.enter();
    let mut s2640 = zp::Space::new();
    {
      let mut wz2641 = s2640.write_zipper();
      for h2642 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2642);
        let p2644 = zp::cat_path(&b0.path()[n0..d2643], b"\x00");
        let p2647 = zp::cat_path(b"\x0c\x02\x03\x00", &p2644);
        let mut s2645 = zp::Space::new();
        {
          let mut wz2646 = s2645.write_zipper();
          wz2646.descend_to(&p2647);
          wz2646.set_val(());
          wz2646.ascend((&p2647).len());
          wz2646.join_map_into(b1.clone());
        }
        let s2648 = r221(rt, d2643 + 1, a1, a2, a3, &p2644, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2645);
        wz2641.join_map_into(s2648);
        b0.ascend_byte();
      }
      for h2649 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2649);
        let s2650 = r205(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2641.join_map_into(s2650);
        b0.ascend_byte();
      }
    }
    let res2651 = s2640;
    rt.leave();
    res2651
}

fn r206(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2655 = b0.path().len();
    rt.enter();
    let mut s2652 = zp::Space::new();
    {
      let mut wz2653 = s2652.write_zipper();
      for h2654 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2654);
        let p2656 = zp::cat_path(&b0.path()[n0..d2655], b"\x00");
        let p2659 = zp::cat_path(b"\x0c\x02\x03\x00", &p2656);
        let mut s2657 = zp::Space::new();
        {
          let mut wz2658 = s2657.write_zipper();
          wz2658.descend_to(&p2659);
          wz2658.set_val(());
          wz2658.ascend((&p2659).len());
          wz2658.join_map_into(b1.clone());
        }
        let s2660 = r222(rt, d2655 + 1, a1, a2, a3, &p2656, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2657);
        wz2653.join_map_into(s2660);
        b0.ascend_byte();
      }
      for h2661 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2661);
        let s2662 = r206(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2653.join_map_into(s2662);
        b0.ascend_byte();
      }
    }
    let res2663 = s2652;
    rt.leave();
    res2663
}

fn r207(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2667 = b0.path().len();
    rt.enter();
    let mut s2664 = zp::Space::new();
    {
      let mut wz2665 = s2664.write_zipper();
      for h2666 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2666);
        let p2668 = zp::cat_path(&b0.path()[n0..d2667], b"\x00");
        let p2671 = zp::cat_path(b"\x0c\x02\x03\x00", &p2668);
        let mut s2669 = zp::Space::new();
        {
          let mut wz2670 = s2669.write_zipper();
          wz2670.descend_to(&p2671);
          wz2670.set_val(());
          wz2670.ascend((&p2671).len());
          wz2670.join_map_into(b1.clone());
        }
        let s2672 = r223(rt, d2667 + 1, a1, a2, a3, &p2668, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2669);
        wz2665.join_map_into(s2672);
        b0.ascend_byte();
      }
      for h2673 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2673);
        let s2674 = r207(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2665.join_map_into(s2674);
        b0.ascend_byte();
      }
    }
    let res2675 = s2664;
    rt.leave();
    res2675
}

fn r208(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2679 = b0.path().len();
    rt.enter();
    let mut s2676 = zp::Space::new();
    {
      let mut wz2677 = s2676.write_zipper();
      for h2678 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2678);
        let p2680 = zp::cat_path(&b0.path()[n0..d2679], b"\x00");
        let p2683 = zp::cat_path(b"\x0c\x02\x03\x00", &p2680);
        let mut s2681 = zp::Space::new();
        {
          let mut wz2682 = s2681.write_zipper();
          wz2682.descend_to(&p2683);
          wz2682.set_val(());
          wz2682.ascend((&p2683).len());
          wz2682.join_map_into(b1.clone());
        }
        let s2684 = r224(rt, d2679 + 1, a1, a2, a3, &p2680, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2681);
        wz2677.join_map_into(s2684);
        b0.ascend_byte();
      }
      for h2685 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2685);
        let s2686 = r208(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2677.join_map_into(s2686);
        b0.ascend_byte();
      }
    }
    let res2687 = s2676;
    rt.leave();
    res2687
}

fn r209(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2691 = b0.path().len();
    rt.enter();
    let mut s2688 = zp::Space::new();
    {
      let mut wz2689 = s2688.write_zipper();
      for h2690 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2690);
        let p2692 = zp::cat_path(&b0.path()[n0..d2691], b"\x00");
        let p2695 = zp::cat_path(b"\x0c\x02\x03\x00", &p2692);
        let mut s2693 = zp::Space::new();
        {
          let mut wz2694 = s2693.write_zipper();
          wz2694.descend_to(&p2695);
          wz2694.set_val(());
          wz2694.ascend((&p2695).len());
          wz2694.join_map_into(b1.clone());
        }
        let s2696 = r225(rt, d2691 + 1, a1, a2, a3, &p2692, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2693);
        wz2689.join_map_into(s2696);
        b0.ascend_byte();
      }
      for h2697 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2697);
        let s2698 = r209(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2689.join_map_into(s2698);
        b0.ascend_byte();
      }
    }
    let res2699 = s2688;
    rt.leave();
    res2699
}

fn r210(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2703 = b0.path().len();
    rt.enter();
    let mut s2700 = zp::Space::new();
    {
      let mut wz2701 = s2700.write_zipper();
      for h2702 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2702);
        let p2704 = zp::cat_path(&b0.path()[n0..d2703], b"\x00");
        let p2707 = zp::cat_path(b"\x0c\x02\x03\x00", &p2704);
        let mut s2705 = zp::Space::new();
        {
          let mut wz2706 = s2705.write_zipper();
          wz2706.descend_to(&p2707);
          wz2706.set_val(());
          wz2706.ascend((&p2707).len());
          wz2706.join_map_into(b1.clone());
        }
        let s2708 = r226(rt, d2703 + 1, a1, a2, a3, &p2704, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2705);
        wz2701.join_map_into(s2708);
        b0.ascend_byte();
      }
      for h2709 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2709);
        let s2710 = r210(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2701.join_map_into(s2710);
        b0.ascend_byte();
      }
    }
    let res2711 = s2700;
    rt.leave();
    res2711
}

fn r211(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2715 = b0.path().len();
    rt.enter();
    let mut s2712 = zp::Space::new();
    {
      let mut wz2713 = s2712.write_zipper();
      for h2714 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2714);
        let p2716 = zp::cat_path(&b0.path()[n0..d2715], b"\x00");
        let p2719 = zp::cat_path(b"\x0c\x02\x03\x00", &p2716);
        let mut s2717 = zp::Space::new();
        {
          let mut wz2718 = s2717.write_zipper();
          wz2718.descend_to(&p2719);
          wz2718.set_val(());
          wz2718.ascend((&p2719).len());
          wz2718.join_map_into(b1.clone());
        }
        let s2720 = r227(rt, d2715 + 1, a1, a2, a3, &p2716, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2717);
        wz2713.join_map_into(s2720);
        b0.ascend_byte();
      }
      for h2721 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2721);
        let s2722 = r211(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2713.join_map_into(s2722);
        b0.ascend_byte();
      }
    }
    let res2723 = s2712;
    rt.leave();
    res2723
}

fn r212(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2727 = b0.path().len();
    rt.enter();
    let mut s2724 = zp::Space::new();
    {
      let mut wz2725 = s2724.write_zipper();
      for h2726 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2726);
        let p2728 = zp::cat_path(&b0.path()[n0..d2727], b"\x00");
        let p2731 = zp::cat_path(b"\x0c\x02\x02\x00", &p2728);
        let mut s2729 = zp::Space::new();
        {
          let mut wz2730 = s2729.write_zipper();
          wz2730.descend_to(&p2731);
          wz2730.set_val(());
          wz2730.ascend((&p2731).len());
          wz2730.join_map_into(b1.clone());
        }
        let s2732 = r228(rt, d2727 + 1, a1, a2, a3, &p2728, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2729);
        wz2725.join_map_into(s2732);
        b0.ascend_byte();
      }
      for h2733 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2733);
        let s2734 = r212(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2725.join_map_into(s2734);
        b0.ascend_byte();
      }
    }
    let res2735 = s2724;
    rt.leave();
    res2735
}

fn r213(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2739 = b0.path().len();
    rt.enter();
    let mut s2736 = zp::Space::new();
    {
      let mut wz2737 = s2736.write_zipper();
      for h2738 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2738);
        let p2740 = zp::cat_path(&b0.path()[n0..d2739], b"\x00");
        let p2743 = zp::cat_path(b"\x0c\x02\x02\x00", &p2740);
        let mut s2741 = zp::Space::new();
        {
          let mut wz2742 = s2741.write_zipper();
          wz2742.descend_to(&p2743);
          wz2742.set_val(());
          wz2742.ascend((&p2743).len());
          wz2742.join_map_into(b1.clone());
        }
        let s2744 = r229(rt, d2739 + 1, a1, a2, a3, &p2740, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2741);
        wz2737.join_map_into(s2744);
        b0.ascend_byte();
      }
      for h2745 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2745);
        let s2746 = r213(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2737.join_map_into(s2746);
        b0.ascend_byte();
      }
    }
    let res2747 = s2736;
    rt.leave();
    res2747
}

fn r214(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2751 = b0.path().len();
    rt.enter();
    let mut s2748 = zp::Space::new();
    {
      let mut wz2749 = s2748.write_zipper();
      for h2750 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2750);
        let p2752 = zp::cat_path(&b0.path()[n0..d2751], b"\x00");
        let p2755 = zp::cat_path(b"\x0c\x02\x02\x00", &p2752);
        let mut s2753 = zp::Space::new();
        {
          let mut wz2754 = s2753.write_zipper();
          wz2754.descend_to(&p2755);
          wz2754.set_val(());
          wz2754.ascend((&p2755).len());
          wz2754.join_map_into(b1.clone());
        }
        let s2756 = r230(rt, d2751 + 1, a1, a2, a3, &p2752, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2753);
        wz2749.join_map_into(s2756);
        b0.ascend_byte();
      }
      for h2757 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2757);
        let s2758 = r214(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2749.join_map_into(s2758);
        b0.ascend_byte();
      }
    }
    let res2759 = s2748;
    rt.leave();
    res2759
}

fn r215(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2763 = b0.path().len();
    rt.enter();
    let mut s2760 = zp::Space::new();
    {
      let mut wz2761 = s2760.write_zipper();
      for h2762 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2762);
        let p2764 = zp::cat_path(&b0.path()[n0..d2763], b"\x00");
        let p2767 = zp::cat_path(b"\x0c\x02\x02\x00", &p2764);
        let mut s2765 = zp::Space::new();
        {
          let mut wz2766 = s2765.write_zipper();
          wz2766.descend_to(&p2767);
          wz2766.set_val(());
          wz2766.ascend((&p2767).len());
          wz2766.join_map_into(b1.clone());
        }
        let s2768 = r231(rt, d2763 + 1, a1, a2, a3, &p2764, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, &s2765);
        wz2761.join_map_into(s2768);
        b0.ascend_byte();
      }
      for h2769 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2769);
        let s2770 = r215(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, &mut *b0, b1);
        wz2761.join_map_into(s2770);
        b0.ascend_byte();
      }
    }
    let res2771 = s2760;
    rt.leave();
    res2771
}

fn r216(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2775 = b0.path().len();
    rt.enter();
    let mut s2772 = zp::Space::new();
    {
      let mut wz2773 = s2772.write_zipper();
      for h2774 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2774);
        let p2776 = zp::cat_path(&b0.path()[n0..d2775], b"\x00");
        let p2779 = zp::cat_path(b"\x0c\x02\x04\x00", &p2776);
        let mut s2777 = zp::Space::new();
        {
          let mut wz2778 = s2777.write_zipper();
          wz2778.descend_to(&p2779);
          wz2778.set_val(());
          wz2778.ascend((&p2779).len());
          wz2778.join_map_into(b1.clone());
        }
        let s2780 = r232(rt, d2775 + 1, a1, a2, a3, a4, &p2776, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2777);
        wz2773.join_map_into(s2780);
        b0.ascend_byte();
      }
      for h2781 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2781);
        let s2782 = r216(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2773.join_map_into(s2782);
        b0.ascend_byte();
      }
    }
    let res2783 = s2772;
    rt.leave();
    res2783
}

fn r217(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2787 = b0.path().len();
    rt.enter();
    let mut s2784 = zp::Space::new();
    {
      let mut wz2785 = s2784.write_zipper();
      for h2786 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2786);
        let p2788 = zp::cat_path(&b0.path()[n0..d2787], b"\x00");
        let p2791 = zp::cat_path(b"\x0c\x02\x04\x00", &p2788);
        let mut s2789 = zp::Space::new();
        {
          let mut wz2790 = s2789.write_zipper();
          wz2790.descend_to(&p2791);
          wz2790.set_val(());
          wz2790.ascend((&p2791).len());
          wz2790.join_map_into(b1.clone());
        }
        let s2792 = r233(rt, d2787 + 1, a1, a2, a3, a4, &p2788, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2789);
        wz2785.join_map_into(s2792);
        b0.ascend_byte();
      }
      for h2793 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2793);
        let s2794 = r217(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2785.join_map_into(s2794);
        b0.ascend_byte();
      }
    }
    let res2795 = s2784;
    rt.leave();
    res2795
}

fn r218(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2799 = b0.path().len();
    rt.enter();
    let mut s2796 = zp::Space::new();
    {
      let mut wz2797 = s2796.write_zipper();
      for h2798 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2798);
        let p2800 = zp::cat_path(&b0.path()[n0..d2799], b"\x00");
        let p2803 = zp::cat_path(b"\x0c\x02\x04\x00", &p2800);
        let mut s2801 = zp::Space::new();
        {
          let mut wz2802 = s2801.write_zipper();
          wz2802.descend_to(&p2803);
          wz2802.set_val(());
          wz2802.ascend((&p2803).len());
          wz2802.join_map_into(b1.clone());
        }
        let s2804 = r234(rt, d2799 + 1, a1, a2, a3, a4, &p2800, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2801);
        wz2797.join_map_into(s2804);
        b0.ascend_byte();
      }
      for h2805 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2805);
        let s2806 = r218(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2797.join_map_into(s2806);
        b0.ascend_byte();
      }
    }
    let res2807 = s2796;
    rt.leave();
    res2807
}

fn r219(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2811 = b0.path().len();
    rt.enter();
    let mut s2808 = zp::Space::new();
    {
      let mut wz2809 = s2808.write_zipper();
      for h2810 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2810);
        let p2812 = zp::cat_path(&b0.path()[n0..d2811], b"\x00");
        let p2815 = zp::cat_path(b"\x0c\x02\x04\x00", &p2812);
        let mut s2813 = zp::Space::new();
        {
          let mut wz2814 = s2813.write_zipper();
          wz2814.descend_to(&p2815);
          wz2814.set_val(());
          wz2814.ascend((&p2815).len());
          wz2814.join_map_into(b1.clone());
        }
        let s2816 = r235(rt, d2811 + 1, a1, a2, a3, a4, &p2812, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2813);
        wz2809.join_map_into(s2816);
        b0.ascend_byte();
      }
      for h2817 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2817);
        let s2818 = r219(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2809.join_map_into(s2818);
        b0.ascend_byte();
      }
    }
    let res2819 = s2808;
    rt.leave();
    res2819
}

fn r220(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2823 = b0.path().len();
    rt.enter();
    let mut s2820 = zp::Space::new();
    {
      let mut wz2821 = s2820.write_zipper();
      for h2822 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2822);
        let p2824 = zp::cat_path(&b0.path()[n0..d2823], b"\x00");
        let p2827 = zp::cat_path(b"\x0c\x02\x04\x00", &p2824);
        let mut s2825 = zp::Space::new();
        {
          let mut wz2826 = s2825.write_zipper();
          wz2826.descend_to(&p2827);
          wz2826.set_val(());
          wz2826.ascend((&p2827).len());
          wz2826.join_map_into(b1.clone());
        }
        let s2828 = r236(rt, d2823 + 1, a1, a2, a3, a4, &p2824, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2825);
        wz2821.join_map_into(s2828);
        b0.ascend_byte();
      }
      for h2829 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2829);
        let s2830 = r220(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2821.join_map_into(s2830);
        b0.ascend_byte();
      }
    }
    let res2831 = s2820;
    rt.leave();
    res2831
}

fn r221(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2835 = b0.path().len();
    rt.enter();
    let mut s2832 = zp::Space::new();
    {
      let mut wz2833 = s2832.write_zipper();
      for h2834 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2834);
        let p2836 = zp::cat_path(&b0.path()[n0..d2835], b"\x00");
        let p2839 = zp::cat_path(b"\x0c\x02\x04\x00", &p2836);
        let mut s2837 = zp::Space::new();
        {
          let mut wz2838 = s2837.write_zipper();
          wz2838.descend_to(&p2839);
          wz2838.set_val(());
          wz2838.ascend((&p2839).len());
          wz2838.join_map_into(b1.clone());
        }
        let s2840 = r237(rt, d2835 + 1, a1, a2, a3, a4, &p2836, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2837);
        wz2833.join_map_into(s2840);
        b0.ascend_byte();
      }
      for h2841 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2841);
        let s2842 = r221(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2833.join_map_into(s2842);
        b0.ascend_byte();
      }
    }
    let res2843 = s2832;
    rt.leave();
    res2843
}

fn r222(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2847 = b0.path().len();
    rt.enter();
    let mut s2844 = zp::Space::new();
    {
      let mut wz2845 = s2844.write_zipper();
      for h2846 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2846);
        let p2848 = zp::cat_path(&b0.path()[n0..d2847], b"\x00");
        let p2851 = zp::cat_path(b"\x0c\x02\x04\x00", &p2848);
        let mut s2849 = zp::Space::new();
        {
          let mut wz2850 = s2849.write_zipper();
          wz2850.descend_to(&p2851);
          wz2850.set_val(());
          wz2850.ascend((&p2851).len());
          wz2850.join_map_into(b1.clone());
        }
        let s2852 = r238(rt, d2847 + 1, a1, a2, a3, a4, &p2848, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2849);
        wz2845.join_map_into(s2852);
        b0.ascend_byte();
      }
      for h2853 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2853);
        let s2854 = r222(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2845.join_map_into(s2854);
        b0.ascend_byte();
      }
    }
    let res2855 = s2844;
    rt.leave();
    res2855
}

fn r223(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2859 = b0.path().len();
    rt.enter();
    let mut s2856 = zp::Space::new();
    {
      let mut wz2857 = s2856.write_zipper();
      for h2858 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2858);
        let p2860 = zp::cat_path(&b0.path()[n0..d2859], b"\x00");
        let p2863 = zp::cat_path(b"\x0c\x02\x04\x00", &p2860);
        let mut s2861 = zp::Space::new();
        {
          let mut wz2862 = s2861.write_zipper();
          wz2862.descend_to(&p2863);
          wz2862.set_val(());
          wz2862.ascend((&p2863).len());
          wz2862.join_map_into(b1.clone());
        }
        let s2864 = r239(rt, d2859 + 1, a1, a2, a3, a4, &p2860, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2861);
        wz2857.join_map_into(s2864);
        b0.ascend_byte();
      }
      for h2865 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2865);
        let s2866 = r223(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2857.join_map_into(s2866);
        b0.ascend_byte();
      }
    }
    let res2867 = s2856;
    rt.leave();
    res2867
}

fn r224(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2871 = b0.path().len();
    rt.enter();
    let mut s2868 = zp::Space::new();
    {
      let mut wz2869 = s2868.write_zipper();
      for h2870 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2870);
        let p2872 = zp::cat_path(&b0.path()[n0..d2871], b"\x00");
        let p2875 = zp::cat_path(b"\x0c\x02\x04\x00", &p2872);
        let mut s2873 = zp::Space::new();
        {
          let mut wz2874 = s2873.write_zipper();
          wz2874.descend_to(&p2875);
          wz2874.set_val(());
          wz2874.ascend((&p2875).len());
          wz2874.join_map_into(b1.clone());
        }
        let s2876 = r240(rt, d2871 + 1, a1, a2, a3, a4, &p2872, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2873);
        wz2869.join_map_into(s2876);
        b0.ascend_byte();
      }
      for h2877 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2877);
        let s2878 = r224(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2869.join_map_into(s2878);
        b0.ascend_byte();
      }
    }
    let res2879 = s2868;
    rt.leave();
    res2879
}

fn r225(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2883 = b0.path().len();
    rt.enter();
    let mut s2880 = zp::Space::new();
    {
      let mut wz2881 = s2880.write_zipper();
      for h2882 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2882);
        let p2884 = zp::cat_path(&b0.path()[n0..d2883], b"\x00");
        let p2887 = zp::cat_path(b"\x0c\x02\x04\x00", &p2884);
        let mut s2885 = zp::Space::new();
        {
          let mut wz2886 = s2885.write_zipper();
          wz2886.descend_to(&p2887);
          wz2886.set_val(());
          wz2886.ascend((&p2887).len());
          wz2886.join_map_into(b1.clone());
        }
        let s2888 = r241(rt, d2883 + 1, a1, a2, a3, a4, &p2884, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2885);
        wz2881.join_map_into(s2888);
        b0.ascend_byte();
      }
      for h2889 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2889);
        let s2890 = r225(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2881.join_map_into(s2890);
        b0.ascend_byte();
      }
    }
    let res2891 = s2880;
    rt.leave();
    res2891
}

fn r226(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2895 = b0.path().len();
    rt.enter();
    let mut s2892 = zp::Space::new();
    {
      let mut wz2893 = s2892.write_zipper();
      for h2894 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2894);
        let p2896 = zp::cat_path(&b0.path()[n0..d2895], b"\x00");
        let p2899 = zp::cat_path(b"\x0c\x02\x04\x00", &p2896);
        let mut s2897 = zp::Space::new();
        {
          let mut wz2898 = s2897.write_zipper();
          wz2898.descend_to(&p2899);
          wz2898.set_val(());
          wz2898.ascend((&p2899).len());
          wz2898.join_map_into(b1.clone());
        }
        let s2900 = r242(rt, d2895 + 1, a1, a2, a3, a4, &p2896, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2897);
        wz2893.join_map_into(s2900);
        b0.ascend_byte();
      }
      for h2901 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2901);
        let s2902 = r226(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2893.join_map_into(s2902);
        b0.ascend_byte();
      }
    }
    let res2903 = s2892;
    rt.leave();
    res2903
}

fn r227(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2907 = b0.path().len();
    rt.enter();
    let mut s2904 = zp::Space::new();
    {
      let mut wz2905 = s2904.write_zipper();
      for h2906 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2906);
        let p2908 = zp::cat_path(&b0.path()[n0..d2907], b"\x00");
        let p2911 = zp::cat_path(b"\x0c\x02\x04\x00", &p2908);
        let mut s2909 = zp::Space::new();
        {
          let mut wz2910 = s2909.write_zipper();
          wz2910.descend_to(&p2911);
          wz2910.set_val(());
          wz2910.ascend((&p2911).len());
          wz2910.join_map_into(b1.clone());
        }
        let s2912 = r243(rt, d2907 + 1, a1, a2, a3, a4, &p2908, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2909);
        wz2905.join_map_into(s2912);
        b0.ascend_byte();
      }
      for h2913 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2913);
        let s2914 = r227(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2905.join_map_into(s2914);
        b0.ascend_byte();
      }
    }
    let res2915 = s2904;
    rt.leave();
    res2915
}

fn r228(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2919 = b0.path().len();
    rt.enter();
    let mut s2916 = zp::Space::new();
    {
      let mut wz2917 = s2916.write_zipper();
      for h2918 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2918);
        let p2920 = zp::cat_path(&b0.path()[n0..d2919], b"\x00");
        let p2923 = zp::cat_path(b"\x0c\x02\x04\x00", &p2920);
        let mut s2921 = zp::Space::new();
        {
          let mut wz2922 = s2921.write_zipper();
          wz2922.descend_to(&p2923);
          wz2922.set_val(());
          wz2922.ascend((&p2923).len());
          wz2922.join_map_into(b1.clone());
        }
        let s2924 = r244(rt, d2919 + 1, a1, a2, a3, a4, &p2920, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2921);
        wz2917.join_map_into(s2924);
        b0.ascend_byte();
      }
      for h2925 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2925);
        let s2926 = r228(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2917.join_map_into(s2926);
        b0.ascend_byte();
      }
    }
    let res2927 = s2916;
    rt.leave();
    res2927
}

fn r229(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2931 = b0.path().len();
    rt.enter();
    let mut s2928 = zp::Space::new();
    {
      let mut wz2929 = s2928.write_zipper();
      for h2930 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2930);
        let p2932 = zp::cat_path(&b0.path()[n0..d2931], b"\x00");
        let p2935 = zp::cat_path(b"\x0c\x02\x03\x00", &p2932);
        let mut s2933 = zp::Space::new();
        {
          let mut wz2934 = s2933.write_zipper();
          wz2934.descend_to(&p2935);
          wz2934.set_val(());
          wz2934.ascend((&p2935).len());
          wz2934.join_map_into(b1.clone());
        }
        let s2936 = r245(rt, d2931 + 1, a1, a2, a3, a4, &p2932, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2933);
        wz2929.join_map_into(s2936);
        b0.ascend_byte();
      }
      for h2937 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2937);
        let s2938 = r229(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2929.join_map_into(s2938);
        b0.ascend_byte();
      }
    }
    let res2939 = s2928;
    rt.leave();
    res2939
}

fn r230(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2943 = b0.path().len();
    rt.enter();
    let mut s2940 = zp::Space::new();
    {
      let mut wz2941 = s2940.write_zipper();
      for h2942 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2942);
        let p2944 = zp::cat_path(&b0.path()[n0..d2943], b"\x00");
        let p2947 = zp::cat_path(b"\x0c\x02\x03\x00", &p2944);
        let mut s2945 = zp::Space::new();
        {
          let mut wz2946 = s2945.write_zipper();
          wz2946.descend_to(&p2947);
          wz2946.set_val(());
          wz2946.ascend((&p2947).len());
          wz2946.join_map_into(b1.clone());
        }
        let s2948 = r246(rt, d2943 + 1, a1, a2, a3, a4, &p2944, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2945);
        wz2941.join_map_into(s2948);
        b0.ascend_byte();
      }
      for h2949 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2949);
        let s2950 = r230(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2941.join_map_into(s2950);
        b0.ascend_byte();
      }
    }
    let res2951 = s2940;
    rt.leave();
    res2951
}

fn r231(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2955 = b0.path().len();
    rt.enter();
    let mut s2952 = zp::Space::new();
    {
      let mut wz2953 = s2952.write_zipper();
      for h2954 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2954);
        let p2956 = zp::cat_path(&b0.path()[n0..d2955], b"\x00");
        let p2959 = zp::cat_path(b"\x0c\x02\x03\x00", &p2956);
        let mut s2957 = zp::Space::new();
        {
          let mut wz2958 = s2957.write_zipper();
          wz2958.descend_to(&p2959);
          wz2958.set_val(());
          wz2958.ascend((&p2959).len());
          wz2958.join_map_into(b1.clone());
        }
        let s2960 = r247(rt, d2955 + 1, a1, a2, a3, a4, &p2956, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, &s2957);
        wz2953.join_map_into(s2960);
        b0.ascend_byte();
      }
      for h2961 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2961);
        let s2962 = r231(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, &mut *b0, b1);
        wz2953.join_map_into(s2962);
        b0.ascend_byte();
      }
    }
    let res2963 = s2952;
    rt.leave();
    res2963
}

fn r232(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2967 = b0.path().len();
    rt.enter();
    let mut s2964 = zp::Space::new();
    {
      let mut wz2965 = s2964.write_zipper();
      for h2966 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2966);
        let s2968 = r248(rt, d2967 + 1, &mut *b0);
        wz2965.join_map_into(s2968);
        if !(b0.child_mask()).is_empty_mask() {
          let p2969 = zp::cat_path(&b0.path()[n0..d2967], b"\x00");
          let p2970 = zp::cat_path(b"\x0c\x02\x05\x00", &p2969);
          wz2965.descend_to(&p2970);
          wz2965.set_val(());
          wz2965.ascend((&p2970).len());
          wz2965.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h2971 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2971);
        let s2972 = r232(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz2965.join_map_into(s2972);
        b0.ascend_byte();
      }
    }
    let res2973 = s2964;
    rt.leave();
    res2973
}

fn r233(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2977 = b0.path().len();
    rt.enter();
    let mut s2974 = zp::Space::new();
    {
      let mut wz2975 = s2974.write_zipper();
      for h2976 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2976);
        let s2978 = r248(rt, d2977 + 1, &mut *b0);
        wz2975.join_map_into(s2978);
        if !(b0.child_mask()).is_empty_mask() {
          let p2979 = zp::cat_path(&b0.path()[n0..d2977], b"\x00");
          let p2980 = zp::cat_path(b"\x0c\x02\x05\x00", &p2979);
          wz2975.descend_to(&p2980);
          wz2975.set_val(());
          wz2975.ascend((&p2980).len());
          wz2975.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h2981 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2981);
        let s2982 = r233(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz2975.join_map_into(s2982);
        b0.ascend_byte();
      }
    }
    let res2983 = s2974;
    rt.leave();
    res2983
}

fn r234(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2987 = b0.path().len();
    rt.enter();
    let mut s2984 = zp::Space::new();
    {
      let mut wz2985 = s2984.write_zipper();
      for h2986 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2986);
        let s2988 = r248(rt, d2987 + 1, &mut *b0);
        wz2985.join_map_into(s2988);
        if !(b0.child_mask()).is_empty_mask() {
          let p2989 = zp::cat_path(&b0.path()[n0..d2987], b"\x00");
          let p2990 = zp::cat_path(b"\x0c\x02\x05\x00", &p2989);
          wz2985.descend_to(&p2990);
          wz2985.set_val(());
          wz2985.ascend((&p2990).len());
          wz2985.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h2991 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h2991);
        let s2992 = r234(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz2985.join_map_into(s2992);
        b0.ascend_byte();
      }
    }
    let res2993 = s2984;
    rt.leave();
    res2993
}

fn r235(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d2997 = b0.path().len();
    rt.enter();
    let mut s2994 = zp::Space::new();
    {
      let mut wz2995 = s2994.write_zipper();
      for h2996 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h2996);
        let s2998 = r248(rt, d2997 + 1, &mut *b0);
        wz2995.join_map_into(s2998);
        if !(b0.child_mask()).is_empty_mask() {
          let p2999 = zp::cat_path(&b0.path()[n0..d2997], b"\x00");
          let p3000 = zp::cat_path(b"\x0c\x02\x05\x00", &p2999);
          wz2995.descend_to(&p3000);
          wz2995.set_val(());
          wz2995.ascend((&p3000).len());
          wz2995.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3001 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3001);
        let s3002 = r235(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz2995.join_map_into(s3002);
        b0.ascend_byte();
      }
    }
    let res3003 = s2994;
    rt.leave();
    res3003
}

fn r236(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3007 = b0.path().len();
    rt.enter();
    let mut s3004 = zp::Space::new();
    {
      let mut wz3005 = s3004.write_zipper();
      for h3006 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3006);
        let s3008 = r248(rt, d3007 + 1, &mut *b0);
        wz3005.join_map_into(s3008);
        if !(b0.child_mask()).is_empty_mask() {
          let p3009 = zp::cat_path(&b0.path()[n0..d3007], b"\x00");
          let p3010 = zp::cat_path(b"\x0c\x02\x05\x00", &p3009);
          wz3005.descend_to(&p3010);
          wz3005.set_val(());
          wz3005.ascend((&p3010).len());
          wz3005.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3011 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3011);
        let s3012 = r236(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3005.join_map_into(s3012);
        b0.ascend_byte();
      }
    }
    let res3013 = s3004;
    rt.leave();
    res3013
}

fn r237(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3017 = b0.path().len();
    rt.enter();
    let mut s3014 = zp::Space::new();
    {
      let mut wz3015 = s3014.write_zipper();
      for h3016 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3016);
        let s3018 = r248(rt, d3017 + 1, &mut *b0);
        wz3015.join_map_into(s3018);
        if !(b0.child_mask()).is_empty_mask() {
          let p3019 = zp::cat_path(&b0.path()[n0..d3017], b"\x00");
          let p3020 = zp::cat_path(b"\x0c\x02\x05\x00", &p3019);
          wz3015.descend_to(&p3020);
          wz3015.set_val(());
          wz3015.ascend((&p3020).len());
          wz3015.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3021 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3021);
        let s3022 = r237(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3015.join_map_into(s3022);
        b0.ascend_byte();
      }
    }
    let res3023 = s3014;
    rt.leave();
    res3023
}

fn r238(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3027 = b0.path().len();
    rt.enter();
    let mut s3024 = zp::Space::new();
    {
      let mut wz3025 = s3024.write_zipper();
      for h3026 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3026);
        let s3028 = r248(rt, d3027 + 1, &mut *b0);
        wz3025.join_map_into(s3028);
        if !(b0.child_mask()).is_empty_mask() {
          let p3029 = zp::cat_path(&b0.path()[n0..d3027], b"\x00");
          let p3030 = zp::cat_path(b"\x0c\x02\x05\x00", &p3029);
          wz3025.descend_to(&p3030);
          wz3025.set_val(());
          wz3025.ascend((&p3030).len());
          wz3025.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3031 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3031);
        let s3032 = r238(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3025.join_map_into(s3032);
        b0.ascend_byte();
      }
    }
    let res3033 = s3024;
    rt.leave();
    res3033
}

fn r239(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3037 = b0.path().len();
    rt.enter();
    let mut s3034 = zp::Space::new();
    {
      let mut wz3035 = s3034.write_zipper();
      for h3036 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3036);
        let s3038 = r248(rt, d3037 + 1, &mut *b0);
        wz3035.join_map_into(s3038);
        if !(b0.child_mask()).is_empty_mask() {
          let p3039 = zp::cat_path(&b0.path()[n0..d3037], b"\x00");
          let p3040 = zp::cat_path(b"\x0c\x02\x05\x00", &p3039);
          wz3035.descend_to(&p3040);
          wz3035.set_val(());
          wz3035.ascend((&p3040).len());
          wz3035.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3041 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3041);
        let s3042 = r239(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3035.join_map_into(s3042);
        b0.ascend_byte();
      }
    }
    let res3043 = s3034;
    rt.leave();
    res3043
}

fn r240(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3047 = b0.path().len();
    rt.enter();
    let mut s3044 = zp::Space::new();
    {
      let mut wz3045 = s3044.write_zipper();
      for h3046 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3046);
        let s3048 = r248(rt, d3047 + 1, &mut *b0);
        wz3045.join_map_into(s3048);
        if !(b0.child_mask()).is_empty_mask() {
          let p3049 = zp::cat_path(&b0.path()[n0..d3047], b"\x00");
          let p3050 = zp::cat_path(b"\x0c\x02\x05\x00", &p3049);
          wz3045.descend_to(&p3050);
          wz3045.set_val(());
          wz3045.ascend((&p3050).len());
          wz3045.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3051 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3051);
        let s3052 = r240(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3045.join_map_into(s3052);
        b0.ascend_byte();
      }
    }
    let res3053 = s3044;
    rt.leave();
    res3053
}

fn r241(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3057 = b0.path().len();
    rt.enter();
    let mut s3054 = zp::Space::new();
    {
      let mut wz3055 = s3054.write_zipper();
      for h3056 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3056);
        let s3058 = r248(rt, d3057 + 1, &mut *b0);
        wz3055.join_map_into(s3058);
        if !(b0.child_mask()).is_empty_mask() {
          let p3059 = zp::cat_path(&b0.path()[n0..d3057], b"\x00");
          let p3060 = zp::cat_path(b"\x0c\x02\x05\x00", &p3059);
          wz3055.descend_to(&p3060);
          wz3055.set_val(());
          wz3055.ascend((&p3060).len());
          wz3055.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3061 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3061);
        let s3062 = r241(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3055.join_map_into(s3062);
        b0.ascend_byte();
      }
    }
    let res3063 = s3054;
    rt.leave();
    res3063
}

fn r242(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3067 = b0.path().len();
    rt.enter();
    let mut s3064 = zp::Space::new();
    {
      let mut wz3065 = s3064.write_zipper();
      for h3066 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3066);
        let s3068 = r248(rt, d3067 + 1, &mut *b0);
        wz3065.join_map_into(s3068);
        if !(b0.child_mask()).is_empty_mask() {
          let p3069 = zp::cat_path(&b0.path()[n0..d3067], b"\x00");
          let p3070 = zp::cat_path(b"\x0c\x02\x05\x00", &p3069);
          wz3065.descend_to(&p3070);
          wz3065.set_val(());
          wz3065.ascend((&p3070).len());
          wz3065.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3071 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3071);
        let s3072 = r242(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3065.join_map_into(s3072);
        b0.ascend_byte();
      }
    }
    let res3073 = s3064;
    rt.leave();
    res3073
}

fn r243(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3077 = b0.path().len();
    rt.enter();
    let mut s3074 = zp::Space::new();
    {
      let mut wz3075 = s3074.write_zipper();
      for h3076 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3076);
        let s3078 = r248(rt, d3077 + 1, &mut *b0);
        wz3075.join_map_into(s3078);
        if !(b0.child_mask()).is_empty_mask() {
          let p3079 = zp::cat_path(&b0.path()[n0..d3077], b"\x00");
          let p3080 = zp::cat_path(b"\x0c\x02\x05\x00", &p3079);
          wz3075.descend_to(&p3080);
          wz3075.set_val(());
          wz3075.ascend((&p3080).len());
          wz3075.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3081 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3081);
        let s3082 = r243(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3075.join_map_into(s3082);
        b0.ascend_byte();
      }
    }
    let res3083 = s3074;
    rt.leave();
    res3083
}

fn r244(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3087 = b0.path().len();
    rt.enter();
    let mut s3084 = zp::Space::new();
    {
      let mut wz3085 = s3084.write_zipper();
      for h3086 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3086);
        let s3088 = r248(rt, d3087 + 1, &mut *b0);
        wz3085.join_map_into(s3088);
        if !(b0.child_mask()).is_empty_mask() {
          let p3089 = zp::cat_path(&b0.path()[n0..d3087], b"\x00");
          let p3090 = zp::cat_path(b"\x0c\x02\x05\x00", &p3089);
          wz3085.descend_to(&p3090);
          wz3085.set_val(());
          wz3085.ascend((&p3090).len());
          wz3085.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3091 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3091);
        let s3092 = r244(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3085.join_map_into(s3092);
        b0.ascend_byte();
      }
    }
    let res3093 = s3084;
    rt.leave();
    res3093
}

fn r245(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3097 = b0.path().len();
    rt.enter();
    let mut s3094 = zp::Space::new();
    {
      let mut wz3095 = s3094.write_zipper();
      for h3096 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3096);
        let s3098 = r248(rt, d3097 + 1, &mut *b0);
        wz3095.join_map_into(s3098);
        if !(b0.child_mask()).is_empty_mask() {
          let p3099 = zp::cat_path(&b0.path()[n0..d3097], b"\x00");
          let p3100 = zp::cat_path(b"\x0c\x02\x05\x00", &p3099);
          wz3095.descend_to(&p3100);
          wz3095.set_val(());
          wz3095.ascend((&p3100).len());
          wz3095.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3101 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3101);
        let s3102 = r245(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3095.join_map_into(s3102);
        b0.ascend_byte();
      }
    }
    let res3103 = s3094;
    rt.leave();
    res3103
}

fn r246(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3107 = b0.path().len();
    rt.enter();
    let mut s3104 = zp::Space::new();
    {
      let mut wz3105 = s3104.write_zipper();
      for h3106 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3106);
        let s3108 = r248(rt, d3107 + 1, &mut *b0);
        wz3105.join_map_into(s3108);
        if !(b0.child_mask()).is_empty_mask() {
          let p3109 = zp::cat_path(&b0.path()[n0..d3107], b"\x00");
          let p3110 = zp::cat_path(b"\x0c\x02\x04\x00", &p3109);
          wz3105.descend_to(&p3110);
          wz3105.set_val(());
          wz3105.ascend((&p3110).len());
          wz3105.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3111 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3111);
        let s3112 = r246(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3105.join_map_into(s3112);
        b0.ascend_byte();
      }
    }
    let res3113 = s3104;
    rt.leave();
    res3113
}

fn r247(rt: &mut zp::Rt, n0: usize, a1: &[u8], a2: &[u8], a3: &[u8], a4: &[u8], a5: &[u8], a6: &[u8], a7: &[u8], a8: &[u8], a9: &[u8], a10: &[u8], a11: &[u8], a12: &[u8], a13: &[u8], b0: &mut zp::Rz<'_>, b1: &zp::Space) -> zp::Space {
    let d3117 = b0.path().len();
    rt.enter();
    let mut s3114 = zp::Space::new();
    {
      let mut wz3115 = s3114.write_zipper();
      for h3116 in (b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).iter() {
        rt.tick();
        b0.descend_to_byte(h3116);
        let s3118 = r249(rt, d3117 + 1, &mut *b0);
        wz3115.join_map_into(s3118);
        if !(b0.child_mask()).is_empty_mask() {
          let p3119 = zp::cat_path(&b0.path()[n0..d3117], b"\x00");
          let p3120 = zp::cat_path(b"\x0c\x02\x04\x00", &p3119);
          wz3115.descend_to(&p3120);
          wz3115.set_val(());
          wz3115.ascend((&p3120).len());
          wz3115.join_map_into(b1.clone());
        }
        b0.ascend_byte();
      }
      for h3121 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3121);
        let s3122 = r247(rt, n0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, &mut *b0, b1);
        wz3115.join_map_into(s3122);
        b0.ascend_byte();
      }
    }
    let res3123 = s3114;
    rt.leave();
    res3123
}

fn r248(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d3127 = b0.path().len();
    rt.enter();
    let mut s3124 = zp::Space::new();
    {
      let mut wz3125 = s3124.write_zipper();
      for h3126 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3126);
        let s3128 = r248(rt, n0, &mut *b0);
        wz3125.join_map_into(s3128);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p3129 = zp::cat_path(&b0.path()[n0..d3127], b"\x00");
        let p3130 = zp::cat_path(b"\x0c\x02\x06\x00", &p3129);
        wz3125.descend_to(&p3130);
        wz3125.set_val(());
        wz3125.ascend((&p3130).len());
      }
    }
    let res3131 = s3124;
    rt.leave();
    res3131
}

fn r249(rt: &mut zp::Rt, n0: usize, b0: &mut zp::Rz<'_>) -> zp::Space {
    let d3135 = b0.path().len();
    rt.enter();
    let mut s3132 = zp::Space::new();
    {
      let mut wz3133 = s3132.write_zipper();
      for h3134 in (b0.child_mask() & zp::ByteMask([0xfffffffffffffffe, 0xffffffffffffffff, 0xffffffffffffffff, 0xffffffffffffffff])).iter() {
        rt.tick();
        b0.descend_to_byte(h3134);
        let s3136 = r249(rt, n0, &mut *b0);
        wz3133.join_map_into(s3136);
        b0.ascend_byte();
      }
      if !(b0.child_mask() & zp::ByteMask([0x1, 0x0, 0x0, 0x0])).is_empty_mask() {
        let p3137 = zp::cat_path(&b0.path()[n0..d3135], b"\x00");
        let p3138 = zp::cat_path(b"\x0c\x02\x05\x00", &p3137);
        wz3133.descend_to(&p3138);
        wz3133.set_val(());
        wz3133.ascend((&p3138).len());
      }
    }
    let res3139 = s3132;
    rt.leave();
    res3139
}

pub fn init() { std::sync::LazyLock::force(&L0); std::sync::LazyLock::force(&L1); std::sync::LazyLock::force(&L2); std::sync::LazyLock::force(&L3); std::sync::LazyLock::force(&L4); std::sync::LazyLock::force(&L5); std::sync::LazyLock::force(&L6); std::sync::LazyLock::force(&L7); std::sync::LazyLock::force(&L8); std::sync::LazyLock::force(&L9); std::sync::LazyLock::force(&L10); std::sync::LazyLock::force(&L11); std::sync::LazyLock::force(&L12); std::sync::LazyLock::force(&L13); std::sync::LazyLock::force(&L14); std::sync::LazyLock::force(&L15); std::sync::LazyLock::force(&L16); std::sync::LazyLock::force(&L17); std::sync::LazyLock::force(&L18); std::sync::LazyLock::force(&L19); std::sync::LazyLock::force(&L20); std::sync::LazyLock::force(&L21); std::sync::LazyLock::force(&L22); std::sync::LazyLock::force(&L23); std::sync::LazyLock::force(&L24); std::sync::LazyLock::force(&L25); std::sync::LazyLock::force(&L26); std::sync::LazyLock::force(&L27); std::sync::LazyLock::force(&L28); std::sync::LazyLock::force(&L29); std::sync::LazyLock::force(&L30); std::sync::LazyLock::force(&L31); std::sync::LazyLock::force(&L32); std::sync::LazyLock::force(&L33); }
pub fn run(rt: &mut zp::Rt, i: &zp::In) -> zp::Space {
    let s1 = r0(rt, 0, &mut i.m[0].read_zipper());
    s1
}
}

static PROGRAMS: &[zp::Program] = &[
  zp::Program { key: "360152f48d08893b6e5a", init: p0::init, run: p0::run, refs: 0, mens: 1 },
];

fn main() {
  std::process::exit(zp::run_main(PROGRAMS));
}
